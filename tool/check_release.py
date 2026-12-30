"""The checks before a release: everything that check_all.py does, and then all sample programs in Dolphin, each built from nothing with the packages as they would be published.

It ends with a report of one page, `target/release-check/report.html`. A person looks at the pictures in it, and plays a few games by hand. The release waits for both.

Every folder in the samples' `games` takes part. One without tests, a script that plays it, approved pictures or a budget fails."""
import argparse
import dataclasses
import html
import json
import os
import re
import shutil
import sys
import tarfile
import time
import tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import old_saves
from builder import RELEASE, build, stop_container
from new import make
from random_play import MOVES, SEEDS
from sample_copy import SAMPLES, copy_samples
from samples import end_in_memory
from workspace import BOLD, DIM, END, GREEN, LIBRARY, RED, ROOT, capture, games, home, use_project

WORK = ROOT / 'target/release-check'
REPORT = WORK / 'report.html'
NUMBERS = ROOT / 'tool/release_numbers.json'    # of the last release, to compare with
PACKAGES = ('porpoise-macros', 'porpoise-build', LIBRARY)
NEW_GAME = 'new-game'
PYTHON = sys.executable
PORPOISE = [PYTHON, ROOT / 'porpoise']
FRAMEWORK_CHECKS = ('check_card.py', 'check_console.py', 'check_live.py')
DISC_CHECKS = ('check_samples.py', 'check_visitors.py')
NOT_PLAY = re.compile(r'looks|film|perf')       # scripts with these names compare pictures, make films or measure
START_OF_MEMORY = 0x80000000
MORE_THAN_BEFORE = .10          # is marked in the report
COLUMNS = {'program': 'Program, KB', 'memory': 'Memory, KB', 'requests': 'Requests for memory', 'draws': 'Draws', 'vertices': 'Vertices', 'triangles': 'Triangles', 'overdraw': 'Overdraw'}


@dataclasses.dataclass
class Step:
    name: str
    passed: bool
    seconds: float
    trouble: str = ''


@dataclasses.dataclass
class Part:
    """A sample, or the framework itself."""
    name: str
    steps: list = dataclasses.field(default_factory=list)
    numbers: dict = dataclasses.field(default_factory=dict)
    pictures: list = dataclasses.field(default_factory=list)        # that changed: the script, the name, and the files

    @property
    def passed(self):
        return all(step.passed for step in self.steps)

    def run(self, name, work):
        """`work` returns what is wrong, or nothing."""
        started = time.time()
        try:
            trouble = work() or ''
        except (Exception, SystemExit) as error:
            trouble = str(error) or repr(error)
        step = Step(name, not trouble, time.time() - started, trouble)
        self.steps.append(step)
        sign = f'{RED}FAIL' if trouble else f'{GREEN}PASS'
        print(f'  {sign}{END}  {self.name:<18} {name:<16}{step.seconds:7.1f} s', flush=True)
        return step.passed


def main():
    arguments = read_arguments()
    os.environ['PORPOISE_DOLPHINS'] = '1'       # each command starts one, and `--dolphins` commands run at once
    started = time.time()
    shutil.rmtree(WORK / 'pictures', ignore_errors=True)
    WORK.mkdir(parents=True, exist_ok=True)
    framework = Part('framework')
    if not arguments.only:
        framework.run('check_all.py', lambda: command([PYTHON, 'tool/check_all.py', '--samples', arguments.samples], ROOT))
        framework.run('saves are kept', releases_without_saves)
    packages = make_packages()
    copy = copy_samples(arguments.samples, 'release-samples', packages)
    use_each_other(copy / 'Cargo.toml', packages)
    if not arguments.keep:
        shutil.rmtree(copy / 'target', ignore_errors=True)
    new_game = None if arguments.only else make_new_game(packages)
    use_fresh_folders(copy)
    names = [name for name in games() if not arguments.only or name in arguments.only]
    samples = [Part(name) for name in names]
    all_samples = Part('all samples')
    all_samples.run('tests on the Mac', lambda: command([*PORPOISE, 'test'], copy))
    for sample in samples:
        prepare(sample)
    with ThreadPoolExecutor(arguments.dolphins) as pool:
        jobs = [pool.submit(play, sample, arguments) for sample in samples]
        if not arguments.only:
            jobs += [pool.submit(framework.run, check, lambda check=check: command([PYTHON, f'tool/{check}', *few_dolphins(check)], ROOT)) for check in FRAMEWORK_CHECKS]
            jobs.append(pool.submit(check_new_game, framework, new_game))
        for job in jobs:
            job.result()
    if not arguments.only:
        for check in DISC_CHECKS:
            all_samples.run(check, lambda check=check: command([PYTHON, ROOT / 'tool' / check], copy))
    parts = [framework, all_samples, *samples]
    before = json.loads(NUMBERS.read_text()) if NUMBERS.exists() else {'version': 'none', 'samples': {}}
    REPORT.write_text(report(parts, before, time.time() - started))
    if arguments.save_numbers:
        save_numbers(before, samples)
    say_result(parts, time.time() - started)


