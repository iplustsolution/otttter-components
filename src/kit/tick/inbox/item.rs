use std::rc::Rc;

use crate::kit::area::safe;
use crate::look::short_hash;
use crate::{icons, Num, Strs, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InboxAct {
    pub name: String,
    pub done: Option<String>,
    pub href: Option<String>,
    pub quiet: bool,
    pub danger: bool,
    pub asks: Option<String>,
}

pub fn inboxact(name: impl ToString) -> InboxAct {
    InboxAct { name: name.to_string(), ..InboxAct::default() }
}

impl InboxAct {
    pub fn done(mut self, words: impl ToString) -> Self {
        self.done = Some(words.to_string());
        self
    }

    pub fn href(mut self, address: impl ToString) -> Self {
        self.href = sound(&address.to_string());
        self
    }

    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn asks(mut self, words: impl ToString) -> Self {
        self.asks = Some(words.to_string());
        self
    }
}

impl From<&str> for InboxAct {
    fn from(name: &str) -> InboxAct {
        inboxact(name)
    }
}

impl From<String> for InboxAct {
    fn from(name: String) -> InboxAct {
        inboxact(name)
    }
}

pub fn sound(address: &str) -> Option<String> {
    safe(address.trim()).or_else(|| address.starts_with('?').then(|| address.to_string()).filter(|own| !own.contains(|c: char| c.is_whitespace() || c.is_control())))
}

pub fn picture(address: &str) -> Option<String> {
    sound(address).filter(|own| own.starts_with('/') || own.starts_with("http"))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum When {
    #[default]
    Never,
    Said(String),
    Ago(f64),
    At(f64),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InboxRow {
    pub id: String,
    pub title: String,
    pub from: String,
    pub text: String,
    pub quote: String,
    pub kind: String,
    pub icon: Option<Visual>,
    pub color: Option<crate::Color>,
    pub avatar: Option<String>,
    pub image: Option<String>,
    pub href: Option<String>,
    pub when: When,
    pub unread: bool,
    pub pinned: bool,
    pub urgent: bool,
    pub mention: bool,
    pub archived: bool,
    pub deleted: bool,
    pub until: Option<f64>,
    pub acts: Vec<InboxAct>,
    pub answer: Option<String>,
    pub reply: bool,
    pub progress: Option<f64>,
    pub files: Vec<(String, String)>,
    pub people: Vec<String>,
    pub inside: Vec<InboxRow>,
    pub code: Option<String>,
}

pub fn inboxrow(title: impl ToString) -> InboxRow {
    InboxRow { title: title.to_string(), ..InboxRow::default() }
}

impl InboxRow {
    pub fn id(mut self, id: impl ToString) -> Self {
        self.id = id.to_string();
        self
    }

    pub fn from(mut self, name: impl ToString) -> Self {
        self.from = name.to_string();
        self
    }

    pub fn text(mut self, text: impl ToString) -> Self {
        self.text = text.to_string();
        self
    }

    pub fn quote(mut self, text: impl ToString) -> Self {
        self.quote = text.to_string();
        self
    }

    pub fn kind(mut self, kind: impl ToString) -> Self {
        self.kind = kind.to_string().trim().to_lowercase();
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<crate::Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn avatar(mut self, src: impl ToString) -> Self {
        self.avatar = picture(&src.to_string());
        self
    }

    pub fn image(mut self, src: impl ToString) -> Self {
        self.image = picture(&src.to_string());
        self
    }

    pub fn href(mut self, address: impl ToString) -> Self {
        self.href = sound(&address.to_string());
        self
    }

    pub fn time(mut self, words: impl ToString) -> Self {
        self.when = When::Said(words.to_string());
        self
    }

    pub fn ago(mut self, minutes: impl Into<Num>) -> Self {
        self.when = When::Ago(minutes.into().get().max(0.0));
        self
    }

    pub fn at(mut self, moment: impl Into<Num>) -> Self {
        self.when = When::At(moment.into().get());
        self
    }

    pub fn unread(mut self) -> Self {
        self.unread = true;
        self
    }

    pub fn is_unread(mut self, on: bool) -> Self {
        self.unread = on;
        self
    }

    pub fn pinned(mut self) -> Self {
        self.pinned = true;
        self
    }

    pub fn urgent(mut self) -> Self {
        self.urgent = true;
        self
    }

    pub fn mention(mut self) -> Self {
        self.mention = true;
        self
    }

    pub fn archived(mut self) -> Self {
        self.archived = true;
        self
    }

    pub fn acts<A: Into<InboxAct>>(mut self, acts: impl IntoIterator<Item = A>) -> Self {
        self.acts = acts.into_iter().map(Into::into).collect();
        self
    }

    pub fn answer(mut self, words: impl ToString) -> Self {
        self.answer = Some(words.to_string());
        self
    }

    pub fn reply(mut self) -> Self {
        self.reply = true;
        self
    }

    pub fn progress(mut self, share: impl Into<Num>) -> Self {
        let share = share.into().get();
        self.progress = Some(if share.is_finite() { share.clamp(0.0, 100.0) } else { 0.0 });
        self
    }

    pub fn file(mut self, name: impl ToString, size: impl ToString) -> Self {
        self.files.push((name.to_string(), size.to_string()));
        self
    }

    pub fn people(mut self, names: impl Into<Strs>) -> Self {
        self.people = names.into().0;
        self
    }

    pub fn inside(mut self, rows: impl IntoIterator<Item = InboxRow>) -> Self {
        self.inside = rows.into_iter().collect();
        self
    }

    pub fn code(mut self, code: impl ToString) -> Self {
        self.code = Some(code.to_string());
        self
    }

    pub fn family(&self) -> &str {
        if self.kind.is_empty() { "other" } else { &self.kind }
    }

    pub fn is_mention(&self) -> bool {
        self.mention || self.kind == "mention"
    }

    pub fn waits(&self) -> bool {
        self.answer.is_none() && !self.acts.is_empty() && self.acts.iter().any(|act| act.done.is_some())
    }

    pub fn needs(&self) -> bool {
        self.urgent || self.waits() || self.unread && self.is_mention()
    }

    pub fn others(&self) -> usize {
        self.people.len().max(self.inside.len()).saturating_sub(1)
    }

    pub fn who(&self) -> &str {
        if self.from.is_empty() { self.people.first().or(self.inside.first().map(|row| &row.from)).map_or("", String::as_str) } else { &self.from }
    }

    pub fn hits(&self, needle: &str) -> bool {
        let needle = needle.trim().to_lowercase();
        let has = |text: &str| text.to_lowercase().contains(&needle);
        needle.is_empty() || has(&self.title.replace("**", "")) || has(&self.from) || has(&self.text) || has(&self.quote) || self.people.iter().any(|name| has(name)) || self.files.iter().any(|(name, _)| has(name))
    }

    pub fn hue(&self) -> &'static str {
        self.color.map_or_else(|| known(&self.kind).map_or("ink", |kind| kind.hue), crate::kit::many_css::hue)
    }

    pub fn mark(&self) -> Option<Visual> {
        self.icon.clone().or_else(|| known(&self.kind).map(|kind| Visual::from((kind.icon)())))
    }
}

impl From<&str> for InboxRow {
    fn from(title: &str) -> InboxRow {
        inboxrow(title)
    }
}

impl From<String> for InboxRow {
    fn from(title: String) -> InboxRow {
        inboxrow(title)
    }
}

pub struct Known {
    pub name: &'static str,
    pub hue: &'static str,
    pub icon: fn() -> icons::Icon,
}

pub const KINDS: [Known; 24] = [
    Known { name: "comment", hue: "sky", icon: icons::message_square },
    Known { name: "mention", hue: "violet", icon: icons::at_sign },
    Known { name: "reply", hue: "sky", icon: icons::reply },
    Known { name: "like", hue: "rose", icon: icons::heart },
    Known { name: "follow", hue: "indigo", icon: icons::user_plus },
    Known { name: "invite", hue: "indigo", icon: icons::mail },
    Known { name: "approve", hue: "amber", icon: icons::shield_check },
    Known { name: "assign", hue: "blue", icon: icons::list_checks },
    Known { name: "review", hue: "violet", icon: icons::git_pull_request },
    Known { name: "task", hue: "blue", icon: icons::circle_check },
    Known { name: "event", hue: "orange", icon: icons::calendar },
    Known { name: "call", hue: "emerald", icon: icons::phone },
    Known { name: "deploy", hue: "emerald", icon: icons::rocket },
    Known { name: "incident", hue: "red", icon: icons::triangle_exclamation_point },
    Known { name: "security", hue: "amber", icon: icons::shield_check },
    Known { name: "payment", hue: "emerald", icon: icons::credit_card },
    Known { name: "order", hue: "orange", icon: icons::shopping_bag },
    Known { name: "file", hue: "sky", icon: icons::file_text },
    Known { name: "export", hue: "blue", icon: icons::download },
    Known { name: "release", hue: "violet", icon: icons::sparkles },
    Known { name: "award", hue: "amber", icon: icons::award },
    Known { name: "reminder", hue: "orange", icon: icons::alarm_clock },
    Known { name: "system", hue: "ink", icon: icons::settings },
    Known { name: "message", hue: "teal", icon: icons::message_circle },
];

pub fn known(name: &str) -> Option<&'static Known> {
    KINDS.iter().find(|kind| kind.name == name)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InboxRows(pub Vec<InboxRow>);

impl<R: Into<InboxRow>, const N: usize> From<[R; N]> for InboxRows {
    fn from(rows: [R; N]) -> InboxRows {
        InboxRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<InboxRow>> From<Vec<R>> for InboxRows {
    fn from(rows: Vec<R>) -> InboxRows {
        InboxRows(rows.into_iter().map(Into::into).collect())
    }
}

pub fn named(mut rows: Vec<InboxRow>) -> Vec<InboxRow> {
    let mut seen = std::collections::HashSet::new();
    for row in &mut rows {
        if row.id.is_empty() {
            row.id = format!("n{}", short_hash(&format!("{}\u{1f}{}\u{1f}{}\u{1f}{}", row.kind, row.from, row.title, row.text)));
        }
        let first = row.id.clone();
        let mut turn = 2;
        while !seen.insert(row.id.clone()) {
            row.id = format!("{first}-{turn}");
            turn += 1;
        }
        if !row.inside.is_empty() {
            row.inside = named(std::mem::take(&mut row.inside));
        }
    }
    rows
}

#[derive(Clone, Default)]
pub struct Past {
    pub given: Rc<Vec<InboxRow>>,
    pub now: Rc<Vec<InboxRow>>,
}

impl Past {
    pub fn settle(self, given: Vec<InboxRow>) -> Past {
        if *self.given == given {
            return self;
        }
        let now = given
            .iter()
            .map(|row| {
                let same = self.given.iter().any(|old| old == row);
                let mine = self.now.iter().find(|old| old.id == row.id);
                match mine {
                    Some(mine) if same => mine.clone(),
                    _ => row.clone(),
                }
            })
            .collect();
        Past { given: Rc::new(given), now: Rc::new(now) }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InboxPairs(pub Vec<(String, String)>);

impl<A: ToString, B: ToString, const N: usize> From<[(A, B); N]> for InboxPairs {
    fn from(pairs: [(A, B); N]) -> InboxPairs {
        InboxPairs(pairs.into_iter().map(|(name, words)| (name.to_string(), words.to_string())).collect())
    }
}

impl<A: ToString, B: ToString> From<Vec<(A, B)>> for InboxPairs {
    fn from(pairs: Vec<(A, B)>) -> InboxPairs {
        InboxPairs(pairs.into_iter().map(|(name, words)| (name.to_string(), words.to_string())).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct InboxPrefs {
    pub off: Vec<(String, String)>,
    pub sound: bool,
    pub desktop: bool,
    pub paused: Option<f64>,
}

impl InboxPrefs {
    pub fn allows(&self, kind: &str, channel: &str) -> bool {
        !self.off.iter().any(|(own, way)| own == kind && way == channel)
    }

    pub fn put(&mut self, kind: &str, channel: &str, on: bool) {
        self.off.retain(|(own, way)| !(own == kind && way == channel));
        if !on {
            self.off.push((kind.into(), channel.into()));
        }
    }
}

pub fn pieces(text: &str) -> Vec<(bool, &str)> {
    let marks = text.matches("**").count();
    if marks < 2 {
        return vec![(false, text)];
    }
    let pairs = marks - marks % 2;
    text.splitn(pairs + 1, "**").enumerate().map(|(at, piece)| (at % 2 == 1, piece)).filter(|(_, piece)| !piece.is_empty()).collect()
}
