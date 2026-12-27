use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::kit::entry::{verdict, Tell, PAPER, RAISED};
use crate::kit::field::{waits, Field, ERROR, MESSAGE};
use crate::kit::form::{box_classes, choices, drawn, found, one_letter, Choice, Visuals};
use crate::kit::many_css as css;
use crate::kit::picks::{countries, swatch, Picks};
use crate::kit::search::{closest, parts, rank, Hit};
use crate::kit::{cx, initials, short_hash};
use crate::{Color, Num, Strs, Visual};

pub type Listed = Rc<dyn Fn(Vec<String>)>;

pub fn lister(tell: impl Fn(Vec<String>) + 'static) -> Listed {
    Rc::new(tell)
}

props! {
    Multiselect [
        "required", "disabled", "readonly", "underline", "autofocus", "loading", "clear", "float", "hide_label", "optional", "counter",
        "find", "make", "all", "only", "apply", "undo", "paste", "invite", "amounts", "sortable", "ranked", "picked_first",
        "one_line", "below", "count", "summary", "stack", "bar", "auto_tones", "separate", "one_per_group",
        "tree", "unfolded", "fold", "sticky", "sheet", "open", "transfer",
        "glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "lift", "appear", "raised", "holo", "cyber", "clay", "crystal", "orbit",
    ] {
        label: String,
        kind: String,
        loading: bool,
        options: Strs,
        values: Strs,
        hints: Strs,
        icons: Visuals,
        groups: Strs,
        items: Picks,
        images: Strs,
        badges: Strs,
        details: Strs,
        dots: Strs,
        tones: Strs,
        also: Strs,
        about: Strs,
        off: Strs,
        off_why: Strs,
        fixed: Strs,
        alone: Strs,
        recent: Strs,
        starred: Strs,
        presets: Picks,
        placeholder: String,
        value: Strs,
        min: Num,
        max: Num,
        up_to: Num,
        hint: String,
        error: String,
        good: String,
        warn: String,
        icon: Visual,
        prefix: String,
        suffix: String,
        name: String,
        empty: String,
        find_text: String,
        find_from: Num,
        wait: Num,
        failed: String,
        list: String,
        mark: String,
        columns: Num,
        place: String,
        animate: String,
        tall: Num,
        width: Num,
        shown: Num,
        foot: String,
        action: String,
        page_size: Num,
        change: Listed,
        made: Tell,
        search: Tell,
        more: Tell,
        retry: Tell,
        act: Tell,
        opened: Tell,
        closed: Tell,
        input_class: String,
        box_class: String,
        label_class: String,
        panel_class: String,
        option_class: String,
        chip_class: String,
    }
}

