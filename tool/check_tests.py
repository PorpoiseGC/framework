"""Checks the rules for tests that a script can check. docs/contributing/testing.md has all the rules.

- A test is written with `it!`. Only porpoise-build and porpoise-macros use `#[test]`, because they cannot depend on porpoise.
- A test checks something: with `see`, `hear`, `expect`, a screenshot or an assertion.
- A test never reads the Mac's clock, and never sleeps.
- A script that compares screenshots sets `pause_after`, and `seed` when the game uses chance, so the game does the same each time.

`--since main` lists what a reviewer should look at: tests that are gone, assertions that are gone or changed, tests that are switched off, and approved images that changed. The script does not know the reasons."""
import argparse
import ast
import re
import sys
from collections import Counter
from pathlib import Path

from workspace import BOLD, DIM, END, ROOT, capture

# These cannot depend on porpoise, where `it!` is.
WITH_TEST_ATTRIBUTE = ('crates/porpoise-build/', 'crates/porpoise-macros/')
# These pass when nothing crashes, or a function that they call does the check.
WITHOUT_A_LOOK = {
    'runs any bytes without breaking',
    'counts a caught drop',
}
LOOKS = re.compile(r'\b(?:see|dont_see|hear\w*|expect\w*|matches_screenshot|assert\w*!)\s*\(')
A_LOOK = re.compile(r'^\s*(?:\}\s*)?(?:see|dont_see|hear\w*|expect\w*|matches_screenshot|assert\w*!|gc\.see|gc\.dont_see|gc\.expect|gc\.match_screenshot)\s*\(')
CHANCE = re.compile(r'\b(random|one_in|burst)\(')
CLOCK = re.compile(r'Instant::now|SystemTime|thread::sleep')
IT = re.compile(r'\bit!\(\s*"((?:[^"\\]|\\.)*)"')
ATTRIBUTE = re.compile(r'#\[test\]((?:\s*#\[[^\n]*\])*)\s*fn (\w+)')
SWITCHED_OFF = re.compile(r'#\[(ignore|should_panic)\b')
SKIPPED = ('target', 'out', '.gcdev', 'node_modules')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--samples', type=Path, help='also check the samples in this folder')
    parser.add_argument('--since', metavar='COMMIT', help='list what changed in the tests since this commit, for a reviewer')
    arguments = parser.parse_args()
    folders = [ROOT] + ([arguments.samples.resolve()] if arguments.samples else [])
    if arguments.since:
        for folder in folders:
            list_changes(folder, arguments.since)
        return
    problems = [problem for folder in folders for problem in problems_in(folder)]
    print('\n'.join(problems))
    sys.exit(bool(problems))


def files(folder, kind):
    found = folder.rglob(f'*{kind}')
    return sorted(file for file in found if not set(SKIPPED) & set(file.relative_to(folder).parts))


def problems_in(folder):
    for file in files(folder, '.rs'):
        name = file.relative_to(folder).as_posix()
        yield from (f'{folder.name}/{name}{problem}' for problem in problems_of_rust(name, file.read_text()))
    for file in files(folder, '.py'):
        if file.parent.name == 'flows':
            yield from (f'{folder.name}/{file.relative_to(folder)}: {problem}' for problem in problems_of_flow(file.read_text(), uses_chance(file.parent.parent)))


def problems_of_rust(name, text):
    if not name.startswith(WITH_TEST_ATTRIBUTE):
        for found in ATTRIBUTE.finditer(text):
            if 'should_panic' not in found[1]:     # `it!` has no way to say that
                yield f':{line_of(text, found.start())}: write "{found[2]}" with it!, as in the other tests'
    for sentence, start, body in tests_in(text):
        if not LOOKS.search(body) and sentence not in WITHOUT_A_LOOK and not should_panic(text, start):
            yield f':{line_of(text, start)}: "{sentence}" checks nothing, so it fails only when the code panics. Add see, hear or expect'
        if clock := CLOCK.search(body):
            yield f':{line_of(text, start)}: "{sentence}" uses {clock[0]}. Count updates with wait(n)'


def should_panic(text, start):
    return text[start:].startswith('#[test]\n') and 'should_panic' in ATTRIBUTE.match(text, start)[1]


def uses_chance(game):
    return any(CHANCE.search(file.read_text()) for file in files(game, '.rs'))


def problems_of_flow(text, uses_chance):
    if 'match_screenshot' not in text:
        return
    settings = next((node.value for node in ast.parse(text).body if isinstance(node, ast.Assign) and ast.unparse(node.targets[0]) == 'ARGS'), None)
    names = {key.value for key in settings.keys} if isinstance(settings, ast.Dict) else set()
    for needed in ('pause_after', 'seed') if uses_chance else ('pause_after',):
        if needed not in names:
            yield f'compares screenshots without {needed!r} in ARGS, so they can differ in each run'


def tests_in(text):
    """Yields the sentence of each test, its position and its code."""
    text = re.sub(r'(?m)^ *//.*$', lambda remark: ' ' * len(remark[0]), text)
    for found in IT.finditer(text):
        yield found[1], found.start(), block(text, text.index('{', found.end()))
    for found in ATTRIBUTE.finditer(text):
        yield found[2].replace('_', ' '), found.start(), block(text, text.index('{', found.end()))


PARTS = re.compile(r'''//[^\n]*|(?s:r(#+)".*?"\1)|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)'|[{}]''')


def block(text, start):
    """Returns the code from one brace to the one that closes it, without texts and comments. Braces in those do not count."""
    depth, code, at = 0, [], start
    for part in PARTS.finditer(text, start):
        code.append(text[at:part.start()])
        at = part.end()
        if part[0] in '{}':
            code.append(part[0])
            depth += 1 if part[0] == '{' else -1
            if not depth:
                break
    return ''.join(code)


def line_of(text, place):
    return text.count('\n', 0, place) + 1


def list_changes(folder, since):
    git = ['git', '-C', folder]
    base = capture([*git, 'merge-base', since, 'HEAD'])
    if base.returncode:
        sys.exit(f'{folder.name}: {base.stderr.strip()}')
    changes = capture([*git, 'diff', '--no-renames', '--name-status', base.stdout.strip()]).stdout.splitlines()
    print(f'{BOLD}{folder.name}{END} since {since}')
    for kind, name in (change.split('\t') for change in changes):
        if name.endswith('.png') and '/approved/' in f'/{name}' and kind != 'A':
            say(name, ['approved image ' + ('removed' if kind == 'D' else 'changed')])
        if name.endswith(('.rs', '.py')) and kind != 'A':
            before = capture([*git, 'show', f'{base.stdout.strip()}:{name}']).stdout
            after = (folder / name).read_text() if kind != 'D' else ''
            say(name, changes_in(before, after))


def changes_in(before, after):
    old, new = ({sentence for sentence, *_ in tests_in(text)} for text in (before, after))
    yield from (f'test gone or renamed: {sentence}' for sentence in sorted(old - new))
    gone = looks_in(before) - looks_in(after)
    yield from (f'assertion gone or changed: {line}' for line in gone.elements())
    for switch in ('ignore', 'should_panic'):
        added = sum(found[1] == switch for found in SWITCHED_OFF.finditer(after)) - sum(found[1] == switch for found in SWITCHED_OFF.finditer(before))
        if added > 0:
            yield f'{added} more tests with #[{switch}]'


def looks_in(text):
    return Counter(line.strip() for line in text.splitlines() if A_LOOK.match(line))


def say(name, lines):
    lines = list(lines)
    if lines:
        print(f'\n{DIM}{name}{END}\n  ' + '\n  '.join(lines))


if __name__ == '__main__':
    main()
