use super::draw::{act, dress, finds, View};
use super::edit::{comment, offset, place, shift, smart, stand_in, unit, Spot};
use super::item::CodeFile;
use super::{Codeblock, Packed};
use crate::kit::tick::{part, Act, Ask, Deeds, Engine, Mind, Part, Press, Slots};

const SHOWN: u32 = 2000;
const PAST: usize = 200;
const SAY: f64 = 240.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Copy,
    Run,
    Cool(u32),
    Pick(String),
    TabKey(usize),
    Line(usize),
    Wrap,
    Numbers,
    Theme,
    Download,
    Full,
    Find,
    Seek,
    SeekKey,
    Next(bool),
    Step(usize),
    Walk(bool),
    StepKey,
    Scrolled,
    Play,
    Type,
    Key,
    Point(bool),
    Land(u32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub copied: bool,
    pub cool: u32,
    pub pick: String,
    pub wrap: Option<bool>,
    pub numbers: Option<bool>,
    pub theme: Option<usize>,
    pub find: Option<String>,
    pub hit: usize,
    pub picks: Vec<usize>,
    pub anchor: usize,
    pub from: Option<usize>,
    pub play: bool,
    pub edits: Vec<(String, String)>,
    pub spot: Spot,
    pub past: Vec<(String, usize)>,
    pub next: Vec<(String, usize)>,
    pub mend: Option<(u32, usize)>,
    pub warm: bool,
    pub turn: u32,
    pub free: bool,
    pub fore: bool,
    pub grouped: bool,
}

pub struct Kit {
    pub p: Codeblock<()>,
    pub files: Vec<CodeFile>,
    pub id: String,
    packed: Packed,
}

pub(super) struct Live<'a> {
    pub kit: &'a Kit,
    pub mood: &'a Mood,
    pub value: &'a str,
    pub said: &'a str,
    pub mark: Option<(usize, usize)>,
}

type Out = Deeds<String>;

impl<N> Codeblock<N> {
    pub fn first(&self) -> String {
        match (&self.files, &self.steps) {
            (Some(files), _) => files.0.first().map(|file| file.name.clone()).unwrap_or_default(),
            (_, Some(_)) => "0".into(),
            _ => self.text(),
        }
    }
}

impl Kit {
    pub fn new<N>(p: Codeblock<N>, uid: &str) -> (Kit, Slots<N>) {
        let (p, extra) = p.split();
        let id = p.look.id.clone().unwrap_or_else(|| format!("code-{uid}"));
        let files = p.whole();
        let (packed, slots) = Packed::pack(extra);
        (Kit { p, files, id, packed }, slots)
    }

    pub fn edits(&self) -> bool {
        self.p.has("editable") && self.p.steps.is_none()
    }

    fn steps(&self) -> bool {
        self.p.steps.is_some()
    }

    fn tabs(&self) -> bool {
        self.p.files.is_some()
    }

    pub fn now(&self, mood: &Mood, value: &str) -> usize {
        if self.steps() {
            return value.parse::<usize>().unwrap_or(0).min(self.files.len() - 1);
        }
        let place = |name: &str| self.files.iter().position(|file| file.name == name);
        if self.tabs() { place(value).or_else(|| place(&mood.pick)).unwrap_or(0) } else { 0 }
    }

    pub fn shown(&self, mood: &Mood, value: &str) -> Vec<CodeFile> {
        let mut files = self.files.clone();
        if self.edits() {
            for file in &mut files {
                if let Some(text) = self.text_of(mood, value, file) {
                    file.code = text;
                }
            }
        }
        files
    }

    fn text_of(&self, mood: &Mood, value: &str, file: &CodeFile) -> Option<String> {
        if self.tabs() {
            return mood.edits.iter().find(|(name, _)| *name == file.name).map(|(_, text)| text.clone());
        }
        Some(value.replace('\r', ""))
    }

    pub fn text(&self, mood: &Mood, value: &str) -> String {
        let at = self.now(mood, value);
        self.shown(mood, value).swap_remove(at).code
    }

