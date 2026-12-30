"""Builds a game for the console. Cargo compiles the Rust code on the Mac. A script in a Docker container then compiles the C engine and links both."""
import contextlib
import fcntl
import hashlib
import os
import sys
from pathlib import Path

from messages import MESSAGE_FORMAT, readable
from workspace import GCDEV, IN_COLOR, ROOT, capture, cargo, library_folder, output, project, target_folder

TESTED_RUST = '1.100'     # other versions may not build, because the build uses parts of Rust that can change
CONTAINER_IMAGE = 'gcdev:1'
CONTAINER_SECONDS = 12 * 60 * 60
CONTAINER_SCRIPTS = ROOT / 'tool/container'

DEV, RELEASE, TESTS = 'dev', 'release', 'tests'     # `tests` is the program that runs its own tests, see dolphin_tests.py
# Rust sets `test` itself for tests on the Mac, and warns when something else sets it. Those tests are left out here, so nothing calls their helpers.
WITH_TESTS = ['--cfg', 'test', '-Aexplicit-builtin-cfgs-in-flags', '-Adead-code', '-Aunused-imports']


def build(game, kind=DEV):
    """Returns the path of the ELF file and the size of the DOL file, in bytes."""
    with one_at_a_time(game):
        print_warnings(succeed(compile_game(game, kind), hint))
        start_container()
        linked = succeed(run_container_script('build.py', *folders(game), game, kind))
    print_warnings(linked)
    elf, size = linked.stdout.split()
    return Path(elf), int(size)


@contextlib.contextmanager
def one_at_a_time(game):
    """Makes a second command for the same game wait, because both would write the same files."""
    folder = output(game)
    folder.mkdir(exist_ok=True)
    with open(folder / 'building.lock', 'w') as file:
        fcntl.flock(file, fcntl.LOCK_EX)
        yield


def compile_game(game, kind=DEV):
    """Compiles a game and Porpoise to one library of PowerPC code. The caller checks `returncode`."""
    # Rust has no ready-made core library for the console, so it is compiled here too. Stable Rust only allows that with RUSTC_BOOTSTRAP.
    environment = dict(os.environ, RUSTC_BOOTSTRAP='1', CARGO_TERM_COLOR='always' if IN_COLOR else 'never')
    command = [
        '-q', '-p', game, '--lib', '--crate-type', 'staticlib',
        '--target', ROOT / 'tool/gamecube.json', '-Zbuild-std=core,alloc', '-Zjson-target-spec', MESSAGE_FORMAT,
    ]
    if kind == RELEASE:
        command.append('--release')
    if kind == TESTS:
        command += ['--features', 'porpoise/in_dolphin']
    command += ['--', '-Zcrate-attr=no_std']
    if kind == TESTS:
        command += WITH_TESTS
    return readable(cargo('rustc', *command, env=environment))


def run_in_container(*command):
    return capture(['docker', 'exec', container_name(), *command])


def run_container_script(script, *arguments):
    """Runs a script from tool/container. -B keeps Python's cache files out of that folder."""
    return run_in_container('python3', '-B', CONTAINER_SCRIPTS / script, *arguments)


def start_container():
    if container_runs():
        return
    make_image()
    stop_container()
    started = capture([
        'docker', 'run', '-d', '--init', '--rm', '--name', container_name(), '--network', 'none',
        *(option for folder in shared_folders() for option in ('-v', f'{folder}:{folder}')),
        CONTAINER_IMAGE, 'sleep', CONTAINER_SECONDS,
    ])
    # Another command may have started the container at the same moment, so an error here can be ignored.
    if started.returncode and not container_runs():
        raise SystemExit(f'Docker did not start the build container. Start Docker Desktop, and try again.\n{started.stderr}')


def make_image():
    """Makes the Docker image with the C compiler for the console, from gcdev's description. It is made only once."""
    if capture(['docker', 'image', 'inspect', CONTAINER_IMAGE]).returncode == 0:
        return
    succeed(capture(['docker', 'info']), lambda messages: '\nDocker does not answer. Is it running?')
    recipe = GCDEV / 'docker'
    if not recipe.is_dir():
        raise SystemExit('gcdev is not installed. See what to do with: porpoise doctor')
    print('Getting the C compiler for the GameCube. This happens once and takes some minutes.', flush=True)
    succeed(capture(['docker', 'build', '-t', CONTAINER_IMAGE, recipe]))


def stop_container():
    capture(['docker', 'rm', '-f', container_name()])


def shared_folders():
    """Returns the folders of the Mac that the container sees, under the same paths: the project, its compiled code, these scripts and the C code. A folder inside another one is left out."""
    folders = {project(), target_folder(), CONTAINER_SCRIPTS, library_folder()}
    return sorted(folder for folder in folders if not any(other in folder.parents for other in folders))


def container_name():
    """Returns the name of the container. Each project has its own."""
    return 'porpoise-' + hashlib.sha1('\n'.join(map(str, shared_folders())).encode()).hexdigest()[:10]


def folders(game):
    """Returns the folders that the scripts in the container need: the C code, its object files, Cargo's libraries, and the output."""
    engine = library_folder() / 'engine'
    objects = target_folder() / 'engine' / hashlib.sha1(str(engine).encode()).hexdigest()[:10]
    return engine, objects, target_folder() / 'gamecube', output(game)


def container_runs():
    return run_in_container('true').returncode == 0


def succeed(result, hint=lambda messages: ''):
    if result.returncode:
        raise SystemExit(result.stderr + hint(result.stderr))
    return result


def hint(messages):
    if 'is ambiguous' in messages:
        return '\nTwo imports have the same name, and one of them may be from Porpoise. In a file other than lib.rs, write only `use crate::*;`. It imports Porpoise too, and your own name wins. The button START is also `Button::START`.'
    return hint_about_rust()


def hint_about_rust():
    """Returns a hint when a failed build may come from an untested version of Rust. A mistake in the game is more likely."""
    version = capture(['rustc', '--version']).stdout.split()[1]
    if version.startswith(f'{TESTED_RUST}.'):
        return ''
    return f'\nPorpoise was tested with Rust {TESTED_RUST}, and you have {version}. If the messages above are not about your own code, install that version.'


def print_warnings(result):
    if result.stderr.strip():
        print(result.stderr, file=sys.stderr)