const TRIGGER: &str = "ot-ms-open flex min-w-0 flex-1 cursor-pointer items-center gap-[inherit] self-stretch bg-transparent text-left text-stone-900 outline-none disabled:cursor-not-allowed dark:text-white data-[empty=true]:text-stone-500 dark:data-[empty=true]:text-stone-400";
const MIN_H: [&str; 5] = ["min-h-8", "min-h-9", "min-h-11", "min-h-12", "min-h-14"];
const TALL_H: [&str; 5] = ["min-h-11 pt-4", "min-h-12 pt-4", "min-h-14 pt-5", "min-h-16 pt-5", "min-h-[4.5rem] pt-6"];
const SKINS: [&str; 16] = ["glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "lift", "appear", "raised", "holo", "cyber", "clay", "crystal", "orbit"];
const DAYS: [(&str, &str, &str); 7] = [("mon", "Monday", "Mon"), ("tue", "Tuesday", "Tue"), ("wed", "Wednesday", "Wed"), ("thu", "Thursday", "Thu"), ("fri", "Friday", "Fri"), ("sat", "Saturday", "Sat"), ("sun", "Sunday", "Sun")];
const LANGUAGES: [(&str, &str, &str); 36] = [
    ("en", "English", "English"), ("zh", "Chinese", "中文"), ("hi", "Hindi", "हिन्दी"), ("es", "Spanish", "Español"), ("fr", "French", "Français"), ("ar", "Arabic", "العربية"),
    ("bn", "Bengali", "বাংলা"), ("pt", "Portuguese", "Português"), ("ru", "Russian", "Русский"), ("ur", "Urdu", "اردو"), ("id", "Indonesian", "Bahasa Indonesia"), ("de", "German", "Deutsch"),
    ("ja", "Japanese", "日本語"), ("mr", "Marathi", "मराठी"), ("te", "Telugu", "తెలుగు"), ("tr", "Turkish", "Türkçe"), ("ta", "Tamil", "தமிழ்"), ("vi", "Vietnamese", "Tiếng Việt"),
    ("ko", "Korean", "한국어"), ("it", "Italian", "Italiano"), ("gu", "Gujarati", "ગુજરાતી"), ("fa", "Persian", "فارسی"), ("pl", "Polish", "Polski"), ("uk", "Ukrainian", "Українська"),
    ("nl", "Dutch", "Nederlands"), ("ro", "Romanian", "Română"), ("el", "Greek", "Ελληνικά"), ("cs", "Czech", "Čeština"), ("sv", "Swedish", "Svenska"), ("hu", "Hungarian", "Magyar"),
    ("he", "Hebrew", "עברית"), ("th", "Thai", "ไทย"), ("da", "Danish", "Dansk"), ("fi", "Finnish", "Suomi"), ("no", "Norwegian", "Norsk"), ("sw", "Swahili", "Kiswahili"),
];

pub fn toggle_value(list: &mut Vec<String>, value: &str, max: Option<usize>) {
    if let Some(at) = list.iter().position(|have| have == value) {
        list.remove(at);
    } else if max.map_or(true, |max| list.len() < max) {
        list.push(value.to_string());
    }
}

fn whole(num: Option<Num>) -> Option<usize> {
    num.map(|num| num.get().max(0.0) as usize)
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

fn holds(list: Option<&Strs>, one: &Hit) -> bool {
    list.is_some_and(|list| list.iter().any(|name| *name == one.value || *name == one.text))
}

fn paint(color: &str) -> Option<Visual> {
    let color = css::hex(color.trim());
    let named = !color.is_empty() && color.chars().all(|c| c.is_ascii_alphabetic());
    let made = ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "oklab("].iter().any(|kind| color.starts_with(kind)) && color.ends_with(')') && color.chars().all(|c| c.is_ascii_alphanumeric() || " ,.%()/-".contains(c));
    if named || made {
        return Some(Visual::Svg(format!("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"10.5\" fill=\"{color}\" stroke=\"currentColor\" stroke-opacity=\".25\"/></svg>")));
    }
    swatch(color)
}

pub fn pieces(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    text.split([',', ';', '\n', '\r', '\t']).map(str::trim).filter(|piece| !piece.is_empty() && seen.insert(piece.to_lowercase())).map(str::to_string).collect()
}

#[derive(Clone, Default)]
pub struct Part {
    pub tag: &'static str,
    pub attrs: Vec<(&'static str, String)>,
    pub acts: Vec<(&'static str, Act)>,
    pub kids: Vec<Part>,
    pub text: Option<String>,
    pub drawing: Option<String>,
    pub key: Option<String>,
    pub main: bool,
}

impl Part {
    pub fn new(tag: &'static str, class: impl Into<String>) -> Part {
        let class = class.into();
        let attrs = if class.is_empty() { Vec::new() } else { vec![("class", class)] };
        Part { tag, attrs, ..Part::default() }
    }

    pub fn words(text: impl Into<String>) -> Part {
        Part { text: Some(text.into()), ..Part::default() }
    }

    pub fn drawn(visual: Visual) -> Part {
        match visual {
            Visual::Svg(svg) => Part { drawing: Some(svg), ..Part::default() },
            Visual::Text(text) => Part::words(text),
        }
    }

    fn sign(class: &str, visual: impl Into<Visual>) -> Part {
        Part::new("span", class).set("aria-hidden", "true").add(Part::drawn(visual.into()))
    }

    fn button(class: impl Into<String>, act: Act) -> Part {
        Part::new("button", class).set("type", "button").on("click", act)
    }

    fn set(mut self, name: &'static str, value: impl Into<String>) -> Part {
        self.attrs.push((name, value.into()));
        self
    }

    fn put(self, name: &'static str, value: Option<impl Into<String>>) -> Part {
        match value {
            Some(value) => self.set(name, value),
            None => self,
        }
    }

    fn when(self, on: bool, name: &'static str, value: &str) -> Part {
        self.put(name, on.then_some(value))
    }

    fn on(mut self, event: &'static str, act: Act) -> Part {
        self.acts.push((event, act));
        self
    }

    fn add(mut self, kid: impl Into<Option<Part>>) -> Part {
        self.kids.extend(kid.into());
        self
    }

    fn all(mut self, kids: impl IntoIterator<Item = Part>) -> Part {
        self.kids.extend(kids);
        self
    }

    fn say(self, text: impl Into<String>) -> Part {
        self.add(Part::words(text))
    }

    fn key(mut self, key: impl Into<String>) -> Part {
        self.key = Some(key.into());
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Toggled,
    Trigger,
    Pressed,
    Typed,
    Pasted,
    Seek,
    Row(String),
    Pick(usize),
    Peek(usize),
    Drop(String),
    Clear,
    All,
    Invert,
    Group(String),
    Fold(String),
    Preset(usize),
    More,
    Less(usize),
    Only(usize),
    Plus(usize),
    Make,
    Mean,
    Retry,
    Foot,
    Apply,
    Cancel,
    Undo,
    View,
    Move(String, bool),
    Held(String),
    Drag(String),
    Over(String),
    Placed,
    Rested,
    Here,
    Left,
    Cool,
    Blank,
    Settle(u32),
    Hush(u32),
    Quiet(u32),
    Forget(u32),
    Gone,
}

#[derive(Clone, Debug, Default)]
pub struct Press {
    pub key: String,
    pub value: String,
    pub data: String,
    pub pointer: String,
    pub shift: bool,
    pub alt: bool,
    pub command: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ghost {
    pub at: usize,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mind {
    pub open: bool,
    pub raised: bool,
    pub shut: bool,
    pub cooling: bool,
    pub seen: bool,
    pub live: bool,
    pub only: bool,
    pub typed: String,
    pub draft: Option<Vec<String>>,
    pub base: Vec<String>,
    pub undo: Option<(String, Vec<String>)>,
    pub said: String,
    pub note: Option<String>,
    pub shakes: usize,
    pub marked: Option<String>,
    pub turned: Vec<String>,
    pub first: Vec<String>,
    pub known: Vec<(String, String)>,
    pub made: Vec<String>,
    pub ghosts: Vec<Ghost>,
    pub drag: Option<String>,
    pub over: Option<String>,
    pub peek: Option<usize>,
}

impl Mind {
    pub fn visible(&self) -> bool {
        self.open || self.raised
    }
}

#[derive(Clone, Debug, Default)]
pub struct Calm {
    pub out: bool,
    pub paste: bool,
    pub ahead: String,
    pub from: Option<usize>,
    pub tick: u32,
}

impl Calm {
    fn next(&mut self) -> u32 {
        self.tick = self.tick.wrapping_add(1);
        self.tick
    }
}

#[derive(Default)]
pub struct Deeds {
    pub picks: Option<Vec<String>>,
    pub focus: Option<String>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub later: Vec<(u32, Act)>,
}

impl Deeds {
    fn tell(&mut self, tell: Option<&Tell>, text: impl Into<String>) {
        if let Some(tell) = tell {
            let (tell, text) = (Rc::clone(tell), text.into());
            self.calls.push(Box::new(move || tell(text)));
        }
    }
}

#[derive(Clone)]
pub struct One {
    pub hit: Hit,
    pub dot: Option<Visual>,
    pub hue: Option<&'static str>,
    pub off: Option<String>,
    pub path: Vec<String>,
    pub locked: bool,
    pub alone: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub at: usize,
    pub spots: Vec<usize>,
    pub place: usize,
    pub depth: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Pick(Row),
    Folder { path: String, name: String, depth: usize, open: bool, all: Vec<usize> },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub name: Option<String>,
    pub open: bool,
    pub all: Vec<usize>,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub blocks: Vec<Block>,
    pub found: Vec<usize>,
    pub drawn: usize,
    pub limited: bool,
    pub short: bool,
    pub make: Option<String>,
    pub bulk: Option<(Vec<usize>, Vec<String>)>,
    pub mean: Option<String>,
}

struct Seen<'a> {
    picks: &'a [String],
    have: &'a HashSet<&'a str>,
    full: bool,
}

pub struct Kit {
    pub p: Multiselect<()>,
    pub id: String,
    uid: String,
    list: String,
    ones: Vec<One>,
    index: HashMap<String, usize>,
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Multiselect { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

impl<N> Multiselect<N> {
    fn bare(self) -> Multiselect<()> {
        bare!(self: label kind loading options values hints icons groups items images badges details dots tones also about off off_why fixed alone recent starred presets placeholder value min max up_to hint error good warn icon prefix suffix name empty find_text find_from wait failed list mark columns place animate tall width shown foot action page_size change made search more retry act opened closed input_class box_class label_class panel_class option_class chip_class)
    }

    pub fn choices(&self) -> Vec<Choice> {
        match &self.items {
            Some(items) => items.0.clone(),
            None => choices(self.options.as_ref(), self.values.as_ref(), self.hints.as_ref(), self.icons.as_ref(), self.groups.as_ref()),
        }
    }

    pub fn most(&self) -> Option<usize> {
        whole(self.max)
    }

    pub fn start(&self) -> Vec<String> {
        let mut seen = HashSet::new();
        let many = self.look.has("amounts");
        let values = self.fixed.iter().chain(self.value.iter()).flat_map(Strs::iter).filter(|value| seen.insert(value.as_str()) || (many && !holds(self.fixed.as_ref(), &Hit { value: value.to_string(), ..Hit::default() })));
        values.take(self.most().unwrap_or(usize::MAX)).cloned().collect()
    }

    pub fn chips(&self, chosen: usize) -> usize {
        match self.page_size {
            Some(size) if size.get() as usize == 0 => chosen,
            _ => drawn(chosen, None).unwrap_or(chosen),
        }
    }
}

impl Multiselect<()> {
    fn hits(&self) -> Vec<Hit> {
        let kind = self.kind.as_deref().unwrap_or_default();
        if kind == "permission" {
            let levels = self.options.as_ref().map_or_else(|| ["Read", "Write", "Admin"].map(String::from).to_vec(), |levels| levels.0.clone());
            let one = |group: &String, level: &String| Hit { value: format!("{}:{}", group.to_lowercase(), level.to_lowercase()), text: level.clone(), group: Some(group.clone()), words: group.clone(), ..Hit::default() };
            return self.groups.iter().flat_map(Strs::iter).flat_map(|group| levels.iter().map(move |level| one(group, level))).collect();
        }
        let own = self.options.is_some() || self.items.is_some();
        if kind == "weekday" && !own {
            return DAYS.iter().map(|(value, text, short)| Hit { value: (*value).into(), text: (*text).into(), badge: Some((*short).into()), ..Hit::default() }).collect();
        }
        if kind == "language" && !own {
            return LANGUAGES.iter().map(|(value, text, own)| Hit { value: (*value).into(), text: (*text).into(), note: Some((*own).into()).filter(|own| own != text), words: (*value).into(), ..Hit::default() }).collect();
        }
        let all = if kind == "country" && !own { countries().into_iter().map(|one| Choice { hint: None, ..one }).collect() } else { self.choices() };
        all.into_iter().map(|one| Hit { words: one.value.clone(), value: one.value, text: one.text, note: one.hint, icon: one.icon, group: one.group, ..Hit::default() }).collect()
    }
}

impl Kit {
    pub fn new<N>(p: Multiselect<N>, uid: &str, mind: &Mind) -> Kit {
        let mut p = p.bare();
        let more: &[&'static str] = match p.kind.as_deref().unwrap_or_default() {
            "weekday" => &["open"],
            "permission" => &["open", "all"],
            "country" | "language" => &["find"],
            "label" => &["auto_tones"],
            _ => &[],
        };
        p.look.words.extend(more);
        if p.look.has("transfer") {
            p.look.words.push("open");
        }
        if ["make", "invite", "paste"].iter().any(|word| p.look.has(word)) {
            p.look.words.push("find");
        }
        if p.look.has("invite") {
            p.look.words.retain(|word| *word != "make");
        }
        if p.search.is_some() || p.find_text.is_some() || p.find_from.is_some() {
            p.look.words.push("find");
        }
        match p.kind.as_deref() {
            Some("weekday") => p.list = p.list.take().or_else(|| Some("days".into())),
            Some("permission") => p.list = p.list.take().or_else(|| Some("matrix".into())),
            _ => {}
        }
        let id = p.look.id_with("multiselect", uid);
        let part = |list: &Option<Strs>, at: usize| list.as_ref().and_then(|list| list.get(at)).filter(|text| !text.is_empty()).map(str::to_string);
        let mut ones: Vec<One> = p.hits().into_iter().enumerate().map(|(at, mut hit)| {
            hit.picture = part(&p.images, at);
            hit.badge = part(&p.badges, at).or(hit.badge);
            hit.end = part(&p.details, at);
            hit.about = part(&p.about, at);
            if let Some(also) = part(&p.also, at) {
                hit.words = format!("{} {also}", hit.words);
            }
            let path: Vec<String> = if p.look.has("tree") { hit.text.split('/').map(str::trim).filter(|step| !step.is_empty()).map(str::to_string).collect() } else { Vec::new() };
            let off = holds(p.off.as_ref(), &hit).then(|| p.off.iter().flat_map(Strs::iter).position(|name| *name == hit.value || *name == hit.text).and_then(|place| part(&p.off_why, place)).unwrap_or_default());
            if let Some(leaf) = path.last() {
                hit.words = format!("{} {}", hit.words, hit.text);
                hit.text = leaf.clone();
            }
            if hit.text.trim().is_empty() && hit.note.is_none() {
                hit.text = "(empty)".into();
            }
            let named = part(&p.tones, at).map(|name| css::hue(Color::from(name.as_str())));
            One {
                dot: part(&p.dots, at).and_then(|color| paint(&color)),
                hue: named.or_else(|| p.look.has("auto_tones").then(|| css::hue(Color::from_text(&hit.text)))),
                off,
                path,
                locked: holds(p.fixed.as_ref(), &hit),
                alone: holds(p.alone.as_ref(), &hit),
                hit,
            }
        }).collect();
        ones.extend(mind.made.iter().map(|text| One {
            hit: Hit { value: text.clone(), text: text.clone(), ..Hit::default() },
            dot: None,
            hue: p.look.has("auto_tones").then(|| css::hue(Color::from_text(text))),
            off: None,
            path: Vec::new(),
            locked: false,
            alone: false,
        }));
        let mut index = HashMap::new();
        for (at, one) in ones.iter().enumerate() {
            index.entry(one.hit.value.clone()).or_insert(at);
        }
        Kit { list: format!("{id}-list"), uid: uid.to_string(), id, ones, index, p }
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn is(&self, kind: &str) -> bool {
        self.p.kind.as_deref() == Some(kind)
    }

    fn stays(&self) -> bool {
        self.has("open")
    }

    fn still(&self) -> bool {
        self.has("disabled") || self.has("readonly")
    }

    fn finds(&self) -> bool {
        self.has("find") || (drawn(self.ones.len(), self.p.page_size).is_some())
    }

    fn picks_groups(&self) -> bool {
        self.has("all") && !self.has("one_per_group") && self.p.most().is_none()
    }

    fn layout(&self) -> &str {
        self.p.list.as_deref().unwrap_or("rows")
    }

    fn columns(&self) -> usize {
        whole(self.p.columns).unwrap_or(match self.layout() {
            "cards" => if self.stays() { 3 } else { 2 },
            "grid" => 2,
            "tiles" => 4,
            "swatches" => 7,
            _ => 1,
        }).clamp(1, 12)
    }

    fn many_ways(&self) -> bool {
        matches!(self.layout(), "cards" | "grid" | "tiles" | "swatches" | "days" | "matrix")
    }

    pub fn now<'a>(&self, mind: &'a Mind, chosen: &'a [String]) -> &'a [String] {
        mind.draft.as_deref().unwrap_or(chosen)
    }

    fn text(&self, mind: &Mind, value: &str) -> String {
        match self.index.get(value) {
            Some(&at) if self.is("permission") => format!("{}: {}", self.ones[at].hit.group.as_deref().unwrap_or_default(), self.ones[at].hit.text),
            Some(&at) => self.ones[at].hit.text.clone(),
            None => mind.known.iter().find(|(known, _)| known == value).map_or_else(|| value.to_string(), |(_, text)| text.clone()),
        }
    }

    pub fn tally(&self, picks: &[String]) -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        let mut place: HashMap<&str, usize> = HashMap::new();
        for value in picks {
            match place.get(value.as_str()) {
                Some(&at) => out[at].1 += 1,
                None => {
                    place.insert(value, out.len());
                    out.push((value.clone(), 1));
                }
            }
        }
        out
    }

    pub fn board(&self, mind: &Mind, picks: &[String]) -> Board {
        if self.p.failed.is_some() {
            return Board::default();
        }
        let have: HashSet<&str> = picks.iter().map(String::as_str).collect();
        let typed = mind.typed.trim();
        let remote = self.p.search.is_some();
        let short = !typed.is_empty() && typed.chars().count() < whole(self.p.find_from).unwrap_or(0);
        let limit = drawn(self.ones.len(), self.p.page_size);
        let usable = |at: &usize| {
            let on = have.contains(self.ones[*at].hit.value.as_str());
            (!mind.only || on) && !(on && self.has("transfer"))
        };
        let mut ranked: Vec<(usize, usize, Vec<usize>)> = Vec::new();
        let bulk = self.bulk(mind);
        if let Some((all, _)) = &bulk {
            ranked = all.iter().map(|&at| (0, at, Vec::new())).collect();
        } else if !short {
            let all = (0..self.ones.len()).filter(usable);
            if typed.is_empty() {
                ranked = all.map(|at| (0, at, Vec::new())).collect();
            } else if remote {
                ranked = all.map(|at| (0, at, rank(&self.ones[at].hit, typed).map(|(_, spots)| spots).unwrap_or_default())).collect();
            } else {
                if limit.is_some() {
                    ranked = all.filter_map(|at| found(&self.ones[at].hit.text, typed).map(|(from, to)| {
                        let text = &self.ones[at].hit.text;
                        let start = text[..from].chars().count();
                        (0, at, (start..start + text[from..to].chars().count()).collect())
                    })).collect();
                }
                if ranked.is_empty() {
                    ranked = (0..self.ones.len()).filter(usable).filter_map(|at| rank(&self.ones[at].hit, typed).map(|(cost, spots)| (cost, at, spots))).collect();
                    ranked.sort_by_key(|(cost, ..)| *cost);
                }
            }
        }
        let every: Vec<usize> = ranked.iter().map(|(_, at, _)| *at).collect();
        let most = limit.unwrap_or(usize::MAX);
        let mut extra = 0;
        let mut rows: Vec<Row> = Vec::new();
        for (place, (_, at, spots)) in ranked.into_iter().enumerate() {
            if place >= most {
                if !typed.is_empty() || extra >= most || !have.contains(self.ones[at].hit.value.as_str()) {
                    continue;
                }
                extra += 1;
            }
            rows.push(Row { at, spots, place: place + 1, depth: 0 });
        }
        let drawn = rows.len();
        let searching = !typed.is_empty();
        let blocks = if self.has("tree") { vec![self.tree(rows, mind, searching)] } else { self.blocks(rows, &every, mind, picks, searching) };
        let make = self.offer(typed);
        let mean = (every.is_empty() && make.is_none() && bulk.is_none() && !short && searching && !remote).then(|| closest(typed, self.ones.iter().map(|one| one.hit.text.as_str()))).flatten();
        Board { blocks, found: every, drawn, limited: limit.is_some(), short, make, bulk, mean }
    }

    fn bulk(&self, mind: &Mind) -> Option<(Vec<usize>, Vec<String>)> {
        if !(self.has("paste") || self.has("invite")) || !mind.typed.contains([',', ';', '\n']) {
            return None;
        }
        let mut names: HashMap<String, usize> = HashMap::new();
        for (at, one) in self.ones.iter().enumerate() {
            names.entry(one.hit.text.to_lowercase()).or_insert(at);
            names.entry(one.hit.value.to_lowercase()).or_insert(at);
        }
        let (mut all, mut lost) = (Vec::new(), Vec::new());
        for piece in pieces(&mind.typed) {
            match names.get(&piece.to_lowercase()) {
                Some(&at) => all.push(at),
                None => lost.push(piece),
            }
        }
        Some((all, lost))
    }

    fn offer(&self, typed: &str) -> Option<String> {
        let taken = || self.ones.iter().any(|one| one.hit.text.to_lowercase() == typed.to_lowercase() || one.hit.value.to_lowercase() == typed.to_lowercase());
        let wanted = !typed.is_empty() && (self.has("make") || (self.has("invite") && !typed.contains([',', ';', '\n']) && verdict("email", typed).0));
        (wanted && !taken()).then(|| typed.to_string())
    }

    fn blocks(&self, rows: Vec<Row>, every: &[usize], mind: &Mind, picks: &[String], searching: bool) -> Vec<Block> {
        let first: HashSet<&str> = if !self.has("picked_first") || searching {
            HashSet::new()
        } else if mind.visible() {
            mind.first.iter().map(String::as_str).collect()
        } else {
            picks.iter().map(String::as_str).collect()
        };
        let home = |at: usize| -> (usize, Option<String>) {
            let hit = &self.ones[at].hit;
            if first.contains(hit.value.as_str()) {
                (0, Some("Picked".into()))
            } else if !searching && holds(self.p.starred.as_ref(), hit) {
                (1, Some("Starred".into()))
            } else if !searching && holds(self.p.recent.as_ref(), hit) {
                (2, Some("Recent".into()))
            } else {
                (3, hit.group.clone())
            }
        };
        let mut out: Vec<(usize, Block)> = Vec::new();
        let mut place: HashMap<(usize, Option<String>), usize> = HashMap::new();
        for row in rows {
            let key = home(row.at);
            let at = *place.entry(key.clone()).or_insert_with(|| {
                let open = searching || !key.1.as_ref().is_some_and(|name| mind.turned.contains(name));
                out.push((key.0, Block { name: key.1.clone(), open, ..Block::default() }));
                out.len() - 1
            });
            out[at].1.lines.push(Line::Pick(row));
        }
        for &one in every {
            if let Some(&at) = place.get(&home(one)) {
                out[at].1.all.push(one);
            }
        }
        out.sort_by_key(|(order, _)| *order);
        out.into_iter().map(|(_, block)| block).collect()
    }

    fn tree(&self, rows: Vec<Row>, mind: &Mind, searching: bool) -> Block {
        let mut lines = Vec::new();
        self.grow(rows, 0, "", mind, searching, &mut lines);
        Block { open: true, lines, ..Block::default() }
    }

    fn grow(&self, rows: Vec<Row>, depth: usize, above: &str, mind: &Mind, searching: bool, out: &mut Vec<Line>) {
        let mut heads: Vec<(Option<String>, Vec<Row>)> = Vec::new();
        for row in rows {
            let path = &self.ones[row.at].path;
            let head = if path.len() > depth + 1 { Some(path[depth].clone()) } else { None };
            match heads.iter_mut().find(|(known, _)| head.is_some() && *known == head) {
                Some((_, all)) => all.push(row),
                None => heads.push((head, vec![row])),
            }
        }
        for (head, all) in heads {
            let Some(name) = head else {
                out.extend(all.into_iter().map(|row| Line::Pick(Row { depth, ..row })));
                continue;
            };
            let path = if above.is_empty() { name.clone() } else { format!("{above}/{name}") };
            let open = searching || mind.only || (self.has("unfolded") != mind.turned.contains(&path));
            out.push(Line::Folder { path: path.clone(), name, depth, open, all: all.iter().map(|row| row.at).collect() });
            if open {
                self.grow(all, depth + 1, &path, mind, searching, out);
            }
        }
    }

    fn row_id(&self, at: usize) -> String {
        format!("{}-{at}", self.list)
    }

    fn named_id(&self, kind: &str, name: &str) -> String {
        format!("{}-{kind}{}", self.list, short_hash(name))
    }

    pub fn stops(&self, board: &Board) -> Vec<String> {
        let mut out = Vec::new();
        if self.has("all") && !self.has("transfer") && self.layout() != "matrix" && !board.found.is_empty() {
            out.push(format!("{}-all", self.list));
        }
        for block in &board.blocks {
            if let Some(name) = block.name.as_ref().filter(|_| self.has("fold") || self.picks_groups()) {
                out.push(self.named_id("g", name));
            }
            for line in block.lines.iter().filter(|_| block.open) {
                match line {
                    Line::Pick(row) if self.ones[row.at].off.is_none() => out.push(self.row_id(row.at)),
                    Line::Pick(_) => {}
                    Line::Folder { path, .. } => out.push(self.named_id("f", path)),
                }
            }
        }
        if board.make.is_some() || board.bulk.is_some() {
            out.push(format!("{}-make", self.list));
        }
        if self.p.more.is_some() {
            out.push(format!("{}-more", self.list));
        }
        out
    }

    fn full(&self, picks: &[String]) -> bool {
        self.p.most().is_some_and(|most| picks.len() >= most)
    }

    fn too_many(&self) -> String {
        match self.p.most() {
            Some(1) => "You can pick only one".into(),
            most => format!("You can pick {} at most", most.unwrap_or_default()),
        }
    }

    pub fn turn(&self, picks: &mut Vec<String>, at: usize, on: bool) -> Result<(), String> {
        let one = &self.ones[at];
        let value = &one.hit.value;
        if picks.contains(value) == on {
            return Ok(());
        }
        if !on {
            if one.locked {
                return Err(format!("{} always stays picked", one.hit.text));
            }
            picks.retain(|have| have != value);
            return Ok(());
        }
        if let Some(why) = &one.off {
            return Err(if why.is_empty() { format!("{} cannot be picked", one.hit.text) } else { why.clone() });
        }
        let known = |have: &String| self.index.get(have).map(|&at| &self.ones[at]);
        let mut next = picks.clone();
        if one.alone {
            next.retain(|have| known(have).is_some_and(|one| one.locked));
        } else {
            next.retain(|have| !known(have).is_some_and(|other| other.alone && !other.locked));
        }
        if self.has("one_per_group") && one.hit.group.is_some() {
            next.retain(|have| !known(have).is_some_and(|other| other.hit.group == one.hit.group && !other.locked));
        }
        if self.full(&next) {
            return Err(self.too_many());
        }
        toggle_value(&mut next, value, self.p.most());
        *picks = next;
        Ok(())
    }

    pub fn turn_all(&self, picks: &mut Vec<String>, targets: &[usize], on: bool) -> Result<(), String> {
        if !on {
            let gone: HashSet<&str> = targets.iter().map(|&at| &self.ones[at]).filter(|one| !one.locked).map(|one| one.hit.value.as_str()).collect();
            picks.retain(|have| !gone.contains(have.as_str()));
            return Ok(());
        }
        let mut have: HashSet<String> = picks.iter().cloned().collect();
        let mut told = Ok(());
        for one in targets.iter().map(|&at| &self.ones[at]).filter(|one| one.off.is_none() && !one.alone) {
            if have.contains(&one.hit.value) {
                continue;
            }
            if self.full(picks) {
                told = Err(self.too_many());
                break;
            }
            have.insert(one.hit.value.clone());
            picks.push(one.hit.value.clone());
        }
        picks.retain(|value| !self.index.get(value).is_some_and(|&at| self.ones[at].alone));
        told
    }

    pub fn mix(&self, picks: &HashSet<&str>, all: &[usize]) -> &'static str {
        let open = || all.iter().map(|&at| &self.ones[at]).filter(|one| !one.alone && (one.off.is_none() || picks.contains(one.hit.value.as_str())));
        let on = open().filter(|one| picks.contains(one.hit.value.as_str())).count();
        if on == 0 {
            "false"
        } else if on == open().count() {
            "true"
        } else {
            "mixed"
        }
    }

    fn refuse(&self, mind: &mut Mind, calm: &mut Calm, deeds: &mut Deeds, why: String) {
        mind.shakes += 1;
        mind.said = why.clone();
        mind.note = Some(why);
        deeds.later.push((3600, Act::Quiet(calm.next())));
    }

    fn summed(&self, picks: &[String]) -> String {
        match self.p.most() {
            Some(most) => format!("{} of {most} picked", picks.len()),
            None => format!("{} picked", picks.len()),
        }
    }

    fn commit(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], next: Vec<String>, undo: bool, deeds: &mut Deeds) {
        let before = self.now(mind, chosen).to_vec();
        if next == before || self.still() {
            return;
        }
        mind.live = true;
        mind.marked = None;
        mind.note = None;
        mind.said = self.summed(&next);
        let left: HashSet<&str> = next.iter().map(String::as_str).collect();
        let gone: Vec<Ghost> = self.tally(&before).into_iter().enumerate().filter(|(_, (value, _))| !left.contains(value.as_str())).map(|(at, (value, _))| Ghost { at, value }).collect();
        if undo && self.has("undo") && !gone.is_empty() {
            let what = if gone.len() == 1 { self.text(mind, &gone[0].value) } else { plural(gone.len(), "choice", "choices") };
            mind.undo = Some((format!("Removed {what}"), before));
            deeds.later.push((7000, Act::Forget(calm.next())));
        } else if !undo {
            mind.undo = None;
        }
        if self.has("apply") {
            mind.base = chosen.to_vec();
            mind.draft = (next != chosen).then_some(next);
            return;
        }
        if gone.len() <= 6 {
            mind.ghosts = gone;
            deeds.later.push((190, Act::Gone));
        }
        self.publish(next, deeds);
    }

    fn publish(&self, next: Vec<String>, deeds: &mut Deeds) {
        if let Some(change) = &self.p.change {
            let (change, all) = (Rc::clone(change), next.clone());
            deeds.calls.push(Box::new(move || change(all)));
        }
        deeds.picks = Some(next);
    }

    fn home(&self, board: &Board, picks: &[String]) -> Option<String> {
        if self.finds() && !self.has("sheet") {
            return Some(format!("{}-search", self.list));
        }
        self.first_row(board, picks)
    }

    fn first_row(&self, board: &Board, picks: &[String]) -> Option<String> {
        let mut rows = board.blocks.iter().filter(|block| block.open).flat_map(|block| &block.lines).filter_map(|line| match line {
            Line::Pick(row) if self.ones[row.at].off.is_none() => Some(row.at),
            _ => None,
        });
        let first = rows.clone().next();
        let have: HashSet<&str> = picks.iter().map(String::as_str).collect();
        rows.find(|&at| have.contains(self.ones[at].hit.value.as_str())).or(first).map(|at| self.row_id(at)).or_else(|| self.stops(board).into_iter().next())
    }

    fn raise(&self, mind: &mut Mind, chosen: &[String], deeds: &mut Deeds) {
        mind.raised = true;
        mind.typed.clear();
        mind.first = chosen.to_vec();
        deeds.focus = self.home(&self.board(mind, chosen), chosen);
        deeds.tell(self.p.opened.as_ref(), "");
    }

    fn close(&self, mind: &mut Mind, back: bool, deeds: &mut Deeds) {
        if self.stays() || !mind.visible() {
            return;
        }
        if mind.raised {
            mind.raised = false;
            self.shut(mind, deeds);
        } else {
            mind.shut = true;
        }
        if back {
            deeds.focus = Some(self.id.clone());
        }
    }

    fn shut(&self, mind: &mut Mind, deeds: &mut Deeds) {
        mind.seen = true;
        mind.typed.clear();
        mind.only = false;
        mind.draft = None;
        mind.note = None;
        mind.peek = None;
        deeds.tell(self.p.closed.as_ref(), "");
    }

    fn back(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], deeds: &mut Deeds) {
        let mut next = self.now(mind, chosen).to_vec();
        let Some(last) = next.last().cloned() else { return };
        if self.index.get(&last).is_some_and(|&at| self.ones[at].locked) {
            return self.refuse(mind, calm, deeds, format!("{} always stays picked", self.text(mind, &last)));
        }
        if mind.marked.as_ref() != Some(&last) {
            mind.live = true;
            mind.said = format!("{} marked. Press Backspace again to remove it", self.text(mind, &last));
            mind.marked = Some(last);
            return;
        }
        next.retain(|have| *have != last);
        self.commit(mind, calm, chosen, next, true, deeds);
    }

    fn take(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], board: &Board, deeds: &mut Deeds) {
        if let Some((all, lost)) = &board.bulk {
            let mut next = self.now(mind, chosen).to_vec();
            let mails: Vec<String> = lost.iter().filter(|one| self.has("invite") && verdict("email", one).0).cloned().collect();
            let lost: Vec<&str> = lost.iter().filter(|one| !mails.contains(one)).map(String::as_str).collect();
            let mut told = self.turn_all(&mut next, all, true);
            for mail in mails {
                if self.full(&next) {
                    told = Err(self.too_many());
                } else if !next.contains(&mail) {
                    next.push(mail);
                }
            }
            let added = next.len().saturating_sub(self.now(mind, chosen).len());
            self.commit(mind, calm, chosen, next, false, deeds);
            mind.typed.clear();
            if let Err(why) = told {
                return self.refuse(mind, calm, deeds, why);
            }
            let words = if lost.is_empty() { format!("Added {added}") } else { format!("Added {added}. Not found: {}", lost.join(", ")) };
            mind.said = words.clone();
            mind.note = Some(words);
            deeds.later.push((8000, Act::Quiet(calm.next())));
            return;
        }
        let Some(text) = &board.make else { return };
        let mut next = self.now(mind, chosen).to_vec();
        if self.full(&next) {
            return self.refuse(mind, calm, deeds, self.too_many());
        }
        if self.has("make") {
            if !mind.made.contains(text) {
                mind.made.push(text.clone());
            }
            deeds.tell(self.p.made.as_ref(), text.clone());
        }
        if !next.contains(text) {
            next.push(text.clone());
        }
        mind.typed.clear();
        self.commit(mind, calm, chosen, next, false, deeds);
    }

    fn pick(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], at: usize, press: &Press, deeds: &mut Deeds) {
        let picks = self.now(mind, chosen).to_vec();
        let mut next = picks.clone();
        let value = &self.ones[at].hit.value;
        let on = !picks.contains(value);
        let board = self.board(mind, &picks);
        let told = match calm.from.filter(|from| press.shift && *from != at) {
            Some(from) => {
                let rows: Vec<usize> = board.blocks.iter().filter(|block| block.open).flat_map(|block| &block.lines).filter_map(|line| match line { Line::Pick(row) => Some(row.at), _ => None }).collect();
                let spot = |one: usize| rows.iter().position(|&row| row == one);
                match (spot(from), spot(at)) {
                    (Some(a), Some(b)) => self.turn_all(&mut next, &rows[a.min(b)..=a.max(b)], on),
                    _ => self.turn(&mut next, at, on),
                }
            }
            None => self.turn(&mut next, at, on),
        };
        calm.from = Some(at);
        if self.p.search.is_some() && !mind.known.iter().any(|(known, _)| known == value) {
            mind.known.push((value.clone(), self.ones[at].hit.text.clone()));
        }
        let by_key = press.pointer.is_empty();
        let stops = self.stops(&board);
        self.commit(mind, calm, chosen, next, !on, deeds);
        if by_key {
            let after = self.stops(&self.board(mind, deeds.picks.as_deref().unwrap_or_else(|| self.now(mind, chosen))));
            let me = self.row_id(at);
            if self.has("transfer") || !after.contains(&me) {
                let place = stops.iter().position(|stop| *stop == me).unwrap_or(0);
                deeds.focus = after.get(place.min(after.len().saturating_sub(1))).cloned().or_else(|| self.finds().then(|| format!("{}-search", self.list)));
            }
        }
        if let Err(why) = told {
            self.refuse(mind, calm, deeds, why);
        }
    }

    fn amount(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], at: usize, more: bool, deeds: &mut Deeds) {
        let mut next = self.now(mind, chosen).to_vec();
        let one = &self.ones[at];
        let have = next.iter().filter(|value| **value == one.hit.value).count();
        let last = next.iter().rposition(|value| *value == one.hit.value);
        match (last, more) {
            (None, true) => if let Err(why) = self.turn(&mut next, at, true) { return self.refuse(mind, calm, deeds, why) },
            (None, false) => return,
            (Some(_), true) if have >= whole(self.p.up_to).unwrap_or(99) => return self.refuse(mind, calm, deeds, format!("{have} is the most of {}", one.hit.text)),
            (Some(_), true) if self.full(&next) => return self.refuse(mind, calm, deeds, self.too_many()),
            (Some(last), true) => next.insert(last + 1, one.hit.value.clone()),
            (Some(_), false) if have == 1 && one.locked => return self.refuse(mind, calm, deeds, format!("{} always stays picked", one.hit.text)),
            (Some(last), false) => drop(next.remove(last)),
        }
        let now = next.iter().filter(|value| **value == one.hit.value).count();
        self.commit(mind, calm, chosen, next, false, deeds);
        mind.said = format!("{now} {}", one.hit.text);
    }

    fn shift(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], value: &str, back: bool, deeds: &mut Deeds) {
        let mut all = self.tally(self.now(mind, chosen));
        let Some(at) = all.iter().position(|(have, _)| have == value) else { return };
        let to = if back { at.checked_sub(1) } else { Some(at + 1).filter(|to| *to < all.len()) };
        let Some(to) = to else { return };
        all.swap(at, to);
        self.reorder(mind, calm, chosen, all, deeds);
        mind.said = format!("{} is now number {}", self.text(mind, value), to + 1);
    }

    fn reorder(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], all: Vec<(String, usize)>, deeds: &mut Deeds) {
        let next = all.into_iter().flat_map(|(value, count)| std::iter::repeat(value).take(count)).collect();
        self.commit(mind, calm, chosen, next, false, deeds);
    }

    fn walk(&self, stops: &[String], me: &str, key: &str) -> Option<Option<String>> {
        let at = stops.iter().position(|stop| stop == me)?;
        let last = stops.len() - 1;
        let wide = self.columns();
        let to = match key {
            "ArrowDown" => (at + wide).min(last),
            "ArrowUp" if at < wide => return Some(None),
            "ArrowUp" => at - wide,
            "ArrowRight" if self.many_ways() => (at + 1).min(last),
            "ArrowLeft" if self.many_ways() => at.saturating_sub(1),
            "Home" => 0,
            "End" => last,
            "PageDown" => (at + 10).min(last),
            "PageUp" => at.saturating_sub(10),
            _ => return None,
        };
        Some(stops.get(to).cloned())
    }

    fn jump(&self, board: &Board, calm: &mut Calm, from: Option<&str>, letter: &str, deeds: &mut Deeds) {
        calm.ahead.push_str(&letter.to_lowercase());
        deeds.later.push((500, Act::Hush(calm.next())));
        let stops = self.stops(board);
        let rows: Vec<(String, String)> = board.blocks.iter().filter(|block| block.open).flat_map(|block| &block.lines).map(|line| match line {
            Line::Pick(row) => (self.row_id(row.at), self.ones[row.at].hit.text.to_lowercase()),
            Line::Folder { path, name, .. } => (self.named_id("f", path), name.to_lowercase()),
        }).filter(|(id, _)| stops.contains(id)).collect();
        let at = from.and_then(|from| rows.iter().position(|(id, _)| id == from));
        let start = match at {
            Some(at) if calm.ahead.chars().count() == 1 => at + 1,
            Some(at) => at,
            None => 0,
        };
        if let Some(to) = (0..rows.len()).map(|step| (start + step) % rows.len()).find(|&to| rows[to].1.starts_with(&calm.ahead)) {
            deeds.focus = Some(rows[to].0.clone());
        }
    }

    fn row_key(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], id: &str, press: &Press, deeds: &mut Deeds) {
        let picks = self.now(mind, chosen).to_vec();
        let board = self.board(mind, &picks);
        let key = press.key.as_str();
        if key == "Escape" {
            if mind.raised {
                self.close(mind, true, deeds);
            }
            return;
        }
        let at = id.strip_prefix(&format!("{}-", self.list)).and_then(|at| at.parse::<usize>().ok()).filter(|at| *at < self.ones.len());
        if self.has("transfer") && at.is_some_and(|at| picks.contains(&self.ones[at].hit.value)) {
            let right: Vec<String> = self.tally(&picks).iter().filter_map(|(value, _)| self.index.get(value)).map(|&at| self.row_id(at)).collect();
            if let Some(Some(to)) = self.walk(&right, id, key) {
                deeds.focus = Some(to);
            }
            return;
        }
        if let Some(at) = at.filter(|_| self.has("amounts")) {
            match key {
                "+" | "=" | "ArrowRight" => return self.amount(mind, calm, chosen, at, true, deeds),
                "-" | "ArrowLeft" => return self.amount(mind, calm, chosen, at, false, deeds),
                _ => {}
            }
        }
        if matches!(key, "ArrowRight" | "ArrowLeft") && !self.many_ways() {
            return self.unfold(mind, &board, id, key == "ArrowRight", deeds);
        }
        let stops = self.stops(&board);
        match self.walk(&stops, id, key) {
            Some(Some(to)) => {
                if press.shift && matches!(key, "ArrowDown" | "ArrowUp") {
                    let next_at = to.strip_prefix(&format!("{}-", self.list)).and_then(|at| at.parse::<usize>().ok());
                    let pair: Vec<usize> = at.into_iter().chain(next_at).collect();
                    let mut next = picks;
                    let told = self.turn_all(&mut next, &pair, true);
                    self.commit(mind, calm, chosen, next, false, deeds);
                    if let Err(why) = told {
                        self.refuse(mind, calm, deeds, why);
                    }
                }
                deeds.focus = Some(to);
            }
            Some(None) if self.finds() => deeds.focus = Some(format!("{}-search", self.list)),
            Some(None) => {}
            None if one_letter(key) && !press.command && !press.alt => {
                if self.finds() {
                    deeds.focus = Some(format!("{}-search", self.list));
                } else {
                    self.jump(&board, calm, Some(id), key, deeds);
                }
            }
            None if key == "Backspace" && self.finds() => deeds.focus = Some(format!("{}-search", self.list)),
            None => {}
        }
    }

    fn unfold(&self, mind: &mut Mind, board: &Board, id: &str, open: bool, deeds: &mut Deeds) {
        let mut above: Option<String> = None;
        for block in &board.blocks {
            if let Some(name) = block.name.as_ref().filter(|_| self.has("fold")) {
                let head = self.named_id("g", name);
                let inside = block.lines.iter().any(|line| matches!(line, Line::Pick(row) if self.row_id(row.at) == id));
                if head == id && block.open != open {
                    turn_name(&mut mind.turned, name);
                }
                if inside && !open {
                    deeds.focus = Some(head);
                }
            }
            for line in &block.lines {
                match line {
                    Line::Folder { path, open: now, .. } => {
                        if self.named_id("f", path) == id {
                            if *now != open {
                                turn_name(&mut mind.turned, path);
                            } else if !open {
                                above = path.rsplit_once('/').map(|(above, _)| above.to_string());
                            }
                        }
                    }
                    Line::Pick(row) if self.row_id(row.at) == id && !open => {
                        let path = &self.ones[row.at].path;
                        above = (path.len() > 1).then(|| path[..path.len() - 1].join("/"));
                    }
                    Line::Pick(_) => {}
                }
            }
        }
        if let Some(path) = above {
            deeds.focus = Some(self.named_id("f", &path));
        }
    }

    fn trigger_key(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], press: &Press, deeds: &mut Deeds) {
        if self.still() {
            return;
        }
        let letter = one_letter(&press.key) && !press.command && !press.alt;
        match press.key.as_str() {
            "ArrowDown" | "ArrowUp" if mind.visible() => deeds.focus = self.first_row(&self.board(mind, self.now(mind, chosen)), self.now(mind, chosen)),
            "ArrowDown" | "ArrowUp" => self.raise(mind, chosen, deeds),
            "Escape" if mind.raised => self.close(mind, true, deeds),
            "Escape" if mind.marked.is_some() => mind.marked = None,
            "Backspace" | "Delete" => self.back(mind, calm, chosen, deeds),
            key if letter => {
                if !mind.visible() {
                    self.raise(mind, chosen, deeds);
                }
                if !self.finds() {
                    deeds.focus = None;
                    let board = self.board(mind, chosen);
                    self.jump(&board, calm, None, key, deeds);
                    if deeds.focus.is_none() {
                        deeds.focus = self.first_row(&board, chosen);
                    }
                }
            }
            _ => {}
        }
    }

    fn seek_key(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], press: &Press, deeds: &mut Deeds) {
        let picks = self.now(mind, chosen).to_vec();
        match press.key.as_str() {
            "ArrowDown" => {
                let board = self.board(mind, &picks);
                deeds.focus = self.stops(&board).into_iter().next();
            }
            "Enter" => {
                let board = self.board(mind, &picks);
                if board.bulk.is_some() || (board.make.is_some() && board.found.is_empty()) {
                    return self.take(mind, calm, chosen, &board, deeds);
                }
                if mind.typed.trim().is_empty() {
                    return;
                }
                let first = board.blocks.iter().flat_map(|block| &block.lines).find_map(|line| match line {
                    Line::Pick(row) if self.ones[row.at].off.is_none() => Some(row.at),
                    _ => None,
                });
                if let Some(at) = first {
                    self.pick(mind, calm, chosen, at, &Press { pointer: "key".into(), ..Press::default() }, deeds);
                    if mind.note.is_none() {
                        self.typed(mind, calm, String::new(), deeds);
                    }
                }
            }
            "Backspace" if mind.typed.is_empty() => self.back(mind, calm, chosen, deeds),
            "a" | "A" if press.command && mind.typed.is_empty() && self.has("all") => self.act_all(mind, calm, chosen, Some(true), deeds),
            "Escape" if mind.raised => self.close(mind, true, deeds),
            _ => {}
        }
    }

    fn typed(&self, mind: &mut Mind, calm: &mut Calm, text: String, deeds: &mut Deeds) {
        if mind.typed == text {
            return;
        }
        mind.typed = text;
        mind.marked = None;
        mind.peek = None;
        if self.p.search.is_some() {
            deeds.later.push((whole(self.p.wait).unwrap_or(250) as u32, Act::Settle(calm.next())));
        }
    }

    fn act_all(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], want: Option<bool>, deeds: &mut Deeds) {
        let mut next = self.now(mind, chosen).to_vec();
        let board = self.board(mind, &next);
        let have: HashSet<&str> = next.iter().map(String::as_str).collect();
        let on = want.unwrap_or_else(|| self.mix(&have, &board.found) != "true");
        let told = self.turn_all(&mut next, &board.found, on);
        self.commit(mind, calm, chosen, next, !on, deeds);
        if let Err(why) = told {
            self.refuse(mind, calm, deeds, why);
        }
    }

    pub fn act(&self, mind: &mut Mind, calm: &mut Calm, chosen: &[String], act: &Act, press: &Press) -> Deeds {
        let mut deeds = Deeds::default();
        let picks = self.now(mind, chosen).to_vec();
        match act {
            Act::Toggled => {
                if mind.shut {
                    mind.shut = false;
                    mind.open = false;
                    self.shut(mind, &mut deeds);
                } else if mind.open {
                    mind.open = false;
                    self.shut(mind, &mut deeds);
                } else {
                    mind.open = true;
                    mind.raised = false;
                    mind.live = true;
                    mind.typed.clear();
                    mind.first = chosen.to_vec();
                    deeds.tell(self.p.opened.as_ref(), "");
                }
            }
            Act::Trigger => self.trigger_key(mind, calm, chosen, press, &mut deeds),
            Act::Pressed => if mind.raised {
                mind.cooling = true;
                self.close(mind, true, &mut deeds);
                deeds.later.push((0, Act::Cool));
            },
            Act::Typed => {
                self.typed(mind, calm, press.value.clone(), &mut deeds);
                if calm.paste {
                    calm.paste = false;
                    let board = self.board(mind, &picks);
                    if board.bulk.is_some() {
                        self.take(mind, calm, chosen, &board, &mut deeds);
                        mind.typed = press.value.clone();
                        deeds.later.push((0, Act::Blank));
                    }
                }
            }
            Act::Pasted => {
                calm.paste = press.data.contains([',', ';', '\n']) && (self.has("paste") || self.has("invite"));
                if calm.paste && press.data.contains('\n') {
                    calm.paste = false;
                    let before = std::mem::replace(&mut mind.typed, press.data.clone());
                    let board = self.board(mind, &picks);
                    self.take(mind, calm, chosen, &board, &mut deeds);
                    mind.typed = before;
                    deeds.later.push((0, Act::Blank));
                }
            }
            Act::Seek => self.seek_key(mind, calm, chosen, press, &mut deeds),
            Act::Row(id) => self.row_key(mind, calm, chosen, id, press, &mut deeds),
            Act::Pick(at) => self.pick(mind, calm, chosen, *at, press, &mut deeds),
            Act::Peek(at) => mind.peek = Some(*at),
            Act::Drop(value) => {
                let next = picks.iter().filter(|have| *have != value).cloned().collect();
                let all = self.tally(&picks);
                let place = all.iter().position(|(have, _)| have == value).unwrap_or(0);
                if press.pointer.is_empty() {
                    let near = all.get(place + 1).or_else(|| place.checked_sub(1).and_then(|place| all.get(place)));
                    deeds.focus = Some(near.map_or_else(|| self.id.clone(), |(value, _)| self.named_id("x", value)));
                }
                self.commit(mind, calm, chosen, next, true, &mut deeds);
            }
            Act::Clear if picks.is_empty() => {}
            Act::Clear => {
                let next = picks.iter().filter(|have| self.index.get(*have).is_some_and(|&at| self.ones[at].locked)).cloned().collect();
                if !mind.visible() && !self.stays() {
                    deeds.focus = Some(self.id.clone());
                }
                self.commit(mind, calm, chosen, next, true, &mut deeds);
            }
            Act::All => self.act_all(mind, calm, chosen, None, &mut deeds),
            Act::Invert => {
                let have: HashSet<&str> = picks.iter().map(String::as_str).collect();
                let (on, off): (Vec<usize>, Vec<usize>) = self.board(mind, &picks).found.iter().partition(|&&at| have.contains(self.ones[at].hit.value.as_str()));
                let mut next = picks.clone();
                let told = self.turn_all(&mut next, &on, false).and_then(|()| self.turn_all(&mut next, &off, true));
                self.commit(mind, calm, chosen, next, true, &mut deeds);
                if let Err(why) = told {
                    self.refuse(mind, calm, &mut deeds, why);
                }
            }
            Act::Group(name) => {
                let board = self.board(mind, &picks);
                let all = board.blocks.iter().find_map(|block| {
                    let own = block.name.as_ref() == Some(name) && !self.has("tree");
                    if own { return Some(block.all.clone()) }
                    block.lines.iter().find_map(|line| match line { Line::Folder { path, all, .. } if path == name => Some(all.clone()), _ => None })
                }).unwrap_or_default();
                let mut next = picks.clone();
                let have: HashSet<&str> = picks.iter().map(String::as_str).collect();
                let on = self.mix(&have, &all) != "true";
                let told = self.turn_all(&mut next, &all, on);
                self.commit(mind, calm, chosen, next, !on, &mut deeds);
                if let Err(why) = told {
                    self.refuse(mind, calm, &mut deeds, why);
                }
            }
            Act::Fold(name) => turn_name(&mut mind.turned, name),
            Act::Preset(at) => if let Some(preset) = self.p.presets.as_ref().and_then(|all| all.0.get(*at)) {
                let targets: Vec<usize> = pieces(preset.hint.as_deref().unwrap_or_default()).iter().filter_map(|name| self.ones.iter().position(|one| one.hit.value == *name || one.hit.text == *name)).collect();
                let mut next: Vec<String> = picks.iter().filter(|have| self.index.get(*have).is_some_and(|&at| self.ones[at].locked)).cloned().collect();
                let told = self.turn_all(&mut next, &targets, true);
                self.commit(mind, calm, chosen, next, false, &mut deeds);
                if let Err(why) = told {
                    self.refuse(mind, calm, &mut deeds, why);
                }
            },
            Act::More => deeds.tell(self.p.more.as_ref(), mind.typed.clone()),
            Act::Less(at) => self.amount(mind, calm, chosen, *at, false, &mut deeds),
            Act::Plus(at) => self.amount(mind, calm, chosen, *at, true, &mut deeds),
            Act::Only(at) => {
                let mut next: Vec<String> = picks.iter().filter(|have| self.index.get(*have).is_some_and(|&at| self.ones[at].locked)).cloned().collect();
                if self.turn(&mut next, *at, true).is_ok() {
                    self.commit(mind, calm, chosen, next, true, &mut deeds);
                }
            }
            Act::Make => {
                let board = self.board(mind, &picks);
                self.take(mind, calm, chosen, &board, &mut deeds);
                if press.pointer.is_empty() {
                    deeds.focus = Some(format!("{}-search", self.list));
                }
            }
            Act::Mean => if let Some(mean) = self.board(mind, &picks).mean {
                self.typed(mind, calm, mean, &mut deeds);
                deeds.focus = Some(format!("{}-search", self.list));
            },
            Act::Retry => deeds.tell(self.p.retry.as_ref(), mind.typed.clone()),
            Act::Foot => {
                deeds.tell(self.p.act.as_ref(), "");
                self.close(mind, true, &mut deeds);
            }
            Act::Apply => {
                if mind.draft.as_ref().map_or(true, |draft| draft.len() < whole(self.p.min).unwrap_or(0)) {
                    return deeds;
                }
                if let Some(next) = mind.draft.take() {
                    mind.said = self.summed(&next);
                    self.publish(next, &mut deeds);
                }
                self.close(mind, true, &mut deeds);
            }
            Act::Cancel => {
                mind.draft = None;
                self.close(mind, true, &mut deeds);
            }
            Act::Undo => if let Some((_, before)) = mind.undo.take() {
                self.commit(mind, calm, chosen, before, false, &mut deeds);
                mind.said = "Brought back".into();
            },
            Act::View => mind.only = !mind.only,
            Act::Move(value, back) => {
                self.shift(mind, calm, chosen, value, *back, &mut deeds);
                deeds.focus = press.pointer.is_empty().then(|| self.named_id(if *back { "u" } else { "d" }, value));
            }
            Act::Held(value) => match press.key.as_str() {
                "ArrowLeft" | "ArrowUp" if press.alt && self.sorts() => {
                    self.shift(mind, calm, chosen, value, true, &mut deeds);
                    deeds.focus = Some(self.named_id("x", value));
                }
                "ArrowRight" | "ArrowDown" if press.alt && self.sorts() => {
                    self.shift(mind, calm, chosen, value, false, &mut deeds);
                    deeds.focus = Some(self.named_id("x", value));
                }
                "ArrowLeft" | "ArrowRight" => {
                    let all = self.tally(&picks);
                    let at = all.iter().position(|(have, _)| have == value).unwrap_or(0);
                    let to = if press.key == "ArrowLeft" { at.checked_sub(1) } else { Some(at + 1) };
                    deeds.focus = to.and_then(|to| all.get(to)).map(|(value, _)| self.named_id("x", value));
                }
                "Backspace" | "Delete" => return self.act(mind, calm, chosen, &Act::Drop(value.clone()), &Press::default()),
                _ => {}
            },
            Act::Drag(value) => mind.drag = Some(value.clone()),
            Act::Over(value) => if mind.drag.is_some() && mind.over.as_ref() != Some(value) { mind.over = Some(value.clone()) },
            Act::Placed => if let (Some(from), Some(to)) = (mind.drag.take(), mind.over.take()) {
                let mut all = self.tally(&picks);
                let spot = |name: &str| all.iter().position(|(have, _)| have == name);
                if let (Some(from), Some(to)) = (spot(&from), spot(&to)) {
                    let one = all.remove(from);
                    all.insert(to.min(all.len()), one);
                    self.reorder(mind, calm, chosen, all, &mut deeds);
                }
            },
            Act::Rested => {
                mind.drag = None;
                mind.over = None;
            }
            Act::Left => self.close(mind, false, &mut deeds),
            Act::Settle(tick) => if *tick == calm.tick && !(mind.typed.trim().chars().count() < whole(self.p.find_from).unwrap_or(0)) {
                deeds.tell(self.p.search.as_ref(), mind.typed.trim().to_string());
            },
            Act::Hush(tick) => if *tick == calm.tick { calm.ahead.clear() },
            Act::Here => {}
            Act::Cool => mind.cooling = false,
            Act::Blank => mind.typed.clear(),
            Act::Quiet(tick) => if *tick == calm.tick { mind.note = None },
            Act::Forget(tick) => if *tick == calm.tick { mind.undo = None },
            Act::Gone => mind.ghosts.clear(),
        }
        deeds
    }

    fn sorts(&self) -> bool {
        self.has("sortable") || self.has("ranked")
    }

    fn problem(&self, mind: &Mind, picks: &[String]) -> Option<String> {
        if let Some(error) = &self.p.error {
            return Some(error.clone());
        }
        let least = whole(self.p.min).unwrap_or(0).max(usize::from(self.has("required")));
        (mind.seen && !mind.visible() && picks.len() < least).then(|| if least == 1 { "Pick at least one".into() } else { format!("Pick at least {least}") })
    }

    fn busy(&self) -> bool {
        waits(self.p.loading, &self.p.look) == Some(true)
    }
}

