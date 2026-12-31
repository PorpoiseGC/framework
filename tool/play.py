"""Plays a game in Dolphin's window. `porpoise dev` also sends every saved change to the running game. `porpoise play` runs the release build."""
import contextlib
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

from accuracy import make_accurate
from builder import RELEASE, build
from gateway import gateway, port_for_visitors
from live import Live, PatchFailed, short_error
from workspace import DOLPHIN, choose_game, home, output, short

from gcdev.elf import Elf
from gcdev.hw import my_ip

OWN_CONTROLLERS = Path.home() / 'Library/Application Support/Dolphin/Config/GCPadNew.ini'
SECONDS_TO_CALL_BACK = 60
SECONDS_BETWEEN_LOOKS = .1

KEYBOARD_AS_CONTROLLER = '''[GCPad{number}]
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

# In Dolphin, 12 is a network adapter that Dolphin simulates. The console can call others through it, and nothing can call the console.
OWN_NETWORK = {'SerialPort1': 12, 'BBA_BUILTIN_DNS': '1.1.1.1'}

# With DSPHLE, Dolphin does not run the sound chip's program, and the game is silent. SIDevice 6 is a normal controller. SlotA 8 is a memory card kept as a folder, and 255 is an empty slot.
DOLPHIN_SETTINGS = '''[Analytics]
Enabled = False
PermissionAsked = True
[AutoUpdate]
UpdateTrack =
[Interface]
ConfirmStop = False
UsePanicHandlers = False
[Input]
BackgroundInput = False
[Core]
MMU = True
DSPHLE = False
SIDevice0 = 6
SIDevice1 = 6
{network}SlotA = 8
SlotB = 255
GCIFolderAPath = {card}
FallbackRegion = 1
[Display]
RenderToMain = False
'''

# Without this, Dolphin keeps frames only on the graphics card. The loading screen draws over the last frame in memory, and would show purple.
PICTURE_SETTINGS = '''[Hacks]
XFBToTextureEnable = False
'''


def dev_command(arguments):
    say('Building. The first time takes longest.')
    live = Live(choose_game(arguments.game))
    # A request to stop must also close Dolphin, so it becomes an exception that reaches `finally`.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    server = socket.create_server(('', 0))
    server.settimeout(SECONDS_TO_CALL_BACK)
    folder = Path(tempfile.mkdtemp(prefix='porpoise', dir='/tmp'))
    port = port_for_visitors(live.game)
    network = gateway(folder, port) if port else contextlib.nullcontext(({}, None))
    dolphin = None
    try:
        with network as (settings, mac):
            write_settings(folder, live.game, arguments.keyboard, settings, arguments.fast)
            dolphin = start_dolphin(folder, live.elf, mac or my_ip(None), server.getsockname()[1])
            connection, _ = server.accept()
            RunningGame(live, connection).follow(dolphin)
    except (KeyboardInterrupt, BrokenPipeError):
        pass
    except TimeoutError:
        print(f'The game did not connect to porpoise dev in {SECONDS_TO_CALL_BACK} seconds. Run the command again.')
    finally:
        if dolphin:
            if dolphin.poll() is None:
                dolphin.terminate()
            dolphin.wait(10)
        shutil.rmtree(folder, ignore_errors=True)


def play_command(arguments):
    say('Building. The first time takes longest.')
    game = choose_game(arguments.game)
    elf, _ = build(game, RELEASE)
    port = port_for_visitors(game)
    with tempfile.TemporaryDirectory(prefix='porpoise', dir='/tmp') as folder, gateway(Path(folder), port) if port else contextlib.nullcontext(({}, None)) as (settings, _):
        write_settings(Path(folder), game, arguments.keyboard, settings, arguments.fast)
        say('\nPlay with your controller, or the arrow keys, X for A and Return for START.\nClose the game window to end.\n')
        play_in_window(folder, elf.with_suffix('.dol'))


def play_in_window(folder, program):
    """Waits until the window is closed or the user presses Control and C."""
    dolphin = subprocess.Popen([DOLPHIN, '-b', '-u', folder, '-e', program], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        dolphin.wait()
    except KeyboardInterrupt:
        dolphin.terminate()
        dolphin.wait(10)


class RunningGame:
    """The connection with a running game. One thread prints what the game says, and the other one looks for saved files."""

    def __init__(self, live, connection):
        self.live = live
        self.connection = connection
        self.saved_at = 0.0
        # Without this, short messages wait for more to send.
        connection.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)

    def follow(self, dolphin):
        """Sends changes until the window is closed."""
        threading.Thread(target=self.listen, daemon=True).start()
        say(
            '\nPlay with your controller, or the arrow keys, X for A and Return for START.\n'
            f'Change something in {short(home(self.live.game) / "src")} or assets, and save.\n'
            'Close the game window to end.\n'
        )
        while dolphin.poll() is None:
            time.sleep(SECONDS_BETWEEN_LOOKS)
            if self.live.files_changed():
                self.send_change()

    def send_change(self):
        self.saved_at = time.time()
        say('Saved.')
        try:
            patch = self.live.make_patch()
        except PatchFailed as failure:
            say(f'\n{failure}\n\n  The game goes on with the old code.')
            self.show_in_game(short_error(str(failure)))
            return
        self.connection.sendall(patch.message())

    def show_in_game(self, text):
        self.connection.sendall(f'say {text}\n'.encode())

    def listen(self):
        for line in self.connection.makefile(errors='replace'):
            self.hear(line)

    def hear(self, line):
        """Prints a line from the game. The engine's own messages start with @gc."""
        if line.startswith('@gc code live'):
            say(f'  running, {time.time() - self.saved_at:.1f} s after you saved')
        elif line.startswith('@gc stopped'):
            say('  the game stopped: ' + line.removeprefix('@gc stopped').strip())
        elif line.startswith('@gc broke'):
            place = self.live.source_line(line.split()[2])
            say(f'  the game stopped: {place or line.strip()}')
            self.show_in_game(place)
        elif not line.startswith('@gc'):
            say('  ' + line.rstrip())


def write_settings(folder, game, keyboard, network=None, fast=False):
    """Writes the settings of a separate Dolphin profile, so the user's own settings stay as they are. `network` has the settings from gateway.py. With `fast`, Dolphin takes its shortcuts."""
    lines = ''.join(f'{name} = {value}\n' for name, value in (network or OWN_NETWORK).items())
    card = output(game) / 'card'
    card.mkdir(exist_ok=True)
    config = folder / 'Config'
    config.mkdir()
    (config / 'GCPadNew.ini').write_text(controllers(keyboard))
    (config / 'Dolphin.ini').write_text(DOLPHIN_SETTINGS.format(card=card, network=lines))
    (config / 'GFX.ini').write_text(PICTURE_SETTINGS)
    if not fast:
        make_accurate(config)


def controllers(keyboard):
    """Controller 1 is the one set up in Dolphin, and the keyboard is controller 2. Without one, or with --keyboard, the keyboard is controller 1."""
    own_settings = OWN_CONTROLLERS.read_text() if OWN_CONTROLLERS.exists() else ''
    own_controller = re.search(r'\[GCPad1\].*?(?=\[GCPad2\]|\Z)', own_settings, re.DOTALL)
    if keyboard or not own_controller:
        return KEYBOARD_AS_CONTROLLER.format(number=1)
    return own_controller[0] + '\n' + KEYBOARD_AS_CONTROLLER.format(number=2)


def start_dolphin(folder, elf, mac, port):
    """Starts the game with this Mac's address written into it, so that it can connect."""
    program = folder / 'game.elf'
    program.write_bytes(Elf(elf).with_args({'host': f'{mac}:{port}'}))
    command = [DOLPHIN, '-b', '-u', folder, '-e', program]
    return subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def say(text):
    """Prints at once, also when the output goes to a file or another program."""
    print(text, flush=True)