def read_arguments():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--samples', type=Path, default=SAMPLES, metavar='FOLDER', help='where the sample programs are; without it, in porpoise-samples beside this folder')
    parser.add_argument('--only', nargs='+', metavar='SAMPLE', help='only these samples, and nothing else')
    parser.add_argument('--dolphins', type=int, default=3, help='how many Dolphins play at once')
    parser.add_argument('--moves', type=int, default=MOVES, help='how long the random buttons play, for each seed')
    parser.add_argument('--keep', action='store_true', help='build on what was compiled last time, and not from nothing')
    parser.add_argument('--save-numbers', action='store_true', help='for the release itself: keep size, memory and cost in tool/release_numbers.json, to compare the next one with')
    arguments = parser.parse_args()
    arguments.samples = arguments.samples.resolve()
    return arguments


def command(parts, folder):
    """Returns the end of what it said when it fails."""
    result = capture(parts, cwd=folder)
    return '\n'.join((result.stdout + result.stderr).strip().splitlines()[-25:]) or f'ended with {result.returncode}' if result.returncode else ''


def few_dolphins(check):
    return ['--jobs', '1'] if check == 'check_console.py' else []


def releases_without_saves():
    """Each release leaves saves behind, which every later version has to load."""
    tags = capture(['git', '-C', ROOT, 'tag', '--list', 'v*']).stdout.split()
    missing = [tag for tag in tags if not any((old_saves.SAVES / tag[1:]).glob('*.gci'))]
    return f'No save in tool/old-saves of {", ".join(missing)}. tool/old_saves.py says how to make them' if missing else ''


# ---- the packages ----

def make_packages():
    """The packages as crates.io would get them, unpacked. A file that is missing in one of them is noticed here, and not by the first person who uses it."""
    made = WORK / 'cargo'
    shutil.rmtree(made / 'package', ignore_errors=True)
    names = [part for name in PACKAGES for part in ('-p', name)]
    result = capture(['cargo', 'package', *names, '--no-verify', '--allow-dirty', '--target-dir', made], cwd=ROOT)
    if result.returncode:
        raise SystemExit(result.stderr)
    folder = WORK / 'packages'
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    version = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
    for name in PACKAGES:
        with tarfile.open(made / f'package/{name}-{version}.crate') as package:
            package.extractall(folder, filter='data')
        (folder / f'{name}-{version}').rename(folder / name)
    return folder


def use_each_other(cargo, packages):
    """A package names the others by their version, which is not on crates.io yet."""
    lines = ''.join(f'{name} = {{ path = "{packages / name}" }}\n' for name in PACKAGES if name != LIBRARY)
    cargo.write_text(f'{cargo.read_text()}\n[patch.crates-io]\n{lines}')


def use_fresh_folders(folder):
    """A container that still runs since the last time holds on to the folders of then, which are deleted, and finds nothing in them."""
    use_project(folder)
    stop_container()


# ---- one sample ----

def prepare(sample):
    sample.run('is complete', lambda: what_is_missing(sample.name))
    if sample.run('development build', lambda: build(sample.name) and ''):
        sample.run('release build', lambda: measure_program(sample))


def what_is_missing(name):
    folder = home(name)
    scripts = [file.stem for file in (folder / 'flows').glob('*.py')]
    budget = tomllib.loads((folder / 'gcdev.toml').read_text()).get('budget', {}) if (folder / 'gcdev.toml').exists() else {}
    there = {
        'tests': any('it!(' in file.read_text() for file in (folder / 'src').rglob('*.rs')),
        'a script that plays it, in flows': any(not NOT_PLAY.search(script) for script in scripts),
        'approved pictures': any(folder.glob('flows/approved/*/*.png')) or any(folder.glob('looks/*.png')),
        'a budget in gcdev.toml': bool(budget),
    }
    missing = [what for what, is_there in there.items() if not is_there]
    return f'It has no {", and no ".join(missing)}' if missing else ''


