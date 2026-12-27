use std::rc::Rc;

use crate::kit::entry::Tell;
use crate::kit::field::Field;
use crate::kit::form::Choice;
use crate::kit::picks::{Picked, Picks};
use crate::kit::{cx, grouped, number};
use crate::{Color, Num, Radius, Size, Strs, Variant, Visual};

pub type Bag = Rc<dyn Fn(Option<Vec<String>>) -> Vec<String>>;

#[derive(Clone, Default)]
pub struct Hit {
    pub value: String,
    pub text: String,
    pub note: Option<String>,
    pub icon: Option<Visual>,
    pub picture: Option<String>,
    pub group: Option<String>,
    pub badge: Option<String>,
    pub end: Option<String>,
    pub to: Option<String>,
    pub tags: Vec<String>,
    pub words: String,
    pub about: Option<String>,
    pub cover: Option<String>,
    pub facts: Vec<(String, String)>,
    pub run: Option<Rc<dyn Fn()>>,
}

pub fn hit(text: impl Into<String>) -> Hit {
    let text = text.into();
    Hit { value: text.clone(), text, ..Hit::default() }
}

impl Hit {
    pub fn value(self, value: impl Into<String>) -> Hit {
        Hit { value: value.into(), ..self }
    }

    pub fn note(self, note: impl Into<String>) -> Hit {
        Hit { note: Some(note.into()), ..self }
    }

    pub fn icon(self, icon: impl Into<Visual>) -> Hit {
        Hit { icon: Some(icon.into()), ..self }
    }

    pub fn picture(self, picture: impl Into<String>) -> Hit {
        Hit { picture: Some(picture.into()), ..self }
    }

    pub fn group(self, group: impl Into<String>) -> Hit {
        Hit { group: Some(group.into()), ..self }
    }

    pub fn badge(self, badge: impl Into<String>) -> Hit {
        Hit { badge: Some(badge.into()), ..self }
    }

    pub fn end(self, end: impl Into<String>) -> Hit {
        Hit { end: Some(end.into()), ..self }
    }

