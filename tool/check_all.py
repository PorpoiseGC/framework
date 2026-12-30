"""The fast checks: everything that runs on the Mac without Dolphin. Run it while you work and before each commit.

The checks run at the same time, each with a folder of its own for what it compiles, because Cargo lets only one command at a time into a folder. Only what a failed check printed is shown."""
import argparse
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from sample_copy import add_samples_option
from workspace import BOLD, DIM, END, GREEN, RED, ROOT, capture

LONGEST_TESTS = 2   # seconds for the tests of one package, without compiling
LONGEST = 60        # seconds, when everything was compiled before and nothing else runs on the Mac
PYTHON = sys.executable
LINTS = ['cargo', 'clippy', '-q', '--lib', '--workspace', '--target-dir', 'target/lints', '--', '-D', 'warnings']
# Checks that need Dolphin, and the parts of the code that they are for.
IN_DOLPHIN = {
    'check_card.py': ('crates/porpoise/engine/save.c', 'crates/porpoise/engine/card', 'crates/porpoise/src/storage/', 'checks/card-check/', 'tool/check_card.py'),
    'check_console.py': ('crates/porpoise/engine/', 'crates/porpoise/src/scene/run.rs', 'crates/porpoise/src/input.rs', 'crates/porpoise/src/sys/', 'checks/console-check/', 'tool/check_console.py'),
    'check_live.py': ('crates/porpoise/engine/development.c', 'crates/porpoise/engine/gcdev', 'crates/porpoise/src/scene/reload.rs', 'template/', 'tool/live.py', 'tool/check_live.py'),
}


def checks(samples):
    """The name of each check and its command."""
    return {
        'formatting': ['cargo', 'fmt', '--all', '--check'],
        'lints': LINTS,
        'framework tests': ['cargo', 'test', '-q', '--lib', '--workspace'],
        'docs examples': [PYTHON, 'tool/check_docs.py'],
        'API pages': [PYTHON, 'tool/api_docs.py', '--check'],
        'test rules': [PYTHON, 'tool/check_tests.py', '--samples', samples],
        'mixer': [PYTHON, 'tool/check_mixer.py'],
        'views': [PYTHON, 'tool/check_views.py'],
        'sample tests': [PYTHON, 'tool/check_sample_tests.py', '--samples', samples],
    }


def run(command):
    started = time.time()
    result = capture(command, cwd=ROOT)
    return result, time.time() - started


def run_all(wanted):
    """Runs all of them at once and prints a table. Returns the names of those that failed."""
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
        print(f'  The tests of a package took {max(slow):.1f} s, and {LONGEST_TESTS} s are the most. On a Mac that does nothing else, a test has become too slow.')
    if seconds > LONGEST:
        print(f'  That is more than {LONGEST} s. The first time is slower, because everything is compiled, and so is a busy Mac. If neither is the reason, a check has become too slow.')
    return failed


def changed_files():
    """What differs from main, committed or not."""
    git = ['git', '-C', ROOT]
    base = capture([*git, 'merge-base', 'HEAD', 'main']).stdout.strip() or 'HEAD'
    new = capture([*git, 'ls-files', '--others', '--exclude-standard'])
    return (capture([*git, 'diff', '--name-only', base]).stdout + new.stdout).splitlines()


def dolphin_checks(files):
    """The slow checks that these files need."""
    return [check for check, parts in IN_DOLPHIN.items() if any(file.startswith(parts) for file in files)]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    add_samples_option(parser)
    samples: Path = parser.parse_args().samples.resolve()
    failed = run_all(checks(samples))
    if needed := dolphin_checks(changed_files()):
        print('\n  What you changed also needs these, which play in Dolphin:')
        for check in needed:
            print(f'    python3 tool/{check}')
    sys.exit(bool(failed))


if __name__ == '__main__':
    main()
