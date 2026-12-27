use super::bits::{mark, rolled, tone, Stage};
use super::cover::{cover, drawn, tint};
use super::live::Live;
use super::{Extra, User, SKINS};
use crate::kit::display::surface;
use crate::kit::tick::face::art::art;
use crate::kit::tick::folk::Person;
use crate::kit::tick::{part, Kid, Part, Slots};
use crate::kit::tick::user_css;
use crate::kit::{cx, hash, initials, number, FOCUS_RING, MUTED};
use crate::{icons, Color, Look, Radius, Visual};

const VARS: &str = "ot-us [--us-p:#fff] [--us-mix:#1c1917] dark:[--us-p:#1c1917] dark:[--us-mix:#fff]";
const FILL: &str = "[--us-fill:#1c1917] [--us-on:#fff] dark:[--us-fill:#fafaf9] dark:[--us-on:#1c1917]";
const ON_PHOTO: &str = "[--us-p:#1c1917] [--us-mix:#fff] [--us-fill:#fff] [--us-on:#1c1917]";
const FIXED: [(&str, &str); 4] = [
    ("neon", "[--us-p:#0c0a12] [--us-mix:#fff] [--us-fill:#fff] [--us-on:#0c0a12]"),
    ("terminal", "[--us-p:#07130c] [--us-mix:#d1fae5] [--us-fill:#34d399] [--us-on:#03150c]"),
    ("metal", "[--us-p:#d6d3d1] [--us-mix:#1c1917] [--us-fill:#1c1917] [--us-on:#fff]"),
    ("paper", "[--us-p:#fdfaf3] [--us-mix:#1c1917] [--us-fill:#292524] [--us-on:#fdfaf3]"),
];
const SIZES: [&str; 5] = ["[--us-f:0.75rem]", "[--us-f:0.8125rem]", "[--us-f:0.875rem]", "[--us-f:1rem]", "[--us-f:1.125rem]"];
const ROUNDS: [&str; 6] = [
    "rounded-none [--us-r:0px]",
    "rounded-lg [--us-r:7px]",
    "rounded-xl [--us-r:11px]",
    "rounded-2xl [--us-r:15px]",
    "rounded-3xl [--us-r:23px]",
    "rounded-[2rem] [--us-r:31px]",
];
const UNITS: [(f64, &str); 11] = [
    (48.0, "[--us-u:48px]"),
    (56.0, "[--us-u:56px]"),
    (64.0, "[--us-u:64px]"),
    (72.0, "[--us-u:72px]"),
    (80.0, "[--us-u:80px]"),
    (96.0, "[--us-u:96px]"),
    (112.0, "[--us-u:112px]"),
    (128.0, "[--us-u:128px]"),
    (144.0, "[--us-u:144px]"),
    (160.0, "[--us-u:160px]"),
    (192.0, "[--us-u:192px]"),
];
const RIMS: [&str; 7] = ["story", "live", "speaking", "beam", "ring", "seen", "bordered"];

pub(super) fn vars(look: &Look, color: Color) -> String {
    let own = look.color.is_some_and(|color| color != Color::Default);
    let fill: &str = if own { "[--us-fill:color-mix(in_oklab,var(--us-h)_82%,#000)] [--us-on:#fff] dark:[--us-fill:color-mix(in_oklab,var(--us-h)_82%,#000)] dark:[--us-on:#fff]" } else { FILL };
    cx(&[VARS, fill, look.pick(SIZES), tint(color)])
}

pub fn light<N>(p: User<N>) -> Part<N> {
    let (who, slots) = p.split();
    dress(draw(&who, None, slots.into()))
}

pub(super) fn dress<N>(root: Part<N>) -> Part<N> {
    let mut found = Vec::new();
    collect(&root, &mut found);
    let sheet = user_css::sheet(&found);
    if sheet.is_empty() {
        return root;
    }
    root.add(part("style", "").add(Kid::Text(sheet)))
}

fn collect(root: &Part<impl Sized>, found: &mut Vec<String>) {
    for (name, value) in &root.attrs {
        let words: Vec<String> = match *name {
            "class" => value.split_whitespace().filter(|word| word.starts_with("ot-us")).map(Into::into).collect(),
            "data-skin" => value.split_whitespace().map(|word| format!("skin-{word}")).collect(),
            "data-art" => vec![format!("art-{value}")],
            "data-stagger" => vec!["stagger".into()],
            _ => continue,
        };
        for word in words {
            if !found.contains(&word) {
                found.push(word);
            }
        }
    }
    for kid in &root.kids {
        match kid {
            Kid::Part(kid) => collect(kid, found),
            Kid::Draw(svg) if svg.contains("ot-us-bar") => found.push("ot-us-bar".into()),
            _ => {}
        }
    }
}

