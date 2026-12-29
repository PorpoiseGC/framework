"""Writes docs/api from the comments in Porpoise's code. `--check` only says whether the pages are out of date.

Rust itself reads the code and lists everything public with its comment. This decides which page each thing goes on, and leaves out what a game has no use for. A comment starts with `///` and stands above the thing it is about; `//!` at the top of a file introduces the page.
"""
import ast
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HOME = ROOT / 'docs/api'
TARGET = ROOT / 'target/api-docs'
MADE = '<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->\n\n'
NOT_COMPILED = '```rust,ignore\n'

# Each page: its file, its title, the files it is made from, and the names that games do not need.
PAGES = [
    ('scenes', 'Scenes', ['scene/mod.rs'], 'Scenes Entry'),
    ('controllers', 'Controllers', ['input.rs'], 'Inputs was'),
    ('menus', 'Menus', ['menu.rs'], ''),
    ('views', 'Views', ['view/mod.rs', 'view/focus.rs'], ''),
    ('words', 'Words', ['graphics/text.rs'], 'Letter Pen letter chosen_font write lines small_words log'),
    ('shapes', 'Shapes and the whole picture', ['graphics/shapes.rs'], ''),
    ('colors', 'Colors', ['graphics/color.rs'], ''),
    ('pictures', 'Pictures', ['graphics/mod.rs', 'graphics/image.rs', 'graphics/canvas.rs', 'graphics/billboard.rs', 'graphics/particles.rs'], 'Drawable Billboard'),
    ('models', 'Models', ['graphics/model.rs', 'graphics/hit.rs', 'graphics/morph.rs'], 'Shape Colors Poses hit_on seen_from'),
    ('meshes', 'Meshes', ['graphics/mesh.rs'], ''),
    ('camera', 'Camera and light', ['graphics/camera.rs', 'graphics/antialias.rs'], 'View Light Antialias of'),
    ('sound', 'Sound', ['sound/mod.rs', 'sound/looping_sound.rs', 'sound/stream.rs'], 'Channel Start Voices late silence'),
    ('saving', 'Saving', ['storage/save.rs', 'storage/saveable.rs'], 'Store Label Setting read look tell write'),
    ('files', 'Files on an SD card', ['storage/files.rs'], ''),
    ('memory-cards', 'Memory cards', ['storage/cards.rs'], ''),
    ('network', 'Network', ['net/mod.rs'], ''),
    ('programs', 'Other programs', ['storage/programs.rs'], ''),
    ('grids', 'Grids', ['grid.rs'], ''),
    ('numbers', 'Numbers, places and chance', ['math/number.rs', 'math/vec2.rs', 'math/vec3.rs', 'math/matrix.rs', 'random.rs', 'list.rs'], 'Range Number'),
    ('testing', 'Testing', ['testing/mod.rs', 'testing/on_the_mac.rs', 'testing/world.rs', 'testing/hands.rs', 'testing/look.rs', 'testing/expect.rs'], ''),
]
OTHER_PLACE = {'log': 'scenes', 'assets': 'pictures', 'it': 'testing', 'view': 'views', 'view_file': 'views'}
SAME_AS = {'Sprite': 'Image'}     # so that the same twenty things are not listed twice
WITHOUT_FIELDS = {'Image', 'Model', 'Sound', 'Font', 'Port'}


def read_code():
    """Everything in Porpoise, as Rust sees it."""
    command = ['cargo', 'rustdoc', '-q', '-p', 'porpoise', '--lib', '--target-dir', TARGET, '--', '-Z', 'unstable-options', '--output-format', 'json']
    result = subprocess.run(command, cwd=ROOT, env=os.environ | {'RUSTC_BOOTSTRAP': '1'}, capture_output=True, text=True)
    if result.returncode:
        sys.exit(result.stderr[-4000:])
    return json.loads((TARGET / 'doc/porpoise.json').read_text())['index']


def kind_of(item):
    return next(iter(item['inner']))


def type_name(kind):
    """A type in words, only for the few functions that a macro in Porpoise writes."""
    if kind is None:
        return ''
    (what, inner), = kind.items()
    if what == 'resolved_path':
        return inner['path'].split('::')[-1]
    if what in ('primitive', 'generic'):
        return inner
    if what == 'impl_trait':
        return 'impl ' + inner[0]['trait_bound']['trait']['path']
    return '…'


