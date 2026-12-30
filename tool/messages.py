"""Makes the compiler's messages about views readable. The compiler sees the Rust code that a macro made from a view. This shows the line of the view instead.

`crates/porpoise-macros/src/view/shown.rs` ends each line of that code with the place it came from: `ui.close(); // views/browse.blade:12`."""
import json
import re
import subprocess
from pathlib import Path

from workspace import BLUE, BOLD, END, IN_COLOR, RED, YELLOW, home, short

MADE_FROM_VIEW = re.compile(r'\S*?/build/[^:\s]*?/out/views/[^:\s]+\.rs')
PLACE_IN_VIEW = re.compile(r'// (views/\S+\.blade):(\d+)$')
COLOR_OF = {'error': RED, 'warning': YELLOW}
MESSAGE_FORMAT = '--message-format=json-diagnostic-rendered-ansi'
NOT_RUST = 'is not Rust'        # from porpoise-macros
ANSI = re.compile(r'\x1b\[[0-9;]*m')


def readable(result):
    """Returns the result of a Cargo command that ran with MESSAGE_FORMAT, with the readable messages in `stderr`."""
    texts, about_views = [], []
    for line in result.stdout.splitlines():
        if not line.startswith('{'):
            continue
        found = json.loads(line)
        if found.get('reason') != 'compiler-message' or found['message']['level'] == 'failure-note':
            continue
        about_views.append(NOT_RUST in found['message']['message'])
        text = explain(found['message'], Path(found['manifest_path']).parent)
        if text not in texts:       # the program and its tests are compiled separately, and both report the same mistake
            texts.append(text)
    if any(about_views):        # the compiler also reports the text that is not Rust, and blames the macro
        texts = [text for text in texts if 'in the macro `view_file`' not in text]
    return subprocess.CompletedProcess(result.args, result.returncode, '', '\n'.join([*texts, result.stderr]).strip('\n'))


def explain(message, package):
    main = next((span for span in message['spans'] if span['is_primary']), None)
    place = main and place_in_view(main['file_name'], main['line_start'], package)
    if not place:
        return message['rendered'] if IN_COLOR else ANSI.sub('', message['rendered'])
    level = message['level']
    lines = [f'{COLOR_OF.get(level, "")}{BOLD}{level}{END}{BOLD}: {message["message"]}{END}', *show(place, main, wrong_words(message, main))]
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
    """Returns the line of the view, with a mark under the mistake."""
    file, number = place
    lines = file.read_text().splitlines()
    number, start, end = find(lines, number, words)
    margin = ' ' * len(str(number))
    color = RED if span['is_primary'] else BLUE
    mark = ' ' * start + '^' * max(end - start, 1)
    return [
        f'{margin}{BLUE}-->{END} {short(file)}:{number}',
        f'{margin} {BLUE}|{END}',
        f'{BLUE}{number} |{END} {lines[number - 1]}',
        f'{margin} {BLUE}|{END} {color}{mark} {span["label"] or ""}{END}'.rstrip(),
    ]


def wrong_words(message, span):
    """Returns the text that the compiler marks. For a mistake that Porpoise found, that is what the message names first."""
    if span['text'] and 'compile_error!' in span['text'][0]['text']:
        named = re.search(r'`([^`]+)`', message['message'])
        return named[1] if named else ''
    text = span['text'][0] if span['text'] else {'text': '', 'highlight_start': 1, 'highlight_end': 1}
    end = text['highlight_end'] if len(span['text']) == 1 else None
    return text['text'][text['highlight_start'] - 1:end and end - 1]


def find(lines, number, words):
    """Finds this text in the line or in one of the next lines, because an element can span several. The compiler may put spaces in other places."""
    letters = re.sub(r'\s', '', words)
    pattern = re.compile(r'\s*'.join(map(re.escape, letters)))
    for at in range(number, min(number + 8, len(lines) + 1)) if letters else ():
        found = pattern.search(lines[at - 1])
        if found:
            return at, *found.span()
    line = lines[number - 1]
    return number, len(line) - len(line.lstrip()), len(line.rstrip())


def place_in_view(file, line, package):
    """Returns the view file and line that a line of code came from, or nothing when it did not come from a view."""
    if not MADE_FROM_VIEW.fullmatch(str(file)) or not Path(file).exists():
        return None
    # In code of several lines, only the last line has the place.
    for text in Path(file).read_text().splitlines()[line - 1:]:
        found = PLACE_IN_VIEW.search(text)
        if found:
            return package / found[1], int(found[2])
    return None


def views_in(text, game):
    """Replaces places in the generated code with places in the views."""
    def place(match):
        found = place_in_view(match[1], int(match[2]), home(game))
        return f'{short(found[0])}:{found[1]}' if found else match[0]
    return re.sub(rf'({MADE_FROM_VIEW.pattern}):(\d+)', place, text)


def clash(messages, folders):
    """Returns what to do when two things have one name, or an empty text. `folders` are the places with the game's assets."""
    names = re.findall(r'`(\w+)` is ambiguous', messages)
    if not names:
        return ''
    for file in sorted(file for folder in folders if folder.is_dir() for file in folder.iterdir()):
        name = re.sub('[^A-Za-z0-9]', '_', file.stem).upper()
        if name in names:
            return f'\nassets/{file.name} has the name {name} in the game, and Porpoise uses that name too. Rename the file.'
    return '\nTwo imports have the same name, and one of them may be from Porpoise. In a file other than lib.rs, write only `use crate::*;`. It imports Porpoise too, and your own name wins. The button START is also `Button::START`.'
