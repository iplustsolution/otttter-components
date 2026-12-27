use std::collections::BTreeSet;

use super::item::{pieces, InboxPairs, InboxRow, Known, KINDS};
use super::room::{spot, Bells, Bulk, Deed, Room, Rules, Sheet};
use super::words::Speech;
use crate::kit::many_css::hue;
use crate::kit::tick::inbox_css::{sheet, Wants, SHADE};
use crate::kit::tick::{part, Act, Kid, Part};
use crate::kit::when::{tongue, Word};
use crate::kit::Inbox;
use crate::look::{hash, initials};
use crate::{icons, Look, Radius, Size, Strs, Variant, Visual};

pub const SKINS: [&str; 7] = ["neon", "aurora", "terminal", "paper", "clay", "crystal", "holo"];

#[derive(Default)]
pub struct Slots<N> {
    pub trigger: Option<N>,
    pub footer: Option<N>,
    pub kids: Vec<N>,
}

#[derive(Clone, Default)]
pub struct Kit {
    pub rules: Rules,
    pub look: Look,
    pub uid: String,
    pub id: String,
    pub live: bool,
    pub reads: bool,
    pub remember: Option<String>,
    count: Option<usize>,
    title: String,
    label: String,
    icon: Option<Visual>,
    empty: Option<String>,
    error: Option<String>,
    offline: bool,
    loading: bool,
    more: bool,
    tall: Option<f64>,
    read_word: Option<String>,
    trigger_class: Option<String>,
    panel_class: Option<String>,
    list_class: Option<String>,
    row_class: Option<String>,
}

fn act(deed: Deed) -> Act {
    Act::Inbox(deed)
}

fn icon<N>(draw: icons::Icon) -> Kid<N> {
    Kid::Draw(draw.to_string())
}

fn pic<N>(class: &str, seen: Visual) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(seen)
}

fn button<N>(class: &str, deed: Deed) -> Part<N> {
    part("button", class).set("type", "button").on("click", act(deed))
}

fn tool<N>(name: &str, draw: icons::Icon, deed: Deed) -> Part<N> {
    button("ot-in-tool", deed).set("aria-label", name).add(icon(draw))
}

fn percent(share: f64) -> String {
    format!("{:.0}", share.clamp(0.0, 100.0))
}

pub fn face<N>(name: &str, src: Option<&str>, class: &str) -> Part<N> {
    let tint = hash(name);
    let made = part("span", class).set("aria-hidden", "true").set("data-tint", ((tint ^ tint >> 13 ^ tint >> 24) % 8).to_string()).add(part("span", "").say(initials(name)));
    match src {
        Some(src) => made.add(part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async").set("draggable", "false")),
        None => made,
    }
}

fn channel(name: &str) -> icons::Icon {
    match name {
        "email" => icons::mail(),
        "push" => icons::smartphone(),
        "sms" => icons::message_circle(),
        "slack" | "chat" => icons::message_square(),
        _ => icons::bell(),
    }
}

pub struct Seen<'a> {
    pub speech: &'a Speech,
    pub room: &'a Room,
    pub kit: Option<&'a Kit>,
    pub press: bool,
}

pub struct Lone<N> {
    pub press: bool,
    pub own: Option<N>,
    pub kids: Vec<N>,
    pub face: Option<N>,
}