def signature(item):
    """The line that declares it, as it stands in the code."""
    lines = (ROOT / item['span']['filename']).read_text().split('\n')
    (first, column), (last, _) = item['span']['begin'], item['span']['end']
    code = '\n'.join([' ' * (column - 1) + lines[first - 1][column - 1:], *lines[first:last]])
    indent = len(code) - len(code.lstrip())
    code = '\n'.join(line[indent:] for line in code.split('\n'))
    kind = kind_of(item)
    if kind == 'function':
        if not re.match(r'(pub |const |fn )', code):
            sig = item['inner']['function']['sig']
            inputs = ', '.join('self' if name == 'self' else f'{name}: {type_name(what)}' for name, what in sig['inputs'])
            output = type_name(sig['output'])
            return f'fn {item["name"]}({inputs})' + (f' -> {output}' if output else '')
        code = re.split(r'\s*(?:\{|;)\s*(?:\n|$|\})', code + '\n')[0]
        return code.split(' {\n')[0].removeprefix('pub ')
    if kind in ('constant', 'static'):
        return code.removeprefix('pub ').rstrip(';')
    if kind == 'struct':
        return fields(item['name'], code)
    if kind == 'enum':
        return code.removeprefix('pub ')
    return code.split(' {')[0].removeprefix('pub ')


def fields(name, code):
    """A struct with what is public in it."""
    head, brace, body = code.removeprefix('pub ').partition(' {')
    shown = [line for line in body.split('\n') if re.match(r'\s+(pub \w|///)', line)]
    while shown and shown[-1].strip().startswith('///'):
        shown.pop()
    if not brace or name in WITHOUT_FIELDS or not any('pub ' in line for line in shown):
        return ''
    kept = [line for number, line in enumerate(shown) if 'pub ' in line or (number + 1 < len(shown))]
    return head + ' {\n' + '\n'.join(line.replace('pub ', '', 1) for line in kept) + '\n}'


def entry(item, level, macro=False):
    code = '' if macro else signature(item)
    words = (item['docs'] or '').strip()
    out = f'{"#" * level} `{item["name"]}{"!" if macro else ""}`\n\n'
    if words:
        out += words.replace('```ignore', '```rust,ignore') + '\n\n'
    return out + (f'{NOT_COMPILED}{code}\n```\n\n' if code else '')


def members(index, item):
    """What can be done with a type, in the order of the code. What comes from a trait of Rust itself is left out."""
    kind = kind_of(item)
    if kind == 'trait':
        found = [index[str(number)] for number in item['inner']['trait']['items']]
    else:
        impls = (index[str(number)]['inner']['impl'] for number in item['inner'][kind]['impls'] if str(number) in index)
        found = [index[str(number)] for impl in impls if not impl['trait'] and not impl['blanket_impl'] for number in impl['items']]
        found = [one for one in found if one['visibility'] == 'public']
    hidden = [one for one in found if '#[doc(hidden)]' in str(one['attrs'])]
    found = [one for one in found if kind_of(one) == 'function' and one not in hidden]
    return sorted(found, key=lambda one: (one['span']['filename'], one['span']['begin']))


def constants(items):
    """Many short ones in a row are a table."""
    out = '| Name | |\n|---|---|\n'
    for item in items:
        out += f'| `{item["name"]}` | {(item["docs"] or signature(item).split(" = ")[-1]).strip()} |\n'
    return out + '\n'


def macros_of_other_crate():
    """`it!` and its friends live in porpoise-macros, where Rust lists them apart from Porpoise."""
    code = (ROOT / 'crates/porpoise-macros/src/lib.rs').read_text()
    for words, name in re.findall(r'((?:^///.*\n)+)#\[proc_macro\]\npub fn (\w+)', code, re.M):
        yield {'name': name, 'docs': re.sub(r'^/// ?', '', words, flags=re.M)}


