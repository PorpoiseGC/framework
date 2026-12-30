"""The commands that run a script in Dolphin without a window: flow, check, approve and perf. gcdev does the work."""
import argparse
import contextlib
import sys

from builder import build
from dolphin_tests import count_dolphin_tests, test_in_dolphin
from game_session import use_game_sessions
from sd_card import make_card
from workspace import DOLPHINS, choose_game, home, short

from gcdev import cli

FRAMES = 240                  # that perf measures
SKIPPED = 30                  # frames before them
FRAMES_WITH_FLOW = 2700       # 45 seconds

# Dolphin 2612 and later copy less of the processor's cache, so correct programs fail there too. gcdev's own Dolphin is older. If a newer one replaces it, add CPUCore=0, the slow and exact processor.
LIKE_A_CONSOLE = ['AccurateCPUCache=True']

# The options that gcdev's own command line can set. Its commands expect all of them.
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
    'frames': FRAMES,
    'warmup': SKIPPED,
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
    """Runs the tests in Dolphin and the scripts with approved screenshots again, with two things that a console has: a real cache between the processor and the chips, and junk in unused memory. A game with a mistake there shows other screenshots, or stops."""
    game = choose_game(arguments.game)
    names = arguments.names or approved_flows(game)
    has_tests = count_dolphin_tests(game) and not arguments.names
    if not names and not has_tests:
        raise SystemExit(f'{short(home(game))} has no approved screenshots. How to make them: https://gamecube.guide/porpoise/docs/scripts/')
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
    frames = arguments.frames or (FRAMES_WITH_FLOW if arguments.flow else FRAMES)
    run_gcdev(
        cli.cmd_perf, game,
        flow=arguments.flow, frames=frames, warmup=arguments.skip or SKIPPED, save=arguments.save, scene=arguments.budget,
        set=settings_of_flow(game, arguments.flow),
        arg=['see=1'] if arguments.flow else [],    # a script waits for text on the screen, and the game only reports its text with this setting
    )


def settings_of_flow(game, flow):
    """Returns the settings for Dolphin at the top of a script. gcdev only reads them when it runs the script as a test."""
    if not flow:
        return []
    settings = cli.load(home(game) / 'flows' / f'{flow}.py').get('DOLPHIN', {})
    return [f'{name}={value}' for name, value in settings.items()]


def run_gcdev(command, game, **options):
    """Runs one of gcdev's commands in the game's folder, where gcdev.toml is, and ends with its exit code."""
    use_game_sessions()
    with contextlib.chdir(home(game)):
        sys.exit(command(argparse.Namespace(**(GCDEV_OPTIONS | options))))
