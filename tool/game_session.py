"""gcdev's sessions, with what Porpoise's games add: presses that last a number of frames, and a message when the game itself has stopped."""
import dataclasses
import os

import workspace  # noqa: F401, first because it tells Python where gcdev is
from rust_names import readable

from gcdev import session
from gcdev.elf import Elf

FRAMES_PER_SECOND = 60
FRAME_COUNTER = 'porpoise_frame'     # a variable in crates/porpoise/engine/video.c
NORMAL_CONTROLLER = '6'     # among Dolphin's settings
STAND_IN_LABEL = 'rehearsal-machine'


@dataclasses.dataclass
class Screen:
    """What a player can read, and the name of the scene."""
    scene: str
    lines: list


class GameSession(session.Session):
    """What a flow can do with a game, on top of gcdev's own methods. A press lasts a number of the console's frames, not of the Mac's seconds, so a busy Mac never loses one."""
    stopped = None      # why the game stopped, once it has
    pauses = 0          # how often a game held still, when ARGS has `pause_after`
    limit = 150         # seconds of the Mac for a whole script, if it does not say so itself. A busy Mac is slow
    patience = 20       # seconds of the Mac until a game that should hold still does
    may_stop = False    # a flow sets this when it makes the game stop on purpose

    def __init__(self, *arguments, watch=(), args=None, **options):
        # The stand-in for a console gets the program as it goes over the network, and that has no names in it to watch.
        if options.get('label') != STAND_IN_LABEL:
            watch = list(dict.fromkeys([FRAME_COUNTER, *watch]))
        args = dict(args or {})
        if 'perf' not in args:
            args['see'] = 1     # the game tells which words are on the screen; that takes time, so not while it is measured
        super().__init__(*arguments, watch=watch, args=args, **options)
        self.screen = Screen('', [])
        self.next_screen = self.screen

    def wait_frames(self, count, timeout=30):
        """Lets the game show so many pictures. The underscore is there because gcdev has a `frames` of its own."""
        goal = self.value(FRAME_COUNTER) + count
        self.until(f'{count} frames', lambda: self.value(FRAME_COUNTER) >= goal, timeout)

    def wait_seconds(self, seconds):
        """Seconds of the game's time. A slow Mac may take six times as long."""
        self.wait_frames(round(seconds * FRAMES_PER_SECOND), seconds * 6 + 20)

    def press(self, button, hold=5):
        """Presses a button for so many frames, and lets go."""
        self.hold(button)
        self.wait_frames(hold)
        self.release(button)
        self.wait_frames(5)

    def push_stick(self, x, y, frames):
        """Holds the stick for so many frames. Down is positive, as on the screen."""
        self.stick(x, -y)
        self.wait_frames(frames)
        self.stick(0, 0)
        self.wait_frames(2)

    # ---- games that hold still: ARGS = {'pause_after': '90', 'seed': '1'} at the top of the flow ----

    def wait_paused(self, after=0, timeout=None):
        """Waits until the game holds still, and has done so more than `after` times."""
        self.until('the game to hold still', lambda: self.pauses > after, timeout or self.patience)

    def tap(self, *buttons):
        """Presses and lets go, and the game runs on until it holds again. The same taps always lead to the same picture."""
        for button in buttons:
            self.wait_paused()
            self.change_and_pause(lambda: self.hold(button))
            self.change_and_pause(lambda: self.release(button))

    def tilt_stick(self, x, y, which='MAIN'):
        """Pushes the stick for one stretch of the game. Down is positive, as on the screen. The C-stick is 'C'."""
        self.wait_paused()
        self.change_and_pause(lambda: self.stick(x, -y, which))
        self.change_and_pause(lambda: self.stick(0, 0, which))

    def pull_trigger(self, which):
        """Pulls a trigger, 'L' or 'R', for one stretch of the game."""
        self.wait_paused()
        self.change_and_pause(lambda: self.trigger(which, 1))
        self.change_and_pause(lambda: self.trigger(which, 0))

    def change_and_pause(self, change):
        before = self.pauses
        change()
        self.wait_paused(before)

    def match_screenshot(self, name):
        """Waits until the game holds, and compares the screen with its approved picture."""
        self.wait_paused()
        self.match(name)

    def see(self, words, timeout=5):
        """Waits until these words are on the screen."""
        self.wait_for_screen(f'"{words}" on the screen', lambda: self.shows(words), timeout)

    def dont_see(self, words, timeout=5):
        """Waits until these words are gone."""
        self.wait_for_screen(f'"{words}" to go away', lambda: not self.shows(words), timeout)

    def wait_scene(self, name, timeout=10):
        """Waits until this scene is on top: `gc.wait_scene('Won')`."""
        self.wait_for_screen(f'the scene {name}', lambda: self.screen.scene == name, timeout)

    def shows(self, words):
        return any(words in line for line in self.screen.lines)

    def wait_for_screen(self, what, test, timeout):
        self.wait_frames(2)  # what was on the screen before the last press does not count
        try:
            self.until(what, test, timeout)
        except session.FlowError as error:
            raise session.FlowError(f'{error}\nThis is on the screen, in the scene {self.screen.scene}:\n  ' + '\n  '.join(self.screen.lines)) from None

    def until(self, what, test, timeout=15):
        """Waits as gcdev does, but gives up at once when the game has stopped."""
        def test_while_running():
            if self.stopped and not self.may_stop:
                raise session.FlowError(f'the game stopped: {self.stopped}')
            return test()
        return super().until(what, test_while_running, timeout)

    def line(self, text):
        """Looks at each line that the game prints."""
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
        """The game sends its screen line by line, and says when it is complete."""
        kind, _, rest = text.partition(' ')
        if kind == 'scene':
            self.next_screen = Screen(rest, [])
        elif kind == 'words':
            self.next_screen.lines.append(rest)
        elif kind == 'end':
            self.screen = self.next_screen

    def places(self, addresses):
        """Where in the source code these addresses are."""
        lines = self.project.addr2line(self.elf.path, [int(address, 16) for address in addresses])
        return '; '.join(lines[:2])


class GameDolphin(GameSession, session.Dolphin):
    """A game in Dolphin. For more than one controller, a flow says which are in: `DOLPHIN = {'SIDevice1': '6'}` is the second one, and 6 a normal controller."""

    def start(self):
        """gcdev writes its settings and starts Dolphin in the same function. In between it writes the arguments into the program, so ours are added at that moment."""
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
        for controller in self.others.values():
            controller.plug_in()

    def player(self, number):
        """Another controller: `gc.player(2).press('A')`."""
        if number == 1:
            return self
        if number not in self.others:
            raise session.FlowError(f"controller {number} is not in. Put DOLPHIN = {{'SIDevice{number - 1}': '6'}} at the top of the flow")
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
    """Makes gcdev's own commands use the classes above, and names of Rust functions that people can read. gcdev has no setting for this, but it looks these up each time it starts a session."""
    session.Dolphin = GameDolphin
    session.Console = GameConsole

    function_at = Elf.function
    Elf.function = lambda elf, address: readable(function_at(elf, address))
