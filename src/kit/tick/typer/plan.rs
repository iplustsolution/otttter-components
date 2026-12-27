use std::collections::BTreeSet;

use crate::kit::color::math::short;
use crate::kit::shine::cut::{joined, letters, pieces, words};
use crate::kit::tick::{part, Kid, Part};
use crate::look::{cx, hash};

const NEAR: [(&str, &str); 26] = [
    ("a", "s"), ("b", "v"), ("c", "x"), ("d", "f"), ("e", "r"), ("f", "g"), ("g", "h"), ("h", "j"), ("i", "o"), ("j", "k"), ("k", "l"), ("l", "k"), ("m", "n"),
    ("n", "m"), ("o", "p"), ("p", "o"), ("q", "w"), ("r", "t"), ("s", "d"), ("t", "y"), ("u", "i"), ("v", "b"), ("w", "e"), ("x", "c"), ("y", "u"), ("z", "x"),
];
const CHUNK: usize = 12;
const ROOM: usize = 700;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Letter,
    Word,
    Line,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub time: f64,
    pub rest: f64,
    pub slip: bool,
    pub ends: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Typist {
    pub unit: Unit,
    pub pace: f64,
    pub steady: bool,
    pub cues: bool,
    pub slips: bool,
    pub voiced: bool,
    pub beats: Vec<Beat>,
    pub said: String,
    pub starts: BTreeSet<usize>,
    pub longest: usize,
    pub marks: Vec<(usize, String, usize)>,
    speed: f64,
    wait: f64,
}

fn pause(word: &str) -> f64 {
    match word.trim_end_matches(['"', '\'', ')', '”', '’', '»']).chars().last() {
        Some('.' | '!' | '?' | '…' | '。' | '！' | '？' | '।' | '؟') => 8.0,
        Some(',' | ';' | ':' | '،' | '，' | '、' | '–' | '—') => 4.0,
        _ => 0.0,
    }
}

fn cue(text: &str) -> Option<(Result<f64, f64>, usize)> {
    let rest = text.strip_prefix('^')?;
    let quick = rest.strip_prefix('x');
    let digits = quick.unwrap_or(rest);
    let long = digits.find(|c: char| !c.is_ascii_digit() && !(quick.is_some() && c == '.')).unwrap_or(digits.len());
    let value: f64 = digits[..long].parse().ok()?;
    let size = text.len() - digits.len() + long;
    Some((if quick.is_some() { Err(value.clamp(0.1, 20.0)) } else { Ok(value.min(60_000.0)) }, size))
}

impl Typist {
    pub fn new(unit: Unit, pace: f64) -> Typist {
        Typist { unit, pace, steady: false, cues: false, slips: false, voiced: false, beats: Vec::new(), said: String::new(), starts: BTreeSet::new(), longest: 1, marks: Vec::new(), speed: 1.0, wait: 0.0 }
    }

    pub fn rest(&mut self, time: f64) {
        match self.beats.last_mut() {
            Some(beat) => beat.rest += time,
            None => self.wait += time,
        }
    }

    pub fn turn(&mut self) {
        self.said.push(' ');
        self.rest(if self.steady { 0.0 } else { self.pace * 6.0 });
    }

    fn beat(&mut self, size: f64, seed: &str) -> usize {
        let lively = if self.steady { 1.0 } else { 0.72 + f64::from(hash(&format!("{seed}{}", self.beats.len())) % 60) / 100.0 };
        self.beats.push(Beat { time: self.pace * size * lively / self.speed, rest: 0.0, slip: false, ends: false });
        self.beats.len() - 1
    }

    pub fn whole<N>(&mut self, class: &str, text: &str, time: f64) -> Part<N> {
        let at = self.beats.len();
        self.beats.push(Beat { time, rest: 0.0, slip: false, ends: true });
        self.starts.insert(at);
        self.said.push_str(text);
        self.marks.push((at, text.trim().to_string(), self.said.len()));
        part("span", format!("w{at}")).add(part("i", class).say(text))
    }

    pub fn step(&mut self, time: f64, rest: f64) -> usize {
        let at = self.beats.len();
        self.beats.push(Beat { time, rest, slip: false, ends: true });
        self.starts.insert(at);
        at
    }

    pub fn bit(&mut self, from: usize) -> String {
        if self.beats.len() == from {
            self.step(self.pace * 2.0, 0.0);
        }
        self.voiced = true;
        self.starts.insert(from);
        format!("ot-tw-bit w{from}")
    }

    pub fn voice<N>(&mut self, text: &str) -> Vec<Kid<N>> {
        self.voiced = true;
        let from = self.said.len();
        let kids = self.cut(text, "");
        let said = &self.said[from..];
        if said.trim().is_empty() {
            return kids;
        }
        vec![Kid::Part(part("span", "sr-only ot-tw-said").say(said)), Kid::Part(part("span", "").set("aria-hidden", "true").all(kids))]
    }

