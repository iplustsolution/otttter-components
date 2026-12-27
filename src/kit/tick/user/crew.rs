use super::bits::{mark, rolled, tick};
use super::live::{farewell, role_menu, stepped, turner, Turn};
use super::view::{draw, dress, vars};
use super::{span, Deed as Outer, Extra, Levels, Pairs, Renamed, User, SKINS};
use crate::kit::entry::Tell;
use crate::kit::many::Listed;
use crate::kit::presence::{presence, Presence};
use crate::kit::tick::folk::{Person, Texts};
use crate::kit::tick::{button, part, plural, Act, Deeds, Engine, Kid, Mind, Part, Press, Slots};
use crate::kit::{cx, short_hash};
use crate::{icons, Color, Look, Maybe, Num, Strs, Visual};

const REGRET: u32 = 6000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Member {
    pub name: String,
    pub text: Option<String>,
    pub src: Option<String>,
    pub status: Option<String>,
    pub role: Option<String>,
    pub email: Option<String>,
    pub handle: Option<String>,
    pub href: Option<String>,
    pub group: Option<String>,
    pub under: Option<String>,
    pub bio: Option<String>,
    pub location: Option<String>,
    pub joined: Option<String>,
    pub art: Option<String>,
    pub cover: Option<String>,
    pub score: Option<String>,
    pub moved: Option<f64>,
    pub share: Option<f64>,
    pub color: Option<Color>,
    pub icon: Option<Visual>,
    pub tags: Vec<String>,
    pub links: Pairs,
    pub stats: Pairs,
    pub skills: Levels,
    pub words: Vec<&'static str>,
}

pub fn member(name: impl Into<String>) -> Member {
    Member { name: name.into(), ..Member::default() }
}

macro_rules! told {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, $name: impl Maybe) -> Self {
            self.$name = $name.maybe();
            self
        }
    )*};
}

macro_rules! worded {
    ($($name:ident = $word:literal)*) => {$(
        pub fn $name(mut self) -> Self {
            self.words.push($word);
            self
        }
    )*};
}

impl Member {
    told!(text src status role email handle href group under bio location joined art cover score);
    worded!(verified = "verified" you = "you" fresh = "new" invited = "invited" deactivated = "deactivated" ring = "ring" story = "story" live = "live");

    pub fn moved(mut self, moved: impl Into<Num>) -> Self {
        self.moved = Some(moved.into().get());
        self
    }