    pub fn to(self, to: impl Into<String>) -> Hit {
        Hit { to: Some(to.into()), ..self }
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Hit {
        self.tags.push(tag.into());
        self
    }

    pub fn words(self, words: impl Into<String>) -> Hit {
        Hit { words: words.into(), ..self }
    }

    pub fn about(self, about: impl Into<String>) -> Hit {
        Hit { about: Some(about.into()), ..self }
    }

    pub fn cover(self, cover: impl Into<String>) -> Hit {
        Hit { cover: Some(cover.into()), ..self }
    }

    pub fn fact(mut self, name: impl Into<String>, value: impl Into<String>) -> Hit {
        self.facts.push((name.into(), value.into()));
        self
    }

    pub fn run(self, run: impl Fn() + 'static) -> Hit {
        Hit { run: Some(Rc::new(run)), ..self }
    }
}

impl<P: Picked> From<P> for Hit {
    fn from(item: P) -> Hit {
        let Choice { value, text, hint, icon, group } = item.picked();
        Hit { value, text, note: hint, icon, group, ..Hit::default() }
    }
}

#[derive(Clone, Default)]
pub struct Hits(pub Vec<Hit>);

impl<P: Into<Hit>, const N: usize> From<[P; N]> for Hits {
    fn from(items: [P; N]) -> Hits {
        Hits(items.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Hit>> From<Vec<P>> for Hits {
    fn from(items: Vec<P>) -> Hits {
        Hits(items.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Hit> + Clone> From<&[P]> for Hits {
    fn from(items: &[P]) -> Hits {
        Hits(items.iter().cloned().map(Into::into).collect())
    }
}

impl<P: Into<Hit> + Clone, const N: usize> From<&[P; N]> for Hits {
    fn from(items: &[P; N]) -> Hits {
        items.as_slice().into()
    }
}

impl<P: Into<Hit> + Clone> From<&Vec<P>> for Hits {
    fn from(items: &Vec<P>) -> Hits {
        items.as_slice().into()
    }
}

props! {
    Search [
        "remote", "first", "on_enter", "browse",
        "preview", "grid", "compact", "overlay", "full", "fold",
        "hero", "header", "sidebar", "toolbar", "appbar",
    ] {
        results: Hits,
        actions: Hits,
        trending: Strs,
        recents: Bag,
        tokens: Picks,
        filters: Bag,
        onfilter: Tell,
        facets: Strs,
        scopes: Picks,
        scope: String,
        onscope: Tell,
        sorts: Strs,
        sort: String,
        onsort: Tell,
        onpick: Tell,
        min: Num,
        limit: Num,
        total: Num,
        took: Num,
        all: Tell,
        mean: String,
        empty_hint: String,
        empty_button: String,
        onempty: Tell,
        ask: Tell,
        answer: String,
        sources: Hits,
        questions: Strs,
        image: Tell,
        scan: Tell,
        columns: Num,
        side: String,
        width: Num,
    } over Field
}

#[derive(Clone, Default)]
pub struct Mind {
    pub open: bool,
    pub shown: bool,
    pub keyed: bool,
    pub fresh: bool,
    pub asking: bool,
    pub mac: bool,
    pub at: Option<usize>,
    pub said: String,
    pub scope: Option<String>,
    pub sort: Option<String>,
}

impl Mind {
    pub fn show(&mut self) {
        self.open = true;
        self.shown = true;
    }

    pub fn shut(&mut self) {
        self.open = false;
        self.at = None;
        self.fresh = false;
    }

    pub fn typed(&mut self) {
        self.show();
        self.fresh = true;
        self.at = None;
    }
}

pub fn step(key: &str, at: Option<usize>, count: usize, columns: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match (key, at) {
        ("ArrowDown", None) => 0,
        ("ArrowUp", None) => last,
        ("ArrowDown", Some(at)) if at == last => 0,
        ("ArrowDown", Some(at)) => (at + columns).min(last),
        ("ArrowUp", Some(0)) => last,
        ("ArrowUp", Some(at)) => at.saturating_sub(columns),
        ("ArrowRight", Some(at)) if columns > 1 => (at + 1).min(last),
        ("ArrowLeft", Some(at)) if columns > 1 => at.saturating_sub(1),
        ("Home", Some(_)) => 0,
        ("End", Some(_)) => last,
        ("PageDown", Some(at)) => (at + 6).min(last),
        ("PageUp", Some(at)) => at.saturating_sub(6),
        _ => return None,
    })
}

fn flat(text: &str) -> Vec<char> {
    let bare = |c: char| {
        let c = c.to_lowercase().next().unwrap_or(c);
        match c {
            'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
            'ì'..='ï' | 'ī' | 'į' | 'ı' => 'i',
            'ñ' | 'ń' | 'ň' => 'n',
            'ò'..='ö' | 'ø' | 'ō' | 'ő' => 'o',
            'ù'..='ü' | 'ū' | 'ů' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ś' | 'š' | 'ş' | 'ș' => 's',
            'ź' | 'ż' | 'ž' => 'z',
            'ğ' => 'g',
            'ł' => 'l',
            c => c,
        }
    };
    text.chars().map(bare).collect()
}

fn slips(typed: &[char], text: &[char], whole: bool) -> usize {
    let mut before: Vec<usize> = Vec::new();
    let mut row: Vec<usize> = (0..=text.len()).collect();
    for (at, letter) in typed.iter().enumerate() {
        let mut next = vec![at + 1];
        for (to, other) in text.iter().enumerate() {
            let mut least = (row[to] + usize::from(letter != other)).min(row[to + 1] + 1).min(next[to] + 1);
            if at > 0 && to > 0 && *letter == text[to - 1] && typed[at - 1] == *other {
                least = least.min(before[to - 1] + 1);
            }
            next.push(least);
        }
        before = std::mem::replace(&mut row, next);
    }
    if whole {
        row.last().copied().unwrap_or_default()
    } else {
        row.into_iter().min().unwrap_or_default()
    }
}

fn starts(text: &[char]) -> Vec<usize> {
    (0..text.len()).filter(|&at| text[at].is_alphanumeric() && (at == 0 || !text[at - 1].is_alphanumeric())).collect()
}

fn reach(word: &[char], text: &[char]) -> Option<(usize, Vec<usize>)> {
    let size = word.len();
    let spans = |at: usize, size: usize| (at..(at + size).min(text.len())).collect::<Vec<usize>>();
    let heads = starts(text);
    let whole = |at: usize| usize::from(text.get(at + size).is_some_and(|c| c.is_alphanumeric()));
    if text.starts_with(word) {
        return Some((whole(0), spans(0, size)));
    }
    if let Some(&at) = heads.iter().find(|&&at| text[at..].starts_with(word)) {
        return Some((2 + whole(at), spans(at, size)));
    }
    if size < 2 {
        return None;
    }
    if let Some(at) = text.windows(size).position(|here| here == word) {
        return Some((5, spans(at, size)));
    }
    if let Some(from) = heads.windows(size).position(|here| here.iter().zip(word).all(|(&at, c)| text[at] == *c)) {
        return Some((4, heads[from..from + size].to_vec()));
    }
    let most = match size {
        0..=3 => return None,
        4..=7 => 1,
        _ => 2,
    };
    let near = |&at: &usize| {
        let end = text[at..].iter().position(|c| !c.is_alphanumeric()).map_or(text.len(), |end| at + end);
        let end = end.min(at + size + most);
        let missed = slips(word, &text[at..end], false);
        (missed <= most && end - at + most >= size).then(|| (6 + missed, spans(at, size.min(end - at))))
    };
    heads.iter().filter_map(near).min_by_key(|(cost, _)| *cost)
}

pub fn rank(one: &Hit, typed: &str) -> Option<(usize, Vec<usize>)> {
    let title = flat(&one.text);
    let phrase = flat(typed.trim());
    let mut rest = String::new();
    for part in [one.note.as_deref(), one.group.as_deref(), Some(one.words.as_str())].into_iter().flatten().chain(one.tags.iter().map(|tag| tag.split_once(':').map_or(tag.as_str(), |(_, value)| value))) {
        rest.push_str(part);
        rest.push(' ');
    }
    let rest = flat(&rest);
    let (mut cost, mut spots) = (0, Vec::new());
    for word in phrase.split(|c| c.is_whitespace()).filter(|word| !word.is_empty()) {
        if let Some((far, here)) = reach(word, &title) {
            cost += far * 2;
            spots.extend(here);
        } else {
            let (far, _) = reach(word, &rest).filter(|(far, _)| word.len() > 2 || *far < 4)?;
            cost += 14 + far;
        }
    }
    let exact = title == phrase;
    let together = title.windows(phrase.len().max(1)).any(|here| here == phrase.as_slice());
    spots.sort_unstable();
    spots.dedup();
    Some((cost * 2 + usize::from(!exact) + usize::from(!together), spots))
}

pub fn parts(text: &str, spots: &[usize]) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    for (at, c) in text.chars().enumerate() {
        let lit = spots.binary_search(&at).is_ok();
        match out.last_mut() {
            Some((same, part)) if *same == lit => part.push(c),
            _ => out.push((lit, c.to_string())),
        }
    }
    out
}

pub fn closest<'a>(typed: &str, names: impl Iterator<Item = &'a str>) -> Option<String> {
    let typed = flat(typed.trim());
    if typed.len() < 3 {
        return None;
    }
    let most = (typed.len() / 2).clamp(1, 4);
    let far = |name: &str| {
        let name = flat(name);
        let word = name.split(|c| !c.is_alphanumeric()).map(|word| slips(&typed, word, true)).min().unwrap_or(usize::MAX);
        slips(&typed, &name, true).min(word)
    };
    names.map(|name| (far(name), name)).filter(|(far, _)| *far <= most).min_by_key(|(far, _)| *far).map(|(_, name)| name.to_string())
}

fn token(word: &str, keys: &[String]) -> Option<String> {
    let (key, value) = word.split_once(':')?;
    let key = keys.iter().find(|known| known.eq_ignore_ascii_case(key))?;
    let value = value.trim_matches('"').trim();
    (!value.is_empty()).then(|| format!("{key}:{value}"))
}

pub fn tokens(text: &str, keys: &[String], done: bool) -> (Vec<String>, String) {
    let (mut found, mut rest, mut word, mut quoted) = (Vec::new(), String::new(), String::new(), false);
    for c in text.chars().chain(done.then_some(' ')) {
        quoted ^= c == '"';
        if !c.is_whitespace() || quoted {
            word.push(c);
            continue;
        }
        match token(&word, keys) {
            Some(one) => found.push(one),
            None => {
                rest.push_str(&word);
                rest.push(c);
            }
        }
        word.clear();
    }
    rest.push_str(&word);
    if done {
        rest.truncate(rest.trim_end().len());
    }
    (found, rest)
}

pub fn half_token<'a>(text: &'a str, keys: &'a [String]) -> Option<(&'a str, &'a str, &'a str)> {
    let at = text.char_indices().rev().find(|(_, c)| c.is_whitespace()).map_or(0, |(at, c)| at + c.len_utf8());
    let (before, word) = text.split_at(at);
    let (key, part) = word.split_once(':')?;
    let key = keys.iter().find(|known| known.eq_ignore_ascii_case(key))?;
    Some((before, key, part.trim_start_matches('"')))
}

pub fn added(filters: &[String], one: &str) -> Vec<String> {
    let mut all = filters.to_vec();
    if !all.iter().any(|old| old.eq_ignore_ascii_case(one)) {
        all.push(one.to_string());
    }
    all
}

pub fn flipped(filters: &[String], one: &str) -> Vec<String> {
    let left: Vec<String> = filters.iter().filter(|old| !old.eq_ignore_ascii_case(one)).cloned().collect();
    if left.len() == filters.len() {
        return added(filters, one);
    }
    left
}

fn belongs(one: &Hit, filter: &str) -> bool {
    let value = filter.split_once(':').map_or(filter, |(_, value)| value);
    let same = |tag: &str| tag.eq_ignore_ascii_case(filter) || tag.eq_ignore_ascii_case(value);
    one.tags.iter().any(|tag| same(tag)) || one.group.as_deref().is_some_and(same)
}

pub fn holds(one: &Hit, filters: &[String]) -> bool {
    let key = |filter: &str| filter.split_once(':').map_or(String::new(), |(key, _)| key.to_lowercase());
    filters.iter().all(|filter| filters.iter().any(|other| key(other) == key(filter) && belongs(one, other)))
}

pub fn keycap(keys: &str, mac: bool) -> String {
    let first = keys.split(',').next().unwrap_or_default().trim();
    let name = |part: &str| {
        let sign = match (part.trim().to_lowercase().as_str(), mac) {
            ("mod" | "cmd" | "command" | "meta", true) => "⌘",
            ("mod" | "ctrl" | "control", false) => "Ctrl",
            ("ctrl" | "control", true) => "⌃",
            ("alt" | "option", true) => "⌥",
            ("shift", true) => "⇧",
            ("enter" | "return", _) => "↵",
            _ => "",
        };
        if sign.is_empty() {
            let mut letters = part.trim().chars();
            return letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default();
        }
        sign.to_string()
    };
    if first == "+" {
        return first.to_string();
    }
    first.split('+').map(name).collect::<Vec<String>>().join(if mac { "" } else { " " })
}

#[derive(Clone)]
pub struct Line {
    pub kind: &'static str,
    pub hit: Hit,
    pub parts: Vec<(bool, String)>,
}

#[derive(Clone)]
pub struct Section {
    pub name: String,
    pub kind: &'static str,
    pub lines: Vec<Line>,
}

#[derive(Clone, Default)]
pub struct Board {
    pub state: &'static str,
    pub sections: Vec<Section>,
    pub total: usize,
    pub mean: Option<String>,
}

impl Board {
    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.sections.iter().flat_map(|section| section.lines.iter())
    }

    pub fn is_blank(&self) -> bool {
        self.state == "start" && self.sections.is_empty()
    }

    fn add(&mut self, name: &str, kind: &'static str, lines: Vec<Line>) {
        if !lines.is_empty() {
            self.sections.push(Section { name: name.to_string(), kind, lines });
        }
    }
}

pub struct Asked<'a> {
    pub text: &'a str,
    pub filters: &'a [String],
    pub recents: &'a [String],
    pub scope: Option<&'a str>,
    pub first_sort: bool,
    pub asking: bool,
    pub busy: bool,
}

fn line(kind: &'static str, one: Hit, typed: &str) -> Line {
    let spots = if typed.is_empty() { Vec::new() } else { rank(&one, typed).map(|(_, spots)| spots).unwrap_or_default() };
    Line { kind, parts: parts(&one.text, &spots), hit: one }
}

fn by_group(kind: &'static str, lines: Vec<Line>, name: &str) -> Vec<Section> {
    let mut out: Vec<Section> = Vec::new();
    for one in lines {
        let group = one.hit.group.clone().unwrap_or_else(|| name.to_string());
        match out.iter_mut().find(|section| section.name == group) {
            Some(section) => section.lines.push(one),
            None => out.push(Section { name: group, kind, lines: vec![one] }),
        }
    }
    out
}

const HIGH: [&str; 5] = ["2rem", "2.25rem", "2.75rem", "3rem", "3.5rem"];
pub const OUTER: &str = "ot-sr [--sr-p:#fff] [--sr-ink:#1c1917] [--sr-dim:#57534e] [--sr-line:rgb(28_25_23/0.11)] [--sr-wash:rgb(28_25_23/0.055)] [--sr-shade:rgb(28_25_23/0.4)] dark:[--sr-p:#1c1917] dark:[--sr-ink:#fafaf9] dark:[--sr-dim:#a8a29e] dark:[--sr-line:rgb(255_255_255/0.13)] dark:[--sr-wash:rgb(255_255_255/0.08)] dark:[--sr-shade:#000]";

const SHEET: &str = ".ot-sr{--sr-spring:linear(0,.34 8%,.86 19%,1.05 29%,1.07 36%,1.015 52%,.995 68%,1);position:relative;min-width:0;min-height:var(--sr-h)}\
.ot-sr[data-live=true]{z-index:60}.ot-sr-body{min-width:0}.ot-sr-bar{position:relative;display:flex;align-items:center;gap:.5rem;min-width:0}.ot-sr-bar>.ot-box{flex:1;min-width:0}\
.ot-sr-aura{position:absolute;inset:0;pointer-events:none;opacity:0;transition:opacity .4s;z-index:21}.ot-sr-aura::before,.ot-sr-aura::after{content:\"\";position:absolute;inset:-1.5px;border-radius:inherit;padding:2px;background:linear-gradient(100deg,#6366f1,#d946ef,#fb923c,#22d3ee,#6366f1) 0 0/300% 100%;mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}\
.ot-sr-aura::before{inset:-5px;padding:6px;filter:blur(7px)}.ot-sr[data-ask=true] .ot-sr-aura{opacity:1}\
.ot-sr-line{position:relative;display:flex;flex:1;min-width:4.5rem;align-self:stretch;align-items:center}.ot-sr-tags{display:flex;gap:.3rem;max-width:62%;overflow-x:auto;scrollbar-width:none;border-radius:.6rem}.ot-sr-tags:empty{display:none}.ot-sr-tags:not(:empty){margin-right:.5rem}\
.ot-sr-tag{display:inline-flex;flex:none;align-items:center;gap:.25rem;max-width:12rem;padding:.1rem .1rem .1rem .5rem;border-radius:.55rem;background:var(--sr-wash);box-shadow:inset 0 0 0 1px var(--sr-line);color:var(--sr-ink);font-size:.86em;font-weight:500;line-height:1.5}.ot-sr-tag i{font-style:normal;color:var(--sr-dim)}.ot-sr-tag span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}\
.ot-sr-tag button{position:relative;display:grid;place-items:center;width:1.35rem;height:1.35rem;border-radius:.4rem;color:var(--sr-dim);cursor:pointer;transition:background-color .15s,color .15s}.ot-sr-tag button:hover{background:var(--sr-line);color:var(--sr-ink)}.ot-sr-tag svg{width:.8rem!important;height:.8rem!important}@media(max-width:639px){.ot-sr-tag i{display:none}.ot-sr-tags{flex:none;max-width:45%}.ot-sr:has(.ot-sr-tag) .ot-sr-tool:not([aria-pressed],.ot-sr-leave){display:none}}\
.ot-box[data-entry~=crystal] .ot-sr-line>input{color:inherit}.ot-box[data-entry~=crystal] .ot-sr-line>input::placeholder{color:inherit;opacity:.85}\
.ot-sr .ot-icon{position:relative}.ot-sr .ot-icon::after{content:\"\";position:absolute;inset:-.28rem;border-radius:50%;background:conic-gradient(from 90deg,transparent 15%,currentColor);mask:radial-gradient(farthest-side,transparent calc(100% - 2px),#000 calc(100% - 1.5px));opacity:0;scale:.6;transition:opacity .25s,scale .25s}.ot-sr[data-busy=true] .ot-icon::after{opacity:1;scale:1}.ot-sr[data-busy=true] .ot-icon svg{scale:.66}\
.ot-sr-tool{position:relative;display:inline-flex;flex:none;align-items:center;justify-content:center;gap:.35rem;height:1.75rem;min-width:1.75rem;padding:0 .4rem;border-radius:.6rem;color:var(--sr-dim);font-size:.8rem;font-weight:600;cursor:pointer;transition:background-color .2s,color .2s,scale .2s}.ot-sr-tool:hover{background:var(--sr-wash);color:var(--sr-ink)}.ot-sr-tool:active{scale:.92}.ot-sr-tool svg{width:1rem!important;height:1rem!important}\
.ot-sr-tool[aria-pressed=true]{color:#fff;background:linear-gradient(110deg,#4f46e5,#a21caf)}.ot-sr :is(.ot-sr-tool,.ot-sr-chip,.ot-sr-tag button,.ot-sr-text,.ot-sr-act):focus-visible{outline:2px solid currentColor;outline-offset:1px}\
.ot-sr-panel{position:absolute;top:calc(100% + .5rem);left:0;width:min(max(100%,var(--sr-w,20rem)),100vw - 2rem);display:flex;flex-direction:column;overflow:hidden;border:1px solid var(--sr-line);border-radius:1.15rem;background:var(--sr-p);box-shadow:0 1px 2px rgb(0 0 0/.05),0 26px 60px -18px var(--sr-shade);font-size:.875rem;line-height:1.35;text-align:start;outline:none;transform-origin:50% 0;container-type:inline-size}.ot-sr-panel>*{color:var(--sr-ink)}\
.ot-sr-panel[data-side=right]{left:auto;right:0}.ot-sr-panel[data-side=center]{left:50%;margin-left:calc(min(max(100%,var(--sr-w,20rem)),100vw - 2rem)/-2)}\
.ot-sr-head{display:flex;align-items:center;gap:.5rem;padding:.6rem .75rem .1rem;min-width:0}.ot-sr-chips{display:flex;flex:1;min-width:0;gap:.375rem;overflow-x:auto;scrollbar-width:none;padding:2px}.ot-sr-chip{display:inline-flex;flex:none;align-items:center;gap:.35rem;min-height:1.9rem;padding:.2rem .7rem;border-radius:99px;box-shadow:inset 0 0 0 1px var(--sr-line);color:var(--sr-ink);font-size:.8rem;font-weight:500;cursor:pointer;transition:background-color .2s,color .2s,scale .2s}.ot-sr-chip:hover{background:var(--sr-wash)}.ot-sr-chip:active{scale:.95}.ot-sr-chip[aria-pressed=true],.ot-sr-chip[aria-selected=true]{background:var(--sr-ink);color:var(--sr-p);box-shadow:none}.ot-sr-chip svg{width:.85rem;height:.85rem;flex:none}\
.ot-sr-note{display:flex;align-items:center;gap:.5rem;min-height:1.9rem;padding:.5rem .95rem .1rem;color:var(--sr-dim);font-size:.75rem;font-weight:500}.ot-sr-note>:first-child{flex:1}.ot-sr-sorts{display:flex;gap:.1rem;padding:.15rem;border-radius:.65rem;background:var(--sr-wash)}.ot-sr-sorts button{padding:.2rem .55rem;border-radius:.5rem;color:var(--sr-dim);cursor:pointer;transition:background-color .2s,color .2s}.ot-sr-sorts button:focus-visible{outline:2px solid currentColor}.ot-sr-sorts button[aria-pressed=true]{background:var(--sr-p);color:var(--sr-ink);box-shadow:0 1px 3px rgb(0 0 0/.18)}\
.ot-sr-text{padding:.15rem .4rem;border-radius:.4rem;color:var(--sr-ink);font-weight:600;cursor:pointer}.ot-sr-text:hover{text-decoration:underline;text-underline-offset:3px}\
.ot-sr-main{display:flex;min-height:0;flex:1}.ot-sr-scroll{position:relative;flex:1;min-width:0;max-height:min(25rem,58dvh);overflow-y:auto;overscroll-behavior:contain;scrollbar-width:thin;scrollbar-color:var(--sr-line) transparent;padding:.4rem}.ot-sr-scroll[data-snap=true]{scroll-snap-type:y mandatory}.ot-sr-scroll[data-snap=true] [aria-selected=true]{scroll-snap-align:center}\
.ot-sr-list{position:relative;isolation:isolate;anchor-scope:--sr-on;transition:opacity .2s}.ot-sr[data-busy=true] .ot-sr-list{opacity:.6}.ot-sr-name{padding:.7rem .6rem .3rem;color:var(--sr-dim);font-size:.7rem;font-weight:600;letter-spacing:.06em;text-transform:uppercase}\
.ot-sr-list>:first-of-type>.ot-sr-name{padding-top:.4rem}.ot-sr-cell{position:relative}.ot-sr-item{position:relative;display:flex;align-items:center;gap:.75rem;min-height:2.75rem;padding:.42rem .6rem;border-radius:.75rem;color:var(--sr-ink);text-decoration:none;cursor:pointer;scroll-margin:.5rem}.ot-sr-item[aria-selected=true]{anchor-name:--sr-on}\
.ot-sr-glide{position:absolute;z-index:-1;position-anchor:--sr-on;top:anchor(top);left:anchor(left);width:anchor-size(width);height:anchor-size(height);border-radius:.75rem;background:var(--sr-wash);box-shadow:inset 0 0 0 1px var(--sr-line);pointer-events:none}.ot-sr-list:not(:has(.ot-sr-item[aria-selected=true]))>.ot-sr-glide{opacity:0}\
@supports not (anchor-name:--a){.ot-sr-glide{display:none}.ot-sr-item[aria-selected=true]{background:var(--sr-wash);box-shadow:inset 0 0 0 1px var(--sr-line)}}@media(forced-colors:active){.ot-sr-item[aria-selected=true]{outline:2px solid}}\
.ot-sr-face{display:grid;flex:none;place-items:center;width:2.1rem;height:2.1rem;overflow:hidden;border-radius:.65rem;font-size:1.05rem;transition:scale .3s var(--sr-spring),color .2s}.ot-sr-item:not([aria-selected=true],.ot-sr-grid *)>.ot-sr-face{background:var(--sr-wash);color:var(--sr-dim)}:is(.ot-sr-item[aria-selected=true]>.ot-sr-face,.ot-sr-grid .ot-sr-face,.ot-sr-cover){background:linear-gradient(135deg,color-mix(in srgb,currentColor 20%,transparent),color-mix(in srgb,currentColor 6%,transparent))}.ot-sr-face svg{width:1.05rem;height:1.05rem}.ot-sr-face img{width:100%;height:100%;object-fit:cover}.ot-sr-item[aria-selected=true] .ot-sr-face{scale:1.07}.ot-sr-item>.ot-sr-face[data-plain=true]:is(*,*){width:1.5rem;height:1.5rem;background:none!important}.ot-sr .ot-menu{width:max-content!important;min-width:11rem!important}\
.ot-sr-words{display:grid;flex:1;min-width:0;gap:.05rem}.ot-sr-words>*{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.ot-sr-words>:first-child{font-weight:500}.ot-sr-words mark{background:none;font-weight:700}.ot-sr-words small{color:var(--sr-dim);font-size:.77rem}\
.ot-sr-badge{flex:none;padding:.1rem .45rem;border-radius:99px;font-size:.68rem;font-weight:600;line-height:1.5}.ot-sr-end{flex:none;color:var(--sr-dim);font-size:.75rem;font-variant-numeric:tabular-nums}.ot-sr-go{display:inline-flex;flex:none;width:0;overflow:hidden;color:var(--sr-dim);opacity:0;transition:width .25s,opacity .2s}.ot-sr-go svg{width:.95rem;height:.95rem;flex:none}.ot-sr-item[aria-selected=true] .ot-sr-go{width:.95rem;opacity:1}\
.ot-sr-off{position:absolute;top:50%;right:.5rem;display:grid;place-items:center;width:1.75rem;height:1.75rem;margin-top:-.875rem;border-radius:.5rem;color:var(--sr-dim);cursor:pointer}.ot-sr-off:hover{background:var(--sr-line);color:var(--sr-ink)}.ot-sr-off svg{width:.85rem;height:.85rem}.ot-sr-cell:has(.ot-sr-off)>.ot-sr-item{padding-right:2.6rem}\
.ot-sr-flow{display:flex;flex-wrap:wrap;gap:.4rem;padding:.2rem .5rem .5rem}\
.ot-sr-panel[data-layout~=compact] .ot-sr-item{min-height:2.1rem;padding-block:.2rem;gap:.6rem}.ot-sr-panel[data-layout~=compact] .ot-sr-face{width:1.4rem;height:1.4rem;background:none;border-radius:.4rem}.ot-sr-panel[data-layout~=compact] .ot-sr-words{display:flex;align-items:baseline;gap:.5rem}.ot-sr-panel[data-layout~=compact] .ot-sr-words>:first-child{flex:none;max-width:70%}\
.ot-sr-grid{display:grid;grid-template-columns:repeat(var(--sr-cols,3),minmax(0,1fr));gap:.35rem}.ot-sr-grid .ot-sr-item{flex-direction:column;align-items:stretch;gap:.5rem;height:100%;padding:.5rem}.ot-sr-grid .ot-sr-face{width:100%;height:auto;aspect-ratio:16/10;font-size:1.8rem;border-radius:.6rem}.ot-sr-grid .ot-sr-face svg{width:1.7rem;height:1.7rem}.ot-sr-grid .ot-sr-item[aria-selected=true] .ot-sr-face{scale:1.02}.ot-sr-grid :is(.ot-sr-go,.ot-sr-end){display:none}.ot-sr-grid .ot-sr-badge{position:absolute;top:.85rem;right:.85rem;background:var(--sr-p)}\
.ot-sr-pane{display:none;flex:none;width:44%;max-height:min(25rem,58dvh);overflow-y:auto;scrollbar-width:thin;border-left:1px solid var(--sr-line);padding:1.1rem}@container(min-width:34rem){.ot-sr-pane{display:block}}\
.ot-sr-cover{display:grid;place-items:center;width:100%;aspect-ratio:16/9;margin-bottom:.9rem;overflow:hidden;border-radius:.85rem;font-size:3rem}.ot-sr-cover img{width:100%;height:100%;object-fit:cover}.ot-sr-cover svg{width:2.6rem;height:2.6rem}.ot-sr-pane b{display:block;font-size:1.02rem}.ot-sr-pane p{margin:.35rem 0 0;color:var(--sr-dim);line-height:1.55}.ot-sr-pane dl{display:grid;grid-template-columns:auto 1fr;gap:.35rem 1rem;margin:.9rem 0 0;padding-top:.8rem;border-top:1px solid var(--sr-line);font-size:.8rem}.ot-sr-pane dt{color:var(--sr-dim)}.ot-sr-pane dd{margin:0;font-weight:500;text-align:right}\
.ot-sr-bone{display:flex;align-items:center;gap:.75rem;min-height:2.75rem;padding:.42rem .6rem}.ot-sr-bone>*{border-radius:.5rem;background:linear-gradient(100deg,var(--sr-wash) 35%,var(--sr-line) 50%,var(--sr-wash) 65%) 0 0/250% 100%}.ot-sr-bone>:first-child{flex:none;width:2.1rem;height:2.1rem;border-radius:.65rem}.ot-sr-bone>:nth-child(2){flex:1;height:.8rem}.ot-sr-bone>:nth-child(3){width:15%;height:.8rem}.ot-sr-bone:nth-child(2)>:nth-child(2){flex:.7}.ot-sr-bone:nth-child(2)>:nth-child(3){margin-left:auto}\
.ot-sr-none{display:grid;justify-items:center;gap:.35rem;padding:2rem 1.25rem 1.75rem;text-align:center}.ot-sr-none>:first-child{display:grid;place-items:center;width:3.6rem;height:3.6rem;margin-bottom:.5rem;border-radius:50%;background:var(--sr-wash);box-shadow:0 0 0 .55rem color-mix(in srgb,var(--sr-wash) 45%,transparent);color:var(--sr-dim)}.ot-sr-none>:first-child svg{width:1.5rem;height:1.5rem}.ot-sr-none b{max-width:100%;overflow-wrap:anywhere;font-size:.95rem}.ot-sr-none p{margin:0;max-width:22rem;color:var(--sr-dim)}.ot-sr-act{margin-top:.6rem;min-height:2.25rem;padding:.35rem 1rem;border-radius:.7rem;background:var(--sr-ink);color:var(--sr-p);font-weight:600;cursor:pointer;transition:scale .2s}.ot-sr-act:active{scale:.96}.ot-sr-mean{padding:.35rem 0;margin:-.35rem 0;border-radius:.3rem;font-weight:600;text-decoration:underline;text-decoration-color:color-mix(in srgb,currentColor 40%,transparent);text-underline-offset:3px;cursor:pointer}.ot-sr-mean:hover{text-decoration-color:currentColor}.ot-sr-mean:focus-visible{outline:2px solid currentColor;outline-offset:2px}\
.ot-sr-foot{display:flex;align-items:center;gap:.9rem;padding:.5rem .95rem;border-top:1px solid var(--sr-line);background:var(--sr-wash);color:var(--sr-dim);font-size:.72rem}.ot-sr-foot>span{display:inline-flex;align-items:center;gap:.3rem}.ot-sr-foot kbd{min-width:1.35rem;padding:.05rem .3rem;border-radius:.35rem;background:var(--sr-p);box-shadow:0 0 0 1px var(--sr-line),0 1.5px 0 var(--sr-line);color:var(--sr-ink);font:500 .68rem/1.5 ui-sans-serif,system-ui;text-align:center}.ot-sr-foot>:last-child{margin-left:auto}@media(pointer:coarse){.ot-sr-foot{display:none}.ot-sr-chip{min-height:2.75rem}.ot-sr-panel[data-layout~=compact] .ot-sr-item{min-height:2.75rem}.ot-sr :is(.ot-sr-tool,.ot-sr-tag button,.ot-sr-off)::after{content:\"\";position:absolute;inset:50% auto auto 50%;width:2.75rem;height:2.75rem;translate:-50% -50%}}@container(max-width:24rem){.ot-sr-foot>span:nth-child(n+3){display:none}}\
.ot-sr-answer{margin:.35rem;padding:.9rem 1rem;border-radius:.9rem;background:linear-gradient(120deg,rgb(99 102 241/.12),rgb(217 70 239/.1) 55%,rgb(34 211 238/.1));line-height:1.65}.ot-sr-answer>:first-child{display:flex;align-items:center;gap:.4rem;margin-bottom:.35rem;font-size:.75rem;font-weight:600}.ot-sr-answer>:first-child svg{width:.95rem;height:.95rem}.ot-sr-answer p{margin:0;white-space:pre-wrap;overflow-wrap:anywhere}.ot-sr-answer[data-busy=true] p::after{content:\"\";display:inline-block;width:.5rem;height:1.05em;margin-left:.2rem;border-radius:2px;background:linear-gradient(#6366f1,#d946ef);vertical-align:-.15em}\
.ot-sr-think{display:grid;gap:.5rem;padding:.35rem 0}.ot-sr-think>*{height:.7rem;border-radius:99px;background:linear-gradient(100deg,rgb(99 102 241/.2) 30%,rgb(217 70 239/.5) 50%,rgb(34 211 238/.25) 70%) 0 0/250% 100%}.ot-sr-think>:last-child{width:60%}\
.ot-sr-veil,.ot-sr-leave{display:none}\
@media(prefers-reduced-motion:no-preference){@keyframes ot-sr-in{from{opacity:0;translate:0 -.6rem;scale:.965}}@keyframes ot-sr-out{to{opacity:0;translate:0 -.35rem;scale:.98}}@keyframes ot-sr-row{from{opacity:0;translate:0 .45rem}}@keyframes ot-sr-turn{to{rotate:1turn}}@keyframes ot-sr-shine{from{background-position:120% 0}to{background-position:-60% 0}}@keyframes ot-sr-flow{to{background-position:300% 0}}@keyframes ot-sr-pop{from{opacity:0;scale:.6}}@keyframes ot-sr-blink{50%{opacity:.2}}@keyframes ot-sr-look{30%{rotate:-14deg;scale:1.12}65%{rotate:9deg}}@keyframes ot-sr-lift{from{opacity:.4;translate:0 1.5rem;scale:.96}}@keyframes ot-sr-fade{from{opacity:0}}\
.ot-sr-panel[data-open=true]{animation:ot-sr-in .42s var(--sr-spring) backwards}.ot-sr-panel[data-open=false]{animation:ot-sr-out .17s ease-in forwards}.ot-sr-cell,.ot-sr-flow>*{animation:ot-sr-row .32s cubic-bezier(.2,.9,.3,1) backwards}.ot-sr-cell:nth-child(3){animation-delay:22ms}.ot-sr-cell:nth-child(4){animation-delay:44ms}.ot-sr-cell:nth-child(5){animation-delay:66ms}.ot-sr-cell:nth-child(n+6){animation-delay:88ms}\
.ot-sr-glide{transition:top .3s var(--sr-spring),left .3s var(--sr-spring),width .3s,height .3s,opacity .15s}.ot-sr-tag,.ot-sr-tool svg{animation:ot-sr-pop .32s var(--sr-spring)}.ot-sr[data-busy=true] .ot-icon::after{animation:ot-sr-turn .75s linear infinite}.ot-sr .ot-icon svg{transition:scale .25s}.ot-sr:focus-within:not([data-busy=true]) .ot-icon svg{animation:ot-sr-look .55s ease-out}\
.ot-sr-bone>*,.ot-sr-think>*{animation:ot-sr-shine 1.4s linear infinite}.ot-sr[data-ask=true] .ot-sr-aura:is(*,*)::before,.ot-sr[data-ask=true] .ot-sr-aura::after{animation:ot-sr-flow 7s linear infinite}.ot-sr-none>:first-child{animation:ot-sr-pop .5s var(--sr-spring)}.ot-sr-answer[data-busy=true] p::after{animation:ot-sr-blink .9s infinite}.ot-sr-peek{animation:ot-sr-row .3s ease-out}.ot-sr-answer{animation:ot-sr-row .35s ease-out}}";

const OVERLAY: &str = ".ot-sr[data-live=true]>.ot-sr-veil{display:block;position:fixed;top:0;left:0;width:100vw;height:100dvh;z-index:90;background:rgb(12 10 9/.45);backdrop-filter:blur(5px);transition:opacity .17s}.ot-sr[data-live=true][data-open=false]>.ot-sr-veil{opacity:0}\
.ot-sr[data-live=true]>.ot-sr-body{position:fixed;top:min(12dvh,7rem);left:50%;z-index:100;width:min(42rem,100vw - 1.5rem);margin-left:calc(min(42rem,100vw - 1.5rem)/-2);transition:opacity .17s}.ot-sr[data-live=true][data-open=false]>.ot-sr-body{opacity:0}.ot-sr[data-live=true]>.ot-sr-body .ot-box{background:var(--sr-p)}\
.ot-sr[data-live=true]>.ot-sr-body>.ot-sr-panel{position:relative;top:0;left:0;right:auto;width:100%;margin:.6rem 0 0}:root:has(.ot-sr[data-overlay=true][data-live=true]){overflow:hidden}\
@media(prefers-reduced-motion:no-preference){.ot-sr[data-live=true]>.ot-sr-veil{animation:ot-sr-fade .25s}.ot-sr[data-live=true][data-open=true]>.ot-sr-body{animation:ot-sr-lift .45s var(--sr-spring)}}";

const FULL: &str = "@media(max-width:639px){:root:has(.ot-sr[data-full=true][data-live=true]){overflow:hidden}.ot-sr[data-live=true]>.ot-sr-veil{display:none}.ot-sr[data-live=true]>.ot-sr-body{position:fixed;top:0;left:0;z-index:100;display:flex;flex-direction:column;width:100vw;height:100dvh;margin:0;padding:.75rem .75rem 0;background:var(--sr-p);transition:opacity .17s}.ot-sr[data-live=true][data-open=false]>.ot-sr-body{opacity:0}\
.ot-sr[data-live=true]>.ot-sr-body>.ot-sr-panel{position:relative;top:0;left:0;right:auto;flex:1;width:auto;min-height:0;margin:.5rem -.75rem 0;border-width:1px 0 0;border-radius:0;box-shadow:none}.ot-sr[data-live=true] .ot-sr-scroll{max-height:none}.ot-sr[data-live=true] .ot-sr-leave{display:inline-flex;height:2.75rem;padding:0 .35rem;color:var(--sr-ink)}\
@media(prefers-reduced-motion:no-preference){.ot-sr[data-live=true][data-open=true]>.ot-sr-body{animation:ot-sr-lift .38s cubic-bezier(.2,.9,.3,1)}}}";

const FOLD: &str = ".ot-sr[data-fold=true] .ot-box{max-width:100%}.ot-sr[data-fold=true][data-side=right] .ot-sr-bar{justify-content:flex-end}.ot-sr[data-fold=true]:not([data-filled=true]):not(:focus-within) .ot-box{max-width:var(--sr-h);justify-content:center;gap:0;padding-inline:0}\
.ot-sr[data-fold=true]:not([data-filled=true]):not(:focus-within) .ot-box>:not(.ot-icon,.ot-well,.ot-e,style){display:none}.ot-sr[data-fold=true]:not([data-filled=true]):not(:focus-within) .ot-well{position:absolute;inset:0;opacity:0}.ot-sr[data-fold=true]:not([data-filled=true]):not(:focus-within) :is(.ot-well,.ot-well *){cursor:pointer}\
@media(prefers-reduced-motion:no-preference){.ot-sr[data-fold=true] .ot-box{transition:max-width .5s cubic-bezier(.25,1.1,.4,1),background-color .2s,box-shadow .2s}}";

const SKINS: [(&str, &str); 8] = [
    ("glass", ".ot-sr-panel[data-skin~=glass]{background:color-mix(in srgb,var(--sr-p) 72%,transparent);backdrop-filter:blur(22px) saturate(1.7)}"),
    ("crystal", ".ot-sr-panel[data-skin~=crystal]{background:color-mix(in srgb,var(--sr-p) 78%,transparent);backdrop-filter:blur(24px) saturate(1.8);box-shadow:inset 0 1px 0 rgb(255 255 255/.5),0 26px 60px -18px var(--sr-shade)}"),
    ("neon", ".ot-sr-panel[data-skin~=neon]{border-color:color-mix(in oklab,currentColor 70%,transparent);box-shadow:0 0 1.6em -.3em currentColor,0 26px 60px -18px var(--sr-shade)}"),
    ("cyber", ".ot-sr-panel[data-skin~=cyber]{border-color:currentColor;border-radius:0;clip-path:polygon(0 0,calc(100% - 16px) 0,100% 16px,100% 100%,16px 100%,0 calc(100% - 16px));font-family:ui-monospace,monospace}"),
    ("aurora", ".ot-sr-panel[data-skin~=aurora]{border-color:transparent;background:linear-gradient(var(--sr-p),var(--sr-p)) padding-box,linear-gradient(100deg,#fb923c,#f472b6,#a78bfa,#38bdf8) border-box}"),
    ("holo", ".ot-sr-panel[data-skin~=holo]{border-color:transparent;background:linear-gradient(var(--sr-p),var(--sr-p)) padding-box,linear-gradient(110deg,#67e8f9,#a5b4fc,#f0abfc,#fda4af,#fcd34d) border-box}"),
    ("orbit", ".ot-sr-panel[data-skin~=orbit]{border-color:transparent;background:linear-gradient(var(--sr-p),var(--sr-p)) padding-box,linear-gradient(100deg,#6366f1,#d946ef,#fb923c,#22d3ee) border-box}"),
    ("clay", ".ot-sr-panel[data-skin~=clay]{border-color:transparent;border-radius:1.6rem;box-shadow:inset 0 3px 5px rgb(255 255 255/.25),inset 0 -5px 9px rgb(0 0 0/.08),0 22px 40px -16px var(--sr-shade)}"),
];

pub const ASK_ROW: &str = "Ask AI";

impl<N> Search<N> {
    pub fn lone(self) -> Field<N> {
        self.split().0
    }

