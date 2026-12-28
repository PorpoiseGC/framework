"""Checks the disc with all programs: starts each one from the launcher, and comes back with START and Z.

A release says nothing to the Mac, so this looks at pictures. A program must show something other than the launcher and more than one colour, and afterwards the launcher must be there again with the same program chosen. Look at the pictures too: python3 tool/sheet.py makes one sheet of them."""
import sys
from concurrent.futures import ThreadPoolExecutor

import workspace  # noqa: F401, first because it tells Python where gcdev is
from samples import LAUNCHER, make_disc, samples
from workspace import GAMES, ROOT

from gcdev import media
from gcdev.project import Project
from gcdev.session import Dolphin

AT_ONCE = 3     # Dolphins
SAME = .002     # the share of dots that may differ
SECONDS_TO_START = 6
SECONDS_TO_COME_BACK = 15


class DiscDolphin(Dolphin):
    def memory(self):
        """gcdev watches some addresses of the launcher, but other programs use them for something else."""


class Round:
    """One Dolphin that visits some of the programs, all in one run."""

    def __init__(self, disc, number):
        self.names = samples()
        self.mine = range(number, len(self.names), AT_ONCE)
        self.label = f'samples-{number + 1}'
        self.disc = disc

    def run(self):
        elf = ROOT / 'out' / LAUNCHER / f'{LAUNCHER}-release.elf'
        self.dolphin = DiscDolphin(Project(GAMES / LAUNCHER), elf, label=self.label, video=False)
        self.dolphin.program = self.disc
        self.dolphin.limit = 60 + 40 * len(self.mine)
        return self.dolphin.run(self.flow)

    def flow(self, dolphin):
        self.wait_for_launcher()
        chosen = 0
        for number in self.mine:
            for _ in range(number - chosen):
                dolphin.press('D_DOWN')
            chosen = number
            self.visit(self.names[number])

    def visit(self, name):
        dolphin = self.dolphin
        dolphin.step(name)
        dolphin.wait(.5)
        before = self.shot(f'{name} chosen')
        dolphin.press('A')
        dolphin.wait(SECONDS_TO_START)
        program = self.shot(name)
        dolphin.expect(self.difference(before, program) > .05, f'{name} started')
        dolphin.expect(media.colors(program) > 1, f'{name} shows something')
        dolphin.hold('START')
        dolphin.hold('Z')
        dolphin.until(f'the launcher after {name}', lambda: self.is_back(before), SECONDS_TO_COME_BACK)
        dolphin.release('START')
        dolphin.release('Z')

    def wait_for_launcher(self):
        """The pictures of the programs come in one after the other, so wait until nothing changes any more."""
        self.dolphin.wait(4)

    def is_back(self, before):
        after = self.shot('back')
        same = self.difference(before, after) < SAME
        after.unlink()
        self.dolphin.shots.pop()
        return same

    def shot(self, name):
        self.dolphin.shot(name)
        return self.dolphin.dir / self.dolphin.shots[-1]['file']

    def difference(self, one, other):
        picture = self.dolphin.dir / 'difference.png'
        share = media.difference(one, other, picture, ())
        picture.unlink(missing_ok=True)
        return share


def main():
    disc = make_disc()
    rounds = [Round(disc, number) for number in range(AT_ONCE)]
    with ThreadPoolExecutor(AT_ONCE) as pool:
        reports = list(pool.map(Round.run, rounds))
    for report in reports:
        print('PASS' if report['pass'] else 'FAIL', report['label'], report['error'] or '', report['folder'])
    sys.exit(not all(report['pass'] for report in reports))


if __name__ == '__main__':
    main()
