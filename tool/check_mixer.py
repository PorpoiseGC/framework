"""Plays sounds through the engine's mixer on the Mac, and checks what comes out."""
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = ['crates/porpoise/engine/mixer.c', 'crates/porpoise/engine/stream.c', 'tool/check_mixer.c']


def main():
    with tempfile.TemporaryDirectory() as folder:
        program = Path(folder) / 'check'
        warnings = ['-Wall', '-Wextra', '-Werror', '-fsanitize=address,undefined']
        subprocess.run(['cc', '-O1', *warnings, '-Icrates/porpoise/engine', *FILES, '-o', program], cwd=ROOT, check=True)
        sys.exit(subprocess.run([program]).returncode)


if __name__ == '__main__':
    main()
