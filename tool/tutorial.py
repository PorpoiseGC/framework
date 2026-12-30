"""Follows docs/first-game.md as a reader does. It makes a new game, changes it as each sentence says, and runs `porpoise test` after every step.

The instructions are read from the sentences of the page, in the forms of INSTRUCTIONS. Code without such a sentence before it is an error. Another page can be named: `python3 tool/tutorial.py some-page.md`."""
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

from new import make
from workspace import ROOT

PAGE = ROOT / 'docs/first-game.md'
HOME = ROOT / 'target/tutorial'
OUTPUT = ROOT / 'target/tutorial-out'

CODE = r'`([^`\n]+)`'
FILE = r'`(src/[^`\n]+)`'
BLOCK = r':\n\n```rust\n(.*?)^```'
INSTRUCTIONS = {
    'change': rf'\bIn {FILE}, change {CODE} to {CODE}\.',
    'below': rf'\bIn {FILE}, add this code below the line {CODE}{BLOCK}',
    'rest': rf'\bIn {FILE}, replace everything from {CODE} to the end of the file with this code{BLOCK}',
    'end': rf'\bAt the end of {FILE}, add this code{BLOCK}',
}
NEW = re.compile(r'^porpoise new (\S+)$', re.M)
SECONDS = re.compile(r' in \d+\.\d s$', re.M)
TESTS_AND_OUTPUT = re.compile(r'^```bash\nporpoise test\n```\n\n```text\n(.*?)^```', re.M | re.S)


class Stuck(Exception):
    """A reader could not go on from here."""


def follow(page):
    """Returns the number of steps after which the tests passed, or raises Stuck."""
    game, tested = None, 0
    for step in re.split(r'^## ', page.read_text(), flags=re.M)[1:]:
        title = step.partition('\n')[0]
        try:
            game = make_game(step) or game
            changes = instructions(step)
            if not game:
                if changes:
                    raise Stuck('it changes a game before `porpoise new` made one')
                continue
            for kind, (file, *parts) in changes:
                change(game / file, kind, *parts)
            compare(step, run_tests(game))
            tested += 1
        except Stuck as problem:
            raise Stuck(f'{page.name}, "{title}": {problem}') from None
    if not tested:
        raise Stuck(f'{page.name} never says `porpoise new`')
    return tested


def make_game(step):
    named = NEW.search(step)
    if not named:
        return None
    shutil.rmtree(HOME, ignore_errors=True)
    make(HOME / named[1])
    return HOME / named[1]


def instructions(step):
    """Returns what the step says to change, in the order of the text."""
    found = [(match, kind) for kind, pattern in INSTRUCTIONS.items() for match in re.finditer(pattern, step, re.M | re.S)]
    for block in re.finditer(r'^```rust.*\n(.*)', step, re.M):
        if not any(match.start() < block.start() < match.end() for match, _ in found):
            raise Stuck(f'no sentence before the code "{block[1]}" says which file it goes in, and where')
    return [(kind, match.groups()) for match, kind in sorted(found, key=lambda one: one[0].start())]


def change(file, kind, *parts):
    if not file.exists():
        raise Stuck(f'the game has no {file.name}')
    text = file.read_text()
    if kind == 'end':
        file.write_text(f'{text}\n{parts[0]}')
        return
    old, new = parts
    if (many := text.count(old)) != 1:
        raise Stuck(f'`{old}` must be in {file.name} once, and is there {many} times')
    before, after = text.split(old)
    if kind == 'change':
        text = before + new + after
    elif kind == 'rest':
        text = before + new
    else:
        rest_of_line, _, after = after.partition('\n')
        text = f'{before}{old}{rest_of_line}\n{new}{after}'
    file.write_text(text)


def run_tests(game):
    """Runs the command that the reader types, and returns what it prints."""
    environment = os.environ | {'CARGO_TARGET_DIR': str(OUTPUT)}
    result = subprocess.run([ROOT / 'porpoise', 'test'], cwd=game, env=environment, capture_output=True, text=True)
    if result.returncode:
        raise Stuck(f'`porpoise test` fails. The game is in {game.relative_to(ROOT)}\n{result.stdout[-3000:]}{result.stderr[-3000:]}')
    return result.stdout


def compare(step, printed):
    """Checks that the page shows what `porpoise test` prints, except for the time."""
    for shown in TESTS_AND_OUTPUT.findall(step):
        for line in SECONDS.sub('', shown).splitlines():
            if line.strip() not in printed:
                raise Stuck(f'the page shows "{line.strip()}", and `porpoise test` prints\n{printed}')


def main():
    try:
        tested = follow(Path(sys.argv[1]) if len(sys.argv) > 1 else PAGE)
    except Stuck as problem:
        sys.exit(f'A reader gets stuck. {problem}')
    print(f'PASS a new game passes its tests after each of {tested} parts of the tutorial')


if __name__ == '__main__':
    main()
