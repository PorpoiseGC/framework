"""Adds functions for Porpoise's games to gcdev's sessions: presses that last a number of frames, waiting for text and scenes, and a message when the game has crashed."""
import dataclasses
import os

import workspace  # noqa: F401, first because it tells Python where gcdev is
from accuracy import make_accurate
from rust_names import readable

from gcdev import session
from gcdev.elf import Elf

FRAMES_PER_SECOND = 60
FRAME_COUNTER = 'porpoise_frame'     # a variable in crates/porpoise/engine/video.c
NORMAL_CONTROLLER = '6'     # among Dolphin's settings
STAND_IN_LABEL = 'rehearsal-machine'


@dataclasses.dataclass
class Screen:
    """The text on the screen, and the name of the scene."""
    scene: str
    lines: list


class GameSession(session.Session):
    """The functions of a script, in addition to gcdev's own. A press lasts a number of the console's frames, not of the Mac's seconds, so a busy Mac never loses one."""
    stopped = None      # why the game stopped, once it has
    pauses = 0          # how many times the game paused, when ARGS has `pause_after`
    limit = 150         # seconds of the Mac for a whole script without a LIMIT. A busy Mac is slow
    patience = 20       # seconds of the Mac to wait until a game with `pause_after` pauses
    may_stop = False    # a script sets this when it makes the game crash on purpose

    def __init__(self, *arguments, watch=(), args=None, **options):
        # A program that goes over the network, as to a real console, has no symbols to watch.
        if options.get('label') != STAND_IN_LABEL:
            watch = list(dict.fromkeys([FRAME_COUNTER, *watch]))
        args = dict(args or {})
        if 'perf' not in args:
            args['see'] = 1     # the game sends the text on the screen. That takes time, so not while it is measured
        super().__init__(*arguments, watch=watch, args=args, **options)
        self.screen = Screen('', [])
        self.next_screen = self.screen

    def wait_frames(self, count, timeout=30):
        """Waits until the game has shown `count` more frames. Fails after `timeout` seconds of the Mac."""
        goal = self.value(FRAME_COUNTER) + count
        self.until(f'{count} frames', lambda: self.value(FRAME_COUNTER) >= goal, timeout)

    def wait_seconds(self, seconds):
        """Waits for this many seconds of the game, which can take longer on a slow Mac. To wait for something on the screen, use `see` or `wait_scene`."""
        self.wait_frames(round(seconds * FRAMES_PER_SECOND), seconds * 6 + 20)

    def press(self, button, hold=5):
        """Presses a button for `hold` frames, and releases it.

        The buttons are `A`, `B`, `X`, `Y`, `Z`, `L`, `R`, `START`, `D_UP`, `D_DOWN`, `D_LEFT` and `D_RIGHT`."""
        self.hold(button)
        self.wait_frames(hold)
        self.release(button)
        self.wait_frames(5)

    def push_stick(self, x, y, frames):
        """Holds the control stick for a number of frames, and lets it go.

        `x` and `y` go from -1 to 1. Right and down are positive, as on the screen."""
        self.stick(x, -y)
        self.wait_frames(frames)
        self.stick(0, 0)
        self.wait_frames(2)

    # ---- for scripts with ARGS = {'pause_after': '90', 'seed': '1'} ----

    def wait_paused(self, after=0, timeout=None):
        """Waits until the game has paused more than `after` times. Needs `pause_after` in `ARGS`."""
        self.until('the game to pause', lambda: self.pauses > after, timeout or self.patience)

    def tap(self, *buttons):
        """Presses and releases one or more buttons, one after the other. After each, it waits until the game pauses again.

        Needs `pause_after` in `ARGS`. The same taps then lead to the same screenshot in every run."""
        for button in buttons:
            self.wait_paused()
            self.change_and_pause(lambda: self.hold(button))
            self.change_and_pause(lambda: self.release(button))

    def tilt_stick(self, x, y, which='MAIN'):
        """Holds a stick until the game pauses, and lets it go.

        `x` and `y` go from -1 to 1. Right and down are positive. For the C-stick, write `which='C'`. Needs `pause_after` in `ARGS`."""
        self.wait_paused()
        self.change_and_pause(lambda: self.stick(x, -y, which))
        self.change_and_pause(lambda: self.stick(0, 0, which))

    def pull_trigger(self, which):
        """Holds the trigger `'L'` or `'R'` until the game pauses, and lets it go. Needs `pause_after` in `ARGS`."""
        self.wait_paused()
        self.change_and_pause(lambda: self.trigger(which, 1))
        self.change_and_pause(lambda: self.trigger(which, 0))

    def change_and_pause(self, change):
        before = self.pauses
        change()
        self.wait_paused(before)

    def match_screenshot(self, name):
        """Waits until the game pauses, and compares the screen with the approved screenshot of this name.

        Fails if there is none yet. Accept the new one with `porpoise approve`. Needs `pause_after` in `ARGS`."""
        self.wait_paused()
        self.match(name)

    def see(self, words, timeout=5):
        """Waits until a text on the screen contains `words`. Fails after `timeout` seconds."""
        self.wait_for_screen(f'"{words}" on the screen', lambda: self.shows(words), timeout)

    def dont_see(self, words, timeout=5):
        """Waits until no text on the screen contains `words`. Fails after `timeout` seconds."""
        self.wait_for_screen(f'"{words}" to go away', lambda: not self.shows(words), timeout)

    def wait_scene(self, name, timeout=10):
        """Waits until the scene with this name is on top: `gc.wait_scene('Won')`. Fails after `timeout` seconds."""
        self.wait_for_screen(f'the scene {name}', lambda: self.screen.scene == name, timeout)

    def shows(self, words):
        return any(words in line for line in self.screen.lines)

    def wait_for_screen(self, what, test, timeout):
        self.wait_frames(2)  # skips what was on the screen before the last press
        try:
            self.until(what, test, timeout)
        except session.FlowError as error:
            raise session.FlowError(f'{error}\nThis is on the screen, in the scene {self.screen.scene}:\n  ' + '\n  '.join(self.screen.lines)) from None

    def until(self, what, test, timeout=15):
        """Waits until `test` returns something true. Fails at once when the game has crashed."""
        def test_while_running():
            if self.stopped and not self.may_stop:
                raise session.FlowError(f'the game stopped: {self.stopped}')
            return test()
        return super().until(what, test_while_running, timeout)

    def line(self, text):
        """Reads each line that the game prints."""
        if text.startswith('@see '):
            self.hear_screen(text.removeprefix('@see '))
            return
        if text.startswith('@paused '):
            self.pauses = int(text.removeprefix('@paused '))
        if text.startswith('@gc stopped '):
            self.stopped = text.removeprefix('@gc stopped ').strip()
        if text.startswith('@gc broke '):
            self.stopped = 'broke in ' + self.places(text.split()[2:4])
        super().line(text)

    def hear_screen(self, text):
        """Collects the text of the screen, which the game sends line by line."""
        kind, _, rest = text.partition(' ')
        if kind == 'scene':
            self.next_screen = Screen(rest, [])
        elif kind == 'words':
            self.next_screen.lines.append(rest)
        elif kind == 'end':
            self.screen = self.next_screen

    def places(self, addresses):
        """Returns the places in the source code for two addresses."""
        lines = self.project.addr2line(self.elf.path, [int(address, 16) for address in addresses])
        return '; '.join(lines[:2])