    pub fn share(mut self, share: impl Into<Num>) -> Self {
        self.share = Some(share.into().get());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn tags(mut self, tags: impl Into<Strs>) -> Self {
        self.tags = tags.into().0;
        self
    }

    pub fn links(mut self, links: impl Into<Pairs>) -> Self {
        self.links = links.into();
        self
    }

    pub fn stats(mut self, stats: impl Into<Pairs>) -> Self {
        self.stats = stats.into();
        self
    }

    pub fn skills(mut self, skills: impl Into<Levels>) -> Self {
        self.skills = skills.into();
        self
    }

    fn presence(&self) -> Option<Presence> {
        self.status.as_deref().and_then(presence)
    }

    fn facet(&self, by: &str) -> Option<String> {
        match by {
            "status" => Some(self.presence().map_or("Offline", |state| if matches!(state.key, "offline" | "unknown") { "Offline" } else { state.say }).into()),
            "here" => Some(if self.presence().is_some_and(|state| !matches!(state.key, "offline" | "unknown" | "vacation")) { "Online" } else { "Offline" }.into()),
            "role" => self.role.clone(),
            "location" => self.location.clone(),
            "letter" => self.name.trim().chars().next().map(|first| first.to_uppercase().collect()),
            _ => self.group.clone(),
        }
    }

    fn hits(&self, typed: &str) -> bool {
        let all = [Some(&self.name), self.text.as_ref(), self.role.as_ref(), self.email.as_ref(), self.handle.as_ref(), self.group.as_ref(), self.location.as_ref()];
        let all = all.into_iter().flatten().chain(&self.tags).map(|text| text.to_lowercase()).collect::<Vec<_>>().join(" ");
        typed.to_lowercase().split_whitespace().all(|word| all.contains(word))
    }

    fn key(&self, column: &str) -> String {
        match column {
            "role" => self.role.clone(),
            "email" => self.email.clone(),
            "team" => self.group.clone(),
            "status" => self.presence().map(|state| state.say.to_string()),
            "joined" => self.joined.clone(),
            "location" => self.location.clone(),
            _ => Some(self.name.clone()),
        }
        .unwrap_or_default()
        .to_lowercase()
    }

    fn worth(&self) -> f64 {
        self.score.as_deref().map_or(0.0, |score| score.chars().filter(|letter| letter.is_ascii_digit() || *letter == '.').collect::<String>().parse().unwrap_or(0.0))
    }
}

impl From<&str> for Member {
    fn from(name: &str) -> Member {
        member(name)
    }
}

impl From<String> for Member {
    fn from(name: String) -> Member {
        member(name)
    }
}

impl From<Person> for Member {
    fn from(one: Person) -> Member {
        Member { name: one.name, text: one.text, src: one.src, status: one.status, href: one.href, group: one.group, art: one.art, color: one.color, icon: one.icon, ..Member::default() }
    }
}

impl<A: Into<String>, B: Maybe> From<(A, B)> for Member {
    fn from((name, text): (A, B)) -> Member {
        member(name).text(text)
    }
}

impl<A: Into<String>, B: Maybe, C: Maybe> From<(A, B, C)> for Member {
    fn from((name, text, src): (A, B, C)) -> Member {
        member(name).text(text).src(src)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Crew(pub Vec<Member>);

impl<M: Into<Member>, const N: usize> From<[M; N]> for Crew {
    fn from(all: [M; N]) -> Crew {
        Crew(all.into_iter().map(Into::into).collect())
    }
}

impl<M: Into<Member>> From<Vec<M>> for Crew {
    fn from(all: Vec<M>) -> Crew {
        Crew(all.into_iter().map(Into::into).collect())
    }
}

impl<M: Into<Member> + Clone> From<&[M]> for Crew {
    fn from(all: &[M]) -> Crew {
        Crew(all.iter().cloned().map(Into::into).collect())
    }
}

impl<M: Into<Member> + Clone> From<&Vec<M>> for Crew {
    fn from(all: &Vec<M>) -> Crew {
        Crew::from(all.as_slice())
    }
}

props! {
    Users [
        "list", "grid", "cards", "portrait", "team", "table", "leaderboard", "podium", "org", "strip", "framed", "focus", "stagger", "center", "loading", "disabled",
        "search", "sort", "pick", "single", "removable", "follow", "undivided", "haptic", "sound",
        "squircle", "hex", "octagon", "diamond", "flower", "clover", "shield", "heart", "blob", "arch", "leaf",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper",
    ] {
        people: Crew,
        layout: String,
        label: String,
        sections: String,
        filter: String,
        sort: String,
        roles: Pairs,
        show: Num,
        cols: Num,
        art: String,
        cover_art: String,
        empty: String,
        placeholder: String,
        loading: bool,
        value: Strs,
        name: String,
        change: Listed,
        removed: Tell,
        roled: Renamed,
        texts: Texts,
        item_class: String,
    }
}

const LAYOUTS: [&str; 10] = ["list", "grid", "cards", "portrait", "team", "table", "leaderboard", "podium", "org", "strip"];
const SHAPES: [&str; 11] = ["squircle", "hex", "octagon", "diamond", "flower", "clover", "shield", "heart", "blob", "arch", "leaf"];

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Users { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Type,
    Clear,
    Filter(String),
    Sort(String),
    Toggle(String),
    All,
    None,
    More,
    Remove(String),
    Undo,
    Bury(u32),
    Role(String, String),
    Step(String, usize),
    Calm,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub typed: String,
    pub filter: String,
    pub sort: Option<(String, bool)>,
    pub gone: Vec<String>,
    pub last: Option<(u32, String)>,
    pub more: usize,
    pub roles: Vec<(String, String)>,
    pub fresh: String,
}

pub struct Kit {
    pub p: Users<()>,
    id: String,
}

struct Hand<'a> {
    kit: &'a Kit,
    mind: &'a Mind,
    value: &'a [String],
}

impl<N> Users<N> {
    fn split(mut self) -> (Users<()>, Slots<N>) {
        let kids = std::mem::take(&mut self.kids);
        let p = bare!(self: people layout label sections filter sort roles show cols art cover_art empty placeholder loading value name change removed roled texts item_class);
        (p, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn kind(&self) -> &'static str {
        let named = self.layout.as_deref().and_then(|name| LAYOUTS.into_iter().find(|known| *known == name.trim()));
        named.or_else(|| LAYOUTS.into_iter().find(|name| self.has(name))).unwrap_or("list")
    }

    fn word<'a>(&'a self, key: &'a str) -> &'a str {
        self.texts.iter().flat_map(|texts| &texts.0).find(|(name, _)| name == key).map_or(key, |(_, text)| text)
    }

    fn all(&self) -> &[Member] {
        self.people.as_ref().map_or(&[], |crew| &crew.0)
    }

    fn cast(&self, one: &Member, layout: &str) -> User<()> {
        let mut who = User::<()> { ..User::default() };
        let keep = |word: &&'static str| SHAPES.contains(word) || (SKINS.contains(word) && matches!(layout, "profile" | "portrait"));
        let mut words: Vec<&'static str> = self.look.words.iter().copied().filter(keep).collect();
        words.extend(one.words.iter().copied());
        words.extend(["center"].into_iter().filter(|word| self.has(word)));
        who.look = Look { size: self.look.size, sized: self.look.sized, radius: self.look.radius, color: one.color.or(self.look.color), variant: self.look.variant, class: self.item_class.clone(), words, ..Look::default() };
        who.layout = Some(layout.into());
        who.name = Some(one.name.clone());
        (who.text, who.src, who.status, who.href, who.bio) = (one.text.clone(), one.src.clone(), one.status.clone(), one.href.clone(), one.bio.clone());
        who.art = one.art.clone().or_else(|| self.art.clone()).filter(|art| art != "none");
        who.icon = one.icon.clone();
        who.handle = one.handle.clone();
        who.cover = one.cover.clone();
        who.cover_art = self.cover_art.clone();
        who.score = one.score.clone();
        who.moved = one.moved.map(Num);
        who.share = one.share.map(Num);
        if self.roles.is_none() || one.text.is_none() && one.email.is_none() {
            who.role = one.role.clone().filter(|_| self.roles.is_none());
        }
        if one.text.is_none() && layout == "row" {
            who.text = who.role.take().or_else(|| one.email.clone());
        }
        if layout != "row" && layout != "org" && layout != "lead" {
            who.location = one.location.clone();
            who.tags = (!one.tags.is_empty()).then(|| Strs(one.tags.clone()));
            who.links = Some(one.links.clone()).filter(|links| !links.0.is_empty());
            who.stats = Some(one.stats.clone()).filter(|stats| !stats.0.is_empty());
            who.skills = Some(one.skills.clone()).filter(|skills| !skills.0.is_empty());
        }
        who
    }
}

pub fn light<N>(p: Users<N>) -> Part<N> {
    let (p, slots) = p.split();
    Kit { id: String::new(), p }.paint(None, slots)
}

impl Kit {
    pub fn start<N>(p: &Users<N>) -> Vec<String> {
        p.value.as_ref().map(|value| value.0.clone()).unwrap_or_default()
    }

