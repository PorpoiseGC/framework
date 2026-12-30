"""Films a test in Dolphin, with sound. Dolphin records image and sound by the game's clock, so a film is right on a busy Mac too. Making it takes less time than playing it.

A film never changes a test. Before a button press the image stands still for a moment, and the game does not run meanwhile."""
import re
import shutil
import subprocess
from pathlib import Path

from builder import TESTS, build
from dolphin_tests import TestSession, count_dolphin_tests
from sd_card import make_card
from unit_tests import print_test
from workspace import CRATES, ROOT, capture, choose_game, home, output, project, short, target_folder

from gcdev.session import slug

PICTURES_A_SECOND = 60000 / 1001
WIDTH, HEIGHT, BAR = 640, 480, 44
BAR_COLOR = '#0f1115'
FONT = CRATES / 'porpoise/fonts/Roboto-Regular.ttf'
PRESS_SHOWN = .6        # seconds
SOUND = 48000
FILM_LINE = re.compile(r'@film (\d+) (\w+) ?(.*)')


def film_command(arguments):
    game = choose_game(arguments.game)
    if not count_dolphin_tests(game):
        raise SystemExit(f'{short(home(game))} has no test with in_dolphin. How to write one: https://gamecube.guide/porpoise/docs/testing/')
    session = FilmSession(game, arguments.sentence)
    session.play()
    if not session.results:
        raise SystemExit(f'No test in Dolphin has "{arguments.sentence}" in its sentence')
    folder = Path(arguments.to) if arguments.to else home(game) / '.gcdev/films'
    folder.mkdir(parents=True, exist_ok=True)
    for result, scene in zip(session.results, scenes(session.moments)):
        file = folder / f'{slug(result.sentence)}.mp4'
        cut(session, scene, result.sentence, file, clean=arguments.clean)
        print_test(result.sentence, result.passed, result.explanation())
        print(f'      {short(file)}')
        if arguments.before:
            compare(game, result.sentence, arguments.before, file)
    session.throw_away()


class FilmSession(TestSession):
    """One run with everything recorded. The files stay until `throw_away`."""

    def __init__(self, game, sentence):
        elf, _ = build(game, TESTS)
        make_card(game)
        self.moments = []       # the frame, the kind and the text of each
        super().__init__(game, elf, 'film', args={'only': sentence.replace(' ', '_'), 'film': 1})
        self.folder = output(game) / 'film'
        shutil.rmtree(self.folder, ignore_errors=True)

    def before_dolphin_starts(self):
        super().before_dolphin_starts()
        settings = self.tmp / 'Config'
        change(settings / 'Dolphin.ini', 'DumpFrames = False', 'DumpFrames = True')
        change(settings / 'Dolphin.ini', '[DSP]\n', '[DSP]\nDumpAudio = True\nDumpAudioSilent = True\n')
        change(settings / 'GFX.ini', 'DumpFramesAsImages = True', 'DumpFramesAsImages = False\nBitrateKbps = 20000')

    def line(self, text):
        if found := FILM_LINE.match(text):
            self.moments.append((int(found[1]), found[2], found[3]))
        else:
            super().line(text)

    def report(self, error, wall):
        shutil.copytree(self.tmp / 'Dump', self.folder)
        return super().report(error, wall)

    def picture(self):
        return next((self.folder / 'Frames').glob('*.avi'))

    def sounds(self):
        """Returns the sound file of the test. Dolphin starts a new file when the program changes the sample rate, so a short one can come first."""
        return sorted((self.folder / 'Audio').glob('*_dspdump*.wav'), key=lambda file: (len(file.name), file.name))

    def throw_away(self):
        shutil.rmtree(self.folder)


def change(file, old, new):
    text = file.read_text()
    assert old in text, f'gcdev no longer writes {old!r}'
    file.write_text(text.replace(old, new))


def scenes(moments):
    """Returns the moments of each test, from its start to its end."""
    scene = []
    for moment in moments:
        scene = [moment] if moment[1] == 'begins' else [*scene, moment]
        if moment[1] == 'ends':
            yield scene