fn turn_name(list: &mut Vec<String>, name: &str) {
    match list.iter().position(|have| have == name) {
        Some(at) => drop(list.remove(at)),
        None => list.push(name.to_string()),
    }
}

impl Kit {
    pub fn draw(&self, mind: &Mind, chosen: &[String]) -> Part {
        let picks = self.now(mind, chosen);
        let shown = if self.stays() { picks } else { chosen };
        let board = self.board(mind, picks);
        let look = &self.p.look;
        let problem = self.problem(mind, chosen);
        let note = problem.is_some() || self.p.good.is_some() || self.p.warn.is_some() || self.p.hint.is_some();
        let bar = self.has("bar") && !self.stays();
        let base = cx(&[css::OUTER, "ot-ms group/select grid min-w-0 gap-1.5 [anchor-scope:--ot,--ms-more]", if bar { "w-fit max-w-full" } else { "w-full" }]);
        let hue = css::hue(look.color_or(Color::Primary));
        let mut root = Part::new("div", look.finish(&base)).set("data-size", look.size.name()).set("data-hue", hue).when(mind.live, "data-live", "true").when(mind.visible(), "data-open", "true").when(self.has("disabled"), "data-off", "true");
        root = root.add(Part::new("style", "").say(self.sheet(shown, mind)));
        if !self.stays() {
            root = root.on("focusin", Act::Here).on("focusout", Act::Left);
        }
        let inside = bar || (self.has("float") && !self.stays());
        root = root.add(self.head(shown, inside));
        let described = [note.then(|| format!("{}-hint", self.id)), (!shown.is_empty()).then(|| format!("{}-now", self.id))].into_iter().flatten().collect::<Vec<_>>().join(" ");
        if self.stays() {
            let mut wide = self.wide(mind, picks, &board, &described);
            if let Some(first) = self.stops(&board).first() {
                reach(&mut wide, first);
            }
            if let Some(&at) = picks.first().filter(|_| self.has("transfer")).and_then(|value| self.index.get(value)) {
                reach(&mut wide, &self.row_id(at));
            }
            root = root.add(wide);
        } else {
            root = root.add(self.boxed(mind, shown, problem.is_some(), &described));
            if !self.has("readonly") {
                root = root.add(self.panel(mind, picks, &board));
            }
            if self.has("one_line") || self.has("stack") {
                root = root.add(self.card(mind, shown));
            }
        }
        if self.has("below") || self.has("ranked") {
            root = root.add(self.ranking(mind, shown));
        }
        root = root.add(self.undo_line(mind));
        if let Some(note) = mind.note.as_ref().filter(|_| !mind.visible() && !self.stays()) {
            root = root.add(Part::new("p", "ot-ms-say").set("data-tone", "bad").say(note.clone()));
        }
        if let Some(name) = &self.p.name {
            let hidden = |value: String| Part::new("input", "").set("type", "hidden").set("name", name.clone()).set("value", value);
            if self.has("separate") {
                root = root.all(chosen.iter().map(|value| hidden(value.clone())));
            } else {
                root = root.add(hidden(chosen.join(",")));
            }
        }
        let own = self.p.error.is_some();
        let message = problem.map(|error| Part::new("p", ERROR).put("role", Some(if own { "alert" } else { "status" })).say(error))
            .or_else(|| self.p.good.as_ref().map(|good| Part::new("p", "ot-ms-say").set("data-tone", "good").say(good.clone())))
            .or_else(|| self.p.warn.as_ref().map(|warn| Part::new("p", "ot-ms-say").set("data-tone", "warn").say(warn.clone())))
            .or_else(|| self.p.hint.as_ref().map(|hint| Part::new("p", MESSAGE).say(hint.clone())));
        root = root.add(message.map(|message| message.set("id", format!("{}-hint", self.id))));
        if !shown.is_empty() {
            root = root.add(Part::new("span", "sr-only").set("id", format!("{}-now", self.id)).say(self.spoken(mind, shown)));
        }
        root.add(Part::new("span", "sr-only").set("role", "status").say(mind.said.clone())).add(self.sample())
    }

