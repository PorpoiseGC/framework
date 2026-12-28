"""Runs inside the build container: build.py ROOT GAME KIND, where KIND is dev or release. Compiles the engine when it changed, and links it with the game's library. Prints the path of the ELF file and the size of the DOL file."""
import os
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from toolchain import ELF_TO_DOL, LIBOGC, PROGRAMS, library_name, run

ENGINE = Path('engine')
FILES_AT_ONCE = 4
MACHINE = ['-DGEKKO', '-mogc', '-mcpu=750', '-meabi', '-mhard-float', '-g']
COMPILE = [
    *MACHINE, '-O2', '-Wall', '-Wextra', '-ffunction-sections', '-fdata-sections', '-Iengine', f'-I{LIBOGC}/include',
]
LIBRARIES = [f'-L{LIBOGC}/lib', '-lasnd', '-lfat', '-lbba', '-logc', '-lm']


def main():
    root, game, kind = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
    is_dev = kind == 'dev'
    os.chdir(root)

    objects = compile_engine(root / 'target/engine' / kind, is_dev)
    library = root / 'target/gamecube' / ('debug' if is_dev else 'release') / f'lib{library_name(game)}.a'
    output = root / 'out' / game
    output.mkdir(parents=True, exist_ok=True)
    elf = output / (f'{game}.elf' if is_dev else f'{game}-release.elf')
    link(elf, objects, library, is_dev)

    dol = elf.with_suffix('.dol')
    run(ELF_TO_DOL, elf, dol)
    print(f'{elf} {dol.stat().st_size}')


def compile_engine(folder, is_dev):
    """Compiles the C files that changed, and returns the object files of all of them."""
    folder.mkdir(parents=True, exist_ok=True)
    newest_header = max(header.stat().st_mtime for header in ENGINE.glob('*.h'))

    def compile_when_changed(source):
        target = folder / f'{source.stem}.o'
        if not target.exists() or target.stat().st_mtime < max(newest_header, source.stat().st_mtime):
            compile_file(source, target, is_dev)
        return target

    with ThreadPoolExecutor(FILES_AT_ONCE) as pool:
        return list(pool.map(compile_when_changed, sorted(ENGINE.glob('*.c'))))


def compile_file(source, target, is_dev):
    options = list(COMPILE)
    if is_dev:
        options.append('-DGCDEV')
    if source.stem == 'gcdev':
        options.append('-w')    # a copy of gcdev's own file, so its warnings are not for us
    run(PROGRAMS + 'gcc', *options, '-c', source, '-o', target)


def link(elf, objects, library, is_dev):
    hooks = [f'-Wl,--wrap={function}' for function in gcdev_hooks()] if is_dev else []
    # A development build keeps code that nothing calls, because a patch may call it later.
    unused_code = '-Wl,--no-gc-sections' if is_dev else '-Wl,--gc-sections'
    run(
        PROGRAMS + 'gcc', *MACHINE, *objects, library, *hooks, *LIBRARIES,
        '-Wl,-z,noexecstack,--no-warn-execstack', unused_code, f'-Wl,-Map,{elf.with_suffix(".map")}', '-o', elf,
    )


def gcdev_hooks():
    """The library functions that gcdev puts its own code around."""
    makefile = (ENGINE / 'gcdev.mk').read_text()
    return re.search(r'GCDEV_HOOKS := (.*)', makefile)[1].split()


if __name__ == '__main__':
    main()
