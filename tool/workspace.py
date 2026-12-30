"""What the other tools share: where things are, which games there are, and how to run another program.

A *project* is what Cargo calls a workspace: one game with a Cargo.toml of its own, or a folder that holds several. It is the one around the current folder. Every game in it keeps what was made from it in its own folder `out`.

Import this before anything from gcdev, because it tells Python where gcdev is."""
import functools
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent       # of Porpoise itself
CRATES = ROOT / 'crates'
TEMPLATE = ROOT / 'template'
DOLPHIN = '/Applications/Dolphin.app/Contents/MacOS/Dolphin'
CARGO_SETTINGS = ROOT / 'tool/cargo.toml'
LIBRARY = 'porpoise'
DOLPHINS = int(os.environ.get('PORPOISE_DOLPHINS', 3))      # how many of them one command starts at once

IN_COLOR = sys.stdout.isatty()
GREEN, RED, YELLOW, BLUE, DIM, BOLD, END = (
    ('\033[32m', '\033[31m', '\033[33m', '\033[34m', '\033[2m', '\033[1m', '\033[0m') if IN_COLOR else ('',) * 7
)


def find_gcdev():
    """Where you say, or beside Porpoise, or where the command `gcdev` leads to."""
    beside, command = ROOT.parent / 'gcdev', shutil.which('gcdev')
    if 'GCDEV' in os.environ:
        return Path(os.environ['GCDEV'])
    return Path(command).resolve().parent.parent if command and not beside.exists() else beside


GCDEV = find_gcdev()
sys.dont_write_bytecode = True
sys.path.insert(0, str(GCDEV))


def capture(command, **options):
    """Runs a program and keeps what it prints. The caller looks at `returncode`."""
    try:
        return subprocess.run([str(part) for part in command], text=True, capture_output=True, **options)
    except FileNotFoundError:
        raise SystemExit(f'{command[0]} is not installed. This says what is missing: porpoise doctor') from None


def cargo(what, *arguments, **options):
    """Runs Cargo on the project, with the settings that a program for the console needs."""
    return capture(['cargo', what, '--config', CARGO_SETTINGS, *arguments], cwd=project(), **options)


@functools.cache
def project():
    """The folder of the project we are in. Outside of any, it is Porpoise's own, with its samples."""
    found = capture(['cargo', 'locate-project', '--workspace', '--message-format', 'plain'])
    return Path(found.stdout.strip()).parent if found.returncode == 0 else ROOT


def use_project(folder):
    """For the checks: go on in another project, for example one that they made themselves."""
    project.cache_clear()
    read_project.cache_clear()
    library_folder.cache_clear()
    os.chdir(folder)


@functools.cache
def read_project():
    """What Cargo knows about the packages of the project."""
    read = capture(['cargo', 'metadata', '--no-deps', '--format-version', '1'], cwd=project())
    if read.returncode:
        raise SystemExit(read.stderr)
    return json.loads(read.stdout)


def target_folder():
    return Path(read_project()['target_directory'])


@functools.cache
def library_folder():
    """The folder of the package `porpoise` that the games use. It has the C code too, and may be one that Cargo downloaded."""
    packages = read_project()['packages']
    if not any(package['name'] == LIBRARY for package in packages):
        read = capture(['cargo', 'metadata', '--format-version', '1'], cwd=project())
        if read.returncode:
            raise SystemExit(read.stderr)
        packages = json.loads(read.stdout)['packages']
    return next(Path(package['manifest_path']).parent for package in packages if package['name'] == LIBRARY)


def games():
    """The packages that use Porpoise, by name."""
    return sorted(package['name'] for package in read_project()['packages'] if uses_porpoise(package))


def uses_porpoise(package):
    return any(needed['name'] == LIBRARY and needed['kind'] is None for needed in package['dependencies'])


def home(game):
    """The folder of a game."""
    return next(Path(package['manifest_path']).parent for package in read_project()['packages'] if package['name'] == game)


def output(game):
    """Where everything goes that is made from a game."""
    return home(game) / 'out'


def short(path):
    """A path as a person in this project would write it."""
    path = Path(path)
    return path.relative_to(project()) if path.is_relative_to(project()) else path


def is_in_project():
    return Path.cwd().resolve().is_relative_to(project().resolve())


def choose_game(name):
    """The game that was named, also as a path, or else the one whose folder we are in, or the only one."""
    known = games() if is_in_project() else []
    if not known:
        raise SystemExit('There is no game here. Go to the folder of your game, or make one: porpoise new moon-lander')
    if name:
        name = Path(name).name
    else:
        here = Path.cwd().resolve()
        name = next((game for game in known if here.is_relative_to(home(game))), known[0] if len(known) == 1 else None)
    if name not in known:
        raise SystemExit(f'Which game? One of: {", ".join(known)}')
    return name
