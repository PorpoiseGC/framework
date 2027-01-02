"""The command line of `porpoise`. The work of each command is in a file of its own."""
import argparse
import runpy
import sys
import time
from pathlib import Path

from builder import DEV, RELEASE, build
from doctor import doctor_command
from new import new_command
from unit_tests import run_tests
from workspace import LIBRARY, ROOT, choose_game, games, library_folder, output, project, short

MEMORY_CARD_BLOCK = 8192


def test_command(arguments):
    here = Path.cwd().resolve()
    if arguments.game or here not in (project().resolve(), library_folder()):
        packages = [choose_game(arguments.game)]
    else:
        packages = ([LIBRARY] if library_folder().is_relative_to(project()) else []) + games()
    good = run_tests(packages, arguments.only, in_dolphin_too=arguments.dolphin)
    if arguments.dolphin:
        from dolphin_tests import test_in_dolphin   # needs gcdev, which the other tests do not
        good = test_in_dolphin([game for game in packages if game != LIBRARY], arguments.only) and good
    if not good:
        raise SystemExit(1)


def docs_command(arguments):
    print(ROOT / 'docs')


def build_command(arguments):
    say_what_was_made(choose_game(arguments.game), DEV)


def release_command(arguments):
    game = choose_game(arguments.game)
    elf = say_what_was_made(game, RELEASE)
    (output(game) / f'{game}.iso').unlink(missing_ok=True)      # of an older release, in case this one makes none
    try:
        from disc import has_own_id, id_of, make_disc_image
    except ModuleNotFoundError as error:
        if error.name != 'gcdev':
            raise
        print(f'{game}: no disc image, because that needs gcdev. See what to do with: porpoise doctor')
        return
    image = make_disc_image(game, elf.with_suffix('.dol').read_bytes())
    if image:
        print(f'{game}: {short(image)}, {image.stat().st_size / 1e6:.1f} MB, one file with everything for Swiss, a disc or Dolphin')
        if not has_own_id(game):
            print(f'{game}: the disc ID {id_of(game)} comes from the name. Before you publish the game, choose your own: {ROOT / "docs/disc-ids.md"}')
    else:
        print(f'{game}: no disc image, because the program is too large to start from a disc')


def say_what_was_made(game, kind):
    started = time.time()
    elf, size = build(game, kind)
    dol = short(elf.with_suffix('.dol'))
    blocks = size // MEMORY_CARD_BLOCK + 1
    seconds = time.time() - started
    print(f'{game}: {dol}, {size / 1024:.0f} KB, {blocks} memory card blocks, in {seconds:.1f} s')
    return elf


def run_command(arguments):
    """Runs a script of a game, such as art.py. The script can import everything in this folder."""
    script = Path(arguments.script).resolve()
    if not script.is_file():
        raise SystemExit(f'There is no {arguments.script}')
    sys.argv = [str(script), *arguments.arguments]
    sys.path.append(str(script.parent))
    runpy.run_path(str(script), run_name='__main__')


def add_command(commands, name, action, help):
    """Adds a command that works on one game. It calls `action` with the arguments."""
    command = commands.add_parser(name, help=help)
    command.add_argument('game', nargs='?')
    command.set_defaults(action=action)
    return command


def add_mac_commands(commands):
    """Adds the commands that work without gcdev, in the order of --help. A command that needs no game uses commands.add_parser itself."""
    new = commands.add_parser('new', help='make a new game')
    new.add_argument('name', help='for example moon-lander')
    new.add_argument('--path', action='store_true', help='use this copy of Porpoise, and not the published package')
    new.set_defaults(action=new_command)

    commands.add_parser('doctor', help='check what Porpoise needs, and how to install it').set_defaults(action=doctor_command)

    commands.add_parser('docs', help='print the folder of the docs for this version').set_defaults(action=docs_command)

    test = add_command(commands, 'test', test_command, 'run the tests')
    test.add_argument('--only', help='run only tests with this text in their sentence')
    test.add_argument('--dolphin', action='store_true', help='also run the tests that play the real program in Dolphin')

    add_command(commands, 'build', build_command, 'make a debug build')
    add_command(commands, 'release', release_command, 'make the release build and the disc image for the console')

    run = commands.add_parser('run', help='run a Python script of a game, such as art.py, which draws its images')
    run.add_argument('script')
    run.add_argument('arguments', nargs=argparse.REMAINDER)
    run.set_defaults(action=run_command)


def add_dolphin_commands(commands):
    """Adds the commands that need gcdev. It is imported here, so that the others also work without it."""
    try:
        import flows
        from film import film_command
        from play import dev_command, play_command
        from samples import samples_command
    except ImportError as error:
        if error.name and error.name.split('.')[0] == 'gcdev':
            print('gcdev is not installed, so only some commands work. See what to do with: porpoise doctor\n', file=sys.stderr)
            return
        raise

    dev = add_command(commands, 'dev', dev_command, 'play the game in a window, and change it while it runs')
    play = add_command(commands, 'play', play_command, 'play the release build in a window')
    for command in (dev, play):
        command.add_argument('--keyboard', action='store_true', help='the keyboard is controller 1')
        command.add_argument('--fast', action='store_true', help='for a slow computer: Dolphin works less like the console')

    samples = commands.add_parser('samples', help='play all samples from one disc, with a launcher')
    samples.add_argument('--only-disc', action='store_true', help='make the disc, and do not play it')
    samples.set_defaults(action=samples_command)

    flow = add_command(commands, 'flow', flows.flow_command, 'run a script in Dolphin, and take screenshots')
    flow.add_argument('names', nargs='*')
    flow.add_argument('--video', action='store_true')

    film = add_command(commands, 'film', film_command, 'film a test in Dolphin, with sound')
    film.add_argument('sentence', nargs='?', default='', help='film only tests with this text in their sentence')
    film.add_argument('--clean', action='store_true', help='without text below the image')
    film.add_argument('--before', metavar='COMMIT', help='also film the code of an older commit, side by side')
    film.add_argument('--to', metavar='FOLDER')

    check = add_command(commands, 'check', flows.check_command, 'find mistakes that Dolphin forgives and a console does not')
    check.add_argument('names', nargs='*')

    approve = add_command(commands, 'approve', flows.approve_command, 'accept the last screenshots as reference images')
    approve.add_argument('names', nargs='*')

    perf_help = 'measure each frame against the budget in gcdev.toml'
    perf = add_command(commands, 'perf', flows.perf_command, perf_help)
    perf.add_argument('--flow')
    perf.add_argument('--frames', type=int, help='frames to measure: 240, or 2700 with --flow. The script must end before that')
    perf.add_argument('--skip', type=int, help='frames before the first one that counts, such as those of a loading screen: 30')
    perf.add_argument('--save', action='store_true')
    perf.add_argument('--budget')


def main():
    parser = argparse.ArgumentParser(prog='porpoise', description='Makes GameCube programs.')
    commands = parser.add_subparsers(title='commands', metavar='')
    add_mac_commands(commands)
    add_dolphin_commands(commands)
    arguments = parser.parse_args()
    if not hasattr(arguments, 'action'):
        parser.print_help()
        return
    arguments.action(arguments)