def measure_program(sample):
    elf, size = build(sample.name, RELEASE)
    used = end_in_memory(elf.with_suffix('.dol').read_bytes()) - START_OF_MEMORY
    sample.numbers |= {'program': round(size / 1024), 'memory': round(used / 1024)}


def play(sample, arguments):
    """Everything that needs Dolphin. Two scripts of the same game would write to the same folder, so they run one after the other."""
    if not all(step.passed for step in sample.steps if 'build' in step.name):
        return
    name, folder = sample.name, home(sample.name)
    approved = [file.name for file in (folder / 'flows/approved').glob('*/')]
    measuring = scripts_that_measure(name)
    others = {file.stem for file in (folder / 'flows').glob('*.py') if not file.stem.startswith('film')}
    scripts = sorted(others - set(approved) - set(measuring))
    if scripts:
        sample.run('scripts', lambda: command([*PORPOISE, 'flow', name, *scripts], folder))
    if approved or any('in_dolphin' in file.read_text() for file in (folder / 'src').rglob('*.rs')):
        sample.run('porpoise check', lambda: command([*PORPOISE, 'check', name], folder))
        keep_pictures(sample, approved)
    if old_saves.saves_for(name):
        sample.run('old saves', lambda: old_saves.check(name))
    for script in measuring:
        sample.run(f'budget, {script}' if script else 'budget', lambda script=script: measure_frames(sample, script))
    seeds = [str(seed) for seed in SEEDS]
    sample.run('random buttons', lambda: command([PYTHON, ROOT / 'tool/random_play.py', name, '--moves', arguments.moves, '--seeds', *seeds], folder))


def scripts_that_measure(name):
    """The scripts called `perf…`, or `view`, which goes where most is to be seen. Without them the first scene is measured."""
    flows = home(name) / 'flows'
    return [file.stem for file in sorted(flows.glob('perf*.py')) or flows.glob('view.py')] or [None]


def measure_frames(sample, script):
    """The numbers of a sample are the most of all its scripts."""
    file = home(sample.name) / '.gcdev/runs/perf-default/perf.json'
    file.unlink(missing_ok=True)
    trouble = command([*PORPOISE, 'perf', sample.name, *(['--flow', script] if script else [])], home(sample.name))
    if file.exists():
        measured = json.loads(file.read_text())
        most = {name: count['max'] for name, count in measured['counts'].items()}
        now = {
            'requests': most.get('memory', 0),
            'draws': most.get('draws', 0),
            'vertices': most.get('all_vertices', 0),
            'triangles': most.get('triangles', 0),
            'overdraw': measured.get('overdraw') or 0,
        }
        sample.numbers |= {name: max(number, sample.numbers.get(name, 0)) for name, number in now.items()}
    return trouble


def keep_pictures(sample, scripts):
    """In a folder of the report, because the next run writes over them."""
    for script in scripts:
        result = home(sample.name) / '.gcdev/runs' / script / 'result.json'
        if not result.exists():
            continue
        for picture in json.loads(result.read_text())['pictures']:
            if picture['status'] not in ('new', 'changed'):
                continue
            kept = []
            for file in (Path(picture['approved']), result.parent / picture['file'], result.parent / picture.get('diff', 'none')):
                if file.is_file():
                    to = WORK / 'pictures' / f'{sample.name}-{len(sample.pictures)}-{len(kept)}.png'
                    to.parent.mkdir(exist_ok=True)
                    shutil.copy(file, to)
                    kept.append(to.relative_to(WORK))
            sample.pictures.append((script, picture['name'], kept))


# ---- a new game ----

def make_new_game(packages):
    """What somebody gets on the first day: `porpoise new`, with the new packages."""
    folder = WORK / NEW_GAME
    shutil.rmtree(folder, ignore_errors=True)
    make(folder)
    cargo = folder / 'Cargo.toml'
    cargo.write_text(cargo.read_text().replace(str(ROOT / 'crates'), str(packages)))
    use_each_other(cargo, packages)
    use_fresh_folders(folder)
    return folder


