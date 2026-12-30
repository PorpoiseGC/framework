"""Makes a copy of the samples that uses this copy of Porpoise.

The samples name a published version. To run them with the code here, `Cargo.toml` must name this folder, and Cargo then writes a new `Cargo.lock`. The copy is in `target`, so the samples do not change. The next run uses what was compiled there."""
import re
import subprocess
from pathlib import Path

from workspace import CRATES, ROOT

SAMPLES = ROOT.parent / 'porpoise-samples'
NOT_COPIED = ('target', 'out', '.gcdev', '.git', '__pycache__')
DEPENDENCY = re.compile(r'^(porpoise(?:-build)?) = .*$', re.MULTILINE)


def add_samples_option(parser):
    parser.add_argument('--samples', type=Path, default=SAMPLES, metavar='FOLDER', help='the folder of the samples. Default: porpoise-samples beside this folder')


def copy_samples(source, name, crates=CRATES):
    """Returns the folder of the copy, `target/NAME`. `crates` is the folder with the packages for the copy."""
    if not (source / 'Cargo.toml').is_file():
        raise SystemExit(f'There are no samples in {source}. Give their folder with --samples, or get them with: git clone https://github.com/PorpoiseGC/porpoise-samples')
    copy = ROOT / 'target' / name
    copy.mkdir(parents=True, exist_ok=True)
    left_out = [f'--exclude={folder}' for folder in NOT_COPIED]
    subprocess.run(['rsync', '-a', '--delete', *left_out, f'{source.resolve()}/', f'{copy}/'], check=True)
    use_packages(copy / 'Cargo.toml', crates)
    return copy


def use_packages(cargo, crates):
    text, found = DEPENDENCY.subn(lambda match: f'{match[1]} = {{ path = "{crates / match[1]}" }}', cargo.read_text())
    assert found == 2, f'{cargo} must name porpoise and porpoise-build once each'
    cargo.write_text(text)