    fn skins(&self) -> Vec<String> {
        match &self.p.themes {
            Some(themes) if !themes.is_empty() => themes.0.clone(),
            _ => {
                let (first, _) = self.p.skins(None);
                vec![self.p.theme.clone().unwrap_or_else(|| first.name.into()), if first.dark { "paper" } else { "night" }.into()]
            }
        }
    }

    pub fn skin(&self, mood: &Mood) -> Option<&str> {
        let at = mood.theme?;
        let given = self.p.themes.as_ref().filter(|themes| !themes.is_empty());
        match given {
            Some(themes) => themes.get(at % themes.len()),
            None if at % 2 == 0 => self.p.theme.as_deref(),
            None => Some(if self.p.skins(None).0.dark { "paper" } else { "night" }),
        }
    }

    fn all_hits(&self, mood: &Mood, value: &str) -> Vec<(usize, usize)> {
        let Some(words) = mood.find.as_ref().filter(|words| !words.is_empty()) else { return Vec::new() };
        self.text(mood, value).split('\n').enumerate().flat_map(|(at, line)| finds(line, words).into_iter().map(move |(from, _)| (at, from))).collect()
    }

    pub fn found(&self, mood: &Mood, value: &str) -> (usize, usize) {
        let all = self.all_hits(mood, value).len();
        (mood.hit.min(all.max(1) - 1), all)
    }

    pub(super) fn hits(&self, live: &Live, text: &str, line: usize) -> Vec<((usize, usize), bool)> {
        let Some(words) = &live.mood.find else { return Vec::new() };
        finds(text, words).into_iter().map(|span| (span, live.mark == Some((line, span.0)))).collect()
    }

    fn line(&self) -> f64 {
        f64::from(self.p.look.pick([20, 24, 24, 28, 28]))
    }

    fn letter(&self) -> f64 {
        self.p.look.pick([11.2, 12.0, 13.0, 14.0, 16.0]) * 0.602
    }

    pub(super) fn field<N>(&self, live: &Live) -> Part<N> {
        let text = self.text(live.mood, live.value);
        let held = match live.mood.mend {
            Some((_, caret)) if live.mood.warm => stand_in(text.get(caret..).unwrap_or_default(), '\r'),
            Some((_, caret)) => text.get(caret..).unwrap_or_default().to_string(),
            None => text,
        };
        let id = format!("{}-text", self.id);
        let stop = (!live.mood.free).then(|| part("span", "ot-cb-stop").set("tabindex", "0").set("role", "note").set("aria-label", "End of the editor"));
        let area = part("textarea", "ot-cb-area")
            .key(format!("area{}", live.mood.turn))
            .set("id", id)
            .set("aria-label", self.p.label.clone().unwrap_or_else(|| "Code editor".into()))
            .set("title", "Tab indents. Press Escape, then Tab, to leave.")
            .put("name", self.p.name.clone())
            .put("placeholder", self.p.placeholder.clone())
            .set("spellcheck", "false")
            .set("autocapitalize", "off")
            .set("autocomplete", "off")
            .set("wrap", "off")
            .set("value", held)
            .on("input", act(Deed::Type))
            .on("keydown", act(Deed::Key))
            .on("pointerdown", act(Deed::Point(false)))
            .on("pointerup", act(Deed::Point(true)));
        part("div", "ot-cb-pad").add(area).all(stop)
    }

    fn write(&self, mind: &mut Mind, value: &str, text: String, deeds: &mut Out) {
        if let Some(tell) = self.p.change.clone() {
            let text = text.clone();
            deeds.call(move || tell(text));
        }
        if self.tabs() {
            let name = self.files[self.now(&mind.block, value)].name.clone();
            mind.block.edits.retain(|(known, _)| *known != name);
            mind.block.edits.push((name, text));
        } else {
            deeds.value = Some(text);
        }
    }

    fn put(&self, mood: &mut Mood, text: &str, caret: usize) {
        let (row, col) = place(text, caret);
        mood.spot = Spot { from: row, row, col };
    }

