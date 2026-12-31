"""Compiles every example in the README, in docs and in the folders inside it. Below each example in docs there must be links to the functions that it calls. `--write` writes them.

A block that starts with ```rust is a few lines for `update`. A word after a comma says where else it belongs:

- `scene`: it stands alone.
- `tests`: a scene and its tests.
- `check`: a few lines of a test.
- `draw`: a few lines for `draw`.
- `build`: the game's `build.rs`. Only making-assets.md has one.
- `ignore`: it is not compiled, because it is only a piece or not for the console.

first-game.md is different: tool/tutorial.py follows it step by step in a new game.

A block that starts with ```blade is a view. With a name after a comma, the Rust examples can show it with `view_file!`. Without one, a scene with the values in VIEW_SCENE shows it.

`show=menu` at the end makes tool/doc_pictures.py take a screenshot of the example. `asset=level.txt` says that the text block before it is that file.
"""
import re
import shutil
import subprocess
import sys
from pathlib import Path

from new import make
from sample_calls import calls_in, known_entries, with_references
from tutorial import HOME as TUTORIAL
from tutorial import PAGE, Stuck, follow

ROOT = Path(__file__).resolve().parent.parent
HOME = ROOT / 'target' / 'docs-check'
ASSETS = ROOT / 'docs/assets'
MORE_NAMES = {'walk.png': 'star.png', 'tune.wav': 'coin.wav', 'speech.wav': 'coin.wav', 'step_1.wav': 'coin.wav', 'step_2.wav': 'coin.wav', 'step_3.wav': 'coin.wav', 'boulder.obj': 'rock.obj'}      # that the examples use
RECIPES = [ROOT / 'README.md', *sorted(set((ROOT / 'docs').rglob('*.md')) - {PAGE})]
VIEW_SCENE = '''#[derive(Default)]
struct Shown {{ lives: u32, music: bool, volume: i32, level: usize }}
impl Scene for Shown {{ fn view(&mut self, ui: &mut Ui) {{ view_file!(ui, "{name}"); }} }}
'''
LINES = '''fn example_{number}() {{
    #![allow(unused)]
    let (mut ship, mut score) = (vec2(0, 0), 0);
    {code}
}}'''
IN_TESTS = 'use porpoise::{cards::Slot, testing::*};\n'


def write_views(home):
    """Writes the views, and returns the scenes for those that no example shows."""
    (home / 'views').mkdir()
    scenes = []
    for file in RECIPES:
        for match in re.finditer(r'^```blade(?:,(\S+))?\n(.*?)^```', file.read_text(), re.M | re.S):
            name = match[1] or f'view-{len(scenes)}'
            (home / 'views' / f'{name}.blade').write_text(match[2])
            if not match[1]:
                scenes.append(module(f'view_{len(scenes)}', VIEW_SCENE.format(name=name)))
    return scenes


def blocks(file):
    for match in re.finditer(r'^```rust(?:,([^\s,]+)(\S*))?\n(.*?)^```', file.read_text(), re.M | re.S):
        if match[1] not in ('ignore', 'build'):
            yield match[1] or 'lines', match[3]


def module(name, code, first=''):
    return f'mod {name} {{\n    #![allow(unused)]\n    use porpoise::prelude::*;\n    use crate::*;\n{first}{code}\n}}\n'


def copy_assets(home):
    """Copies the images, sounds and models that the examples use."""
    shutil.copytree(ASSETS, home / 'assets', dirs_exist_ok=True)
    for name, source in MORE_NAMES.items():
        shutil.copy(ASSETS / source, home / 'assets' / name)


def write_build(home):
    """Copies the `build.rs` of making-assets.md, whose names the examples use, and the sheet for its font."""
    code, = re.findall(r'^```rust,build\n(.*?)^```', (ROOT / 'docs/making-assets.md').read_text(), re.M | re.S)
    (home / 'build.rs').write_text(code)
    shutil.copy(ROOT / 'tool/letters.gray', home)


