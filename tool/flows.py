"""The commands that run a game in Dolphin without a window: scripts with pictures, and budgets. The work is gcdev's."""
import argparse
import contextlib
import sys

from builder import build
from game_session import use_game_sessions
from sd_card import make_card
from workspace import GAMES, choose_game

from gcdev import cli

PICTURES = 240                  # that perf measures
PICTURES_WITH_FLOW = 2700       # 45 seconds

# gcdev's commands expect everything that its own command line can set.
GCDEV_OPTIONS = {
    'names': [],
    'no_build': True,
    'console': False,
    'rehearse': False,
    'backend': None,
    'arg': [],
    'set': [],
    'jobs': 3,
    'no_video': True,
    'speed': '1.0',
    'scene': None,
    'frames': PICTURES,
    'warmup': 30,
    'hz': 1009,
    'flow': None,
    'save': False,
}


def flow_command(arguments):
    game = choose_game(arguments.game)
    build(game)
    make_card(game)
    run_gcdev(cli.cmd_flow, game, names=arguments.names, no_video=not arguments.video)


def approve_command(arguments):
    run_gcdev(cli.cmd_approve, choose_game(arguments.game), names=arguments.names)


def perf_command(arguments):
    game = choose_game(arguments.game)
    build(game)
    make_card(game)
    pictures = arguments.frames or (PICTURES_WITH_FLOW if arguments.flow else PICTURES)
    run_gcdev(
        cli.cmd_perf, game,
        flow=arguments.flow, frames=pictures, save=arguments.save, scene=arguments.budget,
        set=settings_of_flow(game, arguments.flow),
        arg=['see=1'] if arguments.flow else [],    # a script waits for words on the screen, and the game only tells them when asked
    )


def settings_of_flow(game, flow):
    """The settings for Dolphin at the top of a flow. gcdev only looks at them when it runs the flow as a test."""
    if not flow:
        return []
    settings = cli.load(GAMES / game / 'flows' / f'{flow}.py').get('DOLPHIN', {})
    return [f'{name}={value}' for name, value in settings.items()]


def run_gcdev(command, game, **options):
    """Runs one of gcdev's commands in the game's folder, where it looks for gcdev.toml, and ends with its exit code."""
    use_game_sessions()
    with contextlib.chdir(GAMES / game):
        sys.exit(command(argparse.Namespace(**(GCDEV_OPTIONS | options))))