    pub fn new<N>(p: Users<N>, uid: &str) -> (Kit, Slots<N>) {
        let (p, slots) = p.split();
        let id = p.look.id.clone().unwrap_or_else(|| format!("users-{uid}"));
        (Kit { p, id }, slots)
    }

    fn picks(&self) -> bool {
        self.p.has("pick") || self.p.has("single")
    }

    fn facet(&self) -> Option<&str> {
        self.p.filter.as_deref().map(str::trim).filter(|by| !by.is_empty())
    }

    fn found(&self, mood: &Mood) -> Vec<&Member> {
        let mut all: Vec<&Member> = self.p.all().iter().filter(|one| !mood.gone.contains(&one.name) && one.hits(&mood.typed)).collect();
        if let (Some(by), false) = (self.facet(), mood.filter.is_empty()) {
            all.retain(|one| one.facet(by).as_deref() == Some(mood.filter.as_str()));
        }
        let sort = mood.sort.clone().or_else(|| self.p.sort.clone().map(|by| (by, false)));
        if let Some((by, back)) = sort {
            if by == "score" {
                all.sort_by(|one, two| two.worth().total_cmp(&one.worth()));
            } else {
                all.sort_by_key(|one| (one.key(&by).is_empty(), one.key(&by)));
            }
            if back {
                all.reverse();
            }
        }
        all
    }

    fn limit(&self, mood: &Mood) -> usize {
        let step = self.p.show.map(|show| (show.get().max(1.0)) as usize);
        step.map_or(usize::MAX, |step| step * (mood.more + 1))
    }

    fn role_of(&self, mood: &Mood, one: &Member) -> String {
        mood.roles.iter().find(|(name, _)| *name == one.name).map(|(_, role)| role.clone()).or_else(|| one.role.clone()).or_else(|| self.p.roles.as_ref().and_then(|roles| roles.0.last()).map(|(role, _)| role.clone())).unwrap_or_default()
    }

    fn tell(&self, new: Vec<String>, deeds: &mut Deeds<Vec<String>>) {
        if let Some(tell) = self.p.change.clone() {
            let all = new.clone();
            deeds.call(move || tell(all));
        }
        deeds.value = Some(new);
    }

