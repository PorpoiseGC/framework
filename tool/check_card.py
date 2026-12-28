"""Checks saves on a memory card in Dolphin: a second start, a save that grows, a damaged newest copy, and a file with nothing good left."""
import re, shutil, sys, tempfile
from pathlib import Path
sys.dont_write_bytecode = True; sys.path.insert(0, str(Path(__file__).resolve().parent)); import kit; sys.modules['kit'] = kit
import play; from gcdev import session; from gcdev.project import Project
elf, _ = kit.build('card-check'); home = kit.ROOT / 'games/card-check'; folder = Path(tempfile.mkdtemp(prefix='kitcard', dir='/tmp')); bad = 0
def run(what, want, card=folder, **args):
    global bad
    gc = session.Dolphin(Project(home), elf, label=re.sub(r'\W+', '-', what), args=args, video=False, quiet=True, settings={'SlotA': '8', 'GCIFolderAPath': card, 'GCIFolderAPathOverride': card} if card else {'SlotA': '255'}); got = []
    def flow(gc): got.append(gc.wait_log(r'card start (.*)', 10)[1]); got.append(gc.wait_log(r'card end (.*)', 15)[1]); gc.frames_(20); gc.shot(what)
    r = gc.run(flow); good = r['pass'] and got == want; bad += not good; print('PASS' if good else 'FAIL', what, got if good else f'{got}, not {want}. {r["error"] or ""}')
def file(): return next(folder.rglob('*.gci'))
def places(d): n = (len(d) - 64 - 8192) // 2; return [(int.from_bytes(d[a + 4:a + 8], 'big'), a) for a in (64 + 8192, 64 + 8192 + n)]
def spoil(which):
    d = bytearray(file().read_bytes()); [d.__setitem__(a + 20, d[a + 20] ^ 1) for _, a in sorted(places(d))[which:]]; file().write_bytes(d)
run('no card', ['Missing runs 0 big 0', 'Missing'], card=None)
run('first start', ['NoSave runs 0 big 0', 'Fine']); run('second start', ['Fine runs 1 big 0', 'Fine']); run('a save that grows', ['Fine runs 2 big 0', 'Fine'], big=1); run('after growing', ['Fine runs 3 big 20000', 'Fine'])
print('  files:', [f'{f.name} {f.stat().st_size}' for f in folder.rglob('*.gci')])
spoil(-1); run('newest copy damaged', ['Fine runs 3 big 20000', 'Fine']); run('good again', ['Fine runs 4 big 20000', 'Fine']); spoil(0); run('both damaged', ['Damaged runs 0 big 0', 'Damaged']); run('over it, when asked', ['Damaged runs 0 big 0', 'Fine'], over=1); run('at last', ['Fine runs 1 big 0', 'Fine'])
shutil.rmtree(folder); sys.exit(bool(bad))
