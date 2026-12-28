"""Plays a game in Dolphin's window, and sends every saved change to the game while it runs."""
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

from live import Live, PatchFailed, short_error
from workspace import ROOT, choose_game

from gcdev.elf import Elf
from gcdev.hw import my_ip

DOLPHIN = '/Applications/Dolphin.app/Contents/MacOS/Dolphin'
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

# SIDevice 6 is a normal controller. SerialPort1 12 is the network adapter that Dolphin plays itself. SlotA 8 is a memory card kept as a folder, and 255 is an empty slot.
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
SIDevice0 = 6
SIDevice1 = 6
SerialPort1 = 12
BBA_BUILTIN_DNS = 1.1.1.1
SlotA = 8
SlotB = 255
GCIFolderAPath = {card}
FallbackRegion = 1
[Display]
RenderToMain = False
'''


def play_command(arguments):
    say('Building. The first time takes longest.')
    live = Live(choose_game(arguments.game))
    # Being told to stop must also close Dolphin, so it becomes an exception that reaches `finally`.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    server = socket.create_server(('', 0))
    server.settimeout(SECONDS_TO_CALL_BACK)
    home = Path(tempfile.mkdtemp(prefix='kit', dir='/tmp'))
    write_settings(home, live.game, arguments.keyboard)
    dolphin = start_dolphin(home, live.elf, server.getsockname()[1])
    try:
        connection, _ = server.accept()
        RunningGame(live, connection).follow(dolphin)
    except (KeyboardInterrupt, BrokenPipeError):
        pass
    except TimeoutError:
        print('The game did not call back. Try once more.')
    finally:
        if dolphin.poll() is None:
            dolphin.terminate()
        dolphin.wait(10)
        shutil.rmtree(home, ignore_errors=True)


class RunningGame:
    """The connection with a game in its window. One thread prints what the game says, while the other looks for saved files."""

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
            f'Change something in games/{self.live.game}/src or assets, and save.\n'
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
        """The engine's own messages start with @gc. Everything else is what the game prints."""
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


def write_settings(home, game, keyboard):
    """Dolphin gets a settings folder of its own, so the player's settings stay as they are."""
    card = ROOT / 'out' / game / 'card'
    card.mkdir(exist_ok=True)
    config = home / 'Config'
    config.mkdir()
    (config / 'GCPadNew.ini').write_text(controllers(keyboard))
    (config / 'Dolphin.ini').write_text(DOLPHIN_SETTINGS.format(card=card))


def controllers(keyboard):
    """Controller 1 is the one the player set up in Dolphin, and the keyboard is controller 2. If they set up none, or ask for it, the keyboard is controller 1."""
    own_settings = OWN_CONTROLLERS.read_text() if OWN_CONTROLLERS.exists() else ''
    own_controller = re.search(r'\[GCPad1\].*?(?=\[GCPad2\]|\Z)', own_settings, re.DOTALL)
    if keyboard or not own_controller:
        return KEYBOARD_AS_CONTROLLER.format(number=1)
    return own_controller[0] + '\n' + KEYBOARD_AS_CONTROLLER.format(number=2)


def start_dolphin(home, elf, port):
    """Starts the game with our address written into it, so that it can call back."""
    program = home / 'game.elf'
    program.write_bytes(Elf(elf).with_args({'host': f'{my_ip(None)}:{port}'}))
    command = [DOLPHIN, '-b', '-u', home, '-e', program]
    return subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def say(text):
    """Prints at once, also when the output goes to a file or another program."""
    print(text, flush=True)
