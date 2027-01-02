//! Shows what a real console does to a game: slow frames, the Reset button, an open disc lid, a model with many faces. tool/check_console.py runs this program, presses the buttons and reads the results.
mod chip;
mod edges;
mod fast;
mod looks;
mod mixed;
mod sound;

use chip::Chip;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use edges::Edges;
use looks::Looks;
use porpoise::{
    performance::{count_pixels, frame_stats, log_slow_frames, overlap_frames, zone, zones},
    prelude::*,
    programs::{last_program, start_program, start_program_with_back_buttons},
    save::{CardStatus, card_status},
    sys::argument,
    task::spawn,
};
use sound::Sounds;

assets!();
scenes!(Check);

unsafe extern "C" {
    fn eng_microseconds() -> u64;
    fn PAD_SetSamplingCallback(call: extern "C" fn()) -> usize;
    fn SYS_Report(words: *const core::ffi::c_char, ...);
    fn atexit(call: extern "C" fn()) -> i32;
    fn SYS_RegisterResetFunc(info: *mut AtTheEnd);
    fn SYS_ResetButtonDown() -> u32;
}

/// `sys_resetinfo` of libogc2.
#[repr(C)]
struct AtTheEnd {
    links: [usize; 2],
    call: extern "C" fn(i32) -> i32,
    order: u32,
}
static mut AT_THE_END: AtTheEnd = AtTheEnd { links: [0; 2], call: tell_the_end, order: 0 };

/// Runs when the program ends in good order, from any thread, and not after a crash. libogc2 can call it several times. It cannot use `log!`, which waits for the next frame.
///
/// `exit` closes the log before libogc2 comes here, so `atexit` calls it too.
extern "C" fn tell_the_end(_: i32) -> i32 {
    static TOLD: AtomicU32 = AtomicU32::new(0);
    if TOLD.swap(1, Relaxed) == 0 {
        let down = RESET_AT.load(Relaxed);
        let waited = if down == 0 { 0 } else { milliseconds() - down };
        unsafe { SYS_Report(c"check ends, %d ms after Reset\n".as_ptr(), waited) };
    }
    1
}

extern "C" fn tell_the_exit() {
    tell_the_end(0);
}

/// When the Reset button went down for the first time, or 0.
static RESET_AT: AtomicU32 = AtomicU32::new(0);

/// Runs each time the console has read the controllers, also while the game is frozen.
extern "C" fn look_at_reset() {
    static WAS_DOWN: AtomicU32 = AtomicU32::new(0);
    let down = (unsafe { SYS_ResetButtonDown() } != 0) as u32;
    if down > WAS_DOWN.swap(down, Relaxed) && check_reset_presses.fetch_add(1, Relaxed) == 0 {
        RESET_AT.store(milliseconds(), Relaxed);
    }
}

fn milliseconds() -> u32 {
    unsafe { (eng_microseconds() / 1000) as u32 }
}