impl Seen<'_> {
    fn sentence<N>(&self, row: &InboxRow) -> Vec<Kid<N>> {
        let strong = |text: &str| Kid::Part(part("b", "").say(text));
        let who = row.who();
        let mut out = Vec::new();
        if !who.is_empty() {
            out.push(strong(who));
            match row.others() {
                0 => {}
                1 => out.push(Kid::Text(format!(" {}", self.speech.say("other")))),
                more => out.push(Kid::Text(format!(" {}", self.speech.count("others", more)))),
            }
            out.push(Kid::Text(" ".into()));
        }
        let parts = pieces(&row.title);
        let alone = who.is_empty() && parts.iter().all(|(bold, _)| !bold);
        out.extend(parts.into_iter().map(|(bold, text)| if bold || alone { strong(text) } else { Kid::Text(text.into()) }));
        out
    }

    fn portrait<N>(&self, row: &InboxRow) -> Part<N> {
        let who = row.who();
        let mark = row.mark();
        let mut out = part("span", "ot-in-face");
        let second = row.people.get(1).map(String::as_str).or_else(|| row.inside.iter().map(|inner| inner.from.as_str()).find(|name| *name != who && !name.is_empty()));
        if who.is_empty() {
            return match mark {
                Some(mark) => out.add(pic("ot-in-tile", mark)),
                None => out.add(pic("ot-in-tile", Visual::from(icons::bell()))),
            };
        }
        out = match second {
            Some(second) => out.set("data-two", "").add(face(second, None, "ot-in-who")).add(face(who, row.avatar.as_deref(), "ot-in-who")),
            None => out.add(face(who, row.avatar.as_deref(), "ot-in-who")),
        };
        match mark {
            Some(mark) => out.add(pic("ot-in-kind", mark)),
            None => out,
        }
    }

    fn acts<N>(&self, row: &InboxRow, own: Option<N>) -> Option<Part<N>> {
        let wired = self.kit.is_some_and(|kit| kit.live);
        if let Some(answer) = &row.answer {
            return Some(part("p", "ot-in-answer").key("answer").add(pic("", Visual::from(icons::check()))).add(part("span", "").say(answer)));
        }
        let mut out = part("div", "ot-in-acts").key("acts");
        let mut any = own.is_some();
        for (at, one) in row.acts.iter().enumerate() {
            let armed = self.room.armed.as_ref().is_some_and(|(id, way)| *id == row.id && *way == at);
            let words = if armed { one.asks.clone().unwrap_or_else(|| self.speech.say("sure")) } else { one.name.clone() };
            let class = if at == 0 && !one.quiet && !one.danger { "ot-in-press ot-in-first" } else { "ot-in-press" };
            let made = match &one.href {
                Some(address) => part("a", class).set("href", address),
                None if wired => part("button", class).set("type", "button"),
                None => continue,
            };
            let made = if wired { made.on("click", act(Deed::Act(row.id.clone(), at))) } else { made };
            out = out.add(made.when(one.danger, "data-danger", "").when(armed, "data-armed", "").say(words));
            any = true;
        }
        if wired && row.reply {
            let on = self.room.reply.as_ref().is_some_and(|(id, _)| *id == row.id);
            out = out.add(button("ot-in-press", Deed::Reply(row.id.clone())).set("aria-expanded", on.to_string()).say(self.speech.say("reply")));
            any = true;
        }
        any.then(|| out.all(own.map(Kid::Own)))
    }

    fn writing<N>(&self, row: &InboxRow) -> Option<Part<N>> {
        let (_, draft) = self.room.reply.as_ref().filter(|(id, _)| *id == row.id)?;
        let kit = self.kit?;
        let name = format!("{} {}", self.speech.say("reply"), row.who());
        Some(
            part("div", "ot-in-write")
                .key("write")
                .add(
                    part("textarea", "")
                        .set("id", format!("{}-write", kit.uid))
                        .set("rows", "1")
                        .set("maxlength", "4000")
                        .set("aria-label", name.trim())
                        .set("placeholder", name.trim())
                        .on("input", act(Deed::Write))
                        .on("keydown", act(Deed::WriteKey(row.id.clone())))
                        .set("value", draft),
                )
                .add(button("ot-in-send", Deed::Send(row.id.clone())).set("aria-label", self.speech.say("send")).when(draft.trim().is_empty(), "disabled", "").add(icon(icons::arrow_up()))),
        )
    }

    fn body<N>(&self, row: &InboxRow, own: Option<N>, kids: Vec<N>) -> Vec<Part<N>> {
        let mut out = Vec::new();
        if !row.text.is_empty() {
            out.push(part("p", "ot-in-text").say(&row.text));
        }
        if !row.quote.is_empty() {
            out.push(part("p", "ot-in-quote").say(&row.quote));
        }
        if let Some(code) = &row.code {
            out.push(part("code", "ot-in-code").say(code));
        }
        if let Some(src) = &row.image {
            out.push(part("span", "ot-in-shot").set("aria-hidden", "true").add(part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("draggable", "false")));
        }
        if !row.files.is_empty() {
            out.push(part("ul", "ot-in-files").set("role", "list").all(row.files.iter().map(|(name, size)| part("li", "").add(pic("", Visual::from(icons::paperclip()))).add(part("span", "").say(name)).add(part("small", "").say(size)))));
        }
        if let Some(share) = row.progress {
            let value = percent(share);
            out.push(
                part("div", "ot-in-load")
                    .add(part("span", "ot-in-bar").set("role", "progressbar").set("aria-valuemin", "0").set("aria-valuemax", "100").set("aria-valuenow", &value).set("aria-label", row.title.replace("**", "")).set("data-v", &value).add(part("i", "")))
                    .add(part("small", "").say(format!("{value}%"))),
            );
        }
        out.extend(kids.into_iter().map(|kid| part("div", "ot-in-slot").add(Kid::Own(kid))));
        out.extend(self.acts(row, own));
        out.extend(self.writing(row));
        out
    }

    fn main<N>(&self, row: &InboxRow, inner: bool) -> Part<N> {
        let wired = self.kit.filter(|kit| kit.live);
        let mut go = match (&row.href, wired) {
            (Some(address), _) => part("a", "ot-in-go").set("href", address),
            (None, Some(_)) => part("button", "ot-in-go").set("type", "button"),
            (None, None) if self.press => part("button", "ot-in-go").set("type", "button"),
            (None, None) => part("span", "ot-in-say"),
        };
        go.main = self.press;
        if let Some(kit) = wired {
            go = go.set("id", spot(&kit.uid, &row.id)).on("click", act(Deed::Open(row.id.clone())));
            if !inner && !row.inside.is_empty() {
                go = go.set("aria-expanded", self.room.folds.contains(&row.id).to_string());
            }
        }
        go = go.all(self.sentence(row));
        if row.unread {
            go = go.add(part("span", "ot-in-sr").say(format!(" ({})", self.speech.say("unread").to_lowercase())));
        }
        part("p", "ot-in-line").add(go)
    }

    fn side<N>(&self, row: &InboxRow) -> Part<N> {
        let age = self.room.age(row, self.speech);
        let mut out = part("span", "ot-in-side");
        if row.pinned {
            out = out.add(pic("ot-in-pin", Visual::from(icons::pin())));
        }
        if self.room.sleeps(row) {
            out = out.add(pic("ot-in-pin", Visual::from(icons::clock())));
        }
        if !age.is_empty() {
            let when = row.until.filter(|_| self.room.sleeps(row) && self.room.now > 0.0).map_or(age, |until| self.room.clock(until, self.speech));
            out = out.add(part("time", "ot-in-time").say(when));
        }
        out.add(part("i", "ot-in-dot").set("aria-hidden", "true"))
    }

    fn tools<N>(&self, kit: &Kit, row: &InboxRow) -> Part<N> {
        let (say, id) = (|name: &str| self.speech.say(name), &row.id);
        let opens = |sheet: Sheet, name: String, draw: icons::Icon, tail: &str| {
            let on = self.room.menu.as_ref().is_some_and(|(own, way)| own == id && *way == sheet);
            tool::<N>(&name, draw, Deed::Menu(id.clone(), sheet)).set("id", format!("{}-{tail}", spot(&kit.uid, id))).set("popovertarget", format!("{}-menu", kit.uid)).set("aria-haspopup", "menu").when(on, "data-on", "")
        };
        let tucked = row.archived || self.room.sleeps(row);
        let read = tool(&say(if row.unread { "read" } else { "unread_it" }), if row.unread { icons::check() } else { icons::circle_dot() }, Deed::Read(id.clone())).set("data-calm", "");
        let last = if tucked { tool(&say("restore"), icons::undo_2(), Deed::Restore(id.clone())) } else { tool(&say("archive"), icons::archive(), Deed::Archive(id.clone())) };
        part("span", "ot-in-tools").add(read).add(opens(Sheet::Snooze, say("snooze"), icons::clock(), "s").set("data-calm", "")).add(last.set("data-calm", "")).add(opens(Sheet::More, say("more"), icons::ellipsis(), "m"))
    }

    pub fn card<N>(&self, row: &InboxRow, own: Option<N>, kids: Vec<N>, face: Option<N>) -> Part<N> {
        let who = match face {
            Some(face) => part("span", "ot-in-face").add(Kid::Own(face)),
            None => self.portrait(row),
        };
        let main = part("div", "ot-in-main").add(self.main(row, false)).all(self.body(row, own, kids));
        part("div", "ot-in-card").set("data-hue", row.hue()).add(who).add(main).add(self.side(row))
    }

    fn row<N>(&self, kit: &Kit, row: &InboxRow) -> Part<N> {
        let room = self.room;
        let id = &row.id;
        let picked = room.picked.contains(id);
        let open = room.folds.contains(id);
        let out = room.leaving.iter().rev().find(|(own, ..)| own == id).map(|(_, side, _)| *side);
        let pull = room.pull.as_ref().filter(|pull| pull.id == *id);
        let mut card = self.card(row, None, Vec::new(), None);
        if kit.look.has("many") {
            let word = format!("{} {}", self.speech.count("picked", 1), row.who());
            let check = button("ot-in-check", Deed::Pick(id.clone())).set("role", "checkbox").set("aria-checked", picked.to_string()).set("aria-label", word.trim()).add(icon(icons::check()));
            if let Some(Kid::Part(face)) = card.kids.first_mut() {
                face.kids.push(Kid::Part(check));
            }
        }
        if !row.inside.is_empty() {
            card = card.add(button("ot-in-more", Deed::Fold(id.clone())).set("aria-expanded", open.to_string()).set("aria-label", self.speech.say("more")).say(row.inside.len().to_string()).add(icon(icons::chevron_down())));
        }
        card = card.add(self.tools(kit, row));
        let mut hold = part("div", "ot-in-hold");
        if let Some(pull) = pull.filter(|pull| pull.far) {
            let right = pull.by > 0.0;
            let (draw, word) = if right { (icons::check(), self.speech.say(if row.unread { "read" } else { "unread_it" })) } else { (icons::archive(), self.speech.say("archive")) };
            hold = hold.add(part("div", "ot-in-under").key("under").set("data-way", if right { "right" } else { "left" }).when(pull.by.abs() > 84.0, "data-sure", "").add(icon(draw)).add(part("span", "").say(word)));
        }
        hold = hold.add(card.key("card"));
        if !row.inside.is_empty() {
            let list = part("ul", "ot-in-inner").set("role", "list").all(row.inside.iter().map(|inner| {
                part("li", "").set("data-unread", inner.unread.to_string()).key(&inner.id).on("keydown", act(Deed::Key(inner.id.clone()))).add(face(inner.who(), inner.avatar.as_deref(), "ot-in-who")).add(part("div", "ot-in-main").add(self.main(inner, true)).all(self.body(inner, None, Vec::new()))).add(self.side(inner))
            }));
            hold = hold.add(part("div", "ot-in-nest").key("nest").when(!open, "inert", "").add(list));
        }
        let mut made = part("li", kit.row_class.as_deref().map_or_else(|| "ot-in-row".into(), |own| format!("ot-in-row {own}")))
            .key(id)
            .set("data-n", spot("", id))
            .set("data-unread", row.unread.to_string())
            .when(row.urgent, "data-urgent", "")
            .when(open, "data-open", "")
            .when(picked, "data-picked", "")
            .when(room.fresh.contains(id), "data-fresh", "")
            .when(pull.is_some(), "data-held", "")
            .when(pull.is_some_and(|pull| pull.far), "data-pull", "")
            .put("data-out", out.map(Into::into))
            .on("keydown", act(Deed::Key(id.clone())))
            .on("pointerdown", act(Deed::Grab(id.clone())));
        if pull.is_some() {
            made = made.on("pointermove", act(Deed::Drag)).on("pointerup", act(Deed::Let)).on("pointercancel", act(Deed::Lost));
        }
        made.add(hold)
    }
}