def check_new_game(framework, folder):
    """Tested, built, played and measured."""
    for what in (['test'], ['release'], ['flow'], ['perf']):
        if not framework.run(f'new game, {what[0]}', lambda: command([*PORPOISE, *what], folder)):
            return


# ---- the report ----

def grown(before, now):
    return before is not None and now is not None and now > before * (1 + MORE_THAN_BEFORE)


def report(parts, before, seconds):
    good = all(part.passed for part in parts)
    commit = capture(['git', '-C', ROOT, 'describe', '--always', '--dirty', '--tags']).stdout.strip()
    samples = [part for part in parts if part.numbers]
    return f'''<!doctype html><meta charset="utf-8"><title>Porpoise release check</title>
<style>body{{font:15px/1.5 system-ui;max-width:1100px;margin:2em auto;padding:0 1em}}table{{border-collapse:collapse;margin:1em 0}}td,th{{padding:.25em .8em;text-align:left;border-bottom:1px solid #ddd}}td.n{{text-align:right}}.bad{{color:#b00020;font-weight:600}}pre{{background:#f5f5f5;padding:1em;overflow:auto}}img{{width:32%}}small{{color:#666}}</style>
<h1>{'Everything passed' if good else 'Not ready'}</h1><p>{html.escape(commit)}, {time.strftime('%Y-%m-%d %H:%M')}, {seconds / 60:.0f} minutes</p>
<table><tr><th>What<th>Result<th>Time<th>Failed</tr>{''.join(map(row_of_part, parts))}</table>
<h2>Size and cost</h2><p>Memory is what the program takes before it asks for more. The columns after it are the most in one frame. In small is what release {html.escape(before['version'])} had. More than {MORE_THAN_BEFORE:.0%} above it is red.</p>
<table><tr><th>Sample{''.join(f'<th>{title}' for title in COLUMNS.values())}</tr>{''.join(row_of_numbers(part, before['samples'].get(part.name, {})) for part in samples)}</table>
<h2>Pictures that changed</h2>{''.join(map(pictures_of, parts)) or '<p>None.</p>'}
{''.join(map(troubles_of, parts))}
'''


def row_of_part(part):
    failed = ', '.join(step.name for step in part.steps if not step.passed)
    return f'<tr><td>{part.name}<td class="{"" if part.passed else "bad"}">{"pass" if part.passed else "FAIL"}<td class="n">{sum(step.seconds for step in part.steps):.0f} s<td>{failed}</tr>'


def row_of_numbers(part, before):
    def cell(name):
        now, old = part.numbers.get(name), before.get(name)
        if now is None:
            return '<td>'
        return f'<td class="n {"bad" if grown(old, now) else ""}">{now:,}{"" if old is None else f" <small>{old:,}</small>"}'
    return f'<tr><td>{part.name}{"".join(map(cell, COLUMNS))}</tr>'


def pictures_of(part):
    return ''.join(
        f'<h3>{part.name}, {html.escape(script)}: {html.escape(name)}</h3><p>Approved, now, and the difference.</p>' + ''.join(f'<img src="{file}">' for file in files)
        for script, name, files in part.pictures
    )


def troubles_of(part):
    return ''.join(f'<h2>{part.name}, {step.name}</h2><pre>{html.escape(step.trouble)}</pre>' for step in part.steps if not step.passed)


def save_numbers(before, samples):
    """Those of samples that were not measured this time stay."""
    version = tomllib.loads((ROOT / 'Cargo.toml').read_text())['workspace']['package']['version']
    numbers = {'version': version, 'samples': before['samples'] | {sample.name: sample.numbers for sample in samples if sample.numbers}}
    NUMBERS.write_text(json.dumps(numbers, indent=1, sort_keys=True) + '\n')


def say_result(parts, seconds):
    for part in parts:
        for step in part.steps:
            if not step.passed:
                print(f'\n{BOLD}{part.name}, {step.name}{END}\n{step.trouble}')
    failed = [part.name for part in parts if not part.passed]
    print(f'\n  {len(parts) - len(failed)} of {len(parts)} passed {DIM}in {seconds / 60:.0f} minutes{END}')
    print(f'  Look at the pictures in {REPORT.relative_to(ROOT)}, and play some games by hand: porpoise samples')
    sys.exit(bool(failed))


if __name__ == '__main__':
    main()
