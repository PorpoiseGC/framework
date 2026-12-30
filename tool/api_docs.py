"""Writes docs/api from the doc comments in Porpoise's code. `--check` only says whether the pages are out of date.

rustdoc reads the code and lists everything public with its comment. tool/api_pages.py says on which page and in which group each name stands. A public name without a place there is an error.

docs/writing.md says what a comment looks like. Its examples start with ```ignore, because they are not whole programs. The page leaves that word out, and tool/check_docs.py compiles them."""
import ast
import json
import os
import re
import subprocess
import sys
from pathlib import Path

from anchors import Anchors
from api_pages import NOT_REWRITTEN, PAGES, SCRIPTS

ROOT = Path(__file__).resolve().parent.parent
HOME = ROOT / 'docs/api'
SOURCE = 'crates/porpoise/src'
C_FUNCTIONS = 'Find a function of GX'
TARGET = ROOT / 'target/api-docs'
MADE = '<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->\n\n'
TOP_KINDS = ('function', 'struct', 'enum', 'trait', 'constant', 'macro')
OTHER_PLACE = {'log': 'scenes', 'assets': 'pictures', 'it': 'testing', 'view': 'views', 'view_file': 'views'}
SAME_AS = {'Sprite': 'Image'}     # list the methods of these two only once
SECTIONS = ('Errors', 'Panics', 'Safety', 'Examples')      # in this order, after the rest of the text
CONSTANTS = 'CONSTANTS'     # in a group: a table with all constants of the page


class Problem(Exception):
    """The pages cannot be made. The message says why."""


def read_code():
    """Returns what rustdoc says about all of Porpoise."""
    command = ['cargo', 'rustdoc', '-q', '-p', 'porpoise', '--lib', '--target-dir', TARGET, '--', '-Z', 'unstable-options', '--output-format', 'json']
    result = subprocess.run(command, cwd=ROOT, env=os.environ | {'RUSTC_BOOTSTRAP': '1'}, capture_output=True, text=True)
    if result.returncode:
        sys.exit(result.stderr[-4000:])
    return Code(json.loads((TARGET / 'doc/porpoise.json').read_text()))


def kind_of(item):
    return next(iter(item['inner']))


class Code:
    """What rustdoc listed, and the path by which a game imports each item."""

    def __init__(self, listed):
        self.index = listed['index']
        self.paths = {}
        root = str(listed['root'])
        self.find_paths(root, 'porpoise', without=('porpoise::testing',))     # a test and a game can use the same type, and the page shows the game's path
        self.find_paths(root, 'porpoise')
        prelude = next(item for item in self.index.values() if kind_of(item) == 'module' and self.paths.get(str(item['id'])) == 'porpoise::prelude')
        self.prelude = {str(item['id']) for item in self.inside(prelude)}

    def get(self, number):
        return self.index.get(str(number))

    def inside(self, module):
        """Returns the public items of a module, also those that it exports from elsewhere."""
        for number in module['inner']['module']['items']:
            item = self.get(number)
            if not item or item['visibility'] != 'public' and kind_of(item) != 'macro':
                continue
            if kind_of(item) != 'use':
                yield item
                continue
            target = self.get(item['inner']['use']['id'])
            if target and item['inner']['use']['is_glob']:
                yield from self.inside(target) if kind_of(target) == 'module' else ()
            elif target:
                yield target

    def find_paths(self, root, path, without=()):
        """Finds the shortest path that a game can write for each item."""
        waiting, been = [(self.index[root], path)], {root}
        while waiting:
            module, path = waiting.pop(0)
            for item in self.inside(module):
                number, name = str(item['id']), f'{path}::{item["name"]}'
                if name in without:
                    continue
                self.paths.setdefault(number, name)
                if kind_of(item) == 'module' and number not in been:
                    been.add(number)
                    waiting.append((item, name))

    def import_of(self, item):
        """Returns the `use` line for this item, or nothing when the prelude has it."""
        number = str(item.get('id'))
        path = self.paths.get(number)
        if not path or number in self.prelude or path.startswith('porpoise::testing::') or kind_of(item) == 'macro':
            return ''
        return f'use {path};\n\n'

    def members(self, item):
        """Returns the methods of a type, in the order of the code, without those of Rust's own traits."""
        kind = kind_of(item)
        if kind == 'trait':
            found = [self.get(number) for number in item['inner']['trait']['items']]
        elif kind in ('struct', 'enum'):
            impls = [self.get(number)['inner']['impl'] for number in item['inner'][kind]['impls'] if self.get(number)]
            found = [self.get(number) for impl in impls if not impl['trait'] and not impl['blanket_impl'] for number in impl['items']]
            found = [one for one in found if one['visibility'] == 'public']
        else:
            return []
        found = [one for one in found if kind_of(one) == 'function' and '#[doc(hidden)]' not in str(one['attrs'])]
        return sorted(found, key=lambda one: (one['span']['filename'], one['span']['begin']))

    def parts(self, item):
        """Returns the variants of an enum, or the public fields of a struct."""
        inner = item['inner'].get(kind_of(item))
        if kind_of(item) == 'enum':
            return [self.get(number) for number in inner['variants']]
        if kind_of(item) == 'struct' and 'plain' in inner['kind']:
            return [field for number in inner['kind']['plain']['fields'] if (field := self.get(number)) and field['visibility'] == 'public']
        return []


