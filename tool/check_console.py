"""Checks in Dolphin what a real console does to a game: slow frames, the Reset button, an open disc lid, a program that ends, and a model with many faces.

The program checks/console-check does one of these at a time and logs what it sees. Name a check to run only that one: `python3 tool/check_console.py rumble`."""
import argparse
import re
import shutil
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from builder import build
from game_session import GameDolphin
from samples import Disc
from workspace import ROOT, home, output, use_project

from gcdev import pack
from gcdev.elf import ARGS_MARK
from gcdev.project import Project

GAME = 'console-check'
SLOW = 25               # milliseconds for each frame, so the TV shows two in that time
VERY_SLOW = 200
PRESSES = 8
DOLPHINS_AT_ONCE = 6    # without --jobs
NUMBERS = ['check_updates', 'check_real_presses', 'check_presses', 'check_files', 'check_bytes', 'check_save', 'check_kept']


class ConsoleCheck:
    def __init__(self):
        self.elf, _ = build(GAME)
        self.banner = self.make_banner()
        self.cards = {}

    def all(self):
        """Returns the name of each check, its function, the milliseconds that a frame takes, and whether it starts from a disc."""
        return [
            ('speed', self.speed, 0, False),
            ('speed, slow', self.speed, SLOW, False),
            ('rumble', self.rumble, 0, False),
            ('rumble, slow', self.rumble, SLOW, False),
            ('repeat', self.repeat, 0, False),
            ('repeat, slow', self.repeat, SLOW, False),
            ('presses', self.presses, VERY_SLOW, False),
            ('reset', self.reset, 0, False),
            ('quit', self.quit, 0, False),
            ('model', self.model, 0, False),
            ('lid', self.lid, 0, True),
            ('lid closes', self.lid_closes, 0, True),
        ]

    def run(self, check):
        """Runs one check: one start of the program, with a memory card of its own."""
        name, flow, slow, from_disc = check
        what = re.match(r'\w+', name)[0]
        label = re.sub(r'\W+', '-', name)
        card = Path(tempfile.mkdtemp(prefix='card', dir='/tmp'))
        dolphin = GameDolphin(
            Project(home(GAME)), self.elf, label=label, args={'what': what, 'slow': slow}, watch=NUMBERS, video=False, quiet=True,
            settings={'SlotA': '8', 'GCIFolderAPath': card, 'GCIFolderAPathOverride': card, 'AutoDiscChange': 'True'},
        )
        dolphin.approved = home(GAME) / 'approved'
        if from_disc:
            dolphin.program = self.disc(label, f'what={what}', twice=flow == self.lid_closes)
        self.cards[label] = card
        try:
            report = dolphin.run(flow)
        finally:
            shutil.rmtree(card)
        return name, report['pass'], report['error'] or ''

    # ---- the checks ----

    def speed(self, gc):
        """Checks that a slow game has the same number of updates in a second."""
        took = int(gc.wait_log(r'300 updates took (\d+) ms', 30)[1])
        gc.expect(4750 <= took <= 5250, f'300 updates took {took} ms, and 5000 were right')

    def rumble(self, gc):
        ran = int(gc.wait_log(r'motor ran (\d+) updates', 20)[1])
        gc.expect(56 <= ran <= 64, f'asked for 60 updates of rumble, and the motor ran {ran}')

    def repeat(self, gc):
        """The first step comes at once, the second after 23 updates, and then one every 7."""
        gc.wait_frames(30)
        gc.stick(1, 0)
        steps = [int(gc.wait_log(r'menu step at (\d+)', 20)[1]) for _ in range(5)]
        waits = [later - earlier for earlier, later in zip(steps, steps[1:])]
        gc.expect(all(abs(wait - right) <= 2 for wait, right in zip(waits, (23, 7, 7, 7))), f'a held stick stepped after {waits} updates, not after 23, 7, 7 and 7')

    def presses(self, gc):
        """Each press is shorter than a frame. The program also reads the controller's register all the time, which counts the presses that arrived."""
        gc.wait_log('check begins')
        gc.wait(1)
        for number in range(PRESSES):
            gc.press('A', .05)
            gc.wait(.3 + .02 * number)
        gc.wait(1)
        real, seen = gc.value('check_real_presses'), gc.value('check_presses')
        gc.expect(real >= PRESSES - 1, f'only {real} of {PRESSES} presses reached the console, so this says nothing')
        gc.expect(seen == real, f'the game saw {seen} of {real} short presses')

    def reset(self, gc):
        """Dolphin presses the Reset button when B, X and START are held for three seconds."""
        gc.wait_log('check begins')
        for button in ('B', 'X', 'START'):
            gc.hold(button)
        self.wait_for_the_end(gc, 'Reset')

    def quit(self, gc):
        """The program saves and ends in the same update. The save must be on the card, which is a folder on the Mac."""
        gc.wait_log('check begins')
        self.wait_for_the_end(gc, 'quit()')
        files = [file.name for file in self.cards[gc.label].rglob('*.gci')]
        gc.expect(files, 'the save reached the memory card before the program ended')

    def wait_for_the_end(self, gc, reason):
        """Waits until Dolphin closes. It does that when a program ends that no launcher started, and also after a crash. So the program logs that it ended in good order."""
        end = time.time() + 8
        while gc.alive() and time.time() < end:
            time.sleep(.05)
        gc.expect(not gc.alive(), f'the program ended after {reason}')
        gc.pump()
        gc.expect('check ends' in gc.text, f'after {reason} the program must end normally. It crashed, or did not log its end')

    def model(self, gc):
        """Compares screenshots of a model with many faces. Porpoise cuts it into pieces and leaves out those that face away. A piece that is missing by mistake leaves a hole."""
        gc.wait_log('check begins')
        gc.match('model from the front')
        gc.press('A')
        gc.match('model from behind')

    def lid(self, gc):
        """The lid stays open. The player must see a message, and the memory card must still work."""
        gc.wait_value('check_updates', lambda updates: updates > 500, timeout=20)
        gc.expect(gc.value('check_files') == 1, 'the first file came before the lid opened, and the second one waits')
        gc.shot('lid open')
        gc.expect(gc.value('check_save') == 1, 'the save on the memory card did not wait for the disc')
        gc.see('lid of')

    def lid_closes(self, gc):
        """The lid closes after a second, because Dolphin has another disc to put in. Only a real console can show whether the read goes on. Dolphin says that it has the drive of a Wii, and libogc2 stops at a drive that it does not know."""
        gc.wait_value('check_updates', lambda updates: updates > 160, timeout=20)
        gc.see('lid of')
        gc.dont_see('lid of')
        gc.wait_value('check_save', 1, timeout=10)

    # ---- a disc ----

    def make_banner(self):
        picture = output(GAME) / 'banner.png'
        pack.make_picture(picture, 'Check', 96, 32)
        return pack.banner(picture, 'Console check', 'Porpoise', 'A check')

    def disc(self, label, args, twice):
        """Makes a disc with this program and two files. Dolphin gives no settings to a disc, so they are written into the program."""
        program = bytearray(self.elf.with_suffix('.dol').read_bytes())
        at = program.index(ARGS_MARK)
        program[at:at + 256] = f'{args};see=1'.encode().ljust(256, b'\0')
        image = Disc(pack.disc(Project(home(GAME)), bytes(program), self.banner, 'Console check', 'NTSC-U', 'ZPC'))
        image.add({'one.bin': bytes(1000), 'two.bin': bytes(2000)})
        file = output(GAME) / f'{label}.iso'
        file.write_bytes(image.finish())
        if not twice:
            return file
        both = file.with_suffix('.m3u')
        both.write_text(f'{file}\n{file}\n')
        return both


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('wanted', nargs='*', metavar='CHECK', help='run only the checks whose names start with this')
    parser.add_argument('--jobs', type=int, default=DOLPHINS_AT_ONCE, help='how many Dolphins run at once')
    args = parser.parse_args()
    use_project(ROOT)
    console = ConsoleCheck()
    wanted = args.wanted
    checks = [check for check in console.all() if not wanted or any(check[0].startswith(word) for word in wanted)]
    with ThreadPoolExecutor(args.jobs) as pool:
        results = list(pool.map(console.run, checks))
    for name, passed, error in results:
        print('PASS' if passed else 'FAIL', name, error)
    sys.exit(not all(passed for _, passed, _ in results))


if __name__ == '__main__':
    main()