    fn spoken(&self, mind: &Mind, shown: &[String]) -> String {
        let all = self.tally(shown);
        let names: Vec<String> = all.iter().take(5).map(|(value, _)| self.text(mind, value)).collect();
        let more = all.len().saturating_sub(5);
        format!("{}: {}{}", self.summed(shown), names.join(", "), if more > 0 { format!(" and {}", plural(more, "other", "others")) } else { String::new() })
    }

    fn sample(&self) -> Part {
        let rows = if self.ones.is_empty() { "ot-ms-find ot-ms-lens ot-ms-input ot-ms-row ot-ms-box-mark ot-ms-words ot-ms-text" } else { "" };
        let class = cx(&[rows, self.p.option_class.as_deref().unwrap_or_default(),self.p.chip_class.as_deref().unwrap_or_default(), self.p.panel_class.as_deref().unwrap_or_default()]);
        Part::new("span", class).set("hidden", "").set("aria-hidden", "true")
    }

    fn head(&self, shown: &[String], inside: bool) -> Option<Part> {
        let label = self.p.label.as_ref()?;
        if inside {
            return None;
        }
        let field = Field::<()> { look: self.p.look.clone(), label_class: self.p.label_class.clone(), ..Field::default() };
        let class = cx(&[&field.label_classes(), if self.has("hide_label") { "sr-only" } else { "" }]);
        let tag = if self.stays() { "span" } else { "label" };
        let mut name = Part::new(tag, class).set("id", format!("{}-label", self.id)).say(label.clone());
        if !self.stays() {
            name = name.set("for", self.id.clone());
        }
        if self.has("required") {
            name = name.add(Part::new("span", "text-red-500").set("aria-hidden", "true").say("*"));
        }
        if self.has("optional") {
            name = name.add(Part::new("span", "ot-ms-quiet").say("Optional"));
        }
        let count = self.has("counter").then(|| Part::new("span", "ot-ms-tally").when(self.full(shown), "data-full", "true").say(match self.p.most() {
            Some(most) => format!("{}/{most}", shown.len()),
            None => shown.len().to_string(),
        }));
        Some(match count {
            Some(count) => Part::new("div", "ot-ms-top").add(name).add(count),
            None => name,
        })
    }

