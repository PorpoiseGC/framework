use crate::{prelude::*, testing::*};

fn found(name: &str) -> (i32, i32, i32, i32) {
    let Area { x, y, width, height } = area(name);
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
