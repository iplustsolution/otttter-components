use super::blocks::{Block, Item, Side};
use super::inline::{plain, read, Mark, Span};
use super::link::Refs;
use super::{Head, Outline};
use crate::icons;
use crate::kit::ink;
use crate::kit::tick::{part, Kid, Part};
use std::collections::HashMap;

const COLORED: usize = 60_000;
const TITLES: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const BACKS: usize = 12;

pub struct Rules {
    pub live: bool,
    pub ids: bool,
    pub anchors: bool,
    pub external: bool,
    pub lit: bool,
    pub shift: u8,
    pub copied: Option<Option<usize>>,
    pub salt: String,
}

pub struct Pen<'a> {
    pub rules: Rules,
    pub refs: &'a Refs,
    pub outline: Outline,
    pub wants: Vec<&'static str>,
    pub words: usize,
    notes: Vec<(String, usize)>,
    known: HashMap<String, usize>,
    codes: usize,
}

fn drawing<N>(icon: impl ToString) -> Kid<N> {
    Kid::Draw(icon.to_string())
}

pub fn count(text: &str) -> usize {
    let letters = text.chars().filter(|c| matches!(*c as u32, 0x3040..=0x30FF | 0x3400..=0x9FFF | 0xAC00..=0xD7AF)).count();
    letters / 2 + text.split_whitespace().filter(|word| word.chars().any(char::is_alphanumeric)).count()
}

pub fn anchor<N>(id: &str) -> Part<N> {
    part("a", "ot-ps-hash").set("href", format!("#{id}")).set("aria-label", "Link to this part").say("#")
}

fn caret<N>() -> Part<N> {
    part("span", "ot-ps-caret").set("aria-hidden", "true")
}

impl<'a> Pen<'a> {
    pub fn new(rules: Rules, refs: &'a Refs) -> Self {
        Pen { rules, refs, outline: Outline::default(), wants: Vec::new(), words: 0, notes: Vec::new(), known: HashMap::new(), codes: 0 }
    }

    pub fn want(&mut self, name: &'static str) {
        if !self.wants.contains(&name) {
            self.wants.push(name);
        }
    }

    fn spans<N>(&mut self, spans: Vec<Span>) -> Vec<Kid<N>> {
        spans
            .into_iter()
            .map(|span| match span {
                Span::Text(text) => Kid::Text(text),
                Span::Break => part("br", "").into(),
                Span::Code(text) => part("code", "").say(text).into(),
                Span::Small(tag, text) => {
                    if tag == "kbd" {
                        self.want("kbd");
                    }
                    part(tag, "").say(text).into()
                }
                Span::Mark(mark, kids) => {
                    let tag = match mark {
                        Mark::Strong => "strong",
                        Mark::Em => "em",
                        Mark::Del => "del",
                        Mark::High => {
                            self.want("mark");
                            "mark"
                        }
                    };
                    part(tag, "").all(self.spans(kids)).into()
                }
                Span::Link { to: None, kids, .. } => part("span", "").all(self.spans(kids)).into(),
                Span::Link { to: Some(to), title, kids } => {
                    let away = self.rules.external && (to.starts_with("http://") || to.starts_with("https://") || to.starts_with("//"));
                    let link = part("a", "").set("href", to).put("title", title).all(self.spans(kids));
                    if away {
                        link.set("target", "_blank").set("rel", "noopener noreferrer").add(part("span", "sr-only").say(" (opens in a new tab)")).into()
                    } else {
                        link.into()
                    }
                }
                Span::Image { src, alt, title } => self.image(src, alt).put("title", title).into(),
                Span::Note(label) => self.mention(label),
            })
            .collect()
    }

    fn image<N>(&mut self, src: String, alt: String) -> Part<N> {
        self.want("media");
        part("img", "").set("src", src).set("alt", alt).set("loading", "lazy").set("decoding", "async")
    }

    fn mention<N>(&mut self, label: String) -> Kid<N> {
        self.want("notes");
        let next = self.notes.len();
        let at = *self.known.entry(label.clone()).or_insert(next);
        if at == next {
            self.notes.push((label, 0));
        }
        self.notes[at].1 += 1;
        let (number, time) = (at + 1, self.notes[at].1);
        let salt = &self.rules.salt;
        let link = part("a", "").set("href", format!("#fn-{salt}-{number}")).set("aria-label", format!("Footnote {number}")).say(number.to_string());
        part("sup", "ot-ps-ref").when(time <= BACKS, "id", &format!("fnref-{salt}-{number}-{time}")).add(link).into()
    }

    fn line<N>(&mut self, text: &str, last: bool) -> Vec<Kid<N>> {
        let live = last && self.rules.live;
        let spans = read(text, self.refs, live);
        self.words += count(text);
        let mut kids = self.spans(spans);
        if live {
            kids.push(caret().into());
        }
        kids
    }

    pub fn blocks<N>(&mut self, blocks: &[Block], last: bool) -> Vec<Kid<N>> {
        let end = blocks.len();
        blocks.iter().enumerate().map(|(at, block)| self.block(block, last && at + 1 == end)).collect()
    }

