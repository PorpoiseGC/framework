"""Checks in Dolphin what a real console does to a game: slow frames, the Reset button, an open disc lid, a program that ends, a model with many faces, and drawing with the chip itself.

The program checks/console-check does one of these at a time and logs what it sees. Name a check to run only that one: `python3 tool/check_console.py rumble`."""
import argparse
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from operator import mul
from pathlib import Path

import chip_program
from builder import build
from film import change
from game_session import GameDolphin
from disc import Disc
from sd_card import MEGABYTES, Card
from workspace import ROOT, home, output, use_project

from gcdev import pack
from gcdev.elf import ARGS_MARK, Elf
from gcdev.project import Project

GAME = 'console-check'
SLOW = 25               # milliseconds for each frame, so the TV shows two in that time
VERY_SLOW = 200
PRESSES = 8
BACK_BUTTONS_LIMIT = 8  # seconds of the Mac. A program that has START and Z ends after about three
FROZEN_LIMIT = 40       # seconds of the Mac for three seconds of holding, two of waiting, and a save
SLOWER_THAN_A_PRESS = 1500   # Dolphin holds Reset down for half a second
ROOM_FOR_SETTINGS = 128 # bytes. The path of the program follows them
PATH_FOLLOWS = 0x5F617267   # "_arg", which a loader writes before the address of the path
DOLPHINS_AT_ONCE = 6    # without --jobs
QUIET_CROWD = 1200    # of 32768. Echoes, and the tones that keep the chip busy, stay below this peak
QUIET = 40              # of 32768
SMOOTH = 700            # of 32768. A tone of the check `edges` never changes by more between two samples, and a click does
LIMIT = 27000           # of 32768. The limiter lets nothing louder through
SETTLED = .3            # seconds
NUMBERS = ['check_updates', 'check_real_presses', 'check_presses', 'check_files', 'check_bytes', 'check_save', 'check_kept', 'check_later', 'check_frozen', 'check_reset_presses']


TUNE_SECONDS = 5        # longer than the ring of a track, so the ring is filled more than once


class Listening(GameDolphin):
    """Records the sound."""

    def before_dolphin_starts(self):
        super().before_dolphin_starts()
        change(self.tmp / 'Config/Dolphin.ini', '[DSP]\n', '[DSP]\nDumpAudio = True\nDumpAudioSilent = True\n')

    def recording(self):
        """Returns the bytes of the WAV file, and its samples a second."""
        file = max((self.tmp / 'Dump/Audio').glob('*_dspdump*.wav'), key=lambda file: file.stat().st_size)
        data = file.read_bytes()
        return data, struct.unpack_from('<I', data, 24)[0]

    def heard(self):
        """Returns each sound between two silences: its seconds, its peak on the left and on the right, and whether the two sides have opposite phases. The peaks of a long sound are those after its first 0.3 seconds, when the limiter and a low-pass have settled."""
        data, rate = self.recording()
        step = rate // 50
        sounds, was_silent = [], True
        for at in range(44, len(data) - step * 4, step * 4):
            samples = struct.unpack_from(f'<{step * 2}h', data, at)
            peaks = max(map(abs, samples[::2])), max(map(abs, samples[1::2]))
            is_silent = max(peaks) < QUIET
            if not is_silent and was_silent:
                sounds.append([0, 0, 0, 0])
            if not is_silent:
                if SETTLED <= sounds[-1][0] < SETTLED + step / rate:
                    sounds[-1][1:3] = 0, 0
                sounds[-1] = [sounds[-1][0] + step / rate, max(sounds[-1][1], peaks[0]), max(sounds[-1][2], peaks[1]), sounds[-1][3] + sum(map(mul, samples[::2], samples[1::2]))]
            was_silent = is_silent
        return [[seconds, left, right, together < 0] for seconds, left, right, together in sounds]


def pieces(samples, gap):
    """Splits samples at each silence that is longer than `gap`."""
    found, quiet = [], gap + 1
    for i, sample in enumerate(samples):
        if abs(sample) < QUIET:
            quiet += 1
            continue
        if quiet > gap:
            found.append([i, i])
        found[-1][1] = i + 1
        quiet = 0
    return [samples[start:end] for start, end in found]


