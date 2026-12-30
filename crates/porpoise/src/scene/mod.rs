//! Write the screens of your game, and move between them.
//!
//! Several scenes can be open on top of each other. Porpoise updates only the one on top.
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
pub(crate) use stage::{begin, draw_all, press_reset, update_once};
pub use still::Still;

use crate::{menu::Menu, save::Label, state::state, sys, view::Ui};
use alloc::{boxed::Box, string::String};
use core::any::Any;
use stage::{Change, Layer};

/// One screen of a game, such as a title, a level or a pause menu.
///
/// Implement it for a struct that holds the state of the screen. Every function is optional.
///
/// # Examples
/// ```ignore
/// #[derive(Default)]
/// struct Play {
///     ship: Vec2,
/// }
///
/// impl Scene for Play {
///     fn update(&mut self) {
///         self.ship += stick() * 5;
///     }
///
///     fn draw(&self) {
///         draw(SHIP, self.ship);
///     }
/// }
/// ```
pub trait Scene: Any {
    /// Runs once, when the scene opens, before its first `update` and `draw`.
    fn enter(&mut self) {}
    /// Runs when the scene that was open on top of this one closes.
    fn resume(&mut self) {}
    /// Changes the state of the scene. Porpoise calls it 60 times a second, on every TV.
    ///
    /// It does not run while another scene is on top. When the game draws fewer than 60 frames a second, it runs several times before a frame. Below 10 frames a second, the game slows down.
    fn update(&mut self) {}
    /// Draws the scene, once for each frame. It cannot change the scene.
    fn draw(&self) {}
    /// Describes the screen with tags and classes: `view!(ui, <column>…</column>)`.
    ///
    /// Porpoise calls it after each `update`, and draws the result below what `draw` draws.
    fn view(&mut self, ui: &mut Ui) {
        let _ = ui;
    }
    /// Adds the rows of a menu: `if menu.button("Play") { … }`.
    ///
    /// Porpoise calls it after each `update`, and draws the menu on top of what `draw` draws.
    fn menu(&mut self, menu: &mut Menu) {
        let _ = menu;
    }
    /// Returns text about the scene for the log of slow frames.
    ///
    /// Give what helps to repeat the situation, such as the position of the hero and the number of enemies. Porpoise calls it only after a frame that came too late. See [`log_slow_frames`](crate::performance::log_slow_frames).
    fn describe(&self) -> String {
        String::new()
    }
    /// Decides what the Reset button does. Without this function, Reset ends the program with [`quit`].
    ///
    /// Porpoise calls it once for each press, on the scene on top, before `update`. In a program that a launcher started with [`start_program_with_back_buttons`](crate::programs::start_program_with_back_buttons), holding START and Z for 0.75 seconds does the same. During a fade, the call waits for the new scene. If this function changes the scene, `update` does not run on the old one again.
    ///
    /// If the game does not come to its next frame within two seconds, Porpoise does not call this function and ends the program. After a crash, Reset always ends the program.
    ///
    /// # Examples
    /// ```ignore
    /// struct Title;
    /// impl Scene for Title {}
    ///
    /// struct Play;
    /// impl Scene for Play {
    ///     fn reset(&mut self) {
    ///         go(Title);
    ///     }
    /// }
    /// ```
    fn reset(&mut self) {
        quit();
    }
    /// Returns `true` to keep the scene below visible, as for a pause menu. The default is `false`.
    fn is_overlay(&self) -> bool {
        false
    }
}

/// Closes every open scene and opens this one.
///
/// The change happens after the current `update`, so the code after the call still runs. To come back later, use [`open`].
pub fn go(scene: impl Scene) {
    change(Change::Go(Layer::of(scene)));
}
/// Closes every open scene and opens this one, with a fade to black and back.
///
/// Each half takes 15 updates (0.25 seconds). The old scene stops while the screen goes dark. A second call during that time does nothing.
pub fn fade_to(scene: impl Scene) {
    change(Change::Fade(Layer::of(scene)));
}
/// Opens a scene on top of the current one, after this `update`.
///
/// The scene below keeps its state and is not updated until [`close`]. It stays visible if the new scene returns `true` from [`Scene::is_overlay`].
pub fn open(scene: impl Scene) {
    change(Change::Open(Layer::of(scene)));
}
/// Closes the scene on top, after this `update`. The scene below goes on.
///
/// Porpoise then calls [`Scene::resume`] of the scene below. If only one scene is open, `close` does nothing.
pub fn close() {
    change(Change::Close);
}
fn change(change: Change) {
    state().stage.changes.push(change);
}

