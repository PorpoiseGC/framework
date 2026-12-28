//! Pretend cards and files. They answer at the third question, so that a game has to wait for them as on the console.
use super::console;
use crate::{
    files::NoFile,
    save::{Card, Label},
    sys::{CardWork, FileWork},
};
use std::{
    cell::Cell,
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};

type Answer = Result<Vec<u8>, NoFile>;

pub struct Job {
    questions: Cell<u8>,
    answer: Answer,
}
impl Job {
    fn with(answer: Answer) -> Job {
        Job { questions: Cell::new(3), answer }
    }
}

pub fn card_read(_: &Label, into: &mut Vec<u8>) -> Card {
    console(|c| match c.card_state {
        Card::Fine if c.card.is_empty() => Card::NoSave,
        Card::Fine => {
            into.extend(&c.card);
            Card::Fine
        }
        other => other,
    })
}

pub fn card_write(_: &Label, data: &[u8], anyway: bool) {
    console(|c| {
        c.card_answer = if c.card_state == Card::Damaged && anyway { Card::Fine } else { c.card_state };
        if c.card_answer == Card::Fine {
            c.card_state = Card::Fine;
            c.card = data.to_vec();
        }
    })
}

pub fn card_state() -> Card {
    console(|c| c.card_answer)
}

pub fn card_start(work: CardWork, what: &str) -> Job {
    Job::with(console(|c| match work {
        CardWork::List => c.cards[what.starts_with('B') as usize].clone().ok_or(NoFile::NoCard),
        CardWork::Copy | CardWork::Delete => {
            c.card_work.push(format!("{work:?} {what}"));
            Ok(Vec::new())
        }
    }))
}
pub fn fetch_start(address: &str) -> Job {
    Job::with(console(|c| c.web.get(address).cloned().ok_or(NoFile::Missing)))
}
pub fn file_start(work: FileWork, path: &str, data: &[u8]) -> Job {
    Job::with(console(|c| {
        let files = c.files.as_mut().ok_or(NoFile::NoCard)?;
        match work {
            FileWork::Read => files.get(path).cloned().ok_or(NoFile::Missing),
            FileWork::ReadPart => files.get(path).map(|all| part(all, data)).ok_or(NoFile::Missing),
            FileWork::List => list(files, path),
            FileWork::Write => {
                files.insert(path.to_string(), data.to_vec());
                Ok(Vec::new())
            }
        }
    }))
}
pub fn file_state(job: &Job) -> Option<Answer> {
    job.questions.set(job.questions.get().saturating_sub(1));
    (job.questions.get() == 0).then(|| job.answer.clone())
}

/// `range` holds two numbers of four bytes: from where, and how much.
fn part(all: &[u8], range: &[u8]) -> Vec<u8> {
    let number = |bytes: &[u8]| u32::from_ne_bytes(bytes.try_into().unwrap()) as usize;
    let from = number(&range[..4]).min(all.len());
    let to = (from + number(&range[4..])).min(all.len());
    all[from..to].to_vec()
}
fn list(files: &BTreeMap<String, Vec<u8>>, folder: &str) -> Answer {
    let folder = folder.trim_end_matches('/');
    let start = if folder.is_empty() { String::new() } else { format!("{folder}/") };
    let inside = files.keys().filter_map(|path| path.strip_prefix(&start));
    let mut names: Vec<&str> = inside.filter_map(|path| path.split_inclusive('/').next()).collect();
    names.dedup();
    if names.is_empty() { Err(NoFile::Missing) } else { Ok(names.join("\n").into_bytes()) }
}

pub fn start_program(path: &str) {
    console(|c| c.started = Some(path.into()));
}
pub fn last_program() -> String {
    console(|c| c.last_program.clone())
}