impl Kit {
    pub fn new<N>(mut p: Inbox<N>, uid: &str, live: bool) -> (Kit, Slots<N>) {
        let speech = Speech { lang: p.lang.take(), own: p.words.take().unwrap_or_default(), kinds: p.kinds.take().unwrap_or_default() };
        let given = p.tabs.take();
        let tabs = match given {
            Some(Strs(tabs)) => tabs.into_iter().map(|tab| tab.trim().to_lowercase()).collect(),
            None if p.look.has("tabs") => vec!["all".into(), "unread".into(), "mentions".into()],
            None => Vec::new(),
        };
        let channels = p.channels.take().map_or_else(|| vec![("app".to_string(), speech.say("app")), ("email".into(), speech.say("email")), ("push".into(), speech.say("push"))], |InboxPairs(own)| own);
        let quiet = p.quiet.take().and_then(|text| {
            let (from, to) = text.split_once('-')?;
            let minute = |text: &str| crate::kit::when::Time::read(text).map(|time| time.hour * 60 + time.minute);
            Some((minute(from)?, minute(to)?))
        });
        let label = p.label.take().unwrap_or_else(|| speech.say("name"));
        let id = p.look.id.clone().unwrap_or_else(|| format!("{uid}-panel"));
        let slots = Slots { trigger: p.trigger.take(), footer: p.footer.take(), kids: std::mem::take(&mut p.kids) };
        let bells = Bells {
            open: p.onopen.take(),
            read: p.onread.take(),
            act: p.onact.take(),
            reply: p.onreply.take(),
            archive: p.onarchive.take(),
            delete: p.ondelete.take(),
            snooze: p.onsnooze.take(),
            undo: p.onundo.take(),
            clear: p.onclear.take(),
            more: p.onmore.take(),
            retry: p.onretry.take(),
            settings: p.onsettings.take(),
            change: p.onchange.take(),
        };
        let kit = Kit {
            rules: Rules {
                uid: uid.into(),
                tabs,
                channels,
                quiet,
                priority: p.look.has("priority"),
                flat: p.look.has("flat"),
                more: p.more.unwrap_or(false),
                busy: p.loading.unwrap_or(false),
                bells,
                speech,
            },
            uid: uid.into(),
            id,
            live,
            reads: false,
            remember: p.remember.take(),
            count: p.count.map(|count| count.get().max(0.0) as usize),
            title: p.title.take().unwrap_or_else(|| label.clone()),
            label,
            icon: p.icon.take(),
            empty: p.empty.take(),
            error: p.error.take().filter(|error| !error.is_empty()),
            offline: p.offline.unwrap_or(false) || p.look.has("offline"),
            loading: p.loading.unwrap_or(false) || p.look.has("loading"),
            more: p.more.unwrap_or(false),
            tall: p.height.map(|height| height.get().clamp(160.0, 4_000.0)),
            read_word: p.read.take(),
            trigger_class: p.trigger_class.take(),
            panel_class: p.panel_class.take(),
            list_class: p.list_class.take(),
            row_class: p.row_class.take(),
            look: p.look,
        };
        (kit, slots)
    }

    pub fn floats(&self) -> bool {
        !self.look.has("inline")
    }

    pub fn lift(&self) -> String {
        format!("{}-lift", self.uid)
    }

    fn seen<'a>(&'a self, room: &'a Room) -> Seen<'a> {
        Seen { speech: &self.rules.speech, room, kit: Some(self), press: false }
    }

