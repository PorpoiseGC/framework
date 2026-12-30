"""`porpoise doctor`: checks what Porpoise needs, and says how to install what is missing."""
import shutil
from pathlib import Path

from builder import CONTAINER_IMAGE, TESTED_RUST
from workspace import DOLPHIN, END, GCDEV, GREEN, RED, YELLOW, capture


def doctor_command(arguments):
    good = [say(*answer) for answer in (rust(), rust_source(), docker(), image(), gcdev(), dolphin(), pictures())]
    if not all(good):
        raise SystemExit('\nFix the lines marked ✗, then run porpoise doctor again.')
    print('\nEverything is installed. Make a game: porpoise new moon-lander')


def say(state, what, advice=''):
    """Prints one line. `state` is True, False, or None for something that can wait. Returns whether you can go on."""
    color, sign = {True: (GREEN, '✓'), False: (RED, '✗'), None: (YELLOW, '–')}[state]
    print(f'  {color}{sign}{END} {what}' + (f': {advice}' if advice and not state else ''))
    return state is not False


def rust():
    if not shutil.which('cargo'):
        return False, 'Rust', f'install version {TESTED_RUST} from https://rustup.rs, or with: brew install rust'
    version = capture(['rustc', '--version']).stdout.split()[1]
    return version.startswith(f'{TESTED_RUST}.') or None, f'Rust {version}', f'Porpoise was tested with {TESTED_RUST}, and another version may not build a game'


def rust_source():
    """Rust has no ready-made core library for the console, so the build compiles it from its source."""
    found = shutil.which('rustc') and Path(capture(['rustc', '--print', 'sysroot']).stdout.strip()) / 'lib/rustlib/src/rust/library/core'
    return bool(found and found.exists()), "Rust's own source", 'get it with: rustup component add rust-src'


def docker():
    if not shutil.which('docker'):
        return False, 'Docker', 'install it from https://www.docker.com/products/docker-desktop/'
    return capture(['docker', 'info']).returncode == 0, 'Docker', 'it is installed, but does not run. Start Docker Desktop'


def image():
    there = shutil.which('docker') and capture(['docker', 'image', 'inspect', CONTAINER_IMAGE]).returncode == 0
    return bool(there) or None, 'The C compiler for the GameCube', 'the first build gets it, which takes some minutes'


def gcdev():
    return (GCDEV / 'gcdev').is_dir(), 'gcdev', 'get it from https://github.com/PorpoiseGC/gcdev, and run its own check: gcdev doctor'


def dolphin():
    return Path(DOLPHIN).exists(), 'Dolphin, to play in a window', 'install it from https://dolphin-emu.org, in Applications'


def pictures():
    there = shutil.which('magick') and shutil.which('ffmpeg')
    return bool(there), 'ImageMagick and ffmpeg, for screenshots and films', 'brew install imagemagick ffmpeg'