    fn act_on(&self, mind: &mut Mind, value: &[String], deed: &Deed, press: &Press, deeds: &mut Deeds<Vec<String>>) {
        let act = |deed: Deed| Act::User(Outer::Crew(deed));
        match deed {
            Deed::Type => {
                mind.user.crew.typed = press.value.clone();
                mind.user.crew.more = 0;
                mind.said = plural(self.found(&mind.user.crew).len(), "person found", "people found");
            }
            Deed::Clear => {
                (mind.user.crew.typed, mind.user.crew.filter) = (String::new(), String::new());
                deeds.focus = Some(format!("{}-find", self.id));
                mind.said = "Everyone is shown".into();
            }
            Deed::Filter(name) => {
                mind.user.crew.filter = name.clone();
                mind.user.crew.more = 0;
                mind.said = plural(self.found(&mind.user.crew).len(), "person", "people");
            }
            Deed::Sort(by) => {
                let back = matches!(&mind.user.crew.sort, Some((now, false)) if now == by);
                mind.user.crew.sort = Some((by.clone(), back));
                mind.said = format!("Sorted by {by}, {}", if back { "last first" } else { "first first" });
            }
            Deed::Toggle(name) => {
                let on = value.contains(name);
                let new: Vec<String> = match (on, self.p.has("single")) {
                    (true, _) => value.iter().filter(|other| *other != name).cloned().collect(),
                    (false, true) => vec![name.clone()],
                    (false, false) => self.p.all().iter().map(|one| &one.name).filter(|other| *other == name || value.contains(other)).cloned().collect(),
                };
                mind.user.crew.fresh = name.clone();
                mind.said = match (self.p.has("follow"), on) {
                    (true, false) => format!("Following {name}"),
                    (true, true) => format!("Not following {name} any more"),
                    _ => format!("{} picked", new.len()),
                };
                deeds.tone = Some(if on { 440.0 } else { 660.0 });
                self.tell(new, deeds);
            }
            Deed::All => {
                let new: Vec<String> = self.found(&mind.user.crew).into_iter().map(|one| one.name.clone()).collect();
                let new = if new.iter().all(|name| value.contains(name)) { Vec::new() } else { new };
                mind.said = format!("{} picked", new.len());
                self.tell(new, deeds);
            }
            Deed::None => {
                mind.said = "Nobody picked".into();
                self.tell(Vec::new(), deeds);
            }
            Deed::More => {
                let before = self.limit(&mind.user.crew);
                mind.user.crew.more += 1;
                let found = self.found(&mind.user.crew);
                let shown = self.limit(&mind.user.crew).min(found.len());
                mind.said = format!("{shown} of {} shown", found.len());
                if let Some(next) = found.get(before) {
                    deeds.focus = Some(self.row_id(&next.name));
                }
            }
            Deed::Remove(name) => {
                if let Some((_, last)) = mind.user.crew.last.take() {
                    self.bury(last, deeds);
                }
                mind.user.mark = mind.user.mark.wrapping_add(1);
                let mark = mind.user.mark;
                mind.user.crew.gone.push(name.clone());
                mind.user.crew.last = Some((mark, name.clone()));
                mind.said = format!("Removed {name}");
                deeds.focus = Some(format!("{}-undo", self.id));
                deeds.later.push((REGRET, act(Deed::Bury(mark))));
                if value.contains(name) {
                    self.tell(value.iter().filter(|other| *other != name).cloned().collect(), deeds);
                }
            }
            Deed::Undo => {
                if let Some((_, name)) = mind.user.crew.last.take() {
                    mind.user.crew.gone.retain(|other| *other != name);
                    mind.said = format!("{name} is back");
                    deeds.focus = Some(self.row_id(&name));
                }
            }
            Deed::Bury(mark) => {
                if mind.user.crew.last.as_ref().is_some_and(|(last, _)| last == mark) {
                    if let Some((_, name)) = mind.user.crew.last.take() {
                        self.bury(name, deeds);
                    }
                }
            }
            Deed::Role(name, role) => {
                mind.user.crew.roles.retain(|(other, _)| other != name);
                mind.user.crew.roles.push((name.clone(), role.clone()));
                mind.said = format!("{name} is now {role}");
                if let Some(tell) = self.p.roled.clone() {
                    let (name, role) = (name.clone(), role.clone());
                    deeds.call(move || tell(name, role));
                }
            }
            Deed::Step(name, at) => {
                if let Some(next) = stepped(&press.key, *at, self.p.roles.as_ref().map_or(0, |roles| roles.0.len()) + usize::from(self.p.has("removable"))) {
                    deeds.focus = Some(format!("{}-role-{next}", self.row_id(name)));
                }
            }
            Deed::Calm => mind.user.crew.fresh.clear(),
        }
    }

    fn bury(&self, name: String, deeds: &mut Deeds<Vec<String>>) {
        if let Some(tell) = self.p.removed.clone() {
            deeds.call(move || tell(name));
        }
    }

    fn row_id(&self, name: &str) -> String {
        format!("{}-{}", self.id, short_hash(name))
    }

    fn sections<'a>(&self, all: &[&'a Member]) -> Vec<(Option<String>, Vec<&'a Member>)> {
        let by = self.p.sections.as_deref().map(str::trim);
        let by = match by {
            Some("status") => Some("here"),
            Some(by) => Some(by),
            None => self.p.all().iter().any(|one| one.group.is_some()).then_some("group"),
        };
        let Some(by) = by.filter(|by| !matches!(*by, "" | "none")) else { return vec![(None, all.to_vec())] };
        let mut out: Vec<(Option<String>, Vec<&Member>)> = if by == "here" { vec![(Some("Online".into()), Vec::new()), (Some("Offline".into()), Vec::new())] } else { Vec::new() };
        for one in all {
            let key = one.facet(by);
            match out.iter_mut().find(|(name, _)| *name == key) {
                Some((_, some)) => some.push(one),
                None => out.push((key, vec![one])),
            }
        }
        out.retain(|(_, some)| !some.is_empty());
        out
    }