    fn face(&self, at: usize, small: bool) -> Option<Part> {
        let one = &self.ones[at];
        let size = if small { "small" } else { "large" };
        if let Some(src) = &one.hit.picture {
            let shape = if self.is("people") { "round" } else { "tile" };
            return Some(Part::new("img", "ot-ms-face").set("src", src.clone()).set("alt", "").set("data-shape", shape).set("data-large", size));
        }
        if let Some(icon) = &one.hit.icon {
            let kind = if icon.is_svg() { "tile" } else { "plain" };
            return Some(Part::sign("ot-ms-face", icon.clone()).set("data-shape", kind).set("data-large", size));
        }
        if let Some(dot) = &one.dot {
            return Some(Part::sign("ot-ms-face", dot.clone()).set("data-shape", "dot").set("data-large", size));
        }
        if self.is("people") {
            return Some(self.portrait(&one.hit.text, size));
        }
        (self.is("label") && !small).then(|| Part::new("span", "ot-ms-dot").set("aria-hidden", "true").put("data-hue", one.hue))
    }

    fn portrait(&self, name: &str, size: &str) -> Part {
        let short = initials(name.split('@').next().unwrap_or(name));
        Part::sign("ot-ms-face", Visual::Text(short)).set("data-shape", "round").set("data-large", size).set("data-hue", css::hue(Color::from_text(name)))
    }

    fn chip(&self, mind: &Mind, value: &str, count: usize) -> Part {
        let text = self.text(mind, value);
        let at = self.index.get(value).copied();
        let locked = at.is_some_and(|at| self.ones[at].locked);
        let hue = at.and_then(|at| self.ones[at].hue);
        let face = match at {
            Some(at) => self.face(at, true),
            None => (self.is("people") || self.has("invite")).then(|| self.portrait(value, "small")),
        };
        let mut chip = Part::new("span", cx(&["ot-ms-chip", self.p.chip_class.as_deref().unwrap_or_default()])).put("data-hue", hue).when(mind.marked.as_deref() == Some(value), "data-marked", "true").key(value);
        if let Some(full) = at.map(|at| &self.ones[at].path).filter(|path| path.len() > 1) {
            chip = chip.set("title", full.join(" / "));
        }
        if self.sorts() && !self.still() {
            chip = self.movable(chip, mind, value);
        }
        chip = chip.add(face).add(Part::new("span", "ot-ms-word").say(text.clone()));
        if count > 1 {
            chip = chip.add(Part::new("b", "").say(format!("×{count}")));
        }
        if locked {
            return chip.set("data-locked", "true").add(Part::sign("ot-ms-lock", crate::icons::lock()));
        }
        if self.still() && !self.has("disabled") {
            return chip.set("data-locked", "true");
        }
        chip.add(self.cross(value, &text))
    }

    fn cross(&self, value: &str, text: &str) -> Part {
        Part::button("ot-ms-x", Act::Drop(value.to_string())).set("id", self.named_id("x", value)).set("aria-label", format!("Remove {text}")).when(self.has("disabled"), "disabled", "").on("keydown", Act::Held(value.to_string())).add(Part::drawn(crate::icons::x().stroke_width(2.5).into()))
    }

    fn movable(&self, part: Part, mind: &Mind, value: &str) -> Part {
        let value = value.to_string();
        part.set("draggable", "true").when(mind.drag.as_ref() == Some(&value), "data-held", "true").when(mind.over.as_ref() == Some(&value) && mind.drag.as_ref() != Some(&value), "data-over", "true")
            .on("dragstart", Act::Drag(value.clone())).on("dragover", Act::Over(value)).on("drop", Act::Placed).on("dragend", Act::Rested)
    }

    fn ghost(&self, mind: &Mind, value: &str) -> Part {
        let hue = self.index.get(value).and_then(|&at| self.ones[at].hue);
        Part::new("span", cx(&["ot-ms-chip", self.p.chip_class.as_deref().unwrap_or_default()])).set("aria-hidden", "true").set("data-gone", "true").put("data-hue", hue).key(format!("gone {value}")).add(Part::new("span", "ot-ms-word").say(self.text(mind, value))).add(Part::new("span", "ot-ms-x"))
    }

    fn picked_parts(&self, mind: &Mind, shown: &[String]) -> (Vec<Part>, Option<String>) {
        let all = self.tally(shown);
        if all.is_empty() && mind.ghosts.is_empty() {
            return (Vec::new(), None);
        }
        let names = |most: usize| {
            let first: Vec<String> = all.iter().take(most).map(|(value, count)| if *count > 1 { format!("{} ×{count}", self.text(mind, value)) } else { self.text(mind, value) }).collect();
            let rest = all.len().saturating_sub(most);
            match (first.len(), rest) {
                (_, 0) => first.join(", "),
                _ => format!("{} and {rest} more", first.join(", ")),
            }
        };
        if self.has("count") || self.has("below") || self.has("ranked") {
            return (Vec::new(), (!all.is_empty()).then(|| format!("{} selected", shown.len())));
        }
        if self.has("summary") || self.has("bar") {
            return (Vec::new(), (!all.is_empty()).then(|| names(whole(self.p.shown).unwrap_or(2).max(1))));
        }
        if self.has("stack") {
            let most = whole(self.p.shown).unwrap_or(4).max(1);
            let mut pile: Vec<Part> = all.iter().take(most).map(|(value, _)| {
                let text = self.text(mind, value);
                let face = self.index.get(value).and_then(|&at| self.face(at, false)).unwrap_or_else(|| self.portrait(&text, "large"));
                Part::new("span", "ot-ms-seat").set("title", text).key(value.as_str()).add(face)
            }).collect();
            if all.len() > most {
                pile.push(self.rest_button(format!("+{}", all.len() - most)).key("rest"));
            }
            return (vec![Part::new("span", "ot-ms-pile").all(pile)], None);
        }
        let most = self.p.chips(all.len());
        let mut chips: Vec<Part> = all.iter().take(most).map(|(value, count)| self.chip(mind, value, *count)).collect();
        for ghost in mind.ghosts.iter().filter(|ghost| !all.iter().any(|(value, _)| *value == ghost.value)) {
            chips.insert(ghost.at.min(chips.len()), self.ghost(mind, &ghost.value));
        }
        if self.has("one_line") {
            let widths = self.widths(mind, &all[..most]);
            let mut rest = self.rest_button(String::new());
            rest.kids.clear();
            rest = rest.all((0..widths.len()).map(|kept| Part::new("span", "").set("data-kept", kept.to_string()).say(format!("+{}", all.len() - kept))));
            chips.push(rest.key("rest"));
        } else if all.len() > most {
            chips.push(Part::new("span", "ot-ms-chip").set("data-locked", "true").say(format!("and {} more", all.len() - most)).key("rest"));
        }
        (chips, None)
    }

