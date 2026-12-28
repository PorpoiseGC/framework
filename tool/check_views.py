"""Makes mistakes in a view on purpose, and looks whether the message names the right line and helps. Each is one build of a small program."""
import re
import shutil
import sys
import tempfile
from pathlib import Path
from pathlib import Path

from builder import capture
from messages import MESSAGE_FORMAT, readable
from new import make
from workspace import ROOT

HOME = ROOT / 'target/views-check'
PROGRAM = '''use porpoise::prelude::*;
assets!();
scenes![Page];

struct Tab { words: &'static str }
impl Tab {
    fn view(self, ui: &mut Ui) { view!(ui, <text>"{self.words}"</text>); }
}

#[derive(Default)]
pub struct Page { lamp: bool, files: Vec<String> }
impl Page {
    fn choose(&mut self, number: usize) { self.lamp = number == 1; }
}
impl Scene for Page {
    fn view(&mut self, ui: &mut Ui) {
        view_file!(ui, "page");
    }
}
'''
RIGHT = '''{{-- A page. --}}
<column class="p-4 gap-2">
    <title>Files</title>
    @foreach (self.files.iter().enumerate() as (number, file))
        <button @press="self.choose(number)">
            {{ file }}
        </button>
    @endforeach
    <x-tab words="one" />
    <toggle :value="&mut self.lamp">Lamp</toggle>
</column>
'''
# What is changed into what, the line that the message has to name, and a part of the message.
MISTAKES = (
    ('p-4 gap-2', 'mt-4 gap-2', 2, 'There are no margins'),
    ('gap-2', 'gop-2', 2, 'Did you mean `gap-'),
    ('<title>Files</title>', '<titel>Files</titel>', 3, 'there is no <titel>'),
    ('</title>', '', 3, '<title> is never closed. In line 11 stands </column>'),
    ('self.files', 'self.fils', 4, 'files'),
    ('@foreach', '@for', 4, 'there is no @for'),
    ('self.choose(number)', 'self.chose(number)', 5, 'choose'),
    ('self.choose(number)', 'self.choose(file)', 5, 'expected `usize`'),
    ('{{ file }}', '{{ fil }}', 6, 'cannot find value `fil`'),
    ('self.choose(number)', "self.choose(number", 5, 'is not Rust'),
    ('{{ file }}', '{{ file', 6, '`{{` without `}}`'),
    ('    @endforeach\n', '', 4, 'this has no @endforeach. In line 10'),
    ('words="one"', '', 9, 'missing field `words`'),
    ('x-tab', 'x-tap', 9, 'Tap'),
    ('&mut self.lamp', 'self.lamp', 10, 'bool'),
    ('<toggle', '<toggle min="1"', 10, '<toggle> has no `min`'),
)


def prepare():
    shutil.rmtree(HOME / 'src', ignore_errors=True)
    with tempfile.TemporaryDirectory() as folder:
        fresh = Path(folder) / HOME.name
        make(fresh)
        shutil.copytree(fresh, HOME, dirs_exist_ok=True)     # what was compiled last time stays
    (HOME / 'views').mkdir(exist_ok=True)
    (HOME / 'src/tests.rs').unlink()
    (HOME / 'src/lib.rs').write_text(PROGRAM)


def compile_with(view):
    (HOME / 'views/page.blade').write_text(view)
    return readable(capture(['cargo', 'check', '-q', '--lib', MESSAGE_FORMAT], cwd=HOME))


def main():
    prepare()
    result = compile_with(RIGHT)
    failures = [] if result.returncode == 0 else [f'the right view does not compile:\n{result.stderr}']
    for right, wrong, line, words in MISTAKES:
        assert right in RIGHT, right
        message = compile_with(RIGHT.replace(right, wrong, 1)).stderr
        place = re.search(r'--> .*views/page\.blade:(\d+)', message)
        if '--show' in sys.argv:
            print(message)
        if not place or int(place[1]) != line or words not in message:
            failures.append(f'{right!r} became {wrong!r}, and the message should name line {line} and say {words!r}:\n{message}')
    print('\n'.join(failures) if failures else f'PASS {len(MISTAKES)} mistakes in a view are shown where they are')
    sys.exit(bool(failures))


if __name__ == '__main__':
    main()