def write():
    shutil.rmtree(HOME, ignore_errors=True)
    make(HOME)
    copy_assets(HOME)
    write_build(HOME)
    (HOME / 'assets/level.txt').write_text('#..#\n####\n')

    out = ['#![allow(dead_code)]\nuse porpoise::prelude::*;\nassets!();\n', *write_views(HOME)]
    recipes = [(kind, code) for file in RECIPES for kind, code in blocks(file)]
    for number, (kind, code) in enumerate(recipes):
        code = code.replace('use porpoise::prelude::*;\n', '').replace('assets!();\n', '')
        whole = kind == 'scene' or 'impl Scene' in code
        code = code if whole else LINES.format(number=number, code=code)
        in_test = kind in ('tests', 'check')
        out.append(('#[cfg(test)]\n' if in_test else '') + module(f'recipe_{number}', code, IN_TESTS if in_test else ''))
    (HOME / 'src/lib.rs').write_text('\n'.join(out))
    return len(recipes)


def references():
    """Yields each page of docs, and its text with the right links below the examples. The examples must compile already, and the game of the tutorial must be finished."""
    entries = known_entries()
    calls, = (lines for name, lines in calls_in(HOME).items() if name == 'lib.rs')
    starts = {int(number): line for line, text in enumerate((HOME / 'src/lib.rs').read_text().split('\n'), 1) for number in re.findall(r'^mod recipe_(\d+) \{$', text)}
    end = max(calls) + 1
    recipe = 0
    for file in RECIPES:
        numbers = []
        for kind in re.findall(r'^```rust(?:,([^\s,]+)\S*)?\n', file.read_text(), re.M):
            is_compiled = kind not in ('ignore', 'build')
            numbers.append(recipe if is_compiled else None)
            recipe += is_compiled

        def calls_of(number, numbers=numbers):
            if numbers[number] is None:
                return []
            first, last = starts[numbers[number]], starts.get(numbers[number] + 1, end)
            return [name for line in range(first, last) for name in calls.get(line, [])]

        if file.is_relative_to(ROOT / 'docs') and not file.is_relative_to(ROOT / 'docs/api'):
            yield file, with_references(file.read_text(), calls_of, entries, to_docs='../' * (len(file.relative_to(ROOT / 'docs').parts) - 1))
    yield PAGE, with_references(PAGE.read_text(), calls_of_tutorial(), entries)


def calls_of_tutorial():
    """The steps of the tutorial are pieces of one game. So a name in a step means what it means in the finished game."""
    game, = TUTORIAL.iterdir()
    names = {name for lines in calls_in(game).values() for line in lines.values() for name in line}

    return lambda number: names


def check_references(is_writing):
    old = [(file, text) for file, text in references() if file.read_text() != text]
    if is_writing:
        for file, text in old:
            file.write_text(text)
        print(f'Wrote the links below the examples of {len(old)} pages')
    elif old:
        sys.exit(f'The links below the examples are out of date: {", ".join(str(file.relative_to(ROOT)) for file, _ in old)}. Run python3 tool/check_docs.py --write')
    else:
        print('PASS each example has links to the functions that it calls')


def main():
    many = write()
    command = ['cargo', 'test', '-q', '--lib', '--target-dir', ROOT / 'target/docs-check-out']
    result = subprocess.run(command, cwd=HOME, capture_output=True, text=True)
    if result.returncode:
        print(result.stdout[-3000:], result.stderr[:8000])
        sys.exit('An example in the docs does not compile, or its test fails. The code is in target/docs-check/src/lib.rs')
    print(f'PASS {many} examples compile')
    try:
        print(f'PASS a new game passes its tests after each of {follow(PAGE)} parts of {PAGE.name}')
    except Stuck as problem:
        sys.exit(f'A reader gets stuck. {problem}')
    check_references(is_writing='--write' in sys.argv)


if __name__ == '__main__':
    main()