# ---- one entry ----

def type_name(kind):
    """Returns a type as text. Only the few functions that a macro in Porpoise writes need this."""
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


def code_of(item):
    """Returns the lines that declare an item, without the indentation."""
    lines = (ROOT / item['span']['filename']).read_text().split('\n')
    (first, column), (last, _) = item['span']['begin'], item['span']['end']
    code = '\n'.join([' ' * (column - 1) + lines[first - 1][column - 1:], *lines[first:last]])
    indent = len(code) - len(code.lstrip())
    return '\n'.join(line[indent:] for line in code.split('\n'))


def signature(item):
    """Returns the declaration of an item, as it is in the code."""
    code = code_of(item)
    if kind_of(item) == 'function':
        if not re.match(r'(pub |const |fn )', code):
            sig = item['inner']['function']['sig']
            inputs = ', '.join('self' if name == 'self' else f'{name}: {type_name(what)}' for name, what in sig['inputs'])
            output = type_name(sig['output'])
            return f'fn {item["name"]}({inputs})' + (f' -> {output}' if output else '')
        code = re.split(r'\s*(?:\{|;)\s*(?:\n|$|\})', code + '\n')[0]
    elif kind_of(item) in ('constant', 'static'):
        code = code.rstrip(';')
    return re.split(r' \{|;$|\(pub', code)[0].removeprefix('pub ')


def type_of_field(field):
    """Returns a field as the code declares it: `stick: Vec2`."""
    return code_of(field).partition(':')[2].strip().rstrip(',')


def sections(docs):
    """Splits a comment into its text and the parts below its headings."""
    first, *rest = re.split(r'^# (\w+)\n', docs, flags=re.M)
    named = dict(zip(rest[::2], rest[1::2]))
    if unknown := named.keys() - set(SECTIONS):
        raise Problem(f'a comment has the heading "{unknown.pop()}". Possible are {", ".join(SECTIONS)}')
    return first.strip(), {name: named[name].strip() for name in SECTIONS if name in named}


def labelled(below):
    """Returns the sections of a comment with a bold label in place of each heading."""
    return ''.join(f'**{"Example" if name == "Examples" else name}**\n\n{text}\n\n' for name, text in below.items())


def first_sentence(docs):
    paragraph = docs.strip().split('\n\n')[0].split('\n```')[0].replace('\n', ' ')
    return re.split(r'(?<=[.!?]) (?=[A-Z`])', paragraph)[0]