def page(index, name, title, files, leave_out):
    paths = [f'crates/porpoise/src/{file}' for file in files if (ROOT / 'crates/porpoise/src' / file).exists()]
    if not paths:
        return None
    leave_out = set(leave_out.split())
    top_kinds = ('function', 'struct', 'enum', 'trait', 'constant', 'macro')
    inside = {str(number) for item in index.values() for number in item['inner'].get('impl', item['inner'].get('trait', {})).get('items', [])}
    items = [
        item for number, item in index.items()
        if item['crate_id'] == 0 and item['span'] and item['span']['filename'] in paths and number not in inside
        and kind_of(item) in top_kinds and item['name'] not in leave_out and (item['visibility'] == 'public' or kind_of(item) == 'macro')
    ]
    items = [item for item in items if OTHER_PLACE.get(item['name'], name) == name]
    items += [item for item in index.values() if kind_of(item) == 'macro' and OTHER_PLACE.get(item['name']) == name and item not in items]
    items.sort(key=lambda item: (paths.index(item['span']['filename']) if item['span']['filename'] in paths else 99, item['span']['begin']))
    items = list({(item['name'], kind_of(item)): item for item in items}.values())

    first = re.findall(r'^//! ?(.*)$', (ROOT / paths[0]).read_text(), re.M)
    intro = '\n'.join(first).split('\n\n')[0]
    made_from = ', '.join(f'[`{path}`](../../{path})' for path in paths)
    out = f'{MADE}# {title}\n\n{intro}\n\nFrom {made_from}.\n\n'
    for macro in macros_of_other_crate():
        if OTHER_PLACE.get(macro['name']) == name:
            out += entry(macro, 2, macro=True)
    by_name = {item['name']: item for item in items}
    plain = [item for item in items if kind_of(item) == 'constant']
    for item in items:
        if item in plain:
            continue
        out += entry(item, 2, macro=kind_of(item) == 'macro')
        if kind_of(item) in ('struct', 'enum', 'trait'):
            known = {member['name'] for member in members(index, by_name[SAME_AS[item['name']]])} if item['name'] in SAME_AS else set()
            if known:
                out += f'It has everything that `{SAME_AS[item["name"]]}` has, apart from its size and `frame`.\n\n'
            for member in members(index, item):
                if member['name'] not in leave_out | known:
                    out += entry(member, 3)
    if plain:
        out += '## Constants\n\n' + constants(plain)
    return out.rstrip() + '\n'


SCRIPT_FUNCTIONS = 'press push_stick wait_seconds wait_frames see dont_see wait_scene wait_paused tap tilt_stick pull_trigger match_screenshot'.split()


def script_page():
    """What a script in Dolphin can do. It is Python, so Python reads it."""
    code = (ROOT / 'tool/game_session.py').read_text()
    methods = {node.name: node for kind in ast.parse(code).body if getattr(kind, 'name', '') == 'GameSession' for node in kind.body if isinstance(node, ast.FunctionDef)}
    out = f'{MADE}# Script functions\n\nWhat a [script in Dolphin](../scripts.md) can do with `gc`.\n\nFrom [`tool/game_session.py`](../../tool/game_session.py).\n\n'
    for name in SCRIPT_FUNCTIONS:
        arguments = ast.unparse(methods[name].args).removeprefix('self, ').removeprefix('self')
        out += f'## `{name}`\n\n{ast.get_docstring(methods[name])}\n\n```python\ngc.{name}({arguments})\n```\n\n'
    return out + 'Scripts run on gcdev, so its own functions work too: `step`, `shot`, `hold`, `release`, `stick`, `trigger`, `match`, `expect`, `value`, `wait_value` and `wait_log`. They are in the docs of gcdev.\n'


def pages(index):
    made = {f'{name}.md': page(index, name, title, files, leave_out) for name, title, files, leave_out in PAGES}
    made = {file: text for file, text in made.items() if text} | {'scripts.md': script_page()}
    titles = {f'{name}.md': title for name, title, *_ in PAGES} | {'scripts.md': 'Script functions'}
    listed = ''.join(f'- [{titles[file]}]({file})\n' for file in made)
    intro = 'Every function, type and macro that a game can use, made from the comments in the code. To learn how things go together, read the other pages first; come here to look something up.\n\nEverything here is ready after `use porpoise::prelude::*;`, except where a name starts with its module, such as `porpoise::net::fetch`. Tests start with `use porpoise::testing::*;`.'
    return {'README.md': f'{MADE}# API reference\n\n{intro}\n\n{listed}', **made}


def main():
    made = pages(read_code())
    known = {file.name: file.read_text() for file in HOME.glob('*.md')}
    if '--check' in sys.argv:
        old = sorted(name for name in made.keys() | known.keys() if made.get(name) != known.get(name))
        if old:
            sys.exit(f'docs/api is out of date: {", ".join(old)}. Run python3 tool/api_docs.py')
        print(f'PASS docs/api is as the code is, {len(made)} pages')
        return
    HOME.mkdir(exist_ok=True)
    for name in known.keys() - made.keys():
        (HOME / name).unlink()
    for name, text in made.items():
        (HOME / name).write_text(text)
    print(f'Made {len(made)} pages in docs/api')


if __name__ == '__main__':
    main()
