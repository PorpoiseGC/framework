"""Puts the pictures of a run next to each other: sheet.py OUT.png PICTURE…"""
import subprocess, sys
out, *files = sys.argv[1:]; n = len(files); cols = min(3, n); a = []
for f in files: a += ['-i', f]
f = ''.join(f'[{i}]scale=426:320[v{i}];' for i in range(n)); f += ''.join(f'[v{i}]' for i in range(n)) + (f"xstack=inputs={n}:fill=black:layout=" + '|'.join(f'{(i % cols) * 430}_{(i // cols) * 324}' for i in range(n)) if n > 1 else 'copy')
sys.exit(subprocess.run(['ffmpeg', '-loglevel', 'error', '-y', *a, '-filter_complex', f, '-frames:v', '1', out]).returncode)
