//! What a memory card gives back: saves of older versions, values of another type, and damaged ones.
use crate::{prelude::*, save::*, sys::console, testing::*};

/// Written by a small program with porpoise 0.1.0 from crates.io, which saved the values that the first test here loads. A game must be able to load this for ever.
const SAVE_OF_0_1_0: &[u8] = include_bytes!("saves/0.1.0.bin");

struct Game;
impl Scene for Game {
    fn draw(&self) {}
}

/// Switches a console on with this save on its memory card.
fn start_with(save: &[u8]) {
    start(Game);
    console(|c| c.card = save.to_vec());
    restart(|| Game);
}
fn on_the_card() -> Vec<u8> {
    wait(2);
    console(|c| c.card.clone())
}
fn is_on_the_card(words: &str) -> bool {
    on_the_card().windows(words.len()).any(|bytes| bytes == words.as_bytes())
}
/// What the log says about types.
fn told() -> Vec<String> {
    console(|c| c.log.iter().filter(|line| line.contains("was saved as")).cloned().collect())
}
fn stars() -> BTreeMap<String, i32> {
    [("cave".to_string(), 3), ("attic".to_string(), 1)].into()
}

fn expect_the_values_of_0_1_0() {
    expect(load("runs", 0)).to_be(7);
    expect(load("best time", 0.0f32)).to_be(31.5);
    expect(load("music", false)).to_be(true);
    expect(load("level", 0usize)).to_be(3);
    expect(load("money", 0i64)).to_be(-5_000_000_000);
    expect(load("player", String::new())).to_be("Ann");
    expect(load("names", Vec::<String>::new())).to_be(["Ann", "Bo"]);
    expect(load("times", [0.0f32; 3])).to_be([31.5, 40.25, 38.0]);
    expect(load("stars", BTreeMap::new())).to_be(stars());
    expect(load("maps", Vec::<Vec<u8>>::new())).to_be([vec![1, 2], vec![], vec![3]]);
}

it!("loads everything that Porpoise 0.1.0 saved", {
    start_with(SAVE_OF_0_1_0);
    expect(card_status()).to_be(CardStatus::Ready);
    expect_the_values_of_0_1_0();
    expect(told()).to_be(Vec::<String>::new());
});

it!("keeps the values of 0.1.0 when a new one is saved beside them", {
    start_with(SAVE_OF_0_1_0);
    save("coins", 4u8);
    wait(2);
    restart(|| Game);
    expect_the_values_of_0_1_0();
    expect(load("coins", 0u8)).to_be(4);
});

it!("gives a value of 0.1.0 its type when it is saved again, also when it is the same", {
    start_with(SAVE_OF_0_1_0);
    save("runs", load("runs", 0));
    expect(is_on_the_card("i32")).to_be(true);
    restart(|| Game);
    expect(load("runs", 0)).to_be(7);
    expect(load("runs", 0.5f32)).to_be(0.5);
});

// The whole save, byte for byte. When this test fails, the games of players lose what they kept.
it!("writes the types on the card", {
    start(Game);
    save("best", 12);
    save("names", vec!["Bo".to_string()]);
    let best = b"\0\0\0\x04best\0\0\0\x03i32\0\0\0\x04\0\0\0\x0c";
    let names = b"\0\0\0\x05names\0\0\0\x0bVec<String>\0\0\0\x0a\0\0\0\x01\0\0\0\x02Bo";
    expect(on_the_card()).to_be([b"\xffPS\x02\0\0\0\x02", &best[..], &names[..]].concat());
});

it!("has a fixed name for each type", {
    let names = [
        i32::TYPE,
        u32::TYPE,
        i16::TYPE,
        u16::TYPE,
        u8::TYPE,
        i8::TYPE,
        f32::TYPE,
        i64::TYPE,
        u64::TYPE,
        bool::TYPE,
        usize::TYPE,
        String::TYPE,
        Vec::<[bool; 3]>::TYPE,
        BTreeMap::<String, Vec<[f32; 2]>>::TYPE,
    ];
    expect(names.map(|name| name.to_string()).join(" "))
        .to_be("i32 u32 i16 u16 u8 i8 f32 i64 u64 bool usize String Vec<[bool; 3]> BTreeMap<String, Vec<[f32; 2]>>");
});

it!("gives the first value when another type was saved, and says so once", {
    start(Game);
    save("best", 12);
    for _ in 0..3 {
        expect(load("best", 0.5f32)).to_be(0.5);
    }
    expect(told().len()).to_be(1);
    let told = told().remove(0);
    assert!(told.starts_with("\"best\" was saved as i32 and is loaded as f32"), "{told}");
    expect(load("best", 0)).to_be(12);
});

