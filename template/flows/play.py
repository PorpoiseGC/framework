"""Moves the ship and saves two screenshots. Run it with `porpoise flow`. It needs gcdev's own Dolphin."""


def flow(gc):
    gc.see('Score: 0')
    gc.shot('start')
    gc.push_stick(0, -1, 40)
    gc.shot('moved')
