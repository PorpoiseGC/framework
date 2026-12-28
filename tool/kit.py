"""The kit's command. `./kit` lists what it can do."""
import argparse, concurrent.futures, os, re, shutil, subprocess, sys, time
from pathlib import Path
sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent; GCDEV = Path(os.environ.get('GCDEV', ROOT.parent / 'gcdev')); BOX = 'gckit'
sys.path.insert(0, str(GCDEV))
GREEN, RED, DIM, BOLD, END = ('\033[32m', '\033[31m', '\033[2m', '\033[1m', '\033[0m') if sys.stdout.isatty() else ('',) * 5

def sh(cmd, **k): return subprocess.run([str(c) for c in cmd], text=True, capture_output=True, **k)
def games(): return sorted(p.parent.name for p in ROOT.glob('games/*/Cargo.toml'))
def which(name):
    if name: name = Path(name).name
    here = Path.cwd().resolve()
    if not name and ROOT / 'games' in here.parents: name = here.relative_to(ROOT / 'games').parts[0]
    if name not in games(): raise SystemExit(f'Which game? One of: {", ".join(games())}')
    return name

def box():
    if sh(['docker', 'exec', BOX, 'true']).returncode:
        sh(['docker', 'rm', '-f', BOX]); r = sh(['docker', 'run', '-d', '--init', '--name', BOX, '--network', 'none', '-v', f'{ROOT}:{ROOT}', 'gcdev:1', 'sleep', '43200'])
        if r.returncode and sh(['docker', 'exec', BOX, 'true']).returncode: raise SystemExit(f'Is Docker running? {r.stderr}')
def cargo(name, release=False, quiet=False):
    e = dict(os.environ, RUSTC_BOOTSTRAP='1', CARGO_TERM_COLOR='always' if GREEN else 'never')
    a = ['cargo', 'rustc', '-q', '-p', name, '--lib', '--crate-type', 'staticlib', '--target', ROOT / 'gamecube.json', '-Zbuild-std=core,alloc', '-Zjson-target-spec', *(['--release'] if release else []), '--', '-Zcrate-attr=no_std']
    return sh(a, cwd=ROOT, env=e)
def build(name, release=False):
    """The program for the console: (ELF, bytes of the DOL)."""
    r = cargo(name, release)
    if r.returncode: raise SystemExit(r.stderr)
    if r.stderr.strip(): print(r.stderr, file=sys.stderr)
    box(); r = sh(['docker', 'exec', BOX, 'python3', ROOT / 'tool/build.py', ROOT, name, 'release' if release else 'dev'])
    if r.returncode: raise SystemExit(r.stderr)
    if r.stderr.strip(): print(r.stderr, file=sys.stderr)
    elf, size = r.stdout.split(); return Path(elf), int(size)

def do_build(a):
    n = which(a.game); t = time.time(); elf, size = build(n, a.release); print(f'{n}: {elf.with_suffix(".dol").relative_to(ROOT)}, {size / 1024:.0f} KB, {size // 8192 + 1} memory card blocks, in {time.time() - t:.1f} s')

def do_test(a):
    names = [which(a.game)] if a.game else ['kit', *games()]; t = time.time()
    r = subprocess.run(['cargo', 'test', '-q', '--lib', '--no-run', *[x for n in names for x in ('-p', n)]], cwd=ROOT)
    if r.returncode: raise SystemExit(1)
    def go(n): return n, sh(['cargo', 'test', '-q', '-p', n, '--lib', '--', '--format', 'pretty', *([a.only] if a.only else [])], cwd=ROOT)
    passed = failed = 0
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        for n, r in pool.map(go, names):
            lines = re.findall(r'^test (?:\w+::)*(\w+)(?: - should panic)? \.\.\. (\w+)', r.stdout, re.M)
            if not lines and r.returncode == 0: continue
            print(f'\n  {BOLD}{n}{END}')
            for test, how in sorted(lines, key=lambda l: l[1] != 'ok'):
                words = re.sub(r'_+', ' ', test).strip(); ok = how == 'ok'; passed += ok; failed += how == 'FAILED'; print(f"  {GREEN + '✓' if ok else RED + '✗'}{END} {words}")
                if not ok:
                    m = re.search(rf'---- \S*{test} stdout ----\n(.*?)(?=\n---- |\nfailures:|\Z)', r.stdout, re.S)
                    if m: why = re.sub(r"thread '.*?' (?:\(\d+\) )?panicked at (.*?):(\d+):\d+:", r'at \1:\2', m[1]); print('\n'.join('      ' + l for l in why.split('note: run with')[0].strip().splitlines()))
            if not lines: print(r.stdout + r.stderr); failed += 1
    print(f'\n  {GREEN if not failed else RED}{passed} passed{f", {failed} failed" if failed else ""}{END} {DIM}in {time.time() - t:.1f} s{END}'); raise SystemExit(bool(failed))

def main():
    p = argparse.ArgumentParser(prog='kit', description='Makes GameCube programs.'); s = p.add_subparsers(title='what it can do', metavar='')
    def add(name, work, help): c = s.add_parser(name, help=help); c.add_argument('game', nargs='?'); c.set_defaults(work=work); return c
    c = add('test', do_test, 'run the tests, on the Mac'); c.add_argument('--only')
    c = add('build', do_build, 'make the program for the console'); c.add_argument('--release', action='store_true', help='smaller and faster, without the tools for development')
    try: import play; play.commands(add)
    except ImportError as e: print(e)
    a = p.parse_args(); a.work(a) if hasattr(a, 'work') else p.print_help()
if __name__ == "__main__": sys.modules["kit"] = sys.modules["__main__"]; main()
