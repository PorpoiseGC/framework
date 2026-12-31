"""Runs the fast checks, which need no Dolphin. Run it while you work and before each commit.

The checks run at the same time. Each compiles into a folder of its own, because Cargo lets only one command at a time use a folder. The output of a check is shown only when it fails."""
import argparse
import re
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from sample_copy import add_samples_option
from workspace import BOLD, DIM, END, GREEN, RED, ROOT, capture

LONGEST_TESTS = 2   # seconds, for the tests of one package without compiling
LONGEST = 60        # seconds, for all checks when everything is compiled and the Mac is not busy
PYTHON = sys.executable
# The folders in `target` that the checks here compile into, and the most that each may hold. Cargo never removes an old build.
COMPILED = ('api-docs', 'docs-check-out', 'docs-links', 'lints', 'mixer', 'samples-check', 'test-command-check-out', 'tutorial-out', 'views-check')
LARGEST = 1 << 30   # bytes
LINTS = ['cargo', 'clippy', '-q', '--all-targets', '--workspace', '--target-dir', 'target/lints', '--', '-D', 'warnings']
# The checks in Dolphin, and the files that each is for.
IN_DOLPHIN = {
    'check_card.py': ('crates/porpoise/engine/save.c', 'crates/porpoise/engine/card', 'crates/porpoise/src/storage/', 'checks/card-check/', 'tool/check_card.py'),
    'check_console.py': ('crates/porpoise/engine/', 'crates/porpoise/src/scene/run.rs', 'crates/porpoise/src/input.rs', 'crates/porpoise/src/sys/', 'checks/console-check/', 'tool/check_console.py'),
    'check_live.py': ('crates/porpoise/engine/development.c', 'crates/porpoise/engine/gcdev', 'crates/porpoise/src/scene/reload.rs', 'template/', 'tool/live.py', 'tool/check_live.py'),
}


def checks(samples):
    """Returns the name and the command of each check."""
    return {
        'formatting': ['cargo', 'fmt', '--all', '--check'],
        'lints': LINTS,
        'framework tests': ['cargo', 'test', '-q', '--lib', '--workspace'],
        'docs examples': [PYTHON, 'tool/check_docs.py'],
        'API pages': [PYTHON, 'tool/api_docs.py', '--check'],
        'docs wording': [PYTHON, 'tool/check_prose.py', '--errors'],
        'comments': [PYTHON, 'tool/check_comments.py', '--errors'],
        'links': [PYTHON, 'tool/check_links.py'],
        'test rules': [PYTHON, 'tool/check_tests.py', '--samples', samples],
        'stream': [PYTHON, 'tool/check_stream.py'],
        'views': [PYTHON, 'tool/check_views.py'],
        'test command': [PYTHON, 'tool/check_test_command.py'],
        'sample tests': [PYTHON, 'tool/check_sample_tests.py', '--samples', samples],
    }


def run(command):
    started = time.time()
    result = capture(command, cwd=ROOT)
    return result, time.time() - started


def run_all(wanted):
    """Runs all checks at once and prints a table. Returns the names of the checks that failed."""
    started = time.time()
    with ThreadPoolExecutor(len(wanted)) as pool:
        results = dict(zip(wanted, pool.map(run, wanted.values())))
    slow = [seconds for result, _ in results.values() for seconds in map(float, re.findall(r'finished in ([\d.]+)s', result.stdout)) if seconds > LONGEST_TESTS]
    failed = [name for name, (result, _) in results.items() if result.returncode]
    for name in failed:
        print(f'\n{BOLD}{name}{END}\n{results[name][0].stdout}{results[name][0].stderr}')
    print()
    for name, (result, seconds) in results.items():
        print(f'  {f"{RED}FAIL" if result.returncode else f"{GREEN}PASS"}{END}  {name:<18}{seconds:6.1f} s')
    seconds = time.time() - started
    print(f'\n  {DIM}together{END}{seconds:22.1f} s')
    if slow:
        print(f'  The tests of one package took {max(slow):.1f} s. The limit is {LONGEST_TESTS} s. If the Mac is not busy, a test has become too slow.')
    if seconds > LONGEST:
        print(f'  The limit is {LONGEST} s. The first run compiles everything, and a busy Mac is slower. If neither is the reason, a check has become too slow.')
    return failed


def remove_old_builds(target=ROOT / 'target', largest=LARGEST):
    """Deletes each folder of a check that has become too large. The next run compiles it again."""
    for name in COMPILED:
        folder = target / name
        size = sum(file.lstat().st_blocks * 512 for file in folder.rglob('*') if file.is_file())
        if size > largest:
            shutil.rmtree(folder, ignore_errors=True)
            print(f'  Deleted target/{name}, which had grown to {size / (1 << 30):.1f} GB. The next run compiles it again.')


def changed_files():
    """Returns the files that differ from main, committed or not."""
    git = ['git', '-C', ROOT]
    base = capture([*git, 'merge-base', 'HEAD', 'main']).stdout.strip() or 'HEAD'
    new = capture([*git, 'ls-files', '--others', '--exclude-standard'])
    return (capture([*git, 'diff', '--name-only', base]).stdout + new.stdout).splitlines()


def dolphin_checks(files):
    """Returns the checks in Dolphin that these files need."""
    return [check for check, parts in IN_DOLPHIN.items() if any(file.startswith(parts) for file in files)]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    add_samples_option(parser)
    samples: Path = parser.parse_args().samples.resolve()
    failed = run_all(checks(samples))
    remove_old_builds()
    if needed := dolphin_checks(changed_files()):
        print('\n  Your changes also need these checks in Dolphin:')
        for check in needed:
            print(f'    python3 tool/{check}')
    sys.exit(bool(failed))


if __name__ == '__main__':
    main()