    pub fn number(&self, room: &Room, rows: &[InboxRow]) -> usize {
        self.count.unwrap_or_else(|| self.rules.unread(room, rows))
    }

    fn bell<N>(&self, room: &Room, number: usize, bound: bool) -> Part<N> {
        let say = |name: &str| self.rules.speech.say(name);
        let name = if number > 0 { format!("{}, {number} {}", self.label, say("unread").to_lowercase()) } else { self.label.clone() };
        let paused = room.paused();
        let mut mark = part("span", "ot-in-bell")
            .set("aria-hidden", "true")
            .put("data-ring", (room.ring > 0 && !paused).then(|| if room.ring % 2 == 0 { "b" } else { "a" }.to_string()))
            .add(part("span", "ot-in-swing").add(self.icon.clone().unwrap_or_else(|| Visual::from(if paused { icons::bell_off() } else { icons::bell() }))));
        let text = if number > 99 { "99+".into() } else { number.to_string() };
        let mut badge = part("span", "ot-in-num").set("data-none", (number == 0).to_string()).when(self.look.has("dot"), "data-dot", "");
        if !self.look.has("dot") {
            let digits = text.chars().rev().enumerate().collect::<Vec<_>>().into_iter().rev();
            badge = badge.all(digits.map(|(at, digit)| if digit.is_ascii_digit() { part("i", "ot-in-digit").key(format!("d{at}")).set("data-d", digit.to_string()) } else { part("i", "").key("plus").say(digit.to_string()) }));
        }
        mark = mark.add(badge);
        let wide = self.look.has("pill");
        let mut made = part("button", self.trigger(wide)).set("type", "button").set("id", format!("{}-bell", self.uid)).set("aria-label", name).set("aria-haspopup", "dialog").add(mark);
        if wide {
            made = made.add(part("span", "").say(&self.title));
        }
        if bound { made.set("aria-expanded", room.up.to_string()).on("click", act(Deed::Flip)) } else { made.set("popovertarget", &self.id) }
    }

    fn trigger(&self, wide: bool) -> String {
        let mut look = Look { variant: Some(self.look.variant_or(Variant::Ghost)), radius: Some(self.look.radius_or(Radius::Full)), ..self.look.clone() };
        look.class = self.trigger_class.clone();
        look.words = Vec::new();
        crate::kit::button::classes(&look, !wide, false)
    }

    fn head<N>(&self, room: &Room, rows: &[InboxRow], number: usize, bound: bool) -> Part<N> {
        let say = |name: &str| self.rules.speech.say(name);
        let mut out = part("header", "ot-in-head").key("head");
        if room.page {
            return out.set("data-page", "").add(tool(&say("back"), icons::arrow_left(), Deed::Page(false)).set("id", format!("{}-back", self.uid))).add(part("h2", "ot-in-title").set("id", format!("{}-name", self.uid)).say(say("settings")));
        }
        let mut title = part("h2", "ot-in-title").set("id", format!("{}-name", self.uid)).say(&self.title);
        if number > 0 {
            title = title.add(part("span", "ot-in-count").set("aria-hidden", "true").say(if number > 99 { "99+".into() } else { number.to_string() }));
        }
        out = out.add(title);
        let mut tools = part("div", "ot-in-row-tools");
        if self.live {
            let done = number == 0 && self.rules.done(room, rows).next().is_some();
            let word = self.read_word.clone().unwrap_or_else(|| say("read_all"));
            tools = tools.add(if done { tool(&say("archive_read"), icons::archive(), Deed::ArchiveRead) } else { tool(&word, icons::check_check(), Deed::ReadAll).when(number == 0, "disabled", "") });
            if self.look.has("search") {
                tools = tools.add(tool(&say("search"), icons::search(), Deed::Seek).set("aria-expanded", room.seek.to_string()));
            }
            if self.look.has("settings") {
                tools = tools.add(tool(&say("settings"), icons::settings_2(), Deed::Page(true)).set("id", format!("{}-set", self.uid)));
            }
        }
        if self.reads {
            let word = self.read_word.clone().unwrap_or_else(|| say("read_all"));
            let mut read = part("button", "ot-in-tool").set("type", "button").set("aria-label", word).when(number == 0, "disabled", "").add(icon(icons::check_check()));
            read.main = true;
            tools = tools.add(read);
        }
        if self.floats() {
            let shut = part("button", "ot-in-tool ot-in-shut").set("id", format!("{}-shut", self.uid)).set("type", "button").set("aria-label", say("close")).add(icon(icons::x()));
            tools = tools.add(if bound { shut.on("click", act(Deed::Close)) } else { shut.set("popovertarget", &self.id).set("popovertargetaction", "hide") });
        }
        out.add(tools)
    }

    fn tabs<N>(&self, room: &Room, rows: &[InboxRow]) -> Option<Part<N>> {
        if self.rules.tabs.len() < 2 || !self.live {
            return None;
        }
        let made = self.rules.tabs.iter().enumerate().map(|(at, tab)| {
            let on = at == room.tab;
            let word = match tab.as_str() {
                "all" | "unread" | "mentions" | "archived" | "snoozed" | "priority" => self.rules.speech.say(tab),
                kind => self.rules.speech.kind(kind),
            };
            let tally = self.rules.tally(room, rows, tab);
            let count = (tally > 0 && tab != "archived").then(|| part("small", "").say(if tally > 99 { "99+".into() } else { tally.to_string() }));
            button("ot-in-tab", Deed::Tab(at)).set("role", "tab").set("id", format!("{}-tab{at}", self.uid)).set("aria-selected", on.to_string()).set("aria-controls", format!("{}-list", self.uid)).set("tabindex", if on { "0" } else { "-1" }).on("keydown", act(Deed::TabKey(at))).say(word).all(count)
        });
        Some(part("div", "ot-in-tabs").key("tabs").set("role", "tablist").set("aria-label", &self.title).all(made.collect::<Vec<_>>()).add(part("i", "ot-in-glide").set("aria-hidden", "true")))
    }

