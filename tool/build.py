"""Runs inside the build container: link.py ROOT NAME KIND, where KIND is dev or release. Compiles the engine when it changed, and links it with the game's library."""
import os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
root, name, kind = Path(sys.argv[1]), sys.argv[2], sys.argv[3]; dev = kind == 'dev'
B = '/opt/devkitpro/devkitPPC/bin/powerpc-eabi-'; O = '/opt/devkitpro/libogc2/gamecube'
M = '-DGEKKO -mogc -mcpu=750 -meabi -mhard-float -g'.split()
C = [*M, '-O2', '-Wall', '-Wextra', '-ffunction-sections', '-fdata-sections', '-Iengine', f'-I{O}/include', *(['-DGCDEV'] if dev else [])]
os.chdir(root); objects = root / 'target/engine' / kind; objects.mkdir(parents=True, exist_ok=True); out = root / 'out' / name; out.mkdir(parents=True, exist_ok=True)

def run(*a):
    r = subprocess.run([str(x) for x in a], capture_output=True, text=True)
    if r.returncode: print(r.stdout + r.stderr[:6000], file=sys.stderr); sys.exit(1)
    if r.stderr: print(r.stderr, file=sys.stderr)
    return r.stdout
newest = max(f.stat().st_mtime for f in Path('engine').glob('*.h'))
def compile(source):
    o = objects / (source.stem + '.o')
    if not o.exists() or o.stat().st_mtime < max(newest, source.stat().st_mtime): run(B + 'gcc', *C, *(['-w'] if source.stem == 'gcdev' else []), '-c', source, '-o', o)
    return o
with ThreadPoolExecutor(4) as pool: parts = list(pool.map(compile, sorted(Path('engine').glob('*.c'))))
hooks = re.search(r'GCDEV_HOOKS := (.*)', Path('engine/gcdev.mk').read_text())[1].split() if dev else []
library = root / 'target/gamecube' / ('debug' if dev else 'release') / f"lib{name.replace('-', '_')}.a"
elf = out / (name + ('' if dev else '-release') + '.elf')
run(B + 'gcc', *M, *parts, library, *[f'-Wl,--wrap={h}' for h in hooks], f'-L{O}/lib', '-lasnd', '-lfat', *(['-lbba'] if dev else []), '-logc', '-lm', '-Wl,-z,noexecstack,--no-warn-execstack', '-Wl,--no-gc-sections' if dev else '-Wl,--gc-sections', f'-Wl,-Map,{elf.with_suffix(".map")}', '-o', elf)
run('/opt/devkitpro/tools/bin/elf2dol', elf, elf.with_suffix('.dol'))
print(f'{elf} {elf.with_suffix(".dol").stat().st_size}')
