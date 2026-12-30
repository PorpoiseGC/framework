use super::*;
use porpoise::testing::*;

it!("moves the ship with the stick", {
    start(Play::default());

    push_stick(1, 0);
    wait(10);
    expect(current_scene::<Play>().ship.x).to_be_greater_than(320);
});

it!("gives a point for a star", {
    let mut play = Play::default();
    play.star = play.ship;
    start(play);

    wait(1);
    see("Score: 1");
    hear(COIN);
});