    fn clear(&self) -> &'static str {
        tongue(self.rules.speech.lang.as_deref()).word(Word::Clear)
    }

    fn seek<N>(&self, room: &Room) -> Option<Part<N>> {
        let word = self.rules.speech.say("search");
        (self.live && room.seek).then(|| {
            part("div", "ot-in-seek").key("seek").add(icon(icons::search())).add(
                part("input", "").set("type", "search").set("id", format!("{}-find", self.uid)).set("aria-label", &word).set("placeholder", &word).set("autocomplete", "off").set("maxlength", "200").on("input", act(Deed::Find)).on("keydown", act(Deed::FindKey)).set("value", &room.find),
            ).all((!room.find.is_empty()).then(|| tool(self.clear(), icons::x(), Deed::Clear)))
        })
    }

    fn filters<N>(&self, room: &Room, rows: &[InboxRow]) -> Option<Part<N>> {
        if !self.live || !self.look.has("filter") || self.sums(room, rows) {
            return None;
        }
        let kinds: Vec<String> = self.rules.kinds(rows).into_iter().filter(|kind| rows.iter().any(|row| row.family() == kind && self.rules.base(room, row))).collect();
        if kinds.len() < 2 {
            return None;
        }
        let kinds = kinds.into_iter();
        let chips = kinds.map(|kind| {
            let on = room.only == kind;
            let hue = super::item::known(&kind).map_or("ink", |known| known.hue);
            let mark = super::item::known(&kind).map(|known| pic("", Visual::from((known.icon)())));
            button("ot-in-chip", Deed::Only(kind.clone())).key(&kind).set("aria-pressed", on.to_string()).set("data-hue", hue).all(mark).add(part("span", "").say(self.rules.speech.kind(&kind)))
        });
        Some(part("div", "ot-in-chips").key("chips").set("role", "group").set("aria-label", self.rules.speech.say("filter")).all(chips.collect::<Vec<_>>()))
    }

    fn sums(&self, room: &Room, rows: &[InboxRow]) -> bool {
        self.live && self.look.has("summary") && !room.away && room.tab == 0 && room.find.is_empty() && self.rules.unread(room, rows) > 2
    }

    fn summary<N>(&self, room: &Room, rows: &[InboxRow]) -> Option<Part<N>> {
        if !self.sums(room, rows) {
            return None;
        }
        let number = self.rules.unread(room, rows);
        let speech = &self.rules.speech;
        let waiting = rows.iter().filter(|row| row.waits() && self.rules.base(room, row)).count();
        let mut kinds: Vec<(usize, &'static Known)> = KINDS.iter().map(|kind| (rows.iter().filter(|row| row.unread && row.family() == kind.name && self.rules.base(room, row)).count(), kind)).filter(|(many, _)| *many > 0).collect();
        kinds.sort_by_key(|(many, _)| std::cmp::Reverse(*many));
        let mut line = speech.count("new", number);
        if waiting > 0 {
            line = format!("{line} · {}", speech.count("waiting", waiting));
        }
        let chips = kinds.into_iter().take(4).map(|(many, kind)| button("ot-in-chip", Deed::Only(kind.name.into())).set("aria-pressed", (room.only == kind.name).to_string()).set("data-hue", kind.hue).add(pic("", Visual::from((kind.icon)()))).add(part("span", "").say(speech.kind(kind.name))).add(part("small", "").say(many.to_string())));
        Some(
            part("section", "ot-in-sum")
                .key("sum")
                .add(part("div", "ot-in-sum-top").add(pic("ot-in-spark", Visual::from(icons::sparkles()))).add(part("div", "").add(part("h3", "").say(speech.say("away"))).add(part("p", "").say(line))).add(tool(&speech.say("close"), icons::x(), Deed::Away)))
                .add(part("div", "ot-in-chips").all(chips.collect::<Vec<_>>())),
        )
    }

    fn empty<N>(&self, room: &Room) -> Part<N> {
        let speech = &self.rules.speech;
        let sought = !room.find.is_empty() || !room.only.is_empty();
        let title = if sought { speech.say("nothing") } else { self.empty.clone().unwrap_or_else(|| speech.say("empty")) };
        let mut out = part("div", "ot-in-empty").key("empty").set("data-seek", sought.to_string()).add(Kid::Draw(if sought { DESERT } else { CALM }.into())).add(part("p", "ot-in-empty-title").say(title));
        if sought {
            out = out.add(button("ot-in-press", Deed::Wipe).say(self.clear()));
        } else if self.empty.is_none() {
            out = out.add(part("p", "ot-in-text").say(speech.say("empty_text")));
        }
        out
    }

    fn bones<N>(&self) -> Part<N> {
        let one = |wide: &str| part::<N>("div", "ot-in-bone").set("data-w", wide).add(part("i", "")).add(part("span", "").add(part("b", "")).add(part("b", "")));
        part("div", "ot-in-bones").key("bones").set("role", "status").add(part("span", "ot-in-sr").say(self.rules.speech.say("loading"))).all(["l", "s", "m", "l", "s"].map(one))
    }

    fn list<N>(&self, room: &Room, rows: &[InboxRow], kids: Vec<N>) -> Part<N> {
        let speech = &self.rules.speech;
        let seen = self.seen(room);
        let mut out = part("div", crate::tw("ot-in-list", self.list_class.as_deref())).key(format!("list {} {}", room.tab, room.turn)).set("id", format!("{}-list", self.uid));
        if self.live {
            out = out.set("tabindex", "-1");
            out = out.on("scroll", act(Deed::Scroll));
        }
        if self.rules.tabs.len() > 1 && self.live {
            out = out.set("role", "tabpanel").set("aria-labelledby", format!("{}-tab{}", self.uid, room.tab));
        }
        if self.loading && rows.is_empty() {
            return out.set("aria-busy", "true").add(self.bones());
        }
        if let Some(error) = &self.error {
            let mut fault = part("div", "ot-in-empty").key("fault").set("role", "alert").add(Kid::Draw(TORN.into())).add(part("p", "ot-in-empty-title").say(speech.say("failed"))).add(part("p", "ot-in-text").say(error));
            if self.live {
                fault = fault.add(button("ot-in-press ot-in-first", Deed::Retry).say(speech.say("retry")));
            }
            return out.add(fault);
        }
        if !room.held.is_empty() {
            out = out.add(part("div", "ot-in-new").key("new").add(button("", Deed::Admit).add(icon(icons::arrow_up())).add(part("span", "").say(speech.count("new", room.held.len())))));
        }
        out = out.all(self.summary(room, rows));
        let none = kids.is_empty();
        if !none {
            out = out.add(part("div", "ot-in-group").key("own").set("role", "list").all(kids.into_iter().map(Kid::Own)));
        }
        let board = self.rules.board(room, rows);
        if board.is_empty() && none {
            out = out.add(self.empty(room));
        }
        for (name, list) in board {
            let mut group = part("section", "ot-in-group").key(format!("g{name}"));
            if !name.is_empty() {
                let id = format!("{}-g-{name}", self.uid);
                group = group.set("aria-labelledby", &id).set("data-group", name).add(part("h3", "ot-in-when").set("id", id).say(speech.say(name)));
            }
            out = out.add(group.add(part("ul", "").set("role", "list").all(list.into_iter().map(|row| seen.row(self, row)))));
        }
        if self.more && self.live {
            let near = part("span", "ot-in-near").key(format!("near {}", rows.len())).set("aria-hidden", "true").on("animationstart", act(Deed::More));
            let mut foot = part("div", "ot-in-old").key("old").add(button("ot-in-press", Deed::More).when(self.loading, "aria-disabled", "true").say(speech.say(if self.loading { "loading" } else { "older" })));
            if self.look.has("endless") && !self.loading {
                foot = foot.add(near);
            }
            out = out.add(foot);
        }
        out
    }

    fn switch<N>(&self, on: bool, name: &str, deed: Deed) -> Part<N> {
        button("ot-in-switch", deed).set("role", "switch").set("aria-checked", on.to_string()).set("aria-label", name).add(part("i", ""))
    }

    fn settings<N>(&self, room: &Room, rows: &[InboxRow]) -> Part<N> {
        let speech = &self.rules.speech;
        let say = |name: &str| speech.say(name);
        let line = |draw: icons::Icon, name: String, note: Option<String>, on: bool, deed: Deed| {
            let words = part("span", "").say(&name).all(note.map(|note| part::<N>("small", "").say(note)));
            part("li", "").add(pic("ot-in-ico", Visual::from(draw))).add(words).add(self.switch(on, &name, deed))
        };
        let paused = room.prefs.paused.filter(|_| room.paused()).map(|until| say("paused").replace("{t}", &room.clock(until, speech)));
        let top = part("ul", "ot-in-ways")
            .set("role", "list")
            .add(line(icons::moon(), say("pause"), paused.clone(), paused.is_some(), Deed::Pause))
            .add(line(icons::volume_2(), say("sound"), None, room.prefs.sound, Deed::Sound))
            .add(line(icons::monitor(), say("desktop"), room.refused.then(|| say("blocked")), room.prefs.desktop, Deed::Desktop));
        let heads = part("tr", "").add(part("td", "")).all(self.rules.channels.iter().map(|(way, name)| part("th", "").set("scope", "col").add(pic("ot-in-ico", Visual::from(channel(way)))).add(part("span", "").say(name))));
        let lines = self.rules.kinds(rows).into_iter().map(|kind| {
            let name = speech.kind(&kind);
            let known = super::item::known(&kind);
            let mark = known.map_or_else(icons::bell, |known| (known.icon)());
            let cells: Vec<Part<N>> = self.rules.channels.iter().map(|(way, word)| part("td", "").add(self.switch(room.prefs.allows(&kind, way), &format!("{name}, {word}"), Deed::Switch(kind.clone(), way.clone())))).collect();
            part("tr", "").key(&kind).add(part("th", "").set("scope", "row").set("data-hue", known.map_or("ink", |known| known.hue)).add(pic("ot-in-ico", Visual::from(mark))).add(part("span", "").say(name))).all(cells)
        });
        let table = part("table", "ot-in-table").set("aria-label", say("settings")).add(part("thead", "").add(heads)).add(part("tbody", "").all(lines.collect::<Vec<_>>()));
        part("div", "ot-in-list ot-in-set").key("set").add(top).add(table)
    }

    fn menu<N>(&self, room: &Room, rows: &[InboxRow]) -> Part<N> {
        let speech = &self.rules.speech;
        let id = format!("{}-menu", self.uid);
        let mut items: Vec<(icons::Icon, String, Option<String>, Deed, bool)> = Vec::new();
        let sheet = room.menu.clone();
        let row = sheet.as_ref().and_then(|(id, _)| super::room::find(rows, id));
        match (&sheet, row) {
            (Some((_, Sheet::More)), Some(row)) => {
                let own = row.id.clone();
                items.push((if row.unread { icons::check() } else { icons::circle_dot() }, speech.say(if row.unread { "read" } else { "unread_it" }), Some("U".into()), Deed::Read(own.clone()), false));
                items.push((if row.pinned { icons::pin_off() } else { icons::pin() }, speech.say(if row.pinned { "unpin" } else { "pin" }), Some("P".into()), Deed::Pin(own.clone()), false));
                if row.archived || room.sleeps(row) {
                    items.push((icons::undo_2(), speech.say("restore"), None, Deed::Restore(own.clone()), false));
                } else {
                    items.push((icons::archive(), speech.say("archive"), Some("E".into()), Deed::Archive(own.clone()), false));
                }
                items.push((icons::clock(), speech.say("snooze"), Some("S".into()), Deed::Menu(own.clone(), Sheet::Snooze), false));
                items.push((icons::bell_off(), speech.say("mute").replace("{k}", &speech.kind(row.family())), None, Deed::Mute(row.family().into()), false));
                items.push((icons::trash(), speech.say("delete"), Some("#".into()), Deed::Delete(own), true));
            }
            (Some((_, Sheet::Snooze | Sheet::Bulk)), _) if room.now > 0.0 => {
                for (at, (name, until)) in room.sleeps_until().into_iter().enumerate() {
                    let draw = match name {
                        "evening" => icons::moon(),
                        "in_hour" => icons::clock(),
                        "tomorrow" => icons::sun(),
                        _ => icons::calendar(),
                    };
                    items.push((draw, speech.say(name), Some(room.clock(until, speech)), Deed::Snooze(at), false));
                }
            }
            _ => {}
        }
        let many = items.len();
        let name = speech.say(if matches!(sheet, Some((_, Sheet::More)) | None) { "more" } else { "remind" });
        let made = items.into_iter().enumerate().map(|(at, (draw, word, tail, deed, danger))| {
            let deeper = matches!(deed, Deed::Menu(..));
            let made = button("ot-in-item", deed).set("role", "menuitem").set("id", format!("{}-menu{at}", self.uid));
            if deeper { made.set("aria-haspopup", "menu") } else { made.set("popovertarget", &id).set("popovertargetaction", "hide") }
                .when(at == 0, "autofocus", "")
                .when(danger, "data-danger", "")
                .on("keydown", act(Deed::MenuKey(at, many)))
                .add(icon(draw))
                .add(part("span", "").say(word))
                .all(tail.map(|tail| part("small", "").set("aria-hidden", "true").say(tail)))
        });
        part("div", "ot-in-menu").key("menu").set("popover", "auto").set("role", "menu").set("aria-label", name).all(made.collect::<Vec<_>>()).set("id", &id)
    }

    fn foot<N>(&self, room: &Room, footer: Option<N>) -> Vec<Part<N>> {
        let speech = &self.rules.speech;
        let mut out = Vec::new();
        if !room.picked.is_empty() {
            let on = room.menu.as_ref().is_some_and(|(_, way)| *way == Sheet::Bulk);
            out.push(
                part("div", "ot-in-bar-foot")
                    .key("bulk")
                    .set("role", "toolbar")
                    .set("aria-label", speech.count("picked", room.picked.len()))
                    .add(tool(&speech.say("close"), icons::x(), Deed::PickNone))
                    .add(part("span", "ot-in-bar-words").say(speech.count("picked", room.picked.len())))
                    .add(tool(&speech.say("read"), icons::check_check(), Deed::Bulk(Bulk::Read)))
                    .add(tool(&speech.say("snooze"), icons::clock(), Deed::Menu(String::new(), Sheet::Bulk)).set("popovertarget", format!("{}-menu", self.uid)).set("aria-haspopup", "menu").when(on, "data-on", ""))
                    .add(tool(&speech.say("archive"), icons::archive(), Deed::Bulk(Bulk::Archive)))
                    .add(tool(&speech.say("delete"), icons::trash(), Deed::Bulk(Bulk::Delete)).set("data-danger", "")),
            );
        } else if let Some(undo) = &room.undo {
            out.push(
                part("div", "ot-in-bar-foot ot-in-undo")
                    .key(format!("undo {}", undo.mark))
                    .when(room.rests, "data-rest", "")
                    .on("pointerenter", act(Deed::Rest(true)))
                    .on("pointerleave", act(Deed::Rest(false)))
                    .on("focusin", act(Deed::Rest(true)))
                    .on("focusout", act(Deed::Rest(false)))
                    .add(part("span", "ot-in-bar-words").say(&undo.words))
                    .add(button("ot-in-press", Deed::Undo).say(speech.say("undo")))
                    .add(part("i", "ot-in-fuse").set("aria-hidden", "true")),
            );
        }
        if let Some(footer) = footer {
            out.push(part("div", "ot-in-foot").key("foot").add(Kid::Own(footer)));
        }
        if self.live && self.look.has("hints") {
            let keys = [("J", "ArrowDown"), ("K", "ArrowUp"), ("E", "archive"), ("U", "read"), ("S", "snooze"), ("Z", "undo")];
            out.push(part("div", "ot-in-keys").key("keys").set("role", "group").set("aria-label", speech.say("keys")).all(keys.map(|(key, word)| part("span", "").add(part("kbd", "").say(key)).add(match word {
                "ArrowDown" => icon(icons::arrow_down()),
                "ArrowUp" => icon(icons::arrow_up()),
                word => Kid::Text(speech.say(word)),
            }))));
        }
        out
    }

    fn words(&self) -> String {
        let mut out: Vec<&str> = SKINS.into_iter().filter(|skin| self.look.has(skin)).collect();
        if self.look.variant == Some(Variant::Glass) {
            out.push("glass");
        }
        if self.look.has("dense") || self.look.sized && matches!(self.look.size, Size::Xs | Size::Sm) {
            out.push("dense");
        }
        out.join(" ")
    }

    pub fn draw<N>(&self, room: &Room, rows: &[InboxRow], slots: Slots<N>, bound: bool) -> Part<N> {
        let speech = &self.rules.speech;
        let number = self.number(room, rows);
        let form = ["inline", "drawer", "corner"].into_iter().find(|word| self.look.has(word)).unwrap_or("pop");
        let place = match form {
            "drawer" => if self.look.has("start") || self.look.has("left") { "left" } else { "right" },
            "corner" => if self.look.has("start") || self.look.has("left") { "left" } else { "right" },
            _ if self.look.has("top") => if self.look.has("start") { "top-start" } else if self.look.has("center") { "top" } else { "top-end" },
            _ if self.look.has("start") => "start",
            _ if self.look.has("center") => "center",
            _ => "end",
        };
        let paper = |class: &str| format!("{class} {SHADE}");
        let panel_class = crate::tw(&paper("ot-in-panel"), self.panel_class.as_deref());
        let mut panel = part("div", panel_class)
            .key("panel")
            .set("data-form", form)
            .set("data-place", place)
            .set("data-skin", self.words())
            .when(tongue(speech.lang.as_deref()).rtl(), "dir", "rtl")
            .set("aria-labelledby", format!("{}-name", self.uid));
        panel = if self.floats() {
            panel.set("id", &self.id).set("popover", if bound { "manual" } else { "auto" }).set("role", "dialog").set("tabindex", "-1").set("autofocus", "")
        } else {
            panel.set("role", "region")
        };
        if self.live {
            panel = panel.on("keydown", act(Deed::Root));
            if self.floats() {
                panel = panel.on("toggle", act(Deed::Toggled));
            }
        }
        if self.floats() && self.live {
            let grip = part("span", "ot-in-grip").key("grip").set("aria-hidden", "true").on("pointerdown", act(Deed::Hold));
            panel = panel.add(if room.slide.is_some() { grip.on("pointermove", act(Deed::Slide)).on("pointerup", act(Deed::Drop)).on("pointercancel", act(Deed::Lost)) } else { grip });
        }
        panel = panel.add(self.head(room, rows, number, bound));
        if room.page {
            panel = panel.add(self.settings(room, rows));
        } else {
            panel = panel.all(self.seek(room)).all(self.tabs(room, rows)).all(self.filters(room, rows));
            if self.offline {
                panel = panel.add(part("p", "ot-in-off").key("off").set("role", "status").add(icon(icons::wifi_off())).add(part("span", "").say(speech.say("offline"))));
            }
            panel = panel.add(self.list(room, rows, slots.kids)).all(self.foot(room, slots.footer));
        }
        if self.live {
            panel = panel.add(self.menu(room, rows));
        }
        let mut root = part("div", self.look.finish(&format!("ot-in ot-in-{} {SHADE}", self.uid))).set("data-form", form);
        root.main = !self.reads;
        root = root.add(part("style", "").key("sheet").add(Kid::Text(self.sheet(rows)))).add(part("style", "").key("live").add(Kid::Text(self.moving(room))));
        if self.floats() {
            if bound {
                let lift = part("button", "").key("lift").set("type", "button").set("id", self.lift()).set("hidden", "").set("popovertarget", &self.id).set("popovertargetaction", "toggle");
                root = root.add(lift);
                if room.up {
                    root = root.add(part("div", "ot-in-veil").key("veil").set("aria-hidden", "true").on("click", act(Deed::Close)));
                }
            }
            root = root.add(match slots.trigger {
                Some(own) => part("span", "ot-in-own").key("bell").add(Kid::Own(own)),
                None => self.bell(room, number, bound).key("bell"),
            });
        }
        if self.live {
            let said = (!room.said.1.is_empty()).then(|| part::<N>("span", "").key(room.said.0.to_string()).say(&room.said.1));
            root = root.add(part("p", "ot-in-sr").key("said").set("role", "status").set("aria-live", "polite").set("aria-atomic", "true").all(said));
        }
        root.add(panel)
    }

    fn sheet(&self, rows: &[InboxRow]) -> String {
        let mut hues: BTreeSet<&'static str> = BTreeSet::from(["ink"]);
        let mut shares = BTreeSet::new();
        let mut each = |row: &InboxRow| {
            hues.insert(row.hue());
            shares.extend(row.progress.map(percent));
        };
        for row in rows {
            each(row);
            row.inside.iter().for_each(&mut each);
        }
        if self.live && self.look.has("settings") {
            hues.extend(self.rules.speech.kinds.0.iter().filter_map(|(kind, _)| super::item::known(kind)).map(|kind| kind.hue));
        }
        let mut own = String::new();
        if let Some(tall) = self.tall {
            own = format!(".ot-in-{} .ot-in-panel{{--in-tall:{tall}px}}", self.uid);
        }
        let skins = SKINS.into_iter().filter(|skin| self.look.has(skin)).chain((self.look.variant == Some(Variant::Glass)).then_some("glass"));
        let accent = self.look.color.filter(|color| *color != crate::Color::Default).map(|color| format!(".ot-in-{} .ot-in-panel{{{};--in-sw:var(--in-af);--in-sk:#fff}}", self.uid, crate::kit::tick::inbox_css::accent(hue(color)))).unwrap_or_default();
        sheet(&Wants { panel: true, live: self.live, skip: &[], hues: &hues, shares: &shares, skins: &skins.collect::<Vec<_>>() }) + &own + &accent
    }

    fn moving(&self, room: &Room) -> String {
        if let Some((_, by, _)) = room.slide.filter(|(_, by, _)| *by > 0.0) {
            return format!(".ot-in-{} .ot-in-panel[popover]:popover-open{{translate:0 {by:.0}px;transition:none}}", self.uid);
        }
        match room.pull.as_ref().filter(|pull| pull.far) {
            Some(pull) => format!(".ot-in-{} .ot-in-row[data-n=\"{}\"]{{--in-by:{:.0}px}}", self.uid, spot("", &pull.id), pull.by),
            None => String::new(),
        }
    }
}

