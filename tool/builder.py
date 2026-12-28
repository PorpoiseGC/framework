"""Makes the program for the console. Cargo compiles the Rust code on the Mac, then a script in a Docker container compiles the C engine and links the two."""
import contextlib
import fcntl
import hashlib
import os
import sys
from pathlib import Path

from messages import MESSAGE_FORMAT, readable
from workspace import GCDEV, IN_COLOUR, ROOT, capture, cargo, library_folder, output, project, target_folder

TESTED_RUST = '1.100'     # the build needs parts of Rust that may change with each version
CONTAINER_IMAGE = 'gcdev:1'
CONTAINER_SECONDS = 12 * 60 * 60
CONTAINER_SCRIPTS = ROOT / 'tool/container'

DEV, RELEASE, TESTS = 'dev', 'release', 'tests'     # the third one plays itself, see dolphin_tests.py
# Rust says `test` itself when it makes tests for the Mac, and warns when somebody else does. Tests for the Mac are left out here, and then nobody calls their helpers.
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
    """Two commands for the same game would write the same files, so the second one waits."""
    folder = output(game)
    folder.mkdir(exist_ok=True)
    with open(folder / 'building.lock', 'w') as file:
        fcntl.flock(file, fcntl.LOCK_EX)
        yield


def compile_game(game, kind=DEV):
    """Compiles a game and Porpoise to one library of PowerPC code. The caller looks at `returncode`."""
    # The console is not a target that Rust knows, so its core library is compiled here too. Stable Rust only allows that with RUSTC_BOOTSTRAP.
    environment = dict(os.environ, RUSTC_BOOTSTRAP='1', CARGO_TERM_COLOR='always' if IN_COLOUR else 'never')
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
    """Runs a script from tool/container. -B because Python would leave its cache in our folder."""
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
    # Another command may have started it at the same moment. Then ours fails, and all is well.
    if started.returncode and not container_runs():
        raise SystemExit(f'Is Docker running? {started.stderr}')


def make_image():
    """The C compiler for the console, as gcdev describes it. This happens once."""
    if capture(['docker', 'image', 'inspect', CONTAINER_IMAGE]).returncode == 0:
        return
    succeed(capture(['docker', 'info']), lambda messages: '\nDocker does not answer. Is it running?')
    recipe = GCDEV / 'docker'
    if not recipe.is_dir():
        raise SystemExit('gcdev is missing. This says what to do: porpoise doctor')
    print('Getting the C compiler for the GameCube. This happens once and takes some minutes.', flush=True)
    succeed(capture(['docker', 'build', '-t', CONTAINER_IMAGE, recipe]))


def stop_container():
    capture(['docker', 'rm', '-f', container_name()])


def shared_folders():
    """What the container sees of this Mac, under the same names: the project, its compiled code, our scripts and the C code. A folder inside another one comes with it."""
    folders = {project(), target_folder(), CONTAINER_SCRIPTS, library_folder()}
    return sorted(folder for folder in folders if not any(other in folder.parents for other in folders))


def container_name():
    """Each project has a container of its own."""
    return 'porpoise-' + hashlib.sha1('\n'.join(map(str, shared_folders())).encode()).hexdigest()[:10]


def folders(game):
    """Where the scripts in the container find things: the C code, what is made of it, the libraries of Cargo, and where the program goes."""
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
        return '\nTwo things have the same name, and Porpoise may own one of them. In a file other than lib.rs, write `use crate::*;` alone: it brings Porpoise along, and then your own name wins. The button START is always there as `Button::START`.'
    return hint_about_rust()


def hint_about_rust():
    """A mistake in the game is the usual reason for a failed build. Another version of Rust is the one that nobody thinks of."""
    version = capture(['rustc', '--version']).stdout.split()[1]
    if version.startswith(f'{TESTED_RUST}.'):
        return ''
    return f'\nPorpoise was tested with Rust {TESTED_RUST}, and you have {version}. If the messages above are not about your own code, that may be why.'


def print_warnings(result):
    if result.stderr.strip():
        print(result.stderr, file=sys.stderr)
