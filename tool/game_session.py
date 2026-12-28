"""gcdev's sessions, with what the kit's games add: presses that last a number of frames, and a message when the game itself has stopped."""
import workspace  # noqa: F401, first because it tells Python where gcdev is

from gcdev import session

FRAMES_PER_SECOND = 60
FRAME_COUNTER = 'kit_frame'     # a variable in engine/video.c
STAND_IN_LABEL = 'rehearsal-machine'


class GameSession(session.Session):
    """What a flow can do with a game, on top of gcdev's own methods. A press lasts a number of the console's frames, not of the Mac's seconds, so a busy Mac never loses one."""
    stopped = None      # why the game stopped, once it has
    may_stop = False    # a flow sets this when it makes the game stop on purpose

    def __init__(self, *arguments, watch=(), **options):
        # The stand-in for a console gets the program as it goes over the network, and that has no names in it to watch.
        if options.get('label') != STAND_IN_LABEL:
            watch = list(dict.fromkeys([FRAME_COUNTER, *watch]))
        super().__init__(*arguments, watch=watch, **options)

    def frames_(self, count, timeout=30):
        """Lets the game show so many pictures. The underscore is there because gcdev has a `frames` of its own."""
        goal = self.value(FRAME_COUNTER) + count
        self.until(f'{count} frames', lambda: self.value(FRAME_COUNTER) >= goal, timeout)

    def play_for(self, seconds):
        """Seconds of the game's time. A slow Mac may take six times as long."""
        self.frames_(round(seconds * FRAMES_PER_SECOND), seconds * 6 + 20)

    def press(self, button, hold=5):
        self.hold(button)
        self.frames_(hold)
        self.release(button)
        self.frames_(5)

    def push(self, x, y, frames):
        """Holds the stick for so many frames. Down is positive, as on the screen."""
        self.stick(x, -y)
        self.frames_(frames)
        self.stick(0, 0)
        self.frames_(2)

    def until(self, what, test, timeout=15):
        """Waits as gcdev does, but gives up at once when the game has stopped."""
        def test_while_running():
            if self.stopped and not self.may_stop:
                raise session.FlowError(f'the game stopped: {self.stopped}')
            return test()
        return super().until(what, test_while_running, timeout)

    def line(self, text):
        """Looks at each line that the game prints."""
        if text.startswith('@gc stopped '):
            self.stopped = text.removeprefix('@gc stopped ').strip()
        if text.startswith('@gc broke '):
            self.stopped = 'broke in ' + self.places(text.split()[2:4])
        super().line(text)

    def places(self, addresses):
        """Where in the source code these addresses are."""
        lines = self.project.addr2line(self.elf.path, [int(address, 16) for address in addresses])
        return '; '.join(lines[:2])


class GameDolphin(GameSession, session.Dolphin):
    """A game in Dolphin."""


class GameConsole(GameSession, session.Console):
    """A game on a console, or in a Dolphin that stands in for one."""


def use_game_sessions():
    """Makes gcdev's own commands use the classes above. gcdev has no setting for this, but it looks these two names up each time it starts a session."""
    session.Dolphin = GameDolphin
    session.Console = GameConsole
