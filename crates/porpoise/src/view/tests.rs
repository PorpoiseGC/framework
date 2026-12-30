use crate::{prelude::*, testing::*};

fn found(name: &str) -> (i32, i32, i32, i32) {
    let Rect { x, y, width, height } = element_rect(name);
    (x as i32, y as i32, width as i32, height as i32)
}

macro_rules! show {
    ($($view:tt)*) => {{
        struct Shown;
        impl Scene for Shown {
            fn view(&mut self, ui: &mut Ui) { view!(ui, $($view)*); }
        }
        start(Shown);
    }};
}

it!("puts a row side by side, and gives what is left to flex-1", {
    show!(<row class="p-4 gap-2 items-stretch">
        <space name="a" class="w-10" />
        <space name="b" class="flex-1" />
        <space name="c" class="w-[100]" />
    </row>);
    expect(found("a")).to_be((16, 16, 40, 448));
    expect(found("b")).to_be((64, 16, 452, 448));
    expect(found("c")).to_be((524, 16, 100, 448));
});

it!("centres both ways", {
    show!(<column class="items-center justify-center"><space name="box" class="w-20 h-10" /></column>);
    expect(found("box")).to_be((280, 220, 80, 40));
});

it!("makes a box as high as its words need", {
    show!(<column class="items-start">
        <column name="narrow" class="w-[120]">"one two three four five six seven"</column>
        <space name="below" class="h-1" />
    </column>);
    let (_, below, ..) = found("below");
    expect(found("narrow").3 > SMALL.height as i32).to_be(true);
    expect(below).to_be(found("narrow").3);
});

#[derive(Default)]
struct Pad {
    pressed: Vec<usize>,
}
impl Pad {
    fn press(&mut self, number: usize) {
        self.pressed.push(number);
    }
}
impl Scene for Pad {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column>
            for row in 0..2 {
                <row>
                    for side in 0..2 {
                        <button disabled={row == 1 && side == 0} @press={self.press(row * 2 + side)}>"key"</button>
                    }
                </row>
            }
            "pressed {self.pressed:?} at {ui.focused()}"
        </column>);
    }
}

it!("moves the focus where the stick points, and passes what is switched off", {
    start(Pad::default());
    press(A);
    press(RIGHT);
    press(A);
    press(DOWN);
    press(A);
    see("pressed [0, 1, 3]");
});

#[derive(Default)]
struct Options {
    music: bool,
    volume: i32,
    level: usize,
    changes: u32,
}
impl Scene for Options {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column>
            <toggle value={&mut self.music} @change={self.changes += 1}>"Music"</toggle>
            <slider value={&mut self.volume} min="0" max="3" @change={self.changes += 1}>"Volume"</slider>
            <select value={&mut self.level} options={&["Easy", "Hard"]} @change={self.changes += 1}>"Level"</select>
            "{self.changes} changes, volume {self.volume}"
        </column>);
    }
}

it!("switches with A", {
    start(Options::default());
    see("Off");
    press(A);
    see("On");
    see("1 changes");
});

it!("keeps a slider between its limits, and says so only when it changed", {
    start(Options::default());
    press(DOWN);
    press(A); // a slider only reacts to left and right
    see("0 changes, volume 0");
    press(LEFT);
    see("0 changes, volume 0");
    for _ in 0..5 {
        press(RIGHT);
    }
    see("3 changes, volume 3");
});

it!("goes through a list in both directions and around", {
    start(Options::default());
    press(DOWN);
    press(DOWN);
    see("<  Easy  >");
    press(LEFT);
    see("<  Hard  >");
    press(A);
    see("<  Easy  >");
});

struct Card<'a> {
    title: &'a str,
}
impl Card<'_> {
    fn view(self, ui: &mut Ui, slot: impl FnOnce(&mut Ui)) {
        view!(ui, <column class="p-2 border"><text>"[{self.title}]"</text><slot /></column>);
    }
}
struct Choice {
    words: &'static str,
}
impl Choice {
    fn view(self, ui: &mut Ui) -> bool {
        let mut pressed = false;
        view!(ui, <button @press={pressed = true}>"{self.words}"</button>);
        pressed
    }
}
#[derive(Default)]
struct Cards {
    said: String,
}
impl Cards {
    fn say(&mut self, words: &str) {
        self.said += words;
    }
}
impl Scene for Cards {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column>
            for title in ["one", "two"] {
                <Card title={title}>
                    <button @press={self.say(title)}>"Say {title}"</button>
                </Card>
            }
            <Choice words="Three" @press={self.say("three")} />
            "said {self.said}"
        </column>);
    }
}

