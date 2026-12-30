"""Checks the wording of the README and the docs against docs/writing.md. An error stops it, and a warning is a question. `--errors` hides the warnings, and `--all` also shows the pages in NOT_REWRITTEN."""
import re
import sys
from pathlib import Path

from api_pages import NOT_REWRITTEN as API_NOT_REWRITTEN

ROOT = Path(__file__).resolve().parent.parent
# Pages from before docs/writing.md. Take a page out when you rewrite it, and add none.
NOT_REWRITTEN = {f'docs/{name}.md' for name in ''''''.split()} | {f'docs/api/{name}.md' for name in API_NOT_REWRITTEN}
ERROR, WARN = 'error', 'warning'

# The rule of docs/writing.md, the level, the pattern, and what to do. Matched without case, outside code.
WORDS = [
    (3, ERROR, r"\b(we|we're|we've|our|ours|us|let's)\b", 'name who acts, or write "you" or "Porpoise"'),
    (3, ERROR, r'\b(turned out|used to be|no longer|at first we|the first (try|version|repair|player)|(was|were) found (by|it|when|in))\b', 'say what is true today, and leave the story out'),
    (3, WARN, r'\b(now|currently|recently|so far|at the moment|as of)\b', 'delete it, or name the version'),
    (4, ERROR, r'\b(\d+|sixty|fifty|thirty|slow) pictures?\b|\bpictures? (a|per|in a) second\b|\b(each|every|next) picture\b(?! of)', 'write "frame" when it is what the screen shows 60 times a second'),
    (5, WARN, r'(?:^(?:it|they)|(?:^|(?<=[.!?] ))(?:this|that|these|those|both)) (is|are|was|were|can|has|have|does|do|says?|makes?|means?|needs?|takes?|shows?|works?|starts?|comes?)\b', 'name the thing instead of pointing at it'),
    (5, WARN, r'(?:^|(?<=[.!?] ))the same\b|\bthe same is true\b|\b(that|this|the other) one(?=[.,;:]|$| (is|has|was|does|goes)\b)|\b(only those|the latter|the former)\b', 'name the thing instead of pointing at it'),
    (6, WARN, r'\b(somebody|nobody|whoever)\b', 'say who: you, the player, Porpoise, Dolphin'),
    (14, ERROR, r'\b(simply|easily|obviously|of course|effortless(ly)?|seamless(ly)?|powerful|robust|blazing)\b', 'delete it, or give the fact'),
    (14, WARN, r'\b(just|easy|simple|friendly)\b', 'delete it unless the sentence needs it'),
    (11, ERROR, r'\b(as (shown|seen|described) (above|below)|see (above|below)|the (example|code|table|section) (above|below))\b', 'link to the heading by name'),
    (11, ERROR, r'\[(here|this|this page|click here|link|more)\]\(', 'use the name of the target as link text'),
]
LONG_SENTENCE = 25
LONG_PARAGRAPH = 80


def blank(match):
    return re.sub(r'[^\n]', ' ', match[0])


def prose(text):
    text = re.sub(r'^( *)(`{3,}).*?^\1\2$', blank, text, flags=re.M | re.S)
    text = re.sub(r'<!--.*?-->', blank, text, flags=re.S)
    return re.sub(r'`[^`\n]+`', lambda m: 'x' * len(m[0]), text)


def check(path, text):
    """Yields the line, the level, the rule and what is wrong. In docs/api only the words are checked: tool/api_docs.py and tool/check_comments.py look at the rest."""
    api = 'api' in path.parts
    lines, raw = prose(text).split('\n'), text.split('\n')
    for number, line in enumerate(lines, 1):
        for rule, level, pattern, fix in WORDS:
            for match in re.finditer(pattern, line, re.I):
                yield number, level, rule, f'"{match[0].strip()}": {fix}'
        if line.startswith(('#', '|', '!', '<')) or not line.strip():
            continue
        words = re.sub(r'\]\([^)]*\)', ']', line)
        for sentence in re.split(r'(?<=[.!?:]) ', words):
            if (many := len(sentence.split())) > LONG_SENTENCE:
                yield number, WARN, 7, f'{many} words in one sentence, more than {LONG_SENTENCE}'
        if (many := len(words.split())) > LONG_PARAGRAPH:
            yield number, WARN, 7, f'{many} words in one paragraph, more than {LONG_PARAGRAPH}'
    if api:
        return
    inside = ''     # the marks that the open block started with
    for number, line in enumerate(raw, 1):
        fence = re.match(r' *(`{3,})', line)
        if not fence or inside and fence[1] != inside:
            continue
        if not inside:
            if line.strip() == '```':
                yield number, ERROR, 8, 'a code block without a language'
            before = next((r for r in reversed(raw[:number - 1]) if r.strip()), '#')
            if before.startswith('#'):
                yield number, WARN, 8, 'a code block straight after a heading: first say what it does'
        inside = '' if inside else fence[1]


def pages():
    return [ROOT / 'README.md', *sorted((ROOT / 'docs').rglob('*.md'))]


def is_rewritten(file):
    return str(file.relative_to(ROOT)) not in NOT_REWRITTEN


def main():
    files = [file for file in pages() if '--all' in sys.argv or is_rewritten(file)]
    count = {ERROR: 0, WARN: 0}
    for file in files:
        path = file.relative_to(ROOT)
        for line, level, rule, message in check(path, file.read_text()):
            count[level] += 1
            if level == ERROR or '--errors' not in sys.argv:
                print(f'{path}:{line}: {level}: rule {rule}: {message}')
    if gone := [name for name in NOT_REWRITTEN if not (ROOT / name).exists()]:
        sys.exit(f'NOT_REWRITTEN in tool/check_prose.py names pages that do not exist: {", ".join(sorted(gone))}')
    print(f'{count[ERROR]} errors, {count[WARN]} warnings in {len(files)} pages. {len(pages()) - len(files)} pages are not rewritten yet')
    sys.exit(count[ERROR] > 0)


if __name__ == '__main__':
    main()