    fn land(&self, mind: &mut Mind, text: &str, caret: usize, deeds: &mut Out) {
        self.put(&mut mind.block, text, caret);
        mind.block.turn = mind.block.turn.wrapping_add(1);
        mind.block.mend = Some((mind.block.turn, caret));
        mind.block.warm = false;
        deeds.hold = Some(format!("{}-text", self.id));
        deeds.later.push((0, act(Deed::Land(mind.block.turn))));
    }

    fn keep(&self, mood: &mut Mood, old: &str, grouped: bool) {
        if !(grouped && mood.grouped) || mood.past.is_empty() {
            let caret = offset(old, mood.spot.row, mood.spot.col);
            mood.past.push((old.into(), caret));
            if mood.past.len() > PAST {
                mood.past.remove(0);
            }
        }
        mood.grouped = grouped;
        mood.next.clear();
    }

    fn typing(&self, mind: &mut Mind, value: &str, new: &str, deeds: &mut Out) {
        let old = self.text(&mind.block, value);
        let new = new.replace('\r', "");
        if let Some((_, caret)) = mind.block.mend {
            let rest = old.get(caret..).unwrap_or_default();
            let fresh = new.strip_suffix(rest).or_else(|| new.strip_suffix(stand_in(rest, '\n').as_str())).unwrap_or_default().to_string();
            if fresh.is_empty() {
                return;
            }
            let text = format!("{}{fresh}{rest}", &old[..caret]);
            self.land(mind, &text, caret + fresh.len(), deeds);
            return self.write(mind, value, text, deeds);
        }
        let caret = offset(&old, mind.block.spot.row, mind.block.spot.col);
        let near = if mind.block.fore { caret } else { caret.saturating_sub(old.len().saturating_sub(new.len())) };
        let step = self.step(&old);
        let change = smart(&old, &new, near, &step);
        let small = change.text.len().abs_diff(old.len()) == 1 && !new[..change.caret.min(new.len())].ends_with([' ', '\n']);
        self.keep(&mut mind.block, &old, small);
        if change.moved {
            self.land(mind, &change.text, change.caret, deeds);
        } else {
            self.put(&mut mind.block, &change.text, change.caret);
        }
        self.write(mind, value, change.text, deeds);
    }

    fn step(&self, text: &str) -> String {
        self.p.tab.map_or_else(|| unit(text), |tab| " ".repeat(tab.get().clamp(1.0, 8.0) as usize))
    }

    fn turn(&self, mind: &mut Mind, value: &str, back: bool, deeds: &mut Out) {
        let now = self.text(&mind.block, value);
        let caret = offset(&now, mind.block.spot.row, mind.block.spot.col);
        let mood = &mut mind.block;
        let (from, to) = if back { (&mut mood.past, &mut mood.next) } else { (&mut mood.next, &mut mood.past) };
        let Some((text, spot)) = from.pop() else { return };
        to.push((now, caret));
        mood.grouped = false;
        self.land(mind, &text, spot.min(text.len()), deeds);
        self.write(mind, value, text, deeds);
    }

