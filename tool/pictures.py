"""Draws images and writes them as PNG files. A color is text such as '#7fe3ff', or (red, green, blue, alpha) from 0 to 255."""
import math
import struct
import zlib
from pathlib import Path

LOOKS_PER_SIDE = 4      # each pixel is sampled 4 x 4 times
CLEAR = (0, 0, 0, 0)
PNG_MARK = b'\x89PNG\r\n\x1a\n'      # how every PNG file starts


def rgb(text, a=255):
    """Returns '#7fe3ff' as (red, green, blue, alpha)."""
    digits = text.lstrip('#')
    return tuple(int(digits[i:i + 2], 16) for i in (0, 2, 4)) + (a,)


def png(path, width, height, dots):
    """Writes a PNG file. `dots` is a list of pixels as (r, g, b, a), row by row."""
    rows = [dots[y * width:(y + 1) * width] for y in range(height)]
    # Each row starts with a 0, which says that its pixels are not filtered.
    raw = b''.join(b'\0' + bytes(value for dot in row for value in dot) for row in rows)
    header = struct.pack('>IIBBBBB', width, height, 8, 6, 0, 0, 0)      # 8 bits for each of 4 channels
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    parts = [png_part(b'IHDR', header), png_part(b'IDAT', zlib.compress(raw, 9)), png_part(b'IEND', b'')]
    path.write_bytes(PNG_MARK + b''.join(parts))


def png_part(kind, content):
    checksum = zlib.crc32(kind + content)
    return struct.pack('>I', len(content)) + kind + content + struct.pack('>I', checksum)


def paint_over(below, color, coverage):
    """Returns the color of a pixel when `color` covers a share of it, from 0 to 1."""
    alpha = color[3] / 255 * coverage
    if alpha == 0:
        return below
    alpha_below = below[3] / 255
    total = alpha + alpha_below * (1 - alpha)
    mixed = [round((color[k] * alpha + below[k] * alpha_below * (1 - alpha)) / total) for k in range(3)]
    return (*mixed, round(total * 255))


class Canvas:
    """An image to draw shapes on. Edges are smooth, because each pixel is sampled 16 times. Every shape returns the canvas, so calls can follow each other."""

    def __init__(self, w, h=None):
        self.w = w
        self.h = h or w
        self.dots = [CLEAR] * (self.w * self.h)

    def fill(self, inside, color):
        """Paints where inside(x, y) is true. The color may also be a function of x and y."""
        if isinstance(color, str):
            color = rgb(color)
        for y in range(self.h):
            for x in range(self.w):
                coverage = self.coverage(inside, x, y)
                if not coverage:
                    continue
                dot_color = color(x, y) if callable(color) else color
                place = y * self.w + x
                self.dots[place] = paint_over(self.dots[place], dot_color, coverage)
        return self

    @staticmethod
    def coverage(inside, x, y):
        """Returns the share of a pixel that is inside the shape, from 0 to 1."""
        middles = [(i + .5) / LOOKS_PER_SIDE for i in range(LOOKS_PER_SIDE)]
        hits = sum(bool(inside(x + right, y + down)) for right in middles for down in middles)
        return hits / LOOKS_PER_SIDE ** 2

    def polygon(self, points, color):
        edges = list(zip(points, points[1:] + points[:1]))

        def inside(x, y):
            """A point is inside when a line from it to the right crosses an odd number of edges."""
            odd = False
            for (x1, y1), (x2, y2) in edges:
                if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1:
                    odd = not odd
            return odd

        return self.fill(inside, color)

    def circle(self, x, y, r, color):
        return self.fill(lambda px, py: (px - x) ** 2 + (py - y) ** 2 <= r * r, color)

    def box(self, x, y, w, h, color, round=0):
        """Draws a rectangle. `round` is the radius of its corners, in pixels."""
        def inside(px, py):
            if not (x <= px <= x + w and y <= py <= y + h):
                return False
            # How far the point is into a corner. Both are 0 outside the corners.
            across = max(x + round - px, px - (x + w - round), 0)
            down = max(y + round - py, py - (y + h - round), 0)
            return across * across + down * down <= round * round + 1e-9

        return self.fill(inside, color)

    def line(self, x1, y1, x2, y2, thickness, color):
        across, down = x2 - x1, y2 - y1
        length_squared = across ** 2 + down ** 2 or 1

        def inside(px, py):
            """Finds the nearest point on the line, as a share of its length, and checks the distance to it."""
            share = ((px - x1) * across + (py - y1) * down) / length_squared
            share = max(0, min(1, share))
            distance_squared = (px - x1 - share * across) ** 2 + (py - y1 - share * down) ** 2
            return distance_squared <= thickness * thickness / 4

        return self.fill(inside, color)

    def star(self, x, y, r, inner, points, color, turn=-90):
        """Draws a star with its tips at radius `r` and its inner corners at radius `inner`. The first tip is at the top."""
        corners = []
        for i in range(points * 2):
            radius = r if i % 2 == 0 else inner
            angle = math.radians(turn + i * 180 / points)
            corners.append((x + radius * math.cos(angle), y + radius * math.sin(angle)))
        return self.polygon(corners, color)

    def save(self, path):
        png(path, self.w, self.h, self.dots)