pub fn alone<N>(row: &InboxRow, look: &Look, speech: &Speech, lone: Lone<N>) -> Part<N> {
    let room = Room::default();
    let seen = Seen { speech, room: &room, kit: None, press: lone.press };
    let mut hues = BTreeSet::from(["ink"]);
    hues.insert(row.hue());
    let shares: BTreeSet<String> = row.progress.map(percent).into_iter().collect();
    let skip: Vec<&'static str> = [
        (row.quote.is_empty(), ".ot-in-quote"),
        (row.code.is_none(), ".ot-in-code"),
        (row.image.is_none(), ".ot-in-shot"),
        (row.progress.is_none(), ".ot-in-load"),
        (row.answer.is_none(), ".ot-in-answer"),
        (!row.urgent, "[data-urgent]"),
        (!row.who().is_empty(), ".ot-in-tile"),
        (row.who().is_empty(), ".ot-in-who"),
        (row.others() == 0, ".ot-in-face[data-two]"),
        (true, ".ot-in-press"),
        (true, ".ot-in-files"),
    ]
    .into_iter()
    .filter(|(out, _)| *out)
    .map(|(_, class)| class)
    .collect();
    let sheet = sheet(&Wants { panel: false, live: false, skip: &skip, hues: &hues, shares: &shares, skins: &[] });
    let root = part("div", look.finish(&format!("ot-in-row ot-in-lone {SHADE}"))).set("role", "listitem").set("data-unread", row.unread.to_string()).when(row.urgent, "data-urgent", "").put("id", look.id.clone());
    root.add(part("div", "ot-in-hold").add(part("style", "").add(Kid::Text(sheet))).add(seen.card(row, lone.own, lone.kids, lone.face)))
}