    fn block<N>(&mut self, block: &Block, last: bool) -> Kid<N> {
        match block {
            Block::Heading { level, text, id } => self.heading(*level, text, id.as_deref(), last).into(),
            Block::Text(text) => {
                let last = last && self.rules.live;
                let spans = if last { Vec::new() } else { read(text, self.refs, false) };
                if let [Span::Image { src, alt, title }] = spans.as_slice() {
                    let picture = self.image(src.clone(), alt.clone());
                    let words = title.clone().map(|title| part("figcaption", "").say(title));
                    return part("figure", "").add(picture).all(words).into();
                }
                if last {
                    return part("p", "").all(self.line(text, last)).into();
                }
                self.words += count(text);
                part("p", "").all(self.spans(spans)).into()
            }
            Block::Code { info, text } => self.code(info, text, last).into(),
            Block::Quote(kids) => {
                let waits = last && self.rules.live && kids.is_empty();
                part("blockquote", "").all(self.blocks(kids, last)).all(waits.then(caret)).into()
            }
            Block::Callout { kind, title, fold, kids } => self.callout(kind, title, *fold, kids, last).into(),
            Block::List { start, loose, items } => self.list(*start, *loose, items, last).into(),
            Block::Table { sides, head, rows } => self.table(sides, head, rows, last).into(),
            Block::Rule => part("hr", "").into(),
        }
    }

    fn heading<N>(&mut self, level: u8, text: &str, id: Option<&str>, last: bool) -> Part<N> {
        let level = (level + self.rules.shift).min(6);
        let kids = self.line(text, last);
        let mut title = part(TITLES[usize::from(level) - 1], "");
        if self.rules.ids || id.is_some() {
            let said = plain(&read(text, self.refs, false));
            let id = self.outline.name(level, &said, id);
            title = title.set("id", id.clone()).all(kids);
            if self.rules.anchors {
                self.want("hash");
                title = title.add(anchor(&id));
            }
            return title;
        }
        title.all(kids)
    }

    fn code<N>(&mut self, info: &str, text: &str, last: bool) -> Part<N> {
        self.want("code");
        let mut words = info.split_whitespace();
        let lang = words.next().unwrap_or_default().trim_matches(|c| matches!(c, '{' | '}' | '.')).to_string();
        let name = info.split_once("title=").map(|(_, rest)| rest.trim_matches(['"', '\'']).split(['"', '\'']).next().unwrap_or_default().to_string());
        let known = ink::find(&lang);
        let label = name.or_else(|| known.map(|known| known.label.to_string())).unwrap_or_else(|| lang.clone());
        let mut body = part("code", "").when(!lang.is_empty(), "data-ps-lang", &lang);
        let text = text.strip_suffix('\n').unwrap_or(text);
        let diff = known.is_some_and(|known| known.name == "diff");
        match known.filter(|_| text.len() < COLORED) {
            Some(known) => {
                for (row, line) in ink::read(text, known.name).into_iter().enumerate() {
                    if row > 0 && !diff {
                        body = body.say("\n");
                    }
                    let sign = line.first().and_then(|(_, words)| words.chars().next());
                    let words = line.into_iter().map(|(ink, words)| match ink.class() {
                        "" => Kid::Text(words.to_string()),
                        class => part("span", class).say(words).into(),
                    });
                    if diff {
                        let said = match sign {
                            Some('+') => "add",
                            Some('-') => "cut",
                            _ => "same",
                        };
                        body = body.add(part("span", "ot-ps-row").set("data-ps-say", said).all(words));
                    } else {
                        body = body.all(words);
                    }
                }
            }
            None => body = body.say(text),
        }
        if last && self.rules.live {
            body = body.add(caret());
        }
        self.codes += 1;
        let at = self.codes;
        let copy = self.rules.copied.map(|copied| {
            self.want("copy");
            let done = copied == Some(at);
            part("button", "ot-ps-copy")
                .set("type", "button")
                .set("data-ps-copy", format!("{at}:{text}"))
                .when(done, "data-ps-done", "")
                .add(drawing(if done { icons::check() } else { icons::copy() }))
                .add(part("span", "").set("aria-live", "polite").say(if done { "Copied" } else { "Copy" }))
        });
        let cap = (copy.is_some() || !label.is_empty()).then(|| part("div", "ot-ps-cap").add(part("span", "").say(label.clone())).all(copy));
        let said = if label.is_empty() { "Code".to_string() } else { format!("Code: {label}") };
        part("div", "ot-ps-code").when(self.rules.lit, "data-ps-lit", "").all(cap).add(part("pre", "").set("tabindex", "0").set("role", "group").set("aria-label", said).add(body))
    }

    fn callout<N>(&mut self, kind: &str, title: &str, fold: Option<bool>, kids: &[Block], last: bool) -> Part<N> {
        self.want("callout");
        let sign = drawing(match kind {
            "tip" => icons::lightbulb(),
            "important" => icons::megaphone(),
            "warning" => icons::triangle_exclamation_point(),
            "caution" => icons::octagon_exclamation_point(),
            _ => icons::info(),
        });
        let empty = kids.is_empty();
        let said = self.line(title, last && empty);
        let inner = self.blocks(kids, last);
        let line = |tag| part(tag, "ot-ps-say").add(part("span", "inline-flex").set("aria-hidden", "true").add(sign)).add(part("span", "").all(said));
        match fold {
            Some(open) => part("details", "ot-ps-call").set("data-ps-k", kind).when(open, "open", "").add(line("summary")).all(inner),
            None => part("div", "ot-ps-call").set("data-ps-k", kind).set("role", "note").add(line("p")).all(inner),
        }
    }