class Entry:
    """An item with a heading of its own: a function, a type, a macro or a method."""

    def __init__(self, code, item, owner=None):
        self.code, self.item, self.owner = code, item, owner
        self.is_macro = kind_of(item) == 'macro' if 'inner' in item else True
        self.name = (f'{owner["name"]}::' if owner else '') + item['name'] + ('!' if self.is_macro else '')
        self.docs = (item['docs'] or '').strip()
        self.anchor = ''

    def text(self, link, hidden):
        out = f'{"####" if self.owner else "###"} `{self.name}`\n\n'
        if not self.is_macro:
            out += f'```rust,ignore\n{"" if self.owner else self.code.import_of(self.item)}{signature(self.item)}\n```\n\n'
        words, below = sections(self.docs)
        out += f'{words}\n\n' if words else ''
        if self.owner and kind_of(self.owner) == 'trait' and self.item['inner']['function']['has_body']:
            out += 'This function is optional.\n\n'
        out += '' if self.is_macro else self.parts(link, hidden)
        out += labelled(below)
        return link(out, self.item.get('links') or {})

    def parts(self, link, hidden):
        """Returns the variants of an enum or the fields of a struct as a table."""
        parts = [part for part in self.code.parts(self.item) if f'{self.item["name"]}.{part["name"]}' not in hidden]
        if not parts:
            return ''
        is_enum = kind_of(self.item) == 'enum'
        if not any(part['docs'] for part in parts):
            return ('Values: ' if is_enum else 'Fields: ') + ', '.join(f'`{part["name"]}`' + ('' if is_enum else f' (`{type_of_field(part)}`)') for part in parts) + '.\n\n'
        rows = [[f'`{part["name"]}`', *([] if is_enum else [f'`{type_of_field(part)}`']), link(one_line(part['docs']), part.get('links') or {})] for part in parts]
        return table(['Value', 'Meaning'] if is_enum else ['Field', 'Type', 'Meaning'], rows)


def one_line(docs):
    return ' '.join((docs or '').split())


def table(head, rows):
    lines = [head, ['---'] * len(head), *rows]
    return '\n'.join('| ' + ' | '.join(cell.replace('|', '\\|') for cell in line) + ' |' for line in lines) + '\n\n'


# ---- one page ----

class Made:
    """A page with its entries in groups. The text is written later, because a link needs the headings of all pages."""

    def __init__(self, page, groups, constants, sources, intro, links):
        self.page, self.groups, self.constants, self.sources, self.intro, self.links = page, groups, constants, sources, intro, links
        anchors = Anchors()
        anchors.add(page.title)
        self.group_anchors = {}
        for name, entries in groups.items():
            self.group_anchors[name] = anchors.add(name)
            for entry in entries:
                entry.anchor = anchors.add(entry.name)

    def text(self, link):
        guide, file = self.page.guide
        out = f'{MADE}# {self.page.title}\n\n{link(self.intro, self.links)}\n\n{self.where()}New to this? Read [{guide}](../{file}) first.\n\n'
        for name, entries in self.groups.items():
            rows = [[f'[`{entry.name}`](#{entry.anchor})', link(first_sentence(entry.docs), entry.item.get('links') or {})] for entry in entries]
            out += table([name, ''], rows or [[f'[Constants](#{self.group_anchors[name]})', 'Each with its value.']])
        for name, entries in self.groups.items():
            out += f'## {name}\n\n'
            out += ''.join(entry.text(link, self.page.hidden.split()) for entry in entries)
            if not entries:
                out += table(['Name', 'Red, green and blue, or meaning'], [[f'`{item["name"]}`', one_line(item['docs']) or signature(item).split(' = ')[-1]] for item in self.constants])
        out += self.c_functions()
        made_from = ', '.join(f'[`{path}`](../../{path})' for path in self.sources)
        return f'{out}Made from {made_from}.\n'

    def c_functions(self):
        """Returns a table from the names in C to those in Rust, from the lines of the comments that start with `In C:`."""
        found = {}
        for entry in (entry for entries in self.groups.values() for entry in entries):
            for line in re.findall(r'^In C: (.+)$', entry.docs, re.M):
                for name in re.findall(r'`(\w+)`', line):
                    found.setdefault(name, []).append(f'[`{entry.name}`](#{entry.anchor})')
        rows = [[f'`{name}`', ', '.join(found[name])] for name in sorted(found)]
        return f'## {C_FUNCTIONS}\n\n' + table(['In C', 'In Rust'], rows) if rows else ''

    def where(self):
        """Says how a game imports the names on this page."""
        entries = [entry for group in self.groups.values() for entry in group if not entry.owner and not entry.is_macro]
        if self.page.file == 'testing':
            return 'Start your test file with `use porpoise::testing::*;`. '
        if self.page.file == 'scripts':
            return ''
        outside = [entry for entry in entries if entry.code.import_of(entry.item)]
        if not outside:
            return 'Included in `porpoise::prelude`. '
        if len(outside) == len(entries):
            return 'Not included in `porpoise::prelude`: each entry shows the `use` line that it needs. '
        return 'Included in `porpoise::prelude`, except for the entries that show a `use` line. '


