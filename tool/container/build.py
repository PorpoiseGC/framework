"""Runs in the build container: build.py ENGINE OBJECTS LIBRARIES OUTPUT OWN GAME KIND. The first five are folders, of which OWN may be missing: it has the C code of the game, and KIND is dev, release or tests. It compiles the engine when it changed, and links it with the game's library. It prints the path of the ELF file and the size of the DOL file."""
import fcntl
import os
import re
import sys
import time
import tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from elf_symbols import ElfSymbols
from toolchain import ELF_TO_DOL, LIBOGC, PROGRAMS, library_name, run

FILES_AT_ONCE = 4
MOMENTS = 30         # tenths of a second to wait for a new file
SPACES_FOR_NEW_CODE = [4 << 20, 2 << 20, 1 << 20, 1 << 19]      # bytes
MOST_IN_USE = 20 << 20      # of the console's 24 MB. The rest is for the TV's frames and for memory that the game asks for
MACHINE = ['-DGEKKO', '-mogc', '-mcpu=750', '-meabi', '-mhard-float', '-g']
COMPILE = [
    *MACHINE, '-O2', '-Wall', '-Wextra', '-ffunction-sections', '-fdata-sections', f'-I{LIBOGC}/include',
]
LIBRARIES = [f'-L{LIBOGC}/lib', '-lfat', '-lbba', '-logc', '-lm']


def main():
    engine, objects, libraries, output, own = map(Path, sys.argv[1:6])
    game, kind = sys.argv[6:]
    is_dev = kind != 'release'

    objects = make_engine(engine, objects / ('dev' if is_dev else 'release'), is_dev)
    objects += compile_folder(own, output / 'c' / ('dev' if is_dev else 'release'), is_dev)
    library = libraries / ('debug' if is_dev else 'release') / f'lib{library_name(game)}.a'
    wait_for(library)
    elf = output / (f'{game}.elf' if kind == 'dev' else f'{game}-{kind}.elf')
    if kind == 'tests':
        library = f'-Wl,--whole-archive,{library},--no-whole-archive'     # nothing calls a test by name, so the linker would leave the tests out
    hooks = gcdev_hooks(engine) if is_dev else []
    if is_dev:
        link(elf, objects, library, hooks, is_dev, '-Wl,--defsym=gcdev_arena=0,--defsym=gcdev_arena_end=0')
        objects.append(space_for_new_code(elf, output, own.parent / 'gcdev.toml'))
    link(elf, objects, library, hooks, is_dev)
    for left_over in output.glob('space.*'):
        left_over.unlink()

    dol = elf.with_suffix('.dol')
    run(ELF_TO_DOL, elf, dol)
    print(f'{elf} {dol.stat().st_size}')


def wait_for(file):
    """Waits for a file that Cargo just wrote on the Mac, because Docker may take a moment to see it. Listing the folder makes Docker look again."""
    for _ in range(MOMENTS):
        if file.exists():
            return
        os.listdir(file.parent)
        time.sleep(0.1)


