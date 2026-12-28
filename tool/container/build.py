"""Runs inside the build container: build.py ROOT GAME KIND, where KIND is dev, release or tests. Compiles the engine when it changed, and links it with the game's library. Prints the path of the ELF file and the size of the DOL file."""
import fcntl
import os
import re
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from elf_symbols import ElfSymbols
from toolchain import ELF_TO_DOL, LIBOGC, PROGRAMS, library_name, run

ENGINE = Path('engine')
FILES_AT_ONCE = 4
MOMENTS = 30         # tenths of a second to wait for a new file
SPACES_FOR_NEW_CODE = [4 << 20, 2 << 20, 1 << 20, 1 << 19]      # bytes
MOST_IN_USE = 20 << 20      # of the console's 24 MB. The rest is for pictures of the TV, and for what the game asks for
MACHINE = ['-DGEKKO', '-mogc', '-mcpu=750', '-meabi', '-mhard-float', '-g']
COMPILE = [
    *MACHINE, '-O2', '-Wall', '-Wextra', '-ffunction-sections', '-fdata-sections', '-Iengine', f'-I{LIBOGC}/include',
]
LIBRARIES = [f'-L{LIBOGC}/lib', '-lfat', '-lbba', '-logc', '-lm']


def main():
    root, game, kind = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
    is_dev = kind != 'release'
    os.chdir(root)

    engine = root / 'target/engine' / ('dev' if is_dev else 'release')
    objects = make_engine(engine, is_dev)
    library = root / 'target/gamecube' / ('debug' if is_dev else 'release') / f'lib{library_name(game)}.a'
    output = root / 'out' / game
    output.mkdir(parents=True, exist_ok=True)
    wait_for(library)
    elf = output / (f'{game}.elf' if kind == 'dev' else f'{game}-{kind}.elf')
    if kind == 'tests':
        library = f'-Wl,--whole-archive,{library},--no-whole-archive'     # nothing calls a test by name
    if is_dev:
        link(elf, objects, library, is_dev, '-Wl,--defsym=gcdev_arena=0,--defsym=gcdev_arena_end=0')
        objects.append(space_for_new_code(elf, output))
    link(elf, objects, library, is_dev)

    dol = elf.with_suffix('.dol')
    run(ELF_TO_DOL, elf, dol)
    print(f'{elf} {dol.stat().st_size}')


def wait_for(file):
    """Cargo wrote this file on the Mac just now, and Docker may take a moment to see it. Listing the folder makes it look again."""
    for _ in range(MOMENTS):
        if file.exists():
            return
        os.listdir(file.parent)
        time.sleep(0.1)


def make_engine(folder, is_dev):
    """All games share these files, so only one build at a time may write them."""
    folder.mkdir(parents=True, exist_ok=True)
    with open(folder / 'building.lock', 'w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        return [*compile_engine(folder, is_dev), make_loader(folder)]


def compile_engine(folder, is_dev):
    """Compiles the C files that changed, and returns the object files of all of them."""
    newest_header = max(header.stat().st_mtime for header in ENGINE.rglob('*.h'))

    def compile_when_changed(source):
        target = folder / f'{source.stem}.o'
        if not target.exists() or target.stat().st_mtime < max(newest_header, source.stat().st_mtime):
            compile_file(source, target, is_dev)
        return target

    with ThreadPoolExecutor(FILES_AT_ONCE) as pool:
        return list(pool.map(compile_when_changed, sorted(ENGINE.glob('*.c'))))


def make_loader(folder):
    """The loader runs at an address of its own, so it is linked by itself and carried along as data."""
    source, target = ENGINE / 'loader/loader.c', folder / 'loader.o'
    if target.exists() and target.stat().st_mtime > max(file.stat().st_mtime for file in source.parent.iterdir()):
        return target
    elf, binary, wrapper = (folder / f'loader.{kind}' for kind in ('elf', 'bin', 's'))
    alone = ['-ffreestanding', '-nostdlib', '-msoft-float', '-mno-sdata', '-Os', '-Wall', '-Wextra']
    run(PROGRAMS + 'gcc', '-mcpu=750', '-meabi', *alone, '-T', ENGINE / 'loader/loader.lds', source, '-lgcc', '-o', elf)
    run(PROGRAMS + 'objcopy', '-O', 'binary', '--set-section-flags', '.all=alloc,load,contents', elf, binary)
    wrapper.write_text(
        '.section .rodata.loader, "a"\n.balign 32\n.globl loader_begin, loader_end\n'
        f'loader_begin: .incbin "{binary}"\nloader_end:\n'
    )
    run(PROGRAMS + 'as', '-o', target, wrapper)
    return target


def compile_file(source, target, is_dev):
    options = list(COMPILE)
    if is_dev:
        options.append('-DGCDEV')
    if source.stem == 'gcdev':
        options.append('-w')    # a copy of gcdev's own file, so its warnings are not for us
    run(PROGRAMS + 'gcc', *options, '-c', source, '-o', target)


def space_for_new_code(elf, folder):
    """Live changes to a running game need a place in its memory. A large program gets a smaller one."""
    program = sum(section.size for section in ElfSymbols(elf).sections if section.is_in_memory)
    size = next((size for size in SPACES_FOR_NEW_CODE if program + size <= MOST_IN_USE), SPACES_FOR_NEW_CODE[-1])
    source, target = folder / 'space.s', folder / 'space.o'
    source.write_text(
        '.section .bss.space, "aw", @nobits\n.balign 32\n.globl gcdev_arena, gcdev_arena_end\n'
        '.type gcdev_arena, @object\n.type gcdev_arena_end, @object\n'
        f'gcdev_arena: .skip {size}\ngcdev_arena_end:\n'
    )
    run(PROGRAMS + 'as', '-o', target, source)
    return target


def print_without_decimals():
    """C's printf for decimal numbers takes 21 KB. Rust writes those itself, and no C code in a release needs it. newlib has the same functions without that part."""
    return [f'-Wl,--defsym={name}printf_r={name}iprintf_r' for name in ('_vf', '_svf')]


def link(elf, objects, library, is_dev, *more):
    hooks = [f'-Wl,--wrap={function}' for function in gcdev_hooks()] if is_dev else []
    prints = [] if is_dev else print_without_decimals()
    # A development build keeps code that nothing calls, because a patch may call it later.
    unused_code = '-Wl,--no-gc-sections' if is_dev else '-Wl,--gc-sections'
    run(
        PROGRAMS + 'gcc', *MACHINE, *objects, library, *hooks, *prints, *more, *LIBRARIES,
        '-Wl,-z,noexecstack,--no-warn-execstack', unused_code, f'-Wl,-Map,{elf.with_suffix(".map")}', '-o', elf,
    )


def gcdev_hooks():
    """The library functions that gcdev puts its own code around."""
    makefile = (ENGINE / 'gcdev.mk').read_text()
    return re.search(r'GCDEV_HOOKS := (.*)', makefile)[1].split()


if __name__ == '__main__':
    main()
