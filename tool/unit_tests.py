"""Runs the Rust tests on the Mac, and prints their names as sentences."""
import re
import subprocess
import time
from concurrent.futures import ThreadPoolExecutor

from messages import MESSAGE_FORMAT, clash, readable, views_in
from workspace import BOLD, DIM, END, GREEN, RED, cargo, home

PACKAGES_AT_ONCE = 4
LONGEST = 120       # seconds for the tests of one package. After that, one of them is in an endless loop
TEST_RESULT = re.compile(r'^test (?:\w+::)*(\w+)(?: - should panic)? \.\.\. (\w+)', re.MULTILINE)
IN_DOLPHIN = 'ignored'      # what Rust says of a test that is not for the Mac
PANIC_PLACE = re.compile(r"thread '.*?' (?:\(\d+\) )?panicked at (.*?):(\d+):\d+:")


def run_tests(packages, only=None, in_dolphin_too=False):
    """Tests each package, and returns whether all passed. `only` is a part of a test's sentence. If no test has it, that is a failure. `in_dolphin_too` says that the tests in Dolphin run after this."""
    started = time.time()
    if not compile_tests(packages):
        return False
    passed = failed = for_dolphin = 0
    with ThreadPoolExecutor(PACKAGES_AT_ONCE) as pool:
        for package, result in zip(packages, pool.map(lambda package: test_package(package, only), packages)):
            package_passed, package_failed = print_package(package, result)
            passed += package_passed
            failed += package_failed
            for_dolphin += len([outcome for _, outcome in TEST_RESULT.findall(result.stdout) if outcome == IN_DOLPHIN])
    if only and not passed + failed:
        if not for_dolphin:
            print(f'\n  No test has "{only}" in its sentence. Capitals count. See all sentences with: porpoise test')
            return False
        if not in_dolphin_too:
            print(f'\n  Every test with "{only}" in its sentence needs Dolphin. Run it with: porpoise test --dolphin --only "{only}"')
        return in_dolphin_too
    print_total(passed, failed, time.time() - started)
    return failed == 0


def compile_tests(packages):
    """Compiles all packages with one command, because Cargo runs only one at a time."""
    options = ['-q', '--lib', '--no-run', MESSAGE_FORMAT]
    for package in packages:
        options += ['-p', package]
    compiled = readable(cargo('test', *options))
    if compiled.stderr:
        print(compiled.stderr + clash(compiled.stderr, [home(package) / 'assets' for package in packages]))
    return compiled.returncode == 0


def test_package(package, only):
    options = ['-q', '-p', package, '--lib', '--', '--format', 'pretty']
    if only:
        options.append(function_name(only))
    try:
        return cargo('test', *options, timeout=LONGEST)
    except subprocess.TimeoutExpired as late:
        finished = (late.stdout or b'').decode()
        return subprocess.CompletedProcess(options, 1, '', finished + f'\nA test did not end within {LONGEST} seconds. It is one that is not in this list.\n')


def function_name(sentence):
    """Returns the characters that `it!` puts in the name of the function. The code for it is in crates/porpoise-macros/src/test.rs."""
    return re.sub(r'[^A-Za-z0-9]', '_', sentence)


def print_package(package, result):
    """Prints the tests of one package, and returns how many passed and how many failed."""
    tests = [test for test in TEST_RESULT.findall(result.stdout) if test[1] != IN_DOLPHIN]
    if not tests and result.returncode == 0:
        return 0, 0
    print(f'\n  {BOLD}{package}{END}')
    if not tests:
        print(result.stdout + result.stderr)
        return 0, 1
    # Failures come last, so they are next to the total.
    for name, outcome in sorted(tests, key=lambda test: test[1] != 'ok'):
        sentence = re.sub(r'_+', ' ', name).strip()
        print_test(sentence, outcome == 'ok', failure_message(name, views_in(result.stdout, package)))
    outcomes = [outcome for _, outcome in tests]
    return outcomes.count('ok'), outcomes.count('FAILED')


def print_test(sentence, passed, trouble):
    print(f'  {GREEN}✓{END} {sentence}' if passed else f'  {RED}✗{END} {sentence}')
    if not passed:
        for line in trouble:
            print(f'      {line}')


def failure_message(name, output):
    """Returns what a failed test printed, without Rust's advice about backtraces."""
    section = re.search(rf'---- \S*{name} stdout ----\n(.*?)(?=\n---- |\nfailures:|\Z)', output, re.DOTALL)
    if not section:
        return []
    message = PANIC_PLACE.sub(r'at \1:\2', section[1])
    return message.split('note: run with')[0].strip().splitlines()


def print_total(passed, failed, seconds):
    color = RED if failed else GREEN
    failures = f', {failed} failed' if failed else ''
    print(f'\n  {color}{passed} passed{failures}{END} {DIM}in {seconds:.1f} s{END}')