    pub fn split(mut self) -> (Field<N>, Self) {
        let mut field = self.base;
        self.base = Field::default();
        field.look = self.look.clone();
        field.kids = std::mem::take(&mut self.kids);
        self.answer = self.answer.take().filter(|answer| !answer.trim().is_empty());
        (field, self)
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn prepare(&mut self, field: &mut Field<N>) {
        let look = &mut field.look;
        let place = ["hero", "header", "sidebar", "toolbar", "appbar"].into_iter().find(|word| look.has(word));
        let (size, radius, variant) = match place {
            Some("hero") => (Size::Xl, Radius::Full, Variant::Outline),
            Some("header") => (Size::Sm, Radius::Full, Variant::Soft),
            Some("sidebar") => (Size::Sm, Radius::Lg, Variant::Soft),
            Some("toolbar") => (Size::Sm, Radius::Md, Variant::Outline),
            Some("appbar") => (Size::Lg, Radius::Full, Variant::Soft),
            _ => (look.size, look.radius_or(if look.has("fold") { Radius::Full } else { Radius::Lg }), look.variant_or(Variant::Outline)),
        };
        if !look.sized {
            look.size = size;
        }
        look.radius = look.radius.or((!look.has("prompt")).then_some(radius));
        look.variant = look.variant.or(Some(variant));
        self.look = look.clone();
        if let Some(scopes) = self.scopes.take() {
            field.units = Some(scopes);
            field.look.words.push("units_first");
        }
        field.enter_key.get_or_insert_with(|| "search".into());
        field.keyboard.get_or_insert_with(|| "search".into());
    }

    pub fn paneled(&self, field: &Field<N>) -> bool {
        let lists = [&self.results, &self.actions].into_iter().any(Option::is_some);
        lists || self.trending.is_some() || self.recents.is_some() || self.tokens.is_some() || self.facets.is_some() || self.ask.is_some() || field.suggest.is_some() || field.recent.is_some()
    }

    pub fn keys(&self) -> Vec<String> {
        self.tokens.iter().flat_map(|all| all.0.iter()).map(|one| one.value.clone()).collect()
    }

    pub fn columns(&self) -> usize {
        if self.has("grid") {
            self.columns.map_or(3, |columns| columns.get().clamp(1.0, 6.0) as usize)
        } else {
            1
        }
    }

    pub fn short(&self, text: &str) -> usize {
        let size = text.trim().chars().count();
        if size == 0 {
            return 0;
        }
        self.min.map_or(0, |min| min.get().max(0.0) as usize).saturating_sub(size)
    }

    fn places(&self) -> &'static str {
        self.side.as_deref().and_then(|side| ["left", "center", "right"].into_iter().find(|known| *known == side)).unwrap_or(if self.has("hero") { "center" } else { "left" })
    }

