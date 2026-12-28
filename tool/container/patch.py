"""Runs inside the build container: patch.py ENGINE OBJECTS LIBRARIES OUTPUT GAME ADDRESS NUMBER, where the first four are folders. Links only the game's own code, at ADDRESS, against the program that is running. Prints how large it is.

The running program keeps its variables, so the new code must use those and not bring its own. This script finds the address of everything that is already in the console's memory, and tells the linker."""
import shutil
import sys
from pathlib import Path

from elf_symbols import ElfSymbols
from toolchain import LIBOGC, PROGRAMS, library_name, run

# New code brings its own copy of these: they are the way in to it. See crates/porpoise/engine/entry.c.
ENTRY_NAMES = ('game_scenes', 'game_patch')
SMALLEST_SHARED_CONTENT = 512       # bytes; looking for smaller pictures and sounds is not worth it
LIBRARIES = [f'-L{LIBOGC}/lib', '-lbba', '-logc', '-lm']


def main():
    engine, engine_objects, libraries, output = map(Path, sys.argv[1:5])
    game, address, number = sys.argv[5], int(sys.argv[6], 16), sys.argv[7]
    work = output / 'live'
    library = libraries / f'debug/lib{library_name(game)}.a'

    objects = extract_game_code(library, library_name(game), work / 'objects')
    ledger = Ledger(work / 'ledger')
    running = RunningProgram(output / f'{game}.elf', ledger.addresses)
    for object_file in objects:
        running.share_with(object_file)

    fixed_names = assemble_addresses(running.fixed_addresses(), work)
    elf = work / f'{number}.elf'
    link(elf, engine / 'patch.lds', address, [fixed_names, engine_objects / 'dev/entry.o', *objects, library])
    binary = elf.with_suffix('.bin')
    run(PROGRAMS + 'objcopy', '-O', 'binary', '-j', '.patch', elf, binary)

    linked = ElfSymbols(elf)
    refuse_startup_code(linked)
    ledger.add_new_variables(linked, running.variables, address)
    print(binary.stat().st_size)


def extract_game_code(library, crate, folder):
    """Takes the game's own object files out of the library, which also has Porpoise and Rust's core."""
    names = run(PROGRAMS + 'ar', 't', library).splitlines()
    own_names = [name for name in names if name.startswith((f'{crate}-', f'{crate}.'))]
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    run(PROGRAMS + 'ar', 'x', '--output', folder, library, *own_names)
    return sorted(folder.glob('*'))


class Ledger:
    """Variables that earlier patches brought, with their addresses, in a file with one on each line."""

    def __init__(self, path):
        self.path = path
        self.addresses = {}
        if path.exists():
            for line in path.read_text().splitlines():
                name, address = line.split()
                self.addresses[name] = int(address, 16)

    def add_new_variables(self, linked, variables, patch_address):
        """Variables that are new in this patch stay where they are for the next one."""
        with open(self.path, 'a') as file:
            for symbol in linked.symbols:
                is_new = symbol.name in variables and symbol.name not in self.addresses
                if is_new and symbol.value >= patch_address:
                    file.write(f'{symbol.name} {symbol.value:x}\n')


class RunningProgram:
    """What is in the console's memory already, and which of it the new code uses."""

    def __init__(self, elf, patched_addresses):
        self.program = ElfSymbols(elf)
        self.patched_addresses = patched_addresses
        self.symbols = {}
        for symbol in self.program.symbols:
            if symbol.is_defined and symbol.name not in ENTRY_NAMES:
                self.symbols.setdefault(symbol.name, symbol)
        self.shared = {}            # names in the new code that get an address in the running program
        self.new_names = set()      # everything that the new code defines
        self.variables = set()      # the part of it that can change

    def share_with(self, object_file):
        """Finds what this new object file has in common with the running program."""
        new_code = ElfSymbols(object_file)
        shared_local_names = []
        for symbol in new_code.symbols:
            if not symbol.is_defined:
                continue
            self.new_names.add(symbol.name)
            address = self.address_for(new_code, symbol)
            if address is None:
                continue
            self.shared[symbol.name] = address
            if symbol.is_local:
                shared_local_names.append(symbol.name)
        make_global(object_file, shared_local_names)

    def address_for(self, new_code, symbol):
        """Where the running program has the same thing, or None when the new code must bring its own."""
        if is_variable(new_code, symbol):
            self.variables.add(symbol.name)
            return self.variable_address(symbol.name)
        if self.has_same_content(new_code, symbol):
            return self.symbols[symbol.name].value
        return None

    def variable_address(self, name):
        """A variable keeps its value by staying at its address."""
        if name in self.patched_addresses:
            return self.patched_addresses[name]
        running = self.symbols.get(name)
        if running and self.program.is_writable(running):
            return running.value
        return None

    def has_same_content(self, new_code, symbol):
        """Whether the same picture or sound is there already, so that it need not be sent again."""
        running = self.symbols.get(symbol.name)
        if symbol.size < SMALLEST_SHARED_CONTENT or not running or running.size != symbol.size:
            return False
        return new_code.content_of(symbol) == self.program.content_of(running)

    def fixed_addresses(self):
        """Every name that the linker must not look for: what is shared, and all that the new code only uses."""
        addresses = dict(self.shared)
        for name, symbol in self.symbols.items():
            if name not in self.new_names:
                addresses.setdefault(name, symbol.value)
        for name, address in self.patched_addresses.items():
            if name not in self.new_names:
                addresses.setdefault(name, address)
        return addresses


def is_variable(new_code, symbol):
    """.data.rel.ro is only writable while a program starts. It holds constants with addresses in them."""
    if not new_code.is_writable(symbol):
        return False
    return not new_code.section_name(new_code.section_of(symbol)).startswith('.data.rel.ro')


def make_global(object_file, names):
    """The linker only replaces a name by an address of ours when the name is not private to its file."""
    if names:
        run(PROGRAMS + 'objcopy', *[f'--globalize-symbol={name}' for name in names], object_file)


def assemble_addresses(addresses, work):
    """Makes an object file that only says where each name is."""
    source, target = work / 'fixed.s', work / 'fixed.o'
    lines = [f'.globl "{name}"\n.set "{name}",0x{address:x}\n' for name, address in addresses.items()]
    source.write_text(''.join(lines))
    run(PROGRAMS + 'as', '-o', target, source)
    return target


def link(elf, layout, address, parts):
    """The addresses must be the first part: a name may be defined twice, and then the first one counts."""
    run(
        PROGRAMS + 'gcc', '-nostdlib', '-nostartfiles',
        f'-Wl,--defsym=PATCH_AT=0x{address:x}', f'-Wl,-T,{layout}',
        '-Wl,--allow-multiple-definition,--no-warn-rwx-segments,--gc-sections,-z,noexecstack,--no-warn-execstack',
        *parts, *LIBRARIES, '-o', elf,
    )


def refuse_startup_code(linked):
    if any(section.size and linked.section_name(section) == '.startup' for section in linked.sections):
        sys.exit('The new code needs work at start-up, which only a fresh start can do')


if __name__ == '__main__':
    main()
