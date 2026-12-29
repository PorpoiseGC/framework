"""Runs the tests that say `in_dolphin`. The program is full of them and plays itself; this starts it, listens how each went, and compares pictures.

One start of Dolphin is enough for many tests. The first round saves no pictures, which takes most of Dolphin's time. Tests that compare one, and tests that failed, then run once more with pictures."""
import dataclasses
import json
import re
import time
from concurrent.futures import ThreadPoolExecutor

from builder import TESTS, build
from game_session import GameDolphin
from sd_card import make_card
from unit_tests import print_test, print_total
from workspace import BOLD, DIM, END, home, short

from gcdev.project import Project

AS_FAST_AS_IT_CAN = '0'     # Dolphin's setting for the speed
LONGEST_TEST = 60           # seconds of the Mac
AT_ONCE = 3                 # Dolphins
MOST_IN_A_ROUND = 8         # tests with pictures in one Dolphin. A setting has room for 63 letters
FAILURE = '@failure'        # as in crates/porpoise/src/testing/in_dolphin.rs
MARK = re.compile(r'\bin_dolphin\s*,\s*\{')


@dataclasses.dataclass
class Result:
    number: int
    sentence: str
    passed: bool = False
    trouble: list = dataclasses.field(default_factory=list)
    place: str = ''
    needs_pictures: bool = False
    picture: str = ''       # of the screen when it failed

    def explanation(self):
        """The same lines as for a test on the Mac, and where the picture is."""
        at = [f'at {self.place.replace(" line ", ":")}'] if self.place else []
        picture = [f'The screen: {short(self.picture)}'] if self.picture else []
        return at + [line for line in self.trouble if line] + picture



def count_dolphin_tests(game):
    return sum(len(MARK.findall(file.read_text())) for file in (home(game) / 'src').rglob('*.rs'))


def test_in_dolphin(games, only=None, **options):
    """Runs and prints the tests of these games. Returns whether everything passed."""
    if not any(map(count_dolphin_tests, games)):
        print('\n  No test here plays the real program in Dolphin. How to write one: https://gamecube.guide/porpoise/docs/dolphin-tests/')
        return True
    started = time.time()
    passed = failed = 0
    for game in games:
        if not count_dolphin_tests(game):
            continue
        results = run_dolphin_tests(game, only, **options)
        print(f'\n  {BOLD}{game}{END} {DIM}in Dolphin{END}')
        for result in sorted(results, key=lambda result: not result.passed):
            print_test(result.sentence, result.passed, result.explanation())
        passed += sum(result.passed for result in results)
        failed += sum(not result.passed for result in results)
    print_total(passed, failed, time.time() - started)
    return failed == 0


def run_dolphin_tests(game, only=None, settings=None, args=None):
    """Returns a Result for each test. `settings` are Dolphin's, and `args` go to the program."""
    elf, _ = build(game, TESTS)
    make_card(game)

    def session(label, **options):
        options['args'] = (args or {}) | options['args']
        return TestSession(game, elf, label, settings=settings, **options)

    results = first_round(session, only)
    again = [result for result in results if result.needs_pictures or not result.passed]
    rounds = [again[start:start + MOST_IN_A_ROUND] for start in range(0, len(again), MOST_IN_A_ROUND)]
    with ThreadPoolExecutor(AT_ONCE) as pool:
        reports = list(pool.map(lambda numbered: round_with_pictures(session, *numbered), enumerate(rounds, 1)))
    write_last(game, reports)
    return results


def first_round(session, only):
    """A test can take the whole program with it. Then the next one begins with a new start."""
    results, first = [], 0
    while first is not None:
        run = session('in-dolphin', args={'from': first, 'only': (only or '').replace(' ', '_')})
        first = run.play()
        results += run.results
    return results


