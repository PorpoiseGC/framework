"""Counts lines of code, without empty lines and comments: count.py FOLDER…"""
import re
import sys
from pathlib import Path

CODE_FILES = ('.rs', '.c', '.h', '.py')


def main():
    for place in sys.argv[1:]:
        print_count(Path(place), place)


def print_count(path, title):
    counts = {file.relative_to(path.parent): count_lines(file) for file in code_files(path)}
    largest_first = sorted(counts.items(), key=lambda item: -item[1])
    details = ', '.join(f'{file} {count}' for file, count in largest_first)
    print(f'{sum(counts.values()):6} {title}   {details}')


def code_files(path):
    if path.is_file():
        return [path]
    return [file for file in path.rglob('*') if file.suffix in CODE_FILES and 'target' not in file.parts]


def count_lines(file):
    lines = [line.strip() for line in without_block_comments(file.read_text()).splitlines()]
    comment_marks = ('//', '#') if file.suffix == '.py' else ('//',)
    return sum(1 for line in lines if line and not line.startswith(comment_marks))


def without_block_comments(code):
    """Removes block comments and keeps their line breaks, so that code after a comment stays on its own line."""
    return re.sub(r'/\*.*?\*/', lambda comment: '\n' * comment[0].count('\n'), code, flags=re.DOTALL)


if __name__ == '__main__':
    main()
