"""Checks live changes to a running game in Dolphin, without a window. New code keeps the values, a changed type starts the scene again, new images and views appear, and the game survives mistakes.

It uses a new game from `porpoise new`, so it also checks the template."""
import shutil
import sys
import time

from art import Canvas
from builder import stop_container
from game_session import GameConsole
from live import Live, PatchFailed, short_error
from new import make
from workspace import ROOT, use_project

from gcdev.project import Project
from gcdev.session import FlowError

GAME = 'live-check'
HOME = ROOT / 'target' / GAME
LONGEST_RUN = 100       # seconds
PLAY = 'impl Scene for Play {'
PLAY_WITH_VIEW = PLAY + ' fn view(&mut self, ui: &mut Ui) { view_file!(ui, "live"); } '
VIEW = '<column class="pt-20 text-center">{{ self.score }} so far</column>\n'
STEER = 'self.ship += stick() * 5'
WORDS = 'center!(430, "Fly to the star. Score: {}", self.score)'


def make_game():
    """Makes a new game. What Cargo compiled last time stays, so each file gets the time of now."""
    for folder in ('src', 'views', 'assets', 'flows', '.gcdev'):
        shutil.rmtree(HOME / folder, ignore_errors=True)
    fresh = HOME.with_name(f'{GAME}-fresh') / GAME
    shutil.rmtree(fresh.parent, ignore_errors=True)
    make(fresh)
    shutil.copytree(fresh, HOME, dirs_exist_ok=True, copy_function=shutil.copyfile)
    shutil.rmtree(fresh.parent)


class LiveCheck:
    def __init__(self):
        self.source = HOME / 'src/lib.rs'
        self.source.write_text(self.source.read_text().replace(PLAY, PLAY_WITH_VIEW))
        self.view = HOME / 'views/live.blade'
        self.view.parent.mkdir()
        self.view.write_text(VIEW)
        self.live = Live(GAME)
        self.picture = HOME / 'assets/star.png'
        self.original_code = self.source.read_text()
        for expected in (PLAY, STEER, WORDS):
            assert expected in self.original_code, f'template/src/lib.rs must have {expected}, because this check replaces it'
        self.console = None

    def run(self):
        """Runs the check over the connection for a real console, with Dolphin in its place. Returns gcdev's report."""
        console = GameConsole(
            Project(self.live.folder), self.live.elf, label='live', rehearse=True, watch=['porpoise_reloads', 'porpoise_broke'],
        )
        console.port = 0        # any free one, so that another check can run at the same time
        console.limit = LONGEST_RUN
        self.console = console
        return console.run(self.flow)

    def flow(self, console):
        console.wait_seconds(.5)
        console.push_stick(0, -1, 40)  # up to the star, for one point
        console.wait_seconds(1.5)
        console.shot('before')
        self.check_new_code()
        self.check_new_view()
        self.check_new_picture()
        self.check_new_shape()
        self.check_mistake_while_running()
        self.check_mistake_in_code()

    def check_new_code(self):
        self.change('Green words, same game', (WORDS, 'text_color(GREEN); ' + WORDS.replace('Score', 'Points')))
        self.console.shot('green words')
        self.change('A larger star', ('draw(STAR, self.star)', 'draw(STAR.scale(3.0), self.star)'))
        self.console.shot('larger')

    def check_new_view(self):
        self.view.write_text(VIEW.replace('text-center', 'text-center text-pink'))
        self.change('A pink view, same game')
        self.console.shot('pink view')
        self.view.write_text(VIEW.replace('self.score', 'self.scoer'))
        error = self.error_of_patch()
        self.console.expect('views/live.blade:1' in error, 'a mistake in a view is explained')
        print('  mistake: ' + short_error(error))
        self.view.write_text(VIEW)

    def check_new_picture(self):
        Canvas(32).circle(16, 16, 14, '#b478ff').save(self.picture)
        self.change('A new picture')
        self.console.wait_seconds(.5)
        self.console.shot('new picture')

    def check_new_shape(self):
        self.change(
            'One more value',
            ('    score: i32,\n', '    score: i32,\n    level: i32,\n'),
            ('score: 0 }', 'score: 0, level: 7 }'),
            (WORDS, 'center!(420, "Level {}", self.level)'),
        )
        self.console.shot('new shape')

    def check_mistake_while_running(self):
        """The game reads past the end of a list. It must show a message, and go on after a repair."""
        console = self.console
        console.may_stop = True
        broke_before = console.value('porpoise_broke')
        keep_on_screen = 'self.ship.keep_on_screen();'
        read_past_end = 'if every(20) { let none: Vec<i32> = vec![]; self.score = none[self.score as usize]; }'
        self.write_code((keep_on_screen, f'{keep_on_screen} {read_past_end}'))
        self.send_patch('A mistake')

        give_up_at = time.time() + 8
        while console.value('porpoise_broke') == broke_before and time.time() < give_up_at:
            time.sleep(.05)
        console.expect(console.value('porpoise_broke') > broke_before, 'the mistake was caught')
        time.sleep(.3)
        console.shot('a mistake')
        self.change('Repaired')
        console.shot('repaired')

    def check_mistake_in_code(self):
        self.write_code((STEER, STEER.replace('5', '"5"')))
        error = self.error_of_patch()
        self.console.expect('src/lib.rs' in error, 'a mistake in the code is explained')
        print('  mistake: ' + short_error(error))

    def error_of_patch(self):
        try:
            self.live.make_patch()
        except PatchFailed as failure:
            return str(failure)
        return ''

    def change(self, what, *replacements):
        """Saves the original code with each (old, new) text replaced, and waits until the game runs it."""
        reloads_before = self.console.value('porpoise_reloads')
        self.write_code(*replacements)
        started = time.time()
        patch = self.send_patch(what)
        self.console.until('the new code', lambda: self.console.value('porpoise_reloads') > reloads_before)
        seconds = time.time() - started
        effect = 'starts again' if patch.starts_again else 'goes on'
        print(f'  {what}: {seconds:.2f} s, {len(patch.code) / 1024:.0f} KB, {effect}')
        self.console.wait_frames(20)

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
    make_game()
    use_project(HOME)
    report = LiveCheck().run()
    stop_container()
    print('PASS' if report['pass'] else 'FAIL', report['seconds'], report['error'] or '')
    print(report['folder'])
    sys.exit(not report['pass'])


if __name__ == '__main__':
    main()
