"""Plays a game with random buttons, to find mistakes that no script finds. The same seed gives the same moves, so you can repeat a failure: `python3 tool/random_play.py star-catcher --seeds 7`.

The game must not crash, stop, or show only one color for long. It pauses between two moves, as with `pause_after` in a script, and its random numbers start from the same seed. So the result does not depend on the speed of the Mac."""
import argparse
import random
import sys

import workspace  # noqa: F401, first because it tells Python where gcdev is
from builder import build
from game_session import GameDolphin
from sd_card import card_image, make_card
from workspace import choose_game, home

from gcdev import cli
from gcdev.project import Project
from gcdev.session import FlowError

SEEDS = (1, 2, 3)
MOVES = 200
UPDATES = 20                # of the game after each change. A move has two changes, so 200 moves are over two minutes of the game
BUTTONS = {'A': 8, 'B': 3, 'D_UP': 3, 'D_DOWN': 4, 'D_LEFT': 3, 'D_RIGHT': 4, 'START': 1, 'X': 2, 'Y': 2, 'Z': 1, 'L': 1, 'R': 1}
SHARE_OF_STICK = .35        # of the moves
BETWEEN_LOOKS = 15          # moves
MOST_BLANK_LOOKS = 4        # in a row, which is longer than a fade
SECONDS_FOR_A_MOVE = 60     # of the Mac. A game that takes longer is frozen, and not only slow


def moves(seed, count):
    """Yields what the player does: a button, or a position of the stick."""
    chance = random.Random(seed)
    for _ in range(count):
        if chance.random() < SHARE_OF_STICK:
            yield 'stick', (chance.choice((-1, -.5, 0, .5, 1)), chance.choice((-1, -.5, 0, .5, 1)))
        else:
            yield chance.choices(list(BUTTONS), BUTTONS.values())[0], None


class RandomPlay:
    def __init__(self, game, seed, count=MOVES):
        self.game, self.seed, self.count = game, seed, count
        self.done = []
        self.blank = 0

    def run(self, elf):
        """Returns gcdev's report. Its `error` has the command that repeats the run."""
        project = Project(home(self.game))
        image = card_image(self.game)
        dolphin = GameDolphin(
            project, elf, label=f'random-{self.seed}', args={'pause_after': UPDATES, 'seed': self.seed}, quiet=True, video=False,
            sd=image if image.exists() else None, settings=project.c['dolphin'],
        )
        dolphin.limit = 60 + self.count * 4
        dolphin.patience = SECONDS_FOR_A_MOVE
        report = dolphin.run(self.flow)
        if not report['pass']:
            last = ', '.join(name if where is None else f'stick {where}' for name, where in self.done[-6:])
            report['error'] = (
                f'with seed {self.seed}, after {len(self.done)} moves (the last: {last}): {report["error"]}\n'
                f'    To repeat it: python3 tool/random_play.py {self.game} --seeds {self.seed} --moves {len(self.done) + 5}'
            )
        return report

    def flow(self, dolphin):
        for number, (what, where) in enumerate(moves(self.seed, self.count), 1):
            self.done.append((what, where))
            if where is None:
                dolphin.tap(what)
            elif where != (0, 0):       # in the middle, nothing changes, and the game would stay paused
                dolphin.tilt_stick(*where)
            if number % BETWEEN_LOOKS == 0:
                self.look(dolphin)

    def look(self, dolphin):
        dolphin.shot(f'move {len(self.done)}')
        self.blank = self.blank + 1 if dolphin.colors() <= 1 else 0
        if self.blank == MOST_BLANK_LOOKS:
            raise FlowError(f'the screen had one color for {(MOST_BLANK_LOOKS - 1) * BETWEEN_LOOKS} moves')


def play(game, seeds=SEEDS, count=MOVES):
    """Plays the game once with each seed, one after the other. Returns the reports."""
    elf, _ = build(game)
    make_card(game)
    return [RandomPlay(game, seed, count).run(elf) for seed in seeds]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('game', nargs='?')
    parser.add_argument('--seeds', type=int, nargs='+', default=SEEDS)
    parser.add_argument('--moves', type=int, default=MOVES)
    arguments = parser.parse_args()
    reports = play(choose_game(arguments.game), arguments.seeds, arguments.moves)
    good = [cli.say(report) for report in reports]
    print(f'Screenshots: {reports[0]["folder"]}')
    sys.exit(not all(good))


if __name__ == '__main__':
    main()
