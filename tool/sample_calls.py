"""Finds which functions of Porpoise the examples in the docs call, and writes a line with links to them below each example.

Two types can have a method with the same name, so the compiler decides: rustdoc links every name in the source to what it means. The website reads the lines too, and makes a link of each call inside the example."""
import html
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

from anchors import Anchors

ROOT = Path(__file__).resolve().parent.parent
API = ROOT / 'docs/api'
TARGET = ROOT / 'target/docs-links'
START = 'Reference: '
ELSEWHERE = 'https://porpoise.invalid/'         # rustdoc puts this before each link to Porpoise
OPTIONS = ['-Z', 'unstable-options', '--generate-link-to-definition', '--document-private-items', '--cfg', 'test', '--extern-html-root-takes-precedence']
MEANING = re.compile(re.escape(ELSEWHERE) + r'\S*?/(fn|macro|struct|enum|trait)\.(\w+)\.html(?:#(?:ty)?method\.(\w+))?$')
TEST = re.compile(r'\bit!\(\s*"(?:[^"\\]|\\.)*",\s*(?:in_dolphin,\s*)?\{(.*?)^( *)\}\);', re.M | re.S)
LOOP = re.compile(r'\bfor (.+?) in (.+?) \{$', re.M)
ZEROS = re.compile(r'\bvec!\[(\w+); (.+?)\];')
VIEW = re.compile(r'\bview!\((.*?)\);', re.S)
TEXT_MACRO = re.compile(r'\b(?:text|center|title|right|log)!\(((?:"(?:[^"\\]|\\.)*"|[^"()]|\((?:"(?:[^"\\]|\\.)*"|[^"()]|\((?:[^()]|\([^()]*\))*\))*\))*)\)')
SAMPLE = re.compile(rf'^(```rust[^\n]*)\n(.*?)^```\n(?:\n{START}[^\n]*\n)?', re.M | re.S)
SAME_AS = {'Sprite': 'Image'}       # as in tool/api_docs.py
GX_DRAW = 'gx::draw'               # and not `draw`, which draws an image or a model
IN_EVERY_SAMPLE = ('vec2', 'vec3')  # linked once on a page


def known_entries():
    """Returns the address of each entry of the API reference, seen from the folder docs."""
    entries = {}
    for page in sorted(API.glob('*.md')):
        if page.name == 'scripts.md':       # Python
            continue
        anchors = Anchors()
        for level, heading in re.findall(r'^(#{1,6}) (.+)$', re.sub(r'^```.*?^```$', '', page.read_text(), flags=re.M | re.S), re.M):
            anchor = anchors.add(heading)
            if len(level) > 2 and heading.startswith('`'):
                name = heading.strip('`')
                entries[GX_DRAW if name == 'draw' and page.name == 'graphics-chip.md' else name] = f'api/{page.name}#{anchor}'
    return entries


def in_plain_rust(code):
    """Returns code with the same calls on the same lines. rustdoc leaves out what is inside a test, a `for` loop or a macro. So a test becomes a function, a loop an `if let`, and the values of a text macro a tuple. The result is only read, and never runs."""
    number = 0

    def function(match):
        nonlocal number
        number += 1
        return f'fn test_{number}() {{{match[1]}{match[2]}}}'

    code = ZEROS.sub(r'{ let length = \2; vec![\1; length] };', code)
    code = LOOP.sub(r'if let Some(\1) = IntoIterator::into_iter(\2).next() {', TEST.sub(function, code))
    return TEXT_MACRO.sub(r'{ let _ = (\1); }', code)


def calls_in(home):
    """Returns the entries that each line of a program calls, by the name of the file in `src` and the number of the line."""
    sources = {file: file.read_text() for file in (home / 'src').glob('*.rs')}
    for file, code in sources.items():
        file.write_text(in_plain_rust(code))
    try:
        shutil.rmtree(TARGET / 'doc', ignore_errors=True)
        roots = [part for package in ('porpoise', 'porpoise_macros') for part in ('--extern-html-root-url', f'{package}={ELSEWHERE}')]
        command = ['cargo', 'rustdoc', '-q', '--lib', '--target-dir', TARGET, '--', *OPTIONS, *roots]
        result = subprocess.run(command, cwd=home, env=os.environ | {'RUSTC_BOOTSTRAP': '1'}, capture_output=True, text=True)
        if result.returncode:
            sys.exit(result.stderr[-4000:])
    finally:
        for file, code in sources.items():
            file.write_text(code)
    pages = {page.name.removesuffix('.html'): page.read_text() for page in (TARGET / 'doc/src').glob('*/*.rs.html')}
    return {name: calls_by_line(page) for name, page in pages.items()}


def calls_by_line(page):
    lines = {}
    for number, line in re.findall(r'<a href=#\d+ id=(\d+) data-nosnippet>\d+</a>(.*)', page):
        links = [entry_of(html.unescape(address)) for address in re.findall(r'<a [^>]*?href="([^"]+)"', line)]
        lines[int(number)] = [entry for entry in links if entry]
    return lines


def entry_of(address):
    """Returns the name in the API reference for a function, a method or a macro."""
    meaning = MEANING.match(address)
    if not meaning:
        return None
    kind, name, method = meaning.groups()
    if method:
        return f'{SAME_AS.get(name, name)}::{method}'
    if address.endswith('/gx/fn.draw.html'):
        return GX_DRAW
    return {'fn': name, 'macro': f'{name}!'}.get(kind)


def in_order(names, code):
    """Returns the names that are in the code, and its macros, in the order of the code."""
    code = re.sub(r'//[^\n]*', '', code)
    names = {*names, *(f'{macro}!' for macro in re.findall(r'\b(\w+)!(?=[({])', code))}
    places = {name: re.search(rf'\b{re.escape(name)}' if name.endswith('!') else rf'\b{name.split("::")[-1]}\b(?=\s*\(|::<)', code) for name in names}
    return sorted((name for name, place in places.items() if place), key=lambda name: (places[name].start(), name))


def with_references(text, calls_of, entries, to_docs=''):
    """Returns the page with a line below each example. A line leaves out what an earlier one under the same heading already links. `to_docs` leads from the page to the folder docs. `calls_of` returns what the example with a number calls. The code around it can add names, and only those in the example count."""
    number, seen, on_page = -1, {}, set()

    def add(match):
        nonlocal number
        number += 1
        names = []
        in_view = {name for view in VIEW.findall(match[2]) for name in re.findall(r'\b(\w+)\(', view) if name in entries and f'fn {name}' not in match[2]}
        for name in in_order({*calls_of(number), *in_view}, match[2]):
            last = name.split('::')[-1]
            if name in names or seen.get(last) == name or name in on_page or name not in entries:
                continue
            names.append(name)
            seen[last] = name
            if name in IN_EVERY_SAMPLE:
                on_page.add(name)
        line = f'\n{START}{", ".join(f"[`{name}`]({to_docs}{entries[name]})" for name in names)}\n' if names else ''
        return f'{match[1]}\n{match[2]}```\n{line}'

    parts = []
    for part in re.split(r'^(?=#{1,6} )', text, flags=re.M):
        seen.clear()
        parts.append(SAMPLE.sub(add, part))
    return ''.join(parts)