it!("puts what stands inside a component where its slot is", {
    start(Cards::default());
    see("[one]");
    see("Say one");
    press(DOWN);
    press(A);
    press(DOWN);
    press(A);
    see("said twothree");
});

/// Shows a wide button above two narrow ones, and one that can be disabled.
#[derive(Default)]
struct Mixed {
    open: bool,
}
impl Scene for Mixed {
    fn view(&mut self, ui: &mut Ui) {
        let at = ui.focused();
        view!(ui, <column>
            <button>"wide"</button>
            <row><button class="flex-1">"left"</button><button class="flex-1" autofocus>"right"</button></row>
            <button disabled={!self.open}>"door"</button>
            <button @press={self.open = true}>"key"</button>
            "at {at}"
        </column>);
    }
}

it!("goes straight before it goes to the side", {
    start(Mixed::default());
    see("at 2");
    press(LEFT);
    wait(1);
    see("at 1");
});

it!("stays where it is when something before it is switched on", {
    start(Mixed::default());
    press(DOWN);
    press(A);
    wait(1);
    see("at 4");
    press(UP);
    wait(1);
    see("at 3");
});

it!("lays a stack on top of each other", {
    show!(<stack><space name="below" class="h-10" /><space name="above" class="h-4" /></stack>);
    expect(found("below").1).to_be(0);
    expect(found("above").1).to_be(0);
});

struct Long;
impl Scene for Long {
    fn view(&mut self, ui: &mut Ui) {
        let at = ui.focused();
        view!(ui, <column>
            <column name="list" class="h-[100] overflow-y-auto">
                for row in 0..10 {
                    <button class="h-[20]">"row {row}."</button>
                }
            </column>
            <button>"below"</button>
            "at {at}"
        </column>);
    }
}

it!("keeps a list where it is when the focus leaves it", {
    start(Long);
    press(UP); // from the first to the last
    wait(1);
    see("at 10");
    press(UP);
    wait(1);
    see("at 4"); // the last row that is in view
    see("row 4.");
    for _ in 0..5 {
        press(DOWN);
    }
    see("row 9.");
    dont_see("row 4.");
    press(DOWN);
    wait(1);
    see("at 10");
    see("row 9.");
    dont_see("row 4.");
});

/// Asks for an element in every frame. A press of A shows it.
#[derive(Default)]
struct Meter {
    is_open: bool,
}
impl Scene for Meter {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column>
            <space name="score" class="h-8" />
            if self.is_open {
                <space name="meter" class="h-8" />
            }
            <button @press={self.is_open = !self.is_open}>"Open"</button>
        </column>);
    }
    fn draw(&self) {
        if self.is_open {
            element_rect("meter");
        }
    }
}

fn logged() -> Vec<String> {
    crate::sys::console(|c| c.log.clone())
}

#[cfg(debug_assertions)]
it!("logs once that an element is not there, with the names that are", {
    struct Wrong;
    impl Scene for Wrong {
        fn view(&mut self, ui: &mut Ui) {
            view!(ui, <column><space name="bars" class="h-8" /><space /><space name="score" class="h-8" /></column>);
        }
        fn draw(&self) {
            element_rect("bar");
        }
    }
    start(Wrong);
    (0..5).for_each(|_| wait(1));
    expect(logged()).to_be(vec![
        "element_rect found no element with the name \"bar\". The names on the screen are: \"bars\", \"score\""
            .to_string(),
    ]);
});
it!("logs nothing in the one frame between a press and the view that it changes", {
    start(Meter::default());
    for _ in 0..3 {
        hold(A); // opens or closes it
        (0..5).for_each(|_| wait(1)); // `wait` draws once, at its end
        release(A);
        (0..5).for_each(|_| wait(1));
    }
    expect(found("meter").3).to_be(32);
    expect(logged()).to_be(Vec::<String>::new());
});