/// Numbers that the script on the Mac reads from the console's memory. The log cannot give them, because it waits while a card is busy.
macro_rules! numbers {
    ($($name:ident)*) => { $(#[unsafe(no_mangle)] #[allow(non_upper_case_globals)] static $name: AtomicU32 = AtomicU32::new(0);)* };
}
numbers!(check_updates check_real_presses check_presses check_files check_bytes check_save check_kept check_later check_frozen check_reset_presses);

const MOTOR: *const u32 = 0xCC00_6400 as *const u32; // the command for controller 1. Its last two bits are the motor
const CONTROLLER: *const u32 = 0xCC00_6404 as *const u32; // the last answer of controller 1. The top bit is an error
const A_IS_DOWN: u32 = 0x0100_0000;
const DRIVE: *mut u32 = 0xCC00_6000 as *mut u32; // the drive's registers: state, lid, three for the command, address, size, start
const OPEN_THE_LID: u32 = 0xE302_0000; // the drive's own command, which Dolphin obeys too
const WHOLE_LID: u32 = 0;
const DONE: u32 = 0x54; // the flags for finished work. Writing 1 clears a flag

/// `what` is the check, and `slow` is how many milliseconds each frame takes to draw.
#[derive(Default)]
struct Check {
    what: String,
    slow: u64,
    updates: u32,
    began: u64,
    shook: Option<u32>,
    file: Pending,
    written: Pending<()>,
    names: Pending<Vec<String>>,
    is_behind: bool,
    chip: Option<Chip>,
    sounds: Option<Sounds>,
    edges: Option<Edges>,
    looks: Option<Looks>,
    resets: u32,
    reset_at: Option<u32>,
}

impl Scene for Check {
    fn enter(&mut self) {
        self.what = argument("what");
        self.slow = argument("slow").parse().unwrap_or(0);
        check_kept.store(load("kept", 0), Relaxed);
        if self.what == "presses" {
            unsafe { PAD_SetSamplingCallback(count_real_presses) };
        }
        check_later.store(load("later", 0), Relaxed);
        if matches!(&*self.what, "reset" | "own_reset" | "frozen" | "frozen_save") {
            unsafe { PAD_SetSamplingCallback(look_at_reset) };
        }
        unsafe {
            SYS_RegisterResetFunc(&raw mut AT_THE_END);
            atexit(tell_the_exit);
        }
        self.chip = self.what.starts_with("chip").then(Chip::new);
        self.sounds =
            matches!(&*self.what, "sound" | "recovery" | "stall" | "once" | "mailbox" | "music").then(Sounds::new);
        self.edges = (self.what == "edges").then(Edges::new);
        self.looks = (self.what == "looks").then(Looks::new);
        overlap_frames(self.what.ends_with("overlap"));
        log_slow_frames(self.what == "log");
        count_pixels(self.what == "pixels");
        if self.what == "fast" {
            fast::compare();
        }
        log!("check begins");
    }

    fn update(&mut self) {
        self.updates += 1;
        check_updates.store(self.updates, Relaxed);
        match &*self.what {
            "speed" | "speed_overlap" => self.speed(),
            "rumble" => self.rumble(),
            "repeat" => self.repeat(),
            "presses" if just_pressed(A) => add_one(&check_presses),
            "beside" => self.beside(),
            "lid" => self.lid(),
            "chip" | "chip_overlap" => self.chip.iter_mut().for_each(Chip::update),
            "sound" => self.sounds.iter_mut().for_each(Sounds::update),
            "recovery" => self.sounds.iter_mut().for_each(Sounds::recovery),
            "mailbox" => self.sounds.iter_mut().for_each(Sounds::mailbox),
            "music" => self.sounds.iter_mut().for_each(Sounds::music),
            "once" => self.sounds.iter_mut().for_each(Sounds::one_shot),
            "stall" => self.sounds.iter_mut().for_each(Sounds::stall),
            "edges" => self.edges.iter_mut().for_each(Edges::update),
            "log" if self.updates == 180 => {
                let stats = frame_stats();
                log!("{} frames in a second, missed {}", stats.fps, stats.missed);
            }
            "pixels" if self.updates == 60 => {
                zones().iter().for_each(|zone| log!("{} has {} pixels", zone.name, zone.pixels))
            }
            "failed_work" if self.updates == 60 => drop(spawn(|| -> u32 { panic!("no result") })),
            "model" => self.is_behind |= just_pressed(A),
            "quit" if self.updates == 60 => {
                save("kept", 1u32);
                porpoise::scene::quit();
            }
            "own_reset" if self.reset_at.is_some_and(|at| milliseconds() - at > 5000) => {
                self.reset_at = None;
                log!("still runs 5 seconds after Reset");
            }
            "frozen" if self.updates == 60 => freeze(),
            "frozen_save" => self.freeze_while_saving(),
            "launcher" | "plain_launcher" if self.updates == 60 => match &*last_program() {
                "" if self.what == "launcher" => start_program_with_back_buttons("frozen.dol"),
                "" => start_program("frozen.dol"),
                other => log!("back from {other}"),
            },
            "launcher" if self.updates == 300 => log!("still runs after 300 updates"),
            _ => {}
        }
    }

    fn reset(&mut self) {
        if self.what != "own_reset" {
            return porpoise::scene::quit();
        }
        self.resets += 1;
        self.reset_at = Some(milliseconds());
        log!("the scene hears of Reset {}", self.resets);
    }

    fn describe(&self) -> String {
        format!("update {}", self.updates)
    }

    fn draw(&self) {
        if let Some(chip) = &self.chip {
            return chip.draw();
        }
        if let Some(looks) = &self.looks {
            return looks.draw();
        }
        if self.what == "mixed" {
            return mixed::draw_mixed();
        }
        if self.what == "model" {
            return self.model();
        }
        if self.what == "pixels" {
            return zone("a full screen", || rectangle(0, 0, 640, 480, BLUE));
        }
        title!(180, "Console check");
        center!(260, "{} {}", self.what, self.updates);
        let until = unsafe { eng_microseconds() } + self.slow * 1000;
        while unsafe { eng_microseconds() } < until {}
    }
}

impl Check {
    /// Shows one side of the model, and the other side after a press of A.
    fn model(&self) {
        let side = if self.is_behind { -1 } else { 1 };
        camera(Camera::new(vec3(2 * side, 2, 4 * side), vec3(0, 0, 0)));
        draw(BALL, vec3(0, 0, 0));
    }

    /// Logs how long 300 updates took by the console's clock. It must be five seconds.
    fn speed(&mut self) {
        let now = unsafe { eng_microseconds() };
        match self.updates {
            60 => self.began = now,
            360 => log!("300 updates took {} ms", (now - self.began) / 1000),
            _ => {}
        }
    }

    /// Logs for how many updates the motor really ran.
    fn rumble(&mut self) {
        let on = unsafe { MOTOR.read_volatile() } & 3 == 1;
        match self.shook {
            None if self.updates == 60 => rumble(1.0, 60),
            None if on => self.shook = Some(self.updates),
            Some(from) if !on && from > 0 => {
                log!("motor ran {} updates", self.updates - from);
                self.shook = Some(0);
            }
            _ => {}
        }
    }

    /// Freezes while one save is being written and a second one waits. The first is large, so that it takes many frames.
    fn freeze_while_saving(&mut self) {
        match self.updates {
            60 => {
                save("large", vec![7u8; 100_000]);
                save("kept", 1u32);
            }
            65 => save("later", 2u32),
            70 => {
                assert!(card_status() == CardStatus::Busy, "the save was written before the game froze");
                freeze();
            }
            _ => {}
        }
    }

    fn repeat(&mut self) {
        if menu_x() != 0 {
            log!("menu step at {}", self.updates);
        }
    }

    /// The same name is in several places, and each file is missing in one more of them.
    fn beside(&mut self) {
        match self.updates {
            60 => self.file = read_file("one.bin"),
            90 => self.file = read_file("two.bin"),
            105 => self.file = read_file("three.bin"),
            112 => self.file = read_file("four.bin"),
            120 => self.written = write_file("new.txt", b"new"),
            150 => self.names = read_folder(""),
            180 => self.written = write_file("notes/today/new.txt", b"new"),
            210 => self.file = read_file("notes/today/new.txt"),
            240 => self.written = write_file("one.bin/new.txt", b"new"),
            _ => {}
        }
        if let Some(result) = self.file.take() {
            log!("read {:?}", result.map(|bytes| bytes.len()));
        }
        if let Some(result) = self.written.take() {
            log!("wrote {result:?}");
        }
        if let Some(result) = self.names.take() {
            log!("names {result:?}");
        }
    }

    fn lid(&mut self) {
        match self.updates {
            60 => self.file = read_file("one.bin"),
            120 => {
                log!("lid opens");
                unsafe { open_lid() };
            }
            150 => self.file = read_file("two.bin"),
            180 => save("lid", 1),
            _ => {}
        }
        match self.file.take() {
            Some(Ok(bytes)) => {
                add_one(&check_files);
                check_bytes.store(bytes.len() as u32, Relaxed);
            }
            Some(Err(problem)) => log!("no file: {problem:?}"),
            None => {}
        }
        if self.updates > 185 && card_status() == CardStatus::Ready {
            check_save.store(1, Relaxed);
        }
    }
}

/// Never returns. It takes memory all the time, because the thread that writes a save needs the same lock.
fn freeze() {
    check_frozen.store(1, Relaxed);
    unsafe { SYS_Report(c"check freezes\n".as_ptr()) }; // lost while a card is busy
    loop {
        core::hint::black_box(Vec::<u8>::with_capacity(100));
    }
}

/// Runs each time the console has read the controller, also during a slow frame. libogc2 has the answer by then, so reading it again takes nothing from the game.
extern "C" fn count_real_presses() {
    static DOWN: AtomicU32 = AtomicU32::new(0);
    let answer = unsafe { CONTROLLER.read_volatile() };
    if answer >> 31 != 0 {
        return;
    }
    let down = answer & A_IS_DOWN;
    if down > DOWN.swap(down, Relaxed) {
        add_one(&check_real_presses);
    }
}

fn add_one(number: &AtomicU32) {
    number.store(number.load(Relaxed) + 1, Relaxed);
}

/// Opens the lid without telling libogc2, as when the player does it.
unsafe fn open_lid() {
    unsafe {
        let state = DRIVE.read_volatile();
        DRIVE.write_volatile(WHOLE_LID);
        DRIVE.add(2).write_volatile(OPEN_THE_LID);
        DRIVE.add(7).write_volatile(1);
        while DRIVE.add(7).read_volatile() & 1 != 0 {}
        DRIVE.write_volatile(DONE);
        DRIVE.write_volatile(state & !DONE);
    }
}
