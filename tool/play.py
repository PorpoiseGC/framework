"""Running games in Dolphin: scripted runs with pictures, and budgets. Everything here leans on gcdev."""
import argparse, concurrent.futures, contextlib, io, json, os, sys, time
from pathlib import Path
from gcdev import cli, session
from gcdev.project import Project
from kit import BOLD, END, GREEN, RED, ROOT, build, games, which

# A press lasts a number of the console's frames, not of the Mac's seconds, so a busy Mac never loses one.
def frames(self, n, timeout=30):
    """Lets the game show so many pictures."""
    goal = self.value('kit_frame') + n; self.until(f'{n} frames', lambda: self.value('kit_frame') >= goal, timeout)
def press(self, button, hold=5): self.hold(button); self.frames_(hold); self.release(button); self.frames_(5)
def seconds(self, n): self.frames_(round(n * 60), n * 6 + 20)
def push(self, x, y, n): self.stick(x, -y); self.frames_(n); self.stick(0, 0); self.frames_(2)
session.Session.frames_ = frames; session.Session.press = press; session.Session.play_for = seconds; session.Session.push = push
look = session.Session.line
def line(self, l):
    if l.startswith('@gc stopped '): self.stopped = l[12:].strip()
    if l.startswith('@gc broke '): self.stopped = 'broke in ' + '; '.join(self.project.addr2line(self.elf.path, [int(x, 16) for x in l.split()[2:4]])[:2])
    look(self, l)
session.Session.line = line; session.Session.stopped = None; session.Session.may_stop = False
wait_until = session.Session.until
def until(self, what, test, timeout=15):
    def check():
        if self.stopped and not self.may_stop: raise session.FlowError(f'the game stopped: {self.stopped}')
        return test()
    return wait_until(self, what, check, timeout)
session.Session.until = until
start = session.Session.__init__
def init(self, *a, watch=(), **k): start(self, *a, watch=watch if k.get('label') == 'rehearsal-machine' else [*dict.fromkeys(['kit_frame', *watch])], **k)      # what goes over the network has no names in it
session.Session.__init__ = init

def options(**k): return argparse.Namespace(**(dict(names=[], no_build=True, console=False, rehearse=False, backend=None, arg=[], set=[], jobs=3, no_video=True, speed='1.0', scene=None, frames=240, warmup=30, hz=1009, flow=None, save=False) | k))
@contextlib.contextmanager
def inside(folder):
    was = os.getcwd(); os.chdir(folder)
    try: yield
    finally: os.chdir(was)
def home(name): return ROOT / 'games' / name

def do_flow(a):
    n = which(a.game); build(n)
    with inside(home(n)): sys.exit(cli.cmd_flow(options(names=a.names, no_video=not a.video)))
def do_approve(a):
    n = which(a.game)
    with inside(home(n)): sys.exit(cli.cmd_approve(options(names=a.names)))
def do_perf(a):
    n = which(a.game); build(n)
    with inside(home(n)): sys.exit(cli.cmd_perf(options(flow=a.flow, frames=a.frames, save=a.save, scene=a.budget)))

def commands(add):
    import live; c = add('play', live.do_play, 'play it in a window, and change it while it runs'); c.add_argument('--keyboard', action='store_true', help='the keyboard is controller 1')
    c = add('flow', do_flow, 'play a script in Dolphin and take pictures'); c.add_argument('names', nargs='*'); c.add_argument('--video', action='store_true')
    c = add('approve', do_approve, 'the pictures of the last script are right'); c.add_argument('names', nargs='*')
    c = add('perf', do_perf, 'count what each picture costs, against the budget in gcdev.toml'); c.add_argument('--flow'); c.add_argument('--frames', type=int, default=240); c.add_argument('--save', action='store_true'); c.add_argument('--budget')