    fn key(&self, mind: &mut Mind, value: &str, press: &Press, deeds: &mut Out) {
        let text = self.text(&mind.block, value);
        let lines: Vec<&str> = text.split('\n').collect();
        let last = lines.len() - 1;
        let size = |row: usize| lines.get(row).map_or(0, |line| line.chars().count());
        let mood = &mut mind.block;
        let Spot { from, row, col } = mood.spot.clone();
        let (row, from) = (row.min(last), from.min(last));
        let (low, high) = (row.min(from), row.max(from));
        let small = press.key.to_lowercase();
        mood.fore = press.key == "Delete";
        let mut to = None;
        match press.key.as_str() {
            "Escape" => mood.free = true,
            "Tab" if !mood.free => {
                self.keep(mood, &text, false);
                let step = self.step(&text);
                let new = shift(&text, low, high, &step, press.shift);
                let grown = new.split('\n').nth(row).map_or(0, |line| line.chars().count()) as i64 - size(row) as i64;
                mood.spot.col = (col as i64 + grown).max(0) as usize;
                deeds.focus = Some(format!("{}-text", self.id));
                return self.write(mind, value, new, deeds);
            }
            _ if press.command && small == "z" => return self.turn(mind, value, !press.shift, deeds),
            _ if press.command && small == "y" => return self.turn(mind, value, false, deeds),
            "/" if press.command => {
                self.keep(mood, &text, false);
                let mark = match self.files[self.now(mood, value)].read() {
                    "python" | "ruby" | "shell" | "yaml" | "toml" | "elixir" | "dockerfile" | "makefile" | "ini" | "env" | "nginx" | "graphql" | "terraform" => "#",
                    "sql" | "lua" => "--",
                    _ => "//",
                };
                return self.write(mind, value, comment(&text, low, high, mark), deeds);
            }
            "a" if press.command => mood.spot = Spot { from: 0, row: last, col: size(last) },
            "ArrowUp" if press.command => to = Some((0, 0)),
            "ArrowDown" if press.command => to = Some((last, size(last))),
            "ArrowUp" => to = Some(if row == 0 { (0, 0) } else { (row - 1, col) }),
            "ArrowDown" => to = Some(if row == last { (last, size(last)) } else { (row + 1, col) }),
            "ArrowLeft" => to = Some(if press.command { (row, 0) } else if col == 0 && row > 0 { (row - 1, size(row - 1)) } else { (row, col.min(size(row)).saturating_sub(1)) }),
            "ArrowRight" => to = Some(if press.command { (row, size(row)) } else if col >= size(row) && row < last { (row + 1, 0) } else { (row, col + 1) }),
            "Home" => to = Some((if press.command { 0 } else { row }, 0)),
            "End" => to = Some(if press.command { (last, size(last)) } else { (row, size(row)) }),
            _ => {}
        }
        if let Some((row, col)) = to {
            mood.spot = Spot { from: if press.shift { from } else { row }, row, col };
            mood.grouped = false;
        }
        if !matches!(press.key.as_str(), "Escape" | "Shift" | "Tab") {
            mood.free = false;
        }
    }

    fn walk(&self, mind: &mut Mind, value: &str, to: usize, deeds: &mut Out) {
        let at = self.now(&mind.block, value);
        let to = to.min(self.files.len() - 1);
        if at != to {
            mind.block.from = Some(at);
            let file = &self.files[to];
            mind.said = format!("Step {} of {}. {}. {}", to + 1, self.files.len(), file.name, file.text);
            deeds.value = Some(to.to_string());
        }
    }