def round_with_pictures(session, number, results):
    """Adds what the pictures say to the results. Returns gcdev's report."""
    run = session(f'in-dolphin-{number}', args={'numbers': ','.join(str(result.number) for result in results), 'pictures': 1}, pictures=True)
    run.play()
    seen = {result.number: result for result in run.results}
    for result in results:
        again = seen.get(result.number)
        if not again:
            result.passed = False
            result.trouble.append(f'It did not run again for its pictures: {run.report_["error"]}')
            continue
        result.picture = again.picture
        if result.passed and not again.passed:
            result.passed, result.trouble, result.place = False, again.trouble, again.place
    return run.report_


class TestSession(GameDolphin):
    """One start of the program."""
    may_stop = True         # a broken test is over, and the next one runs
    limit = 600

    def __init__(self, game, elf, label, args, settings=None, pictures=False, **options):
        project = Project(home(game))
        self.results = []
        self.is_over = False
        self.wanted = None      # the picture that a test waits for
        self.saves_pictures = pictures
        sd = project.path(project.c['sd']) if project.c['sd'] else None
        super().__init__(
            project, elf, label=label, args=args, sd=sd, settings=project.c['dolphin'] | (settings or {}),
            **{'quiet': True, 'video': False, 'speed': AS_FAST_AS_IT_CAN} | options,
        )
        self.approved = project.dir / 'looks'

    def before_dolphin_starts(self):
        super().before_dolphin_starts()
        if not self.saves_pictures:
            file = self.tmp / 'Config/Dolphin.ini'
            file.write_text(file.read_text().replace('DumpFrames = True', 'DumpFrames = False'))

    def shot(self, name, force=False):
        if self.saves_pictures:
            super().shot(name, force)

    def play(self):
        """Returns the number of the test to go on with, when one took the whole program with it."""
        self.report_ = self.run(TestSession.listen)
        if self.is_over:
            return None
        if not self.results:
            raise SystemExit(f'The tests did not start: {self.report_["error"]}')
        last = self.results[-1]
        last.passed = False
        last.trouble.append(self.report_['error'])
        return last.number + 1

    def listen(self):
        while not self.is_over:
            before = len(self.results)
            self.until('the next test', lambda: self.is_over or self.wanted or len(self.results) > before, LONGEST_TEST)
            if self.wanted:
                name, self.wanted = self.wanted, None
                self.look_at(name)
                self.answer()

    def look_at(self, name):
        result = self.results[-1]
        if name == FAILURE:
            self.shot('failure')
            result.picture = str(self.dir / self.shots[-1]['file'])
            return
        self.match(name)
        picture = self.pictures_checked[-1]
        if picture['status'] == 'new':
            result.trouble.append(f'"{name}" has no approved picture yet. Look at it: {short(self.dir / picture["file"])}')
        elif picture['status'] == 'changed':
            result.trouble.append(f'{picture["share"]:.2%} of "{name}" looks different. What changed: {short(self.dir / picture["diff"])}')

    def answer(self):
        """The program waits for a button of the real controller, which the tests do not use."""
        self.hold('A')
        self.wait_frames(2)
        self.release('A')

    def line(self, text):
        if not text.startswith('@test '):
            super().line(text)
            return
        kind, _, rest = text.removeprefix('@test ').partition(' ')
        if kind == 'begin':
            number, _, sentence = rest.partition(' ')
            self.stopped = None
            self.results.append(Result(int(number), sentence))
        elif kind == 'look':
            self.wanted = rest
        elif kind == 'later':
            self.results[-1].needs_pictures = True
        elif kind == 'why':
            self.results[-1].trouble.append(rest)
        elif kind == 'fail':
            self.results[-1].place = rest
            if (self.stopped or '').startswith('broke'):
                self.results[-1].trouble.append(self.stopped)
        elif kind == 'pass':
            self.results[-1].passed = not self.results[-1].trouble
        elif kind == 'end':
            self.is_over = True


def write_last(game, reports):
    """`approve` looks here for new pictures."""
    folder = home(game) / '.gcdev'
    folder.mkdir(exist_ok=True)
    last = {'kind': 'in dolphin', 'when': time.strftime('%Y-%m-%d %H:%M'), 'results': reports}
    (folder / 'last.json').write_text(json.dumps(last, indent=1))
