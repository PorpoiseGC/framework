"""Compiles every example in the docs, so that none of them can go stale.

A block that starts with ```rust is a few lines from the middle of a game. After a comma it can say where it belongs instead: `in=update` and `in=draw` go into the game of first-game.md, `scene` stands by itself, `test` is a test of that game, `tests` has a scene and its tests, and `check` is a few lines from the middle of a test.

A block that starts with ```blade is a view. With a name after a comma, the Rust examples can show it with `view_file!`. Without one, it is shown by a scene with the values in VIEW_SCENE.
"""
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HOME = ROOT / 'target' / 'docs-check'
ASSETS = {
    'ship.png': 'star-catcher', 'star.png': 'star-catcher', 'coin.wav': 'star-catcher',
    'walk.png=star.png': 'star-catcher', 'tune.wav=coin.wav': 'star-catcher', 'boulder.obj=rock.obj': 'comet-courier',
    'rock.mtl': 'comet-courier', 'textures': 'comet-courier',
}
RECIPES = ('docs/how-do-i.md', 'docs/worlds.md', 'docs/apps.md', 'docs/views.md', 'docs/testing.md', 'README.md')
VIEW_SCENE = '''#[derive(Default)]
struct Shown {{ lives: u32, music: bool, volume: i32, level: usize }}
impl Scene for Shown {{ fn view(&mut self, ui: &mut Ui) {{ view_file!(ui, "{name}"); }} }}
'''
LINES = '''fn example_{number}() {{
    #![allow(unused)]
    let (mut ship, mut score) = (point(0, 0), 0);
    {code}
}}'''
IN_TESTS = 'use kit::{cards::Slot, testing::*};\n'


def write_views():
    """Returns the scenes for the views that no example shows."""
    (HOME / 'views').mkdir()
    scenes = []
    for file in RECIPES:
        for match in re.finditer(r'^```blade(?:,(\S+))?\n(.*?)^```', (ROOT / file).read_text(), re.M | re.S):
            name = match[1] or f'view-{len(scenes)}'
            (HOME / 'views' / f'{name}.blade').write_text(match[2])
            if not match[1]:
                scenes.append(module(f'view_{len(scenes)}', VIEW_SCENE.format(name=name)))
    return scenes


def blocks(file):
    for match in re.finditer(r'^```rust(?:,(\S+))?\n(.*?)^```', file.read_text(), re.M | re.S):
        yield match[1] or 'lines', match[2]


def module(name, code, first=''):
    return f'mod {name} {{\n    #![allow(unused)]\n    use kit::prelude::*;\n    use crate::*;\n{first}{code}\n}}\n'


def tutorial():
    """The pieces of first-game.md, put together as the reader would."""
    parts = {'update': '', 'draw': '', 'scene': '', 'test': ''}
    game = ''
    for where, code in blocks(ROOT / 'docs/first-game.md'):
        if where == 'lines':
            game = code
        else:
            parts[where.removeprefix('in=')] += code
    game = game.replace('self.ship.keep_on_screen();\n', 'self.ship.keep_on_screen();\n' + parts['update'])
    game = game.replace('draw(SHIP, self.ship);\n', 'draw(SHIP, self.ship);\n' + parts['draw'])
    tests = f'#[cfg(test)]\nmod tests {{\nuse super::*;\nuse kit::testing::*;\n{parts["test"]}}}\n'
    return module('first_game', game + parts['scene'] + tests)


def write():
    shutil.rmtree(HOME, ignore_errors=True)
    (HOME / 'src').mkdir(parents=True)
    (HOME / 'assets').mkdir()
    for names, game in ASSETS.items():
        name, _, source = names.partition('=')
        source = ROOT / 'games' / game / 'assets' / (source or name)
        (shutil.copytree if source.is_dir() else shutil.copy)(source, HOME / 'assets' / name)
    (HOME / 'assets/level.txt').write_text('#..#\n####\n')
    shutil.copy(ROOT / 'template/build.rs', HOME)
    cargo = (ROOT / 'template/Cargo.toml').read_text().replace('NAME', 'docs-check')
    cargo = re.sub(r'(\w+)\.workspace = true', lambda m: {'version': 'version = "0.1.0"', 'edition': 'edition = "2024"'}[m[1]], cargo, count=2)
    cargo = cargo.replace('kit.workspace = true', f'kit = {{ path = "{ROOT}/kit" }}')
    cargo = cargo.replace('kit-build.workspace = true', f'kit-build = {{ path = "{ROOT}/kit-build" }}')
    (HOME / 'Cargo.toml').write_text(cargo.split('[lints]')[0] + '\n[workspace]\n')

    out = ['#![allow(dead_code)]\nuse kit::prelude::*;\nassets!();\n', tutorial(), *write_views()]
    recipes = [(kind, code) for file in RECIPES for kind, code in blocks(ROOT / file)]
    for number, (kind, code) in enumerate(recipes):
        code = code.replace('use kit::prelude::*;\n', '').replace('assets!();\n', '')
        whole = kind == 'scene' or 'impl Scene' in code
        code = code if whole else LINES.format(number=number, code=code)
        in_test = kind in ('tests', 'check')
        out.append(('#[cfg(test)]\n' if in_test else '') + module(f'recipe_{number}', code, IN_TESTS if in_test else ''))
    (HOME / 'src/lib.rs').write_text('\n'.join(out))
    return len(recipes) + 1


def main():
    many = write()
    command = ['cargo', 'test', '-q', '--lib', '--target-dir', ROOT / 'target/docs-check-out']
    result = subprocess.run(command, cwd=HOME, capture_output=True, text=True)
    if result.returncode:
        print(result.stdout[-3000:], result.stderr[:8000])
        sys.exit('An example in the docs does not work. The code is in target/docs-check/src/lib.rs')
    print(f'PASS {many} examples compile, and the test of the first game passes')


if __name__ == '__main__':
    main()
