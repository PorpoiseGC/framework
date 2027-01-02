"""Makes an SD card for Dolphin: a FAT32 image with folders and long file names.

The card has everything from the game's folder `card`. A game that needs something else has a file `card.py` with a function `files()`. It returns a dictionary of names and bytes, and a dictionary inside it is a folder. `porpoise flow` and `porpoise perf` make the card before they start."""
import importlib.util
import os
import struct
import sys
from pathlib import Path

from workspace import home, output

MEGABYTES = 64
SECTOR = 512            # a cluster is one sector, because FAT32 needs at least 65525 of them
RESERVED = 32
LAST = 0x0FFFFFFF       # marks the last cluster of a file in the table
FOLDER, FILE, LONG_NAME = 0x10, 0x20, 0x0F
DATE = (2026 - 1980) << 9 | 1 << 5 | 1


def card_image(game):
    return output(game) / 'sd.img'


def files_for_card(game):
    """Returns what card.py puts on the card. Without a card.py, it is everything in the folder `card`."""
    source = home(game) / 'card.py'
    if not source.exists():
        return read_folder(home(game) / 'card')
    sys.path.append(str(source.parent))     # card.py may import a file beside it, but the tools come first
    try:
        spec = importlib.util.spec_from_file_location(f'card_of_{game}', source)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module.files()
    finally:
        sys.path.remove(str(source.parent))


def read_folder(folder):
    """Returns the files and folders in it. Hidden files are left out."""
    if not folder.is_dir():
        return {}
    inside = sorted(path for path in folder.iterdir() if not path.name.startswith('.'))
    return {path.name: read_folder(path) if path.is_dir() else path.read_bytes() for path in inside}


def everything_in(folder):
    """Returns the folder and all that is inside, also behind links, as `read_folder` does. Hidden files are left out."""
    for here, folders, files in os.walk(folder, followlinks=True):
        folders[:] = [name for name in folders if not name.startswith('.')]
        yield Path(here)
        yield from (Path(here) / name for name in files if not name.startswith('.'))


def make_card(game):
    """Writes the image when card.py, or else something in the folder `card`, is newer."""
    script, folder, image = home(game) / 'card.py', home(game) / 'card', card_image(game)
    sources = [script] if script.exists() else [home(game), *everything_in(folder)] if folder.is_dir() else []     # the game's folder is newer after card.py was deleted
    if not sources or (image.exists() and image.stat().st_mtime > max(source.stat().st_mtime for source in sources)):
        return
    card = Card(MEGABYTES)
    card.save(image, card.folder(files_for_card(game), is_root=True))


class Card:
    """A FAT32 file system: the clusters, and a table that names the next cluster of each."""

    def __init__(self, megabytes):
        self.sectors = megabytes * 2048
        self.table_sectors = (self.sectors * 4 + SECTOR - 1) // SECTOR
        self.table = [0x0FFFFFF8, LAST]
        self.data = bytearray()

    def store(self, content):
        """Writes bytes to the next free clusters, and returns the first one. An empty file takes no cluster."""
        count = -(-len(content) // SECTOR)
        if not count:
            return 0
        first = len(self.table)
        self.table += [*range(first + 1, first + count), LAST]
        self.data += content.ljust(count * SECTOR, b'\0')
        return first

    def folder(self, content, is_root=False):
        """Stores the contents of a folder, and then the folder itself. In a folder that lies directly on the card, `..` is the root, which is written as 0."""
        entries = b''
        folders = []
        for number, (name, inside) in enumerate(content.items()):
            if isinstance(inside, dict):
                first, size, kind = self.folder(inside), 0, FOLDER
                folders.append(first)
            else:
                first, size, kind = self.store(inside), len(inside), FILE
            entries += named_entry(name, number, kind, first, size)
        if not is_root:
            here = len(self.table)
            for folder in folders:
                self.name_parent(folder, here)
            entries = entry(b'.          ', FOLDER, here, 0) + entry(b'..         ', FOLDER, 0, 0) + entries
        return self.store(entries or bytes(SECTOR))     # an empty card still needs its first folder

    def name_parent(self, folder, parent):
        """Writes the place of the parent into `..`, the second entry of a folder. It is only known after the folders inside are stored."""
        start = (folder - 2) * SECTOR + 32
        self.data[start:start + 32] = entry(b'..         ', FOLDER, parent, 0)

    def save(self, path, root):
        start = RESERVED + 2 * self.table_sectors
        assert start * SECTOR + len(self.data) <= self.sectors * SECTOR, 'the files do not fit'
        boot = bytearray(SECTOR)
        boot[:11] = b'\xeb\x58\x90PORPOISE'
        struct.pack_into('<HBHBHHBHHHII', boot, 11, SECTOR, 1, RESERVED, 2, 0, 0, 0xF8, 0, 63, 255, 0, self.sectors)
        struct.pack_into('<IHHIHH', boot, 36, self.table_sectors, 0, 0, root, 1, 6)
        boot[64:90] = b'\x80\0\x29' + b'porp' + b'PORPOISE   ' + b'FAT32   '
        info = bytearray(SECTOR)
        info[:4], info[484:488] = b'RRaA', b'rrAa'
        struct.pack_into('<II', info, 488, 0xFFFFFFFF, 0xFFFFFFFF)
        boot[510:] = info[510:] = b'\x55\xaa'
        table = struct.pack(f'<{len(self.table)}I', *self.table)
        path.parent.mkdir(parents=True, exist_ok=True)
        with open(path, 'wb') as out:
            out.truncate(self.sectors * SECTOR)
            for sector, content in ((0, boot), (1, info), (6, boot), (7, info), (RESERVED, table), (RESERVED + self.table_sectors, table), (start, self.data)):
                out.seek(sector * SECTOR)
                out.write(content)


def entry(short, kind, first, size):
    return short + struct.pack('<BBBHHHHHHHI', kind, 0, 0, 0, DATE, DATE, first >> 16, 0, DATE, first & 0xFFFF, size)


def named_entry(name, number, kind, first, size):
    """Returns an entry with a long name: the name in parts of 13 characters, the last part first, and then a short name."""
    ending = name.rpartition('.')[2].upper().encode('ascii', 'ignore')[:3] if kind == FILE else b''
    short = f'F{number:07}'.encode() + ending.ljust(3)
    check = 0
    for letter in short:
        check = ((check >> 1 | check << 7) + letter) & 0xFF
    letters = name.encode('utf-16-le')
    if len(letters) % 26:
        letters = (letters + b'\0\0').ljust(-(-len(letters) // 26) * 26, b'\xff')
    parts = [letters[i:i + 26] for i in range(0, len(letters), 26)]
    entries = b''
    for place in range(len(parts), 0, -1):
        part = parts[place - 1]
        order = place | (0x40 if place == len(parts) else 0)
        entries += bytes([order]) + part[:10] + bytes([LONG_NAME, 0, check]) + part[10:22] + b'\0\0' + part[22:]
    return entries + entry(short, kind, first, size)
