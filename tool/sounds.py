"""Makes short sounds and tunes, and writes them as WAV files. A sound is a list of samples from -32767 to 32767."""
import math
import random
import struct
import wave
from pathlib import Path

LOUDEST = 32767
NOTE_NAMES = ('C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B')
A4_PITCH = 440
A4_NUMBER = 4 * 12 + NOTE_NAMES.index('A')      # in semitones from C0


def sine(turns):
    return math.sin(turns * math.tau)


def square(turns):
    """Returns a square wave at half the height of the others, because it sounds louder."""
    return (1 if turns % 1 < .5 else -1) * .5


def triangle(turns):
    return 4 * abs(turns % 1 - .5) - 1


SHAPES = {'sine': sine, 'square': square, 'triangle': triangle}


def tone(path, seconds, pitch, loud=.6, noise=0, rate=32000, shape='sine', fade=1.0):
    """Writes a sound that fades out. `pitch` is in Hz, or a function of the time in seconds."""
    pitch_at = pitch if callable(pitch) else lambda _: pitch
    wave_at = SHAPES[shape]
    dice = random.Random(1)     # always the same noise, so that the file only changes when the art does
    count = int(seconds * rate)
    turns = 0
    samples = []
    for i in range(count):
        turns += pitch_at(i / rate) / rate
        value = wave_at(turns) * (1 - noise) + (dice.random() * 2 - 1) * noise
        value = value * loud * (1 - i / count) ** fade * min(1, i / 60)     # a sudden start would click
        samples.append(int(max(-1, min(1, value)) * LOUDEST))
    sound(path, samples, rate)


def sound(path, values, rate=32000):
    """Writes samples as a WAV file."""
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(path), 'wb') as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(rate)
        file.writeframes(struct.pack(f'<{len(values)}h', *values))


def notes(line, beat=.25, rate=16000, loud=.35, shape='triangle'):
    """Returns the samples of a tune: 'C4 E4 G4:2 -', where :2 is two beats and - is a rest."""
    samples = []
    for word in line.split():
        name, _, beats = word.partition(':')
        count = int(rate * beat * float(beats or 1))
        if name == '-':
            samples += [0] * count
        else:
            samples += note(note_pitch(name), count, rate, loud, shape)
    return samples


def note_pitch(name):
    """Returns the pitch of 'A4' or 'C#5' in Hz. Twelve semitones higher is twice the pitch."""
    number = NOTE_NAMES.index(name[:-1]) + 12 * int(name[-1])
    return A4_PITCH * 2 ** ((number - A4_NUMBER) / 12)


def note(pitch, count, rate, loud, shape):
    wave_at = SHAPES[shape]
    return [
        int(wave_at(i * pitch / rate) * loud * LOUDEST * min(1, i / 40) * (1 - i / count) ** .7)
        for i in range(count)
    ]


def mix(*tunes):
    """Plays tunes together. The result is as long as the longest."""
    length = max(len(tune) for tune in tunes)
    mixed = []
    for i in range(length):
        total = sum(tune[i] for tune in tunes if i < len(tune))
        mixed.append(max(-LOUDEST, min(LOUDEST, total)))
    return mixed
