use super::diff::{self, Side, Span};
use super::item::{CodeFile, CodeNotes};
use super::live::{Deed, Live};
use super::{copier, morph, Codeblock, Extra};
use crate::kit::cx;
use crate::kit::ink::{self, Ink};
use crate::kit::many_css::hue;
use crate::kit::tick::{block_css as css, button, part, Act, Kid, Part};
use crate::{icons, Visual};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Word,
    In,
    Out,
    Found(bool),
    Tip(usize),
}

type Bit<'a> = (Ink, &'a str, Option<Hit>);

#[derive(Default)]
struct Row<'a> {
    no: usize,
    old: usize,
    tone: Option<&'static str>,
    dim: bool,
    blank: bool,
    text: &'a str,
    bits: Vec<Bit<'a>>,
}

#[derive(Clone, Copy)]
enum Wrap {
    Fold(bool),
    Scope(usize),
    Gap(usize),
}

type Region = (usize, usize, Wrap);

struct Room {
    digits: usize,
    numbered: bool,
    double: bool,
    own: bool,
}

pub(super) struct View<'a> {
    pub p: &'a Codeblock<()>,
    pub live: Option<&'a Live<'a>>,
    pub copied: Option<bool>,
    pub id: String,
}

pub(super) fn act(deed: Deed) -> Act {
    Act::Block(deed)
}

pub(super) fn sign<N>(class: &str, icon: icons::Icon) -> Part<N> {
    part("span", cx(&["ot-cb-i", class])).set("aria-hidden", "true").add(Kid::Draw(icon.to_string()))
}

pub(super) fn span<N>(class: &str, text: impl Into<String>) -> Part<N> {
    part("span", class).say(text)
}

pub(super) fn tool<N>(icon: icons::Icon, name: &str, deed: Deed) -> Part<N> {
    button("ot-cb-tool", act(deed)).set("aria-label", name).set("title", name).add(sign("", icon))
}

pub(super) fn pieces<N>(pieces: Vec<(Ink, &str)>, more: bool) -> Vec<Kid<N>> {
    let mut out: Vec<Kid<N>> = Vec::with_capacity(pieces.len() + 1);
    for (ink, text) in pieces {
        if ink == Ink::Plain {
            out.push(Kid::Text(text.into()));
        } else {
            out.push(Kid::Part(span(ink.class(), text)));
        }
    }
    if more {
        end(&mut out);
    }
    out
}

fn end<N>(kids: &mut Vec<Kid<N>>) {
    match kids.last_mut() {
        Some(Kid::Text(text)) => text.push('\n'),
        _ => kids.push(Kid::Text("\n".into())),
    }
}

fn cut<'a>(pieces: &[(Ink, &'a str)], mut cuts: Vec<(usize, usize, Hit)>) -> Vec<Bit<'a>> {
    cuts.sort_by_key(|(from, to, _)| (*from, usize::MAX - to));
    let mut out = Vec::with_capacity(pieces.len() + cuts.len());
    let mut at = 0;
    let mut cuts = cuts.into_iter().peekable();
    for (ink, text) in pieces {
        let mut rest = *text;
        while !rest.is_empty() {
            while cuts.peek().is_some_and(|(_, to, _)| *to <= at) {
                cuts.next();
            }
            let (size, hit) = match cuts.peek() {
                Some((from, to, hit)) if *from <= at => ((to - at).min(rest.len()), Some(*hit)),
                Some((from, ..)) => ((from - at).min(rest.len()), None),
                None => (rest.len(), None),
            };
            let (now, later) = rest.split_at(size);
            out.push((*ink, now, hit));
            at += size;
            rest = later;
        }
    }
    out
}

pub fn finds(text: &str, wanted: &str) -> Vec<Span> {
    let wanted: Vec<char> = wanted.chars().flat_map(char::to_lowercase).collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let letters: Vec<(usize, char)> = text.char_indices().flat_map(|(at, letter)| letter.to_lowercase().map(move |small| (at, small))).collect();
    let mut out: Vec<Span> = Vec::new();
    let mut at = 0;
    while at + wanted.len() <= letters.len() {
        if letters[at..].iter().zip(&wanted).all(|((_, a), b)| a == b) {
            let last = letters[at + wanted.len() - 1].0;
            let to = last + text[last..].chars().next().map_or(0, char::len_utf8);
            out.push((letters[at].0, to));
            at += wanted.len();
        } else {
            at += 1;
        }
    }
    out
}

pub fn indent(line: &str) -> usize {
    line.bytes().take_while(|byte| matches!(byte, b' ' | b'\t')).fold(0, |wide, byte| if byte == b'\t' { wide + 4 - wide % 4 } else { wide + 1 })
}

fn lead(line: &str) -> usize {
    line.len() - line.trim_start_matches([' ', '\t']).len()
}

fn indents(rows: &[Row]) -> Vec<usize> {
    let mut all: Vec<usize> = rows.iter().map(|row| if row.text.trim().is_empty() { usize::MAX } else { indent(row.text) }).collect();
    let mut next = 0;
    for at in (0..all.len()).rev() {
        if all[at] == usize::MAX {
            let over = all[..at].iter().rev().find(|wide| **wide != usize::MAX).copied().unwrap_or(0);
            all[at] = next.min(over);
        } else {
            next = all[at];
        }
    }
    all
}

fn collect<N>(root: &Part<N>, found: &mut Vec<String>) {
    for (name, value) in &root.attrs {
        match *name {
            "class" => found.extend(value.split_whitespace().filter(|word| word.starts_with("ot-")).map(String::from)),
            "data-n" | "data-k" | "role" | "id" | "type" | "title" | "href" | "aria-label" | "aria-hidden" => {}
            _ if name.starts_with("data-") => {
                found.push(name.trim_start_matches("data-").into());
                found.push(format!("{}={value}", name.trim_start_matches("data-")));
            }
            _ => {}
        }
    }
    for kid in &root.kids {
        if let Kid::Part(inner) = kid {
            collect(inner, found);
        }
    }
}

pub(super) fn dress<N>(root: Part<N>) -> Part<N> {
    let mut found = Vec::new();
    collect(&root, &mut found);
    found.sort_unstable();
    found.dedup();
    root.add(part("style", "").say(css::sheet(&found)))
}

