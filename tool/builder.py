"""Makes the program for the console. Cargo compiles the Rust code on the Mac, then a script in a Docker container compiles the C engine and links the two."""
import os
import sys
from pathlib import Path

from workspace import IN_COLOUR, ROOT, capture

CONTAINER = 'gckit'
CONTAINER_IMAGE = 'gcdev:1'
CONTAINER_SECONDS = 12 * 60 * 60
CONTAINER_SCRIPTS = ROOT / 'tool/container'


def build(game, release=False):
    """Returns the path of the ELF file and the size of the DOL file, in bytes."""
    print_warnings(succeed(compile_game(game, release)))
    start_container()
    linked = succeed(run_container_script('build.py', game, 'release' if release else 'dev'))
    print_warnings(linked)
    elf, size = linked.stdout.split()
    return Path(elf), int(size)


def compile_game(game, release=False):
    """Compiles a game and the kit to one library of PowerPC code. The caller looks at `returncode`."""
    # The console is not a target that Rust knows, so its core library is compiled here too. Stable Rust only allows that with RUSTC_BOOTSTRAP.
    environment = dict(os.environ, RUSTC_BOOTSTRAP='1', CARGO_TERM_COLOR='always' if IN_COLOUR else 'never')
    command = [
        'cargo', 'rustc', '-q', '-p', game, '--lib', '--crate-type', 'staticlib',
        '--target', ROOT / 'gamecube.json', '-Zbuild-std=core,alloc', '-Zjson-target-spec',
    ]
    if release:
        command.append('--release')
    command += ['--', '-Zcrate-attr=no_std']
    return capture(command, cwd=ROOT, env=environment)


def run_in_container(*command):
    return capture(['docker', 'exec', CONTAINER, *command])


def run_container_script(script, *arguments):
    """Runs a script from tool/container. -B because Python would leave its cache in our folder."""
    return run_in_container('python3', '-B', CONTAINER_SCRIPTS / script, ROOT, *arguments)


def start_container():
    if container_runs():
        return
    capture(['docker', 'rm', '-f', CONTAINER])
    started = capture([
        'docker', 'run', '-d', '--init', '--name', CONTAINER, '--network', 'none', '-v', f'{ROOT}:{ROOT}',
        CONTAINER_IMAGE, 'sleep', CONTAINER_SECONDS,
    ])
    # Another command may have started it at the same moment. Then ours fails, and all is well.
    if started.returncode and not container_runs():
        raise SystemExit(f'Is Docker running? {started.stderr}')


def container_runs():
    return run_in_container('true').returncode == 0


def succeed(result):
    if result.returncode:
        raise SystemExit(result.stderr)
    return result


def print_warnings(result):
    if result.stderr.strip():
        print(result.stderr, file=sys.stderr)