def make_engine(engine, folder, is_dev):
    """Compiles the engine. All games share these files, so only one build at a time may write them."""
    folder.mkdir(parents=True, exist_ok=True)
    with open(folder / 'building.lock', 'w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        return [*compile_folder(engine, folder, is_dev), make_loader(engine / 'loader', folder)]


def compile_folder(code, folder, is_dev):
    """Compiles the C files that changed, and returns the object files of all of them. A folder that does not exist has none."""
    newest_header = max((header.stat().st_mtime for header in code.rglob('*.h')), default=0)
    folder.mkdir(parents=True, exist_ok=True)

    def compile_when_changed(source):
        target = folder / f'{source.stem}.o'
        if not target.exists() or target.stat().st_mtime < max(newest_header, source.stat().st_mtime):
            compile_file(source, target, is_dev)
        return target

    with ThreadPoolExecutor(FILES_AT_ONCE) as pool:
        return list(pool.map(compile_when_changed, sorted(code.glob('*.c'))))


def make_loader(loader, folder):
    """Compiles the loader. It runs at an address of its own, so it is linked separately and included as data."""
    source, target = loader / 'loader.c', folder / 'loader.o'
    if target.exists() and target.stat().st_mtime > max(file.stat().st_mtime for file in loader.iterdir()):
        return target
    elf, binary, wrapper = (folder / f'loader.{kind}' for kind in ('elf', 'bin', 's'))
    alone = ['-ffreestanding', '-nostdlib', '-msoft-float', '-mno-sdata', '-Os', '-Wall', '-Wextra']
    run(PROGRAMS + 'gcc', '-mcpu=750', '-meabi', *alone, '-T', loader / 'loader.lds', source, '-lgcc', '-o', elf)
    run(PROGRAMS + 'objcopy', '-O', 'binary', '--set-section-flags', '.all=alloc,load,contents', elf, binary)
    wrapper.write_text(
        '.section .rodata.loader, "a"\n.balign 32\n.globl loader_begin, loader_end\n'
        f'loader_begin: .incbin "{binary}"\nloader_end:\n'
    )
    run(PROGRAMS + 'as', '-o', target, wrapper)
    return target


def compile_file(source, target, is_dev):
    options = [*COMPILE, f'-I{source.parent}']
    if is_dev:
        options.append('-DGCDEV')
    if source.stem == 'gcdev':
        options.append('-w')    # a copy of gcdev's own file, so its warnings do not matter here
    run(PROGRAMS + 'gcc', *options, '-c', source, '-o', target)


def space_for_new_code(elf, folder, settings):
    """Reserves the memory for live changes. A large program gets less. A game that needs much memory while it runs sets `new_code_kb` in its gcdev.toml, and 0 leaves no room for live changes."""
    program = sum(section.size for section in ElfSymbols(elf).sections if section.is_in_memory)
    size = next((size for size in SPACES_FOR_NEW_CODE if program + size <= MOST_IN_USE), SPACES_FOR_NEW_CODE[-1])
    wanted = tomllib.loads(settings.read_text()).get('new_code_kb')
    if wanted is not None:
        size = max(wanted << 10, 32)
    source, target = folder / 'space.s', folder / 'space.o'
    source.write_text(
        '.section .bss.space, "aw", @nobits\n.balign 32\n.globl gcdev_arena, gcdev_arena_end\n'
        '.type gcdev_arena, @object\n.type gcdev_arena_end, @object\n'
        f'gcdev_arena: .skip {size}\ngcdev_arena_end:\n'
    )
    run(PROGRAMS + 'as', '-o', target, source)
    return target


def print_without_decimals():
    """Returns options that remove decimal numbers from C's printf in a release, which saves 21 KB. No C code in a release needs them, and Rust has its own. newlib has the same functions without that part."""
    return [f'-Wl,--defsym={name}printf_r={name}iprintf_r' for name in ('_vf', '_svf')]


def link(elf, objects, library, hooks, is_dev, *more):
    hooks = [f'-Wl,--wrap={function}' for function in hooks]
    prints = [] if is_dev else print_without_decimals()
    # A development build keeps code that nothing calls, because a patch may call it later.
    unused_code = '-Wl,--no-gc-sections' if is_dev else '-Wl,--gc-sections'
    run(
        PROGRAMS + 'gcc', *MACHINE, *objects, library, *hooks, *prints, *more, *LIBRARIES,
        '-Wl,-z,noexecstack,--no-warn-execstack', unused_code, f'-Wl,-Map,{elf.with_suffix(".map")}', '-o', elf,
    )


def gcdev_hooks(engine):
    """Returns the library functions that gcdev wraps with its own code."""
    makefile = (engine / 'gcdev.mk').read_text()
    return re.search(r'GCDEV_HOOKS := (.*)', makefile)[1].split()


if __name__ == '__main__':
    main()
