//! Shows what a real console does to a game: slow frames, the Reset button, an open disc lid, a model with many faces. tool/check_console.py runs this program, presses the buttons and reads the results.
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use porpoise::{
    prelude::*,
    save::{CardStatus, card_status},
    sys::argument,
};

assets!();
scenes!(Check);

unsafe extern "C" {
    fn eng_microseconds() -> u64;
    fn PAD_SetSamplingCallback(call: extern "C" fn()) -> usize;
    fn SYS_Report(words: *const core::ffi::c_char, ...);
    fn atexit(call: extern "C" fn()) -> i32;
}

/// Runs when the program ends normally, and not after a crash. It cannot use `log!`, which waits for the next frame.
extern "C" fn at_the_end() {
    unsafe { SYS_Report(c"check ends\n".as_ptr()) };
}

/// Numbers that the script on the Mac reads from the console's memory. The log cannot give them, because it waits while a card is busy.
macro_rules! numbers {
    ($($name:ident)*) => { $(#[unsafe(no_mangle)] #[allow(non_upper_case_globals)] static $name: AtomicU32 = AtomicU32::new(0);)* };
}
numbers!(check_updates check_real_presses check_presses check_files check_bytes check_save check_kept);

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
    is_behind: bool,
}

impl Scene for Check {
    fn enter(&mut self) {
        self.what = argument("what");
        self.slow = argument("slow").parse().unwrap_or(0);
        check_kept.store(load("kept", 0), Relaxed);
        if self.what == "presses" {
            unsafe { PAD_SetSamplingCallback(count_real_presses) };
        }
        unsafe { atexit(at_the_end) };
        log!("check begins");
    }

    fn update(&mut self) {
        self.updates += 1;
        check_updates.store(self.updates, Relaxed);
        match &*self.what {
            "speed" => self.speed(),
            "rumble" => self.rumble(),
            "repeat" => self.repeat(),
            "presses" if just_pressed(A) => add_one(&check_presses),
            "lid" => self.lid(),
            "model" => self.is_behind |= just_pressed(A),
            "quit" if self.updates == 60 => {
                save("kept", 1);
                porpoise::scene::quit();
            }
            _ => {}
        }
    }

    fn draw(&self) {
        if self.what == "model" {
            return self.model();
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

    fn repeat(&mut self) {
        if menu_x() != 0 {
            log!("menu step at {}", self.updates);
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
