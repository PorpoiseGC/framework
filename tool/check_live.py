"""Checks changing a game while it runs, without a window: new code keeps the values, a new shape starts the scene again, new pictures arrive, and mistakes are survived."""
import re, sys, time
from pathlib import Path
sys.dont_write_bytecode = True; sys.path.insert(0, str(Path(__file__).resolve().parent)); import kit; sys.modules['kit'] = kit
import play; from live import Live; from gcdev import rehearse, session; from gcdev.project import Project
name = 'star-catcher'; live = Live(name); source = live.folder / 'src/lib.rs'; picture = live.folder / 'assets/star.png'; text, dots = source.read_text(), picture.read_bytes()
gc = session.Console(Project(live.folder), live.elf, label='live', rehearse=True, watch=['kit_reloads', 'kit_broke']); gc.port = 0; gc.limit = 100
old = session.Dolphin.__init__; session.Dolphin.__init__ = lambda self, *a, **k: old(self, *a, **k | {'video': False}); times = []
def change(what, new):
    before = gc.value('kit_reloads'); source.write_text(new); t = time.time(); ok, error = live.patch(); gc.expect(ok, f'{what}: {error[:900]}'); gc.conn.sendall(live.message(*ok)); gc.until('the new code', lambda: gc.value('kit_reloads') > before)
    times.append(time.time() - t); print(f'  {what}: {times[-1]:.2f} s, {len(ok[0]) / 1024:.0f} KB, {"starts again" if ok[2] else "goes on"}'); gc.frames_(20)
def flow(gc):
    gc.play_for(.5); gc.press('A'); gc.play_for(1.5); gc.shot('before')
    change('Green words, same game', text.replace('text!(40, 30, "Stars', 'ink(GREEN); text!(40, 30, "Caught')); gc.shot('green words')
    change('Faster stars', text.replace('star.y += 3.0', 'star.y += 6.0')); gc.shot('faster')
    kit.sh(['python3', '-c', f"import sys; sys.path.insert(0, '{kit.ROOT}/tool'); from art import *; Canvas(32).circle(16, 16, 14, '#b478ff').save('{picture}')"]); change('A new picture', text); gc.play_for(.5); gc.shot('new picture')
    change('One more value', text.replace('    lives: i32,\n', '    lives: i32,\n    level: i32,\n').replace('lives: 3 }', 'lives: 3, level: 7 }').replace('"Stars {}", self.score', '"Level {} stars {}", self.level, self.score')); gc.shot('new shape')
    gc.may_stop = True; broke = gc.value('kit_broke'); source.write_text(text.replace('self.ship.keep_on_screen();', 'self.ship.keep_on_screen(); if every(20) { let none: Vec<i32> = vec![]; self.score = none[self.lives as usize]; }')); ok, error = live.patch(); gc.expect(ok, error); gc.conn.sendall(live.message(*ok))
    end = time.time() + 8
    while gc.value('kit_broke') == broke and time.time() < end: time.sleep(.05)
    gc.expect(gc.value('kit_broke') > broke, 'the mistake was caught'); time.sleep(.3); gc.shot('a mistake'); change('Repaired', text); gc.shot('repaired')
    bad, error = (source.write_text(text.replace('stick() * 5', 'stick() * "5"')), live.patch())[1]; gc.expect(not bad and 'src/lib.rs' in error, 'a mistake in the code is explained'); print('  Mistake: ' + live.short(error))
try: r = gc.run(flow)
finally: source.write_text(text); picture.write_bytes(dots)
print('PASS' if r['pass'] else 'FAIL', r['seconds'], r['error'] or ''); print(r['folder']); sys.exit(not r['pass'])