class GameDolphin(GameSession, session.Dolphin):
    """A game in Dolphin. A script plugs in more controllers with a setting: `DOLPHIN = {'SIDevice1': '6'}` is the second one, and 6 is a normal controller."""

    def start(self):
        """Starts Dolphin. gcdev writes its settings and starts Dolphin in one function. Between the two it writes the arguments into the program, so Porpoise changes the settings at that moment."""
        self.others = {
            number: Controller(self, number) for number in (2, 3, 4)
            if str(self.settings.get(f'SIDevice{number - 1}')) == NORMAL_CONTROLLER
        }
        write_arguments = self.elf.with_args

        def ours_first(arguments):
            self.before_dolphin_starts()
            return write_arguments(arguments)

        self.elf.with_args = ours_first
        super().start()

    def before_dolphin_starts(self):
        make_accurate(self.tmp / 'Config', chosen=self.settings)
        for controller in self.others.values():
            controller.plug_in()

    def player(self, number):
        """Returns another controller: `gc.player(2).press('A')`."""
        if number == 1:
            return self
        if number not in self.others:
            raise session.FlowError(f"controller {number} is not plugged in. Put this at the top of the script: DOLPHIN = {{'SIDevice{number - 1}': '6'}}")
        return self.others[number]

    def stop(self):
        super().stop()
        for controller in self.others.values():
            controller.close()


class Controller:
    """The controller of player 2, 3 or 4 in Dolphin."""

    def __init__(self, game, number):
        self.game = game
        self.number = number
        self.pipe = None

    def plug_in(self):
        folder = self.game.tmp
        path = folder / f'Pipes/pad{self.number}'
        os.mkfifo(path)
        self.pipe = os.open(path, os.O_RDWR | os.O_NONBLOCK)
        settings = folder / 'Config/GCPadNew.ini'
        first = settings.read_text().split('[GCPad2]')[0]
        with settings.open('a') as file:
            file.write(first.replace('[GCPad1]', f'[GCPad{self.number}]').replace('Pipe/0/pad', f'Pipe/0/pad{self.number}'))

    def send(self, line):
        os.write(self.pipe, (line + '\n').encode())

    def hold(self, button):
        self.send(f'PRESS {button}')

    def release(self, button):
        self.send(f'RELEASE {button}')

    def press(self, button, hold=5):
        self.hold(button)
        self.game.wait_frames(hold)
        self.release(button)
        self.game.wait_frames(5)

    def stick(self, x, y, which='MAIN'):
        """Up is positive here, as in gcdev."""
        self.send(f'SET {which} {(x + 1) / 2} {(y + 1) / 2}')

    def trigger(self, which, amount):
        self.send(f'SET {which} {amount}')

    def close(self):
        if self.pipe is not None:
            os.close(self.pipe)


class GameConsole(GameSession, session.Console):
    """A game on a console, or in a Dolphin that stands in for one."""


def use_game_sessions():
    """Makes gcdev's own commands use these classes, and show readable names of Rust functions. gcdev has no setting for this, but it looks the classes up each time it starts a session."""
    session.Dolphin = GameDolphin
    session.Console = GameConsole

    function_at = Elf.function
    Elf.function = lambda elf, address: readable(function_at(elf, address))
