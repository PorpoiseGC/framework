"""Runs `porpoise test --only` in a new game, and checks which tests it runs and whether it fails."""
import os
import shutil
import subprocess
import sys

from new import make
from workspace import ROOT

HOME = ROOT / 'target/test-command-check'
OUTPUT = ROOT / 'target/test-command-check-out'
TESTS = '''use porpoise::{prelude::*, testing::*};
it!("goes back", { expect(1).to_be(1); });
it!("doesn't go on: 2 times", { expect(1).to_be(1); });
it!("asks for the wrong scene", {
    struct Other;
    impl Scene for Other {}
    start(crate::Play::default());
    current_scene::<Other>();
});
it!("shows the door", in_dolphin, { expect(1).to_be(1); });
'''
# What follows `porpoise test`, whether it succeeds, and a text that it prints.
CASES = [
    ([], False, '2 passed'),
    (['--only', 'wrong scene'], False, 'src/tests.rs:'),
    (['--only', 'goes back'], True, '1 passed'),
    (['--only', 'goes_back'], True, '1 passed'),
    (['--only', "doesn't go on: 2"], True, '1 passed'),
    (['--only', 'go'], True, '2 passed'),
    (['--only', 'goes bakc'], False, 'No test has "goes bakc" in its sentence'),
    (['--only', 'the door'], False, 'porpoise test --dolphin --only "the door"'),
]


def main():
    shutil.rmtree(HOME, ignore_errors=True)
    make(HOME)
    (HOME / 'src/tests.rs').write_text(TESTS)
    environment = os.environ | {'CARGO_TARGET_DIR': str(OUTPUT)}
    for options, succeeds, text in CASES:
        result = subprocess.run([ROOT / 'porpoise', 'test', *options], cwd=HOME, env=environment, capture_output=True, text=True)
        if (result.returncode == 0) != succeeds or text not in result.stdout:
            sys.exit(f'`porpoise test {" ".join(options)}` must {"succeed" if succeeds else "fail"} and print {text}. It ended with {result.returncode}:\n{result.stdout}{result.stderr}')
    print(f'PASS {len(CASES)} ways to choose tests')


if __name__ == '__main__':
    main()