def macros_of_other_crate():
    """Returns `it!` and the other macros of porpoise-macros, which rustdoc lists apart from Porpoise."""
    code = (ROOT / 'crates/porpoise-macros/src/lib.rs').read_text()
    for words, name in re.findall(r'((?:^///.*\n)+)#\[proc_macro\]\npub fn (\w+)', code, re.M):
        yield {'name': name, 'docs': re.sub(r'^/// ?', '', words, flags=re.M)}


def items_of(code, page, sources):
    """Returns every public item that belongs on this page."""
    inside = {str(number) for item in code.index.values() for number in item['inner'].get('impl', item['inner'].get('trait', {})).get('items', [])}
    for number, item in code.index.items():
        if item['crate_id'] != 0 or not item['span'] or number in inside or kind_of(item) not in TOP_KINDS:
            continue
        is_public = item['visibility'] == 'public' or kind_of(item) == 'macro'
        is_here = OTHER_PLACE.get(item['name'], page.file) == page.file and item['span']['filename'] in sources or OTHER_PLACE.get(item['name']) == page.file and kind_of(item) == 'macro'
        if is_public and is_here and item['name'] not in page.hidden.split():
            yield item
    yield from (macro for macro in macros_of_other_crate() if OTHER_PLACE.get(macro['name']) == page.file)


def make(code, page):
    sources = [f'{SOURCE}/{file}' for file in page.sources]
    entries = {}
    constants = []
    for item in items_of(code, page, sources):
        if 'inner' in item and kind_of(item) == 'constant':
            constants.append(item)
        else:
            entry = Entry(code, item)
            entries[entry.name] = entry
    constants.sort(key=lambda item: item['span']['begin'])
    planned = [name for names in page.groups.values() for name in names.split() if name != CONSTANTS]
    if missing := entries.keys() - set(planned):
        raise Problem(f'tool/api_pages.py has no place for {", ".join(sorted(missing))} on the page {page.file}')
    if gone := set(planned) - entries.keys():
        raise Problem(f'tool/api_pages.py has {", ".join(sorted(gone))} on the page {page.file}, and the code does not')
    if constants and CONSTANTS not in ' '.join(page.groups.values()):
        raise Problem(f'the page {page.file} needs a group for its constants')
    groups = {}
    for title, names in page.groups.items():
        groups[title] = [] if names == CONSTANTS else [one for name in names.split() for one in with_methods(code, page, entries, name)]
    module = next((item for item in code.index.values() if kind_of(item) == 'module' and item['span'] and item['span']['filename'] == sources[0]), {})
    # A page that is not rewritten yet shows only the first paragraph of its introduction.
    words, below = sections((module.get('docs') or f'{page.title}.').strip())
    intro = f'{words}\n\n{labelled(below)}'.strip()
    intro = intro.split('\n\n')[0] if page.file in NOT_REWRITTEN else intro
    return Made(page, groups, constants, sources, intro, module.get('links') or {})


def with_methods(code, page, entries, name):
    """Returns the entry of a type, and those of its methods after it."""
    entry = entries[name]
    yield entry
    if entry.is_macro:
        return
    hidden = page.hidden.split()
    known = set()
    if name in SAME_AS:
        known = {member['name'] for member in code.members(entries[SAME_AS[name]].item)}
        entry.docs += f'\n\nIt has every method of `{SAME_AS[name]}`, apart from `width`, `height` and `frame`.'
    for member in code.members(entry.item):
        if member['name'] not in known and member['name'] not in hidden:
            yield Entry(code, member, entry.item)


