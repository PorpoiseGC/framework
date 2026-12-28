"""What build.py and patch.py share: where devkitPro is in the container, and how to run its programs."""
import subprocess
import sys

DEVKITPRO = '/opt/devkitpro'
PROGRAMS = f'{DEVKITPRO}/devkitPPC/bin/powerpc-eabi-'     # followed by gcc, ar, as or objcopy
ELF_TO_DOL = f'{DEVKITPRO}/tools/bin/elf2dol'
LIBOGC = f'{DEVKITPRO}/libogc2/gamecube'
LONGEST_ERROR = 6000


def run(*command):
    """Runs a program and returns what it printed. Its warnings and errors go to our own error output, and an error ends this script."""
    result = subprocess.run([str(part) for part in command], capture_output=True, text=True)
    if result.returncode:
        print(result.stdout + result.stderr[:LONGEST_ERROR], file=sys.stderr)
        sys.exit(1)
    if result.stderr:
        print(result.stderr, file=sys.stderr)
    return result.stdout


def library_name(game):
    """Cargo writes a game's name with _ where the folder has -."""
    return game.replace('-', '_')