    pub fn cut<N>(&mut self, text: &str, class: &str) -> Vec<Kid<N>> {
        if !self.cues {
            return self.cut_bare(text, class);
        }
        let mut out = Vec::new();
        let mut from = 0;
        for (at, _) in text.match_indices('^') {
            if let Some((deed, size)) = cue(&text[at..]).filter(|_| at >= from) {
                out.extend(self.cut_bare(&text[from..at], class));
                match deed {
                    Ok(time) => self.rest(time),
                    Err(speed) => self.speed = speed,
                }
                from = at + size;
            }
        }
        out.extend(self.cut_bare(&text[from..], class));
        out
    }

    fn cut_bare<N>(&mut self, text: &str, class: &str) -> Vec<Kid<N>> {
        if self.unit == Unit::Line {
            return self.lined(text, class);
        }
        let mut out: Vec<Kid<N>> = Vec::new();
        let coarse = text.len() > ROOM * 4 || self.beats.len() > ROOM;
        for word in words(text) {
            let bare = word.trim_end();
            let gap = &word[bare.len()..];
            if !bare.is_empty() {
                let seed = bare;
                let list = if self.unit == Unit::Word || coarse { vec![bare] } else { pieces(bare) };
                let slip = self.slips && list.len() > 3 && hash(&format!("slip{seed}{}", self.beats.len())) % 5 == 0;
                let wrong = list.len() / 2;
                let last = list.len().saturating_sub(1);
                for (chunk, group) in list.chunks(CHUNK).enumerate() {
                    let start = self.beats.len();
                    self.starts.insert(start);
                    self.longest = self.longest.max(group.len());
                    let mut piece = part("span", cx(&[&format!("w{start}"), class]));
                    for (at, letter) in group.iter().enumerate() {
                        let here = chunk * CHUNK + at;
                        let size = if list.len() == 1 && letters(letter).len() > 1 { (letters(letter).len() as f64).sqrt() * 1.6 } else { 1.0 };
                        let index = self.beat(size, seed);
                        self.beats[index].ends = here == last;
                        let low = letter.to_lowercase();
                        let near = NEAR.iter().find(|(good, _)| slip && here == wrong && *good == low).map(|(_, bad)| if low == *letter { (*bad).to_string() } else { bad.to_uppercase() });
                        piece = piece.add(match near {
                            Some(bad) => {
                                self.beats[index].slip = true;
                                let turn = self.beats[..index].iter().filter(|beat| beat.slip).count();
                                part("i", format!("ot-tw-m m{turn}")).set("data-x", bad).say(*letter)
                            }
                            None => part("i", "").say(*letter),
                        });
                    }
                    out.push(Kid::Part(piece));
                }
                self.said.push_str(bare);
                self.marks.push((self.beats.len().saturating_sub(1), bare.to_string(), self.said.len()));
                if !self.steady {
                    self.rest(self.pace * (pause(bare) + 0.4) / self.speed);
                }
            }
            for _ in gap.matches('\n') {
                out.push(Kid::Part(part("br", "")));
                self.turn();
            }
            if !gap.is_empty() && !gap.contains('\n') {
                out.push(Kid::Text(gap.to_string()));
                self.said.push_str(gap);
            }
        }
        out
    }

    fn lined<N>(&mut self, text: &str, class: &str) -> Vec<Kid<N>> {
        let mut out: Vec<Kid<N>> = Vec::new();
        for (at, line) in text.split('\n').enumerate() {
            if at > 0 {
                out.push(Kid::Part(part("br", "")));
                self.said.push(' ');
            }
            if !line.trim().is_empty() {
                out.push(Kid::Part(self.whole(class, line, self.pace * 3.0)));
                self.rest(self.pace * 7.0);
            }
        }
        out
    }

    pub fn len(&self) -> usize {
        self.beats.len()
    }

    pub fn is_empty(&self) -> bool {
        self.beats.is_empty()
    }

    pub fn rules(&self) -> String {
        self.starts.iter().filter(|at| **at > 0).map(|at| format!(".ot-tw .w{at}{{--w:{at}}}")).collect::<String>()
            + &(2..=self.longest).map(|at| format!(".ot-tw i:nth-child({at}){{--j:{}}}", at - 1)).collect::<String>()
            + &(1..self.beats.iter().filter(|beat| beat.slip).count()).map(|at| format!(".ot-tw .m{at}{{--q:{at}}}")).collect::<String>()
    }
}