    fn rest_button(&self, text: String) -> Part {
        Part::new("button", "ot-ms-rest").set("type", "button").set("popovertarget", format!("{}-rest", self.id)).set("aria-label", "Show all picks").say(text)
    }

    fn widths(&self, mind: &Mind, all: &[(String, usize)]) -> Vec<f64> {
        let mut sum = 0.0;
        all.iter().take(24).map(|(value, _)| {
            let face = self.index.get(value).is_some_and(|&at| self.face(at, true).is_some());
            sum += (self.text(mind, value).chars().count() as f64 * 0.56).min(11.0) + 3.1 + if face { 1.7 } else { 0.0 };
            sum
        }).collect()
    }

    fn sheet(&self, shown: &[String], mind: &Mind) -> String {
        let mut all = css::sheet(&css::Wants {
            tree: self.has("tree"),
            transfer: self.has("transfer"),
            rank: self.has("below") || self.has("ranked"),
            wide: self.many_ways(),
            sheet: self.has("sheet"),
            about: self.p.about.is_some(),
            amounts: self.has("amounts") || self.has("only"),
        });
        let mut own = String::new();
        if let Some(tall) = self.p.tall {
            own.push_str(&format!("--ms-tall:{}px;", tall.get().clamp(64.0, 960.0)));
        }
        if let Some(width) = self.p.width {
            own.push_str(&format!("--ms-w:{}px;", width.get().clamp(128.0, 1440.0)));
        }
        own.push_str(&format!("--ms-cols:{};", self.columns()));
        all.push_str(&format!("[data-ms=\"{}\"]{{{own}}}", self.uid));
        if self.has("one_line") && !self.stays() {
            let tally = self.tally(shown);
            let widths = self.widths(mind, &tally[..self.p.chips(tally.len())]);
            let total = widths.last().copied().unwrap_or_default();
            let me = format!("[data-ms=\"{}\"]", self.uid);
            let whole = tally.len() == widths.len();
            let mut from = 0.0;
            for kept in 0..=widths.len() {
                let to = widths.get(kept).copied().map(|next| if kept + 1 == widths.len() && whole { total } else { next + 3.2 });
                let to = to.map(|to| to.max(from));
                let range = match to {
                    Some(to) => format!("(min-width:{from:.2}em) and (max-width:{:.2}em)", to - 0.01),
                    None => format!("(min-width:{from:.2}em)"),
                };
                all.push_str(&format!("@container ms-line {range}{{{me} .ot-ms-chip:nth-child(n+{}){{display:none}}{me} .ot-ms-rest>[data-kept=\"{kept}\"]{{display:inline}}{}}}", kept + 1, if kept == widths.len() && whole { format!("{me} .ot-ms-rest{{display:none}}") } else { String::new() }));
                from = to.unwrap_or(from);
            }
        }
        let field = self.skin();
        if field.marks().is_some() {
            all.push_str(&field.sheet());
        }
        all
    }

    fn skin(&self) -> Field<()> {
        let mut look = self.p.look.clone();
        look.words.retain(|word| SKINS.contains(word));
        Field { look, ..Field::default() }
    }

    fn boxed(&self, mind: &Mind, shown: &[String], wrong: bool, described: &str) -> Part {
        let look = &self.p.look;
        let float = self.has("float");
        let bar = self.has("bar");
        let extra = cx(&["ot-box ot-ms-box isolate [anchor-name:--ot] h-auto py-1", if bar { "rounded-full" } else { "" }, if self.has("raised") { RAISED } else { "" }, if self.skin().marks().is_some() { PAPER } else { "" }, look.pick(if float { TALL_H } else { MIN_H })]);
        let skin = self.skin();
        let state = if self.p.good.is_some() { Some("good") } else { self.p.warn.is_some().then_some("warn") };
        let mut boxed = Part::new("div", box_classes(look, &extra, self.p.box_class.as_deref())).put("data-entry", skin.marks()).put("data-state", state).set("data-ms", self.uid.clone()).when(shown.is_empty(), "data-empty", "true").when(self.has("one_line"), "data-line", "true").when(bar, "data-bar", "true");
        if mind.shakes > 0 {
            boxed = boxed.set("data-shake", if mind.shakes % 2 == 0 { "even" } else { "odd" });
        }
        boxed = boxed.all(skin.layers().into_iter().map(|layer| Part::new("span", layer.class).set("aria-hidden", "true")));
        if let Some(icon) = &self.p.icon {
            boxed = boxed.add(Part::sign("ot-ms-slot", icon.clone()));
        }
        if let Some(label) = self.p.label.as_ref().filter(|_| float || bar) {
            let up = !shown.is_empty() || mind.visible();
            let class = cx(&[if float { "ot-ms-float" } else { "ot-ms-tag" }, self.p.label_class.as_deref().unwrap_or_default()]);
            boxed = boxed.add(Part::new("label", class).set("id", format!("{}-label", self.id)).set("for", self.id.clone()).when(up, "data-up", "true").say(label.clone()));
        }
        if let Some(prefix) = &self.p.prefix {
            boxed = boxed.add(Part::new("span", "ot-ms-slot").say(prefix.clone()));
        }
        let (chips, words) = self.picked_parts(mind, shown);
        let line = Part::new("div", "ot-ms-line").all(chips).add(self.trigger(mind, shown, words, wrong, described));
        boxed = boxed.add(line);
        if let Some(suffix) = &self.p.suffix {
            boxed = boxed.add(Part::new("span", "ot-ms-slot").say(suffix.clone()));
        }
        if let Some(on) = waits(self.p.loading, look) {
            let wait = Part::new("span", "ot-ms-wait").when(!on, "hidden", "").add(Part::new("span", crate::kit::button::SPINNER).set("aria-hidden", "true"));
            boxed = boxed.add(wait.add(Part::new("span", "sr-only").set("role", "status").say(if on { "Loading…" } else { "" })));
        }
        if (self.has("clear") || bar) && !shown.is_empty() && !self.still() {
            boxed = boxed.add(Part::button("ot-ms-wipe", Act::Clear).set("aria-label", "Clear all").add(Part::drawn(crate::icons::x().stroke_width(2.25).into())));
        }
        if !self.has("readonly") {
            boxed = boxed.add(Part::sign("ot-ms-chevron", crate::icons::chevron_down()));
        }
        boxed
    }

    fn trigger(&self, mind: &Mind, shown: &[String], words: Option<String>, wrong: bool, described: &str) -> Part {
        let named = self.p.label.is_some();
        let dialog = self.rich();
        let rest = if self.has("float") { None } else { Some(self.p.placeholder.clone().unwrap_or_else(|| "Choose options".into())) };
        let filled = words.is_some();
        let text = words.unwrap_or_else(|| if shown.is_empty() { if self.has("bar") { "Any".into() } else { rest.unwrap_or_else(|| "\u{a0}".into()) } } else { "\u{a0}".into() });
        let mut button = Part::new("button", crate::tw(TRIGGER, self.p.input_class.as_deref())).set("id", self.id.clone()).set("type", "button").on("keydown", Act::Trigger).on("click", Act::Pressed);
        if self.has("readonly") {
            button = button.set("aria-disabled", "true");
        } else {
            button = button.put("popovertarget", (!mind.raised && !mind.cooling).then_some(self.list.clone())).set("aria-haspopup", if dialog { "dialog" } else { "listbox" }).set("aria-expanded", mind.visible().to_string()).set("aria-controls", self.list.clone());
        }
        button = button.when(!filled, "data-empty", "true").when(self.has("disabled"), "disabled", "").when(self.has("autofocus"), "autofocus", "").when(wrong, "aria-invalid", "true").when(self.has("required"), "aria-required", "true").when(self.busy(), "aria-busy", "true").put("aria-describedby", (!described.is_empty()).then_some(described));
        button = if named { button.set("aria-labelledby", format!("{}-label", self.id)) } else { button.set("aria-label", self.p.placeholder.clone().unwrap_or_else(|| "Choose options".into())) };
        button.main = true;
        button.add(Part::new("span", "ot-ms-shown").say(text))
    }

    fn rich(&self) -> bool {
        self.finds() || self.p.presets.is_some() || self.footed() || self.has("sheet") || self.has("tree") || self.p.about.is_some()
    }

    fn footed(&self) -> bool {
        self.p.max.is_some() || self.p.min.is_some() || self.has("apply") || self.p.foot.is_some() || self.p.action.is_some() || self.has("all") || self.has("paste") || self.p.fixed.is_some()
    }

    fn named(&self, part: Part) -> Part {
        match &self.p.label {
            Some(_) => part.set("aria-labelledby", format!("{}-label", self.id)),
            None => part.set("aria-label", self.p.placeholder.clone().unwrap_or_else(|| "Options".into())),
        }
    }

    fn panel(&self, mind: &Mind, picks: &[String], board: &Board) -> Part {
        let rich = self.rich();
        let class = cx(&["ot-ms-panel", self.p.panel_class.as_deref().unwrap_or_default()]);
        let mut panel = Part::new("div", class).set("id", self.list.clone()).set("popover", if mind.shut { "manual" } else { "auto" }).set("tabindex", "-1").set("data-ms", self.uid.clone())
            .set("data-place", self.p.place.clone().unwrap_or_else(|| "bottom".into())).set("data-animate", self.p.animate.clone().unwrap_or_else(|| "pop".into()))
            .when(mind.raised, "data-raised", "true").when(self.has("sheet"), "data-sheet", "true").when(self.p.look.variant == Some(crate::Variant::Glass), "data-glass", "true").on("toggle", Act::Toggled);
        panel = self.named(panel.set("role", if rich { "dialog" } else { "listbox" }).when(!rich, "aria-multiselectable", "true"));
        if self.has("sheet") {
            let done = (!self.has("apply")).then(|| Part::button("ot-ms-act", Act::Left).set("data-main", "true").say("Done"));
            panel = panel.add(Part::new("span", "ot-ms-grab").set("aria-hidden", "true")).add(Part::new("div", "ot-ms-title").add(Part::new("b", "").say(self.p.label.clone().unwrap_or_else(|| "Options".into()))).add(done));
        }
        panel.all(self.inner(mind, picks, board, rich))
    }

    fn inner(&self, mind: &Mind, picks: &[String], board: &Board, rich: bool) -> Vec<Part> {
        let mut out = Vec::new();
        if self.finds() {
            out.push(self.seeker(mind, picks, board));
        }
        if let Some(presets) = &self.p.presets {
            out.push(self.presets(presets, picks));
        }
        let have: HashSet<&str> = picks.iter().map(String::as_str).collect();
        let mut list = Part::new("div", "ot-ms-list").set("data-list", self.layout()).when(self.finds() && !mind.typed.trim().is_empty(), "data-hunt", "true").when(self.busy(), "data-busy", "true");
        if rich {
            let role = if self.has("tree") { "tree" } else { "listbox" };
            list = self.named(list.set("id", format!("{}-options", self.list)).set("role", role).set("aria-multiselectable", "true"));
        }
        if self.has("all") && !board.found.is_empty() && self.layout() != "matrix" {
            list = list.add(self.all_row(mind, &have, board));
        }
        list = list.all(self.rows(mind, picks, &have, board));
        if board.make.is_some() || board.bulk.is_some() {
            list = list.add(self.make_row(board));
        }
        list = list.add(Part::new("i", "ot-ms-glide").set("aria-hidden", "true").key("glide"));
        let mut scroll = Part::new("div", "ot-ms-scroll").when(self.has("sticky"), "data-sticky", "true").add(list).add(self.nothing(mind, board));
        if self.p.more.is_some() && !board.found.is_empty() {
            let id = format!("{}-more", self.list);
            scroll = scroll.add(Part::button("ot-ms-more", Act::More).set("id", id.clone()).on("keydown", Act::Row(id)).add(Part::words("Load more")));
        }
        if board.limited && board.found.len() > board.drawn {
            scroll = scroll.add(Part::new("p", "ot-ms-none").set("role", "status").say(format!("Showing {} of {}. Type more to narrow the list.", board.drawn, board.found.len())));
        }
        out.push(if self.p.about.is_some() { Part::new("div", "ot-ms-split").add(scroll).add(self.pane(mind, board)) } else { scroll });
        if self.footed() || mind.note.is_some() {
            out.push(self.foot(mind, picks));
        }
        out
    }

    fn seeker(&self, mind: &Mind, picks: &[String], board: &Board) -> Part {
        let input = Part::new("input", "ot-ms-input").set("id", format!("{}-search", self.list)).set("type", "text").set("role", "combobox").set("form", "").set("value", mind.typed.clone())
            .when(!self.stays() && !self.has("sheet"), "autofocus", "").set("autocomplete", "off").set("spellcheck", "false").set("placeholder", self.p.find_text.clone().unwrap_or_else(|| if self.has("invite") { "Name or e-mail…".into() } else { "Search…".into() }))
            .set("aria-label", "Search the options").set("aria-autocomplete", "list").set("aria-expanded", "true").set("aria-controls", format!("{}-options", self.list))
            .when(self.still(), "disabled", "").on("input", Act::Typed).on("keydown", Act::Seek).on("paste", Act::Pasted);
        let mut top = Part::new("div", "ot-ms-find").add(Part::sign("ot-ms-lens", crate::icons::search())).add(input);
        if !mind.typed.trim().is_empty() && !board.found.is_empty() {
            top = top.add(Part::new("span", "ot-ms-quiet").set("role", "status").say(plural(board.found.len(), "result", "results")));
        } else if !picks.is_empty() && !self.has("transfer") && self.ones.len() > 8 {
            top = top.add(Part::button("ot-ms-view", Act::View).set("aria-pressed", mind.only.to_string()).set("title", "Show only what is picked").say(format!("{} picked", picks.len())));
        }
        top
    }