    fn list<N>(&mut self, start: Option<u64>, loose: bool, items: &[Item], last: bool) -> Part<N> {
        let tasks = items.iter().any(|item| item.task.is_some());
        let list = match start {
            Some(1) => part("ol", ""),
            Some(start) => part("ol", "").set("start", start.to_string()),
            None => part("ul", if tasks { "ot-ps-tasks" } else { "" }),
        };
        let end = items.len();
        let rows = items.iter().enumerate().map(|(at, item)| {
            let last = last && at + 1 == end;
            let size = item.kids.len();
            let mut kids: Vec<Kid<N>> = Vec::new();
            for (row, block) in item.kids.iter().enumerate() {
                let last = last && row + 1 == size;
                match block {
                    Block::Text(text) if !loose => kids.extend(self.line(text, last)),
                    block => kids.push(self.block(block, last)),
                }
            }
            if last && size == 0 && self.rules.live {
                kids.push(caret().into());
            }
            match item.task {
                Some(done) => {
                    self.want("tasks");
                    let tick = part("span", "ot-ps-tick").set("role", "img").set("aria-label", if done { "Done" } else { "To do" }).when(done, "data-ps-done", "").add(drawing(icons::check()));
                    part("li", "ot-ps-task").when(done, "data-ps-done", "").add(tick).add(part("div", "").all(kids))
                }
                None => part("li", "").all(kids),
            }
        });
        let rows: Vec<Part<N>> = rows.collect();
        list.all(rows)
    }

    fn table<N>(&mut self, sides: &[Side], head: &[String], rows: &[Vec<String>], last: bool) -> Part<N> {
        self.want("table");
        let side = |at: usize| match sides.get(at) {
            Some(Side::Left) => Some("left".to_string()),
            Some(Side::Center) => Some("center".to_string()),
            Some(Side::Right) => Some("right".to_string()),
            _ => None,
        };
        let mut top = part("tr", "");
        for (at, cell) in head.iter().enumerate() {
            let words = self.line(cell, last && rows.is_empty() && at + 1 == head.len());
            top = top.add(part("th", "").set("scope", "col").put("data-ps-al", side(at)).all(words));
        }
        let end = rows.len();
        let mut body = part("tbody", "");
        for (row, cells) in rows.iter().enumerate() {
            let mut line = part("tr", "");
            for (at, cell) in cells.iter().enumerate() {
                let words = self.line(cell, last && row + 1 == end && at + 1 == cells.len());
                line = line.add(part("td", "").put("data-ps-al", side(at)).all(words));
            }
            body = body.add(line);
        }
        let table = part("table", "").add(part("thead", "").add(top)).add(body);
        part("div", "ot-ps-roll").set("tabindex", "0").set("role", "group").set("aria-label", "Table").add(table)
    }

    pub fn ending<N>(&mut self) -> Option<Part<N>> {
        if self.notes.is_empty() {
            return None;
        }
        let mut list = part("ol", "");
        let mut at = 0;
        while let Some((label, _)) = self.notes.get(at) {
            let blocks = self.refs.notes.get(label);
            let mut kids: Vec<Kid<N>> = match blocks.map(Vec::as_slice) {
                Some([Block::Text(text)]) => self.line(text, false),
                Some(blocks) => self.blocks(blocks, false),
                None => Vec::new(),
            };
            let (number, times) = (at + 1, self.notes[at].1.min(BACKS));
            let salt = &self.rules.salt;
            for time in 1..=times {
                let link = part("a", "ot-ps-back").set("href", format!("#fnref-{salt}-{number}-{time}")).set("aria-label", format!("Back to footnote {number}")).say("↩\u{fe0e}");
                kids.push(link.into());
            }
            list = list.add(part("li", "").set("id", format!("fn-{salt}-{number}")).all(kids));
            at += 1;
        }
        Some(part("section", "ot-ps-notes").set("aria-label", "Footnotes").add(list))
    }
}

pub fn contents<N>(heads: &[Head], title: String) -> Option<Part<N>> {
    let least = heads.iter().filter(|head| head.level > 1).map(|head| head.level).min().unwrap_or(1);
    let shown = heads.iter().filter(|head| head.level >= least && head.level < least + 3 && !head.text.is_empty());
    let rows: Vec<Part<N>> =
        shown.map(|head| part("li", "").add(part("a", "").set("href", format!("#{}", head.id)).set("data-ps-in", (head.level - least).to_string()).say(head.text.clone()))).collect();
    (!rows.is_empty()).then(|| part("nav", "ot-ps-toc").set("aria-label", title.clone()).add(part("p", "").say(title)).add(part("ol", "").all(rows)))
}
