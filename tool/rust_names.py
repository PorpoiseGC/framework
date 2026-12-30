"""Makes the mangled names of Rust functions readable: `_RNvNtNtCsgYRg_3kit8graphics5queue7quad_of` is `porpoise::graphics::queue::quad_of`. Types between angle brackets are left out."""
import re

LONGEST_PATH = 5
SKIPPED = re.compile(r'(?:C?s|B)[0-9a-zA-Z]*_')     # a number for the version of a crate, or a reference to an earlier part
LENGTH = re.compile(r'(\d+)_?')


def readable(name):
    if not name or not name.startswith('_R'):
        return name
    words = words_in(name.split('.llvm')[0][2:])
    if len(words) > LONGEST_PATH:
        words = [*words[:2], '…', *words[-2:]]
    return '::'.join(words) or name


def words_in(code):
    """Returns the parts of a name. Each one stands after its length."""
    words = []
    place = 0
    while place < len(code):
        if skipped := SKIPPED.match(code, place):
            place = skipped.end()
        elif length := LENGTH.match(code, place):
            place = length.end() + int(length[1])
            words.append(code[length.end():place])
        else:
            place += 1
    return [word for word in words if word]