    fn pick(&self, mind: &mut Mind, name: &str, deeds: &mut Out) {
        let mood = &mut mind.block;
        mood.pick = name.into();
        mood.picks.clear();
        mood.hit = 0;
        mood.spot = Spot::default();
        mood.past.clear();
        mood.next.clear();
        mood.turn = mood.turn.wrapping_add(1);
        mood.mend = None;
        deeds.value = Some(name.into());
        if let (Some(tell), false) = (self.p.change.clone(), self.edits()) {
            let name = name.to_string();
            deeds.call(move || tell(name));
        }
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Out {
        let mut deeds = Out::default();
        let Act::Block(deed) = act else { return deeds };
        match deed {
            Deed::Copy => {
                let at = self.now(&mind.block, value);
                let mood = &mut mind.block;
                let text = self.p.copy_text(&self.shown(mood, value)[at], &mood.picks);
                mood.copied = true;
                mood.cool = mood.cool.wrapping_add(1);
                deeds.ask = Some(Ask::Copy(text));
                deeds.later.push((SHOWN, Act::Block(Deed::Cool(mood.cool))));
            }
            Deed::Cool(mark) => {
                if mind.block.cool == *mark {
                    mind.block.copied = false;
                }
            }
            Deed::Run => {
                if let Some(run) = self.p.onrun.clone().filter(|_| !self.p.busy()) {
                    let text = self.text(&mind.block, value);
                    deeds.call(move || run(text));
                }
            }
            Deed::Pick(name) => self.pick(mind, name, &mut deeds),
            Deed::TabKey(at) => {
                let last = self.files.len() - 1;
                let to = match press.key.as_str() {
                    "ArrowRight" | "ArrowDown" => if *at == last { 0 } else { at + 1 },
                    "ArrowLeft" | "ArrowUp" => if *at == 0 { last } else { at - 1 },
                    "Home" => 0,
                    "End" => last,
                    _ => return deeds,
                };
                let name = self.files[to].name.clone();
                self.pick(mind, &name, &mut deeds);
                deeds.focus = Some(format!("{}-tab-{to}", self.id));
            }
            Deed::Line(line) => {
                let mood = &mut mind.block;
                if press.shift && mood.anchor > 0 {
                    let (low, high) = (mood.anchor.min(*line), mood.anchor.max(*line));
                    mood.picks = (low..=high).collect();
                } else if mood.picks == [*line] {
                    mood.picks.clear();
                    mood.anchor = 0;
                } else if press.command {
                    if let Some(at) = mood.picks.iter().position(|known| known == line) {
                        mood.picks.remove(at);
                    } else {
                        mood.picks.push(*line);
                    }
                    mood.anchor = *line;
                } else {
                    mood.picks = vec![*line];
                    mood.anchor = *line;
                }
                mind.said = match mind.block.picks.len() {
                    0 => "No lines chosen".into(),
                    1 => "1 line chosen".into(),
                    many => format!("{many} lines chosen"),
                };
            }
            Deed::Wrap => mind.block.wrap = Some(!mind.block.wrap.unwrap_or_else(|| self.p.has("wrap"))),
            Deed::Numbers => mind.block.numbers = Some(!mind.block.numbers.unwrap_or_else(|| ["lines", "links", "pick"].into_iter().any(|word| self.p.has(word)) || self.p.start.is_some())),
            Deed::Theme => {
                let all = self.skins();
                let to = (mind.block.theme.unwrap_or(0) + 1) % all.len();
                mind.block.theme = Some(to);
                mind.said = format!("Theme {}", all[to]);
            }
            Deed::Download => {
                if let Some(save) = self.p.save.clone() {
                    let file = self.shown(&mind.block, value).swap_remove(self.now(&mind.block, value));
                    let name = file.name.rsplit('/').next().filter(|name| !name.is_empty()).unwrap_or("code.txt").to_string();
                    deeds.call(move || save(&name, &format!("{}\n", file.code)));
                }
            }
            Deed::Full => {
                if let Some(full) = self.p.full.clone() {
                    let id = self.id.clone();
                    deeds.call(move || full(id));
                }
            }
            Deed::Find => {
                if mind.block.find.take().is_none() {
                    mind.block.find = Some(String::new());
                    mind.block.hit = 0;
                    deeds.focus = Some(format!("{}-seek", self.id));
                } else {
                    deeds.focus = Some(format!("{}-find", self.id));
                }
            }
            Deed::Seek => {
                mind.block.find = Some(press.value.clone());
                mind.block.hit = 0;
                self.see(&mut deeds);
            }
            Deed::SeekKey => match press.key.as_str() {
                "Enter" => return self.act(mind, value, &Act::Block(Deed::Next(press.shift)), &Press::default()),
                "Escape" => return self.act(mind, value, &Act::Block(Deed::Find), &Press::default()),
                _ => {}
            },
            Deed::Next(back) => {
                let (at, all) = self.found(&mind.block, value);
                if all > 0 {
                    mind.block.hit = if *back { (at + all - 1) % all } else { (at + 1) % all };
                    self.see(&mut deeds);
                }
            }
            Deed::Step(to) => {
                mind.block.play = false;
                self.walk(mind, value, *to, &mut deeds);
            }
            Deed::Walk(ahead) => {
                let at = self.now(&mind.block, value);
                let last = self.files.len() - 1;
                if *ahead && at == last {
                    if mind.block.play && self.p.has("loop") {
                        self.walk(mind, value, 0, &mut deeds);
                    } else {
                        mind.block.play = false;
                    }
                } else {
                    self.walk(mind, value, if *ahead { at + 1 } else { at.saturating_sub(1) }, &mut deeds);
                }
            }
            Deed::StepKey => {
                let ahead = match press.key.as_str() {
                    "ArrowRight" | "ArrowDown" if !self.p.has("scroll") => true,
                    "ArrowLeft" | "ArrowUp" if !self.p.has("scroll") => false,
                    _ => return deeds,
                };
                return self.act(mind, value, &Act::Block(Deed::Walk(ahead)), &Press::default());
            }
            Deed::Scrolled => self.walk(mind, value, (press.scroll / SAY).round().max(0.0) as usize, &mut deeds),
            Deed::Play => {
                mind.block.play = !mind.block.play;
                if mind.block.play && self.now(&mind.block, value) + 1 == self.files.len() {
                    self.walk(mind, value, 0, &mut deeds);
                }
            }
            Deed::Type => self.typing(mind, value, &press.value, &mut deeds),
            Deed::Key => self.key(mind, value, press, &mut deeds),
            Deed::Point(end) => {
                let row = (press.offset.1 / self.line()).max(0.0) as usize;
                let col = (press.offset.0 / self.letter()).round().max(0.0) as usize;
                let text = self.text(&mind.block, value);
                let row = row.min(text.matches('\n').count());
                let col = col.min(text.split('\n').nth(row).map_or(0, |line| line.chars().count()));
                let mood = &mut mind.block;
                let from = if *end || press.shift { mood.spot.from } else { row };
                mood.spot = Spot { from, row, col };
                mood.free = false;
                mood.grouped = false;
            }
            Deed::Land(turn) => {
                if mind.block.mend.is_some_and(|(known, _)| known == *turn) {
                    if mind.block.warm {
                        mind.block.mend = None;
                    } else {
                        deeds.later.push((0, act.clone()));
                    }
                    mind.block.warm = !mind.block.warm;
                }
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        let mood = &mind.block;
        let at = self.now(mood, value);
        let files = self.shown(mood, value);
        let (hit, all) = self.found(mood, value);
        let mark = if all > 0 { self.all_hits(mood, value).get(hit).copied() } else { None };
        let live = Live { kit: self, mood, value, said: &mind.said, mark };
        let copied = (!self.p.has("nocopy")).then_some(mood.copied);
        let view = View { p: &self.p, live: Some(&live), copied, id: self.id.clone() };
        let mut root = dress(view.frame(&files, at, self.packed.open(slots)));
        root.main = true;
        root
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().or_else(|| self.p.sync.as_ref().map(|group| format!("ot-code-{group}")))
    }

    fn save(&self, mind: &Mind, value: &String) -> String {
        let mood = &mind.block;
        let flag = |on: Option<bool>| on.map_or("-", |on| if on { "1" } else { "0" });
        format!("{}\u{1f}{}\u{1f}{}\u{1f}{value}", flag(mood.wrap), flag(mood.numbers), mood.theme.map_or_else(|| "-".to_string(), |at| at.to_string()))
    }

    fn load(&self, mind: &mut Mind, text: &str) -> String {
        let mut parts = text.splitn(4, '\u{1f}');
        let mut next = || parts.next().unwrap_or_default().to_string();
        let flag = |text: String| match text.as_str() {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        };
        mind.block.wrap = flag(next());
        mind.block.numbers = flag(next());
        mind.block.theme = next().parse().ok();
        next()
    }

    fn feels(&self) -> (bool, bool) {
        (false, false)
    }
}

impl Kit {
    fn see(&self, deeds: &mut Out) {
        deeds.ask = Some(Ask::See(format!("{}-hit", self.id), format!("{}-seek", self.id)));
    }
}
