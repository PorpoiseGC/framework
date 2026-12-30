"""The commands that run a game in Dolphin without a window: scripts with pictures, and budgets. The work is gcdev's."""
import argparse
import contextlib
import sys

from builder import build
from dolphin_tests import count_dolphin_tests, test_in_dolphin
from game_session import use_game_sessions
from sd_card import make_card
from workspace import DOLPHINS, choose_game, home, short

from gcdev import cli

PICTURES = 240                  # that perf measures
PICTURES_WITH_FLOW = 2700       # 45 seconds

# Dolphin 2612 and later leave out some of the cache's work, and then right programs fail too. gcdev's Dolphin is older. If a newer one takes its place, add CPUCore=0, the slow and exact processor.
LIKE_A_CONSOLE = ['AccurateCPUCache=True']

# gcdev's commands expect everything that its own command line can set.
GCDEV_OPTIONS = {
    'names': [],
    'no_build': True,
    'console': False,
    'rehearse': False,
    'backend': None,
    'arg': [],
    'set': [],
    'jobs': DOLPHINS,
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


def check_command(arguments):
    """Runs the tests in Dolphin and the scripts with approved pictures again, as a console would: with a real cache between the processor and the chips, and with junk in the memory that nobody has used. Dolphin forgives mistakes with both. Then its pictures differ, or the game stops."""
    game = choose_game(arguments.game)
    names = arguments.names or approved_flows(game)
    has_tests = count_dolphin_tests(game) and not arguments.names
    if not names and not has_tests:
        raise SystemExit(f'{short(home(game))} has no approved pictures to compare with. docs/scripts.md shows how to make them')
    settings = dict(setting.split('=') for setting in LIKE_A_CONSOLE)
    if has_tests and not test_in_dolphin([game], settings=settings, args={'junk': 1}):
        raise SystemExit(1)
    if not names:
        return
    build(game)
    make_card(game)
    run_gcdev(cli.cmd_flow, game, names=names, set=LIKE_A_CONSOLE, arg=['junk=1'])


def approved_flows(game):
    folders = (home(game) / 'flows/approved').glob('*/')
    return sorted(folder.name for folder in folders)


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
    settings = cli.load(home(game) / 'flows' / f'{flow}.py').get('DOLPHIN', {})
    return [f'{name}={value}' for name, value in settings.items()]


def run_gcdev(command, game, **options):
    """Runs one of gcdev's commands in the game's folder, where it looks for gcdev.toml, and ends with its exit code."""
    use_game_sessions()
    with contextlib.chdir(home(game)):
        sys.exit(command(argparse.Namespace(**(GCDEV_OPTIONS | options))))
