"""The command line. `porpoise` lists what it can do, and each command's work is in a file of its own."""
import argparse
import runpy
import sys
import time
from pathlib import Path

from builder import DEV, RELEASE, build
from doctor import doctor_command
from new import new_command
from unit_tests import run_tests
from workspace import LIBRARY, choose_game, games, library_folder, project, short

MEMORY_CARD_BLOCK = 8192


def test_command(arguments):
    here = Path.cwd().resolve()
    if arguments.game or here not in (project().resolve(), library_folder()):
        packages = [choose_game(arguments.game)]
    else:
        packages = ([LIBRARY] if library_folder().is_relative_to(project()) else []) + games()
    good = run_tests(packages, arguments.only)
    if arguments.dolphin:
        from dolphin_tests import test_in_dolphin   # needs gcdev, which the other tests do not
        good = test_in_dolphin([game for game in packages if game != LIBRARY], arguments.only) and good
    if not good:
        raise SystemExit(1)


def build_command(arguments):
    say_what_was_made(choose_game(arguments.game), DEV)


def release_command(arguments):
    say_what_was_made(choose_game(arguments.game), RELEASE)


def say_what_was_made(game, kind):
    started = time.time()
    elf, size = build(game, kind)
    dol = short(elf.with_suffix('.dol'))
    blocks = size // MEMORY_CARD_BLOCK + 1
    seconds = time.time() - started
    print(f'{game}: {dol}, {size / 1024:.0f} KB, {blocks} memory card blocks, in {seconds:.1f} s')


def run_command(arguments):
    """For the scripts of a game that draw its pictures or check something special. They can import everything in this folder."""
    script = Path(arguments.script).resolve()
    if not script.is_file():
        raise SystemExit(f'There is no {arguments.script}')
    sys.argv = [str(script), *arguments.arguments]
    sys.path.append(str(script.parent))
    runpy.run_path(str(script), run_name='__main__')


def add_command(commands, name, action, help):
    """Every command works on one game, and calls `action` with what was typed."""
    command = commands.add_parser(name, help=help)
    command.add_argument('game', nargs='?')
    command.set_defaults(action=action)
    return command


def add_mac_commands(commands):
    """These work without gcdev. A new command goes here, in the order that --help should show it. One that does not work on a game that exists uses commands.add_parser itself."""
    new = commands.add_parser('new', help='make a small game that works, to change into your own')
    new.add_argument('name', help='for example moon-lander')
    new.add_argument('--path', action='store_true', help='use this copy of Porpoise on your disk, also when it came from GitHub')
    new.set_defaults(action=new_command)

    commands.add_parser('doctor', help='say whether everything is there that Porpoise needs').set_defaults(action=doctor_command)

    test = add_command(commands, 'test', test_command, 'run the tests')
    test.add_argument('--only', help='a part of the sentence')
    test.add_argument('--dolphin', action='store_true', help='also those that play the real program in Dolphin')

    add_command(commands, 'build', build_command, 'make the program with the tools for development in it')
    add_command(commands, 'release', release_command, 'make the program for the console: small and fast')

    run = commands.add_parser('run', help='run a Python script of a game, such as art.py, which draws its pictures')
    run.add_argument('script')
    run.add_argument('arguments', nargs=argparse.REMAINDER)
    run.set_defaults(action=run_command)


def add_dolphin_commands(commands):
    """These need gcdev. It is imported here, so that the other commands also work without it."""
    try:
        import flows
        from film import film_command
        from play import dev_command, play_command
        from samples import samples_command
    except ImportError as error:
        if error.name and error.name.split('.')[0] == 'gcdev':
            print('gcdev was not found, so only some commands work. This says what to do: porpoise doctor\n', file=sys.stderr)
            return
        raise

    dev = add_command(commands, 'dev', dev_command, 'play it in a window, and change it while it runs')
    play = add_command(commands, 'play', play_command, 'play it as the console will get it')
    for command in (dev, play):
        command.add_argument('--keyboard', action='store_true', help='the keyboard is controller 1')

    samples = commands.add_parser('samples', help='play all programs from one disc, with a launcher')
    samples.add_argument('--only-disc', action='store_true', help='make the disc and do not play it')
    samples.set_defaults(action=samples_command)

    flow = add_command(commands, 'flow', flows.flow_command, 'play a script in Dolphin and take pictures')
    flow.add_argument('names', nargs='*')
    flow.add_argument('--video', action='store_true')

    film = add_command(commands, 'film', film_command, 'film a test in Dolphin, with sound')
    film.add_argument('sentence', nargs='?', default='', help='a part of it; without one, all of them')
    film.add_argument('--clean', action='store_true', help='without words below the picture')
    film.add_argument('--before', metavar='COMMIT', help='also with the code of an older commit, side by side')
    film.add_argument('--to', metavar='FOLDER')

    check = add_command(commands, 'check', flows.check_command, 'look for mistakes that Dolphin forgives and a console does not')
    check.add_argument('names', nargs='*')

    approve = add_command(commands, 'approve', flows.approve_command, 'the pictures of the last script are right')
    approve.add_argument('names', nargs='*')

    perf_help = 'count what each picture costs, against the budget in gcdev.toml'
    perf = add_command(commands, 'perf', flows.perf_command, perf_help)
    perf.add_argument('--flow')
    perf.add_argument('--frames', type=int, help='how many pictures: 240, or 2700 with a flow, which must end before that')
    perf.add_argument('--save', action='store_true')
    perf.add_argument('--budget')


def main():
    parser = argparse.ArgumentParser(prog='porpoise', description='Makes GameCube programs.')
    commands = parser.add_subparsers(title='what it can do', metavar='')
    add_mac_commands(commands)
    add_dolphin_commands(commands)
    arguments = parser.parse_args()
    if not hasattr(arguments, 'action'):
        parser.print_help()
        return
    arguments.action(arguments)