    pub fn side_name(&self) -> &'static str {
        self.places()
    }

    pub fn aura_class(&self) -> String {
        cx(&["ot-sr-aura", if self.has("prompt") { "rounded-3xl" } else { self.look.radius_or(Radius::Lg).class() }])
    }

    pub fn tone(&self) -> &'static crate::Tone {
        self.look.tone_or(Color::Primary)
    }

    pub fn layout(&self) -> Option<String> {
        let words: Vec<&str> = ["grid", "compact", "preview", "toolbar"].into_iter().filter(|word| self.has(word)).map(|word| if word == "toolbar" { "compact" } else { word }).collect();
        (!words.is_empty()).then(|| words.join(" "))
    }

    fn skins(&self) -> impl Iterator<Item = &'static (&'static str, &'static str)> + '_ {
        SKINS.iter().filter(|(name, _)| self.has(name) || (*name == "glass" && self.look.variant == Some(Variant::Glass)))
    }

    pub fn skin(&self) -> Option<String> {
        let names: Vec<&str> = self.skins().map(|(name, _)| *name).collect();
        (!names.is_empty()).then(|| names.join(" "))
    }

    pub fn is_full(&self) -> bool {
        self.has("full") || self.has("appbar") || self.has("overlay")
    }

    pub fn sheet(&self, id: &str) -> String {
        let wide = self.width.map(|width| width.get().clamp(8.0, 90.0)).unwrap_or(match () {
            _ if self.has("preview") => 46.0,
            _ if self.has("grid") => 34.0,
            _ if self.has("header") => 30.0,
            _ if self.has("sidebar") => 24.0,
            _ => 20.0,
        });
        let name: String = id.chars().filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_')).collect();
        let mut all = format!("{SHEET}.ot-sr[data-sr=\"{name}\"]{{--sr-h:{};--sr-w:{}rem;--sr-cols:{}}}", self.look.pick(HIGH), number(wide), self.columns());
        let live = ".ot-sr[data-live";
        if self.has("overlay") {
            all.push_str(&OVERLAY.replace(live, ".ot-sr[data-overlay=true][data-live"));
        }
        if self.is_full() {
            all.push_str(&FULL.replace(live, ".ot-sr[data-full=true][data-live"));
        }
        if self.has("fold") {
            all.push_str(FOLD);
        }
        self.skins().for_each(|(_, css)| all.push_str(css));
        all
    }

    pub fn sort_now<'a>(&'a self, mind: &'a Mind) -> Option<&'a str> {
        let outside = self.sort.as_deref();
        if self.onsort.is_some() && outside.is_some() {
            return outside;
        }
        mind.sort.as_deref().or(outside).or_else(|| self.sorts.as_ref().and_then(|all| all.0.first()).map(String::as_str))
    }

    pub fn first_sort(&self, mind: &Mind) -> bool {
        self.sort_now(mind) == self.sorts.as_ref().and_then(|all| all.0.first()).map(String::as_str)
    }

    pub fn board(&self, suggest: &[Choice], asked: &Asked) -> Board {
        let text = asked.text.trim();
        let mut board = Board { state: "start", ..Board::default() };
        let words = |all: &Option<Strs>, kind: &'static str| -> Vec<Line> { all.iter().flat_map(Strs::iter).map(|one| line(kind, hit(one), "")).collect() };
        let list = |all: &Option<Hits>| all.as_ref().map(|all| all.0.clone()).unwrap_or_default();
        if asked.asking {
            board.state = "answer";
            if text.is_empty() && self.answer.is_none() && !asked.busy {
                board.add("Try asking", "rows", words(&self.questions, "question"));
            }
            if self.answer.is_some() {
                board.add("Sources", "rows", list(&self.sources).into_iter().map(|one| line("hit", one, "")).collect());
            }
            return board;
        }
        let keys = self.keys();
        if let Some((_, key, part)) = half_token(asked.text, &keys) {
            let known = self.tokens.iter().flat_map(|all| all.0.iter()).find(|one| one.value == key);
            let values = known.and_then(|one| one.hint.as_deref()).unwrap_or_default().split(',').map(str::trim).filter(|value| !value.is_empty());
            let lines = values.map(|value| hit(value).icon(known.and_then(|one| one.icon.clone()).unwrap_or_else(|| Visual::from(crate::icons::filter()))).value(format!("{key}:{value}")));
            let lines: Vec<Line> = lines.filter(|one| part.is_empty() || rank(one, part).is_some()).map(|one| line("value", one, part)).collect();
            if !lines.is_empty() {
                board.state = "token";
                board.add(key, "rows", lines);
                return board;
            }
        }
        if self.short(text) > 0 {
            board.state = "short";
            return board;
        }
        let limit = self.limit.map_or(if suggest.is_empty() { 12 } else { 8 }, |limit| limit.get().max(1.0) as usize);
        let offers: Vec<Hit> = suggest.iter().filter(|one| !asked.recents.contains(&one.value)).cloned().map(Hit::from).collect();
        if text.is_empty() && asked.filters.is_empty() {
            board.add("Recent searches", "recent", asked.recents.iter().map(|one| line("recent", hit(one), "")).collect());
            board.add("Trending", "flow", words(&self.trending, "trend"));
            board.add("Narrow it down", "flow", self.tokens.iter().flat_map(|all| all.0.iter()).map(|one| line("key", Hit { text: format!("{}:", one.text), note: None, ..Hit::from(one.clone()) }, "")).collect());
            board.sections.extend(by_group("rows", offers.into_iter().take(limit).map(|one| line("suggest", one, "")).collect(), ""));
            board.sections.extend(by_group("rows", list(&self.actions).into_iter().map(|one| line("hit", one, "")).collect(), "Quick actions"));
            if self.has("browse") {
                let all: Vec<Hit> = list(&self.results).into_iter().filter(|one| self.within(one, asked)).collect();
                board.total = all.len();
                board.sections.extend(by_group("hits", all.into_iter().take(limit).map(|one| line("hit", one, "")).collect(), ""));
            }
            return board;
        }
        let remote = self.has("remote");
        let mut found: Vec<(usize, Line)> = Vec::new();
        let sources = offers.into_iter().map(|one| ("suggest", one)).chain(list(&self.results).into_iter().map(|one| ("hit", one)));
        for (kind, one) in sources {
            let near = rank(&one, text);
            if remote && kind == "hit" {
                let spots = near.map(|(_, spots)| spots).unwrap_or_default();
                found.push((0, Line { kind, parts: parts(&one.text, &spots), hit: one }));
            } else if let Some((cost, spots)) = near.filter(|_| self.within(&one, asked)) {
                found.push((if asked.first_sort { cost } else { 0 }, Line { kind, parts: parts(&one.text, &spots), hit: one }));
            }
        }
        found.sort_by_key(|(cost, _)| *cost);
        board.total = self.total.map_or(found.len(), |total| total.get().max(0.0) as usize);
        board.sections = by_group("hits", found.into_iter().take(limit).map(|(_, one)| one).collect(), "");
        let mut deeds: Vec<(usize, Line)> = list(&self.actions).into_iter().filter(|_| !text.is_empty()).filter_map(|one| rank(&one, text).map(|(cost, spots)| (cost, Line { kind: "hit", parts: parts(&one.text, &spots), hit: one }))).collect();
        deeds.sort_by_key(|(cost, _)| *cost);
        let none = board.sections.is_empty() && deeds.is_empty();
        board.sections.extend(by_group("rows", deeds.into_iter().map(|(_, one)| one).collect(), "Quick actions"));
        board.state = match (none, asked.busy) {
            (true, true) => "wait",
            (true, false) => "none",
            _ => "results",
        };
        if none && !asked.busy {
            let all = suggest.iter().map(|one| one.text.as_str()).chain([&self.results, &self.actions].into_iter().flatten().flat_map(|all| all.0.iter()).map(|one| one.text.as_str()));
            board.mean = self.mean.clone().or_else(|| closest(text, all));
        }
        if self.ask.is_some() && !text.is_empty() {
            board.add("", "rows", vec![line("ask", hit(format!("{ASK_ROW}: “{text}”")).value(text).icon(crate::icons::sparkles()), "")]);
        }
        if self.all.is_some() && board.total > 1 {
            board.add("", "rows", vec![line("all", hit(format!("See all {} results", grouped(board.total as f64))).value(text).icon(crate::icons::arrow_right()), "")]);
        }
        board
    }

    fn within(&self, one: &Hit, asked: &Asked) -> bool {
        holds(one, asked.filters) && asked.scope.map_or(true, |scope| belongs(one, scope))
    }

    pub fn ghost(&self, text: &str, board: &Board) -> Option<String> {
        if text.is_empty() || !self.has("complete") {
            return None;
        }
        let typed = flat(text);
        let lines = board.lines().filter(|one| matches!(one.kind, "hit" | "suggest" | "recent")).map(|one| one.hit.text.as_str());
        lines.map(|name| (flat(name), name)).find(|(name, _)| name.len() > typed.len() && name.starts_with(&typed)).map(|(_, name)| name.to_string())
    }

    pub fn status(&self, text: &str, board: &Board) -> Option<String> {
        let short = self.short(text);
        match board.state {
            "short" => Some(format!("Type {short} more letter{}", if short == 1 { "" } else { "s" })),
            "wait" => Some("Searching…".into()),
            "results" if board.total > 0 => {
                let took = self.took.map(|took| format!(" · {} ms", number(took.get()))).unwrap_or_default();
                Some(format!("{} result{}{took}", grouped(board.total as f64), if board.total == 1 { "" } else { "s" }))
            }
            _ => None,
        }
    }
}

