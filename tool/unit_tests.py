"""Runs the Rust tests on the Mac, and prints their names as sentences."""
import re
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor

from messages import MESSAGE_FORMAT, readable, views_in
from workspace import BOLD, DIM, END, GREEN, RED, ROOT, capture

PACKAGES_AT_ONCE = 4
LONGEST = 120       # seconds for the tests of one package; after that one of them never ends
TEST_RESULT = re.compile(r'^test (?:\w+::)*(\w+)(?: - should panic)? \.\.\. (\w+)', re.MULTILINE)
PANIC_PLACE = re.compile(r"thread '.*?' (?:\(\d+\) )?panicked at (.*?):(\d+):\d+:")


def run_tests(packages, only=None):
    """Tests each package, and returns whether everything passed. `only` is a part of a test's name."""
    started = time.time()
    if not compile_tests(packages):
        return False
    passed = failed = 0
    with ThreadPoolExecutor(PACKAGES_AT_ONCE) as pool:
        for package, result in zip(packages, pool.map(lambda package: test_package(package, only), packages)):
            package_passed, package_failed = print_package(package, result)
            passed += package_passed
            failed += package_failed
    print_total(passed, failed, time.time() - started)
    return failed == 0


def compile_tests(packages):
    """Compiles all packages with one command, because Cargo lets only one run at a time anyway."""
    command = ['cargo', 'test', '-q', '--lib', '--no-run', MESSAGE_FORMAT]
    for package in packages:
        command += ['-p', package]
    compiled = readable(capture(command, cwd=ROOT))
    if compiled.stderr:
        print(compiled.stderr)
    return compiled.returncode == 0


def test_package(package, only):
    command = ['cargo', 'test', '-q', '-p', package, '--lib', '--', '--format', 'pretty']
    if only:
        command.append(only)
    try:
        return capture(command, cwd=ROOT, timeout=LONGEST)
    except subprocess.TimeoutExpired as late:
        finished = (late.stdout or b'').decode()
        return subprocess.CompletedProcess(command, 1, '', finished + f'\nA test did not end within {LONGEST} seconds. It is one that is not in this list.\n')


def print_package(package, result):
    """Prints the tests of one package, and returns how many passed and how many failed."""
    tests = TEST_RESULT.findall(result.stdout)
    if not tests and result.returncode == 0:
        return 0, 0
    print(f'\n  {BOLD}{package}{END}')
    if not tests:
        print(result.stdout + result.stderr)
        return 0, 1
    # Failures come last, so they are next to the total.
    for name, outcome in sorted(tests, key=lambda test: test[1] != 'ok'):
        print_test(name, outcome, views_in(result.stdout, package))
    outcomes = [outcome for _, outcome in tests]
    return outcomes.count('ok'), outcomes.count('FAILED')


def print_test(name, outcome, output):
    sentence = re.sub(r'_+', ' ', name).strip()
    if outcome == 'ok':
        print(f'  {GREEN}✓{END} {sentence}')
        return
    print(f'  {RED}✗{END} {sentence}')
    for line in failure_message(name, output):
        print(f'      {line}')


def failure_message(name, output):
    """The lines that a failed test printed, without Rust's advice about backtraces."""
    section = re.search(rf'---- \S*{name} stdout ----\n(.*?)(?=\n---- |\nfailures:|\Z)', output, re.DOTALL)
    if not section:
        return []
    message = PANIC_PLACE.sub(r'at \1:\2', section[1])
    return message.split('note: run with')[0].strip().splitlines()


def print_total(passed, failed, seconds):
    colour = RED if failed else GREEN
    failures = f', {failed} failed' if failed else ''
    print(f'\n  {colour}{passed} passed{failures}{END} {DIM}in {seconds:.1f} s{END}')