fn inline<N>(mut root: Part<N>) -> Part<N> {
    let role = match root.tag {
        "ul" => Some("list"),
        "li" => Some("listitem"),
        _ => None,
    };
    if matches!(root.tag, "div" | "li" | "dt" | "dd" | "blockquote") {
        let was = root.tag;
        root = root.set("data-t", was);
        root.tag = "span";
    }
    if matches!(root.tag, "p" | "ul" | "dl" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "figure" | "figcaption") {
        root.tag = "span";
    }
    root.kids = root.kids.into_iter().map(|kid| if let Kid::Part(kid) = kid { Kid::Part(inline(kid)) } else { kid }).collect();
    root.put("role", role.map(Into::into))
}

impl<N> From<Slots<N>> for Extra<N> {
    fn from(slots: Slots<N>) -> Extra<N> {
        Extra {
            kids: slots.kids.into_iter().map(Kid::Own).collect(),
            actions: slots.panels.into_iter().map(Kid::Own).collect(),
            on: slots.reveal,
        }
    }
}

pub(super) fn draw<N>(who: &User<()>, live: Option<&Live>, mut extra: Extra<N>) -> Part<N> {
    let stage = Stage { who, live, as_name: who.layout() };
    if who.wait() {
        return stage.bones().put("id", who.look.id.clone());
    }
    if live.is_some_and(Live::buried) {
        return part("div", "").set("hidden", "").put("id", who.look.id.clone());
    }
    if let Some(gone) = live.and_then(|live| live.farewell(stage.name())) {
        return stage.dressed(part("div", stage.plain_class("ot-us-gone")), true).add(gone);
    }
    let on = extra.on.take();
    let floats = who.floats();
    let mut root = match stage.as_name {
        "profile" => stage.profile(extra),
        "banner" => stage.banner(extra),
        "portrait" => stage.portrait(extra),
        "team" => stage.team(extra),
        "business" => stage.business(extra),
        "id" => stage.id_card(extra),
        "member" => stage.pass(extra),
        "quote" => stage.quoted(extra),
        "org" => stage.node(extra),
        "lead" => stage.lead(extra),
        "author" | "contact" => stage.simple(extra),
        _ => stage.row(extra),
    };
    if floats {
        root = stage.float(root, on);
    }
    if let Some(live) = live {
        root = root.add(live.voice());
    }
    root.put("id", who.look.id.clone())
}

