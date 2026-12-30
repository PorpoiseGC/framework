"""Compiles changed code for a game that is running. play.py has the window."""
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
    """The new code could not be made. The message is for the person who plays."""


class Patch(NamedTuple):
    """The game's own code, linked for one address in the console's memory."""
    code: bytes
    address: int
    starts_again: bool

    def message(self):
        """Returns the bytes that go over the network to the game."""
        header = f'code {self.address:x} {len(self.code):x} {int(self.starts_again)}\n'
        return header.encode() + self.code


class Live:
    """A development build, and the patches made for it. Each patch gets its own memory after the one before, because the game may still use the older ones."""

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
        """Returns whether a file was saved since the last call."""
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
        """Returns a hash of every type that the game declares. When a type changes, the old values do not fit it."""
        declarations = ''
        for file in sorted(self.folder.glob('src/**/*.rs')):
            if file.name == 'tests.rs':
                continue
            code = re.sub(r'//.*', '', file.read_text())
            declarations += ''.join(TYPE_DECLARATION.findall(code))
        without_spaces = re.sub(r'\s+', '', declarations)
        return hashlib.sha1(without_spaces.encode()).hexdigest()

    def make_patch(self):
        """Compiles the current code, and returns it as a Patch."""
        compiled = compile_game(self.game)
        if compiled.returncode:
            raise PatchFailed(compiled.stderr)

        self.patch_count += 1
        address = self.next_address
        linked = run_container_script('patch.py', *folders(self.game)[:4], self.game, hex(address), self.patch_count)
        if linked.returncode:
            raise PatchFailed(linked.stderr)

        types = self.type_fingerprint()
        starts_again = types != self.types
        self.types = types
        self.latest_elf = self.patches / f'{self.patch_count}.elf'
        self.next_address = address + round_up_to_cache_line(int(linked.stdout))
        if self.next_address > self.end_address - SPACE_TO_SPARE:
            raise PatchFailed('The memory for live changes is full. Restart porpoise dev.')
        return Patch(self.latest_elf.with_suffix('.bin').read_bytes(), address, starts_again)

    def source_line(self, address):
        """Returns the file and line of the game for an address, or an empty text. The newest patch is searched first."""
        for elf in (self.latest_elf, self.elf):
            found = run_in_container(ADDR2LINE, '-i', '-e', elf, address)
            for file, line in PLACE.findall(views_in(found.stdout, self.game)):
                for folder in ('src', 'views'):
                    if (file := project() / file).is_relative_to(self.folder / folder):
                        return f'{file.relative_to(self.folder / folder)} line {line}'
        return ''


def short_error(error):
    """Shortens a compiler error to one line that fits on the game's screen."""
    place = re.search(r'(?:src|views)/([\w/-]+\.(?:rs|blade)):(\d+)', error)
    where = f': {place[1]} line {place[2]}' if place else ''
    return f'Does not compile{where}. See the terminal.'


def round_up_to_cache_line(size):
    """Two patches must not share a line of the processor's cache, which has 32 bytes."""
    return (size + 31) & ~31
