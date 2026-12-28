"""Runs inside the build container: patch.py ROOT NAME ADDRESS NUMBER. Links only the game's own code, at ADDRESS, against the program that is running. Prints how large it is."""
import glob, os, re, shutil, struct, subprocess, sys
from pathlib import Path
root, name, at, number = Path(sys.argv[1]), sys.argv[2], int(sys.argv[3], 16), sys.argv[4]; os.chdir(root); out = root / 'out' / name; work = out / 'live'; crate = name.replace('-', '_')
B = '/opt/devkitpro/devkitPPC/bin/powerpc-eabi-'; O = '/opt/devkitpro/libogc2/gamecube'; library = root / f'target/gamecube/debug/lib{crate}.a'; base = out / f'{name}.elf'

def run(*a):
    r = subprocess.run([str(x) for x in a], capture_output=True, text=True)
    if r.returncode: print(r.stderr[:4000], file=sys.stderr); sys.exit(1)
    return r.stdout
class Symbols:
    """The names in an ELF file, read directly, because starting another program for each file is slow."""
    def __init__(self, path):
        d = self.d = Path(path).read_bytes(); at, = struct.unpack('>I', d[32:36]); size, count = struct.unpack('>HH', d[46:50]); self.sections = [struct.unpack('>10I', d[at + i * size:at + i * size + 40]) for i in range(count)]; self.list = []
        for kind, off, length, link in [(s[1], s[4], s[5], s[6]) for s in self.sections]:
            if kind != 2: continue
            text = self.sections[link][4]
            for i in range(off, off + length, 16):
                n, value, size, info, _, where = struct.unpack('>IIIBBH', d[i:i + 16])
                if info & 15 in (3, 4) or not n: continue
                end = d.index(b'\0', text + n); self.list.append((d[text + n:end].decode(), value, size, info >> 4, where))
    def bytes(self, value, size, where, loaded=False):
        s = self.sections[where]; return None if s[1] == 8 else self.d[s[4] + value - (s[3] if loaded else 0):][:size]
    def name(self, where): t = self.sections[struct.unpack('>H', self.d[50:52])[0]][4] + self.sections[where][0]; return self.d[t:self.d.index(b'\0', t)]
    def writable(self, where): return 0 < where < len(self.sections) and self.sections[where][2] & 1

members = [m for m in run(B + 'ar', 't', library).splitlines() if m.startswith(crate + '-') or m.startswith(crate + '.')]
shutil.rmtree(work / 'objects', ignore_errors=True); (work / 'objects').mkdir(parents=True); run(B + 'ar', 'x', '--output', work / 'objects', library, *members); objects = sorted(glob.glob(str(work / 'objects/*')))
first = Symbols(base); have = {}
for s, value, size, bind, where in first.list:
    if where and where < 0xff00: have.setdefault(s, (value, size, where))
have.pop('game_scenes', None); have.pop('game_patch', None)
ledger = work / 'ledger'; kept = dict((l.split()[0], int(l.split()[1], 16)) for l in ledger.read_text().splitlines()) if ledger.exists() else {}   # variables that earlier patches brought
fixed = {}; mine = set(); changing = set()
for o in objects:
    e = Symbols(o); show = []
    for s, value, size, bind, where in e.list:
        if not where or where >= 0xff00: continue
        mine.add(s); same = False
        if e.writable(where) and not e.name(where).startswith(b'.data.rel.ro'):                                               # a variable: use the running program's one, so it keeps its value
            changing.add(s)
            if s in kept: fixed[s] = kept[s]; same = True
            elif s in have and first.writable(have[s][2]): fixed[s] = have[s][0]; same = True
        elif size >= 512 and s in have and have[s][1] == size and e.bytes(value, size, where) == first.bytes(have[s][0], size, have[s][2], True): fixed[s] = have[s][0]; same = True   # the same picture or sound is there already
        if same and bind == 0: show.append(s)
    if show: run(B + 'objcopy', *[f'--globalize-symbol={s}' for s in show], o)
for s, (value, _, _) in have.items():
    if s not in mine: fixed.setdefault(s, value)
for s, value in kept.items():
    if s not in mine: fixed.setdefault(s, value)
(work / 'fixed.s').write_text(''.join(f'.globl "{s}"\n.set "{s}",0x{v:x}\n' for s, v in fixed.items())); run(B + 'as', '-o', work / 'fixed.o', work / 'fixed.s')
elf = work / f'{number}.elf'
run(B + 'gcc', '-nostdlib', '-nostartfiles', f'-Wl,--defsym=PATCH_AT=0x{at:x}', '-Wl,-T,engine/patch.lds', '-Wl,--allow-multiple-definition,--no-warn-rwx-segments,--gc-sections,-z,noexecstack,--no-warn-execstack', work / 'fixed.o', root / 'target/engine/dev/entry.o', *objects, library, f'-L{O}/lib', '-lasnd', '-lbba', '-logc', '-lm', '-o', elf)
run(B + 'objcopy', '-O', 'binary', '-j', '.patch', elf, elf.with_suffix('.bin')); new = Symbols(elf)
if any(s[5] for i, s in enumerate(new.sections) if new.name(i) == b'.startup'): sys.exit('The new code needs work at start-up, which only a fresh start can do')
with open(ledger, 'a') as f:                                                                            # variables that are new here stay where they are for the next patch
    for s, value, size, bind, where in new.list:
        if s in changing and s not in kept and value >= at: f.write(f'{s} {value:x}\n')
print(elf.with_suffix('.bin').stat().st_size)