def script_page():
    """Makes the page of the script functions, from the docstrings in tool/game_session.py."""
    code = (ROOT / 'tool/game_session.py').read_text()
    methods = {node.name: node for kind in ast.parse(code).body if getattr(kind, 'name', '') == 'GameSession' for node in kind.body if isinstance(node, ast.FunctionDef)}
    out = f'{MADE}# Script functions\n\nPlay a game from a Python script in Dolphin: each function belongs to `gc`.\n\nNew to this? Read [Scripts in Dolphin](../scripts.md) first.\n\n'
    for title, names in SCRIPTS.items():
        out += table([title, ''], [[f'[`{name}`](#{name})', first_sentence(ast.get_docstring(methods[name]))] for name in names.split()])
    for title, names in SCRIPTS.items():
        out += f'## {title}\n\n'
        for name in names.split():
            arguments = ast.unparse(methods[name].args).removeprefix('self, ').removeprefix('self')
            out += f'### `{name}`\n\n```python\ngc.{name}({arguments})\n```\n\n{ast.get_docstring(methods[name])}\n\n'
    return out + 'Scripts run on gcdev, so its own functions work too: `step`, `shot`, `hold`, `release`, `stick`, `trigger`, `match`, `expect`, `value`, `wait_value` and `wait_log`. They are in the docs of gcdev.\n\nMade from [`tool/game_session.py`](../../tool/game_session.py).\n'


# ---- all pages ----

def pages(code):
    made = [make(code, page) for page in PAGES]
    places = {str(entry.item['id']): (one.page.file, entry.anchor) for one in made for group in one.groups.values() for entry in group if 'id' in entry.item}

    def linker(file):
        """Returns a function that turns rustdoc's [`name`] and [`name`](Type::name) into a link to its entry, or into code when it has none."""
        def link(text, links):
            def place(match):
                page, anchor = places.get(str(links.get(match[2] or f'`{match[1]}`')), (None, None))
                if not page:
                    return f'`{match[1]}`'
                return f'[`{match[1]}`]({"" if page == file else page + ".md"}#{anchor})'
            return re.sub(r'\[`([^`\]]+)`\](?:\((\w+(?:::\w+)+)\)|(?![(\[]))', place, text)
        return link

    texts = {f'{one.page.file}.md': examples(one.page.file, one.text(linker(one.page.file))) for one in made} | {'scripts.md': script_page()}
    rows = [[f'[{one.page.title}]({one.page.file}.md)', ', '.join(group[0].lower() + group[1:] for group in one.groups)] for one in made]
    rows.append(['[Script functions](scripts.md)', 'play the game from a script'])
    intro = 'Look up a function, type or macro here. To learn how to use them together, read the [guides](../../README.md#read-on).\n\nMost names are ready after `use porpoise::prelude::*;`. An entry that needs another line shows it, such as `use porpoise::input::player;`. Tests also start with `use porpoise::testing::*;`.'
    return {'README.md': f'{MADE}# API reference\n\n{intro}\n\n{table(["Page", "What you can do"], rows)}'.rstrip() + '\n', **texts}, list(problems(made))


def examples(file, text):
    """The examples of a rewritten page are compiled by tool/check_docs.py."""
    return text.replace('```ignore', '```rust,ignore' if file in NOT_REWRITTEN else '```rust')


def problems(made):
    """Finds what a rewritten page may not have. docs/writing.md has the rules for comments."""
    for one in made:
        if one.page.file in NOT_REWRITTEN:
            continue
        for entry in (entry for group in one.groups.values() for entry in group):
            at = f'docs/api/{one.page.file}.md, `{entry.name}`'
            if not entry.docs:
                yield f'{at}: it has no comment'
            elif len(first_sentence(entry.docs).split()) > 20:
                yield f'{at}: the first sentence has more than 20 words'
            elif not entry.is_macro and kind_of(entry.item) == 'function' and '-> Option' in signature(entry.item) and '`None`' not in entry.docs:
                yield f'{at}: the comment does not say when it returns `None`'
            for part in entry.code.parts(entry.item) if not entry.is_macro else ():
                if not part['docs']:
                    yield f'{at}: `{part["name"]}` has no comment'


def main():
    try:
        made, wrong = pages(read_code())
    except Problem as problem:
        sys.exit(str(problem))
    if wrong:
        sys.exit('\n'.join(wrong))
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
