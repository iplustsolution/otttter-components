use std::cell::Cell;

use super::see::{clean, clear};
use crate::kit::number;

thread_local! {
    static LAST: Cell<u32> = const { Cell::new(0) };
}

fn fresh() -> u32 {
    LAST.with(|last| {
        last.set(last.get().wrapping_add(1).max(1));
        last.get()
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    id: u32,
    all: Vec<(String, String)>,
}

impl Default for Entry {
    fn default() -> Entry {
        Entry { id: fresh(), all: Vec::new() }
    }
}

impl Entry {
    pub fn new() -> Entry {
        Entry::default()
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn get(&self, name: &str) -> &str {
        self.all.iter().find(|(key, _)| key == name).map_or("", |(_, value)| value)
    }

    pub fn number(&self, name: &str) -> f64 {
        Kept::read(self.get(name))
    }

    pub fn on(&self, name: &str) -> bool {
        Kept::read(self.get(name))
    }

    pub fn list(&self, name: &str) -> Vec<String> {
        Kept::read(self.get(name))
    }

    pub fn set(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        match self.all.iter_mut().find(|(key, _)| key == name) {
            Some((_, old)) => *old = value,
            None => self.all.push((name.into(), value)),
        }
    }

    pub fn with(mut self, name: &str, value: impl Into<String>) -> Entry {
        self.set(name, value);
        self
    }

    pub fn pairs(&self) -> &[(String, String)] {
        &self.all
    }

    pub fn is_empty(&self) -> bool {
        self.all.iter().all(|(_, value)| value.is_empty())
    }

    pub fn twin(&self) -> Entry {
        Entry { id: fresh(), all: self.all.clone() }
    }
}

impl<K: Into<String>, V: Into<String>, const N: usize> From<[(K, V); N]> for Entry {
    fn from(all: [(K, V); N]) -> Entry {
        Entry { id: fresh(), all: all.into_iter().map(|(key, value)| (key.into(), value.into())).collect() }
    }
}

impl<K: Into<String>, V: Into<String>> From<Vec<(K, V)>> for Entry {
    fn from(all: Vec<(K, V)>) -> Entry {
        Entry { id: fresh(), all: all.into_iter().map(|(key, value)| (key.into(), value.into())).collect() }
    }
}

pub fn entries<E: Into<Entry>>(all: impl IntoIterator<Item = E>) -> Vec<Entry> {
    all.into_iter().map(Into::into).collect()
}

pub trait Kept: Clone + PartialEq + 'static {
    fn read(text: &str) -> Self;
    fn write(&self) -> String;
}

impl Kept for String {
    fn read(text: &str) -> String {
        text.into()
    }
    fn write(&self) -> String {
        self.clone()
    }
}

impl Kept for bool {
    fn read(text: &str) -> bool {
        text == "true"
    }
    fn write(&self) -> String {
        if *self { "true".into() } else { String::new() }
    }
}

impl Kept for f64 {
    fn read(text: &str) -> f64 {
        text.trim().parse().unwrap_or(0.0)
    }
    fn write(&self) -> String {
        if self.fract() == 0.0 { number(*self) } else { self.to_string() }
    }
}

impl Kept for Vec<String> {
    fn read(text: &str) -> Vec<String> {
        text.split('\n').filter(|one| !one.is_empty()).map(Into::into).collect()
    }
    fn write(&self) -> String {
        self.join("\n")
    }
}

pub fn settled(all: &mut Vec<Entry>, least: usize) -> bool {
    let mut found = all.len() < least;
    while all.len() < least {
        all.push(Entry::new());
    }
    for at in 0..all.len() {
        let id = all[at].id;
        if id == 0 || all[..at].iter().any(|one| one.id == id) {
            all[at].id = fresh();
            found = true;
        }
    }
    found
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub entry: Option<Entry>,
    pub typed: Vec<(String, String)>,
    pub at: usize,
    pub count: usize,
    pub list: String,
}

impl Slot {
    pub fn get(&self, name: &str) -> String {
        self.entry.as_ref().map_or_else(String::new, |entry| entry.get(name).to_string())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pool {
    seats: Vec<(u32, u32)>,
    clock: u32,
}

impl Pool {
    pub fn new(size: usize) -> Pool {
        Pool { seats: vec![(0, 0); size], clock: 0 }
    }

    pub fn len(&self) -> usize {
        self.seats.len()
    }

    pub fn is_empty(&self) -> bool {
        self.seats.is_empty()
    }

    pub fn next(&self) -> Option<usize> {
        self.seats.iter().enumerate().filter(|(_, (id, _))| *id == 0).min_by_key(|(_, (_, left))| *left).map(|(at, _)| at)
    }

    pub fn seat(&mut self, all: &[Entry]) {
        self.clock = self.clock.wrapping_add(1);
        let clock = self.clock;
        for seat in self.seats.iter_mut().filter(|(id, _)| *id != 0) {
            if !all.iter().any(|entry| entry.id == seat.0) {
                *seat = (0, clock);
            }
        }
        for entry in all {
            if self.at(entry.id).is_none() {
                if let Some(at) = self.next() {
                    self.seats[at].0 = entry.id;
                }
            }
        }
    }

    pub fn at(&self, id: u32) -> Option<usize> {
        self.seats.iter().position(|(seat, _)| *seat == id && id != 0)
    }

    pub fn who(&self, at: usize) -> u32 {
        self.seats.get(at).map_or(0, |(id, _)| *id)
    }
}

pub fn blend(all: &[Entry], typed: Vec<(u32, String, String)>) -> Option<Vec<Entry>> {
    let mut next = all.to_vec();
    for (id, name, value) in typed {
        if let Some(entry) = next.iter_mut().find(|entry| entry.id == id && id != 0) {
            entry.set(&name, value);
        }
    }
    (next != all).then_some(next)
}

pub fn written(all: &[Entry]) -> String {
    all.iter().map(|entry| entry.all.iter().map(|(key, value)| format!("{}\t{}", clean(key), clean(value))).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\n")
}

pub fn recalled(text: &str) -> Vec<Entry> {
    text.split('\n')
        .map(|line| {
            let parts: Vec<String> = line.split('\t').map(clear).collect();
            Entry { id: fresh(), all: parts.chunks(2).filter(|pair| pair.len() == 2).map(|pair| (pair[0].clone(), pair[1].clone())).collect() }
        })
        .collect()
}
