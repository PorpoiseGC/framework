"""`porpoise new NAME`: copies the template to a new game.

A game on its own is a project. Its Cargo.toml names Porpoise by version or by address, so that others can build it too. Inside a project with several games and shared packages, it becomes one more of them."""
import re
import shutil
import tomllib
from pathlib import Path

from workspace import CRATES, LIBRARY, ROOT, TEMPLATE, capture, games, home, is_in_project, project, short

TAKEN = ('porpoise', 'porpoise-macros', 'porpoise-build', 'core', 'alloc', 'std', 'test')
OWN_PACKAGE = re.compile(r'(\S+) = \{ path = "PORPOISE\S*" \}')
ADDRESS = 'https://github.com/PorpoiseGC/framework'
INSTRUCTIONS = ('AGENTS.md', 'CLAUDE.md')     # for AI tools, and for people
IGNORED = 'target/\nout/\n.gcdev/\n__pycache__/\n'


def new_command(arguments):
    name = arguments.name
    if not re.fullmatch(r'[a-z][a-z0-9]*(-[a-z0-9]+)*', name):
        raise SystemExit(f'"{name}" is not a valid name. Use small letters, digits and dashes, such as moon-lander')
    if name in TAKEN:
        raise SystemExit(f'The name {name} is reserved. Choose another name')
    beside = shares_packages() and games()
    folder = (home(beside[0]).parent if beside else Path.cwd()) / name
    if folder.exists():
        raise SystemExit(f'{short(folder)} already exists. Choose another name')
    make(folder, is_alone=not beside, source=None if beside or arguments.path else public_source())
    go_there = '' if beside else f'\n  cd {name}'
    which = f' {name}' if beside else ''
    print(f'''{short(folder)} is ready.
{go_there}
  porpoise dev{which}     play it, and change src/lib.rs while it runs
  porpoise test{which}    run its tests

To build a game step by step, read {ROOT / 'docs/first-game.md'}
''')


def shares_packages():
    """Returns whether the project around this folder names Porpoise once for all its games."""
    file = project() / 'Cargo.toml'
    return LIBRARY in tomllib.loads(file.read_text()).get('workspace', {}).get('dependencies', {}) and is_in_project()


def public_source():
    """Returns what a Cargo.toml must say to get the same Porpoise as this copy on any computer, or nothing when only this computer has it.

    The command and the package must fit together. So it is the version on crates.io only while the packages here are the same as at that release."""
    git = ['git', '-C', ROOT]
    version = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
    if capture([*git, 'diff', '--quiet', f'v{version}', '--', 'crates']).returncode == 0:
        return f'"{version}"'
    if ADDRESS.removeprefix('https://github.com/') not in capture([*git, 'config', '--get-regexp', r'^remote\..*\.url$']).stdout:
        return None
    is_public = capture([*git, 'branch', '--remotes', '--contains', 'HEAD']).stdout.strip()
    commit = capture([*git, 'rev-parse', 'HEAD']).stdout.strip()
    return f'{{ git = "{ADDRESS}", rev = "{commit}" }}' if is_public else None


def make(folder, is_alone=True, source=None):
    shutil.copytree(TEMPLATE, folder)
    name = folder.name
    title = name.replace('-', ' ').title()
    for file in folder.rglob('*'):
        if file.suffix in ('.toml', '.rs', '.py', '.md'):
            file.write_text(file.read_text().replace('NAME', name).replace('TITLE', title))
    cargo = folder / 'Cargo.toml'
    if is_alone:
        text = cargo.read_text()
        if source:
            text = OWN_PACKAGE.sub(rf'\1 = {source}', text)
        cargo.write_text(text.replace('PORPOISE', str(CRATES / LIBRARY)) + '\n[workspace]\n')
        (folder / '.gitignore').write_text(IGNORED)
    else:
        text = OWN_PACKAGE.sub(r'\1.workspace = true', cargo.read_text())
        shares_lints = 'lints' in tomllib.loads((project() / 'Cargo.toml').read_text())['workspace']
        for file in INSTRUCTIONS:
            (folder / file).unlink()        # the project has its own
        cargo.write_text(text + '\n[lints]\nworkspace = true\n' if shares_lints else text)
