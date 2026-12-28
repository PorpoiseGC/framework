"""Checks changing a game while it runs, without a window: new code keeps the values, a new shape starts the scene again, new pictures and views arrive, and mistakes are survived.

It works on a copy of Star Catcher, so nobody who edits or formats the real one gets in its way."""
import contextlib
import shutil
import sys
import tempfile
import time
from pathlib import Path

from art import Canvas
from game_session import GameConsole
from live import Live, PatchFailed, short_error
from workspace import GAMES, ROOT

from gcdev.project import Project
from gcdev.session import FlowError

ORIGINAL = 'star-catcher'
COPY = 'live-check'
LONGEST_RUN = 100       # seconds
PLAY = 'impl Scene for Play {'
PLAY_WITH_VIEW = PLAY + ' fn view(&mut self, ui: &mut Ui) { view_file!(ui, "live"); } '
VIEW = '<column class="pt-20 text-center">{{ self.score }} so far</column>\n'


@contextlib.contextmanager
def copied_game():
    """The copy appears and goes in one step, because Cargo reads every folder in games/ whenever somebody builds anything."""
    copy = GAMES / COPY
    (ROOT / 'target').mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=ROOT / 'target') as folder:
        ready = Path(folder) / 'ready'
        # The files get the time of now, so that Cargo does not take them for the ones of an earlier check.
        shutil.copytree(GAMES / ORIGINAL, ready, ignore=shutil.ignore_patterns('.gcdev'), copy_function=shutil.copyfile)
        for file in (ready / 'Cargo.toml', ready / 'gcdev.toml'):
            file.write_text(file.read_text().replace(ORIGINAL, COPY))
        ready.rename(copy)
        try:
            yield
        finally:
            pictures = ROOT / 'out' / COPY / 'pictures'
            shutil.rmtree(pictures, ignore_errors=True)
            copy.rename(Path(folder) / 'done')
            taken = Path(folder) / 'done/.gcdev/runs/live'
            if taken.exists():      # not when the copy does not even compile
                shutil.copytree(taken, pictures)


class LiveCheck:
    def __init__(self):
        self.source = GAMES / COPY / 'src/lib.rs'
        self.source.write_text(self.source.read_text().replace(PLAY, PLAY_WITH_VIEW))
        self.view = GAMES / COPY / 'views/live.blade'
        self.view.parent.mkdir()
        self.view.write_text(VIEW)
        self.live = Live(COPY)
        self.picture = self.live.folder / 'assets/star.png'
        self.original_code = self.source.read_text()
        self.console = None

    def run(self):
        """Uses the path to a real console, with a Dolphin that stands in for it. Returns gcdev's report."""
        console = GameConsole(
            Project(self.live.folder), self.live.elf, label='live', rehearse=True, watch=['kit_reloads', 'kit_broke'],
        )
        console.port = 0        # any free one, so that another check can run at the same time
        console.limit = LONGEST_RUN
        self.console = console
        return console.run(self.flow)

    def flow(self, console):
        console.play_for(.5)
        console.press('A')
        console.play_for(1.5)
        console.shot('before')
        self.check_new_code()
        self.check_new_view()
        self.check_new_picture()
        self.check_new_shape()
        self.check_mistake_while_running()
        self.check_mistake_in_code()

    def check_new_code(self):
        self.change('Green words, same game', ('text!(40, 30, "Stars', 'ink(GREEN); text!(40, 30, "Caught'))
        self.console.shot('green words')
        self.change('Faster stars', ('star.y += 3.0', 'star.y += 6.0'))
        self.console.shot('faster')

    def check_new_view(self):
        self.view.write_text(VIEW.replace('text-center', 'text-center text-pink'))
        self.change('A pink view, same game')
        self.console.shot('pink view')
        self.view.write_text(VIEW.replace('self.score', 'self.scare'))
        error = self.error_of_patch()
        self.console.expect('views/live.blade:1' in error, 'a mistake in a view is explained')
        print('  Mistake: ' + short_error(error))
        self.view.write_text(VIEW)

    def check_new_picture(self):
        Canvas(32).circle(16, 16, 14, '#b478ff').save(self.picture)
        self.change('A new picture')
        self.console.play_for(.5)
        self.console.shot('new picture')

    def check_new_shape(self):
        self.change(
            'One more value',
            ('    lives: i32,\n', '    lives: i32,\n    level: i32,\n'),
            ('lives: 3 }', 'lives: 3, level: 7 }'),
            ('"Stars {}", self.score', '"Level {} stars {}", self.level, self.score'),
        )
        self.console.shot('new shape')

    def check_mistake_while_running(self):
        """The game reads past the end of a list. It must stop with a message, and go on after a repair."""
        console = self.console
        console.may_stop = True
        broke_before = console.value('kit_broke')
        keep_on_screen = 'self.ship.keep_on_screen();'
        read_past_end = 'if every(20) { let none: Vec<i32> = vec![]; self.score = none[self.lives as usize]; }'
        self.write_code((keep_on_screen, f'{keep_on_screen} {read_past_end}'))
        self.send_patch('A mistake')

        give_up_at = time.time() + 8
        while console.value('kit_broke') == broke_before and time.time() < give_up_at:
            time.sleep(.05)
        console.expect(console.value('kit_broke') > broke_before, 'the mistake was caught')
        time.sleep(.3)
        console.shot('a mistake')
        self.change('Repaired')
        console.shot('repaired')

    def check_mistake_in_code(self):
        self.write_code(('stick() * 5', 'stick() * "5"'))
        error = self.error_of_patch()
        self.console.expect('src/lib.rs' in error, 'a mistake in the code is explained')
        print('  Mistake: ' + short_error(error))

    def error_of_patch(self):
        try:
            self.live.make_patch()
        except PatchFailed as failure:
            return str(failure)
        return ''

    def change(self, what, *replacements):
        """Saves the original code with these (old, new) texts replaced, and waits until the game runs it."""
        reloads_before = self.console.value('kit_reloads')
        self.write_code(*replacements)
        started = time.time()
        patch = self.send_patch(what)
        self.console.until('the new code', lambda: self.console.value('kit_reloads') > reloads_before)
        seconds = time.time() - started
        effect = 'starts again' if patch.starts_again else 'goes on'
        print(f'  {what}: {seconds:.2f} s, {len(patch.code) / 1024:.0f} KB, {effect}')
        self.console.frames_(20)

    def write_code(self, *replacements):
        code = self.original_code
        for old, new in replacements:
            code = code.replace(old, new)
        self.source.write_text(code)

    def send_patch(self, what):
        try:
            patch = self.live.make_patch()
        except PatchFailed as failure:
            raise FlowError(f'{what}: {str(failure)[:900]}') from failure
        self.console.conn.sendall(patch.message())
        return patch


def main():
    with copied_game():
        report = LiveCheck().run()
    print('PASS' if report['pass'] else 'FAIL', report['seconds'], report['error'] or '')
    print(ROOT / 'out' / COPY / 'pictures')
    sys.exit(not report['pass'])


if __name__ == '__main__':
    main()
