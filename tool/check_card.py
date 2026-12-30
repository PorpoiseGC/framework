"""Checks saves on a memory card in Dolphin: a second start, a save that grows, a damaged newest copy, a file with no good copy, another card, and the saves of older versions of Porpoise.

The program checks/card-check logs what it finds on the card when it starts, and the result of saving when it ends."""
import re
import shutil
import sys
import tempfile
from pathlib import Path

from builder import build
from game_session import GameDolphin
from workspace import ROOT, home, use_project

from gcdev.project import Project

GAME = 'card-check'

# A card file starts with Dolphin's own header. Then comes a block with the title and the icon, and then two copies of the save, of the same size.
COPIES_START = 64 + 8192
COUNTER = slice(4, 8)       # in a copy: a number that is higher in the newer one
DAMAGED_BYTE = 20           # in a copy: any byte of the saved data
QUESTION = 'This memory card already has a save of this game'
OLD_SAVES = ROOT / 'checks/card-check/saves'     # one for each version, with `runs` at 7


class CardCheck:
    def __init__(self, card):
        self.card = card / 'a'
        self.other_card = card / 'b'     # has a save of the same game, where `runs` is 7
        self.card.mkdir()
        self.other_card.mkdir()
        shutil.copy(OLD_SAVES / '0.1.0.gci', self.other_card)
        self.elf, _ = build(GAME)
        self.failures = 0

    def run_all(self):
        self.expect('no card', 'Missing runs 0 big 0', 'Missing', has_card=False)
        self.expect('first start', 'NoSave runs 0 big 0', 'Ready')
        self.expect('second start', 'Ready runs 1 big 0', 'Ready')
        self.expect('a save that grows', 'Ready runs 2 big 0', 'Ready', big=1)
        self.expect('after growing', 'Ready runs 3 big 20000', 'Ready')
        print('  files:', [f'{file.name} {file.stat().st_size}' for file in self.card.rglob('*.gci')])

        self.damage_newest_copy()
        self.expect('newest copy damaged', 'Ready runs 3 big 20000', 'Ready')
        self.expect('good again', 'Ready runs 4 big 20000', 'Ready')

        self.damage_both_copies()
        self.expect('both damaged', 'Damaged runs 0 big 0', 'Damaged')
        self.expect('over it, when asked', 'Damaged runs 0 big 0', 'Ready', over=1)
        self.expect('at last', 'Ready runs 1 big 0', 'Ready')

        for save in sorted(OLD_SAVES.glob('*.gci')):
            self.put_in(save)
            self.expect(f'a save of {save.stem}', 'Ready runs 7 big 0', 'Ready')
            self.expect(f'{save.stem} saved again', 'Ready runs 8 big 0', 'Ready', big=1)
            self.expect(f'{save.stem} after growing', 'Ready runs 9 big 20000', 'Ready')

        self.another_card()

    def another_card(self):
        """Checks a card that the player puts in while the game runs, before the first save of the game or after it. The save on that card must stay until the player decides."""
        for swap in ('before', 'after'):
            self.empty(self.card)
            self.expect(f'another card, {swap} a save', 'NoSave runs 0 big 0', 'Unread', swap=swap, answer=('A',))
            self.expect(f'its save is still there, {swap}', 'Ready runs 7 big 0', 'Ready')

        self.empty(self.card)
        self.expect('no answer before the end', 'NoSave runs 0 big 0', 'question', swap='after')
        self.expect('that save is still there', 'Ready runs 7 big 0', 'Ready')
        self.empty(self.card)
        self.expect('load the other save', 'NoSave runs 0 big 0', 'Ready runs 7 big 0', swap='before', answer=('D_DOWN', 'A'))
        self.expect('and go on from it', 'Ready runs 8 big 0', 'Ready')
        self.empty(self.card)
        self.expect('replace the other save', 'NoSave runs 0 big 0', 'Ready', swap='after', answer=('D_DOWN', 'D_DOWN', 'A'))
        self.expect('ours is there now', 'Ready runs 2 big 0', 'Ready')

    def empty(self, card):
        for file in card.rglob('*.gci'):
            file.unlink()

    def expect(self, what, at_start, at_end, has_card=True, answer=None, **settings):
        """Starts the program once with these settings, and compares what it logs. `answer` has the buttons that answer the question about another save."""
        said = []

        def flow(dolphin):
            said.append(dolphin.wait_log(r'card start (.*)', 10)[1])
            if 'swap' in settings:
                dolphin.wait_log(r'card changed Ok', 15)
                dolphin.see(QUESTION)
                dolphin.wait_seconds(1)
                dolphin.shot(what)
                if not answer:
                    said.append('question')
                    return
                for button in answer:
                    dolphin.press(button)
            # After the player loads another save, the game starts again and logs its start.
            said.append(dolphin.wait_log(r'card (?:end|start) (.*)', 15)[1])
            if said[-1].startswith('Ready runs'):
                dolphin.wait_log(r'card end Ready', 15)
            dolphin.shot(what)
            self.wait_for_the_file(dolphin)

        dolphin = GameDolphin(
            Project(home(GAME)), self.elf, label=re.sub(r'\W+', '-', what), args=settings,
            video=False, quiet=True, settings=self.dolphin_settings(has_card),
        )
        report = dolphin.run(flow)
        wanted = [at_start, at_end]
        if report['pass'] and said == wanted:
            print('PASS', what, said)
            return
        self.failures += 1
        print('FAIL', what, f'{said}, not {wanted}. {report["error"] or ""}')

    def wait_for_the_file(self, dolphin):
        """Waits until Dolphin has written the card to the Mac, which is a moment after the game wrote it. Otherwise this check would cut the file off."""
        content = lambda: [file.read_bytes() for file in sorted(self.card.rglob('*.gci'))]
        before = None
        while (now := content()) != before:
            before = now
            dolphin.wait_seconds(1.5)

    def dolphin_settings(self, has_card):
        """Puts a memory card in slot A (8, a card that is a folder on the Mac), or nothing (255)."""
        if not has_card:
            return {'SlotA': '255'}
        other = {'SlotB': '8', 'GCIFolderBPath': self.other_card, 'GCIFolderBPathOverride': self.other_card}
        return {'SlotA': '8', 'GCIFolderAPath': self.card, 'GCIFolderAPathOverride': self.card} | other

    def put_in(self, save):
        """Replaces the save on the card with one from another version, under the same name."""
        ours = next(self.card.rglob('*.gci'))
        ours.write_bytes(save.read_bytes())

    def damage_newest_copy(self):
        self.damage(1)

    def damage_both_copies(self):
        self.damage(2)

    def damage(self, count):
        """Changes one bit in the newest `count` copies."""
        file = next(self.card.rglob('*.gci'))
        content = bytearray(file.read_bytes())
        for start in copies_oldest_first(content)[-count:]:
            content[start + DAMAGED_BYTE] ^= 1
        file.write_bytes(content)


def copies_oldest_first(content):
    """Returns the positions of the two copies of the save, the older one first."""
    size = (len(content) - COPIES_START) // 2
    starts = [COPIES_START, COPIES_START + size]
    return sorted(starts, key=lambda start: content[start:start + size][COUNTER])


def main():
    use_project(ROOT)
    card = Path(tempfile.mkdtemp(prefix='card', dir='/tmp'))
    check = CardCheck(card)
    check.run_all()
    shutil.rmtree(card)
    sys.exit(check.failures > 0)


if __name__ == '__main__':
    main()
