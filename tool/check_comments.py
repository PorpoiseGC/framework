"""Checks the comments in the Rust and C code against docs/writing.md. An error stops it, and a warning is a question. `--errors` hides the warnings, and `--all` also shows the files in NOT_REWRITTEN."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Files with comments from before docs/writing.md that break a rule. Take a file out when you rewrite its comments, and add none.
NOT_REWRITTEN = {f'crates/{name}' for name in '''
'''.split()}

ERROR, WARN = 'error', 'warning'
STORY = r"\b(used to be|no longer|turned out|previously|the first (try|version)|we (tried|thought|found)|bug ?fix|refactored|as requested|new version of this)\b"
FRAME = r'\b(\d+|sixty|slow) pictures?\b|\b(each|every|next|last) picture\b(?! of)'
LEANS = r"(the same|like the|as the|also|its|is|went|so (are|is)|these two)\b"
PUBLIC = r'\s*(pub (const |unsafe )*(fn|struct|enum|trait|const|static|type|mod|\w+:)|fn |macro_rules!)'
LONGEST_FIRST = 20      # words


def doc_comments(lines):
    """Yields the first line and the paragraphs of each doc comment, and the code below it."""
    block, start = [], 0
    for number, line in enumerate([*lines, ''], 1):
        if doc := re.match(r'\s*/// ?(.*)', line):
            start = start or number
            block.append(doc[1])
        elif block and not re.match(r'\s*#\[', line):
            yield start, '\n'.join(block).split('\n\n'), line
            block, start = [], 0


def check_docs(lines):
    for number, (first, *_), code in doc_comments(lines):
        if re.match(LEANS, first, re.I) and re.match(PUBLIC, code):
            yield number, ERROR, f'"{first[:50]}" makes no sense when it is read alone'
        sentence = re.split(r'(?<=[.!?]) (?=[A-Z`])', first)[0]
        if (many := len(sentence.split())) > LONGEST_FIRST and re.match(PUBLIC, code):
            yield number, WARN, f'the first sentence has {many} words, more than {LONGEST_FIRST}'


def comments(text, suffix):
    """Yields each line of each comment. What looks like a comment inside a text of the program is left out."""
    texts = r'"(?:\\.|[^"\\])*"'
    kinds = rf'{texts}|//[^\n]*' + ('' if suffix == '.rs' else r'|/\*.*?\*/')
    for match in re.finditer(kinds, text, re.S):
        if not match[0].startswith('"'):
            first = text.count('\n', 0, match.start()) + 1
            yield from enumerate(match[0].split('\n'), first)


def check_words(text, suffix):
    for number, words in comments(text, suffix):
        if story := re.search(STORY, words, re.I):
            yield number, ERROR, f'"{story[0]}": describe the code as it is'
        if frame := re.search(FRAME, words, re.I):
            yield number, ERROR, f'"{frame[0]}": write "frame"'
        if re.search(r'\b(TODO|FIXME|XXX|HACK)\b(?!.*https?://)', words):
            yield number, ERROR, 'a TODO needs a link to an issue'


def main():
    files = sorted(file for kind in ('*.rs', '*.c', '*.h') for file in (ROOT / 'crates').rglob(kind))
    count, left = {ERROR: 0, WARN: 0}, set()
    for file in files:
        path, text = str(file.relative_to(ROOT)), file.read_text()
        found = sorted([*check_words(text, file.suffix), *(check_docs(text.split('\n')) if file.suffix == '.rs' else [])])
        if path in NOT_REWRITTEN:
            left |= {path} if any(level == ERROR for _, level, _ in found) else set()
            if '--all' not in sys.argv:
                continue
        for number, level, words in found:
            count[level] += 1
            if level == ERROR or '--errors' not in sys.argv:
                print(f'{path}:{number}: {level}: {words}')
    if clean := NOT_REWRITTEN - left:
        sys.exit(f'These files have no errors any more, or are gone. Take them out of NOT_REWRITTEN in tool/check_comments.py: {", ".join(sorted(clean))}')
    print(f'{count[ERROR]} errors, {count[WARN]} warnings in {len(files) - len(left)} files. {len(left)} files are not rewritten yet')
    sys.exit(count[ERROR] > 0)


if __name__ == '__main__':
    main()