    fn paint<N>(&self, hand: Option<&Hand>, slots: Slots<N>) -> Part<N> {
        let p = &self.p;
        let kind = p.kind();
        let fresh = Mood::default();
        let mood = hand.map_or(&fresh, |hand| &hand.mind.user.crew);
        let palette = vars(&p.look, p.look.color.unwrap_or_default());
        let mut root = part("div", p.look.finish(&cx(&[&palette, "ot-us-crew w-full min-w-0", if p.has("framed") { "ot-us-sheet" } else { "" }])))
            .set("data-as", kind)
            .put("id", p.look.id.clone())
            .when(p.has("focus"), "data-focus", "true")
            .when(p.has("stagger"), "data-stagger", "true")
            .when(p.has("disabled"), "data-off", "true");
        root = Part { main: true, ..root };
        if p.loading.unwrap_or_else(|| p.has("loading")) {
            let count = p.show.map_or(p.all().len().clamp(3, 8), |show| show.get().clamp(1.0, 24.0) as usize);
            let bones = (0..count).map(|_| {
                let mut who = p.cast(&Member::default(), row_kind(kind));
                who.loading = Some(true);
                let bone = draw::<N>(&who, None, Extra::default());
                let bone = Part { main: false, attrs: bone.attrs.into_iter().filter(|(name, _)| !matches!(*name, "role" | "aria-label")).collect(), ..bone };
                part("div", "").add(bone)
            });
            return dress(root.set("role", "status").set("aria-label", "Loading people").add(part("div", "ot-us-list").set("data-as", kind).all(bones)));
        }
        let found = self.found(mood);
        let total = found.len();
        let limit = if hand.is_some() { self.limit(mood) } else { usize::MAX };
        let shown: Vec<&Member> = found.iter().take(limit).copied().collect();
        if let Some(hand) = hand {
            root = root.all(hand.tools(&found));
        }
        if shown.is_empty() {
            let text = if p.all().len() > mood.gone.len() { p.word("Nobody matches").to_string() } else { p.empty.clone().unwrap_or_else(|| "Nobody here yet".into()) };
            root = root.add(part("p", "ot-us-none").key("none").add(mark(icons::users())).say(text));
        } else if kind == "org" {
            root = root.add(self.tree(&shown));
        } else if kind == "table" {
            root = root.add(self.table(hand, &shown));
        } else if kind == "podium" {
            root = root.all(self.podium(&shown, hand));
        } else {
            let ranked = kind == "leaderboard";
            let mut place = 0;
            for (name, some) in self.sections(&shown) {
                if let Some(name) = &name {
                    root = root.add(part("p", "ot-us-section").key(format!("section {name}")).say(p.word(name)).add(span("", some.len().to_string())));
                }
                let mut list = part(if ranked { "ol" } else { "ul" }, "ot-us-list").set("role", "list").set("data-as", kind).key(format!("list {}", name.as_deref().unwrap_or_default())).set("aria-label", name.map_or_else(|| p.label.clone().unwrap_or_else(|| p.word("People").into()), |name| p.word(&name).to_string()));
                list = list.when(p.has("undivided"), "data-plain", "true").put("data-cols", p.cols.map(|cols| cols.get().clamp(1.0, 6.0).to_string()));
                for one in some {
                    place += 1;
                    list = list.add(part("li", "").key(one.name.clone()).add(self.row(hand, one, kind, place)));
                }
                root = root.add(list);
            }
        }
        if let Some((_, name)) = &mood.last {
            root = root.add(part("div", "ot-us-sorry").key("sorry").add(farewell(format!("{}-undo", self.id), name, Act::User(Outer::Crew(Deed::Undo)))));
        }
        if total > shown.len() {
            let more = button("ot-us-btn ot-us-wide", Act::User(Outer::Crew(Deed::More))).set("data-kind", "line").add(span("", p.word("Show more"))).add(span("ot-us-dim", format!("{} left", total - shown.len())));
            root = root.add(part("div", "").key("more").add(more));
        }
        if let Some(hand) = hand {
            root = root.all(hand.bar(slots.kids)).add(part("span", "sr-only").key("said").set("role", "status").say(hand.mind.said.clone()));
            if let Some(name) = &p.name {
                root = root.add(part("input", "").key("value").set("type", "hidden").set("name", name.clone()).set("value", hand.value.join(",")));
            }
        } else {
            root = root.all(slots.kids.into_iter().map(Kid::Own));
        }
        dress(root)
    }

    fn row<N>(&self, hand: Option<&Hand>, one: &Member, kind: &str, place: usize) -> Part<N> {
        let mut who = self.p.cast(one, row_kind(kind));
        let mut extra = Extra::default();
        if kind == "leaderboard" {
            who.rank = Some(Num(place as f64));
        }
        if let Some(hand) = hand {
            extra.actions = hand.controls(one);
        }
        let picked = hand.is_some_and(|hand| hand.kit.picks() && hand.value.contains(&one.name));
        if picked {
            who.look.words.push("selected");
        }
        let row = draw(&who, None, extra);
        let focusable = row.attrs.iter().any(|(name, _)| *name == "tabindex");
        let mut row = Part { main: false, ..row }.put("id", hand.map(|_| self.row_id(&one.name))).when(!focusable && hand.is_some(), "tabindex", "-1");
        if let Some(hand) = hand.filter(|hand| hand.kit.picks()) {
            row = row.all(hand.choice(one));
        }
        row
    }

    fn podium<N>(&self, all: &[&Member], hand: Option<&Hand>) -> Vec<Part<N>> {
        let top = all.iter().take(3).enumerate().map(|(at, one)| {
            let mut who = self.p.cast(one, "stacked");
            who.look.class = None;
            who.rank = Some(Num((at + 1) as f64));
            who.px = Some(if at == 0 { 80.0 } else { 64.0 });
            who.text = one.score.clone().or(who.text.take());
            let face = draw::<N>(&who, None, Extra::default());
            part("li", "").set("data-at", (at + 1).to_string()).add(Part { main: false, ..face }).add(part("div", "ot-us-step").set("aria-hidden", "true").say((at + 1).to_string()))
        });
        let mut out = vec![part("ol", "ot-us-podium").key("podium").set("aria-label", "Top three").all(top)];
        if all.len() > 3 {
            let rest = all[3..].iter().enumerate().map(|(at, one)| part("li", "").key(one.name.clone()).add(self.row(hand, one, "leaderboard", at + 4)));
            out.push(part("ol", "ot-us-list").set("role", "list").key("rest").set("data-as", "leaderboard").set("aria-label", self.p.word("The rest")).set("start", "4").all(rest));
        }
        out
    }