const CALM: &str = r#"<svg class="ot-in-art" viewBox="0 0 160 104" fill="none" aria-hidden="true"><ellipse cx="80" cy="96" rx="46" ry="5" class="ot-in-a1"/><g class="ot-in-a-bell"><path d="M80 18c-15 0-25 11-25 26v13c0 5-2 9-6 13-2 2-1 6 3 6h56c4 0 5-4 3-6-4-4-6-8-6-13V44c0-15-10-26-25-26z" class="ot-in-a2"/><path d="M62 45c0-10 6-18 14-20" class="ot-in-a3"/><path d="M73 77a7 7 0 0 0 14 0z" class="ot-in-a4"/><circle cx="80" cy="16" r="4" class="ot-in-a4"/></g><g class="ot-in-a-tick"><circle cx="107" cy="67" r="14" class="ot-in-a5"/><path d="m101 67 4.500 4.500 8.500-9" class="ot-in-a6"/></g><path d="M32 34h9M36.500 29.500v9M124 24h7M127.500 20.500v7M24 62h.01M137 50h.01" class="ot-in-a7"/></svg>"#;
const DESERT: &str = r#"<svg class="ot-in-art" viewBox="0 0 160 104" fill="none" aria-hidden="true"><ellipse cx="80" cy="96" rx="46" ry="5" class="ot-in-a1"/><rect x="38" y="24" width="70" height="17" rx="8.500" class="ot-in-a2"/><rect x="44" y="47" width="58" height="17" rx="8.500" class="ot-in-a2"/><rect x="50" y="70" width="44" height="15" rx="7.500" class="ot-in-a2"/><circle cx="101" cy="55" r="17" class="ot-in-a8"/><path d="m113 68 10 10" class="ot-in-a9"/></svg>"#;
const TORN: &str = r#"<svg class="ot-in-art" viewBox="0 0 160 104" fill="none" aria-hidden="true"><ellipse cx="80" cy="96" rx="46" ry="5" class="ot-in-a1"/><path d="M56 78c-11 0-19-7-19-17s8-17 18-17c3-12 12-20 25-20 14 0 24 9 26 22 9 1 16 7 16 16s-7 16-17 16z" class="ot-in-a2"/><path d="m84 40-10 16h12l-9 17" class="ot-in-a9"/></svg>"#;