impl Stage<'_> {
    fn vars(&self) -> String {
        vars(&self.who.look, tone(self.who))
    }

    fn dressed<N>(&self, root: Part<N>, mine: bool) -> Part<N> {
        let who = self.who;
        let root = root.when(who.has("selected") || self.live.is_some_and(Live::chosen), "data-on", "true").when(who.off(), "data-off", "true").when(who.has("deactivated"), "data-gray", "true").when(self.live.is_some_and(Live::blocked), "data-blocked", "true");
        let root = if let Some(live) = self.live { root.all(live.choice(who)) } else { root };
        Part { main: mine, ..root }
    }

    fn card<N>(&self, extra: &str) -> Part<N> {
        let who = self.who;
        let skins: Vec<&str> = SKINS.into_iter().filter(|skin| who.has(skin)).collect();
        let (paint, filled) = if skins.is_empty() { surface(&who.look) } else { (String::new(), false) };
        let round = who.look.radius_or(Radius::Lg).pick(ROUNDS);
        let floats = who.floats();
        let gloss = if who.look.words.iter().any(|word| matches!(*word, "holo" | "crystal" | "clay")) { "[--us-blend:multiply] [--us-foil:.55] [--us-gloss:.6] dark:[--us-blend:screen] dark:[--us-foil:.28] dark:[--us-gloss:.18]" } else { "" };
        let fixed = if matches!(self.as_name, "portrait" | "banner") { Some(ON_PHOTO) } else { skins.iter().find_map(|skin| FIXED.iter().find(|(name, _)| name == skin)).map(|(_, set)| *set) };
        let vars = fixed.map_or_else(|| self.vars(), |set| cx(&["ot-us", set, who.look.pick(SIZES), tint(tone(who))]));
        let base = cx(&[&vars, "ot-us-card", extra, round, &paint, gloss]);
        let class = if floats { crate::tw(&base, who.card_class.as_deref()) } else { who.look.finish(&base) };
        let root = part("div", class)
            .set("data-as", self.as_name)
            .put("data-skin", (!skins.is_empty()).then(|| skins.join(" ")))
            .when(filled, "data-filled", "true")
            .when(who.has("center"), "data-center", "true")
            .when(who.has("inset"), "data-inset", "true");
        self.dressed(root, !floats)
    }

    fn end<N>(&self, extra: &mut Extra<N>) -> Vec<Kid<N>> {
        let mut out: Vec<Kid<N>> = Vec::new();
        if let Some(live) = self.live {
            out.extend(live.buttons(self).into_iter().map(Kid::Part));
        }
        out.extend(self.message().map(Kid::Part));
        out.append(&mut extra.actions);
        out
    }

    fn head<N>(&self) -> Vec<Part<N>> {
        if let Some(form) = self.live.and_then(|live| live.form(self.who)) {
            return vec![form];
        }
        [Some(self.title()), self.sub(), self.role()].into_iter().flatten().collect()
    }

    fn unit(&self, plain: [f64; 5]) -> (f64, &'static str) {
        let want = self.who.px.unwrap_or_else(|| self.who.look.pick(plain));
        *UNITS.iter().min_by(|one, two| (one.0 - want).abs().total_cmp(&(two.0 - want).abs())).unwrap_or(&UNITS[4])
    }

    fn seat<N>(&self, plain: [f64; 5]) -> Part<N> {
        let (px, unit) = self.unit(plain);
        let mut face = part("span", cx(&["ot-us-face", unit])).add(self.face(Some(px)));
        if let Some(fit) = self.fit() {
            face = face.add(fit);
        }
        face
    }

    fn cut(&self) -> &'static str {
        let who = self.who;
        let rim = RIMS.iter().any(|word| who.has(word)) || who.progress.is_some() || who.frame.is_some() || who.segments.is_some() || who.story == Some(true) || who.live == Some(true) || who.speaking == Some(true);
        if rim {
            "wide"
        } else {
            "round"
        }
    }

    fn plain_class(&self, extra: &str) -> String {
        self.who.look.finish(&cx(&[&self.vars(), extra]))
    }

    fn profile<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let (_, unit) = self.unit([56.0, 64.0, 80.0, 96.0, 112.0]);
        let end = self.end(&mut extra);
        let end = (!end.is_empty()).then(|| part("div", "ot-us-end").all(end));
        let (beside, below) = if self.has("center") { (None, end) } else { (end, None) };
        let top = part("div", "ot-us-top").add(self.seat([56.0, 64.0, 80.0, 96.0, 112.0])).all(beside);
        let body = part("div", crate::tw("ot-us-body", self.who.body_class.as_deref())).add(part("div", "ot-us-head").all(self.head())).all(below).all(self.details());
        let foot = (!extra.kids.is_empty()).then(|| part("div", "ot-us-foot").all(extra.kids));
        self.card(unit).add(cover(self.who).set("data-cut", self.cut())).add(top).add(body.all(foot))
    }

    fn banner<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let mut end = self.end(&mut extra);
        end.append(&mut extra.kids);
        let words = part("div", "ot-us-body").add(part("div", "ot-us-head").all(self.head())).all(self.details());
        let line = part("div", "ot-us-line").add(self.seat([48.0, 56.0, 72.0, 96.0, 112.0])).add(words).all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)));
        self.card("ot-us-on-photo").add(cover(self.who)).add(part("span", "ot-us-scrim").set("aria-hidden", "true")).add(line)
    }

    fn shot<N>(&self) -> Part<N> {
        let who = self.who;
        let name = who.name.clone().unwrap_or_default();
        let place = match who.position.as_deref().map(str::trim) {
            Some("top") => "object-top",
            Some("bottom") => "object-bottom",
            Some("left") => "object-left",
            Some("right") => "object-right",
            _ => "object-center",
        };
        let photo = |src: &String, class: &str| part("img", cx(&[place, class])).set("src", src.clone()).set("alt", "").set("loading", "lazy").set("draggable", "false");
        let base = drawn(who, None);
        let drawn = who.art.as_deref().map(str::trim).filter(|kind| !matches!(*kind, "" | "none"));
        let stand: Kid<N> = match (drawn, name.trim().is_empty()) {
            (Some(kind), _) => part("span", "ot-us-art").add(Kid::Draw(art(kind, &name))).into(),
            (None, true) => part("span", "ot-us-big").add(mark(icons::user_round())).into(),
            _ => part("span", "ot-us-big").say(who.initials.clone().unwrap_or_else(|| initials(&name))).into(),
        };
        let src = who.src.as_ref().filter(|src| !src.trim().is_empty());
        part("span", "ot-us-shot")
            .set("aria-hidden", "true")
            .add(base)
            .add(stand)
            .all(src.map(|src| photo(src, "")))
            .all(who.hover.as_ref().map(|src| photo(src, "ot-us-swap")))
    }

    fn flags<N>(&self) -> Option<Part<N>> {
        let state = crate::kit::presence::presence(self.who.status.as_deref()?)?;
        let text = self.who.status_text.clone().unwrap_or_else(|| state.say.into());
        Some(part("span", "ot-us-flag").set("data-state", state.key).add(part("i", "").set("aria-hidden", "true").add(Kid::Draw(state.svg()))).say(text))
    }

    fn portrait<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let mut end = self.end(&mut extra);
        end.append(&mut extra.kids);
        let mut more = self.details();
        let touch = self.who.href.is_none() && self.live.is_none() && self.who.links.is_none() && end.is_empty();
        more.extend((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)));
        let quiet = more.is_empty();
        let words = part("div", "ot-us-cap").all(self.head()).all((!quiet).then(|| part("div", "ot-us-slide").add(part("div", "").add(part("div", "ot-us-more-in").all(more)))));
        let root = self.card("ot-us-on-photo ot-us-tall");
        let root = if touch && !quiet { root.set("tabindex", "0").set("role", "group").set("aria-label", self.name()) } else { root };
        root.add(self.shot()).add(part("span", "ot-us-scrim").set("aria-hidden", "true")).all(self.flags()).add(words)
    }

    fn team<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let mut end = self.end(&mut extra);
        end.append(&mut extra.kids);
        let photo = part("div", "ot-us-frame").add(self.shot()).all(self.flags()).all(self.links());
        let rest = [self.bio(), self.now(), self.deal(), self.meta(), self.facts(), self.tags(), self.badges(), self.skills(), self.week(), self.activity(), self.stats(), self.mutual()];
        let words = part("div", "ot-us-cap").all(self.head()).all(rest.into_iter().flatten()).all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)));
        let class = cx(&["ot-us-tile", self.who.look.radius_or(Radius::Lg).pick(ROUNDS)]);
        self.dressed(part("div", self.plain_class(&class)).set("data-as", "team"), true).when(self.has("center"), "data-center", "true").add(photo).add(words)
    }

    fn business<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let who = self.who;
        let logo = || part("span", "ot-us-logo").set("aria-hidden", "true").add(who.logo.clone().map_or_else(|| Kid::from(Visual::from(icons::building())), Kid::from));
        let house = |class: &str| part("div", class).add(logo()).all(who.company.clone().map(|company| part("b", "").say(company)));
        let contact = self.contact();
        let line = who.role.clone().or_else(|| who.text.clone());
        let words = part("div", "ot-us-head").add(self.title()).all(line.map(|text| part("p", crate::tw("ot-us-role", who.text_class.as_deref())).say(text)));
        let end = self.end(&mut extra);
        let turns = who.has("flip") && contact.is_some();
        let front = part("div", "ot-us-side").set("data-side", "front").add(house("ot-us-house")).add(words);
        let root = self.card("ot-us-biz");
        let paint = root.attrs.iter().find(|(name, _)| *name == "class").map(|(_, class)| class.clone()).unwrap_or_default();
        if !turns {
            return root.add(front.all(contact).all(extra.kids).all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end))));
        }
        let back = part("div", "ot-us-side").set("data-side", "back").add(house("ot-us-house")).all(contact).all(extra.kids).all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)));
        let skins = root.attrs.iter().find(|(name, _)| *name == "data-skin").map(|(_, skins)| skins.clone());
        let side = |side: Part<N>| part("div", paint.clone()).set("data-as", "business").put("data-skin", skins.clone()).add(side);
        let toggle = part("label", "ot-us-turner").add(part("input", "sr-only").set("type", "checkbox").set("role", "switch").set("aria-label", format!("Turn over the card of {}", self.name()))).add(mark(icons::rotate_3d()));
        let body = part("div", "ot-us-turning").add(side(front)).add(side(back));
        self.dressed(part("div", cx(&[&self.vars(), "ot-us-flip"])), true).add(toggle).add(body)
    }

    fn id_card<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let who = self.who;
        let house = part("div", "ot-us-house").add(part("span", "ot-us-logo").set("aria-hidden", "true").add(who.logo.clone().map_or_else(|| Kid::from(Visual::from(icons::building())), Kid::from))).all(who.company.clone().map(|company| part("b", "").say(company))).all(who.plan.clone().map(|plan| part("em", "").say(plan)));
        let line = who.role.clone().or_else(|| who.text.clone());
        let words = part("div", "ot-us-head").add(self.title()).all(line.map(|text| part("p", crate::tw("ot-us-role", who.text_class.as_deref())).say(text)));
        let rows = [("ID", &who.number), ("Since", &who.since), ("Valid until", &who.expires)];
        let facts: Vec<Part<N>> = rows.into_iter().filter_map(|(key, value)| Some(part("div", "").add(part("dt", "").say(key)).add(part("dd", "").say(value.clone()?)))).collect();
        let number = who.number.clone().unwrap_or_else(|| self.name());
        let end = self.end(&mut extra);
        self.card("ot-us-pass-id")
            .add(part("span", "ot-us-slot").set("aria-hidden", "true"))
            .add(house)
            .add(part("div", "ot-us-frame").add(self.shot()))
            .add(words)
            .all((!facts.is_empty()).then(|| part("dl", "ot-us-print").all(facts)))
            .all(self.details())
            .add(part("div", "ot-us-code").set("aria-hidden", "true").add(Kid::Draw(stripes(&number))))
            .all(extra.kids)
            .all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)))
            .all(self.foil())
    }

    fn foil<N>(&self) -> Option<Part<N>> {
        self.has("holo").then(|| part("span", "ot-us-foil").set("aria-hidden", "true"))
    }

    fn pass<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let who = self.who;
        let house = part("div", "ot-us-house").add(part("span", "ot-us-logo").set("aria-hidden", "true").add(who.logo.clone().map_or_else(|| Kid::from(Visual::from(icons::sparkles())), Kid::from))).all(who.company.clone().map(|company| part("b", "").say(company))).all(who.plan.clone().map(|plan| part("em", "").say(plan)));
        let rows = [("Member since", &who.since), ("Valid until", &who.expires)];
        let facts: Vec<Part<N>> = rows.into_iter().filter_map(|(key, value)| Some(part("div", "").add(part("dt", "").say(key)).add(part("dd", "").say(value.clone()?)))).collect();
        let line = who.role.clone().or_else(|| who.text.clone());
        let face = part("span", "ot-us-face [--us-u:48px]").add(self.face(Some(48.0)));
        let line = part("div", "ot-us-line").add(face).add(part("div", "ot-us-head").add(self.title()).all(line.map(|text| part("p", crate::tw("ot-us-role", who.text_class.as_deref())).say(text)))).all((!facts.is_empty()).then(|| part("dl", "ot-us-print").all(facts)));
        let end = self.end(&mut extra);
        self.card("ot-us-pass")
            .add(house)
            .all(who.number.clone().map(|number| part("p", "ot-us-number").say(number)))
            .add(line)
            .all(self.details())
            .all(who.has("code").then(|| part("div", "ot-us-code").set("aria-hidden", "true").add(Kid::Draw(stripes(who.number.as_deref().unwrap_or_default())))))
            .all(extra.kids)
            .all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)))
            .all(self.foil())
    }

    fn quoted<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let who = self.who;
        let mut end = self.end(&mut extra);
        end.append(&mut extra.kids);
        let text = who.quote.clone().or_else(|| who.bio.clone()).unwrap_or_default();
        let line = part("div", "ot-us-line").add(self.seat([48.0, 48.0, 48.0, 56.0, 64.0])).add(part("div", "ot-us-head").all(self.head())).all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)));
        let rest = [self.deal(), self.tags(), self.stats(), self.links()];
        let root = self.card("ot-us-said");
        Part { tag: "figure", ..root }.add(part("blockquote", "").add(part("p", "").say(text))).add(Part { tag: "figcaption", ..line }).all(rest.into_iter().flatten())
    }

    fn simple<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let who = self.who;
        let mut end = self.end(&mut extra);
        end.append(&mut extra.kids);
        let author = self.as_name == "author";
        let head: Vec<Part<N>> = if author {
            let bits: Vec<String> = [self.line(), who.date.clone(), who.read.clone()].into_iter().flatten().collect();
            let mut line = part("p", crate::tw("ot-us-role", who.text_class.as_deref()));
            for (at, bit) in bits.iter().enumerate() {
                line = line.all((at > 0).then(|| part("span", "").set("aria-hidden", "true").say(" · "))).add(part("span", "").say(bit.clone()));
            }
            [Some(self.title()), self.sub(), (!bits.is_empty()).then_some(line)].into_iter().flatten().collect()
        } else {
            self.head()
        };
        let line = part("div", "ot-us-line").add(part("span", "ot-us-face").add(self.face(None))).add(part("div", "ot-us-head").all(head)).all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)));
        let root = self.dressed(part("div", self.plain_class("ot-us-simple")).set("data-as", self.as_name), true).add(line);
        if author {
            root.all(self.details())
        } else {
            root.all(self.contact()).all(self.details())
        }
    }

    fn node<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let who = self.who;
        let kids = std::mem::take(&mut extra.kids);
        let end = self.end(&mut extra);
        let count = who.reports.map(|count| count.get().max(0.0) as usize).unwrap_or(kids.len());
        let chip = if kids.is_empty() {
            (count > 0).then(|| part("span", "ot-us-count").set("role", "img").set("aria-label", format!("{count} reports")).add(mark(icons::users())).say(count.to_string()))
        } else {
            let input = part("input", "sr-only").set("type", "checkbox").set("checked", "").set("aria-label", format!("Show the {count} people who report to {}", self.name()));
            Some(part("label", "ot-us-count").add(input).say(count.to_string()).add(mark(icons::chevron_down())))
        };
        let details = self.details();
        let quiet = details.is_empty();
        let line = part("div", "ot-us-line").add(part("span", "ot-us-face").add(self.face(Some(who.look.pick([24.0, 28.0, 36.0, 40.0, 48.0]))))).add(part("div", "ot-us-head").all(self.head())).all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)));
        let card = self.card::<N>("ot-us-node").add(line).all((!quiet).then(|| part("div", "ot-us-body").all(details))).all(chip);
        if kids.is_empty() {
            return card;
        }
        let wide = match kids.len() {
            0..=2 => "s",
            3..=4 => "m",
            _ => "l",
        };
        let branch = part("ul", "ot-us-kids").all(kids.into_iter().map(|kid| part("li", "").add(kid)));
        let top = part("div", "ot-us-knot").add(Part { main: false, ..card }).add(branch);
        let tree = part("div", cx(&[&self.vars(), "ot-us-tree"])).set("data-w", wide).add(top);
        Part { main: true, ..tree }
    }

    fn lead<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let who = self.who;
        let mut end = self.end(&mut extra);
        end.append(&mut extra.kids);
        let place = who.rank.map(|rank| rank.get() as i64);
        let medal = place.map(|place| part("span", "ot-us-medal").set("data-at", place.to_string()).add(part("span", "sr-only").say("Place ")).say(place.to_string()));
        let moved = who.moved.map(|moved| {
            let moved = moved.get();
            let (way, icon, say) = if moved > 0.0 {
                ("up", Some(icons::arrow_up()), format!("up {}", number(moved)))
            } else if moved < 0.0 {
                ("down", Some(icons::arrow_down()), format!("down {}", number(-moved)))
            } else {
                ("same", None, "no change".to_string())
            };
            let far = if moved == 0.0 { "–".to_string() } else { number(moved.abs()) };
            part("span", "ot-us-moved").set("data-way", way).set("role", "img").set("aria-label", say).all(icon.map(mark)).say(far)
        });
        let score = who.score.as_ref().map(|score| part("b", "ot-us-score").all(rolled(score)));
        let share = who.share.map(|share| Kid::Draw(super::bits::bar((share.get().clamp(0.0, 1.0) * 100.0).round())));
        let head = part("div", "ot-us-head").all(self.head()).all(share);
        let px = who.px.unwrap_or_else(|| who.look.pick([24.0, 32.0, 40.0, 48.0, 56.0]));
        let line = part("div", "ot-us-line").all(medal).add(part("span", "ot-us-face").add(self.face(Some(px)))).add(head).all(moved).all(score).all((!end.is_empty()).then(|| part("div", "ot-us-end").all(end)));
        self.dressed(part("div", self.plain_class("ot-us-simple")).set("data-as", "lead"), true).add(line).all(self.details())
    }

    fn row<N>(&self, mut extra: Extra<N>) -> Part<N> {
        let who = self.who;
        let kind = self.as_name;
        let switch = self.live.and_then(|live| live.switch(self));
        let mut end = self.end(&mut extra);
        if switch.is_none() {
            end.append(&mut extra.kids);
        }
        let details = self.details::<N>();
        let form = self.live.and_then(|live| live.form(who));
        let palette = if details.is_empty() && self.live.is_none() && who.message.is_none() && !who.floats() { String::new() } else { self.vars() };
        let linked = who.href.clone().filter(|_| !who.off());
        let split = linked.is_some() && (!end.is_empty() || !details.is_empty() || self.live.is_some());
        let center = kind == "stacked";
        let frame = match kind {
            "compact" => "group/user flex w-full min-w-0 max-w-full items-center",
            "reverse" => "group/user flex w-full min-w-0 max-w-full flex-row-reverse items-center text-end",
            "stacked" => "group/user flex w-full min-w-0 max-w-full flex-col items-center text-center",
            _ if details.is_empty() => "group/user flex w-full min-w-0 max-w-full items-center",
            _ => "group/user flex w-full min-w-0 max-w-full items-start",
        };
        let hit = linked.is_some() || switch.is_some();
        let class = who.look.finish(&cx(&[
            frame,
            who.look.pick(["gap-2", "gap-2.5", "gap-3", "gap-3.5", "gap-4"]),
            if hit { "-m-1.5 rounded-xl p-1.5 transition hover:bg-stone-900/[0.04] dark:hover:bg-white/[0.06]" } else { "" },
            if hit && !split { FOCUS_RING } else { "" },
            if split { "relative" } else { "" },
            &palette,
            if who.off() { "pointer-events-none opacity-50" } else { "" },
        ]));
        let text_size = who.look.pick(["text-[0.6875rem]", "text-xs", "text-[0.8125rem]", "text-sm", "text-base"]);
        let handle = who.at();
        let line = self.line();
        let beside = handle.clone().filter(|_| line.is_some());
        let below: Vec<String> = [line.or(handle), who.last_seen.clone()].into_iter().flatten().collect();
        let name = self.name();
        let chips = self.chips::<N>();
        let seal = self.seal();
        let lone = seal.is_none() && chips.is_empty() && beside.is_none() && !split;
        let name_class = |more: &str| {
            crate::tw(&cx(&[more, "font-semibold leading-tight text-stone-900 dark:text-white", who.look.pick(["text-xs", "text-sm", "text-sm", "text-base", "text-lg"])]), who.name_class.as_deref())
        };
        let title = if lone {
            part("p", name_class("truncate")).say(name)
        } else {
            let text = match (&linked, split) {
                (Some(href), true) => part("a", "truncate focus-visible:outline-none after:absolute after:inset-0 after:rounded-[inherit] after:focus-visible:outline-2 after:focus-visible:outline-current").set("href", href.clone()).say(name),
                _ => part("span", "truncate").say(name),
            };
            part("p", name_class(if center { "flex max-w-full min-w-0 items-center justify-center gap-1.5" } else { "flex min-w-0 items-center gap-1.5" })).add(text).all(seal).all(beside.map(|handle| part("span", cx(&["min-w-0 truncate font-normal", MUTED])).say(handle))).all(chips)
        };
        let title = if kind == "reverse" { ended(title) } else { title };
        let text = (!below.is_empty()).then(|| part("p", crate::tw(&cx(&["truncate leading-tight", MUTED, text_size]), who.text_class.as_deref())).say(below.join(" · ")));
        let wraps = matches!(kind, "row" | "reverse") && self.live.is_some() && !end.is_empty();
        let words_class = match kind {
            "compact" => "flex min-w-0 flex-1 items-baseline gap-2",
            "stacked" => "grid w-full min-w-0 justify-items-center gap-0.5",
            _ if wraps => "grid min-w-0 flex-[1_1_8rem] gap-0.5",
            _ => "grid min-w-0 flex-1 gap-0.5",
        };
        let class = if wraps { cx(&[&class, "flex-wrap gap-y-2"]) } else { class };
        let words = part("div", words_class);
        let words = match form {
            Some(form) => words.add(form),
            None => words.add(title).all(text),
        };
        let words = words.all((!details.is_empty()).then(|| part("div", cx(&["ot-us-rest", if center { "justify-items-center" } else { "" }])).all(details)));
        let small = if kind == "compact" && !who.look.sized && who.px.is_none() { Some(24.0) } else { None };
        let large = if center && who.px.is_none() { Some(who.look.pick([40.0, 48.0, 64.0, 80.0, 96.0])) } else { None };
        let face = self.face(small.or(large));
        let chevron = (kind == "mini").then(|| part("span", "ml-auto inline-flex shrink-0 opacity-60 [&_svg]:size-4").set("aria-hidden", "true").add(Kid::from(crate::Visual::from(if switch.is_some() || linked.is_none() { icons::chevrons_up_down() } else { icons::chevron_right() }))));
        let end_class = match kind {
            "stacked" => "mt-1 flex flex-wrap items-center justify-center gap-2",
            "reverse" => "mr-auto flex shrink-0 items-center gap-2",
            _ => "ml-auto flex shrink-0 items-center gap-2",
        };
        let end = (!end.is_empty()).then(|| part("div", cx(&[end_class, if split || self.live.is_some() { "relative z-10" } else { "" }])).all(end));
        let inside = [Some(face), Some(words), chevron, end];
        if let Some(switch) = switch {
            return switch.wrap(self, class, inside.into_iter().flatten().collect(), extra.kids);
        }
        let root = match linked.filter(|_| !split) {
            Some(href) => part("a", class).set("href", href),
            None => part("div", class),
        };
        self.dressed(root, true).all(inside.into_iter().flatten())
    }

    fn float<N>(&self, card: Part<N>, on: Option<N>) -> Part<N> {
        let who = self.who;
        let name = self.name();
        let plain = "ot-us-word";
        let tag = if who.href.is_some() { "a" } else { "button" };
        let trigger = |class: &str| part(tag, class).put("href", who.href.clone()).when(tag == "button", "type", "button");
        let trigger: Kid<N> = match on {
            Some(own) => Kid::Own(own),
            None if who.has("mention") => trigger("ot-us-word ot-us-at").say(who.shown.clone().or_else(|| who.at()).unwrap_or(name.clone())).into(),
            None if who.shown.is_some() => trigger(plain).say(who.shown.clone().unwrap_or_default()).into(),
            None => trigger(plain).add(self.face(Some(20.0))).add(part("span", "").say(name.clone())).into(),
        };
        let card = inline(card).set("role", "group").set("aria-label", format!("About {name}"));
        let class = who.look.finish(&cx(&[&self.vars(), "ot-us-hover"]));
        Part { main: true, ..part("span", class).add(trigger).add(part("span", "ot-us-float").add(Part { main: false, ..card })) }
    }

    fn bones<N>(&self) -> Part<N> {
        let bone = |class: &str| part("span", cx(&["block animate-pulse rounded-full bg-current/12 motion-reduce:animate-none", class]));
        let who = self.who;
        let label = |root: Part<N>| Part { main: true, ..root.set("role", "status").set("aria-label", format!("Loading {}", if who.name.is_some() { self.name() } else { "a person".into() })) };
        let lines = |class: &str| part("span", cx(&["grid flex-1 gap-2", class])).add(bone("h-3 w-32 max-w-full")).add(bone("h-2.5 w-20 max-w-full"));
        if !self.framed() {
            let disc = who.look.pick(["size-6", "size-8", "size-10", "size-12", "size-16"]);
            let (frame, words) = if self.as_name == "stacked" { ("flex w-full flex-col items-center", "justify-items-center") } else { ("flex w-full min-w-0 items-center", "") };
            return label(part("div", who.look.finish(&cx(&[frame, who.look.pick(["gap-2", "gap-2.5", "gap-3", "gap-3.5", "gap-4"])]))).add(bone(&cx(&["shrink-0", disc]))).add(lines(words)));
        }
        if matches!(self.as_name, "portrait" | "team" | "id") {
            let photo = part("span", "ot-us-frame").add(bone("absolute inset-0 rounded-none"));
            let root = if self.as_name == "portrait" { self.card("ot-us-tall").add(photo) } else { part("div", self.plain_class("ot-us-tile rounded-2xl [--us-r:15px]")).set("data-as", self.as_name).add(photo).add(part("span", "ot-us-cap").add(lines(""))) };
            return label(root);
        }
        let (_, unit) = self.unit([56.0, 64.0, 80.0, 96.0, 112.0]);
        let face = part("span", "ot-us-face").add(bone("size-(--us-u) rounded-full"));
        let center = self.has("center") && self.as_name == "profile";
        let top = part("div", "ot-us-top").add(face).all((!center).then(|| bone("ot-us-end h-8 w-24")));
        let body = part("div", "ot-us-body").add(lines("")).all(center.then(|| bone("ot-us-end h-8 w-24"))).add(bone("h-2.5 w-full")).add(bone("h-2.5 w-3/4"));
        let cover = (self.as_name == "profile").then(|| part("span", "ot-us-cover").set("data-cut", "round").add(bone("size-full rounded-none")));
        label(self.card(unit).all(cover).add(top).add(body))
    }
}

