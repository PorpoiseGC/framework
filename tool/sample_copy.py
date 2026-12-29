"""A copy of the sample programs that uses this copy of Porpoise.

The samples name a published version. To try them with the code here, their Cargo.toml has to name this folder, and then Cargo writes a new Cargo.lock. So all of that happens in a copy inside `target`, and the samples stay as they are. What was compiled in the copy stays for the next time."""
import re
import subprocess
from pathlib import Path

from workspace import CRATES, ROOT

SAMPLES = ROOT.parent / 'porpoise-samples'
NOT_COPIED = ('target', 'out', '.gcdev', '.git', '__pycache__')
DEPENDENCY = re.compile(r'^(porpoise(?:-build)?) = .*$', re.MULTILINE)


def add_samples_option(parser):
    parser.add_argument('--samples', type=Path, default=SAMPLES, metavar='FOLDER', help='where the sample programs are; without it, in porpoise-samples beside this folder')


def copy_samples(source, name, crates=CRATES):
    """Returns the folder of the copy, `target/NAME`. `crates` is where the packages are that it uses."""
    if not (source / 'Cargo.toml').is_file():
        raise SystemExit(f'There are no sample programs in {source}. Get them with: git clone https://github.com/PorpoiseGC/porpoise-samples, or name their folder with --samples')
    copy = ROOT / 'target' / name
    copy.mkdir(parents=True, exist_ok=True)
    left_out = [f'--exclude={folder}' for folder in NOT_COPIED]
    subprocess.run(['rsync', '-a', '--delete', *left_out, f'{source.resolve()}/', f'{copy}/'], check=True)
    use_packages(copy / 'Cargo.toml', crates)
    return copy


def use_packages(cargo, crates):
    text, found = DEPENDENCY.subn(lambda match: f'{match[1]} = {{ path = "{crates / match[1]}" }}', cargo.read_text())
    assert found == 2, f'{cargo} should name porpoise and porpoise-build once each'
    cargo.write_text(text)
