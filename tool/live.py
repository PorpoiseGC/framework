"""Plays a game, and sends every saved change to the game while it runs."""
import hashlib, os, re, shutil, signal, socket, subprocess, sys, tempfile, threading, time
from pathlib import Path
from gcdev.elf import Elf
from gcdev.hw import my_ip
from kit import BOX, ROOT, build, cargo, sh, which

ROOM = 4 << 20
class Live:
    def __init__(self, name):
        self.name, self.folder, self.n = name, ROOT / 'games' / name, 0; self.elf, _ = build(name); shutil.rmtree(ROOT / 'out' / name / 'live', ignore_errors=True)
        self.start = self.at = Elf(self.elf).data['gcdev_arena'][0]; self.latest = self.elf; self.shape = self.shapes(); self.was = self.stamp()
    def files(self): return [f for d in ('src', 'assets') for f in (self.folder / d).rglob('*') if f.is_file() and not f.name.startswith('.')]
    def stamp(self): return {str(f): f.stat().st_mtime_ns for f in self.files()}
    def shapes(self):
        """A fingerprint of every type the game declares. When one changes, old values no longer fit."""
        text = ''
        for f in sorted(self.folder.glob('src/**/*.rs')):
            if f.name == 'tests.rs': continue
            code = re.sub(r'//.*', '', f.read_text()); text += ''.join(m[0] for m in re.finditer(r'\b(?:struct|enum|union|type|const)\s+\w+[^;{]*(?:;|\{(?:[^{}]|\{[^{}]*\})*\})', code))
        return hashlib.sha1(re.sub(r'\s+', '', text).encode()).hexdigest()
    def patch(self):
        """Only the game's own code: (bytes, address, fresh), or None and what is wrong."""
        r = cargo(self.name)
        if r.returncode: return None, r.stderr
        self.n += 1; r = sh(['docker', 'exec', BOX, 'python3', ROOT / 'tool/patch.py', ROOT, self.name, hex(self.at), self.n])
        if r.returncode: return None, r.stderr
        at, size, shape = self.at, int(r.stdout), self.shapes(); fresh = int(shape != self.shape); self.shape = shape; self.at += size + 31 & ~31; self.latest = ROOT / 'out' / self.name / 'live' / f'{self.n}.elf'
        if self.at > self.start + ROOM - (1 << 18): return None, 'The space for new code is full. Close the game and start it again.'
        return (self.latest.with_suffix('.bin').read_bytes(), at, fresh), ''
    @staticmethod
    def message(data, at, fresh): return f'code {at:x} {len(data):x} {fresh}\n'.encode() + data
    def short(self, error): m = re.search(r'src/([\w/]+\.rs):(\d+)', error); return f"Does not compile{f': {m[1]} line {m[2]}' if m else ''}. The Mac has the details."
    def line_of(self, pc):
        for elf in (self.latest, self.elf):
            r = sh(['docker', 'exec', BOX, '/opt/devkitpro/devkitPPC/bin/powerpc-eabi-addr2line', '-i', '-e', elf, pc]); m = re.search(rf'games/{self.name}/src/([\w/]+\.rs):(\d+)', r.stdout)
            if m: return f'{m[1]} line {m[2]}'
        return ''

KEYS = '''[GCPad2]
Device = Quartz/0/Keyboard & Mouse
Buttons/A = X
Buttons/B = Z
Buttons/X = C
Buttons/Y = V
Buttons/Z = S
Buttons/Start = Return
Main Stick/Up = `Up Arrow`
Main Stick/Down = `Down Arrow`
Main Stick/Left = `Left Arrow`
Main Stick/Right = `Right Arrow`
Triggers/L = Q
Triggers/R = W
'''
def do_play(a):
    print('Building. The first time takes longest.', flush=True); live = Live(which(a.game)); elf = Elf(live.elf); signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    server = socket.create_server(('', 0)); server.settimeout(60); home = Path(tempfile.mkdtemp(prefix='kit', dir='/tmp')); (home / 'Config').mkdir(); card = ROOT / 'out' / live.name / 'card'; card.mkdir(exist_ok=True)
    mine = Path.home() / 'Library/Application Support/Dolphin/Config/GCPadNew.ini'; pad = mine.read_text() if mine.exists() else ''; first = re.search(r'\[GCPad1\].*?(?=\[GCPad2\]|\Z)', pad, re.S)
    (home / 'Config/GCPadNew.ini').write_text(KEYS.replace('GCPad2', 'GCPad1') if a.keyboard or not first else first[0] + '\n' + KEYS)
    (home / 'Config/Dolphin.ini').write_text(f'[Analytics]\nEnabled = False\nPermissionAsked = True\n[AutoUpdate]\nUpdateTrack =\n[Interface]\nConfirmStop = False\nUsePanicHandlers = False\n[Input]\nBackgroundInput = False\n[Core]\nMMU = True\nSIDevice0 = 6\nSIDevice1 = 6\nSerialPort1 = 12\nBBA_BUILTIN_DNS = 1.1.1.1\nSlotA = 8\nSlotB = 255\nGCIFolderAPath = {card}\nFallbackRegion = 1\n[Display]\nRenderToMain = False\n')
    (home / 'game.elf').write_bytes(elf.with_args({'host': f'{my_ip(None)}:{server.getsockname()[1]}'}))
    dolphin = subprocess.Popen(['/Applications/Dolphin.app/Contents/MacOS/Dolphin', '-b', '-u', home, '-e', home / 'game.elf'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        game, _ = server.accept(); game.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1); sent = 0.0
        def listen():
            for l in game.makefile(errors='replace'):
                if l.startswith('@gc code live'): print(f'  running, {time.time() - sent:.1f} s after you saved', flush=True)
                elif l.startswith('@gc stopped'): print('  the game stopped: ' + l[12:].strip(), flush=True)
                elif l.startswith('@gc broke'): at = live.line_of(l.split()[2]); print(f'  the game stopped: {at or l.strip()}', flush=True); game.sendall(f'say {at}\n'.encode())
                elif not l.startswith('@gc'): print('  ' + l.rstrip(), flush=True)
        threading.Thread(target=listen, daemon=True).start()
        print(f'\nPlay with your controller, or the arrow keys, X for A and Return for START.\nChange something in games/{live.name}/src or assets, and save.\nClose the game window to end.\n', flush=True)
        while dolphin.poll() is None:
            time.sleep(.1); now = live.stamp()
            if now == live.was: continue
            live.was, sent = now, time.time(); print('Saved.', flush=True); ok, error = live.patch()
            if ok: game.sendall(live.message(*ok))
            else: print('\n' + error + '\n\n  The game goes on with the old code.', flush=True); game.sendall(f'say {live.short(error)}\n'.encode())
    except (KeyboardInterrupt, BrokenPipeError): pass
    except TimeoutError: print('The game did not call back. Try once more.')
    finally:
        if dolphin.poll() is None: dolphin.terminate()
        dolphin.wait(10); shutil.rmtree(home, ignore_errors=True)