    fn presets(&self, presets: &Picks, picks: &[String]) -> Part {
        let have: HashSet<&str> = picks.iter().map(String::as_str).collect();
        Part::new("div", "ot-ms-presets").set("role", "group").set("aria-label", "Ready-made sets").all(presets.0.iter().enumerate().map(|(at, preset)| {
            let wanted: HashSet<&str> = pieces(preset.hint.as_deref().unwrap_or_default()).iter().filter_map(|name| self.ones.iter().find(|one| one.hit.value == *name || one.hit.text == *name)).map(|one| one.hit.value.as_str()).collect();
            Part::button("ot-ms-preset", Act::Preset(at)).set("aria-pressed", (!wanted.is_empty() && wanted == have).to_string()).when(self.still(), "disabled", "").add(preset.icon.clone().map(|icon| Part::sign("", icon))).add(Part::words(preset.text.clone()))
        }))
    }

    fn tick(&self, state: &str) -> Part {
        Part::sign("ot-ms-box-mark", Visual::Svg(css::TICK.into())).set("data-on", state).set("data-kind", self.p.mark.clone().unwrap_or_else(|| "box".into()))
    }

    fn state_of(&self, part: Part, on: &str) -> Part {
        let part = part.set("aria-selected", (on == "true").to_string());
        if on == "mixed" { part.set("aria-checked", "mixed") } else { part }
    }

    fn all_row(&self, mind: &Mind, have: &HashSet<&str>, board: &Board) -> Part {
        let on = self.mix(have, &board.found);
        let id = format!("{}-all", self.list);
        let words = if mind.typed.trim().is_empty() { "Select all".to_string() } else { format!("Select {} found", board.found.len()) };
        let role = if self.has("tree") { "treeitem" } else { "option" };
        let row = Part::button("ot-ms-row", Act::All).set("id", id.clone()).set("role", role).set("tabindex", "-1").set("data-all", "true").on("keydown", Act::Row(id)).add(self.tick(on)).add(Part::new("span", "ot-ms-words").say(words)).add(Part::new("span", "ot-ms-end").say(board.found.len().to_string()));
        self.state_of(row, on).key("all")
    }

    fn rows(&self, mind: &Mind, picks: &[String], have: &HashSet<&str>, board: &Board) -> Vec<Part> {
        let stops = self.first_row(board, picks);
        let target = stops.filter(|_| !self.stays() && (!self.finds() || self.has("sheet")));
        let mut lead = !mind.typed.trim().is_empty();
        let mut out = Vec::new();
        let seen = Seen { picks, have, full: self.full(picks) };
        for (place, block) in board.blocks.iter().enumerate() {
            let mut lines = Vec::new();
            for line in block.lines.iter().filter(|_| block.open) {
                lines.push(match line {
                    Line::Pick(row) => {
                        let first = lead && self.ones[row.at].off.is_none();
                        lead &= !first;
                        self.row(&seen, board, row, target.as_deref(), first)
                    }
                    Line::Folder { path, name, depth, open, all } => self.folder(have, path, name, *depth, *open, all),
                });
            }
            let Some(name) = &block.name else {
                if place > 0 {
                    lines.insert(0, Part::new("div", "ot-ms-rule").set("role", "presentation").key("rule"));
                }
                out.extend(lines);
                continue;
            };
            let head = self.named_id("h", name);
            let mut group = Part::new("div", "ot-ms-group").set("role", "group").set("aria-labelledby", head.clone()).key(format!("group {name}"));
            group = group.add(self.heading(block, name, &head, have));
            out.push(group.add(Part::new("div", "ot-ms-lines").set("role", "presentation").all(lines)));
        }
        out
    }

    fn heading(&self, block: &Block, name: &str, head: &str, have: &HashSet<&str>) -> Part {
        let on = block.all.iter().filter(|&&at| have.contains(self.ones[at].hit.value.as_str())).count();
        let count = if on > 0 { format!("{on} of {}", block.all.len()) } else { block.all.len().to_string() };
        let words = |part: Part| part.add(Part::new("span", "ot-ms-group-name").set("id", head.to_string()).say(name.to_string())).add(Part::new("small", "").set("aria-hidden", "true").say(count));
        let id = self.named_id("g", name);
        let arrow = || Part::sign("ot-ms-turn", crate::icons::chevron_right()).when(block.open, "data-open", "true");
        if self.picks_groups() {
            let mix = self.mix(have, &block.all);
            let row = Part::button("ot-ms-name", Act::Group(name.to_string())).set("id", id.clone()).set("role", "option").set("tabindex", "-1").when(self.still(), "aria-disabled", "true").on("keydown", Act::Row(id)).add(self.tick(mix));
            let row = self.state_of(words(row), mix);
            if !self.has("fold") {
                return row;
            }
            let turn = Part::button("ot-ms-turner", Act::Fold(name.to_string())).set("tabindex", "-1").set("aria-expanded", block.open.to_string()).set("aria-label", format!("Show {name}")).add(arrow());
            return Part::new("div", "ot-ms-cell").set("role", "presentation").add(row).add(turn);
        }
        if self.has("fold") {
            return words(Part::button("ot-ms-name", Act::Fold(name.to_string())).set("id", id.clone()).set("tabindex", "-1").set("aria-expanded", block.open.to_string()).on("keydown", Act::Row(id)).add(arrow()));
        }
        words(Part::new("div", "ot-ms-name").set("role", "presentation"))
    }

    fn folder(&self, have: &HashSet<&str>, path: &str, name: &str, depth: usize, open: bool, all: &[usize]) -> Part {
        let on = self.mix(have, all);
        let id = self.named_id("f", path);
        let row = Part::button("ot-ms-row", Act::Group(path.to_string())).set("id", id.clone()).set("role", "treeitem").set("tabindex", "-1").set("aria-expanded", open.to_string()).set("aria-level", (depth + 1).to_string()).on("keydown", Act::Row(id))
            .add(self.tick(on)).add(Part::new("span", "ot-ms-words").say(name.to_string())).add(Part::new("span", "ot-ms-end").say(all.len().to_string()));
        let turn = Part::button("ot-ms-turner", Act::Fold(path.to_string())).set("tabindex", "-1").set("aria-hidden", "true").add(Part::sign("ot-ms-turn", crate::icons::chevron_right()).when(open, "data-open", "true"));
        Part::new("div", "ot-ms-cell").set("role", "presentation").set("data-depth", depth.min(6).to_string()).key(format!("folder {path}")).add(turn).add(self.state_of(row, on))
    }

    fn lit(&self, text: &str, spots: &[usize]) -> Part {
        let title = Part::new("span", "ot-ms-text");
        if spots.is_empty() {
            return title.say(text.to_string());
        }
        title.all(parts(text, spots).into_iter().map(|(on, part)| if on { Part::new("mark", "").say(part) } else { Part::words(part) }))
    }

    fn row(&self, seen: &Seen<'_>, board: &Board, row: &Row, target: Option<&str>, first: bool) -> Part {
        let Seen { picks, have, full } = *seen;
        let one = &self.ones[row.at];
        let on = have.contains(one.hit.value.as_str());
        let id = self.row_id(row.at);
        let tree = self.has("tree");
        let blocked = one.off.is_some() || self.still() || (full && !on);
        let mut part = Part::button(cx(&["ot-ms-row", self.p.option_class.as_deref().unwrap_or_default()]), Act::Pick(row.at)).set("id", id.clone()).set("role", if tree { "treeitem" } else { "option" }).set("tabindex", "-1").set("data-value", one.hit.value.clone())
            .set("aria-selected", on.to_string()).when(blocked, "aria-disabled", "true").when(target == Some(id.as_str()), "autofocus", "").when(first, "data-first", "true").put("data-hue", one.hue).on("keydown", Act::Row(id));
        if tree {
            part = part.set("aria-level", (row.depth + 1).to_string());
        }
        if board.limited {
            part = part.set("aria-setsize", board.found.len().to_string()).set("aria-posinset", row.place.to_string());
        }
        if self.p.about.is_some() {
            part = part.on("mouseover", Act::Peek(row.at)).on("focusin", Act::Peek(row.at));
        }
        let small = matches!(self.layout(), "days" | "swatches");
        if small {
            part = part.set("aria-label", one.hit.text.clone()).set("title", one.hit.text.clone());
        }
        let kind = self.p.mark.as_deref().unwrap_or("box");
        if kind != "none" && self.layout() != "days" {
            part = part.add(self.tick(if on { "true" } else { "false" }));
        }
        if self.layout() == "days" {
            part = part.add(Part::new("span", "ot-ms-day").say(one.hit.badge.clone().unwrap_or_else(|| one.hit.text.chars().take(2).collect())));
            return part.key(format!("row {}", row.at));
        }
        part = part.add(self.face(row.at, false));
        if self.layout() != "swatches" {
            let why = one.off.as_ref().filter(|why| !why.is_empty());
            let note = why.or(one.hit.note.as_ref()).map(|note| Part::new("small", "").say(note.clone()));
            part = part.add(Part::new("span", "ot-ms-words").add(self.lit(&one.hit.text, &row.spots)).add(note));
            part = part.add(one.hit.badge.as_ref().map(|badge| Part::new("span", "ot-ms-badge").say(badge.clone()))).add(one.hit.end.as_ref().map(|end| Part::new("span", "ot-ms-end").say(end.clone())));
        }
        if one.locked {
            part = part.add(Part::sign("ot-ms-lock", crate::icons::lock()));
        }
        let (amounts, only) = (self.has("amounts"), self.has("only"));
        if !(amounts || only || tree) {
            return part.key(format!("row {}", row.at));
        }
        let mut cell = Part::new("div", "ot-ms-cell").set("role", "presentation").set("data-depth", if tree { row.depth.min(6).to_string() } else { "0".into() }).key(format!("row {}", row.at));
        if tree {
            cell = cell.add(Part::new("span", "ot-ms-turner").set("aria-hidden", "true"));
        }
        cell = cell.add(part);
        if amounts && !self.still() {
            let count = picks.iter().filter(|value| **value == one.hit.value).count();
            let step = |act: Act, name: &str, icon: Visual| Part::button("ot-ms-step", act).set("tabindex", "-1").set("aria-label", format!("{name} {}", one.hit.text)).add(Part::drawn(icon));
            cell = cell.add(Part::new("span", "ot-ms-amount").when(count > 0, "data-on", "true").add(step(Act::Less(row.at), "One less", crate::icons::minus().into())).add(Part::new("b", "").key(count.to_string()).say(count.to_string())).add(step(Act::Plus(row.at), "One more", crate::icons::plus().into())));
        }
        if only && !blocked {
            cell = cell.add(Part::button("ot-ms-only", Act::Only(row.at)).set("tabindex", "-1").set("aria-label", format!("Only {}", one.hit.text)).say("Only"));
        }
        cell
    }

    fn make_row(&self, board: &Board) -> Part {
        let id = format!("{}-make", self.list);
        let words = match (&board.bulk, &board.make) {
            (Some((all, lost)), _) => {
                let mails = lost.iter().filter(|one| self.has("invite") && verdict("email", one).0).count();
                let missing = lost.len() - mails;
                let add = format!("Add {}", plural(all.len() + mails, "choice", "choices"));
                Part::new("span", "ot-ms-words").say(if missing > 0 { format!("{add}, {missing} not found") } else { add })
            }
            (None, Some(text)) => Part::new("span", "ot-ms-words").add(Part::new("span", "ot-ms-text").say(if self.has("make") { "Create " } else { "Invite " }).add(Part::new("b", "").say(format!("“{text}”")))),
            (None, None) => Part::new("span", "ot-ms-words"),
        };
        let icon: Visual = if self.has("invite") && !self.has("make") { crate::icons::mail_plus().into() } else { crate::icons::plus().into() };
        let role = if self.has("tree") { "treeitem" } else { "option" };
        Part::button("ot-ms-row", Act::Make).set("id", id.clone()).set("role", role).set("tabindex", "-1").set("aria-selected", "false").set("data-make", "true").when(board.found.is_empty() || board.bulk.is_some(), "data-first", "true").on("keydown", Act::Row(id)).add(Part::sign("ot-ms-plus", icon)).add(words).key("make")
    }

    fn nothing(&self, mind: &Mind, board: &Board) -> Option<Part> {
        if let Some(failed) = &self.p.failed {
            let retry = self.p.retry.is_some().then(|| Part::button("ot-ms-act", Act::Retry).say("Try again"));
            return Some(Part::new("div", "ot-ms-blank").set("role", "alert").set("data-tone", "bad").add(Part::sign("ot-ms-seal", crate::icons::triangle_exclamation_point())).add(Part::new("b", "").say(failed.clone())).add(retry));
        }
        if !board.found.is_empty() || board.make.is_some() || board.bulk.is_some() {
            return None;
        }
        if self.busy() {
            let bone = || Part::new("span", "ot-ms-bone").set("aria-hidden", "true").add(Part::new("i", "")).add(Part::new("i", ""));
            return Some(Part::new("div", "ot-ms-bones").add(self.stays().then(|| Part::new("span", "sr-only").set("role", "status").say("Loading…"))).all([bone(), bone(), bone(), bone()]));
        }
        let typed = mind.typed.trim();
        if board.short {
            let from = whole(self.p.find_from).unwrap_or(1);
            return Some(Part::new("p", "ot-ms-none").set("role", "status").say(format!("Type {from} letters or more")));
        }
        let words = if typed.is_empty() && mind.only { "Nothing is picked yet".into() } else if typed.is_empty() && self.has("transfer") && !self.ones.is_empty() { "Everything is picked".into() } else { self.p.empty.clone().unwrap_or_else(|| "No options".into()) };
        if typed.is_empty() {
            return Some(Part::new("p", "ot-ms-none").set("role", "status").say(words));
        }
        let mean = board.mean.as_ref().map(|mean| Part::new("p", "").say("Did you mean ").add(Part::button("ot-ms-link", Act::Mean).say(mean.clone())).say("?"));
        Some(Part::new("div", "ot-ms-blank").set("role", "status").add(Part::sign("ot-ms-seal", crate::icons::search_x())).add(Part::new("b", "").say(words)).add(Part::new("p", "").say(format!("Nothing matches “{typed}”"))).add(mean))
    }

    fn pane(&self, mind: &Mind, board: &Board) -> Part {
        let first = board.blocks.iter().flat_map(|block| &block.lines).find_map(|line| match line { Line::Pick(row) => Some(row.at), _ => None });
        let at = mind.peek.filter(|at| *at < self.ones.len()).or(first);
        let pane = Part::new("div", "ot-ms-pane").set("aria-hidden", "true");
        let Some(at) = at else { return pane };
        let hit = &self.ones[at].hit;
        pane.add(Part::new("div", "ot-ms-peek").key(at.to_string()).add(self.face(at, false)).add(Part::new("b", "").say(hit.text.clone())).add(hit.note.as_ref().map(|note| Part::new("small", "").say(note.clone()))).add(hit.about.as_ref().map(|about| Part::new("p", "").say(about.clone()))))
    }

