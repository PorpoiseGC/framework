"""`kit new NAME`: a small game that already works, to change into your own."""
import re
import shutil

from workspace import GAMES, ROOT

TEMPLATE = ROOT / 'template'


def make(name):
    if not re.fullmatch(r'[a-z][a-z0-9]*(-[a-z0-9]+)*', name):
        raise SystemExit(f'"{name}" cannot be a name. Use small letters, digits and dashes, such as moon-lander')
    if name in ('kit', 'kit-macros', 'kit-build', 'core', 'alloc', 'std', 'test'):
        raise SystemExit(f'{name} is taken. Choose another name')
    home = GAMES / name
    if home.exists():
        raise SystemExit(f'games/{name} is there already')
    shutil.copytree(TEMPLATE, home)
    title = name.replace('-', ' ').title()
    for file in home.rglob('*'):
        if file.suffix in ('.toml', '.rs', '.py'):
            file.write_text(file.read_text().replace('NAME', name).replace('TITLE', title))
    return home


def new_command(arguments):
    name = arguments.name
    make(name)
    print(f'''games/{name} is ready.

  ./kit.sh play {name}    play it, and change src/lib.rs while it runs
  ./kit.sh test {name}    run its tests
''')
