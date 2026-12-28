"""What the other tools share: where things are, which games there are, and how to run another program.

Import this before anything from gcdev, because it tells Python where gcdev is."""
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GAMES = ROOT / 'games'
GCDEV = Path(os.environ.get('GCDEV', ROOT.parent / 'gcdev'))

IN_COLOUR = sys.stdout.isatty()
GREEN, RED, YELLOW, BLUE, DIM, BOLD, END = (
    ('\033[32m', '\033[31m', '\033[33m', '\033[34m', '\033[2m', '\033[1m', '\033[0m') if IN_COLOUR else ('',) * 7
)

sys.dont_write_bytecode = True
sys.path.insert(0, str(GCDEV))


def capture(command, **options):
    """Runs a program and keeps what it prints. The caller looks at `returncode`."""
    return subprocess.run([str(part) for part in command], text=True, capture_output=True, **options)


def games():
    return sorted(manifest.parent.name for manifest in GAMES.glob('*/Cargo.toml'))


def choose_game(name):
    """The game that was named, also as a path, or else the one whose folder we are in."""
    if name:
        name = Path(name).name
    else:
        name = game_around(Path.cwd().resolve())
    if name not in games():
        raise SystemExit(f'Which game? One of: {", ".join(games())}')
    return name


def game_around(folder):
    if GAMES not in folder.parents:
        return None
    return folder.relative_to(GAMES).parts[0]