fn ended<N>(mut title: Part<N>) -> Part<N> {
    for (name, value) in &mut title.attrs {
        if *name == "class" {
            *value = value.replace("flex min-w-0", "flex min-w-0 justify-end");
        }
    }
    title
}

fn stripes(text: &str) -> String {
    let mut path = String::new();
    let mut at = 0;
    let mut seed = hash(text) | 1;
    while at < 196 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let (wide, gap) = (1 + (seed >> 6) % 4, 1 + (seed >> 11) % 3);
        path += &format!("M{at} 0h{wide}v40h-{wide}z");
        at += wide + gap;
    }
    format!("<svg viewBox=\"0 0 200 40\" preserveAspectRatio=\"none\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"{path}\"/></svg>")
}

pub(super) struct Switch<N> {
    pub id: String,
    pub panel: Part<N>,
}

impl<N> Switch<N> {
    fn wrap(self, stage: &Stage, class: String, inside: Vec<Part<N>>, kids: Vec<Kid<N>>) -> Part<N> {
        let label = format!("Switch account, now {}", stage.name());
        let door = part("button", cx(&[&class, "cursor-pointer text-start [anchor-name:--ot]"]))
            .set("type", "button")
            .set("popovertarget", self.id)
            .set("aria-haspopup", "dialog")
            .set("aria-label", label)
            .when(stage.who.off(), "disabled", "")
            .all(inside.into_iter().map(inline));
        let panel = self.panel.all((!kids.is_empty()).then(|| part("div", "ot-us-pop-foot").set("role", "group").set("aria-label", "More").all(kids)));
        stage.dressed(part("div", "relative flex w-full min-w-0 [anchor-scope:--ot]"), true).add(door).add(panel)
    }
}

pub(super) fn of_person(one: &Person) -> User<()> {
    let mut who = User::<()> { ..User::default() };
    who.name = Some(one.name.clone());
    who.text = one.text.clone();
    who.src = one.src.clone();
    who.art = one.art.clone();
    who.status = one.status.clone();
    who.look.color = one.color;
    who
}