    fn tree<N>(&self, all: &[&Member]) -> Part<N> {
        let tops: Vec<&Member> = all.iter().copied().filter(|one| !one.under.as_ref().is_some_and(|boss| *boss != one.name && all.iter().any(|other| other.name == *boss))).collect();
        let leaves = all.iter().filter(|one| !all.iter().any(|other| other.under.as_ref() == Some(&one.name))).count();
        let wide = match leaves {
            0..=2 => "s",
            3..=4 => "m",
            _ => "l",
        };
        let mut past = Vec::new();
        let tops: Vec<Part<N>> = tops.into_iter().map(|one| part("div", "ot-us-knot").all(self.knot(one, all, &mut past))).collect();
        part("div", "ot-us-tree").key("tree").set("data-w", wide).all(tops)
    }

    fn knot<N>(&self, one: &Member, all: &[&Member], past: &mut Vec<String>) -> Vec<Part<N>> {
        past.push(one.name.clone());
        let below: Vec<&Member> = all.iter().copied().filter(|other| other.under.as_ref() == Some(&one.name) && !past.contains(&other.name)).collect();
        let who = self.p.cast(one, "org");
        let count = headcount(one, all, &mut Vec::new());
        let mut card = Part { main: false, ..draw::<N>(&who, None, Extra::default()) };
        if below.is_empty() {
            return vec![card];
        }
        let input = part("input", "sr-only").set("type", "checkbox").set("checked", "").set("aria-label", format!("Show the {count} people under {}", one.name));
        card = card.add(part("label", "ot-us-count").add(input).say(count.to_string()).add(mark(icons::chevron_down())));
        let kids: Vec<Part<N>> = below.into_iter().map(|other| part("li", "").all(self.knot(other, all, past))).collect();
        vec![card, part("ul", "ot-us-kids").set("aria-label", format!("Under {}", one.name)).all(kids)]
    }

    fn table<N>(&self, hand: Option<&Hand>, all: &[&Member]) -> Part<N> {
        let p = &self.p;
        let known = |test: fn(&Member) -> bool| p.all().iter().any(test);
        let columns: Vec<(&str, &str)> = [
            ("name", "Name", true),
            ("role", "Role", p.roles.is_some() || known(|one| one.role.is_some())),
            ("email", "Email", known(|one| one.email.is_some())),
            ("team", "Team", known(|one| one.group.is_some())),
            ("status", "Status", known(|one| one.status.is_some())),
            ("location", "Location", known(|one| one.location.is_some())),
            ("joined", "Joined", known(|one| one.joined.is_some())),
            ("score", "Score", known(|one| one.score.is_some())),
        ]
        .into_iter()
        .filter(|(.., on)| *on)
        .map(|(key, title, _)| (key, title))
        .collect();
        let picks = hand.filter(|_| self.picks());
        let removes = hand.is_some() && (p.has("removable") || p.has("follow"));
        let sort = hand.map(|hand| hand.mind.user.crew.sort.clone().or_else(|| p.sort.clone().map(|by| (by, false))));
        let mut head = part("tr", "");
        if let Some(hand) = picks {
            let whole = all.iter().all(|one| hand.value.contains(&one.name));
            let input = part("input", "ot-us-hit").set("type", "checkbox").set("aria-label", "Pick everyone").when(whole, "checked", "").on("change", Act::User(Outer::Crew(Deed::All)));
            head = head.add(part("th", "ot-us-pickcell").set("scope", "col").set("aria-label", "Pick").add(input).add(part("span", "ot-us-check").set("aria-hidden", "true").add(tick())));
        }
        for (key, title) in &columns {
            let title = p.word(title).to_string();
            let mut cell = part("th", "").set("scope", "col").set("data-col", *key);
            cell = match &sort {
                Some(now) if p.has("sort") => {
                    let way = now.as_ref().filter(|(by, _)| by == key).map(|(_, back)| if *back { "descending" } else { "ascending" });
                    cell.set("aria-sort", way.unwrap_or("none")).add(button("ot-us-sorter", Act::User(Outer::Crew(Deed::Sort((*key).into())))).say(title).add(mark(if way == Some("descending") { icons::arrow_down() } else if way.is_some() { icons::arrow_up() } else { icons::arrow_up_down() })))
                }
                _ => cell.say(title),
            };
            head = head.add(cell);
        }
        if removes {
            head = head.add(part("th", "").set("scope", "col").add(part("span", "sr-only").say("Actions")));
        }
        let rows = all.iter().map(|one| {
            let on = hand.is_some_and(|hand| hand.value.contains(&one.name));
            let mut row = part("tr", "").key(one.name.clone()).put("id", hand.map(|_| self.row_id(&one.name))).when(hand.is_some(), "tabindex", "-1").when(on && self.picks(), "data-on", "true");
            if let Some(hand) = picks {
                row = row.add(part("td", "ot-us-pickcell").all(hand.choice(one)));
            }
            for (key, title) in &columns {
                let cell = part("td", "").set("data-col", *key).set("data-title", p.word(title));
                let text = |text: Option<String>| Kid::Text(text.unwrap_or_else(|| "–".into()));
                row = row.add(match *key {
                    "name" => {
                        let mut who = p.cast(one, "row");
                        if one.text.is_none() {
                            who.text = None;
                        }
                        who.status = None;
                        who.look.class = None;
                        cell.add(Part { main: false, ..draw::<N>(&who, None, Extra::default()) })
                    }
                    "role" => match hand.filter(|_| p.roles.is_some()) {
                        Some(hand) => cell.all(hand.role(one, false)),
                        None => cell.add(text(one.role.clone())),
                    },
                    "email" => match &one.email {
                        Some(email) => cell.add(part("a", "ot-us-link").set("href", format!("mailto:{email}")).say(email.clone())),
                        None => cell.add(text(None)),
                    },
                    "team" => cell.add(text(one.group.clone())),
                    "status" => match one.presence() {
                        Some(state) => cell.add(part("span", "ot-us-flag").set("data-state", state.key).add(part("i", "").set("aria-hidden", "true").add(Kid::Draw(state.svg()))).say(p.word(state.say))),
                        None => cell.add(text(None)),
                    },
                    "location" => cell.add(text(one.location.clone())),
                    "joined" => cell.add(text(one.joined.clone())),
                    _ => cell.all(rolled(one.score.as_deref().unwrap_or("–"))),
                });
            }
            if let Some(hand) = hand.filter(|_| removes) {
                let tools = [hand.follow(one), hand.cross(one)];
                row = row.add(part("td", "ot-us-last").all(tools.into_iter().flatten()));
            }
            row
        });
        let caption = p.label.clone().unwrap_or_else(|| p.word("People").into());
        let table = part("table", "ot-us-table").add(part("caption", "sr-only").say(caption)).add(part("thead", "").add(head)).add(part("tbody", "").all(rows));
        part("div", "ot-us-tablebox").key("table").add(table)
    }
}

fn headcount(one: &Member, all: &[&Member], past: &mut Vec<String>) -> usize {
    past.push(one.name.clone());
    let below: Vec<&Member> = all.iter().copied().filter(|other| other.under.as_ref() == Some(&one.name)).collect();
    below.into_iter().map(|other| if past.contains(&other.name) { 0 } else { 1 + headcount(other, all, past) }).sum()
}

fn row_kind(kind: &str) -> &'static str {
    match kind {
        "grid" => "stacked",
        "cards" | "strip" => "profile",
        "portrait" => "portrait",
        "team" => "team",
        "leaderboard" | "podium" => "lead",
        "org" => "org",
        _ => "row",
    }
}

