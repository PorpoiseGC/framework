"""Assembles the program of the sound chip, engine/chip/mixer.dsp.s, into engine/chip_program.h. Run it after a change, and commit both files."""
import subprocess
import tempfile
from pathlib import Path

ENGINE = Path(__file__).resolve().parent.parent / 'crates/porpoise/engine'
IMAGE = 'ghcr.io/extremscorner/libogc2'
ASSEMBLER = '/opt/devkitpro/tools/bin/gcdsptool'
IN_A_LINE = 16


def main():
    with tempfile.TemporaryDirectory(dir=ENGINE / 'chip') as folder:
        name = Path(folder).name
        subprocess.run(['docker', 'run', '--rm', '-v', f'{ENGINE / "chip"}:/chip', IMAGE,
                        ASSEMBLER, '-c', '/chip/mixer.dsp.s', '-o', f'/chip/{name}/mixer.bin'], check=True)
        program = (Path(folder) / 'mixer.bin').read_bytes()
    program += bytes(-len(program) % 32)
    lines = [', '.join(f'0x{byte:02x}' for byte in program[i:i + IN_A_LINE]) for i in range(0, len(program), IN_A_LINE)]
    head = '/* Made by `tool/chip_program.py` from `chip/mixer.dsp.s`. */\n#include <stdint.h>\n\n'
    text = f'{head}static uint8_t chip_program[] __attribute__((aligned(32))) = {{\n\t' + ',\n\t'.join(lines) + ',\n};\n'
    (ENGINE / 'chip_program.h').write_text(text)
    print(len(program), 'bytes')


if __name__ == '__main__':
    main()
