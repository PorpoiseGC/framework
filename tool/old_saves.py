"""Starts a game with the saves that each earlier release wrote, and looks whether it shows the same words as that release did.

A save is in `tool/old-saves/VERSION/GAME.gci`, a card file as Dolphin keeps it, and `GAME.json` beside it has the scene and the words that the old version showed with it at the start. A game whose first scene shows nothing of its save has none here, because that would test nothing. `python3 tool/old_saves.py star-catcher --write 0.2.0` makes both from the version that is here. Do that for each game that saves, when a version is released."""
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
SECONDS_TO_START = 30       # of the Mac, for a program that loads much
FRAMES_TO_START = 60        # after its first words. The card was read by then


def saves_for(game):
    return sorted(SAVES.glob(f'*/{game}.gci'))


def with_card(game, elf, save, label, flow):
    """Plays with a card that has this save, or with an empty one. Returns gcdev's report and the card file afterwards."""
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
    """What is wrong with the saves of earlier versions, or nothing."""
    elf, _ = build(game)
    for save in saves_for(game):
        version = save.parent.name
        seen, error = first_screen(game, elf, save, f'save-{version}')
        if error:
            return f'with the save of {version}: {error}'
        expected = json.loads(save.with_suffix('.json').read_text())
        if seen != expected:
            return f'with the save of {version} it shows {seen}, and {version} itself showed {expected}'
    return ''


def write(game, version):
    """Plays until there is a save."""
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
        raise SystemExit(report['error'] or f'{game} saved nothing while it was played')
    without, _ = first_screen(game, elf, None, 'write-words')
    save = SAVES / version / f'{game}.gci'
    save.parent.mkdir(parents=True, exist_ok=True)
    save.write_bytes(content)
    seen, _ = first_screen(game, elf, save, 'write-words')
    if seen == without:
        save.unlink()
        raise SystemExit(f'{game} shows the same words with and without this save, so it would test nothing')
    save.with_suffix('.json').write_text(json.dumps(seen, indent=1) + '\n')
    print(f'{save.relative_to(ROOT)}: {seen}')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('game', nargs='?')
    parser.add_argument('--write', metavar='VERSION', help='keep a save of the version that is here, under this name')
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