def cut(session, scene, sentence, out, clean):
    """Cuts one test out of the film, and puts its text below the image."""
    begin, end = seconds(scene[0]), seconds(scene[-1])
    sounds = session.sounds()
    inputs = ['-i', session.picture(), *(part for sound in sounds for part in ('-i', sound))]
    joined = ''.join(f'[{number}:a]' for number in range(1, len(sounds) + 1))
    chain = [
        f'[0:v]trim={begin}:{end},setpts=PTS-STARTPTS,scale={WIDTH}:{HEIGHT},setsar=1[v0]',
        f'{joined}concat=n={len(sounds)}:v=0:a=1,aresample={SOUND},atrim={begin}:{end},asetpts=PTS-STARTPTS[a]',
    ]
    last = 'v0'
    if not clean:
        chain.append(f'[v0]pad={WIDTH}:{HEIGHT + BAR}:0:0:{BAR_COLOR}[bar]')
        last = 'bar'
        for number, (words, side, start, stop) in enumerate(captions(scene, sentence, begin, end)):
            picture = session.folder / f'words-{number}.png'
            write_words(words, picture)
            inputs += ['-i', picture]
            at = '12' if side == 'left' else 'W-w-12'
            chain.append(f"[{last}][{len(sounds) + 1 + number}:v]overlay={at}:{HEIGHT}+({BAR}-h)/2:enable='between(t,{start:.3f},{stop:.3f})'[w{number}]")
            last = f'w{number}'
    encode = ['-c:v', 'libx264', '-crf', 18, '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '192k', '-movflags', '+faststart']
    ffmpeg(*inputs, '-filter_complex', ';'.join(chain), '-map', f'[{last}]', '-map', '[a]', *encode, out)


def seconds(moment):
    return moment[0] / PICTURES_A_SECOND


def captions(scene, sentence, begin, end):
    """Yields each text, its side, and when it appears and goes. The sentence or the last caption is at the left, and the pressed buttons at the right."""
    steps = [(0, sentence), *((seconds(moment) - begin, moment[2]) for moment in scene if moment[1] == 'step')]
    for (start, words), (stop, _) in zip(steps, [*steps[1:], (end - begin, '')]):
        if stop > start:
            yield words, 'left', start, stop
    presses = [(seconds(moment) - begin, moment[2]) for moment in scene if moment[1] == 'press']
    for (start, words), (following, _) in zip(presses, [*presses[1:], (end, '')]):
        yield words, 'right', start, min(start + PRESS_SHOWN, following - .05)


def write_words(words, file):
    succeed([
        'magick', '-background', 'none', '-fill', 'white', '-font', FONT, '-pointsize', 18,
        'label:' + words.replace('\\', '\\\\').replace('%', '%%'), file,
    ])


def compare(game, sentence, commit, after):
    """Films the test with the code of an older commit too, and puts both side by side. The test itself is the current one."""
    top = Path(succeed(['git', '-C', project(), 'rev-parse', '--show-toplevel']).stdout.strip())
    top = Path(succeed(['git', '-C', project(), 'rev-parse', '--show-toplevel']).stdout.strip())
    old = checkout(top, commit) / home(game).relative_to(top)
    shutil.copy(home(game) / 'src/tests.rs', old / 'src/tests.rs')
    before = after.with_name('before')
    made = capture([ROOT / 'porpoise', 'film', game, sentence, '--to', before.resolve()], cwd=old)
    file = before / after.name
    if not file.exists():
        raise SystemExit(f'The film of {commit} could not be made. That commit may be older than this command.\n{made.stdout}{made.stderr}')
    both = after.with_stem(f'{after.stem}-before-and-after')
    longest = 'tpad=stop_mode=clone:stop=-1'
    ffmpeg(
        '-i', file, '-i', after, '-filter_complex', f'[0:v]{longest}[l];[1:v]{longest}[r];[l][r]hstack[v]', '-map', '[v]', '-map', '1:a',
        '-t', max(length(file), length(after)), '-c:v', 'libx264', '-crf', 18, '-pix_fmt', 'yuv420p', '-c:a', 'copy', both,
    )
    print(f'      {commit} at the left, now at the right: {short(both)}')


def checkout(top, commit):
    """Checks out an older commit. All of them share one folder, so that the next build is quick."""
    folder = target_folder() / 'before'
    if folder.exists():
        succeed(['git', '-C', folder, 'checkout', '--force', '--detach', commit])
    else:
        succeed(['git', '-C', top, 'worktree', 'add', '--detach', folder, commit])
    return folder


def length(film):
    return float(succeed(['ffprobe', '-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', film]).stdout)


def ffmpeg(*arguments):
    succeed(['ffmpeg', '-v', 'error', '-y', *arguments])


def succeed(command):
    result = capture(command)
    if result.returncode:
        raise SystemExit(result.stderr)
    return result