    fn foot(&self, mind: &Mind, picks: &[String]) -> Part {
        let mut foot = Part::new("div", "ot-ms-foot");
        let (least, most) = (whole(self.p.min).unwrap_or(0), self.p.most());
        if let Some(note) = &mind.note {
            let words = Part::new("span", "ot-ms-note").set("data-tone", if note.starts_with("Added") { "good" } else { "bad" }).key(format!("{note}{}", mind.shakes));
            foot = foot.add(words.say(note.clone()));
        } else if picks.len() < least {
            foot = foot.add(Part::new("span", "ot-ms-meter").add(Part::sign("", Visual::Svg(css::ring(picks.len(), least)))).say(format!("Pick {} more", least - picks.len())));
        } else if let Some(most) = most {
            foot = foot.add(Part::new("span", "ot-ms-meter").when(picks.len() >= most, "data-full", "true").add(Part::sign("", Visual::Svg(css::ring(picks.len(), most)))).say(format!("{} of {most}", picks.len())));
        } else if self.has("apply") {
            let changes = mind.draft.as_ref().map_or(0, |_| self.changes(mind));
            foot = foot.add(Part::new("span", "ot-ms-meter").say(if changes == 0 { "No changes".into() } else { plural(changes, "change", "changes") }));
        } else if let Some(text) = &self.p.foot {
            foot = foot.add(Part::new("span", "ot-ms-meter").say(text.clone()));
        } else {
            foot = foot.add(Part::new("span", "ot-ms-meter").say(format!("{} picked", picks.len())));
        }
        let mut tools = Part::new("span", "ot-ms-tools");
        if self.has("all") && !self.still() {
            if most.is_none() {
                tools = tools.add(Part::button("ot-ms-act", Act::Invert).say("Invert"));
            }
            tools = tools.add(Part::button("ot-ms-act", Act::Clear).when(picks.is_empty(), "aria-disabled", "true").say("Clear"));
        }
        if let Some(action) = &self.p.action {
            tools = tools.add(Part::button("ot-ms-act", Act::Foot).say(action.clone()));
        }
        if self.has("apply") {
            let idle = mind.draft.is_none();
            tools = tools.add(Part::button("ot-ms-act", Act::Cancel).when(self.stays() && idle, "aria-disabled", "true").say("Cancel")).add(Part::button("ot-ms-act", Act::Apply).set("data-main", "true").when(idle || picks.len() < least, "aria-disabled", "true").say("Apply"));
        }
        foot.add(tools)
    }

    fn changes(&self, mind: &Mind) -> usize {
        let draft = mind.draft.as_deref().unwrap_or_default();
        let before = &mind.base;
        let count = |a: &[String], b: &[String]| {
            let b: HashSet<&String> = b.iter().collect();
            a.iter().filter(|one| !b.contains(one)).count()
        };
        count(draft, before) + count(before, draft)
    }

    fn undo_line(&self, mind: &Mind) -> Option<Part> {
        let (words, _) = mind.undo.as_ref()?;
        Some(Part::new("div", "ot-ms-undo").key("undo").add(Part::new("span", "").say(words.clone())).add(Part::button("ot-ms-act", Act::Undo).add(Part::sign("", crate::icons::undo_2())).say("Undo")))
    }

    fn card(&self, mind: &Mind, shown: &[String]) -> Part {
        let class = cx(&["ot-ms-panel ot-ms-card", self.p.panel_class.as_deref().unwrap_or_default()]);
        let all = self.tally(shown);
        let rows = all.iter().take(200).map(|(value, count)| {
            let text = self.text(mind, value);
            let mut row = Part::new("li", "ot-ms-kept").key(value.as_str()).add(self.index.get(value).and_then(|&at| self.face(at, false))).add(Part::new("span", "ot-ms-word").say(if *count > 1 { format!("{text} ×{count}") } else { text.clone() }));
            let locked = self.index.get(value).is_some_and(|&at| self.ones[at].locked);
            if !locked && !self.still() {
                row = row.add(Part::button("ot-ms-x", Act::Drop(value.clone())).set("aria-label", format!("Take out {text}")).add(Part::drawn(crate::icons::x().stroke_width(2.5).into())));
            }
            row
        });
        Part::new("div", class).set("id", format!("{}-rest", self.id)).set("popover", "auto").set("role", "dialog").set("aria-label", "All picks").set("tabindex", "-1").set("data-animate", "pop").set("data-ms", self.uid.clone())
            .add(Part::new("b", "ot-ms-title").say(format!("{} picked", shown.len()))).add(Part::new("ul", "ot-ms-scroll").all(rows))
    }

    fn ranking(&self, mind: &Mind, shown: &[String]) -> Option<Part> {
        let all = self.tally(shown);
        if all.is_empty() {
            return None;
        }
        let most = self.p.chips(all.len());
        let sorts = self.sorts() && !self.still();
        if !sorts && !self.has("ranked") {
            return Some(Part::new("div", "ot-ms-under").all(all.iter().take(most).map(|(value, count)| self.chip(mind, value, *count))));
        }
        let last = all.len() - 1;
        let rows = all.iter().take(most).enumerate().map(|(at, (value, count))| {
            let text = self.text(mind, value);
            let mut row = Part::new("li", "ot-ms-place").key(value.as_str());
            if sorts {
                row = self.movable(row, mind, value).add(Part::sign("ot-ms-grip", crate::icons::grip_vertical()));
            }
            if self.has("ranked") {
                row = row.add(Part::new("span", "ot-ms-rank").key(at.to_string()).say((at + 1).to_string()));
            }
            row = row.add(self.index.get(value).and_then(|&at| self.face(at, false))).add(Part::new("span", "ot-ms-word").say(if *count > 1 { format!("{text} ×{count}") } else { text.clone() }));
            if sorts {
                let step = |back: bool, name: &str, icon: Visual, end: bool| Part::button("ot-ms-step", Act::Move(value.clone(), back)).set("id", self.named_id(if back { "u" } else { "d" }, value)).set("aria-label", format!("Move {text} {name}")).when(end, "aria-disabled", "true").on("keydown", Act::Held(value.clone())).add(Part::drawn(icon));
                row = row.add(step(true, "up", crate::icons::arrow_up().into(), at == 0)).add(step(false, "down", crate::icons::arrow_down().into(), at == last));
            }
            let locked = self.index.get(value).is_some_and(|&at| self.ones[at].locked);
            if locked {
                row = row.add(Part::sign("ot-ms-lock", crate::icons::lock()));
            } else if !self.still() {
                row = row.add(self.cross(value, &text));
            }
            row
        });
        Some(Part::new("ol", "ot-ms-ranks").set("aria-label", "Your order").all(rows))
    }

    fn wide(&self, mind: &Mind, picks: &[String], board: &Board, described: &str) -> Part {
        let mut wide = Part::new("div", cx(&["ot-ms-wide", self.p.panel_class.as_deref().unwrap_or_default()])).set("id", self.id.clone()).set("role", "group").set("data-ms", self.uid.clone()).set("data-list", self.layout()).put("aria-describedby", (!described.is_empty()).then_some(described)).when(self.has("disabled"), "aria-disabled", "true");
        if mind.shakes > 0 {
            wide = wide.set("data-shake", if mind.shakes % 2 == 0 { "even" } else { "odd" });
        }
        let plain = self.many_ways() && !self.finds();
        wide = self.named(wide.when(plain, "data-plain", "true"));
        wide.main = true;
        if self.has("transfer") {
            return wide.add(self.transfer(mind, picks, board));
        }
        wide.all(self.inner(mind, picks, board, true))
    }

    fn transfer(&self, mind: &Mind, picks: &[String], board: &Board) -> Part {
        let have: HashSet<&str> = picks.iter().map(String::as_str).collect();
        let glide = || Part::new("i", "ot-ms-glide").set("aria-hidden", "true").key("glide");
        let still = self.still();
        let head = |name: &str, count: usize, act: Act, words: &str, icon: Visual, off: bool| Part::new("div", "ot-ms-side-top").add(Part::new("b", "").say(name.to_string())).add(Part::new("small", "").say(count.to_string())).add(Part::button("ot-ms-act", act).when(still, "disabled", "").when(off, "aria-disabled", "true").say(words.to_string()).add(Part::sign("", icon)));
        let side = |id: &str, name: &str| Part::new("div", "ot-ms-list").set("data-list", "rows").set("id", format!("{}-{id}", self.list)).set("role", "listbox").set("aria-multiselectable", "true").set("aria-label", name.to_string());
        let mut left = Part::new("div", "ot-ms-side").add(head("Available", board.found.len(), Act::All, "Add all", crate::icons::arrow_right().into(), board.found.is_empty()));
        if self.finds() {
            left = left.add(self.seeker(mind, picks, board));
        }
        left = left.add(Part::new("div", "ot-ms-scroll").add(side("options", "Available").all(self.rows(mind, picks, &have, board)).add(glide())).add(self.nothing(mind, board)));
        let all = self.tally(picks);
        let known: Vec<usize> = all.iter().filter_map(|(value, _)| self.index.get(value).copied()).collect();
        let plain = Board { found: known.clone(), ..Board::default() };
        let seen = Seen { picks, have: &have, full: false };
        let rows = known.iter().enumerate().map(|(place, &at)| self.row(&seen, &plain, &Row { at, spots: Vec::new(), place: place + 1, depth: 0 }, None, false));
        let none = known.is_empty().then(|| Part::new("p", "ot-ms-none").say(self.p.placeholder.clone().unwrap_or_else(|| "Nothing picked yet".into())));
        let right = Part::new("div", "ot-ms-side").add(head("Picked", picks.len(), Act::Clear, "Remove all", crate::icons::arrow_left().into(), picks.is_empty())).add(Part::new("div", "ot-ms-scroll").add(side("picked", "Picked").all(rows).add(glide())).add(none));
        let mut both = Part::new("div", "ot-ms-sides").add(left).add(Part::sign("ot-ms-swap", crate::icons::arrow_left_right())).add(right);
        if self.footed() || mind.note.is_some() {
            both = Part::new("div", "ot-ms-both").add(both).add(self.foot(mind, picks));
        }
        both
    }
}

fn reach(part: &mut Part, id: &str) -> bool {
    if part.attrs.iter().any(|(name, value)| *name == "id" && value == id) {
        if let Some((_, value)) = part.attrs.iter_mut().find(|(name, _)| *name == "tabindex") {
            *value = "0".into();
        }
        return true;
    }
    part.kids.iter_mut().any(|kid| reach(kid, id))
}

#[macro_export]
macro_rules! multiselect {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __chosen: State<::std::vec::Vec<::std::string::String>> = $b;
        $crate::__multiselect!($p __chosen [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __chosen: State<::std::vec::Vec<::std::string::String>> = state($p.start());
        $crate::__multiselect!($p __chosen [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start multiselect Multiselect; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start multiselect Multiselect; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __multiselect {
    ($p:ident $chosen:ident [$($a:tt)*]) => {{
        let (__attrs, __ears) = $crate::__pk_split!([$($a)*], ["change"]);
        $crate::__ms_draw!($p $chosen __attrs __ears)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ms_draw {
    ($p:ident $chosen:ident $attrs:ident $ears:ident) => {{
        type __Ears = ::std::vec::Vec<(&'static str, ::otttter::EventHandler)>;
        struct __Run {
            kit: $crate::kit::many::Kit,
            mind: State<$crate::kit::many::Mind>,
            calm: ::otttter::Keep<$crate::kit::many::Calm>,
            chosen: State<::std::vec::Vec<::std::string::String>>,
            ears: __Ears,
        }
        fn __run(run: &::std::rc::Rc<__Run>, act: &$crate::kit::many::Act, press: &$crate::kit::many::Press) {
            let __before = run.mind.get();
            let (mut __mind, mut __calm) = (__before.clone(), run.calm.get());
            let __deeds = run.kit.act(&mut __mind, &mut __calm, &run.chosen.get(), act, press);
            run.calm.set(__calm);
            if __mind != __before {
                run.mind.set(__mind);
            }
            if let ::core::option::Option::Some(__picks) = __deeds.picks {
                let __joined = __picks.join(",");
                run.chosen.set(__picks);
                $crate::__pk_fire!(run.ears, __joined);
            }
            for __call in __deeds.calls {
                __call();
            }
            if let ::core::option::Option::Some(__focus) = __deeds.focus {
                page::focus(&__focus);
            }
            for (__wait, __act) in __deeds.later {
                let __run_later = ::std::rc::Rc::clone(run);
                timer::after(__wait, move || __run(&__run_later, &__act, &::core::default::Default::default()));
            }
        }
        fn __leave(run: &::std::rc::Rc<__Run>, out: bool) {
            run.calm.update(|__calm| __calm.out = out);
            if out {
                let __run_later = ::std::rc::Rc::clone(run);
                timer::after(80, move || if __run_later.calm.with(|__calm| __calm.out) && __run_later.mind.with(|__mind| __mind.visible()) {
                    __run(&__run_later, &$crate::kit::many::Act::Left, &::core::default::Default::default());
                });
            }
        }
        fn __node(part: $crate::kit::many::Part, run: &::std::rc::Rc<__Run>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            if let ::core::option::Option::Some(__svg) = part.drawing {
                return markup(__svg);
            }
            if let ::core::option::Option::Some(__text) = part.text {
                return Node::Text(__text);
            }
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __run_it = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    if __event == "focusin" || __event == "focusout" {
                        __leave(&__run_it, __event == "focusout");
                    }
                    if __event != "focusout" && __act != $crate::kit::many::Act::Here {
                        __run(&__run_it, &__act, &$crate::kit::many::Press { key: __e.key, value: __e.value, data: __e.data, pointer: __e.pointer_type, shift: __e.shift, alt: __e.alt, command: __e.ctrl || __e.meta });
                    }
                })) });
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| __node(__kid, run, own)).collect();
            let mut __made = Node::Element { tag: part.tag, attrs: __attrs, children: __kids };
            if part.main {
                __made = $crate::__pk_merge!(__made, ::std::mem::take(own));
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __draw(p: $crate::kit::Multiselect<Node>, chosen: State<::std::vec::Vec<::std::string::String>>, mut own: ::std::vec::Vec<::otttter::Attr>, ears: __Ears) -> Node {
            let __uid = uid();
            let __mind: State<$crate::kit::many::Mind> = state($crate::kit::many::Mind::default());
            let __calm: ::otttter::Keep<$crate::kit::many::Calm> = keep($crate::kit::many::Calm::default());
            let (__now, __picks) = (__mind.get(), chosen.get());
            let __kit = $crate::kit::many::Kit::new(p, &__uid, &__now);
            let __part = __kit.draw(&__now, &__picks);
            __node(__part, &::std::rc::Rc::new(__Run { kit: __kit, mind: __mind, calm: __calm, chosen, ears }), &mut own)
        }
        __draw($p, $chosen, $attrs, $ears)
    }};
}