impl Hand<'_> {
    fn act(&self, deed: Deed) -> Act {
        Act::User(Outer::Crew(deed))
    }

    fn choice<N>(&self, one: &Member) -> Vec<Part<N>> {
        let on = self.value.contains(&one.name);
        let input = part("input", "ot-us-hit").set("type", "checkbox").set("aria-label", format!("Pick {}", one.name)).when(on, "checked", "").when(self.kit.p.has("disabled"), "disabled", "").on("change", self.act(Deed::Toggle(one.name.clone())));
        vec![input, part("span", "ot-us-check").set("aria-hidden", "true").set("data-round", self.kit.p.has("single").to_string()).add(tick())]
    }

    fn cross<N>(&self, one: &Member) -> Option<Part<N>> {
        let p = &self.kit.p;
        let label = format!("Remove {}", one.name);
        (p.has("removable") && !one.words.contains(&"you")).then(|| button("ot-us-round", self.act(Deed::Remove(one.name.clone()))).set("title", label.clone()).set("aria-label", label).when(p.has("disabled"), "disabled", "").add(Kid::from(Visual::from(icons::x()))))
    }

    fn follow<N>(&self, one: &Member) -> Option<Part<N>> {
        let p = &self.kit.p;
        (p.has("follow") && !one.words.contains(&"you")).then(|| {
            let on = self.value.contains(&one.name);
            let turn = Turn { act: self.act(Deed::Toggle(one.name.clone())), on, fresh: self.mind.user.crew.fresh == one.name, label: format!("Follow {}", one.name), words: ["Follow", "Following", "Unfollow"], loud: false };
            turner(turn, icons::plus()).on("pointerout", self.act(Deed::Calm)).when(p.has("disabled"), "disabled", "")
        })
    }

    fn role<N>(&self, one: &Member, bin: bool) -> Option<Part<N>> {
        let p = &self.kit.p;
        let roles = &p.roles.as_ref()?.0;
        let id = format!("{}-role", self.kit.row_id(&one.name));
        let now = self.kit.role_of(&self.mind.user.crew, one);
        let name = one.name.clone();
        let last = (bin && p.has("removable")).then(|| {
            button("ot-us-option", self.act(Deed::Remove(name.clone())))
                .set("id", format!("{id}-{}", roles.len()))
                .set("role", "menuitem")
                .set("data-bad", "true")
                .set("popovertarget", id.clone())
                .set("popovertargetaction", "hide")
                .on("keydown", self.act(Deed::Step(name.clone(), roles.len())))
                .add(part("span", "").add(part("b", "").say(p.word("Remove access"))))
        });
        Some(role_menu(&id, &one.name, &now, roles, &|role| self.act(Deed::Role(name.clone(), role)), &|at| self.act(Deed::Step(name.clone(), at)), last))
    }

    fn controls<N>(&self, one: &Member) -> Vec<Kid<N>> {
        let role = self.role(one, true);
        let cross = if role.is_some() { None } else { self.cross(one) };
        [self.follow(one), role, cross].into_iter().flatten().map(Kid::Part).collect()
    }

    fn tools<N>(&self, found: &[&Member]) -> Option<Part<N>> {
        let p = &self.kit.p;
        let mood = &self.mind.user.crew;
        let find = p.has("search").then(|| {
            let hint = p.placeholder.clone().unwrap_or_else(|| p.word("Search people").into());
            let input = part("input", "ot-us-input").set("id", format!("{}-find", self.kit.id)).set("type", "text").set("role", "searchbox").set("form", "").set("autocomplete", "off").set("placeholder", hint.clone()).set("aria-label", hint).set("value", mood.typed.clone()).on("input", self.act(Deed::Type));
            let clear = (!mood.typed.is_empty()).then(|| button("ot-us-tiny", self.act(Deed::Clear)).set("aria-label", "Clear the search").add(Kid::from(Visual::from(icons::x()))));
            part("div", "ot-us-find").add(mark(icons::search())).add(input).all(clear)
        });
        let filter = self.kit.facet().map(|by| {
            let there: Vec<&Member> = p.all().iter().filter(|one| !mood.gone.contains(&one.name)).collect();
            let mut names: Vec<(String, usize)> = Vec::new();
            for name in there.iter().filter_map(|one| one.facet(by)) {
                match names.iter_mut().find(|(known, _)| *known == name) {
                    Some((_, count)) => *count += 1,
                    None => names.push((name, 1)),
                }
            }
            let chip = |name: String, shown: String, count: usize| {
                let on = mood.filter == name;
                button("ot-us-chip", self.act(Deed::Filter(name))).set("aria-pressed", on.to_string()).say(shown).add(span("ot-us-dim", count.to_string()))
            };
            part("div", "ot-us-chips").set("role", "group").set("aria-label", format!("Filter by {by}")).add(chip(String::new(), p.word("All").into(), there.len())).all(names.into_iter().map(|(name, count)| {
                let shown = p.word(&name).to_string();
                chip(name, shown, count)
            }))
        });
        let count = (find.is_some() && !mood.typed.is_empty()).then(|| span("ot-us-dim", plural(found.len(), "person", "people")));
        (find.is_some() || filter.is_some()).then(|| part("div", "ot-us-tools").key("tools").all(find).all(filter).all(count))
    }

    fn bar<N>(&self, kids: Vec<N>) -> Option<Part<N>> {
        if !self.kit.picks() || kids.is_empty() {
            return None;
        }
        let none = self.value.is_empty();
        let clear = button("ot-us-round", self.act(Deed::None)).set("aria-label", "Clear the choice").add(Kid::from(Visual::from(icons::x())));
        Some(part("div", "ot-us-bulk").key("bulk").set("role", "group").set("aria-label", "With the picked people").when(none, "inert", "").when(none, "data-none", "true").add(part("b", "").all(rolled(&self.value.len().to_string())).say(" picked")).all(kids.into_iter().map(Kid::Own)).add(clear))
    }
}

