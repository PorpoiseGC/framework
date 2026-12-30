"""Runs the tests of all samples on the Mac, with this copy of Porpoise in place of the published version."""
import argparse
import sys

from sample_copy import add_samples_option, copy_samples
from unit_tests import run_tests
from workspace import games, use_project


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_samples_option(parser)
    use_project(copy_samples(parser.parse_args().samples, 'samples-check'))
    sys.exit(not run_tests(games()))


if __name__ == '__main__':
    main()
