"""Checks that a visitor from the network cannot stop the launcher: opens the web panel from this Mac, goes on calling after it has closed, and looks whether other programs start and come back.

Luke found this with a phone. The network adapter wanted attention for the phone's calls, and the launcher does not know what a network adapter is, so it stood still with a black picture."""
import sys
import tempfile
import threading
import urllib.request
from pathlib import Path

import workspace  # noqa: F401, first because it tells Python where gcdev is
from check_samples import DiscDolphin
from gateway import gateway, port_for_visitors
from samples import LAUNCHER, disc_file, make_disc, samples
from workspace import home, output

from gcdev import media
from gcdev.hw import my_ip
from gcdev.project import Project

VISITED = 'web-panel'
AFTER_IT = ('number-puzzles', 'star-catcher')
SECONDS_TO_FIND_A_NETWORK = 30
BETWEEN_CALLS = .2
FEWEST_COLOURS = 1000       # the launcher has many, because of the picture of the chosen program, and a stopped one has one


class Phone(threading.Thread):
    """Calls the console again and again, whether somebody answers or not."""

    def __init__(self, port):
        super().__init__(daemon=True)
        self.page = f'http://{my_ip(None)}:{port}/'
        self.answers = 0
        self.gone = threading.Event()

    def run(self):
        while not self.gone.wait(BETWEEN_CALLS):
            try:
                urllib.request.urlopen(self.page, timeout=1.5).read()
                self.answers += 1
            except OSError:
                pass


def visit_all(dolphin, phone):
    names = samples()
    chosen = 0
    dolphin.wait(4)
    for name in (VISITED, *AFTER_IT):
        dolphin.step(name)
        for _ in range((names.index(name) - chosen) % len(names)):
            dolphin.press('D_DOWN')
        chosen = names.index(name)
        dolphin.wait(.5)
        dolphin.press('A')
        dolphin.wait(4)
        if name == VISITED:
            phone.start()
            dolphin.until('an answer from the web panel', lambda: phone.answers > 2, SECONDS_TO_FIND_A_NETWORK)
        dolphin.shot(name)
        dolphin.hold('START')
        dolphin.hold('Z')
        dolphin.wait(1.5)
        dolphin.release('START')
        dolphin.release('Z')
        dolphin.wait(3)
        dolphin.shot(f'back from {name}')
        picture = dolphin.dir / dolphin.shots[-1]['file']
        dolphin.expect(media.colors(picture) > FEWEST_COLOURS, f'the launcher after {name}')


def main():
    if '--same-disc' not in sys.argv:
        make_disc()
    port = port_for_visitors(VISITED)
    phone = Phone(port)
    elf = output(LAUNCHER) / f'{LAUNCHER}-release.elf'
    with tempfile.TemporaryDirectory(prefix='porpoise', dir='/tmp') as folder, gateway(Path(folder), port) as (settings, mac):
        assert mac, 'close what uses the port, such as another samples disc'
        dolphin = DiscDolphin(Project(home(LAUNCHER)), elf, label='visitors', video=False)
        dolphin.settings = dolphin.settings | settings
        dolphin.program = disc_file()
        report = dolphin.run(lambda dolphin: visit_all(dolphin, phone))
        phone.gone.set()
    print('PASS' if report['pass'] else 'FAIL', report['error'] or '', report['folder'])
    sys.exit(not report['pass'])


if __name__ == '__main__':
    main()