impl Engine for Kit {
    type Value = Vec<String>;

    fn act(&self, mind: &mut Mind, value: &Vec<String>, act: &Act, press: &Press) -> Deeds<Vec<String>> {
        let mut deeds = Deeds::default();
        if let Act::User(Outer::Crew(deed)) = act {
            if !self.p.has("disabled") || matches!(deed, Deed::Bury(_) | Deed::Type | Deed::Filter(_) | Deed::Sort(_) | Deed::More) {
                self.act_on(mind, value, deed, press, &mut deeds);
            }
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Vec<String>, slots: Slots<N>) -> Part<N> {
        self.paint(Some(&Hand { kit: self, mind, value }), slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        None
    }

    fn save(&self, _: &Mind, value: &Vec<String>) -> String {
        value.join("\n")
    }

    fn load(&self, _: &mut Mind, text: &str) -> Vec<String> {
        text.lines().map(Into::into).collect()
    }

    fn feels(&self) -> (bool, bool) {
        (self.p.has("haptic"), self.p.has("sound"))
    }
}

#[macro_export]
macro_rules! users {
    (@view $p:ident $a:tt [$($b:tt)*] [$($o:tt)*]) => { $crate::__weigh_users!([$($o)*] [$($b)*] $p $a) };
    ([$($n:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start users Users; people: $crate::kit::user::Crew(::std::vec![$($crate::kit::user::Member::from($n)),*]) $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start users Users; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_users {
    ([] [] $p:ident [$($a:tt)*]) => {{
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__avatar_node!($crate::kit::user::crew::light($p), &__own, |__none: ()| ::otttter::EventHandler::new(|_: ::otttter::Event| ()), &())
    }};
    ([] [$b:expr] $p:ident $a:tt) => { $crate::__users_rich!([$b] $p $a) };
    ([(search) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([(sort) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([(pick) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([(single) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([(removable) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([(follow) $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([filter $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([roles $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([show $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__users_rich!($b $p $a) };
    ([$x:tt $($o:tt)*] $b:tt $p:ident $a:tt) => { $crate::__weigh_users!([$($o)*] $b $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __users_rich {
    ([] $p:ident $a:tt) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state($crate::kit::user::crew::Kit::start(&$p));
        $crate::__tick_run!($crate::kit::user::crew::Kit, $crate::kit::Users<Node>, $p, __own, $a)
    }};
    ([$b:expr] $p:ident $a:tt) => {{
        let __bound: State<::std::vec::Vec<::std::string::String>> = $b;
        $crate::__tick_run!($crate::kit::user::crew::Kit, $crate::kit::Users<Node>, $p, __bound, $a)
    }};
}