it!("compares the types inside lists, arrays and maps", {
    start(Game);
    save("list", vec![1, 2]);
    save("array", [1, 2, 3]);
    save("map", stars());
    expect(load("list", vec![0.5f32])).to_be([0.5]);
    expect(load("list", vec![vec![1]])).to_be([vec![1]]);
    expect(load("array", [9, 9])).to_be([9, 9]);
    expect(load("array", vec![9, 9])).to_be([9, 9]);
    expect(load("map", BTreeMap::<String, u32>::new())).to_be(BTreeMap::new());
    expect((load("list", vec![]), load("array", [0; 3]), load("map", BTreeMap::new()))).to_be((
        vec![1, 2],
        [1, 2, 3],
        stars(),
    ));
});

it!("leaves the old value on the card until the game saves another", {
    start(Game);
    save("best", 12);
    wait(2);
    restart(|| Game);
    load("best", 0.5f32);
    restart(|| Game);
    expect(load("best", 0)).to_be(12);
    save("best", 1.5f32);
    wait(2);
    restart(|| Game);
    expect(load("best", 0.0f32)).to_be(1.5);
});

it!("moves a value to a new type under a new name", {
    start(Game);
    save("best", 12);
    let best_time = || load("best time", load("best", 0) as f32);
    expect(best_time()).to_be(12.0);
    save("best time", 11.5f32);
    expect(best_time()).to_be(11.5);
    expect(told()).to_be(Vec::<String>::new());
});

/// A type of a game, as games wrote them before types had names.
#[derive(Clone, Debug, PartialEq)]
struct Place(u8, u8);
impl Saveable for Place {
    fn write(&self, to: &mut Vec<u8>) {
        to.extend([self.0, self.1]);
    }
    fn read(from: &mut &[u8]) -> Option<Place> {
        Some(Place(u8::read(from)?, u8::read(from)?))
    }
}
/// The same with a name.
#[derive(Debug, PartialEq)]
struct Named(Place);
impl Saveable for Named {
    const TYPE: TypeName = TypeName::new("Place");
    fn write(&self, to: &mut Vec<u8>) {
        self.0.write(to);
    }
    fn read(from: &mut &[u8]) -> Option<Named> {
        Place::read(from).map(Named)
    }
}

it!("loads a type of the game that has no name, also in a list and after it got one", {
    start(Game);
    save("door", Place(3, 4));
    save("doors", vec![Place(1, 2)]);
    wait(2);
    restart(|| Game);
    expect(load("door", Place(0, 0))).to_be(Place(3, 4));
    expect(load("doors", Vec::<Place>::new())).to_be([Place(1, 2)]);
    expect(load("door", Named(Place(0, 0)))).to_be(Named(Place(3, 4)));
    expect(load("doors", Vec::<Named>::new())).to_be([Named(Place(1, 2))]);
});

it!("compares the name of a type of the game", {
    start(Game);
    save("door", Named(Place(3, 4)));
    expect(load("door", Named(Place(0, 0)))).to_be(Named(Place(3, 4)));
    expect(load("door", 5u16)).to_be(5);
    expect(TypeName::new("Place").is("Place2")).to_be(false);
    expect(TypeName::new("Place2").is("Place")).to_be(false);
});

it!("says that a save is damaged when its end is missing, wherever it was cut", {
    start(Game);
    save("best", 12);
    save("stars", stars());
    let new = on_the_card();
    for whole in [SAVE_OF_0_1_0, &new] {
        for length in 1..whole.len() {
            start_with(&whole[..length]);
            assert_eq!(card_status(), CardStatus::Damaged, "{length} of {} bytes", whole.len());
            expect(load("best", 0)).to_be(0);
        }
    }
});

it!("leaves a save that it cannot read as it is, until the game asks to write over it", {
    let save_of_a_later_version = b"\xffPS\x09something else";
    start_with(save_of_a_later_version);
    expect(card_status()).to_be(CardStatus::Damaged);
    save("best", 12);
    expect(on_the_card()).to_be(save_of_a_later_version);
    see("The save is damaged");

    save_over_damaged();
    wait(2);
    restart(|| Game);
    expect(load("best", 0)).to_be(12);
});

it!("does not write when nothing changed", {
    start(Game);
    save("best", 12);
    wait(2);
    save("best", 12);
    expect(card_is_busy()).to_be(false);
    save("best", 12u32);
    expect(card_is_busy()).to_be(true);
});
