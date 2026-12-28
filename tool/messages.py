"""Makes the compiler's messages about a view file readable. The compiler sees the Rust code that a view became, and a person wants to see the line of the view that they wrote.

`kit-macros/src/view/shown.rs` ends each line of that code with the place it came from: `ui.close(); // views/browse.blade:12`."""
import json
import re
import subprocess
from pathlib import Path

from workspace import BLUE, BOLD, END, GAMES, IN_COLOUR, RED, YELLOW

MADE_FROM_VIEW = re.compile(r'\S*?/build/[^:\s]*?/out/views/[^:\s]+\.rs')
PLACE_IN_VIEW = re.compile(r'// (views/\S+\.blade):(\d+)$')
COLOUR_OF = {'error': RED, 'warning': YELLOW}
MESSAGE_FORMAT = '--message-format=json-diagnostic-rendered-ansi'
NOT_RUST = 'is not Rust'        # from kit-macros
ANSI = re.compile(r'\x1b\[[0-9;]*m')


def readable(result):
    """The result of a Cargo command that ran with MESSAGE_FORMAT, with everything a person should read in `stderr`."""
    texts, about_views = [], []
    for line in result.stdout.splitlines():
        if not line.startswith('{'):
            continue
        found = json.loads(line)
        if found.get('reason') != 'compiler-message' or found['message']['level'] == 'failure-note':
            continue
        about_views.append(NOT_RUST in found['message']['message'])
        text = explain(found['message'], Path(found['manifest_path']).parent)
        if text not in texts:       # the program and its tests are compiled apart, and both have the same mistakes
            texts.append(text)
    if any(about_views):        # the compiler also complains about the words that are not Rust, and calls it the fault of the macro
        texts = [text for text in texts if 'in the macro `view_file`' not in text]
    return subprocess.CompletedProcess(result.args, result.returncode, '', '\n'.join([*texts, result.stderr]).strip('\n'))


def explain(message, package):
    main = next((span for span in message['spans'] if span['is_primary']), None)
    place = main and place_in_view(main['file_name'], main['line_start'], package)
    if not place:
        return message['rendered'] if IN_COLOUR else ANSI.sub('', message['rendered'])
    level = message['level']
    lines = [f'{COLOUR_OF.get(level, "")}{BOLD}{level}{END}{BOLD}: {message["message"]}{END}', *show(place, main, wrong_words(message, main))]
    for span in message['spans']:
        if span is not main and span['label']:
            lines.append(note('note', span['label'], span, package))
    for child in message['children']:
        lines.append(note(child['level'], child['message'], next(iter(child['spans']), None), package))
    return '\n'.join(lines) + '\n'


def note(level, words, span, package):
    if span and span.get('suggested_replacement'):
        words += f': `{span["suggested_replacement"].strip()}`'
    elif span:
        file, line = place_in_view(span['file_name'], span['line_start'], package) or (span['file_name'], span['line_start'])
        words += f' ({short(file)}:{line})'
    return f'   {BLUE}={END} {BOLD}{level}{END}: {words}'


def show(place, span, words):
    """The line of the view, with a mark under what is wrong."""
    file, number = place
    lines = file.read_text().splitlines()
    number, start, end = find(lines, number, words)
    margin = ' ' * len(str(number))
    colour = RED if span['is_primary'] else BLUE
    mark = ' ' * start + '^' * max(end - start, 1)
    return [
        f'{margin}{BLUE}-->{END} {short(file)}:{number}',
        f'{margin} {BLUE}|{END}',
        f'{BLUE}{number} |{END} {lines[number - 1]}',
        f'{margin} {BLUE}|{END} {colour}{mark} {span["label"] or ""}{END}'.rstrip(),
    ]


def wrong_words(message, span):
    """What the compiler marks. For a mistake that the kit found itself, it is what the message names first."""
    if span['text'] and 'compile_error!' in span['text'][0]['text']:
        named = re.search(r'`([^`]+)`', message['message'])
        return named[1] if named else ''
    text = span['text'][0] if span['text'] else {'text': '', 'highlight_start': 1, 'highlight_end': 1}
    end = text['highlight_end'] if len(span['text']) == 1 else None
    return text['text'][text['highlight_start'] - 1:end and end - 1]


def find(lines, number, words):
    """Where these words are, in this line or in one of the next, because an element can go over several. The compiler puts spaces in other places."""
    letters = re.sub(r'\s', '', words)
    pattern = re.compile(r'\s*'.join(map(re.escape, letters)))
    for at in range(number, min(number + 8, len(lines) + 1)) if letters else ():
        found = pattern.search(lines[at - 1])
        if found:
            return at, *found.span()
    line = lines[number - 1]
    return number, len(line) - len(line.lstrip()), len(line.rstrip())


def place_in_view(file, line, package):
    """The view file and the line in it that this line of code came from, or nothing when the code is not from a view."""
    if not MADE_FROM_VIEW.fullmatch(str(file)) or not Path(file).exists():
        return None
    # Only the last line of a long piece of code has the place.
    for text in Path(file).read_text().splitlines()[line - 1:]:
        found = PLACE_IN_VIEW.search(text)
        if found:
            return package / found[1], int(found[2])
    return None


def views_in(text, game):
    """The same text, with places in views instead of places in the code they became."""
    def place(match):
        found = place_in_view(match[1], int(match[2]), GAMES / game)
        return f'{short(found[0])}:{found[1]}' if found else match[0]
    return re.sub(rf'({MADE_FROM_VIEW.pattern}):(\d+)', place, text)


def short(file):
    file = Path(file)
    return file.relative_to(GAMES.parent) if file.is_relative_to(GAMES.parent) else file
