"""Draws small pictures and sounds with the standard library only, so every program here has art of its own. See games/*/art.py."""
import math, random, struct, wave, zlib
from pathlib import Path

def png(path, w, h, dots):
    """dots: a list of (r, g, b, a), row by row."""
    raw = b''.join(b'\0' + bytes(v for d in dots[y * w:(y + 1) * w] for v in d) for y in range(h)); part = lambda k, d: struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k + d))
    Path(path).parent.mkdir(parents=True, exist_ok=True); Path(path).write_bytes(b'\x89PNG\r\n\x1a\n' + part(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 6, 0, 0, 0)) + part(b'IDAT', zlib.compress(raw, 9)) + part(b'IEND', b''))

def rgb(text, a=255): t = text.lstrip('#'); return tuple(int(t[i:i + 2], 16) for i in (0, 2, 4)) + (a,)

class Canvas:
    """Shapes with smooth edges. Each dot is looked at 16 times."""
    def __init__(self, w, h=None): self.w, self.h = w, h or w; self.dots = [(0, 0, 0, 0)] * (self.w * self.h)
    def fill(self, inside, colour):
        colour = rgb(colour) if isinstance(colour, str) else colour
        for y in range(self.h):
            for x in range(self.w):
                n = sum(bool(inside(x + (i + .5) / 4, y + (j + .5) / 4)) for i in range(4) for j in range(4))
                if n:
                    c = colour(x, y) if callable(colour) else colour; a = c[3] / 255 * n / 16; r, g, b, was = self.dots[y * self.w + x]; was /= 255; out = a + was * (1 - a)
                    self.dots[y * self.w + x] = tuple(round((c[k] * a + (r, g, b)[k] * was * (1 - a)) / out) for k in range(3)) + (round(out * 255),)
        return self
    def polygon(self, points, colour):
        def inside(x, y):
            odd = False
            for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
                if (ay > y) != (by > y) and x < (bx - ax) * (y - ay) / (by - ay) + ax: odd = not odd
            return odd
        return self.fill(inside, colour)
    def circle(self, x, y, r, colour): return self.fill(lambda a, b: (a - x) ** 2 + (b - y) ** 2 <= r * r, colour)
    def box(self, x, y, w, h, colour, round=0):
        def inside(a, b): dx = max(x + round - a, a - (x + w - round), 0); dy = max(y + round - b, b - (y + h - round), 0); return x <= a <= x + w and y <= b <= y + h and dx * dx + dy * dy <= round * round + 1e-9
        return self.fill(inside, colour)
    def line(self, x, y, a, b, t, colour):
        l = (a - x) ** 2 + (b - y) ** 2 or 1
        def inside(p, q): k = max(0, min(1, ((p - x) * (a - x) + (q - y) * (b - y)) / l)); return (p - x - k * (a - x)) ** 2 + (q - y - k * (b - y)) ** 2 <= t * t / 4
        return self.fill(inside, colour)
    def star(self, x, y, r, inner, points, colour, turn=-90): return self.polygon([(x + (r if i % 2 == 0 else inner) * math.cos(math.radians(turn + i * 180 / points)), y + (r if i % 2 == 0 else inner) * math.sin(math.radians(turn + i * 180 / points))) for i in range(points * 2)], colour)
    def save(self, path): png(path, self.w, self.h, self.dots)

def tone(path, seconds, pitch, loud=.6, noise=0, rate=32000, shape='sine', fade=1.0):
    """pitch(t) in Hz, or a number. The sound dies away by itself."""
    dice = random.Random(1); at = 0; out = []; n = int(seconds * rate); f = pitch if callable(pitch) else lambda t: pitch
    for i in range(n):
        t = i / rate; at += f(t) / rate; s = math.sin(at * math.tau) if shape == 'sine' else (1 if at % 1 < .5 else -1) * .5 if shape == 'square' else 4 * abs(at % 1 - .5) - 1
        s = s * (1 - noise) + (dice.random() * 2 - 1) * noise; out.append(int(max(-1, min(1, s * loud * (1 - i / n) ** fade * min(1, i / 60))) * 32767))
    sound(path, out, rate)
def sound(path, values, rate=32000):
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(path), 'wb') as w: w.setnchannels(1); w.setsampwidth(2); w.setframerate(rate); w.writeframes(struct.pack(f'<{len(values)}h', *values))
def notes(line, beat=.25, rate=16000, loud=.35, shape='triangle'):
    """A tune as samples: 'C4 E4 G4:2 -' where :2 is two beats and - is a rest."""
    out = []; names = dict(zip(('C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'), range(12)))
    for word in line.split():
        name, _, long = word.partition(':'); n = int(rate * beat * float(long or 1)); f = 0 if name == '-' else 440 * 2 ** ((names[name[:-1]] + 12 * int(name[-1]) - 57) / 12)
        for i in range(n): at = i * f / rate; s = 0 if not f else 4 * abs(at % 1 - .5) - 1 if shape == 'triangle' else (1 if at % 1 < .5 else -1) * .5 if shape == 'square' else math.sin(at * math.tau); out.append(int(s * loud * 32767 * min(1, i / 40) * (1 - i / n) ** .7))
    return out
def mix(*tunes): n = max(map(len, tunes)); return [max(-32767, min(32767, sum(t[i] if i < len(t) else 0 for t in tunes))) for i in range(n)]
