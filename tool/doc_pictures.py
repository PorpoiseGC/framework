"""Takes the pictures in docs/pictures: every example that says `show=NAME` is built into one program, and Dolphin takes a picture of each.

    python3 tool/doc_pictures.py [NAME ...]

So a picture always shows what the code above it does. The program is made in games/doc-pictures and taken away afterwards."""
import re
import shutil
import sys

import builder
from check_docs import ASSETS, RECIPES, module, write_views
from workspace import GAMES, ROOT, capture

import flows

GAME = 'doc-pictures'
HOME = GAMES / GAME
PICTURES = ROOT / 'docs/pictures'
CONTAINER = 'gckit-doc-pictures'    # its own, so that nobody else's build waits for this
START = '''use kit::prelude::*;
assets!();
scenes!(Start);

#[derive(Default)]
struct Start;

/// What is below a scene that is see-through.
struct Below;
impl Scene for Below {
    fn draw(&self) {
        for (x, y) in [(90, 120), (210, 330), (330, 90), (520, 180), (580, 350)] {
            draw(STAR.scale(1.5), point(x, y));
        }
        draw(SHIP.scale(1.5), point(320, 420));
        text!(40, 30, "Score 12");
    }
}

impl Scene for Start {
    fn update(&mut self) {
        background(rgb(20, 24, 60));
        match kit::sys::argument("page").as_str() {
%s            other => panic!("no page {other}"),
        }
    }
    fn draw(&self) {}
}
'''
SCRIPT = '''ARGS = {{'page': '{name}', 'still': '40', 'seed': '7'}}


def flow(gc):
    gc.wait_rest()
    gc.tap(); gc.tap()
    gc.shot('{name}')
'''


def examples():
    """The name, the kind and the code of each example that wants a picture, and the files that come with it."""
    for page in RECIPES:
        text = page.read_text()
        for match in re.finditer(r'^```rust,(\w+),show=([\w-]+)(?:,asset=(\S+))?\n(.*?)^```', text, re.M | re.S):
            asset = None
            if match[3]:
                asset = match[3], re.findall(r'^```text\n(.*?)^```', text[:match.start()], re.M | re.S)[-1]
            yield match[2], match[1], match[4], asset


def as_module(name, kind, code):
    if kind == 'draw':
        code = f'#[derive(Default)]\nstruct Page;\nimpl Scene for Page {{\nfn draw(&self) {{\n{code}}}\n}}\n'
    scene = re.findall(r'impl Scene for (\w+)', code)[0]
    show = f'go(Below); open({scene}::default());' if 'fn see_through' in code else f'go({scene}::default());'
    return module(name, f'{code}\npub fn show() {{ {show} }}')


def write(chosen):
    shutil.copytree(ROOT / 'template', HOME)
    shutil.rmtree(HOME / 'flows')
    shutil.rmtree(HOME / 'src')
    for folder in ('flows', 'src'):
        (HOME / folder).mkdir()
    for names, game in ASSETS.items():
        name, _, source = names.partition('=')
        source = GAMES / game / 'assets' / (source or name)
        (shutil.copytree if source.is_dir() else shutil.copy)(source, HOME / 'assets' / name)
    (HOME / 'assets/level.txt').write_text('#')
    write_views(HOME)
    code = START % ''.join(f'            "{name}" => {name}::show(),\n' for name, *_ in chosen)
    for name, kind, example, asset in chosen:
        code += as_module(name, kind, example)
        (HOME / f'flows/{name}.py').write_text(SCRIPT.format(name=name))
        if asset:
            (HOME / 'assets' / asset[0]).write_text(asset[1])
    (HOME / 'src/lib.rs').write_text('#![allow(dead_code)]\n' + code)
    for file in ('Cargo.toml', 'gcdev.toml'):
        (HOME / file).write_text((HOME / file).read_text().replace('NAME', GAME).replace('TITLE', GAME))


def take(chosen):
    builder.CONTAINER = CONTAINER
    lock = (ROOT / 'Cargo.lock').read_text()
    try:
        write(chosen)
        builder.build(GAME)
        flows.run_gcdev(flows.cli.cmd_flow, GAME)
    except SystemExit as end:
        if end.code:
            raise
    finally:
        PICTURES.mkdir(exist_ok=True)
        for name, *_ in chosen:
            for picture in sorted(HOME.glob(f'.gcdev/**/*-{name}.png'))[-1:]:
                capture(['magick', picture, '-strip', '-define', 'png:compression-level=9', PICTURES / f'{name}.png'])
        shutil.rmtree(HOME)
        (ROOT / 'Cargo.lock').write_text(lock)
        capture(['docker', 'rm', '-f', CONTAINER])


def main():
    chosen = [example for example in examples() if not sys.argv[1:] or example[0] in sys.argv[1:]]
    if HOME.exists():
        raise SystemExit(f'games/{GAME} is there already. Take it away first')
    take(chosen)
    print(f'{len(chosen)} pictures in docs/pictures')


if __name__ == '__main__':
    main()
