"""The kit's command line. `./kit.sh` lists what it can do, and each command's work is in a file of its own."""
import argparse
import time

from builder import DEV, RELEASE, build
from new import new_command
from unit_tests import run_tests
from workspace import ROOT, choose_game, games

MEMORY_CARD_BLOCK = 8192


def test_command(arguments):
    packages = [choose_game(arguments.game)] if arguments.game else ['kit', *games()]
    good = run_tests(packages, arguments.only)
    if arguments.dolphin:
        from dolphin_tests import test_in_dolphin   # needs gcdev, which the other tests do not
        good = test_in_dolphin([game for game in packages if game != 'kit'], arguments.only) and good
    if not good:
        raise SystemExit(1)


def build_command(arguments):
    game = choose_game(arguments.game)
    started = time.time()
    elf, size = build(game, RELEASE if arguments.release else DEV)
    dol = elf.with_suffix('.dol').relative_to(ROOT)
    blocks = size // MEMORY_CARD_BLOCK + 1
    seconds = time.time() - started
    print(f'{game}: {dol}, {size / 1024:.0f} KB, {blocks} memory card blocks, in {seconds:.1f} s')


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
    new.set_defaults(action=new_command)

    test = add_command(commands, 'test', test_command, 'run the tests')
    test.add_argument('--only', help='a part of the sentence')
    test.add_argument('--dolphin', action='store_true', help='also those that play the real program in Dolphin')

    build = add_command(commands, 'build', build_command, 'make the program for the console')
    build.add_argument('--release', action='store_true', help='smaller and faster, without the tools for development')


def add_dolphin_commands(commands):
    """These need gcdev. It is imported here, so that the other commands also work without it."""
    try:
        import flows
        from film import film_command
        from play import play_command
        from samples import samples_command
    except ImportError as error:
        print(error)
        return

    play = add_command(commands, 'play', play_command, 'play it in a window, and change it while it runs')
    play.add_argument('--keyboard', action='store_true', help='the keyboard is controller 1')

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
    parser = argparse.ArgumentParser(prog='kit', description='Makes GameCube programs.')
    commands = parser.add_subparsers(title='what it can do', metavar='')
    add_mac_commands(commands)
    add_dolphin_commands(commands)
    arguments = parser.parse_args()
    if not hasattr(arguments, 'action'):
        parser.print_help()
        return
    arguments.action(arguments)


if __name__ == '__main__':
    main()
