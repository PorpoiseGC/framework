"""Runs the engine's mixer on the Mac, and checks the sound that it makes."""
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = ['crates/porpoise/engine/mixer.c', 'crates/porpoise/engine/stream.c', 'tool/check_mixer.c']


def main():
    with tempfile.TemporaryDirectory() as folder:
        program = Path(folder) / 'check'
        cargo = ['cargo', 'run', '-q', '-p', 'porpoise-build', '--example', 'packed_sound', '--target-dir', 'target/mixer']
        sound = subprocess.run(cargo, cwd=ROOT, check=True, capture_output=True, text=True).stdout
        (Path(folder) / 'packed_sound.h').write_text(sound)
        warnings = ['-Wall', '-Wextra', '-Wno-missing-field-initializers', '-Werror', '-fsanitize=address,undefined']
        subprocess.run(['cc', '-O1', *warnings, '-Icrates/porpoise/engine', f'-I{folder}', *FILES, '-lm', '-o', program], cwd=ROOT, check=True)
        sys.exit(subprocess.run([program]).returncode)


if __name__ == '__main__':
    main()