pub(super) fn light<N>(p: &Codeblock<()>, copied: Option<bool>, extra: Extra<N>) -> Part<N> {
    let view = View { p, live: None, copied, id: String::new() };
    let mut root = dress(view.frame(&[p.mainly()], 0, extra));
    root.main = true;
    root
}

fn stamp<N>(lang: Option<&'static ink::Lang>) -> Part<N> {
    let file = part("span", "ot-cb-file").set("aria-hidden", "true");
    match lang.filter(|lang| !lang.mark.is_empty()) {
        Some(lang) => file.set("data-lang", lang.name).say(lang.mark),
        None => file.add(Kid::Draw("<svg viewBox=\"0 0 18 18\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M4 2h6.5l3.5 3.5v10.5h-10zM10.5 2v3.5h3.5\"/></svg>".into())),
    }
}

fn rail<N>() -> Part<N> {
    let icons = [icons::files(), icons::search(), icons::git_branch(), icons::settings()];
    part("span", "ot-cb-rail").set("aria-hidden", "true").all(icons.into_iter().map(|icon| sign("", icon)))
}

impl View<'_> {
    fn has(&self, word: &str) -> bool {
        self.p.has(word)
    }

    fn edits(&self) -> bool {
        self.live.is_some_and(|live| live.kit.edits())
    }

    fn wraps(&self) -> bool {
        !self.edits() && self.live.and_then(|live| live.mood.wrap).unwrap_or_else(|| self.has("wrap"))
    }

    fn numbered(&self) -> bool {
        self.live.and_then(|live| live.mood.numbers).unwrap_or_else(|| ["lines", "links", "pick"].into_iter().any(|word| self.has(word)) || self.p.start.is_some())
    }

    pub fn frame<N>(&self, files: &[CodeFile], at: usize, mut extra: Extra<N>) -> Part<N> {
        let p = self.p;
        let look = &p.look;
        let (day, dusk) = p.skins(self.live.and_then(|live| live.kit.skin(live.mood)));
        let skin = if day.name == dusk.name { day.name.to_string() } else { format!("{}/{}", day.name, dusk.name) };
        let shot = self.has("shot");
        let base = "ot-cb w-full min-w-0 max-w-full";
        let glows = ["beam", "neon", "float"].into_iter().filter(|word| self.has(word)).collect::<Vec<&str>>().join(" ");
        let mut root = part("div", if shot { "ot-cb".into() } else { look.finish(base) })
            .put("id", self.live.map(|_| self.id.clone()).or_else(|| look.id.clone()).filter(|_| !shot))
            .set("data-size", look.size.name())
            .set("data-skin", skin)
            .set("data-head", p.head())
            .put("data-round", look.radius.map(|radius| radius.name().into()))
            .put("data-paint", Some(p.paint()).filter(|name| !name.is_empty()).map(Into::into))
            .put("data-hue", look.color.map(|color| hue(color).into()))
            .put("data-fx", (!glows.is_empty()).then_some(glows))
            .when(self.wraps(), "data-wrap", "")
            .when(self.has("print"), "data-print", "")
            .when(p.busy() || p.waits(), "aria-busy", "true");
        root = root.all(self.top(files, at, extra.actions.take()));
        let file = files.get(at).cloned().unwrap_or_default();
        root = if let Some(steps) = p.steps.as_ref().filter(|steps| !steps.0.is_empty()) {
            root.all(morph::stage(self, &steps.0, files, at))
        } else if let Some(pair) = &p.beside {
            let panes = pair.0.iter().map(|file| {
                let file = p.worn(file.clone());
                part("div", "ot-cb-pane").add(part("p", "ot-cb-side").add(stamp(file.known())).say(file.name.clone())).add(self.scroller(&file, None))
            });
            root.add(part("div", "ot-cb-panes").all(panes))
        } else {
            let mut main = part("div", "ot-cb-main").all(self.find()).add(self.body(&file));
            if p.head() == "none" {
                main = main.all(self.copy());
            }
            let main = if self.has("tree") && files.len() > 1 { part("div", "ot-cb-shelf").add(self.tree(files, at)).add(main) } else { main };
            let main = if p.head() == "editor" && files.len() < 2 { part("div", "ot-cb-work").add(rail()).add(main) } else { main };
            let main = if files.len() > 1 { main.set("role", "tabpanel").set("id", format!("{}-panel", self.id)).set("aria-labelledby", format!("{}-tab-{at}", self.id)) } else { main };
            root.add(main).all(self.calls())
        };
        root = root.all(self.output()).all(self.foot(&file));
        root = root.all(extra.kids.drain(..).map(Kid::Own));
        if let Some(live) = self.live {
            root = root.add(part("span", "sr-only").key("said").set("role", "status").say(live.said));
        }
        let caption = p.caption.as_ref().map(|text| part("p", "ot-cb-cap").say(text.clone()));
        if shot {
            return part("div", look.finish(&cx(&["ot-cb-shot", "w-full min-w-0 max-w-full"]))).put("id", self.live.map(|_| self.id.clone()).or_else(|| look.id.clone())).set("data-hue", hue(look.color.unwrap_or_default())).add(root).all(caption);
        }
        match caption {
            Some(caption) => part("div", "ot-cb-fig w-full min-w-0 max-w-full").add(root).add(caption),
            None => root,
        }
    }

    pub fn copy<N>(&self) -> Option<Part<N>> {
        self.copied.map(|copied| {
            let picked = self.live.map_or(0, |live| live.mood.picks.len());
            let made = copier("ot-cb-tool ot-cb-copy group/copy", copied);
            if picked == 0 {
                return made;
            }
            let name = if picked == 1 { "Copy 1 line".to_string() } else { format!("Copy {picked} lines") };
            let mut made = made;
            for (attr, value) in &mut made.attrs {
                if matches!(*attr, "aria-label" | "title") && !copied {
                    *value = name.clone();
                }
            }
            made.set("data-many", picked.to_string()).add(span("ot-cb-many", picked.to_string()).set("aria-hidden", "true"))
        })
    }

    fn top<N>(&self, files: &[CodeFile], at: usize, actions: Option<N>) -> Option<Part<N>> {
        let p = self.p;
        let head = p.head();
        if head == "none" && (files.len() < 2 || p.steps.is_some()) {
            return None;
        }
        let file = files.get(at)?;
        let title = p.title.clone().or_else(|| p.lang.clone()).unwrap_or_default();
        let mut bar = part("div", crate::tw("ot-cb-head", p.head_class.as_deref()));
        if matches!(head, "mac" | "terminal" | "browser") {
            bar = bar.add(part("span", "ot-cb-dots").set("aria-hidden", "true").add(part("i", "")).add(part("i", "")).add(part("i", "")));
        }
        let icon = || p.icon.clone().map(|icon: Visual| part("span", "ot-cb-i").set("aria-hidden", "true").add(Kid::from(icon)));
        let tabs = files.len() > 1 && p.steps.is_none();
        if tabs && !self.has("tree") {
            bar = bar.add(self.tabs(files, at));
        } else if head == "browser" {
            bar = bar.add(part("span", "ot-cb-url").add(sign("", icons::lock())).add(span("", title)));
        } else {
            let own = icon().or_else(|| (matches!(head, "tab" | "editor" | "windows")).then(|| stamp(file.known())));
            let name = if tabs { file.name.clone() } else { title };
            bar = bar.add(part("span", "ot-cb-title").all(own).add(span("ot-cb-name", name)));
        }
        if let (Some(before), true) = (&file.before, p.beside.is_none()) {
            let rows = diff::rows(&before.split('\n').collect::<Vec<_>>(), &file.code.split('\n').collect::<Vec<_>>());
            let count = |side: Side| rows.iter().filter(|row| row.0 == side).count();
            let (more, less) = (count(Side::In), count(Side::Out));
            bar = bar.add(part("span", "ot-cb-sum").set("role", "img").set("aria-label", format!("{more} added, {less} removed")).add(span("ot-cb-plus", format!("+{more}"))).add(span("ot-cb-less", format!("\u{2212}{less}"))));
        }
        let badge = p.badge.clone().or_else(|| p.lang.clone().filter(|_| p.title.is_some() && !tabs && p.steps.is_none()));
        let mut side = part("span", "ot-cb-tools").all(badge.map(|badge| span("ot-cb-badge", badge)));
        if let Some(actions) = actions {
            side = side.add(Kid::Own(actions));
        }
        side = side.all(self.tools());
        if p.onrun.is_some() {
            let busy = p.busy();
            let words = p.run.clone().unwrap_or_else(|| "Run".into());
            side = side.add(button("ot-cb-run", act(Deed::Run)).when(busy, "aria-disabled", "true").add(if busy { sign("ot-cb-spin", icons::loader_circle()) } else { sign("", icons::play()) }).say(if busy { "Running".into() } else { words }));
        }
        if head != "none" {
            side = side.all(self.copy());
        }
        if head == "windows" {
            let draw = "<svg viewBox=\"0 0 60 12\" fill=\"none\" stroke=\"currentColor\" aria-hidden=\"true\"><path d=\"M2 6h8M25 2h8v8h-8zM49 2l8 8M57 2l-8 8\"/></svg>";
            side = side.add(part("span", "ot-cb-win").set("aria-hidden", "true").add(Kid::Draw(draw.into())));
        }
        Some(bar.add(side))
    }

    fn tools<N>(&self) -> Vec<Part<N>> {
        let (Some(live), Some(tools)) = (self.live, &self.p.tools) else { return Vec::new() };
        let toggle = |icon: icons::Icon, name: &str, on: bool, deed: Deed| tool(icon, name, deed).set("aria-pressed", on.to_string());
        let mut out = Vec::new();
        for name in tools.iter().flat_map(|name| name.split([' ', ','])).filter(|name| !name.is_empty()) {
            out.push(match name {
                "wrap" if !self.edits() => toggle(icons::text_wrap(), "Wrap long lines", self.wraps(), Deed::Wrap),
                "numbers" => toggle(icons::list_ordered(), "Line numbers", self.numbered(), Deed::Numbers),
                "find" => toggle(icons::search(), "Find in code", live.mood.find.is_some(), Deed::Find).set("id", format!("{}-find", self.id)),
                "theme" => tool(icons::palette(), &format!("Theme: {}", live.kit.skin(live.mood).unwrap_or("first")), Deed::Theme),
                "download" => tool(icons::download(), "Download file", Deed::Download),
                "full" => tool(icons::maximize(), "Full screen", Deed::Full),
                _ => continue,
            });
        }
        out
    }

    fn tabs<N>(&self, files: &[CodeFile], at: usize) -> Part<N> {
        let marks = files.iter().any(|file| file.known().is_some());
        let tabs = files.iter().enumerate().map(|(now, file)| {
            let name = file.name.rsplit('/').next().unwrap_or_default().to_string();
            button("ot-cb-tab", act(Deed::Pick(file.name.clone())))
                .key(file.name.clone())
                .set("id", format!("{}-tab-{now}", self.id))
                .set("role", "tab")
                .set("aria-selected", (now == at).to_string())
                .set("tabindex", if now == at { "0" } else { "-1" })
                .when(now == at, "aria-controls", &format!("{}-panel", self.id))
                .on("keydown", act(Deed::TabKey(now)))
                .all(marks.then(|| stamp(file.known())))
                .add(span("", name))
        });
        part("div", "ot-cb-tabs").set("role", "tablist").set("aria-label", self.p.label.clone().unwrap_or_else(|| "Files".into())).all(tabs).add(part("i", "ot-cb-slide").set("aria-hidden", "true"))
    }

    fn tree<N>(&self, files: &[CodeFile], at: usize) -> Part<N> {
        let mut list = part("div", "ot-cb-tree").set("role", "tablist").set("aria-orientation", "vertical").set("aria-label", self.p.label.clone().unwrap_or_else(|| "Files".into()));
        let mut last: Vec<&str> = Vec::new();
        for (now, file) in files.iter().enumerate() {
            let mut path: Vec<&str> = file.name.split('/').collect();
            let name = path.pop().unwrap_or_default();
            let same = path.iter().zip(&last).take_while(|(a, b)| a == b).count();
            for (deep, folder) in path.iter().enumerate().skip(same) {
                list = list.add(part("span", "ot-cb-dir").set("data-d", deep.min(6).to_string()).set("role", "presentation").add(sign("", icons::folder())).say(*folder));
            }
            list = list.add(
                button("ot-cb-leaf", act(Deed::Pick(file.name.clone())))
                    .set("id", format!("{}-tab-{now}", self.id))
                    .set("role", "tab")
                    .set("data-d", path.len().min(6).to_string())
                    .set("aria-selected", (now == at).to_string())
                    .set("tabindex", if now == at { "0" } else { "-1" })
                    .on("keydown", act(Deed::TabKey(now)))
                    .add(stamp(file.known()))
                    .add(span("", name)),
            );
            last = path;
        }
        list
    }

    fn find<N>(&self) -> Option<Part<N>> {
        let live = self.live?;
        let words = live.mood.find.as_ref()?;
        let (now, all) = live.kit.found(live.mood, live.value);
        let tally = if words.is_empty() { String::new() } else if all == 0 { "Nothing found".into() } else { format!("{} of {all}", now + 1) };
        let input = part("input", "ot-cb-seek")
            .set("id", format!("{}-seek", self.id))
            .set("type", "text")
            .set("value", words.clone())
            .set("placeholder", "Find")
            .set("aria-label", "Find in code")
            .set("autocomplete", "off")
            .set("spellcheck", "false")
            .set("form", "")
            .on("input", act(Deed::Seek))
            .on("keydown", act(Deed::SeekKey));
        Some(
            part("div", "ot-cb-find")
                .key("find")
                .set("role", "search")
                .add(sign("", icons::search()))
                .add(input)
                .add(span("ot-cb-tally", tally).set("role", "status"))
                .add(tool(icons::chevron_up(), "Previous match", Deed::Next(true)))
                .add(tool(icons::chevron_down(), "Next match", Deed::Next(false)))
                .add(tool(icons::x(), "Close find", Deed::Find)),
        )
    }

    fn crumbs<N>(&self, file: &CodeFile) -> Option<Part<N>> {
        let path = self.p.path.clone().or_else(|| (self.p.head() == "editor").then(|| file.name.clone())).filter(|path| !path.is_empty())?;
        let parts: Vec<String> = path.split(['/', '>']).map(|part| part.trim().to_string()).filter(|part| !part.is_empty()).collect();
        let mut list = part("p", "ot-cb-path");
        for (at, name) in parts.into_iter().enumerate() {
            if at > 0 {
                list = list.add(sign("", icons::chevron_right()));
            }
            list = list.add(span("", name));
        }
        Some(list)
    }

    fn body<N>(&self, file: &CodeFile) -> Part<N> {
        let p = self.p;
        let mut body = part("div", "ot-cb-body").all(self.crumbs(file));
        if p.waits() {
            let bones = [62, 84, 45, 71, 30, 56].map(|wide| part("span", "ot-cb-bone").set("data-b", wide.to_string()));
            return body.add(part("div", "ot-cb-bones").set("role", "status").add(span("sr-only", "Loading code")).all(bones));
        }
        if let (Some(before), true) = (&file.before, self.has("split")) {
            let old = CodeFile { code: before.clone(), before: None, tones: Vec::new(), ..file.clone() };
            return body.add(part("div", "ot-cb-panes").set("data-split", "").add(part("div", "ot-cb-pane").add(self.scroller(&old, Some((file, false))))).add(part("div", "ot-cb-pane").add(self.scroller(file, Some((&old, true))))));
        }
        body = body.add(self.scroller(file, None));
        if self.has("margin") {
            body = body.set("data-margin", "").all(self.margin(file));
        }
        let count = file.code.split('\n').count();
        if let Some(max) = p.max.map(|max| max.get().max(1.0) as usize).filter(|max| count > *max && !self.has("scroll") && !self.has("live")) {
            let input = part("input", "ot-cb-box").set("type", "checkbox").set("aria-label", format!("Show all {count} lines"));
            body = body.set("data-max", max.to_string()).add(part("label", "ot-cb-all").add(input).add(span("", format!("Show all {count} lines")).set("aria-hidden", "true")).add(span("", "Show less").set("aria-hidden", "true")).add(sign("", icons::chevron_down())));
        }
        body
    }

    fn margin<N>(&self, file: &CodeFile) -> Option<Part<N>> {
        let notes = self.p.note.as_ref()?;
        let mut free = 0;
        let list = notes.0.iter().filter_map(|(line, text, tone)| {
            let at = line.parse::<usize>().ok()?.saturating_sub(file.start).max(free);
            free = at + 1 + text.chars().count() / 24 + 1;
            Some(part("p", "ot-cb-aside").set("data-y", at.to_string()).put("data-t", tone_of(tone)).add(span("ot-cb-ref", format!("Line {line}"))).say(text.clone()))
        });
        Some(part("div", "ot-cb-margin").all(list))
    }

    fn scroller<N>(&self, file: &CodeFile, other: Option<(&CodeFile, bool)>) -> Part<N> {
        let p = self.p;
        let lines = ink::read(&file.code, file.read());
        let texts: Vec<&str> = file.code.split('\n').collect();
        let olds = file.before.as_ref().filter(|_| other.is_none()).map(|before| (before.split('\n').collect::<Vec<&str>>(), ink::read(before, file.read())));
        let empty = file.code.is_empty() && file.before.is_none() && !self.edits();
        let rows = match (&olds, other) {
            (Some((old, inks)), _) => self.mixed(file, &texts, &lines, old, inks),
            (None, Some((other, new))) => self.half(file, &texts, &lines, &other.code.split('\n').collect::<Vec<_>>(), new),
            _ if empty => Vec::new(),
            _ => texts.iter().zip(&lines).enumerate().map(|(at, (text, pieces))| self.row(file, at, text, pieces, Vec::new())).collect(),
        };
        let first = !matches!(other, Some((_, false)));
        let code = self.code(file, rows, first, olds.is_some());
        let wide = file.name.rsplit('/').next().filter(|name| !name.is_empty()).map_or_else(|| "Code".to_string(), |name| format!("Code, {name}"));
        let mut pre = part("pre", crate::tw("ot-cb-pre", p.code_class.as_deref())).set("tabindex", "0").set("role", "group").set("aria-label", p.label.clone().filter(|_| p.files.is_none()).unwrap_or(wide)).add(code);
        if let Some(max) = p.max.filter(|_| self.has("scroll") || self.has("live")) {
            pre = pre.set("data-tall", (max.get().max(1.0) as usize).to_string()).when(self.has("live"), "data-live", "");
        }
        match self.live.filter(|live| live.kit.edits()) {
            Some(live) => {
                let attrs = std::mem::take(&mut pre.attrs);
                let mut held = part("div", "");
                held.attrs = attrs.into_iter().filter(|(name, _)| !matches!(*name, "tabindex" | "role" | "aria-label")).collect();
                pre.attrs = vec![("class", "ot-cb-under".into()), ("aria-hidden", "true".into())];
                held.set("data-edit", "").add(part("div", "ot-cb-desk").add(pre).add(live.kit.field(live)))
            }
            None => pre,
        }
    }

    fn row<'a>(&self, file: &CodeFile, at: usize, text: &'a str, pieces: &[(Ink, &'a str)], mut cuts: Vec<(usize, usize, Hit)>) -> Row<'a> {
        let no = at + file.start;
        if let Some(live) = self.live.filter(|live| live.mood.find.is_some()) {
            cuts.extend(live.kit.hits(live, text, at).into_iter().map(|((from, to), now)| (from, to, Hit::Found(now))));
        }
        for word in self.p.words.iter().flat_map(|words| words.iter()) {
            let (line, word) = match word.split_once(':') {
                Some((line, rest)) if line.parse::<usize>().is_ok() => (line.parse::<usize>().ok(), rest),
                _ => (None, word.as_str()),
            };
            if line.map_or(true, |line| line == no) && !word.is_empty() {
                cuts.extend(text.match_indices(word).map(|(from, _)| (from, from + word.len(), Hit::Word)));
            }
        }
        for (tip, (word, ..)) in self.p.tips.iter().flat_map(|tips| tips.0.iter().enumerate()) {
            cuts.extend(text.match_indices(word.as_str()).take(1).filter(|_| !self.edits() && self.first(file, at, word)).map(|(from, _)| (from, from + word.len(), Hit::Tip(tip))));
        }
        let mut tone = file.tone_at(no);
        if file.read() == "diff" && tone.is_none() {
            tone = match pieces.first() {
                Some((Ink::Good, _)) => Some("add"),
                Some((Ink::Bad, _)) => Some("remove"),
                Some((Ink::Flag, _)) => Some("hunk"),
                _ => None,
            };
        }
        let dim = !file.focus.0.is_empty() && !file.focus.has(no);
        Row { no, old: 0, tone, dim, blank: false, text, bits: cut(pieces, cuts) }
    }

    fn first(&self, file: &CodeFile, at: usize, word: &str) -> bool {
        file.code.split('\n').position(|line| line.contains(word)) == Some(at)
    }

    fn mixed<'a>(&self, file: &CodeFile, new: &[&'a str], news: &[Vec<(Ink, &'a str)>], old: &[&'a str], olds: &[Vec<(Ink, &'a str)>]) -> Vec<Row<'a>> {
        let rows = diff::rows(old, new);
        let marks = pairing(&rows, old, new);
        let mut out = Vec::with_capacity(rows.len());
        for (at, (side, a, b)) in rows.iter().enumerate() {
            let cuts = marks.get(&at).into_iter().flatten();
            out.push(match side {
                Side::Out => Row { no: 0, old: a + file.start, tone: Some("remove"), ..self.row(&CodeFile { start: file.start, ..CodeFile::default() }, *a, old[*a], &olds[*a], cuts.map(|(from, to)| (*from, *to, Hit::Out)).collect()) },
                Side::In => Row { tone: Some("add"), ..self.row(file, *b, new[*b], &news[*b], cuts.map(|(from, to)| (*from, *to, Hit::In)).collect()) },
                Side::Same => Row { old: a + file.start, ..self.row(file, *b, new[*b], &news[*b], Vec::new()) },
            });
        }
        out
    }

    fn half<'a>(&self, file: &CodeFile, own: &[&'a str], inks: &[Vec<(Ink, &'a str)>], other: &[&str], new: bool) -> Vec<Row<'a>> {
        let rows = if new { diff::rows(other, own) } else { diff::rows(own, other) };
        let marks = if new { pairing(&rows, other, own) } else { pairing(&rows, own, other) };
        let mut out = Vec::new();
        let mut at = 0;
        while at < rows.len() {
            if rows[at].0 == Side::Same {
                let line = if new { rows[at].2 } else { rows[at].1 };
                out.push(self.row(file, line, own[line], &inks[line], Vec::new()));
                at += 1;
                continue;
            }
            let to = rows[at..].iter().position(|row| row.0 == Side::Same).map_or(rows.len(), |size| at + size);
            let of = |side: Side| (at..to).filter(|now| rows[*now].0 == side).collect::<Vec<usize>>();
            let (outs, ins) = (of(Side::Out), of(Side::In));
            let (mine, hit, tone) = if new { (&ins, Hit::In, "add") } else { (&outs, Hit::Out, "remove") };
            for now in 0..outs.len().max(ins.len()) {
                out.push(match mine.get(now) {
                    Some(row) => {
                        let line = if new { rows[*row].2 } else { rows[*row].1 };
                        let cuts = marks.get(row).into_iter().flatten().map(|(from, to)| (*from, *to, hit)).collect();
                        Row { tone: Some(tone), ..self.row(file, line, own[line], &inks[line], cuts) }
                    }
                    None => Row { blank: true, ..Row::default() },
                });
            }
            at = to;
        }
        out
    }

    fn regions(&self, file: &CodeFile, rows: &[Row], double: bool) -> Vec<Region> {
        let mut out: Vec<Region> = Vec::new();
        if self.edits() {
            return out;
        }
        let place = |line: usize| rows.iter().position(|row| row.no == line);
        if file.before.is_some() || double {
            let context = self.p.context.map_or(if rows.len() > 40 { 3 } else { usize::MAX / 4 }, |size| size.get().max(0.0) as usize);
            let mut at = 0;
            while at < rows.len() {
                let end = rows[at..].iter().position(|row| row.tone.is_some() || row.blank).map_or(rows.len(), |size| at + size);
                if end > at {
                    let (from, to) = (if at == 0 { 0 } else { at + context }, if end == rows.len() { end } else { end.saturating_sub(context) });
                    if to > from + 1 && context < usize::MAX / 4 {
                        out.push((from, to - 1, Wrap::Gap(out.len() + 1)));
                    }
                }
                at = end + 1;
            }
            return out;
        }
        for (from, to) in self.p.fold.iter().flat_map(|fold| &fold.0) {
            if let (Some(from), Some(to)) = (place(*from), place(*to).or_else(|| rows.len().checked_sub(1))) {
                if to > from {
                    out.push((from, to, Wrap::Fold(false)));
                }
            }
        }
        if self.has("folds") || self.has("sticky") {
            let wide = indents(rows);
            let mut open: Vec<usize> = Vec::new();
            for at in 0..rows.len() {
                while open.last().is_some_and(|start| wide[*start] >= wide[at] && !rows[at].text.trim().is_empty()) {
                    let start = open.pop().unwrap_or(0);
                    let last = (start..at).rev().find(|line| !rows[*line].text.trim().is_empty()).unwrap_or(start);
                    self.scope(&mut out, start, last, open.len());
                }
                if wide.get(at + 1).is_some_and(|next| *next > wide[at]) && !rows[at].text.trim().is_empty() {
                    open.push(at);
                }
            }
            while let Some(start) = open.pop() {
                self.scope(&mut out, start, rows.len() - 1, open.len());
            }
        }
        out.sort_by_key(|(from, to, _)| (*from, usize::MAX - to));
        out
    }

    fn scope(&self, out: &mut Vec<Region>, from: usize, to: usize, deep: usize) {
        if self.has("sticky") {
            if deep < 3 && to > from + 3 {
                out.push((from, to, Wrap::Scope(deep)));
            }
        } else if to > from && !out.iter().any(|(start, end, _)| *start <= to && *end >= from && !(*start >= from && *end <= to)) {
            out.push((from, to, Wrap::Fold(true)));
        }
    }

    fn code<N>(&self, file: &CodeFile, rows: Vec<Row>, first: bool, double: bool) -> Part<N> {
        let p = self.p;
        let own = first && p.beside.is_none() && !self.edits();
        let numbered = self.numbered() || double || !first || (own && self.has("split") && file.before.is_some());
        let signs = double || rows.iter().any(|row| matches!(row.tone, Some("add" | "remove"))) && file.read() != "diff";
        let plain = !numbered && !signs && !self.wraps() && !self.edits()
            && ["guides", "folds", "sticky", "live", "type", "margin"].into_iter().all(|word| !self.has(word))
            && [&p.note, &p.call].into_iter().all(Option::is_none)
            && p.fold.is_none()
            && self.live.map_or(true, |live| live.mood.find.is_none())
            && rows.iter().all(|row| row.tone.is_none() && !row.dim && !row.blank);
        let mut code = part("code", "ot-cb-code");
        if plain {
            let last = rows.len();
            code = code.all(rows.into_iter().enumerate().flat_map(|(at, row)| self.bits(row.text, row.bits, at + 1 < last)));
        } else {
            let most = rows.iter().map(|row| row.no.max(row.old)).max().unwrap_or(1);
            let digits = most.to_string().len().clamp(2, 6);
            let room = Room { digits, numbered, double, own };
            let speed = self.has("type").then(|| (1000.0 / p.speed.map_or(28.0, |speed| speed.get().clamp(4.0, 400.0))).round() as usize);
            let mut wait = 0;
            code = code
                .put("data-w", numbered.then(|| (if double { digits * 2 + 1 } else { digits }).to_string()))
                .put("data-speed", speed.map(|speed| speed.to_string()))
                .when(signs, "data-sign", "")
                .when(rows.iter().any(|row| row.dim), "data-focus", "");
            if self.has("guides") {
                let wide = indents(&rows);
                let unit = wide.iter().copied().filter(|wide| *wide > 1).min().unwrap_or(4).clamp(2, 8);
                code = code.set("data-guide", unit.to_string());
            }
            let regions = self.regions(file, &rows, double || self.has("split") && (file.before.is_some() || !first));
            let wide = (self.has("guides") || self.wraps()).then(|| if self.has("guides") { indents(&rows) } else { rows.iter().map(|row| indent(row.text)).collect() });
            let last = rows.len();
            let mut lines: Vec<Option<Vec<Part<N>>>> = Vec::with_capacity(last);
            for (at, row) in rows.into_iter().enumerate() {
                let head = regions.iter().find(|(from, _, wrap)| *from == at && matches!(wrap, Wrap::Fold(_))).copied();
                let long = row.text.chars().count();
                let mut made = self.line(file, row, wide.as_ref().map(|wide| wide[at]), head, &room, at + 1 == last);
                if let (Some(speed), Some(line)) = (speed, made.first_mut()) {
                    line.attrs.push(("data-len", long.to_string()));
                    line.attrs.push(("data-wait", wait.to_string()));
                    wait += long * speed + 90;
                }
                lines.push(Some(made));
            }
            let mut at = 0;
            let kids = nest(&mut lines, &regions, &mut 0, &mut at, last, first);
            code = code.all(kids);
        }
        if let Some(ruler) = p.ruler {
            code = code.add(part("i", "ot-cb-rule").set("aria-hidden", "true").set("data-r", (ruler.get().clamp(1.0, 400.0) as usize).to_string()));
        }
        code
    }

    fn bits<N>(&self, text: &str, bits: Vec<Bit>, more: bool) -> Vec<Kid<N>> {
        let mut out: Vec<Kid<N>> = Vec::with_capacity(bits.len() + 1);
        let mut bits = bits;
        if self.has("space") {
            let start = lead(text);
            let stop = text.trim_end().len().max(start);
            let mut at = 0;
            let mut fresh = Vec::with_capacity(bits.len() + 1);
            for (ink, piece, hit) in bits {
                let from = at;
                at += piece.len();
                let mut done = 0;
                for (edge, class) in [(start, "ot-cb-ws"), (stop, ""), (text.len(), "ot-cb-ws")] {
                    let to = edge.clamp(from + done, at) - from;
                    if to > done {
                        fresh.push((ink, &piece[done..to], hit, class));
                        done = to;
                    }
                }
            }
            for (ink, piece, hit, class) in fresh {
                if class.is_empty() {
                    self.marked(&mut out, &[(ink, piece, hit)]);
                } else {
                    out.push(Kid::Part(span(class, piece).when(piece.starts_with('\t'), "data-tab", "")));
                }
            }
            bits = Vec::new();
        }
        let mut at = 0;
        while at < bits.len() {
            let size = if bits[at].2.is_some() { bits[at..].iter().take_while(|bit| bit.2 == bits[at].2).count() } else { 1 };
            self.marked(&mut out, &bits[at..at + size]);
            at += size;
        }
        if more {
            end(&mut out);
        }
        out
    }

    fn marked<N>(&self, out: &mut Vec<Kid<N>>, bits: &[Bit]) {
        let mut inner: Vec<Kid<N>> = Vec::with_capacity(bits.len());
        let lone = bits.len() == 1;
        let ink = bits.first().filter(|_| lone).map_or(Ink::Plain, |bit| bit.0);
        for (own, piece, _) in bits {
            inner.push(if lone || *own == Ink::Plain { Kid::Text((*piece).into()) } else { Kid::Part(span(own.class(), *piece)) });
        }
        let hit = bits.first().and_then(|bit| bit.2);
        let class = match hit {
            None if ink == Ink::Plain => return out.append(&mut inner),
            None => "",
            Some(Hit::Word) => "ot-cb-word",
            Some(Hit::In) => "ot-cb-ins",
            Some(Hit::Out) => "ot-cb-del",
            Some(Hit::Found(_)) => "ot-cb-hit",
            Some(Hit::Tip(at)) => {
                let id = format!("{}-tip-{at}", self.id);
                out.push(Kid::Part(part("button", cx(&["ot-cb-tip", ink.class()])).set("type", "button").set("popovertarget", id.clone()).set("aria-describedby", id).all(inner)));
                return;
            }
        };
        let mut made = part("span", cx(&[ink.class(), class])).all(inner);
        if hit == Some(Hit::Found(true)) {
            made = made.set("data-now", "").set("id", format!("{}-hit", self.id)).set("tabindex", "-1");
        }
        out.push(Kid::Part(made));
    }

    fn line<N>(&self, file: &CodeFile, row: Row, wide: Option<usize>, head: Option<Region>, room: &Room, last: bool) -> Vec<Part<N>> {
        let p = self.p;
        let Room { digits, numbered, double, own } = *room;
        let live = self.live;
        let mut line = part("span", "ot-cb-l").put("data-k", row.tone.map(Into::into)).when(row.dim, "data-dim", "").when(row.blank, "data-blank", "");
        if let Some(wide) = wide {
            line = line.set("data-i", wide.min(40).to_string());
        }
        if self.has("live") || self.edits() {
            line = line.key(format!("l{}", row.no));
        }
        let picks = live.filter(|_| self.has("pick") && !self.edits());
        if numbered && row.no > 0 && own && self.has("links") {
            line = line.add(part("a", "ot-cb-n").set("id", format!("{}-L{}", self.id, row.no)).set("href", format!("#{}-L{}", self.id, row.no)).set("aria-label", format!("Line {}", row.no)).set("data-n", row.no.to_string()));
        } else if let (Some(live), true) = (picks, numbered) {
            let on = live.mood.picks.contains(&row.no);
            line = line.when(on, "data-picked", "").add(button("ot-cb-n", act(Deed::Line(row.no))).set("aria-label", format!("Line {}", row.no)).set("aria-pressed", on.to_string()).set("data-n", row.no.to_string()));
        } else if numbered && double {
            let number = |line: usize| if line > 0 { line.to_string() } else { String::new() };
            line = line.set("data-n", format!("{:>digits$} {:>digits$}", number(row.old), number(row.no)));
        } else if numbered && row.no > 0 {
            line = line.set("data-n", row.no.to_string());
        }
        if let Some((_, to, Wrap::Fold(open))) = head {
            let name = format!("Show lines {} to {}", row.no + 1, to + file.start);
            line = line.add(part("label", "ot-cb-tog").add(part("input", "ot-cb-box").set("type", "checkbox").set("aria-label", name).when(open, "checked", "")).add(sign("", icons::chevron_right())));
        }
        let calls = p.call.iter().flat_map(|call| call.0.iter().enumerate()).filter(|(_, (at, ..))| own && row.no > 0 && at.parse::<usize>().ok() == Some(row.no));
        let mut kids = self.bits(row.text, row.bits, false);
        if matches!(head, Some((_, _, Wrap::Fold(_)))) {
            kids.push(Kid::Part(span("ot-cb-etc", "\u{22ef}").set("aria-hidden", "true")));
        }
        if self.has("live") && last {
            kids.push(Kid::Part(part("i", "ot-cb-caret").set("aria-hidden", "true")));
        }
        kids.extend(calls.map(|(at, _)| Kid::Part(span("ot-cb-num", (at + 1).to_string()).set("data-c", (at + 1).to_string()).set("aria-hidden", "true"))));
        let notes: Vec<_> = p.note.iter().flat_map(|note| note.0.iter()).filter(|(at, ..)| own && row.no > 0 && !self.has("margin") && at.parse::<usize>().ok() == Some(row.no)).collect();
        if self.has("pop") {
            for (_, text, tone) in &notes {
                let id = format!("{}-note-{}", self.id, row.no);
                kids.push(Kid::Part(part("button", "ot-cb-spot").set("type", "button").set("popovertarget", id.clone()).set("aria-label", format!("Note on line {}", row.no)).put("data-t", tone_of(tone)).add(sign("", icons::message_square()))));
                kids.push(Kid::Part(part("span", "ot-cb-pop").set("id", id).set("popover", "auto").set("role", "note").say(text.clone())));
            }
        }
        for (at, (_, text, _)) in p.tips.iter().flat_map(|tips| tips.0.iter().enumerate()) {
            if kids.iter().any(|kid| matches!(kid, Kid::Part(made) if made.attrs.iter().any(|(name, value)| *name == "popovertarget" && *value == format!("{}-tip-{at}", self.id)))) {
                kids.push(Kid::Part(part("span", "ot-cb-pop").set("id", format!("{}-tip-{at}", self.id)).set("popover", "auto").set("role", "note").say(text.clone())));
            }
        }
        if !last || !notes.is_empty() {
            end(&mut kids);
        }
        let mut out = vec![line.all(kids)];
        if !self.has("pop") {
            out.extend(notes.into_iter().map(|(_, text, tone)| {
                let icon = match tone.as_str() {
                    "warn" => icons::triangle_exclamation_point(),
                    "error" => icons::circle_x(),
                    "good" => icons::check(),
                    _ => icons::info(),
                };
                part("span", "ot-cb-note").put("data-t", tone_of(tone)).add(sign("", icon)).add(span("", text.clone()))
            }));
        }
        out
    }

    fn calls<N>(&self) -> Option<Part<N>> {
        let CodeNotes(list) = self.p.call.as_ref()?;
        let items = list.iter().enumerate().map(|(at, (line, text, _))| part("li", "ot-cb-call").set("data-c", (at + 1).to_string()).add(span("ot-cb-num", (at + 1).to_string()).set("aria-hidden", "true")).add(part("span", "").add(span("sr-only", format!("Line {line}: "))).say(text.clone())));
        Some(part("ol", "ot-cb-calls").all(items))
    }

    fn output<N>(&self) -> Option<Part<N>> {
        let p = self.p;
        let busy = p.busy();
        if p.output.is_none() && !(busy && p.onrun.is_some()) {
            return None;
        }
        let exit = p.exit.map(|exit| exit.get() as i64);
        let bad = exit.is_some_and(|exit| exit != 0);
        let mut head = part("p", "ot-cb-outhead").add(sign("", icons::terminal())).add(span("", "Output"));
        if let (Some(exit), false) = (exit, busy) {
            head = head.add(part("span", "ot-cb-exit").when(bad, "data-bad", "").add(sign("", if bad { icons::x() } else { icons::check() })).say(if bad { format!("Exit {exit}") } else { "Done".into() }));
        }
        if let Some(took) = p.took.clone().filter(|_| !busy) {
            head = head.add(span("ot-cb-took", took));
        }
        let mut out = part("div", "ot-cb-out").set("role", "status").when(bad, "data-bad", "").add(head);
        if busy {
            out = out.add(part("span", "ot-cb-wait").add(part("i", "")).add(part("i", "")).add(part("i", "")).add(span("sr-only", "Running")));
        } else if let Some(text) = p.output.as_ref().filter(|text| !text.is_empty()) {
            out = out.add(part("pre", "ot-cb-text").set("tabindex", "0").all(colored(text)));
        }
        Some(out)
    }

    fn foot<N>(&self, file: &CodeFile) -> Option<Part<N>> {
        let p = self.p;
        let given: Vec<String> = match &p.foot {
            Some(foot) => foot.0.clone(),
            None if p.head() == "editor" => {
                let lines = file.code.split('\n').count();
                vec![format!("{lines} {}", if lines == 1 { "line" } else { "lines" }), "UTF-8".into(), file.known().map_or("Plain text", |lang| lang.label).into()]
            }
            None => return None,
        };
        Some(part("div", "ot-cb-foot").all(given.into_iter().map(|text| span("", text))))
    }
}

fn tone_of(tone: &str) -> Option<String> {
    (!tone.is_empty()).then(|| tone.to_string())
}

fn pairing(rows: &[diff::Row], old: &[&str], new: &[&str]) -> std::collections::HashMap<usize, Vec<Span>> {
    let mut out = std::collections::HashMap::new();
    let mut at = 0;
    while at < rows.len() {
        let end = rows[at..].iter().position(|row| row.0 == Side::Same).map_or(rows.len(), |size| at + size);
        let of = |side: Side| (at..end).filter(|now| rows[*now].0 == side).collect::<Vec<usize>>();
        for (a, b) in of(Side::Out).into_iter().zip(of(Side::In)) {
            if let Some((outs, ins)) = diff::changed(old[rows[a].1], new[rows[b].2]) {
                out.insert(a, outs);
                out.insert(b, ins);
            }
        }
        at = end + 1;
    }
    out
}

fn nest<N>(lines: &mut [Option<Vec<Part<N>>>], regions: &[Region], next: &mut usize, at: &mut usize, end: usize, first: bool) -> Vec<Part<N>> {
    let mut out = Vec::new();
    while *at < end {
        let Some((_, to, wrap)) = regions.get(*next).copied().filter(|(from, ..)| *from == *at) else {
            while regions.get(*next).is_some_and(|(from, ..)| *from < *at) {
                *next += 1;
            }
            if regions.get(*next).is_some_and(|(from, ..)| *from == *at) {
                continue;
            }
            out.extend(lines[*at].take().unwrap_or_default());
            *at += 1;
            continue;
        };
        *next += 1;
        let to = (to + 1).min(end);
        match wrap {
            Wrap::Gap(name) => {
                let size = to - *at;
                let words = format!("{size} unchanged lines");
                let mut label = part(if first { "label" } else { "span" }, "ot-cb-gap").set("data-gap", name.to_string());
                if first {
                    label = label.add(part("input", "ot-cb-box").set("type", "checkbox").set("aria-label", format!("Show {words}")));
                }
                out.push(label.add(sign("", icons::chevrons_up_down())).add(span("", words).set("aria-hidden", "true")));
                let inner = nest(lines, regions, next, at, to, first);
                out.push(part("span", "ot-cb-hid").set("data-hid", name.to_string()).all(inner));
            }
            Wrap::Fold(_) | Wrap::Scope(_) => {
                let mut head = lines[*at].take().unwrap_or_default();
                *at += 1;
                let inner = nest(lines, regions, next, at, to, first);
                match wrap {
                    Wrap::Scope(deep) => {
                        if let Some(line) = head.first_mut() {
                            line.attrs.push(("data-top", deep.to_string()));
                        }
                        out.push(part("span", "ot-cb-scope").all(head).all(inner));
                    }
                    _ => out.push(part("span", "ot-cb-fold").all(head).add(part("span", "ot-cb-in").all(inner))),
                }
            }
        }
    }
    out
}

pub fn colored<N>(text: &str) -> Vec<Kid<N>> {
    let mut out: Vec<Kid<N>> = Vec::new();
    let mut ink = Ink::Plain;
    let mut push = |ink: Ink, text: &str| {
        if !text.is_empty() {
            out.push(if ink == Ink::Plain { Kid::Text(text.into()) } else { Kid::Part(span(ink.class(), text)) });
        }
    };
    for (at, piece) in text.split("\u{1b}[").enumerate() {
        if at == 0 {
            push(ink, piece);
            continue;
        }
        let (codes, rest) = match piece.find(|letter: char| letter.is_ascii_alphabetic()) {
            Some(end) => (&piece[..end], &piece[end + 1..]),
            None => ("", ""),
        };
        for code in codes.split(';') {
            ink = match code {
                "" | "0" | "39" => Ink::Plain,
                "31" | "91" => Ink::Bad,
                "32" | "92" => Ink::Good,
                "33" | "93" => Ink::Number,
                "34" | "94" => Ink::Key,
                "35" | "95" => Ink::Word,
                "36" | "96" => Ink::Type,
                "90" | "2" => Ink::Note,
                _ => ink,
            };
        }
        push(ink, rest);
    }
    out
}
