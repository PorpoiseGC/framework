"""Starts a game with the saves of each earlier release, and checks that it shows the same text as that release did.

`tool/old-saves/VERSION/GAME.gci` is a save, as a card file of Dolphin. `GAME.json` beside it has the scene and the text that the old version showed at its start. A game has no files here if its first scene shows nothing from the save, because they would test nothing.

`python3 tool/old_saves.py star-catcher --write 0.2.0` makes both files with this copy of Porpoise. Run it for each game that saves, before a release."""
import argparse
import json
import shutil
import sys
import tempfile
from pathlib import Path

import workspace  # noqa: F401, first because it tells Python where gcdev is
from builder import build
from game_session import GameDolphin
from random_play import BUTTONS, moves
from workspace import ROOT, choose_game, home

from gcdev.project import Project

SAVES = ROOT / 'tool/old-saves'
SEED = 5
MOVES_TO_WRITE = 260
SECONDS_TO_START = 30       # of the Mac, for a game that loads a lot
FRAMES_TO_START = 60        # after its first text. The game has read the card by then


def saves_for(game):
    return sorted(SAVES.glob(f'*/{game}.gci'))


def with_card(game, elf, save, label, flow):
    """Plays with a card that has this save, or with an empty card. Returns gcdev's report and the card file after the run."""
    card = Path(tempfile.mkdtemp(prefix='card', dir='/tmp'))
    try:
        if save:
            shutil.copy(save, card)
        settings = {'SlotA': '8', 'GCIFolderAPath': card, 'GCIFolderAPathOverride': card}
        dolphin = GameDolphin(Project(home(game)), elf, label=label, args={'seed': 1}, quiet=True, video=False, settings=settings)
        dolphin.limit = 60 + MOVES_TO_WRITE * 2
        report = dolphin.run(flow)
        return report, next((file.read_bytes() for file in card.rglob('*.gci')), None)
    finally:
        shutil.rmtree(card)


def first_screen(game, elf, save, label):
    seen = {}

    def flow(dolphin):
        dolphin.until('the first words', lambda: dolphin.screen.lines, SECONDS_TO_START)
        dolphin.wait_frames(FRAMES_TO_START)
        seen.update(scene=dolphin.screen.scene, lines=dolphin.screen.lines)
        dolphin.dont_see('damaged')
    report, _ = with_card(game, elf, save, label, flow)
    return seen, report['error']


def check(game):
    """Returns what is wrong with the saves of earlier versions, or an empty text."""
    elf, _ = build(game)
    for save in saves_for(game):
        version = save.parent.name
        seen, error = first_screen(game, elf, save, f'save-{version}')
        if error:
            return f'with the save of {version}: {error}'
        expected = json.loads(save.with_suffix('.json').read_text())
        if seen != expected:
            return f'with the save of {version}, the game shows {seen}. Version {version} showed {expected}'
    return ''


def write(game, version):
    """Plays the game with random buttons, and keeps its save and the text of its first scene."""
    def play(dolphin):
        for what, where in moves(SEED, MOVES_TO_WRITE):
            if what in BUTTONS:
                dolphin.press(what)
            else:
                dolphin.stick(*where)
        dolphin.stick(0, 0)
        dolphin.wait_seconds(2)
    elf, _ = build(game)
    report, content = with_card(game, elf, None, 'write-save', play)
    if report['error'] or not content:
        raise SystemExit(report['error'] or f'{game} saved nothing in this run')
    without, _ = first_screen(game, elf, None, 'write-words')
    save = SAVES / version / f'{game}.gci'
    save.parent.mkdir(parents=True, exist_ok=True)
    save.write_bytes(content)
    seen, _ = first_screen(game, elf, save, 'write-words')
    if seen == without:
        save.unlink()
        raise SystemExit(f'{game} shows the same text with and without this save, so the save would test nothing')
    save.with_suffix('.json').write_text(json.dumps(seen, indent=1) + '\n')
    print(f'{save.relative_to(ROOT)}: {seen}')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('game', nargs='?')
    parser.add_argument('--write', metavar='VERSION', help='make a save with this copy of Porpoise, and keep it under this version')
    arguments = parser.parse_args()
    game = choose_game(arguments.game)
    if arguments.write:
        write(game, arguments.write)
        return
    trouble = check(game)
    print(trouble or f'PASS {len(saves_for(game))} old saves')
    sys.exit(bool(trouble))


if __name__ == '__main__':
    main()
