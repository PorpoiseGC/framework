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
    let slot = what.starts_with('B') as usize;
    Job::with(console(|c| {
        if !matches!(work, CardWork::List) {
            c.card_work.push(format!("{work:?} {what}"));
            if let Some(why) = c.card_work_fails {
                return Err(why);
            }
        }
        let file = &what[1..];
        match work {
            CardWork::List => {}
            CardWork::Delete => {
                card_in(&mut c.cards, slot)?.take(file)?;
            }
            CardWork::Copy => {
                let line = card_in(&mut c.cards, slot)?.find(file)?;
                card_in(&mut c.cards, 1 - slot)?.add(file, line)?;
            }
        }
        Ok(card_in(&mut c.cards, slot)?.text().into_bytes())
    }))
}

fn card_in(cards: &mut [Option<PretendCard>; 2], slot: usize) -> Result<&mut PretendCard, NoFile> {
    cards[slot].as_mut().ok_or(NoFile::NoCard)
}

/// A whole memory card. `files` has the lines that the engine would write: game, name, blocks, title and comment, with tabs between.
pub struct PretendCard {
    pub blocks: u32,
    pub free: u32,
    pub files: Vec<String>,
}

impl PretendCard {
    /// `file` is the game and the name in one piece.
    fn at(&self, file: &str) -> Result<usize, NoFile> {
        self.files.iter().position(|line| is_line_of(line, file)).ok_or(NoFile::Missing)
    }
    fn find(&self, file: &str) -> Result<String, NoFile> {
        Ok(self.files[self.at(file)?].clone())
    }
    fn take(&mut self, file: &str) -> Result<(), NoFile> {
        let line = self.files.remove(self.at(file)?);
        self.free += blocks_in(&line);
        Ok(())
    }
    fn add(&mut self, file: &str, line: String) -> Result<(), NoFile> {
        if self.at(file).is_ok() {
            return Err(NoFile::ThereAlready);
        }
        self.free = self.free.checked_sub(blocks_in(&line)).ok_or(NoFile::Full)?;
        self.files.push(line);
        Ok(())
    }
    fn text(&self) -> String {
        format!("{}\t{}\n{}", self.blocks, self.free, self.files.join("\n"))
    }
}

fn is_line_of(line: &str, file: &str) -> bool {
    line.split('\t').take(2).collect::<String>() == file
}

fn blocks_in(line: &str) -> u32 {
    line.split('\t').nth(2).and_then(|blocks| blocks.parse().ok()).unwrap_or(0)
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
