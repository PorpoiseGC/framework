"""`porpoise new NAME`: a small game that already works, to change into your own.

Alone it is a project of its own. In a project that holds several games and shares its packages, it becomes one more of them."""
import re
import shutil
import tomllib
from pathlib import Path

from workspace import CRATES, LIBRARY, TEMPLATE, games, home, project, short

TAKEN = ('porpoise', 'porpoise-macros', 'porpoise-build', 'core', 'alloc', 'std', 'test')
OWN_PACKAGE = re.compile(r'(\S+) = \{ path = "PORPOISE\S*" \}')
IGNORED = 'target/\nout/\n.gcdev/\n__pycache__/\n'


def new_command(arguments):
    name = arguments.name
    if not re.fullmatch(r'[a-z][a-z0-9]*(-[a-z0-9]+)*', name):
        raise SystemExit(f'"{name}" cannot be a name. Use small letters, digits and dashes, such as moon-lander')
    if name in TAKEN:
        raise SystemExit(f'{name} is taken. Choose another name')
    beside = shares_packages() and games()
    folder = (home(beside[0]).parent if beside else Path.cwd()) / name
    if folder.exists():
        raise SystemExit(f'{short(folder)} is there already')
    make(folder, is_alone=not beside)
    go_there = '' if beside else f'\n  cd {name}'
    which = f' {name}' if beside else ''
    print(f'''{short(folder)} is ready.
{go_there}
  porpoise dev{which}     play it, and change src/lib.rs while it runs
  porpoise test{which}    run its tests
''')


def shares_packages():
    """Whether the project around this folder says once for all its games where Porpoise is."""
    file = project() / 'Cargo.toml'
    return LIBRARY in tomllib.loads(file.read_text()).get('workspace', {}).get('dependencies', {}) and Path.cwd().is_relative_to(project())


def make(folder, is_alone=True):
    shutil.copytree(TEMPLATE, folder)
    name = folder.name
    title = name.replace('-', ' ').title()
    for file in folder.rglob('*'):
        if file.suffix in ('.toml', '.rs', '.py'):
            file.write_text(file.read_text().replace('NAME', name).replace('TITLE', title))
    cargo = folder / 'Cargo.toml'
    if is_alone:
        cargo.write_text(cargo.read_text().replace('PORPOISE', str(CRATES / LIBRARY)) + '\n[workspace]\n')
        (folder / '.gitignore').write_text(IGNORED)
    else:
        text = OWN_PACKAGE.sub(r'\1.workspace = true', cargo.read_text())
        shares_lints = 'lints' in tomllib.loads((project() / 'Cargo.toml').read_text())['workspace']
        cargo.write_text(text + '\n[lints]\nworkspace = true\n' if shares_lints else text)
