"""Puts screenshots next to each other on one image: sheet.py OUT.png IMAGE…"""
import subprocess
import sys

COLUMNS = 3
WIDTH, HEIGHT = 426, 320
GAP = 4


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    output, *pictures = sys.argv[1:]
    command = ['ffmpeg', '-loglevel', 'error', '-y']
    for picture in pictures:
        command += ['-i', picture]
    command += ['-filter_complex', sheet_filter(len(pictures)), '-frames:v', '1', output]
    sys.exit(subprocess.run(command).returncode)


def sheet_filter(count):
    """Returns the filter for ffmpeg. It makes every image [0], [1]… the same size, names the results [v0], [v1]…, and stacks them."""
    scaled = ''.join(f'[{i}]scale={WIDTH}:{HEIGHT}[v{i}];' for i in range(count))
    names = ''.join(f'[v{i}]' for i in range(count))
    if count == 1:
        return f'{scaled}{names}copy'
    places = '|'.join(place(i) for i in range(count))
    return f'{scaled}{names}xstack=inputs={count}:fill=black:layout={places}'


def place(i):
    """Returns the left and top of an image, as ffmpeg wants them: x_y."""
    row, column = divmod(i, COLUMNS)
    return f'{column * (WIDTH + GAP)}_{row * (HEIGHT + GAP)}'


if __name__ == '__main__':
    main()
