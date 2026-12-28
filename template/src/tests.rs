use super::*;
use porpoise::testing::*;

it!("moves with the stick", {
    start(Play::default());

    push_stick(1, 0);
    wait(10);
    expect(the::<Play>().star.x).to_be_above(320);
});

it!("jumps when A is pressed", {
    start(Play::default());

    press(A);
    see("Jumps: 1");
    hear(COIN);
});