def tune():
    """Returns a track with a triangle wave that goes up to 7168. Each sample is predicted from the one before it, so a mistake with the predictors changes the wave."""
    packs = TUNE_SECONDS * 32000 // 14
    predictors = struct.pack('>16h', 0, 0, 2048, 0, *[0] * 12)
    pack = bytes([0x18, 0x44, 0x44, 0x44, 0x4C, 0xCC, 0xCC, 0xCC])   # the second predictor, 7 steps up and 7 down
    return (b'TRK1' + struct.pack('>3I', packs * 16, 0, 32000) + predictors * 2).ljust(96, b'\0') + pack * 2 * packs


def place_in_dol(program, address):
    """Returns where the byte with this address is in the file. A .dol has 18 sections at most."""
    for start, first, size in zip(*(struct.unpack_from('>18I', program, at) for at in (0, 0x48, 0x90)), strict=True):
        if first <= address < first + size:
            return start + address - first
    raise SystemExit(f'the program has nothing at {address:#x}')


class ConsoleCheck:
    def __init__(self):
        self.elf, _ = build(GAME)
        self.banner = self.make_banner()
        self.cards = {}
        self.tune = output(GAME) / 'tune.img'
        card = Card(MEGABYTES)
        card.save(self.tune, card.folder({'tune.track': tune()}, is_root=True))

    def all(self):
        """Returns the name of each check, its function, the milliseconds that a frame takes, and whether it starts from a disc."""
        return [
            ('speed', self.speed, 0, False),
            ('speed, slow', self.speed, SLOW, False),
            ('rumble', self.rumble, 0, False),
            ('rumble, slow', self.rumble, SLOW, False),
            ('repeat', self.repeat, 0, False),
            ('repeat, slow', self.repeat, SLOW, False),
            ('presses', self.presses, VERY_SLOW, False),
            ('reset', self.reset, 0, False),
            ('own_reset', self.own_reset, 0, False),
            ('own_reset, slow', self.own_reset, SLOWER_THAN_A_PRESS, False),
            ('frozen', self.frozen, 0, False),
            ('frozen_save', self.frozen_save, 0, False),
            ('launcher', self.launcher, 0, True),
            ('plain_launcher', self.plain_launcher, 0, True),
            ('quit', self.quit, 0, False),
            ('model', self.model, 0, False),
            ('chip', self.chip, 0, False),
            ('chip_overlap', self.chip, 0, False),
            ('speed_overlap', self.speed, 0, False),
            ('fast', self.fast, 0, False),
            ('looks', self.looks, 0, False),
            ('pixels', self.pixels, 0, False),
            ('mixed', self.mixed, 0, False),
            ('log', self.no_slow_frames, 0, False),
            ('log, slow', self.slow_frames, SLOW, False),
            ('failed_work', self.failed_work, 0, False),
            ('sound', self.sound, 0, False),
            ('recovery', self.recovery, 0, False),
            ('once, stuck', self.stuck, 0, False),
            ('music', self.music, 0, False),
            ('mailbox', self.mailbox, 0, False),
            ('once', self.once, 0, False),
            ('stall', self.stall, 0, False),
            ('edges', self.edges, 0, False),
            ('beside', self.beside, 0, False),
            ('beside, image', self.beside_image, 0, False),
            ('lid', self.lid, 0, True),
            ('lid closes', self.lid_closes, 0, True),
        ]

    def run(self, check):
        """Runs one check, with a memory card of its own."""
        name, flow, slow, from_disc = check
        what = re.match(r'\w+', name)[0]
        label = re.sub(r'\W+', '-', name)
        card = Path(tempfile.mkdtemp(prefix='card', dir='/tmp'))
        self.cards[label] = card
        try:
            report = self.start(label, what, flow, slow, from_disc, card)
            if flow == self.frozen_save and report['pass']:
                report = self.start(f'{label}-again', 'load', self.has_both_saves, 0, False, card)
        finally:
            shutil.rmtree(card)
        return name, report['pass'], report['error'] or ''

    def start(self, label, what, flow, slow, from_disc, card):
        """Starts the program once, and runs `flow` with it."""
        settings = {'SlotA': '8', 'GCIFolderAPath': card, 'GCIFolderAPathOverride': card, 'AutoDiscChange': 'True'}
        kind = GameDolphin
        if flow in (self.sound, self.edges, self.recovery, self.stall, self.once, self.stuck, self.music, self.mailbox):
            kind = Listening
        watch = NUMBERS
        if flow == self.once:
            watch = [*watch, 'list', 'list+4', 'list+12']
        elif flow in (self.stuck, self.music, self.mailbox):
            watch = [*watch, 'unfinished_voice', 'reloads', 'unfinished']
        dolphin = kind(
            Project(home(GAME)), self.elf, label=label, args={'what': what, 'slow': slow}, watch=watch, video=False, quiet=True,
            settings=settings, sd=self.tune if kind is Listening else None,
        )
        dolphin.approved = home(GAME) / 'approved'
        if flow in (self.beside, self.beside_image):
            name = 'check.iso' if flow == self.beside_image else 'check.dol'
            dolphin.sd = self.card_with_folder(label, name)
            dolphin.program = self.started_from(f'sd:/games/{name}', 'what=beside', label)
        if flow in (self.stuck, self.music):
            self.stuck_program(card, dolphin.elf, flow == self.music)
        if from_disc:
            dolphin.program = self.disc(label, f'what={what}', twice=flow == self.lid_closes)
        return dolphin.run(flow)

    # ---- the checks ----

    def speed(self, gc):
        """Checks that a slow game has the same number of updates in a second."""
        took = int(gc.wait_log(r'300 updates took (\d+) ms', 30)[1])
        gc.expect(4750 <= took <= 5250, f'300 updates took {took} ms, and 5000 were right')

    def failed_work(self, gc):
        """Checks that the game reports a panic of work in the background."""
        gc.may_stop = True
        gc.until('the reason', lambda: gc.stopped, 15)
        gc.expect('no result' in gc.stopped and 'lib.rs' in gc.stopped, f'it said {gc.stopped}')

    def rumble(self, gc):
        ran = int(gc.wait_log(r'motor ran (\d+) updates', 20)[1])
        gc.expect(56 <= ran <= 64, f'asked for 60 updates of rumble, and the motor ran {ran}')

    def repeat(self, gc):
        """The first step comes at once, the second after 23 updates, and then one every 7."""
        gc.wait_frames(30)
        gc.stick(1, 0)
        steps = [int(gc.wait_log(r'menu step at (\d+)', 20)[1]) for _ in range(5)]
        waits = [later - earlier for earlier, later in zip(steps, steps[1:])]
        gc.expect(all(abs(wait - right) <= 2 for wait, right in zip(waits, (23, 7, 7, 7))), f'a held stick stepped after {waits} updates, not after 23, 7, 7 and 7')

    def presses(self, gc):
        """Each press is shorter than a frame. The program also reads the controller's register all the time, which counts the presses that arrived."""
        gc.wait_log('check begins')
        gc.wait(1)
        for number in range(PRESSES):
            gc.press('A', .05)
            gc.wait(.3 + .02 * number)
        gc.wait(1)
        real, seen = gc.value('check_real_presses'), gc.value('check_presses')
        gc.expect(real >= PRESSES - 1, f'only {real} of {PRESSES} presses reached the console, so this says nothing')
        gc.expect(seen == real, f'the game saw {seen} of {real} short presses')

    def press_reset(self, gc):
        """Dolphin presses the Reset button when B, X and START are held for three seconds. The program measures its times from the moment when the button is down."""
        for button in ('B', 'X', 'START'):
            gc.hold(button)

    def reset(self, gc):
        gc.wait_log('check begins')
        self.press_reset(gc)
        self.wait_for_the_end(gc, 'Reset')

    def own_reset(self, gc):
        """The scene has a `reset` that does not end the program. It must run once for each press, also when one frame takes longer than the press, and nothing may end the program later."""
        gc.wait_log('check begins')
        for number in (1, 2):
            self.press_reset(gc)
            gc.wait_value('check_reset_presses', number, timeout=60)
            for button in ('B', 'X', 'START'):  # at once, because Dolphin presses Reset again after three more seconds
                gc.release(button)
            gc.wait_log(f'the scene hears of Reset {number}', 60)
            gc.wait_log('still runs 5 seconds after Reset', 60)
        heard = len(re.findall(r'^the scene hears of Reset', gc.text, re.M))
        gc.expect(heard == gc.value('check_reset_presses') == 2, f'the scene heard {heard} times of {gc.value("check_reset_presses")} presses, and 2 were right')

    def frozen(self, gc):
        """The game is in an endless loop. Porpoise must end it two seconds after the press. Dolphin has code where homebrew loaders leave theirs, so this end is also a return to a loader."""
        self.freeze(gc)
        waited = self.wait_for_the_end(gc, 'Reset in an endless loop', FROZEN_LIMIT)
        gc.expect(1900 <= waited <= 2500, f'the frozen program ended {waited} ms after Reset, and 2000 were right')

    def frozen_save(self, gc):
        """The game freezes while one save is being written and another one waits. Both must reach the card, and `has_both_saves` looks for them."""
        self.freeze(gc)
        self.wait_for_the_end(gc, 'Reset during a save', FROZEN_LIMIT)

    def has_both_saves(self, gc):
        gc.wait_log('check begins')
        for name, value in (('check_kept', 1), ('check_later', 2)):
            gc.wait_value(name, value, timeout=20)  # Dolphin sends the values later than the log

    def launcher(self, gc):
        """A launcher on a disc starts a program that freezes. START and Z must lead back to the launcher, and must not count there while they are still down."""
        gc.wait_log('check freezes', 60)
        gc.hold('START')
        gc.hold('Z')
        gc.wait_log('back from frozen.dol', FROZEN_LIMIT)
        gc.wait_log('still runs after 300 updates', FROZEN_LIMIT)

    def plain_launcher(self, gc):
        """A launcher that does not ask for START and Z. They must do nothing in the program that it starts, and Reset must still lead back."""
        gc.wait_log('check freezes', 60)
        gc.hold('START')
        gc.hold('Z')
        time.sleep(BACK_BUTTONS_LIMIT)
        gc.pump()
        gc.expect('back from' not in gc.text and 'did not answer' not in gc.text, 'START and Z did nothing')
        gc.release('START')
        gc.release('Z')
        self.press_reset(gc)
        gc.wait_log('back from frozen.dol', FROZEN_LIMIT)

    def freeze(self, gc):
        gc.wait_value('check_frozen', 1, timeout=60)
        self.press_reset(gc)

    def quit(self, gc):
        """The program saves and ends in the same update. The save must be on the card, which is a folder on the Mac."""
        gc.wait_log('check begins')
        self.wait_for_the_end(gc, 'quit()')
        files = [file.name for file in self.cards[gc.label].rglob('*.gci')]
        gc.expect(files, 'the save reached the memory card before the program ended')

    def wait_for_the_end(self, gc, reason, limit=8):
        """Waits until Dolphin closes, and returns the milliseconds from Reset to the end. Dolphin closes when a program ends that no launcher started, and also after a crash. So the program logs that it ended in good order."""
        end = time.time() + limit
        while gc.alive() and time.time() < end:
            time.sleep(.05)
        gc.expect(not gc.alive(), f'the program ended after {reason}')
        gc.pump()
        ended = re.search(r'check ends, (\d+) ms after Reset', gc.text)
        gc.expect(ended, f'after {reason} the program must end normally. It crashed, or did not log its end')
        return int(ended[1])

    def model(self, gc):
        """Compares screenshots of a model with many faces. Porpoise cuts it into pieces and leaves out those that face away. A piece that is missing by mistake leaves a hole."""
        gc.wait_log('check begins')
        gc.match('model from the front')
        gc.press('A')
        gc.match('model from behind')

    def chip(self, gc):
        """Compares a screenshot of what `porpoise::gx` draws. The two checks have the same one, because a frame must look the same when it overlaps with the next update."""
        gc.wait_value('check_updates', lambda updates: updates > 60, timeout=20)
        gc.match('drawn with the chip')

    def fast(self, gc):
        """The program compares the fast functions for drawing with the exact ones."""
        gc.wait_log('check begins')
        gc.expect('fast: 0 points, 0 matrices, 0 directions, 0 poses wrong' in gc.text, 'the fast functions are right')

    def looks(self, gc):
        """Compares a screenshot of models whose colors the chip mixes in different ways."""
        gc.wait_log('check begins')
        gc.match('models in every look')

    def mixed(self, gc):
        """Compares a screenshot of `porpoise::gx` mixed with a frame that `antialias` shows again. It does that after sixteen frames."""
        gc.wait_value('check_updates', lambda updates: updates > 60, timeout=20)
        gc.match('chip drawing around a still scene')

    def pixels(self, gc):
        gc.wait_log('a full screen has 307200 pixels')

    def no_slow_frames(self, gc):
        gc.wait_log(r'60 frames in a second, missed 0', timeout=20)
        gc.expect('SLOW' not in gc.text, 'no line about slow frames')

    def slow_frames(self, gc):
        """Each frame takes 25 ms, so the TV shows it twice."""
        gc.wait_log(r'SLOW \d+ s: 30 frames, missed 30, longest 33\.3 ms .*; update \d+', timeout=20)

    def sound(self, gc):
        """Measures what the sound chip plays, one sound after the other. A track that repeats old music at its end is too long."""
        words = gc.wait_log(r'sound ends, (.*)', 60)[1]
        gc.expect(words == 'late 0, gaps 0, None', words)
        load, count = re.match(r'busiest ([\d.]+) with (\d+)', gc.wait_log(r'(busiest .*)', 5)[1]).groups()
        print('  ', gc.label, f'{count} sounds with every effect keep the chip {float(load):.0%} busy')
        gc.expect(.75 < float(load) < .9 and int(count) > 35, f'the chip was {load} busy with {count} sounds, but it should be between 0.75 and 0.9 with more than 35')
        gc.wait_log('the echo is over', 40)
        everything = gc.heard()
        heard = [sound for sound in everything if max(sound[1:3]) > QUIET_CROWD]
        right = [
            (.02, 1600, 1600, False), (1, 4000, 2000, False), (TUNE_SECONDS, 3584, 3584, False), (.5, 4935, 2768, True), (.5, 3000, 3000, False),
            (.5, 27000, 27000, False),      # the limiter
            (.5, 2624, 1312, False),        # the low-pass
            (.02, 4000, 2000, False),       # what is echoed
        ]
        gc.expect(len(heard) == len(right), f'{len(right)} sounds were right, and {heard} were heard')
        for (seconds, *peaks, is_turned), (right_seconds, *right_peaks, turned_right) in zip(heard, right, strict=True):
            gc.expect(abs(seconds - right_seconds) < .06, f'a sound took {seconds:.2f} s, and {right_seconds} were right')
            gc.expect(all(abs(peak - level) < level * .1 for peak, level in zip(peaks, right_peaks)), f'a sound was as loud as {peaks}, and {right_peaks} were right')
            gc.expect(is_turned == turned_right, 'only a sound from behind may have opposite phases on the two sides')
        echo = sum(seconds for seconds, *_ in everything[everything.index(heard[-1]) + 1:])
        gc.expect(echo > .3, f'the echo took {echo:.2f} s')
        gc.wait_log('plays after the stop: false', 15)
        gc.wait_log('late on purpose true', 15)
        paused = [sound for sound in gc.heard() if max(sound[1:3]) > QUIET_CROWD][len(right):]
        lengths = [seconds for seconds, *_ in paused]
        halves = [.5, .5, .5, .26, .68]     # seconds: a sound before and after its pause, one that is stopped, and one before and after a late block
        gc.expect(len(lengths) == 5 and all(abs(seconds - right) < .06 for seconds, right in zip(lengths, halves, strict=True)), f'the paused, the stopped and the late sound took {lengths} seconds, and {halves} were right')
        cuts = self.cuts(gc)
        gc.expect(cuts == 1, f'{cuts} sounds ended with a click, and only the last one may, because the recording ends there')

    def stuck_program(self, folder, elf, music):
        """Make only the test copy of the mixer stop at a one-shot end or the first pack of music."""
        source = (chip_program.ENGINE / 'chip/mixer.dsp.s').read_text()
        if music:
            # The test runs no other tasks. Use the space for handing over the chip to check the ring position.
            start = source.index('hand_over:')
            broken = source[:start].replace('mix_voice:\n\tlr\t$acc0.m,@V_FORMAT', 'mix_voice:\n jmp probe\nback:')
            broken += """hand_over:
probe:
 clr $acc0
 clr $acc1
 lr $acc0.m,@V_NOWL
 lr $acc1.m,@V_PLACES+1
 cmp
 jeq probe
 lr $acc0.m,@V_FORMAT
 jmp back
"""
        else:
            broken = re.sub(r'(?m)^stops:\n\s*lri[^\n]*', 'stops:\n\tjmp stops', source)
        assert broken != source
        (folder / 'stuck.s').write_text(broken)
        subprocess.run(['docker', 'run', '--rm', '-v', f'{folder}:/chip', chip_program.IMAGE,
                        chip_program.ASSEMBLER, '-c', '/chip/stuck.s', '-o', '/chip/stuck.bin'], check=True)
        code = (folder / 'stuck.bin').read_bytes()
        original = elf.read(elf.address('chip_program'), len(code))
        assert 0 < sum(a != b for a, b in zip(code, original, strict=True)) <= (32 if music else 4)
        assert elf.bytes.count(original) == 1
        elf.bytes = elf.bytes.replace(original, code)

    def music(self, gc):
        gc.wait_log('after music gaps 1', 30)
        gc.expect(gc.value('reloads') == 1 and gc.value('unfinished_voice') >= 60, 'skip the stalled pack once')
        gc.expect(any(t > 3 and min(left, right) > QUIET_CROWD for t, left, right, _ in gc.heard()), 'both sides of the track resume')

    def mailbox(self, gc):
        gc.wait_log('after halt', 30)
        gc.expect(gc.value('reloads') == 1, 'restart after an unread command')
        gc.expect(any(abs(t - .5) < .06 for t, *_ in gc.heard()), 'a fresh tone after the halt')

    def stuck(self, gc):
        """A sound that wedged the chip must not wedge the next block too."""
        gc.wait_log('next voice finished', 30)
        gc.expect(gc.value('reloads') == gc.value('unfinished') == 1, 'one reload for one unfinished block')
        gc.expect(0 <= gc.value('unfinished_voice') < 60, 'the report names the unfinished voice')
        tones = [t for t, left, right, _ in gc.heard() if min(left, right) > QUIET_CROWD]
        gc.expect(len(tones) == 2 and abs(tones[1] - .5) < .06, f'the next tone must play after a stuck voice, heard {tones}')

    def once(self, gc):
        """At the last sample, the reader returns to the start address and stops there until another voice starts."""
        gc.wait_log('one shot finished true', 30)
        gc.wait_value('list', 1, timeout=5)  # Record.repeats and Record.ended
        start, now = gc.value('list+4'), gc.value('list+12')
        gc.expect(start > 0 and start == now, f'the reader moved from {start} to {now} after the last sample')
        gc.wait_log('next voice finished', 20)
        tones = [seconds for seconds, left, right, _ in gc.heard() if min(left, right) > QUIET_CROWD]
        gc.expect(len(tones) == 2 and abs(tones[0] - .305) < .04 and abs(tones[1] - .5) < .06, f'expected a short clip and a tone, heard {tones}')

    def stall(self, gc):
        """Hear a fresh tone after each stall with empty mailboxes."""
        reloads = gc.wait_log(r'mixer reloads (.*)', 40)[1]
        gc.expect(reloads.strip() == '(2, 0)', f'both blocks finished before their replies went missing, got {reloads}')
        counts = gc.wait_log(r'after two stalls (.*)', 40)[1]
        tones = [seconds for seconds, left, right, _ in gc.heard() if min(left, right) > QUIET_CROWD]
        gc.expect(len(tones) == 3 and all(abs(t - .5) < .06 for t in tones), f'expected three half-second tones, heard {tones}')
        gc.expect(counts.strip() == '(0, 2)', f'expected two mixer recoveries, got {counts}')

    def recovery(self, gc):
        """Hear a tone before the interruption, another after output stops and a third after a missed reply."""
        gc.wait_log(r'finished three tones \(1, 1\)', 40)
        tones = [seconds for seconds, left, right, _ in gc.heard() if min(left, right) > QUIET_CROWD]
        gc.expect(len(tones) == 3 and all(abs(t - .5) < .06 for t in tones), f'expected three half-second tones, heard {tones}')

    def edges(self, gc):
        """Measures the moments where a sound could click: a low-pass that starts or ends, a loud start, and more different sounds than Porpoise keeps copies of."""
        silent, count = map(int, gc.wait_log(r'edges end, (\d+) of (\d+) sounds were silent', 90).groups())
        data, rate = gc.recording()
        left = struct.unpack_from(f'<{(len(data) - 44) // 2}h', data, 44)[::2]
        tone, loud, *many = pieces(left, rate // 50)
        step = max(abs(after - before) for before, after in zip(tone, tone[1:]))
        peak = max(map(abs, loud))
        print('  ', gc.label, f'largest step {step}, highest peak {peak}, {len(many)} short sounds')
        gc.expect(step < SMOOTH, f'the tone jumped by {step} between two samples, so a low-pass clicked')
        gc.expect(peak <= LIMIT, f'a loud start went up to {peak}, and the limiter must keep it below {LIMIT}')
        gc.expect(silent == 0 and len(many) == count, f'{count} short sounds were right, {len(many)} were heard and {silent} did not start')

    def cuts(self, gc):
        """Returns how often a loud sound became silent within one millisecond, in the last five seconds. A fade takes longer."""
        data, rate = gc.recording()
        step = rate // 1000
        cuts, before = 0, 0
        for at in range(max(len(data) - rate * 5 * 4, 44) // 4 * 4, len(data) - step * 4, step * 4):
            peak = max(map(abs, struct.unpack_from(f'<{step * 2}h', data, at)))
            cuts += before > 2500 and peak < QUIET
            before = peak
        return cuts

    def beside(self, gc):
        """Checks that a path starts at the game's own folder, then at the folder of the program, and then at the root of the card."""
        self.expect_files(gc, [1, 3, 3, 4])

    def beside_image(self, gc):
        """Checks that a disc image on the card comes right after the game's own folder."""
        self.expect_files(gc, [1, 2, 3, 4])

    def expect_files(self, gc, sizes):
        gc.wait_log(r'wrote Err\(Failed\)', 30)
        said = re.findall(r'(?:read|wrote|names) (?:Ok|Err).*', gc.text)
        right = [*(f'read Ok({size})' for size in sizes), 'wrote Ok(())', 'names Ok(["one.bin", "new.txt"])', 'wrote Ok(())', 'read Ok(3)', 'wrote Err(Failed)']
        gc.expect(said == right, f'the files were {said}')

    def lid(self, gc):
        """The lid stays open. The player must see a message, and the memory card must still work."""
        gc.wait_value('check_updates', lambda updates: updates > 500, timeout=20)
        gc.expect(gc.value('check_files') == 1, 'the first file came before the lid opened, and the second one waits')
        gc.shot('lid open')
        gc.expect(gc.value('check_save') == 1, 'the save on the memory card did not wait for the disc')
        gc.see('lid of')

    def lid_closes(self, gc):
        """The lid closes after a second, because Dolphin has another disc to put in. Only a real console can show whether the read goes on. Dolphin says that it has the drive of a Wii, and libogc2 stops at a drive that it does not know."""
        gc.wait_value('check_updates', lambda updates: updates > 160, timeout=20)
        gc.see('lid of')
        gc.dont_see('lid of')
        gc.wait_value('check_save', 1, timeout=10)

    # ---- a disc ----

    def make_banner(self):
        picture = output(GAME) / 'banner.png'
        pack.make_picture(picture, 'Check', 96, 32)
        return pack.banner(picture, 'Console check', 'Porpoise', 'A check')

    def program_with(self, args):
        """Returns the program with settings written into it, because Dolphin gives none to a disc."""
        program = bytearray(self.elf.with_suffix('.dol').read_bytes())
        at = program.index(ARGS_MARK)
        program[at:at + 256] = f'{args};see=1'.encode().ljust(256, b'\0')
        return bytes(program)

    def card_with_folder(self, label, name):
        """The size of a file says where it was: 1 in the game's own folder, 2 in the disc image, 3 beside the program, 4 at the root."""
        image = output(GAME) / f'{label}.img'
        card = Card(MEGABYTES)
        beside = {file: bytes(3) for file in ('one.bin', 'two.bin', 'three.bin')}
        disc = self.make_disc('what=none')
        disc.add({'one.bin': bytes(2), 'two.bin': bytes(2)})
        program = disc.finish() if name.endswith('.iso') else b'x'
        root = {file: bytes(4) for file in (*beside, 'four.bin')}
        card.save(image, card.folder({'games': {name: program, GAME: {'one.bin': bytes(1)}, **beside}, **root}, is_root=True))
        return image

    def started_from(self, path, args, label):
        """Returns a file with the program, which knows where it was started from. A loader such as Swiss writes the path behind the first instruction in the same way."""
        program = bytearray(self.program_with(args))
        words = path.encode() + b'\0'
        words_at = Elf(self.elf).address('gcdev_args') + ROOM_FOR_SETTINGS
        at = place_in_dol(program, words_at)
        program[at:at + len(words)] = words
        first, = struct.unpack_from('>I', program, 0xE0)
        struct.pack_into('>3I', program, place_in_dol(program, first + 8), PATH_FOLLOWS, words_at, len(words))
        file = output(GAME) / f'{label}.dol'
        file.write_bytes(program)
        return file

    def make_disc(self, args):
        return Disc(pack.disc(Project(home(GAME)), self.program_with(args), self.banner, 'Console check', 'NTSC-U', 'ZPC'))

    def disc(self, label, args, twice):
        """Makes a disc with this program, two files, and the same program once more as one that freezes."""
        image = self.make_disc(args)
        image.add({'one.bin': bytes(1000), 'two.bin': bytes(2000), 'frozen.dol': self.program_with('what=frozen')})
        file = output(GAME) / f'{label}.iso'
        file.write_bytes(image.finish())
        if not twice:
            return file
        both = file.with_suffix('.m3u')
        both.write_text(f'{file}\n{file}\n')
        return both


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('wanted', nargs='*', metavar='CHECK', help='run only the checks whose names start with this')
    parser.add_argument('--jobs', type=int, default=DOLPHINS_AT_ONCE, help='how many Dolphins run at once')
    args = parser.parse_args()
    use_project(ROOT)
    console = ConsoleCheck()
    wanted = args.wanted
    checks = [check for check in console.all() if not wanted or any(check[0].startswith(word) for word in wanted)]
    with ThreadPoolExecutor(args.jobs) as pool:
        results = list(pool.map(console.run, checks))
    for name, passed, error in results:
        print('PASS' if passed else 'FAIL', name, error)
    sys.exit(not all(passed for _, passed, _ in results))


if __name__ == '__main__':
    main()
