"""The disc image that `porpoise release` makes: one file with the program, everything in the folder `card`, and what a launcher such as Swiss shows about the game."""
import struct
import tempfile
import tomllib
import zlib
from pathlib import Path

from sd_card import files_for_card
from workspace import capture, home, output

from gcdev import pack
from gcdev.project import Project

SECTOR = 2048
DISC_BYTES = 1_459_978_240
PLACE_OF_LIST = 0x424       # in the header: the offset of the file list, its size, and its largest size
ENTRY_BYTES = 12
DISC_LOADER = 0x81200000    # in memory. A program that reaches it would be written over it
BANNER = 96, 32
LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'


def make_disc_image(game, program):
    """Writes `out/GAME.iso` and returns its path, or None when the program is too large to start from a disc."""
    if max(address + size for _, address, size in pack.sections(program)) > DISC_LOADER:
        return None
    title, description = words_of(game)
    disc = Disc(pack.disc(Project(home(game)), program, banner_of(game), title, 'NTSC-U', serial_of(game)))
    disc.add(files_for_card(game))
    file = output(game) / f'{game}.iso'
    file.write_bytes(disc.finish())
    return file


def package_of(game):
    return tomllib.loads((home(game) / 'Cargo.toml').read_text())['package']


def words_of(game):
    """Returns the title and the description."""
    package = package_of(game)
    return package.get('metadata', {}).get('title', game.replace('-', ' ').title()), package.get('description', '')


def banner_of(game):
    """Returns the picture, the title, the first author and the description, as launchers show them. The picture is banner.png, or else the middle of picture.png, or else the title."""
    title, description = words_of(game)
    authors = package_of(game).get('authors') or ['']
    source = next((file for name in ('banner.png', 'picture.png') if (file := home(game) / name).exists()), None)
    with tempfile.TemporaryDirectory() as folder:
        picture = Path(folder) / 'banner.png'
        if source:
            size = '{}x{}'.format(*BANNER)
            cut = capture(['magick', source, '-resize', f'{size}^', '-gravity', 'center', '-extent', size, picture])
            if cut.returncode:
                raise SystemExit(f'ImageMagick cannot read {source}\n{cut.stderr}')
        else:
            pack.make_picture(picture, title, *BANNER)
        return pack.banner(picture, title, authors[0].split('<')[0].strip(), description)


def serial_of(game):
    """Returns the first three letters of the disc's ID. Launchers keep settings for each ID, so it depends only on the name. Z is for programs that are not sold."""
    number = zlib.crc32(game.encode())
    return 'Z' + LETTERS[number % 26] + LETTERS[number // 26 % 26]


class Disc:
    """Adds files to a disc image. `finish` writes a new list of files at the end, and points the header to it."""

    def __init__(self, image):
        self.image = bytearray(image)
        self.entries = [(1, 0, 0, 0)]       # a folder or not, the name, the offset or the parent folder, the size or the end
        self.names = bytearray()
        self.keep_banner()

    def keep_banner(self):
        """Lists the banner that gcdev put on the disc. Launchers look for it by this name."""
        old_list, = struct.unpack_from('>I', self.image, PLACE_OF_LIST)
        start, size = struct.unpack_from('>II', self.image, old_list + ENTRY_BYTES + 4)
        self.names += b'opening.bnr\0'
        self.entries.append((0, 0, start, size))

    def add(self, content, around=0):
        """Adds a file or a folder. The contents of a folder come right after it in the list."""
        for name, inside in content.items():
            place_of_name = len(self.names)
            if not name.isascii():
                raise SystemExit(f'The name of {name} has a letter that a disc cannot have. Use only letters from A to Z, digits and signs')
            self.names += name.encode('ascii') + b'\0'
            if isinstance(inside, dict):
                here = len(self.entries)
                self.entries.append(None)
                self.add(inside, here)
                self.entries[here] = (1, place_of_name, around, len(self.entries))
            else:
                self.entries.append((0, place_of_name, self.append(inside), len(inside)))

    def append(self, content):
        self.image += bytes(-len(self.image) % SECTOR)
        start = len(self.image)
        self.image += content
        return start

    def finish(self):
        self.entries[0] = (1, 0, 0, len(self.entries))
        table = b''.join(struct.pack('>III', kind << 24 | name, start, size) for kind, name, start, size in self.entries)
        table += self.names
        struct.pack_into('>III', self.image, PLACE_OF_LIST, self.append(table), len(table), len(table))
        self.image += bytes(-len(self.image) % SECTOR)
        if len(self.image) > DISC_BYTES:
            raise SystemExit(f'The files take {len(self.image) / 1e6:.0f} MB, and a disc holds {DISC_BYTES / 1e6:.0f} MB')
        return bytes(self.image)