/// Ends the program, after everything that was saved is on the memory card.
///
/// A program that a launcher made with Porpoise started goes back to that launcher. The Reset button does the same, unless the scene has its own [`Scene::reset`]. In a test, `quit` fails the test.
pub fn quit() {
    crate::save::finish();
    sys::quit()
}

/// Returns `true` in one of every `updates` updates: `every(60)` is once a second.
///
/// 0 counts as 1, which is every update. All calls with the same number are `true` in the same update.
pub fn every(updates: u32) -> bool {
    state().stage.updates.is_multiple_of(updates.max(1))
}

/// Returns the number of updates since the game started, 60 for each second.
///
/// The count goes on when the scene changes.
pub fn update_count() -> u32 {
    state().stage.updates
}

pub struct Scenes {
    pub entries: &'static [Entry],
    pub label: Label,
}

/// One scene of `scenes!`: its name, how to create it, and how to keep its values after a live change.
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

/// Lists the scenes of the game, first the one that it starts with: `scenes!(Title, Play);`.
///
/// Write it once, in `lib.rs`. Each scene in the list needs `Default`. Leave out a scene that needs a value to start: open it with [`go`] or [`open`]. During `porpoise dev`, only scenes in the list keep their state when the code changes.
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

    /// Counts its updates and the presses of Reset. `leaves` is what Reset does after that.
    #[derive(Default)]
    struct Round {
        updates: u32,
        resets: u32,
        is_on_top: bool,
        leaves: Option<fn()>,
    }
    impl Scene for Round {
        fn update(&mut self) {
            self.updates += 1;
        }
        fn reset(&mut self) {
            self.resets += 1;
            if let Some(leave) = self.leaves {
                leave();
            }
        }
        fn is_overlay(&self) -> bool {
            self.is_on_top
        }
    }

    /// Runs the code, which must call `quit`. A test then stops with a message.
    #[track_caller]
    fn expect_quit(code: impl FnOnce()) {
        let problem =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(code)).expect_err("the program did not end");
        let words = problem.downcast_ref::<&str>().copied().unwrap_or_default();
        assert!(words.contains("`quit()` was called"), "the program stopped with another message: {words}");
    }

    it!("ends the program on Reset when the scene has no answer of its own", {
        start(Below::default());
        expect_quit(press_reset);
    });
    it!("lets the scene answer Reset, once for each press, and goes on", {
        for updates in 1..=3 {
            start(Round::default());
            updates_per_frame(updates);
            press_reset();
            wait(30);
            expect((updates, current_scene::<Round>().resets)).to_be((updates, 1));
            press_reset();
            expect((updates, current_scene::<Round>().resets)).to_be((updates, 2));
        }
    });
    it!("changes the scene on Reset, without another update of the old one", {
        struct Restless;
        impl Scene for Restless {
            fn update(&mut self) {
                open(Above);
            }
            fn reset(&mut self) {
                go(Second::default());
            }
        }
        start(Restless);
        press_reset();
        see("entered");
        expect(open_pages()).to_be(1);
    });
    it!("tells only the scene on top about Reset", {
        start(Round::default());
        open(Round { is_on_top: true, leaves: Some(close), ..Round::default() });
        wait(1);
        press_reset();
        expect(open_pages()).to_be(1);
        expect(current_scene::<Round>().resets).to_be(0);
        press_reset();
        expect(current_scene::<Round>().resets).to_be(1);
    });
    it!("keeps a press of Reset during a fade for the new scene", {
        start(Round::default());
        fade_to(Round { leaves: Some(|| fade_to(Second::default())), ..Round::default() });
        wait(5);
        press_reset();
        expect(current_scene::<Round>().leaves.is_none()).to_be(true);
        wait(60);
        expect(scene_name()).to_be("Second");
    });
    it!("ends the program on Reset after a crash, also when the scene has its own answer", {
        start(Round::default());
        crate::state::state().stage.trouble = Some("index out of bounds".into());
        expect_quit(press_reset);
        expect(current_scene::<Round>().resets).to_be(0);
    });
    it!("answers Reset while the game asks about another save", {
        start(Round { leaves: Some(|| go(Second::default())), ..Round::default() });
        insert_other_card("best", 50);
        save("best", 1);
        wait(3);
        let before = current_scene::<Round>().updates;
        wait(3);
        expect(current_scene::<Round>().updates).to_be(before); // the question is open
        press_reset();
        see("entered");
    });
}
