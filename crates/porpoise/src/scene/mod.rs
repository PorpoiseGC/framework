//! Scenes: the title, the game, the pause menu. One is on top, and only that one is updated.
mod reload;
mod run;
mod screen_words;
mod stage;
mod still;

pub use run::run;
pub use screen_words::ScreenWords;
#[cfg(not(watched))]
pub(crate) use screen_words::note as note_words;
pub use stage::Stage;
#[cfg(watched)]
pub(crate) use stage::{begin, draw_all, update_once};
pub use still::Still;

use crate::{menu::Menu, save::Label, state::state, sys, view::Ui};
use alloc::boxed::Box;
use core::any::Any;
use stage::{Change, Layer};

/// A screen of the game. `update` runs 60 times for each second of play, on every TV; `draw` shows the result.
pub trait Scene: Any {
    /// Once, when the scene opens.
    fn enter(&mut self) {}
    /// The scene that was open on top of this one has closed.
    fn resume(&mut self) {}
    /// Decides what happens, 60 times for each second of play.
    fn update(&mut self) {}
    /// Shows it. It cannot change the scene.
    fn draw(&self) {}
    /// What is on the screen, when it is described and not drawn: `view!(ui, <column>…</column>)`. `draw` comes on top of it.
    fn view(&mut self, ui: &mut Ui) {
        let _ = ui;
    }
    /// The rows of a menu, if this scene has one: `if menu.button("Play") { … }`.
    fn menu(&mut self, menu: &mut Menu) {
        let _ = menu;
    }
    /// See-through scenes, such as a pause menu, are drawn over the one below.
    fn is_overlay(&self) -> bool {
        false
    }
}

/// Goes to another scene, after this update. What was open before is gone.
pub fn go(scene: impl Scene) {
    change(Change::Go(Layer::of(scene)));
}
/// The same, but the picture goes dark in between.
pub fn fade_to(scene: impl Scene) {
    change(Change::Fade(Layer::of(scene)));
}
/// Opens a scene on top. The one below waits.
pub fn open(scene: impl Scene) {
    change(Change::Open(Layer::of(scene)));
}
/// Closes the scene on top, and the one below goes on.
pub fn close() {
    change(Change::Close);
}
fn change(change: Change) {
    state().stage.changes.push(change);
}

/// Ends the program, and goes back to where it was started from. What was saved is on the memory card by then. The Reset button does the same.
pub fn quit() {
    crate::save::finish();
    sys::quit()
}

/// True once in so many updates: `every(60)` is once a second.
pub fn every(updates: u32) -> bool {
    state().stage.updates.is_multiple_of(updates.max(1))
}

/// How many updates there have been.
pub fn update_count() -> u32 {
    state().stage.updates
}

pub struct Scenes {
    pub entries: &'static [Entry],
    pub label: Label,
}

/// One line of `scenes!`: a name, how to start it, and how to pick it up again after new code arrived.
pub struct Entry {
    pub name: &'static str,
    pub size: usize,
    pub start: fn() -> Box<dyn Scene>,
    pub adopt: unsafe fn(*mut ()) -> Box<dyn Scene>,
}

impl Scenes {
    fn find(&self, name: &str) -> Option<&'static Entry> {
        self.entries.iter().find(|entry| entry.name == name)
    }
}

/// The list of scenes; the first one is where the game starts. Each needs `Default` or `#[derive(Default)]`.
#[macro_export]
macro_rules! scenes {
    ($($scene:ident),+ $(,)?) => {
        #[unsafe(no_mangle)]
        pub static game_scenes: $crate::scene::Scenes = $crate::scene::Scenes {
            label: $crate::save::Label {
                file: ::core::env!("CARGO_PKG_NAME"),
                title: ::core::env!("CARGO_PKG_NAME"),
                icon: CARD_ICON,
            },
            entries: &[$($crate::scene::Entry {
                name: ::core::stringify!($scene),
                size: ::core::mem::size_of::<$scene>(),
                start: || $crate::prelude::Box::new(<$scene as ::core::default::Default>::default()),
                adopt: |old| unsafe { $crate::prelude::Box::from_raw(old as *mut $scene) },
            }),+],
        };
    };
}

#[cfg(test)]
mod tests {

    use crate::{prelude::*, testing::*};

    #[derive(Default)]
    struct Second {
        ready: bool,
    }
    impl Scene for Second {
        fn enter(&mut self) {
            self.ready = true;
        }
        fn menu(&mut self, menu: &mut Menu) {
            menu.text(if self.ready { "ready" } else { "asked too early" });
        }
        fn draw(&self) {
            crate::text!(0, 0, "{}", if self.ready { "entered" } else { "drawn too early" });
        }
    }
    #[derive(Default)]
    struct Below {
        came_back: u32,
    }
    impl Scene for Below {
        fn resume(&mut self) {
            self.came_back += 1;
        }
        fn draw(&self) {
            crate::text!(0, 0, "came back {}", self.came_back);
        }
    }
    struct Above;
    impl Scene for Above {
        fn update(&mut self) {
            close();
        }
        fn draw(&self) {}
    }

    it!("tells a scene when the one above it has closed", {
        start(Below::default());
        see("came back 0");
        open(Above);
        wait(3);
        see("came back 1");
    });

    struct First;
    impl Scene for First {
        fn update(&mut self) {
            go(Second::default());
        }
        fn draw(&self) {}
    }

    #[derive(Default)]
    struct Pages;
    impl Scene for Pages {
        fn update(&mut self) {
            if just_pressed(A) {
                open(Pages);
            }
            if just_pressed(B) {
                close();
            }
        }
        fn draw(&self) {}
    }
    fn open_pages() -> usize {
        crate::state::state().stage.layers.len()
    }

    it!("opens and closes one scene for one press, also in a slow game", {
        for updates in 1..=3 {
            start(Pages);
            updates_per_frame(updates);
            press(A);
            press(A);
            expect((updates, open_pages())).to_be((updates, 3));
            press(B);
            expect((updates, open_pages())).to_be((updates, 2));
        }
    });

    struct Words(&'static str, bool);
    impl Scene for Words {
        fn is_overlay(&self) -> bool {
            self.1
        }
        fn draw(&self) {
            crate::text!(0, 0, "{}", self.0);
        }
    }

    it!("draws the scenes below an overlay, down to the first that covers everything", {
        start(Words("bottom", false));
        open(Words("middle", false));
        open(Words("first overlay", true));
        open(Words("second overlay", true));
        wait(1);
        dont_see("bottom");
        expect(screen()).to_be("  middle\n  first overlay\n  second overlay");
    });
    it!("does not draw the scene below one that covers everything", {
        start(Words("bottom", false));
        see("bottom");
        open(Words("top", false));
        wait(1);
        see("top");
        dont_see("bottom");
    });

    #[derive(Default)]
    struct Fading {
        updates: i32,
    }
    impl Scene for Fading {
        fn update(&mut self) {
            self.updates += 1;
            if self.updates == 3 {
                fade_to(Second::default());
            }
        }
        fn draw(&self) {
            crate::text!(0, 0, "first scene");
        }
    }

    it!("holds the old scene while it fades out, and then shows the next one", {
        start(Fading::default());
        wait(17);
        see("first scene");
        expect(current_scene::<Fading>().updates).to_be(3);
        wait(1);
        see("entered");
        expect(scene_name()).to_be("Second");
    });

    it!("enters a scene before it is drawn or asked for its menu", {
        start(Second::default());
        see("entered");
        see("ready");

        start(First);
        wait(1);
        see("entered");
        see("ready");
    });
}
