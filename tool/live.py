"""Makes new code for a game that is running. The window is in play.py."""
import hashlib
import re
import shutil
from typing import NamedTuple

from builder import build, compile_game, folders, run_container_script, run_in_container
from messages import views_in
from workspace import home, output, project

from gcdev.elf import Elf

ADDR2LINE = '/opt/devkitpro/devkitPPC/bin/powerpc-eabi-addr2line'
PLACE = re.compile(r'^(\S+\.(?:rs|blade)):(\d+)', re.MULTILINE)
SPACE_TO_SPARE = 1 << 18        # bytes
TYPE_DECLARATION = re.compile(
    r'\b(?:struct|enum|union|type|const)\s+\w+[^;{]*(?:;|\{(?:[^{}]|\{[^{}]*\})*\})'
)


class PatchFailed(Exception):
    """New code could not be made. The message is for the person who plays."""


class Patch(NamedTuple):
    """Only the game's own code, linked for one address."""
    code: bytes
    address: int
    starts_again: bool

    def message(self):
        """What goes over the network to the game."""
        header = f'code {self.address:x} {len(self.code):x} {int(self.starts_again)}\n'
        return header.encode() + self.code


class Live:
    """A game that was built to be changed while it runs. Every patch goes after the one before it, because the game may still use that one."""

    def __init__(self, game):
        self.game = game
        self.folder = home(game)
        self.patches = output(game) / 'live'
        self.elf, _ = build(game)
        shutil.rmtree(self.patches, ignore_errors=True)
        self.latest_elf = self.elf
        self.patch_count = 0
        addresses = Elf(self.elf).data
        self.next_address = addresses['gcdev_arena'][0]
        self.end_address = addresses['gcdev_arena_end'][0]
        self.types = self.type_fingerprint()
        self.file_times = self.read_file_times()

    def files_changed(self):
        """Whether a file was saved since the last time this was asked."""
        file_times = self.read_file_times()
        changed = file_times != self.file_times
        self.file_times = file_times
        return changed

    def read_file_times(self):
        times = {}
        for folder in ('src', 'assets', 'views'):
            for file in (self.folder / folder).rglob('*'):
                if file.is_file() and not file.name.startswith('.'):
                    times[str(file)] = file.stat().st_mtime_ns
        return times

    def type_fingerprint(self):
        """A fingerprint of every type the game declares. When one changes, old values no longer fit."""
        declarations = ''
        for file in sorted(self.folder.glob('src/**/*.rs')):
            if file.name == 'tests.rs':
                continue
            code = re.sub(r'//.*', '', file.read_text())
            declarations += ''.join(TYPE_DECLARATION.findall(code))
        without_spaces = re.sub(r'\s+', '', declarations)
        return hashlib.sha1(without_spaces.encode()).hexdigest()

    def make_patch(self):
        """Compiles the code as it is now, and returns it as a Patch."""
        compiled = compile_game(self.game)
        if compiled.returncode:
            raise PatchFailed(compiled.stderr)

        self.patch_count += 1
        address = self.next_address
        linked = run_container_script('patch.py', *folders(self.game), self.game, hex(address), self.patch_count)
        if linked.returncode:
            raise PatchFailed(linked.stderr)

        types = self.type_fingerprint()
        starts_again = types != self.types
        self.types = types
        self.latest_elf = self.patches / f'{self.patch_count}.elf'
        self.next_address = address + round_up_to_cache_line(int(linked.stdout))
        if self.next_address > self.end_address - SPACE_TO_SPARE:
            raise PatchFailed('The space for new code is full. Close the game and start it again.')
        return Patch(self.latest_elf.with_suffix('.bin').read_bytes(), address, starts_again)

    def source_line(self, address):
        """Where in the game's code this address is, or nothing. The newest patch is the most likely place."""
        for elf in (self.latest_elf, self.elf):
            found = run_in_container(ADDR2LINE, '-i', '-e', elf, address)
            for file, line in PLACE.findall(views_in(found.stdout, self.game)):
                for folder in ('src', 'views'):
                    if (file := project() / file).is_relative_to(self.folder / folder):
                        return f'{file.relative_to(self.folder / folder)} line {line}'
        return ''


def short_error(error):
    """A compiler's message in one line, for the game's small screen."""
    place = re.search(r'(?:src|views)/([\w/-]+\.(?:rs|blade)):(\d+)', error)
    where = f': {place[1]} line {place[2]}' if place else ''
    return f'Does not compile{where}. The Mac has the details.'


def round_up_to_cache_line(size):
    """The processor's cache works with 32 bytes at a time, so two patches must not share such a piece."""
    return (size + 31) & ~31