#[macro_export]
macro_rules! searchbox {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        if $p.kind.is_none() { $p.kind = ::core::option::Option::Some("search".into()); }
        if $p.icon.is_none() { $p.icon = ::core::option::Option::Some($crate::icons::search().into()); }
        if $p.placeholder.is_none() && $p.placeholders.is_none() { $p.placeholder = ::core::option::Option::Some("Search…".into()); }
        $p.look.set("clear");
        $crate::__weigh_field!([$($o)*] $p [$($a)*] [$($b)*] search)
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start searchbox Search; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start searchbox Search; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sr_stage {
    ($menu:tt $p:ident $a:tt []) => {{
        let __own: State<::std::string::String> = state($p.value.take().unwrap_or_default());
        $crate::__sr_run!($menu $p $a __own)
    }};
    ($menu:tt $p:ident $a:tt [$b:expr]) => {{
        let __own = $b;
        $crate::__sr_run!($menu $p $a __own)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sr_run {
    ($menu:tt $p:ident [] $text:ident) => {{
        #[allow(unused_mut)]
        fn __draw<T: Clone + PartialEq + ::std::string::ToString + ::core::str::FromStr + 'static>(mut __p: $crate::kit::Search<Node>, __text: State<T>) -> Node {
            $crate::__sr_run!(@draw $menu __p [] __text)
        }
        __draw($p, $text)
    }};
    ($menu:tt $p:ident $a:tt $text:ident) => { $crate::__sr_run!(@draw $menu $p $a $text) };
    (@draw $menu:tt $p:ident [$($a:tt)*] $text:ident) => {$crate::kit::entry::stage(|| {
        let __uid = uid();
        let (mut __f, mut __s) = $p.split();
        let __id = __f.id(&__uid);
        __f.look.id = ::core::option::Option::Some(__id.clone());
        __s.prepare(&mut __f);
        let __text = $text.get().to_string();
        let __mind: State<$crate::kit::search::Mind> = state($crate::kit::search::Mind::default());
        let __own_filters: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::new());
        let __own_recents: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::new());
        let (__leaving, __waiting, __started, __composing, __away) = (keep(0u32), keep(0u32), keep(false), keep(false), keep(true));
        let __filters: $crate::kit::search::Bag = __s.filters.take().unwrap_or_else(|| $crate::__sr_bag!(__own_filters));
        let __bound_recents = __s.recents.is_some();
        let __recents: $crate::kit::search::Bag = __s.recents.take().unwrap_or_else(|| $crate::__sr_bag!(__own_recents));
        let __panel = __s.paneled(&__f);
        let __suggest = if __panel { __f.suggest.take().unwrap_or_default().0 } else { ::std::vec::Vec::new() };
        let __store = __f.recent.take();
        let __keeps = __store.is_some() || __bound_recents;
        let (__off, __overlay, __full) = (__f.disabled_now() || __f.look.has("readonly"), __s.look.has("overlay"), __s.is_full());
        let __write: ::std::rc::Rc<dyn Fn(&str)> = ::std::rc::Rc::new(move |__new: &str| if let ::core::result::Result::Ok(__new) = __new.parse() { $text.set(__new) });
        let __now = __mind.get();
        let (__filters_now, __recents_now) = (__filters(::core::option::Option::None), __recents(::core::option::Option::None));
        let __keys = __s.keys();
        let __busy = $crate::kit::field::waits(__f.loading, &__f.look) == ::core::option::Option::Some(true);
        let __pressed = __f.button.is_some() || __f.button_icon.is_some() || __f.look.has("send") || __f.stop.is_some();
        if !__pressed {
            __f.loading = ::core::option::Option::None;
            __f.look.words.retain(|__word| *__word != "loading");
        }
        {
            let __store = __store.clone();
            let __badge = __f.hotkey.is_some() && __f.keys.is_none();
            effect((), move || {
                if let ::core::option::Option::Some(__kept) = __store.and_then(|__name| storage::local::get(&__name)) {
                    __own_recents.set(__kept.lines().filter(|__one| !__one.is_empty()).map(::std::string::ToString::to_string).collect());
                }
                if __badge {
                    let __system = device::platform().to_lowercase();
                    if __system.starts_with("mac") || __system.starts_with("ip") {
                        __mind.update(|__mind| __mind.mac = true);
                    }
                }
            });
        }
        if __f.keys.is_none() {
            __f.keys = __f.hotkey.as_deref().map(|__keys| $crate::kit::search::keycap(__keys, __now.mac));
        }
        if __now.open && __f.keys.is_some() {
            __f.keys = ::core::option::Option::Some("Esc".into());
        }
        let __keep_recents: ::std::rc::Rc<dyn Fn(::std::vec::Vec<::std::string::String>)> = {
            let __recents = ::std::rc::Rc::clone(&__recents);
            ::std::rc::Rc::new(move |__all| {
                if let ::core::option::Option::Some(__name) = &__store {
                    storage::local::set(__name, &__all.join("\n"));
                }
                __recents(::core::option::Option::Some(__all));
            })
        };
        let __remember: ::std::rc::Rc<dyn Fn(&str)> = {
            let (__recents, __keep_recents) = (::std::rc::Rc::clone(&__recents), ::std::rc::Rc::clone(&__keep_recents));
            ::std::rc::Rc::new(move |__new: &str| if __keeps && !__new.trim().is_empty() {
                __keep_recents($crate::kit::entry::recall(&__recents(::core::option::Option::None), __new.trim()));
            })
        };
        let __set_filters: ::std::rc::Rc<dyn Fn(::std::vec::Vec<::std::string::String>)> = {
            let (__filters, __onfilter) = (::std::rc::Rc::clone(&__filters), __s.onfilter.take());
            ::std::rc::Rc::new(move |__all| {
                let __words = __all.join(",");
                __filters(::core::option::Option::Some(__all));
                if let ::core::option::Option::Some(__onfilter) = &__onfilter {
                    __onfilter(__words);
                }
            })
        };
        let __close: ::std::rc::Rc<dyn Fn()> = {
            let __id = __id.clone();
            ::std::rc::Rc::new(move || if __mind.with(|__mind| __mind.open) {
                __mind.update(|__mind| __mind.shut());
                if __overlay || __full {
                    page::blur(&__id);
                }
                timer::after(180, move || if __mind.with(|__mind| __mind.shown && !__mind.open) {
                    __mind.update(|__mind| __mind.shown = false);
                });
            })
        };
        let __live = !__s.look.has("on_enter");
        let __settle = __f.settle.take();
        {
            let (__settle, __write, __set_filters, __filters, __keys, __now_text) = (__settle.clone(), ::std::rc::Rc::clone(&__write), ::std::rc::Rc::clone(&__set_filters), ::std::rc::Rc::clone(&__filters), __keys.clone(), __text.clone());
            let (__wait, __short) = (__f.wait.take().map_or(250, |__wait| __wait.get().max(0.0) as u32), __s.short(&__text) > 0);
            effect(__text.clone(), move || {
                if !__started.get() {
                    return __started.set(true);
                }
                let (__found, __rest) = $crate::kit::search::tokens(&__now_text, &__keys, false);
                if !__found.is_empty() {
                    let __all = __found.iter().fold(__filters(::core::option::Option::None), |__all, __one| $crate::kit::search::added(&__all, __one));
                    __write(&__rest);
                    return __set_filters(__all);
                }
                let __mine = __waiting.get().wrapping_add(1);
                __waiting.set(__mine);
                if let ::core::option::Option::Some(__settle) = __settle.filter(|_| __live && !__short) {
                    timer::after(__wait, move || if __waiting.get() == __mine { __settle(__now_text) });
                }
            });
        }
        let __asking = __now.asking;
        if __asking {
            __f.placeholder = ::core::option::Option::Some("Ask a question…".into());
            __f.placeholders = ::core::option::Option::None;
        }
        if !__filters_now.is_empty() {
            __f.placeholders = ::core::option::Option::None;
        }
        let (__outside_scope, __onscope) = (__s.scope.take(), __s.onscope.take());
        let __scope = __outside_scope.clone().filter(|_| __onscope.is_some()).or_else(|| __now.scope.clone()).or(__outside_scope).or_else(|| __f.unit.clone());
        let __first_scope = __f.units.as_ref().and_then(|__all| __all.0.first()).map(|__one| __one.value.clone());
        if __f.look.has("units_first") && __f.onunit.is_none() {
            __f.unit = __scope.clone().or_else(|| __first_scope.clone());
            __f.onunit = ::core::option::Option::Some(::std::rc::Rc::new(move |__new: ::std::string::String| {
                __mind.update(|__mind| __mind.scope = ::core::option::Option::Some(__new.clone()));
                if let ::core::option::Option::Some(__onscope) = &__onscope {
                    __onscope(__new);
                }
            }));
        }
        let __query = if __live || __asking || __text.is_empty() { __text.clone() } else { __now.said.clone() };
        let __board = if __panel && __now.shown {
            __s.board(&__suggest, &$crate::kit::search::Asked {
                text: &__query, filters: &__filters_now, recents: &__recents_now, scope: __scope.as_deref().filter(|__scope| ::core::option::Option::Some(*__scope) != __first_scope.as_deref()),
                first_sort: __s.first_sort(&__now), asking: __asking, busy: __busy,
            })
        } else {
            $crate::kit::search::Board::default()
        };
        let __lines: ::std::rc::Rc<::std::vec::Vec<$crate::kit::search::Line>> = ::std::rc::Rc::new(__board.lines().cloned().collect());
        let __count = __lines.len();
        let __eager = (__s.look.has("first") || __overlay) && __now.open && __board.state != "answer";
        let __at = __now.at.filter(|__at| *__at < __count).or_else(|| (__eager && __count > 0).then_some(0));
        let __seen = __panel && __now.shown && !__off && (__overlay || !__board.is_blank() || __asking || __query != __text || __s.facets.is_some());
        let __ghost = if __now.fresh && __now.at.is_none() && __now.open { __s.ghost(&__text, &__board) } else { ::core::option::Option::None };
        if __panel || !__keys.is_empty() {
            __f.look.words.retain(|__word| *__word != "complete");
        }
        let __ask = __s.ask.take();
        let __set_ask: ::std::rc::Rc<dyn Fn(&str)> = {
            let __ask = __ask.clone();
            ::std::rc::Rc::new(move |__question: &str| {
                __mind.update(|__mind| {
                    __mind.asking = true;
                    __mind.at = ::core::option::Option::None;
                    __mind.show();
                });
                if let ::core::option::Option::Some(__ask) = __ask.as_ref().filter(|_| !__question.trim().is_empty()) {
                    __ask(__question.trim().to_string());
                }
            })
        };
        let __submit: ::std::rc::Rc<dyn Fn()> = {
            let (__write, __set_filters, __filters, __close, __remember, __set_ask) = (::std::rc::Rc::clone(&__write), ::std::rc::Rc::clone(&__set_filters), ::std::rc::Rc::clone(&__filters), ::std::rc::Rc::clone(&__close), ::std::rc::Rc::clone(&__remember), ::std::rc::Rc::clone(&__set_ask));
            let (__enter, __keys, __text, __empties) = (__f.enter.take(), __keys.clone(), __text.clone(), __f.look.has("empties"));
            ::std::rc::Rc::new(move || {
                if __asking {
                    return __set_ask(&__text);
                }
                let (__found, __rest) = $crate::kit::search::tokens(&__text, &__keys, true);
                let __rest = if __found.is_empty() { __text.clone() } else { __rest };
                if !__found.is_empty() {
                    __set_filters(__found.iter().fold(__filters(::core::option::Option::None), |__all, __one| $crate::kit::search::added(&__all, __one)));
                    __write(&__rest);
                }
                __remember(&__rest);
                if __live {
                    __close();
                } else {
                    __mind.update(|__mind| {
                        __mind.said = __rest.clone();
                        __mind.at = ::core::option::Option::None;
                        __mind.show();
                    });
                    if let ::core::option::Option::Some(__settle) = &__settle {
                        __settle(__rest.clone());
                    }
                }
                if let ::core::option::Option::Some(__enter) = &__enter {
                    __enter(__rest);
                }
                if __empties {
                    __write("");
                }
            })
        };
        let __choose: ::std::rc::Rc<dyn Fn(&$crate::kit::search::Line, bool)> = {
            let (__write, __set_filters, __filters, __close, __remember, __set_ask) = (::std::rc::Rc::clone(&__write), ::std::rc::Rc::clone(&__set_filters), ::std::rc::Rc::clone(&__filters), ::std::rc::Rc::clone(&__close), ::std::rc::Rc::clone(&__remember), ::std::rc::Rc::clone(&__set_ask));
            let (__onpick, __all, __keys, __text, __id, __empties) = (__s.onpick.take(), __s.all.clone(), __keys.clone(), __text.clone(), __id.clone(), __f.look.has("empties"));
            ::std::rc::Rc::new(move |__line: &$crate::kit::search::Line, __by_key: bool| {
                let __hit = &__line.hit;
                match __line.kind {
                    "ask" | "question" => {
                        __write(&__hit.value);
                        __set_ask(&__hit.value);
                    }
                    "all" => {
                        __remember(&__text);
                        __close();
                        if let ::core::option::Option::Some(__all) = &__all {
                            __all(__text.trim().to_string());
                        }
                        return;
                    }
                    "value" => {
                        let __before = $crate::kit::search::half_token(&__text, &__keys).map(|(__before, ..)| __before.to_string()).unwrap_or_default();
                        __write(&__before);
                        __set_filters($crate::kit::search::added(&__filters(::core::option::Option::None), &__hit.value));
                    }
                    "key" => __write(&::std::format!("{}:", __hit.value)),
                    "recent" | "trend" => {
                        __write(&__hit.value);
                        __mind.update(|__mind| __mind.said = __hit.value.clone());
                    }
                    __kind => {
                        let __stays = __hit.to.is_none() && __hit.run.is_none();
                        if __stays && !__empties {
                            __write(&__hit.value);
                        }
                        if __empties || (__overlay && !__stays) {
                            __write("");
                        }
                        __remember(if __kind == "suggest" { &__hit.value } else { &__text });
                        if let ::core::option::Option::Some(__run) = &__hit.run {
                            __run();
                        }
                        if let ::core::option::Option::Some(__onpick) = &__onpick {
                            __onpick(__hit.value.clone());
                        }
                        if let ::core::option::Option::Some(__to) = __hit.to.as_ref().filter(|_| __by_key) {
                            navigate::to(__to);
                        }
                        if __stays && !__by_key {
                            page::focus(&__id);
                        }
                        let __close = ::std::rc::Rc::clone(&__close);
                        if __by_key {
                            __close();
                        } else {
                            timer::after(30, move || __close());
                        }
                        return;
                    }
                }
                __mind.update(|__mind| {
                    __mind.at = ::core::option::Option::None;
                    __mind.show();
                });
                if !__by_key {
                    page::focus(&__id);
                }
            })
        };
        {
            let __submit = ::std::rc::Rc::clone(&__submit);
            __f.enter = ::core::option::Option::Some(::std::rc::Rc::new(move |_: ::std::string::String| if __at.is_none() || __away.get() { __submit() }));
        }
        let __tools: ::std::vec::Vec<Node> = {
            let mut __tools: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
            for (__tell, __name, __icon) in [(__s.image.take(), "Search with a picture", $crate::icons::camera().to_string()), (__s.scan.take(), "Scan a code", $crate::icons::scan_line().to_string())] {
                if let ::core::option::Option::Some(__tell) = __tell {
                    let __words = __text.clone();
                    __tools.push(button![class: "ot-sr-tool", "type": "button", aria-label: __name, "title": __name, disabled: __off, onclick: move |_| __tell(__words.clone()), markup(__icon)]);
                }
            }
            if __ask.is_some() {
                let __id = __id.clone();
                __tools.push(button![class: "ot-sr-tool", "type": "button", aria-label: "Ask AI", "title": "Ask AI", aria-pressed: __asking.to_string(), disabled: __off, onclick: move |_| {
                    __mind.update(|__mind| {
                        __mind.asking = !__mind.asking;
                        __mind.at = ::core::option::Option::None;
                        __mind.show();
                    });
                    page::focus(&__id);
                }, markup($crate::icons::sparkles().to_string()), span!["AI"]]);
            }
            __tools
        };
        __f.kids.splice(0..0, __tools);
        let __list_id = ::std::format!("{__id}-found");
        if __panel {
            __f.kind = ::core::option::Option::Some("text".into());
        }
        let __columns = __s.columns();
        let __tone = __s.tone();
        let __side = __s.side_name();
        let __place = __f.look.has("readonly");
        let mut __view: Node = {
            let (__close, __choose, __submit, __write, __set_filters, __filters) = (::std::rc::Rc::clone(&__close), ::std::rc::Rc::clone(&__choose), ::std::rc::Rc::clone(&__submit), ::std::rc::Rc::clone(&__write), ::std::rc::Rc::clone(&__set_filters), ::std::rc::Rc::clone(&__filters));
            let (__lines, __ghost, __text, __id, __keep_recents, __recents) = (::std::rc::Rc::clone(&__lines), __ghost.clone(), __text.clone(), __id.clone(), ::std::rc::Rc::clone(&__keep_recents), ::std::rc::Rc::clone(&__recents));
            $crate::__rich_field!($menu __f [
                $($a)*
                role: __panel.then_some("combobox"), aria-autocomplete: __panel.then_some("list"), aria-expanded: __panel.then(|| (__seen && __now.open).to_string()),
                aria-controls: (__seen && __count > 0).then(|| __list_id.clone()), aria-activedescendant: __at.filter(|_| __seen).map(|__at| ::std::format!("{__list_id}-{__at}")),
                "autocomplete": __panel.then_some("off"), "spellcheck": __panel.then_some("false"),
                aria-busy: __busy.then_some("true"),
                oncompositionstart: move |_| __composing.set(true),
                oncompositionend: move |_| __composing.set(false),
                onblur: move |_| __away.set(true),
                onfocus: move |_| {
                    __away.set(false);
                    __leaving.set(__leaving.get().wrapping_add(1));
                    if !__place && !__mind.with(|__mind| __mind.open) {
                        __mind.update(|__mind| __mind.show());
                    }
                },
                onclick: move |_| if !__place && !__mind.with(|__mind| __mind.open) {
                    __mind.update(|__mind| __mind.show());
                },
                oninput: move |_| __mind.update(|__mind| __mind.typed()),
                onkeydown: move |__e: Event| {
                    if __composing.get() || __place {
                        return;
                    }
                    let __accepts = ::core::matches!(__e.key.as_str(), "Tab" | "ArrowRight" | "End") && !__e.shift && __now.at.is_none();
                    if let ::core::option::Option::Some(__whole) = __ghost.as_ref().filter(|_| __accepts) {
                        __write(__whole);
                        if __e.key == "Tab" {
                            let __id = __id.clone();
                            timer::after(0, move || page::focus(&__id));
                        }
                        return;
                    }
                    match __e.key.as_str() {
                        "Enter" => match __at.and_then(|__at| __lines.get(__at)).filter(|_| __now.open) {
                            ::core::option::Option::Some(__line) => __choose(__line, true),
                            ::core::option::Option::None if __busy && __pressed => __submit(),
                            ::core::option::Option::None => {}
                        },
                        "Escape" if __now.open && __panel => __close(),
                        "Escape" if !__text.is_empty() => __write(""),
                        "Backspace" if __text.is_empty() && !__e.repeat => {
                            let mut __all = __filters(::core::option::Option::None);
                            if __all.pop().is_some() {
                                __set_filters(__all);
                            }
                        }
                        "Delete" if __e.shift => if let ::core::option::Option::Some(__line) = __at.and_then(|__at| __lines.get(__at)).filter(|__line| __line.kind == "recent") {
                            __keep_recents(__recents(::core::option::Option::None).into_iter().filter(|__one| *__one != __line.hit.value).collect());
                        },
                        "ArrowDown" | "ArrowUp" if __panel && !__now.open => __mind.update(|__mind| __mind.show()),
                        __key => if let ::core::option::Option::Some(__next) = $crate::kit::search::step(__key, __at, __count, __columns).filter(|_| __now.open) {
                            __mind.update(|__mind| {
                                __mind.at = ::core::option::Option::Some(__next);
                                __mind.keyed = true;
                            });
                        },
                    }
                },
            ] [$text])
        };
        let __chips: Node = {
            let __all: ::std::vec::Vec<Node> = __filters_now.iter().enumerate().map(|(__at, __one)| {
                let (__name, __value) = __one.split_once(':').map_or((::core::option::Option::None, __one.as_str()), |(__name, __value)| (::core::option::Option::Some(::std::format!("{__name}:")), __value));
                let (__set_filters, __filters, __id) = (::std::rc::Rc::clone(&__set_filters), ::std::rc::Rc::clone(&__filters), __id.clone());
                span![class: "ot-sr-tag", span![__name.map(|__name| i![__name]), __value.to_string()], button!["type": "button", aria-label: ::std::format!("Remove {__one}"), disabled: __off, onclick: move |_| {
                    let mut __all = __filters(::core::option::Option::None);
                    if __at < __all.len() {
                        __all.remove(__at);
                    }
                    __set_filters(__all);
                    page::focus(&__id);
                }, markup($crate::icons::x().to_string())]]
            }).collect();
            span![class: "ot-sr-tags", __all]
        };
        let __faint: ::core::option::Option<Node> = __ghost.map(|__whole| span![class: "ot-ghost text-stone-500 dark:text-stone-400", aria-hidden: "true", span![__text.clone()], span![__whole.chars().skip(__text.chars().count()).collect::<::std::string::String>()]]);
        let __panel_node: ::core::option::Option<Node> = __seen.then(|| $crate::kit::entry::stage(|| $crate::__sr_panel!(
            __s __f __board __now __at __mind __id __list_id __text __query __busy __tone __side __lines
            __choose __set_filters __filters_now __keep_recents __recents_now __write __filters
        )));
        let __sheet = __s.sheet(&__id);
        let __shell = |__box: Node| -> Node {
            let (__close_out, __close_veil, __close_leave) = (::std::rc::Rc::clone(&__close), ::std::rc::Rc::clone(&__close), ::std::rc::Rc::clone(&__close));
            div![
                class: $crate::kit::search::OUTER, data-sr: __id.clone(), data-open: __now.open.to_string(), data-live: (__now.shown && (__seen || __overlay)).to_string(), data-ask: __asking.to_string(), data-busy: __busy.to_string(),
                data-overlay: __overlay.then_some("true"), data-full: __full.then_some("true"), data-fold: __s.look.has("fold").then_some("true"), data-filled: (!__text.is_empty() || !__filters_now.is_empty()).then_some("true"), data-side: __side,
                tag!("style", __sheet),
                __overlay.then(|| div![class: "ot-sr-veil", aria-hidden: "true", onclick: move |_| __close_veil()]),
                div![class: "ot-sr-body",
                    onfocusin: move |_| __leaving.set(__leaving.get().wrapping_add(1)),
                    onfocusout: move |_| {
                        let (__mine, __close) = (__leaving.get().wrapping_add(1), ::std::rc::Rc::clone(&__close_out));
                        __leaving.set(__mine);
                        timer::after(140, move || if __leaving.get() == __mine { __close() });
                    },
                    div![class: "ot-sr-bar", __box, span![class: __s.aura_class(), aria-hidden: "true"],
                        (__full || __overlay).then(|| button![class: "ot-sr-tool ot-sr-leave", "type": "button", onclick: move |_| __close_leave(), "Cancel"])],
                    __panel_node,
                    span![class: "sr-only", role: "status", (__busy && !__pressed).then_some("Loading…")],
                ],
                span![hidden: true, aria-hidden: "true", span![class: __tone.text], span![class: __tone.soft], span![class: "ot-ghost text-stone-500 dark:text-stone-400"]],
            ]
        };
        if let Node::Element { children: __children, .. } = &mut __view {
            if let ::core::option::Option::Some(__place) = __children.iter_mut().find(|__child| $crate::__sr_is!(__child, "ot-box")) {
                let mut __box = ::std::mem::replace(__place, Node::Fragment(::std::vec::Vec::new()));
                if let Node::Element { children: __inside, .. } = &mut __box {
                    if let ::core::option::Option::Some(Node::Element { children: __well, .. }) = __inside.iter_mut().find(|__child| $crate::__sr_is!(__child, "ot-well")) {
                        if let ::core::option::Option::Some(__at) = __well.iter().position(|__child| ::core::matches!(__child, Node::Element { tag, .. } if *tag == "input" || *tag == "textarea")) {
                            let __input = __well.remove(__at);
                            __well.insert(__at, span![class: "ot-sr-line", __faint, __input]);
                            __well.insert(__at, __chips);
                        }
                    }
                }
                *__place = __shell(__box);
            }
        }
        __view
    }) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sr_bag {
    ($state:expr) => {{
        let __bag: State<::std::vec::Vec<::std::string::String>> = $state;
        ::std::rc::Rc::new(move |__new: ::core::option::Option<::std::vec::Vec<::std::string::String>>| {
            if let ::core::option::Option::Some(__new) = __new {
                __bag.set(__new);
            }
            __bag.get()
        }) as $crate::kit::search::Bag
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sr_is {
    ($node:expr, $class:literal) => {
        ::core::matches!($node, Node::Element { attrs, .. } if attrs.iter().any(|__attr| __attr.name == "class" && __attr.rendered().is_some_and(|(_, __all)| __all.split(' ').any(|__one| __one == $class))))
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sr_face {
    ($hit:expr, $line:expr, $tone:ident) => {{
        let __usual = match $line {
            "recent" => ::core::option::Option::Some($crate::icons::clock().to_string()),
            "suggest" => ::core::option::Option::Some($crate::icons::search().to_string()),
            "question" => ::core::option::Option::Some($crate::icons::sparkles().to_string()),
            _ => ::core::option::Option::None,
        };
        let __plain = $hit.icon.is_none() && __usual.is_some();
        match (&$hit.picture, &$hit.icon, __usual) {
            (::core::option::Option::Some(__src), ..) => ::core::option::Option::Some(img![src: __src.clone(), alt: "", "loading": "lazy"]),
            (_, ::core::option::Option::Some(__icon), _) => ::core::option::Option::Some($crate::__vis!(__icon.clone())),
            (.., ::core::option::Option::Some(__icon)) => ::core::option::Option::Some(markup(__icon)),
            _ => ::core::option::Option::None,
        }
        .map(|__face: Node| span![class: $crate::kit::cx(&["ot-sr-face", $tone.text]), data-plain: __plain.then_some("true"), aria-hidden: "true", __face])
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __sr_panel {
    (
        $s:ident $f:ident $board:ident $now:ident $at:ident $mind:ident $id:ident $list:ident $text:ident $query:ident $busy:ident $tone:ident $side:ident $lines:ident
        $choose:ident $set_filters:ident $filters:ident $keep_recents:ident $recents:ident $write:ident $bag:ident
    ) => {{
        let __facets: ::core::option::Option<Node> = $s.facets.take().filter(|_| !$now.asking).map(|__all| {
            let __chips: ::std::vec::Vec<Node> = __all.0.into_iter().map(|__one| {
                let __on = $filters.iter().any(|__old| __old.eq_ignore_ascii_case(&__one));
                let (__set_filters, __bag, __id, __name) = (::std::rc::Rc::clone(&$set_filters), ::std::rc::Rc::clone(&$bag), $id.clone(), __one.split_once(':').map_or(__one.as_str(), |(_, __name)| __name).to_string());
                button![class: "ot-sr-chip", "type": "button", aria-pressed: __on.to_string(), onclick: move |_| {
                    __set_filters($crate::kit::search::flipped(&__bag(::core::option::Option::None), &__one));
                    page::focus(&__id);
                }, __on.then(|| markup($crate::icons::check().to_string())), __name]
            }).collect();
            div![class: "ot-sr-head", div![class: "ot-sr-chips", role: "group", aria-label: "Filters", __chips]]
        });
        let __said = $s.status(&$query, &$board);
        let __said = __said.or_else(|| ($board.state == "start" && !$recents.is_empty()).then(|| "Recent searches".to_string()));
        let __said = if !$text.is_empty() && $query != $text && !$now.asking { ::core::option::Option::Some("Press Enter to search".to_string()) } else { __said };
        let __sorted = $s.sort_now(&$now).map(::std::string::ToString::to_string);
        let (__sorts, __onsort) = ($s.sorts.take().unwrap_or_default().0, $s.onsort.take());
        let __sorting: ::core::option::Option<Node> = ($board.state == "results" && !__sorts.is_empty()).then(|| {
            let __all: ::std::vec::Vec<Node> = __sorts.into_iter().map(|__one| {
                let (__onsort, __id, __on) = (__onsort.clone(), $id.clone(), __sorted.as_ref() == ::core::option::Option::Some(&__one));
                let __name = __one.clone();
                button!["type": "button", aria-pressed: __on.to_string(), onclick: move |_| {
                    $mind.update(|__mind| __mind.sort = ::core::option::Option::Some(__one.clone()));
                    if let ::core::option::Option::Some(__onsort) = &__onsort {
                        __onsort(__one.clone());
                    }
                    page::focus(&__id);
                }, __name]
            }).collect();
            div![class: "ot-sr-sorts", role: "group", aria-label: "Sort by", __all]
        });
        let __forget: ::core::option::Option<Node> = ($board.state == "start" && !$recents.is_empty()).then(|| {
            let (__keep_recents, __id) = (::std::rc::Rc::clone(&$keep_recents), $id.clone());
            button![class: "ot-sr-text", "type": "button", aria-label: "Clear recent searches", onclick: move |_| {
                __keep_recents(::std::vec::Vec::new());
                page::focus(&__id);
            }, "Clear all"]
        });
        let __bar = (__said.is_some() || __sorting.is_some()).then(|| div![class: "ot-sr-note", span![role: "status", __said], __sorting, __forget]);
        let __row = |__at: usize, __line: &$crate::kit::search::Line, __sort: &'static str| -> Node {
            let (__hit, __on) = (&__line.hit, $at == ::core::option::Option::Some(__at));
            let (__choose, __mine) = (::std::rc::Rc::clone(&$choose), __line.clone());
            let __words: ::std::vec::Vec<Node> = __line.parts.iter().map(|(__lit, __part)| if *__lit { mark![class: $tone.text, __part.clone()] } else { Node::from(__part.clone()) }).collect();
            if __sort == "flow" {
                let __icon = __hit.icon.clone().or_else(|| (__line.kind == "trend").then(|| $crate::icons::trending_up().into()));
                return span![class: "ot-sr-chip", id: ::std::format!("{}-{__at}", $list), role: "option", aria-selected: __on.to_string(), onclick: move |_| __choose(&__mine, false),
                    $crate::__icon!(__icon, "inline-flex"), __words];
            }
            let mut __item: Node = div![
                class: "ot-sr-item", id: ::std::format!("{}-{__at}", $list), role: "option", aria-selected: __on.to_string(), aria-description: (__line.kind == "recent").then_some("Press Shift and Delete to remove"),
                onclick: move |_| __choose(&__mine, false),
                onpointermove: move |_| if $mind.with(|__mind| __mind.keyed || __mind.at != ::core::option::Option::Some(__at)) {
                    $mind.update(|__mind| {
                        __mind.at = ::core::option::Option::Some(__at);
                        __mind.keyed = false;
                    });
                },
                $crate::__sr_face!(__hit, __line.kind, $tone),
                span![class: "ot-sr-words", span![__words], __hit.note.clone().map(|__note| small![__note])],
                __hit.badge.clone().map(|__badge| span![class: $crate::kit::cx(&["ot-sr-badge", $tone.soft]), __badge]),
                __hit.end.clone().map(|__end| span![class: "ot-sr-end", __end]),
                (__line.kind != "recent").then(|| span![class: "ot-sr-go", aria-hidden: "true", markup($crate::icons::corner_down_left().to_string())]),
            ];
            if let (Node::Element { tag, attrs, .. }, ::core::option::Option::Some(__to)) = (&mut __item, __hit.to.clone()) {
                *tag = "a";
                attrs.push(::otttter::Attr::new("href", __to));
                attrs.push(::otttter::Attr::new("tabindex", "-1"));
            }
            let __off = (__line.kind == "recent").then(|| {
                let (__keep_recents, __left, __id): (_, ::std::vec::Vec<::std::string::String>, _) = (::std::rc::Rc::clone(&$keep_recents), $recents.iter().filter(|__one| **__one != __hit.value).cloned().collect(), $id.clone());
                button![class: "ot-sr-off", "type": "button", "tabindex": "-1", aria-hidden: "true", "title": "Remove", onclick: move |_| {
                    __keep_recents(__left.clone());
                    page::focus(&__id);
                }, markup($crate::icons::x().to_string())]
            });
            div![class: "ot-sr-cell", role: "presentation", __item, __off]
        };
        let mut __next = 0;
        let __groups: ::std::vec::Vec<Node> = $board.sections.iter().enumerate().map(|(__which, __section)| {
            let __first = __next;
            __next += __section.lines.len();
            let __rows: ::std::vec::Vec<Node> = __section.lines.iter().enumerate().map(|(__at, __line)| __row(__first + __at, __line, __section.kind)).collect();
            let __named = !__section.name.is_empty();
            let __rows: Node = match __section.kind {
                "flow" => div![class: "ot-sr-flow", role: "presentation", __rows],
                "hits" if $s.look.has("grid") => div![class: "ot-sr-grid", role: "presentation", __rows],
                _ => Node::from(__rows),
            };
            div![role: "group", aria-label: if __named { __section.name.clone() } else { ::std::format!("Group {}", __which + 1) },
                (__named && __section.kind != "recent").then(|| div![class: "ot-sr-name", role: "presentation", aria-hidden: "true", __section.name.clone()]), __rows]
        }).collect();
        let __found = (!__groups.is_empty()).then(|| div![class: "ot-sr-list", id: $list.clone(), role: "listbox", aria-label: "Search results", span![class: "ot-sr-glide", role: "presentation"], __groups]);
        let __answer: ::core::option::Option<Node> = ($now.asking && ($busy || $s.answer.is_some())).then(|| {
            let __words = $s.answer.take();
            div![class: "ot-sr-answer", data-busy: $busy.to_string(), role: "status",
                div![$crate::__icon!(::core::option::Option::Some($crate::Visual::from($crate::icons::sparkles())), "inline-flex"), if $busy { "Thinking" } else { "Answer" }],
                match __words.filter(|__words| !__words.is_empty()) {
                    ::core::option::Option::Some(__words) => p![__words],
                    ::core::option::Option::None => div![class: "ot-sr-think", aria-hidden: "true", span![], span![], span![]],
                },
            ]
        });
        let __bones = ($board.state == "wait").then(|| div![aria-hidden: "true", (0..4).map(|_| div![class: "ot-sr-bone", span![], span![], span![]]).collect::<::std::vec::Vec<Node>>()]);
        let __nothing: ::core::option::Option<Node> = ($board.state == "none").then(|| {
            let (__write, __id) = (::std::rc::Rc::clone(&$write), $id.clone());
            let __title = $f.empty.take().unwrap_or_else(|| if $query.trim().is_empty() { "Nothing matches these filters".to_string() } else { ::std::format!("No results for “{}”", $query.trim()) });
            let __mean = $board.mean.clone().map(|__mean| {
                let __name = __mean.clone();
                p!["Did you mean ", button![class: $crate::kit::cx(&["ot-sr-mean", $tone.text]), "type": "button", onclick: move |_| {
                    __write(&__mean);
                    $mind.update(|__mind| __mind.said = __mean.clone());
                    page::focus(&__id);
                }, __name], "?"]
            });
            let __hint = $s.empty_hint.take().or_else(|| __mean.is_none().then(|| "Check the spelling or try fewer words.".to_string()));
            let (__onempty, __words) = ($s.onempty.take(), $query.clone());
            let __act = $s.empty_button.take().map(|__name| button![class: "ot-sr-act", "type": "button", onclick: move |_| if let ::core::option::Option::Some(__onempty) = &__onempty { __onempty(__words.clone()) }, __name]);
            div![class: "ot-sr-none", role: "status", span![aria-hidden: "true", markup($crate::icons::search_x().to_string())], b![__title], __mean, __hint.map(|__hint| p![__hint]), __act]
        });
        let __pane: ::core::option::Option<Node> = $s.look.has("preview").then(|| {
            let __one = $at.and_then(|__at| $lines.get(__at)).or_else(|| $lines.first()).filter(|__line| ::core::matches!(__line.kind, "hit" | "suggest")).map(|__line| __line.hit.clone());
            __one.map(|__hit| {
                let __cover: Node = match (__hit.cover.or(__hit.picture), __hit.icon) {
                    (::core::option::Option::Some(__src), _) => img![src: __src, alt: "", "loading": "lazy"],
                    (_, ::core::option::Option::Some(__icon)) => $crate::__vis!(__icon),
                    _ => markup($crate::icons::file_text().to_string()),
                };
                let __facts: ::std::vec::Vec<Node> = __hit.facts.into_iter().map(|(__name, __value)| Node::from(::std::vec![dt![__name], dd![__value]])).collect();
                let __peek = div![class: "ot-sr-peek", div![class: $crate::kit::cx(&["ot-sr-cover", $tone.text]), aria-hidden: "true", __cover], b![__hit.text], __hit.note.map(|__note| p![__note]), __hit.about.map(|__about| p![__about]), (!__facts.is_empty()).then(|| dl![__facts])];
                aside![class: "ot-sr-pane", aria-label: "Preview", keyed(__hit.value, __peek)]
            })
        }).flatten();
        let __hints: ::core::option::Option<Node> = (!$lines.is_empty()).then(|| {
            let __go = if $at.is_some() { "to choose" } else if $now.asking { "to ask" } else { "to search" };
            div![class: "ot-sr-foot", aria-hidden: "true", span![kbd!["↑"], kbd!["↓"], "to move"], span![kbd!["↵"], __go], span![kbd!["Esc"], "to close"]]
        });
        let __blank = (__found.is_none() && __answer.is_none() && __bones.is_none() && __nothing.is_none() && $board.state != "short").then(|| {
            let __words = if $now.asking { "Type a question and press Enter" } else { "Start typing to search" };
            div![class: "ot-sr-none", span![aria-hidden: "true", markup(if $now.asking { $crate::icons::sparkles().to_string() } else { $crate::icons::search().to_string() })], p![__words]]
        });
        div![
            class: $crate::kit::cx(&["ot-sr-panel", $tone.text]), data-open: $now.open.to_string(), data-side: $side, data-layout: $s.layout(), data-skin: $s.skin(), "tabindex": "-1",
            __facets, __bar,
            div![class: "ot-sr-main", div![class: "ot-sr-scroll", data-snap: $now.keyed.to_string(), onwheel: move |_| if $mind.with(|__mind| __mind.keyed) { $mind.update(|__mind| __mind.keyed = false) }, __answer, __bones, __nothing, __found, __blank], __pane],
            __hints,
        ]
    }};
}
