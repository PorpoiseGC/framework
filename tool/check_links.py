"""Checks that every link in the README and the docs leads to a file and a heading that exist. It does not open web addresses.

It also asks for links to the glossary: a rewritten page should link a term of consoles and graphics where it first uses it. That is a warning."""
import re
import sys
from pathlib import Path

from anchors import anchors_of
from check_prose import is_rewritten, pages, prose

ROOT = Path(__file__).resolve().parent.parent
GLOSSARY = ROOT / 'docs/glossary.md'
LINK = re.compile(r'\]\(([^)\s]+)\)')
TERM = re.compile(r'^\| <a id="([\w-]+)"></a>`?([^`|]+?)`? \|', re.M)
KNOWN = {'sample', 'block', 'alpha', 'mesh', 'texture'}     # often used with another meaning, or explained where they are used


def broken_links(file):
    text = file.read_text()
    without_code = re.sub(r'^( *)(`{3,}).*?^\1\2$', lambda code: '\n' * code[0].count('\n'), text, flags=re.M | re.S)
    for number, line in enumerate(without_code.split('\n'), 1):
        for address in LINK.findall(line):
            if re.match(r'(https?|mailto):', address):
                continue
            path, _, anchor = address.partition('#')
            target = (file.parent / path).resolve() if path else file
            if not target.exists():
                yield number, f'{address}: there is no such file'
            elif anchor and target.suffix == '.md' and anchor not in anchors_of(target.read_text()):
                yield number, f'{address}: {target.name} has no such heading'


def terms():
    """The first table of the glossary."""
    text = GLOSSARY.read_text().split('\n## ')[1]
    return {name: anchor for anchor, name in TERM.findall(text) if name not in KNOWN}


def unlinked_terms(file):
    text = file.read_text()
    words = re.sub(r'^#.*$', '', prose(text), flags=re.M)
    for name, anchor in terms().items():
        if f'glossary.md#{anchor}' in text:
            continue
        if used := re.search(rf'(?<![\w.]){re.escape(name)}s?\b', words, re.I):
            yield words[:used.start()].count('\n') + 1, f'"{name}": link it to glossary.md#{anchor} where the page first uses it'


def main():
    errors = warnings = 0
    for file in pages():
        for number, words in broken_links(file):
            print(f'{file.relative_to(ROOT)}:{number}: error: {words}')
            errors += 1
        if is_rewritten(file) and file != GLOSSARY and 'api' not in file.parts:
            for number, words in unlinked_terms(file):
                print(f'{file.relative_to(ROOT)}:{number}: warning: {words}')
                warnings += 1
    print(f'{errors} errors, {warnings} warnings in the links of {len(pages())} pages')
    sys.exit(errors > 0)


if __name__ == '__main__':
    main()
