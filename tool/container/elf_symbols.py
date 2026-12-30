"""Reads the symbols of an ELF file directly, because starting another program for each file is slow. An ELF file is a compiled program or a part of one, in sections such as code and variables."""
import struct
from pathlib import Path
from typing import NamedTuple

SYMBOL_TABLE = 2                    # kinds of section
NO_CONTENT = 8
WRITABLE, IN_MEMORY = 1, 2          # a section's flags
SECTION_SYMBOL, FILE_SYMBOL = 3, 4  # kinds of symbol
FIRST_SPECIAL_SECTION = 0xff00      # from here on, a section number has another meaning
SYMBOL_SIZE = 16


class Section(NamedTuple):
    """A section, with its fields in the order of the file."""
    name_offset: int
    kind: int
    flags: int
    address: int
    offset: int
    size: int
    link: int
    info: int
    alignment: int
    entry_size: int

    @property
    def is_in_memory(self):
        """Returns whether the running program has this section in memory."""
        return bool(self.flags & IN_MEMORY)


class Symbol(NamedTuple):
    name: str
    value: int              # an address in a program, or an offset in its section in an object file
    size: int
    is_local: bool          # only known inside its own object file
    section_number: int

    @property
    def is_defined(self):
        """Returns whether the symbol is in this file, and not only used by it."""
        return 0 < self.section_number < FIRST_SPECIAL_SECTION


class ElfSymbols:
    def __init__(self, path):
        self.content = Path(path).read_bytes()
        self.sections = self.read_sections()
        self.symbols = [
            symbol
            for section in self.sections if section.kind == SYMBOL_TABLE
            for symbol in self.read_symbols(section)
        ]

    def read_sections(self):
        table, = struct.unpack_from('>I', self.content, 32)
        entry_size, count = struct.unpack_from('>HH', self.content, 46)
        return [Section(*struct.unpack_from('>10I', self.content, table + i * entry_size)) for i in range(count)]

    def read_symbols(self, table):
        names = self.sections[table.link].offset
        for offset in range(table.offset, table.offset + table.size, SYMBOL_SIZE):
            name, value, size, info, _, section_number = struct.unpack_from('>IIIBBH', self.content, offset)
            kind, binding = info & 15, info >> 4
            if not name or kind in (SECTION_SYMBOL, FILE_SYMBOL):
                continue
            yield Symbol(self.text_at(names + name).decode(), value, size, binding == 0, section_number)

    def text_at(self, offset):
        return self.content[offset:self.content.index(b'\0', offset)]

    def section_name(self, section):
        names_number, = struct.unpack_from('>H', self.content, 50)
        return self.text_at(self.sections[names_number].offset + section.name_offset).decode()

    def section_of(self, symbol):
        return self.sections[symbol.section_number]

    def is_writable(self, symbol):
        return bool(self.section_of(symbol).flags & WRITABLE)

    def content_of(self, symbol):
        """Returns the bytes of a variable or function, or None when the file has none for it. In an object file every section has address 0."""
        section = self.section_of(symbol)
        if section.kind == NO_CONTENT:
            return None
        start = section.offset + symbol.value - section.address
        return self.content[start:start + symbol.size]
