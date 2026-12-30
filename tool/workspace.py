"""What the other tools share: folders, the list of games, and how to run another program.

A *project* is a Cargo workspace: one game with a Cargo.toml of its own, or a folder with several. The tools use the project around the current folder. Each game has a folder `out` for everything that is made from it.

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
DOLPHINS = int(os.environ.get('PORPOISE_DOLPHINS', 3))      # how many one command starts at once

IN_COLOR = sys.stdout.isatty()
GREEN, RED, YELLOW, BLUE, DIM, BOLD, END = (
    ('\033[32m', '\033[31m', '\033[33m', '\033[34m', '\033[2m', '\033[1m', '\033[0m') if IN_COLOR else ('',) * 7
)


def find_gcdev():
    """Returns gcdev's folder: from GCDEV, beside Porpoise, or from the command `gcdev` on the PATH."""
    beside, command = ROOT.parent / 'gcdev', shutil.which('gcdev')
    if 'GCDEV' in os.environ:
        return Path(os.environ['GCDEV'])
    return Path(command).resolve().parent.parent if command and not beside.exists() else beside


GCDEV = find_gcdev()
sys.dont_write_bytecode = True
sys.path.insert(0, str(GCDEV))


def capture(command, **options):
    """Runs a program and returns the result with its output. The caller checks `returncode`."""
    try:
        return subprocess.run([str(part) for part in command], text=True, capture_output=True, **options)
    except FileNotFoundError:
        raise SystemExit(f'{command[0]} is not installed. See what to do with: porpoise doctor') from None


def cargo(what, *arguments, **options):
    """Runs Cargo on the project, with the settings that a program for the console needs."""
    return capture(['cargo', what, '--config', CARGO_SETTINGS, *arguments], cwd=project(), **options)


@functools.cache
def project():
    """Returns the folder of the project around the current folder, or Porpoise's own folder when there is none."""
    found = capture(['cargo', 'locate-project', '--workspace', '--message-format', 'plain'])
    return Path(found.stdout.strip()).parent if found.returncode == 0 else ROOT


def use_project(folder):
    """Switches to another project. The checks use it for projects that they made."""
    project.cache_clear()
    read_project.cache_clear()
    library_folder.cache_clear()
    os.chdir(folder)


@functools.cache
def read_project():
    """Returns what Cargo says about the packages of the project."""
    read = capture(['cargo', 'metadata', '--no-deps', '--format-version', '1'], cwd=project())
    if read.returncode:
        raise SystemExit(read.stderr)
    return json.loads(read.stdout)


def target_folder():
    return Path(read_project()['target_directory'])


@functools.cache
def library_folder():
    """Returns the folder of the package `porpoise` that the games use, with the C code in it. Cargo may have downloaded it."""
    packages = read_project()['packages']
    if not any(package['name'] == LIBRARY for package in packages):
        read = capture(['cargo', 'metadata', '--format-version', '1'], cwd=project())
        if read.returncode:
            raise SystemExit(read.stderr)
        packages = json.loads(read.stdout)['packages']
    return next(Path(package['manifest_path']).parent for package in packages if package['name'] == LIBRARY)


def games():
    """Returns the packages that use Porpoise, by name."""
    return sorted(package['name'] for package in read_project()['packages'] if uses_porpoise(package))


def uses_porpoise(package):
    return any(needed['name'] == LIBRARY and needed['kind'] is None for needed in package['dependencies'])


def home(game):
    """Returns the folder of a game."""
    return next(Path(package['manifest_path']).parent for package in read_project()['packages'] if package['name'] == game)


def output(game):
    """Returns the folder for everything that is made from a game."""
    return home(game) / 'out'


def short(path):
    """Returns a path as a person in this project would write it."""
    path = Path(path)
    return path.relative_to(project()) if path.is_relative_to(project()) else path


def is_in_project():
    return Path.cwd().resolve().is_relative_to(project().resolve())


def choose_game(name):
    """Returns the game with this name or path. Without a name, it is the game of the current folder, or the only one."""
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