pub fn shared(one: &str, two: &str) -> usize {
    if joined(one) || joined(two) {
        return 0;
    }
    let bits = |text: &str| -> Vec<String> { words(text).into_iter().flat_map(|word| pieces(word.trim_end())).map(str::to_string).collect() };
    let (one, two) = (bits(one), bits(two));
    one.iter().zip(&two).take_while(|(one, two)| one == two).count()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    time: f64,
    n: f64,
    slip: usize,
    lit: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    stops: Vec<Stop>,
    pub words: Vec<(usize, f64, f64)>,
}

impl Track {
    fn to(&mut self, time: f64, n: f64, slip: usize) {
        self.stops.push(Stop { time, n, slip, lit: false });
    }

    pub fn show(&mut self, from: f64, n: usize) {
        if from > 0.0 {
            self.to(0.0, -1.0, 0);
            self.to(from, -1.0, 0);
        }
        self.to(from, n as f64, 0);
    }

    pub fn write(&mut self, typist: &Typist, from: f64, skip: usize) -> f64 {
        let mut time = from + typist.wait;
        let mut slip = typist.beats[..skip.min(typist.len())].iter().filter(|beat| beat.slip).count();
        self.to(time, skip as f64, slip);
        let mut run = time;
        let mut begun = time;
        for (at, beat) in typist.beats.iter().enumerate().skip(skip) {
            run += beat.time;
            let n = (at + 1) as f64;
            if beat.slip {
                self.to(run - beat.time, at as f64, slip);
                self.to(run, n, slip);
                run += typist.pace * 3.2;
                self.to(run, n, slip);
                slip += 1;
                run += typist.pace * 1.5;
                self.to(run - typist.pace, at as f64, slip);
                self.to(run, n, slip);
            }
            if beat.ends {
                self.to(run, n, slip);
                self.words.push((at, begun, run));
                begun = run + beat.rest;
            }
            if beat.rest > 0.0 {
                run += beat.rest;
                self.to(run, n, slip);
            }
            time = run;
        }
        time
    }

    pub fn wipe(&mut self, from: f64, count: usize, keep: usize, pace: f64) -> f64 {
        let slip = self.stops.last().map_or(0, |stop| stop.slip);
        self.to(from, count as f64, slip);
        let time = from + pace * (count.saturating_sub(keep)) as f64;
        self.to(time, keep as f64, slip);
        time
    }

    pub fn light(&mut self, from: f64, to: f64) {
        let last = self.stops.last().copied().unwrap_or(Stop { time: from, n: 0.0, slip: 0, lit: false });
        self.stops.push(Stop { time: from, lit: false, ..last });
        self.stops.push(Stop { time: from, lit: true, ..last });
        self.stops.push(Stop { time: to, lit: true, ..last });
        self.stops.push(Stop { time: to, n: 0.0, lit: false, ..last });
    }

    pub fn hide(&mut self, from: f64) {
        if let Some(last) = self.stops.last().copied() {
            self.stops.push(Stop { time: from, ..last });
            self.stops.push(Stop { time: from, n: -1.0, lit: false, ..last });
        }
    }

    pub fn end(&self) -> f64 {
        self.stops.last().map_or(0.0, |stop| stop.time)
    }

    pub fn frames(&self, name: &str, total: f64, spread: f64) -> String {
        let slips = self.stops.iter().any(|stop| stop.slip > 0);
        let lights = self.stops.iter().any(|stop| stop.lit);
        let mut out = format!("@keyframes {name}{{");
        let mut stops: Vec<Stop> = self.stops.clone();
        if let Some(last) = stops.last().copied() {
            stops.push(Stop { time: total, ..last });
        }
        let same = |one: &Stop, two: &Stop| one.n == two.n && one.slip == two.slip && one.lit == two.lit;
        let mut kept: Vec<Stop> = Vec::new();
        for (at, stop) in stops.iter().enumerate() {
            let middle = kept.last().is_some_and(|before| same(before, stop)) && stops.get(at + 1).is_some_and(|after| same(stop, after));
            if !middle {
                kept.push(*stop);
            }
        }
        let mut last = -1.0f64;
        for stop in kept {
            let mut place = (stop.time / total.max(1.0) * 100_000.0).round() / 1000.0;
            if place <= last {
                place = last + 0.001;
            }
            if place > 100.0 {
                continue;
            }
            last = place;
            out.push_str(&format!("{}%{{--tw-n:{}", short(place, 3), short(if stop.n > 0.0 { stop.n * spread } else { stop.n }, 2)));
            if slips {
                out.push_str(&format!(";--tw-m:{}", stop.slip));
            }
            if lights {
                out.push_str(if stop.lit { ";background-color:var(--tw-g)" } else { ";background-color:transparent" });
            }
            out.push('}');
        }
        out.push('}');
        out
    }
}
