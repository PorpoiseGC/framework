"""`porpoise samples`: puts every sample on one disc, with a launcher that starts them.

The disc has `programs/list.txt`, and a folder for each program with its DOL file and its image. The title and the description come from Cargo.toml, and the image from picture.png. The files for a program's SD card are on the disc too, because Dolphin for the Mac has no SD card slot."""
import contextlib
import shutil
import struct
import subprocess
import tempfile
import tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from builder import RELEASE, build
from gateway import gateway, port_for_visitors
from play import play_in_window, say, write_settings
from sd_card import files_for_card
from workspace import games, home, output, short

from gcdev import pack
from gcdev.project import Project

LAUNCHER = 'launcher'
PICTURE_SIZE = (288, 216)
SECTOR = 2048
DISC_BYTES = 1_459_978_240
BUILDS_AT_ONCE = 3
LOADING_PICTURE = 0x80000000 + 0x1780000 - 1280 * 576      # LOADER_SCREEN in crates/porpoise/engine/loader/loader.h
SECTIONS = 18       # of a DOL file. After their offsets, addresses and sizes come the address and size of the memory that starts empty
PLACE_OF_LIST = 0x424       # in the header: the offset of the file list, its size, and its largest size


def samples_command(arguments):
    if LAUNCHER not in games():
        raise SystemExit('This project has no launcher. Run the command in the folder of porpoise-samples')
    disc = make_disc()
    if not arguments.only_disc:
        play_disc(disc)


def samples():
    """Returns the programs that have an image."""
    return [game for game in games() if (home(game) / 'picture.png').exists()]


def make_disc():
    names = samples()
    say(f'Building {len(names)} programs. The first time takes some minutes.')
    with ThreadPoolExecutor(BUILDS_AT_ONCE) as pool:
        programs = dict(zip([LAUNCHER, *names], pool.map(release_of, [LAUNCHER, *names])))
    content = {'programs': {'list.txt': list_of(names)}}
    for name in names:
        content['programs'][name] = {'program.dol': programs[name], 'picture.bin': picture_of(name)}
        content |= files_for_card(name)
    disc = Disc(empty_disc(programs[LAUNCHER]))
    disc.add(content)
    file = disc_file()
    file.write_bytes(disc.finish())
    say(f'Made {short(file)}, {file.stat().st_size / 1e6:.0f} MB')
    return file


def disc_file():
    return output(LAUNCHER) / 'samples.iso'


def release_of(game):
    elf, size = build(game, RELEASE)
    say(f'  {game}, {size / 1024:.0f} KB')
    program = elf.with_suffix('.dol').read_bytes()
    assert end_in_memory(program) <= LOADING_PICTURE, f'{game} is so large that it would be written over the picture that shows while it loads'
    return program


def end_in_memory(program):
    numbers = struct.unpack(f'>{SECTIONS * 3 + 2}I', program[:(SECTIONS * 3 + 2) * 4])
    addresses, sizes = numbers[SECTIONS:SECTIONS * 2], numbers[SECTIONS * 2:SECTIONS * 3]
    empty, empty_size = numbers[-2:]
    return max(empty + empty_size, *(address + size for address, size in zip(addresses, sizes)))


def list_of(names):
    """Returns the text of the list. Each program has a line: its folder, its title and its description, with tabs between them."""
    return ''.join('\t'.join(words_of(name)) + '\n' for name in names).encode()


def words_of(name):
    package = tomllib.loads((home(name) / 'Cargo.toml').read_text())['package']
    title = package.get('metadata', {}).get('title', name.replace('-', ' ').title())
    return name, title, package['description']


def picture_of(name):
    """Returns an image as RGB565 in blocks of 4 by 4 pixels, as the graphics chip reads it."""
    width, height = PICTURE_SIZE
    command = ['magick', home(name) / 'picture.png', '-resize', f'{width}x{height}!', '-depth', '8', 'rgb:-']
    dots = subprocess.run(command, capture_output=True, check=True).stdout
    blocks = bytearray()
    for top in range(0, height, 4):
        for left in range(0, width, 4):
            for y in range(top, top + 4):
                for x in range(left, left + 4):
                    red, green, blue = dots[(y * width + x) * 3:][:3]
                    blocks += struct.pack('>H', red >> 3 << 11 | green >> 2 << 5 | blue >> 3)
    return bytes(blocks)


def empty_disc(launcher):
    """Makes a disc that starts with one program. gcdev puts only a banner on it."""
    project = Project(home(LAUNCHER))
    with tempfile.TemporaryDirectory() as folder:
        picture = Path(folder) / 'banner.png'
        pack.make_picture(picture, 'Porpoise', 96, 32)
        banner = pack.banner(picture, 'Porpoise samples', 'Porpoise', 'Every sample program')
    return pack.disc(project, launcher, banner, 'Porpoise samples', 'NTSC-U', 'ZPP')


class Disc:
    """Adds files to a disc image. `finish` writes a new list of files at the end, and points the header to it."""

    def __init__(self, image):
        self.image = bytearray(image)
        self.entries = [(1, 0, 0, 0)]       # a folder or not, the name, the offset or the parent folder, the size or the end
        self.names = bytearray()

    def add(self, content, around=0):
        """Adds a file or a folder. The contents of a folder come right after it in the list."""
        for name, inside in content.items():
            place_of_name = len(self.names)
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
        assert len(self.image) <= DISC_BYTES, 'more than a disc can hold'
        return bytes(self.image)


def play_disc(disc):
    folder = Path(tempfile.mkdtemp(prefix='porpoise', dir='/tmp'))
    say(
        '\nChoose with the stick or the arrow keys, and A or X starts a program.\n'
        'Hold START and Z together to come back; on the keyboard Return and S.\n'
        'Close the window to end.\n'
    )
    try:
        with visitors(folder) as (settings, _):
            write_settings(folder, LAUNCHER, keyboard=False, network=settings)
            play_in_window(folder, disc)
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def visitors(folder):
    """Opens the port of the one program with a web page. All programs run in the same Dolphin, so two would have to share a port."""
    ports = {port for name in samples() if (port := port_for_visitors(name))}
    assert len(ports) <= 1, 'the programs on one disc must use the same port for visitors'
    return gateway(folder, ports.pop()) if ports else contextlib.nullcontext(({}, None))
