use super::bits::{mark, tick, Stage};
use super::crew;
use super::view::{draw, dress, of_person, Switch};
use super::{span, Held, User};
use crate::kit::cx;
use crate::kit::entry::Tell;
use crate::kit::form::{POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::tick::folk::Person;
use crate::kit::tick::{button, part, Act, Ask, Deeds, Engine, Kid, Mind, Part, Press, Slots};
use crate::{icons, Visual};
use std::rc::Rc;

const REGRET: u32 = 6000;
const COOL: u32 = 1600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Follow,
    Connect,
    Invite,
    Select,
    Pick,
    Account,
    Role,
    Mute,
    Block,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Turn(What),
    Set(What, String),
    Calm,
    Wave,
    Copy(String, String),
    Cool(u32),
    Edit,
    Name,
    Text,
    EditKey,
    Save,
    Cancel,
    Remove,
    Undo,
    Bury(u32),
    Step(What, usize),
    Crew(crew::Deed),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub held: Vec<(What, String)>,
    pub fresh: bool,
    pub waves: u32,
    pub copied: Option<String>,
    pub mark: u32,
    pub edit: Option<(String, String)>,
    pub saved: Option<((String, String), (String, String))>,
    pub gone: Option<u32>,
    pub buried: bool,
    pub crew: crew::Mood,
}

pub struct Kit {
    pub p: User<()>,
    id: String,
}

pub(super) struct Live<'a> {
    pub kit: &'a Kit,
    pub mind: &'a Mind,
    pub value: &'a str,
}

pub fn bell<T: Held + 'static>(tell: impl Fn(T) + 'static) -> Tell {
    Rc::new(move |text: String| tell(T::hear(&text)))
}

impl Kit {
    pub fn new<N>(p: User<N>, uid: &str) -> (Kit, Slots<N>) {
        let (p, slots) = p.split();
        let id = p.look.id.clone().unwrap_or_else(|| format!("user-{uid}"));
        (Kit { p, id }, slots)
    }

    fn does(&self, what: What) -> bool {
        match what {
            What::Follow => self.p.has("follow"),
            What::Connect => self.p.has("connect"),
            What::Invite => self.p.has("invite"),
            What::Select => self.p.has("select"),
            What::Pick => self.p.has("pick"),
            What::Account => self.p.accounts.is_some(),
            What::Role => self.p.role_menu.is_some(),
            What::Mute => self.p.has("mute"),
            What::Block => self.p.has("block"),
        }
    }

    fn main(&self) -> Option<What> {
        [What::Follow, What::Connect, What::Invite, What::Select, What::Pick, What::Account, What::Role, What::Mute, What::Block].into_iter().find(|what| self.does(*what))
    }

    fn read(&self, mind: &Mind, value: &str, what: What) -> String {
        let now = if self.main() == Some(what) { Some(value.to_string()) } else { mind.user.held.iter().find(|(held, _)| *held == what).map(|(_, now)| now.clone()) };
        let now = now.unwrap_or_default();
        match what {
            What::Role if now.is_empty() => self.p.role.clone().or_else(|| self.p.role_menu.as_ref().and_then(|roles| roles.0.first()).map(|(role, _)| role.clone())).unwrap_or_default(),
            What::Account if now.is_empty() => self.p.accounts.as_ref().and_then(|all| all.0.first()).map(|one| one.name.clone()).unwrap_or_default(),
            _ => now,
        }
    }

    fn write(&self, mind: &mut Mind, what: What, new: String, deeds: &mut Deeds<String>) {
        let own = match what {
            What::Role => self.p.onrole.clone(),
            What::Mute => self.p.onmute.clone(),
            What::Block => self.p.onblock.clone(),
            _ => None,
        };
        let main = self.main() == Some(what);
        for tell in [own, self.p.change.clone().filter(|_| main)].into_iter().flatten() {
            let new = new.clone();
            deeds.call(move || tell(new));
        }
        if main {
            deeds.value = Some(new);
        } else {
            mind.user.held.retain(|(held, _)| *held != what);
            mind.user.held.push((what, new));
        }
    }

    fn next(&self, mind: &mut Mind) -> u32 {
        mind.user.mark = mind.user.mark.wrapping_add(1);
        mind.user.mark
    }

    fn shown(&self, mind: &Mind) -> (String, String) {
        let given = (self.p.who(), self.p.text.clone().or_else(|| self.p.role.clone()).unwrap_or_default());
        match &mind.user.saved {
            Some((old, new)) if *old == given => new.clone(),
            _ => given,
        }
    }

    fn save(&self, mind: &mut Mind, deeds: &mut Deeds<String>) {
        let Some((name, text)) = mind.user.edit.clone() else { return };
        let (name, text) = (name.trim().to_string(), text.trim().to_string());
        if name.is_empty() {
            mind.said = "A name is needed".into();
            deeds.focus = Some(format!("{}-name", self.id));
            return;
        }
        let given = (self.p.who(), self.p.text.clone().or_else(|| self.p.role.clone()).unwrap_or_default());
        mind.user.edit = None;
        mind.user.saved = Some((given, (name.clone(), text.clone())));
        mind.said = format!("Saved {name}");
        deeds.focus = Some(format!("{}-edit", self.id));
        if let Some(tell) = self.p.onsave.clone() {
            deeds.call(move || tell(name, text));
        }
    }

    fn turn(&self, mind: &mut Mind, value: &str, what: What, deeds: &mut Deeds<String>) {
        let name = self.p.who();
        let now = self.read(mind, value, what);
        let (new, said) = match (what, now.as_str()) {
            (What::Connect, "") => ("pending", format!("Asked {name} to connect")),
            (What::Connect, "pending") => ("", "Request withdrawn".to_string()),
            (What::Connect, _) => ("", format!("Not connected with {name} any more")),
            (What::Follow, "") => ("yes", format!("Following {name}")),
            (What::Follow, _) => ("", format!("Not following {name} any more")),
            (What::Mute, "") => ("yes", format!("{name} is muted")),
            (What::Mute, _) => ("", format!("{name} is not muted")),
            (What::Block, "") => ("yes", format!("{name} is blocked")),
            (What::Block, _) => ("", format!("{name} is not blocked")),
            (What::Pick, _) => (name.as_str(), String::new()),
            (_, "") => ("yes", String::new()),
            _ => ("", String::new()),
        };
        let new = new.to_string();
        mind.said = said;
        mind.user.fresh = true;
        deeds.tone = Some(if new.is_empty() { 440.0 } else { 660.0 });
        self.write(mind, what, new, deeds);
    }

    fn choices(&self, what: What) -> Vec<String> {
        match what {
            What::Role => self.p.role_menu.iter().flat_map(|roles| &roles.0).map(|(role, _)| role.clone()).collect(),
            What::Account => self.p.accounts.iter().flat_map(|all| &all.0).map(|one| one.name.clone()).collect(),
            _ => Vec::new(),
        }
    }

    fn list_id(&self, what: What) -> String {
        format!("{}-{}", self.id, if what == What::Role { "role" } else { "account" })
    }
}

pub(super) fn stepped(key: &str, at: usize, count: usize) -> Option<usize> {
    let last = count.saturating_sub(1);
    Some(match key {
        "ArrowDown" | "ArrowRight" => if at >= last { 0 } else { at + 1 },
        "ArrowUp" | "ArrowLeft" => if at == 0 { last } else { at - 1 },
        "Home" => 0,
        "End" => last,
        _ => return None,
    })
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let mut deeds = Deeds::default();
        let Act::User(deed) = act else { return deeds };
        if self.p.off() && !matches!(deed, Deed::Cool(_) | Deed::Bury(_)) {
            return deeds;
        }
        match deed {
            Deed::Turn(what) => self.turn(mind, value, *what, &mut deeds),
            Deed::Set(What::Invite, answer) => {
                mind.said = match answer.as_str() {
                    "accepted" => format!("Accepted {}", self.p.who()),
                    "declined" => format!("Declined {}", self.p.who()),
                    _ => "Open again".into(),
                };
                let tell = match answer.as_str() {
                    "accepted" => self.p.onaccept.clone(),
                    "declined" => self.p.ondecline.clone(),
                    _ => None,
                };
                if let Some(tell) = tell {
                    deeds.call(move || tell());
                }
                self.write(mind, What::Invite, answer.clone(), &mut deeds);
            }
            Deed::Set(what, new) => {
                if self.read(mind, value, *what) != *new {
                    mind.said = if *what == What::Role { format!("{} is now {new}", self.p.who()) } else { format!("Switched to {new}") };
                    self.write(mind, *what, new.clone(), &mut deeds);
                }
            }
            Deed::Calm => mind.user.fresh = false,
            Deed::Wave => {
                mind.user.waves = mind.user.waves.wrapping_add(1);
                mind.said = format!("You waved at {}", self.p.who());
                deeds.tone = Some(720.0);
                if let Some(tell) = self.p.onwave.clone() {
                    deeds.call(move || tell());
                }
            }
            Deed::Copy(key, text) => {
                mind.user.copied = Some(key.clone());
                mind.said = format!("Copied {text}");
                let mark = self.next(mind);
                deeds.later.push((COOL, Act::User(Deed::Cool(mark))));
                deeds.ask = Some(Ask::Copy(text.clone()));
            }
            Deed::Cool(mark) => {
                if *mark == mind.user.mark {
                    mind.user.copied = None;
                }
            }
            Deed::Edit => {
                mind.user.edit = Some(self.shown(mind));
                deeds.focus = Some(format!("{}-name", self.id));
            }
            Deed::Name => {
                if let Some((name, _)) = &mut mind.user.edit {
                    *name = press.value.clone();
                }
            }
            Deed::Text => {
                if let Some((_, text)) = &mut mind.user.edit {
                    *text = press.value.clone();
                }
            }
            Deed::EditKey => match press.key.as_str() {
                "Enter" => self.save(mind, &mut deeds),
                "Escape" => {
                    mind.user.edit = None;
                    deeds.focus = Some(format!("{}-edit", self.id));
                }
                _ => {}
            },
            Deed::Save => self.save(mind, &mut deeds),
            Deed::Cancel => {
                mind.user.edit = None;
                deeds.focus = Some(format!("{}-edit", self.id));
            }
            Deed::Remove => {
                let mark = self.next(mind);
                mind.user.gone = Some(mark);
                mind.said = format!("Removed {}", self.p.who());
                deeds.focus = Some(format!("{}-undo", self.id));
                deeds.later.push((REGRET, Act::User(Deed::Bury(mark))));
            }
            Deed::Undo => {
                mind.user.gone = None;
                mind.said = format!("{} is back", self.p.who());
            }
            Deed::Bury(mark) => {
                if mind.user.gone == Some(*mark) {
                    mind.user.buried = true;
                    if let Some(tell) = self.p.onremove.clone() {
                        deeds.call(move || tell());
                    }
                }
            }
            Deed::Step(what, at) => {
                if let Some(next) = stepped(&press.key, *at, self.choices(*what).len()) {
                    deeds.focus = Some(format!("{}-{next}", self.list_id(*what)));
                }
            }
            Deed::Crew(_) => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        let live = Live { kit: self, mind, value };
        dress(draw(&self.p, Some(&live), slots.into()))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        None
    }

    fn save(&self, _: &Mind, value: &String) -> String {
        value.clone()
    }

    fn load(&self, _: &mut Mind, text: &str) -> String {
        text.into()
    }

    fn feels(&self) -> (bool, bool) {
        (self.p.has("haptic"), self.p.has("sound"))
    }
}

pub(super) struct Turn<'a> {
    pub act: Act,
    pub on: bool,
    pub fresh: bool,
    pub label: String,
    pub words: [&'a str; 3],
    pub loud: bool,
}

pub(super) fn turner<N>(turn: Turn, icon: icons::Icon) -> Part<N> {
    let word = |at: usize, name: &str, sign: Kid<N>| part("span", "ot-us-lab").set("data-for", name).set("aria-hidden", "true").add(sign).add(span("", turn.words[at]));
    button("ot-us-btn ot-us-turn", turn.act.clone())
        .set("data-kind", if turn.on || !turn.loud { "line" } else { "fill" })
        .set("aria-pressed", turn.on.to_string())
        .set("aria-label", turn.label.clone())
        .when(turn.on, "data-on", "true")
        .when(turn.fresh, "data-fresh", "true")
        .add(word(0, "off", mark(icon).into()))
        .add(word(1, "on", tick()))
        .add(word(2, "undo", Kid::Text(String::new())))
}

pub(super) fn role_menu<N>(id: &str, who: &str, now: &str, roles: &[(String, String)], pick: &dyn Fn(String) -> Act, step: &dyn Fn(usize) -> Act, extra: Option<Part<N>>) -> Part<N> {
    let Some(place) = roles.iter().position(|(role, _)| role == now) else {
        return span("ot-us-fixed", now);
    };
    let door = part("button", "ot-us-btn [anchor-name:--ot]")
        .set("type", "button")
        .set("data-kind", "quiet")
        .set("popovertarget", id)
        .set("aria-haspopup", "menu")
        .set("aria-label", format!("Role of {who}: {now}"))
        .add(span("", now))
        .add(mark(icons::chevron_down()));
    let rows = roles.iter().enumerate().map(|(at, (role, text))| {
        button("ot-us-option", pick(role.clone()))
            .set("id", format!("{id}-{at}"))
            .set("role", "menuitemradio")
            .set("aria-checked", (at == place).to_string())
            .set("popovertarget", id)
            .set("popovertargetaction", "hide")
            .when(at == place, "autofocus", "")
            .on("keydown", step(at))
            .add(part("span", "").add(part("b", "").say(role.clone())).all((!text.is_empty()).then(|| span("ot-us-dim", text.clone()))))
            .add(tick())
    });
    let panel = part("div", cx(&["ot-us-pop", POP_CARD, POP_MOTION, POP_SURFACE])).set("id", id).set("popover", "auto").set("role", "menu").set("aria-label", format!("Role of {who}")).all(rows).all(extra);
    part("span", "ot-us-hold").add(door).add(panel)
}

pub(super) fn farewell<N>(id: String, name: &str, act: Act) -> Part<N> {
    let ring = "<svg viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.500\" aria-hidden=\"true\"><circle cx=\"10\" cy=\"10\" r=\"7.500\"/></svg>";
    part("p", "ot-us-bye").add(part("span", "ot-us-text").say("Removed ").add(part("b", "").say(name))).add(button("ot-us-btn", act).set("id", id).set("data-kind", "line").add(Kid::Draw(ring.into())).add(span("", "Undo")))
}

impl Live<'_> {
    fn read(&self, what: What) -> String {
        self.kit.read(self.mind, self.value, what)
    }

    pub fn on(&self, what: What) -> bool {
        self.kit.does(what) && !self.read(what).is_empty()
    }

    pub fn invites(&self) -> bool {
        self.kit.does(What::Invite)
    }

    pub fn blocked(&self) -> bool {
        self.on(What::Block)
    }

    pub fn chosen(&self) -> bool {
        self.on(What::Select) || (self.kit.does(What::Pick) && self.read(What::Pick) == self.kit.p.who())
    }

    pub fn copied(&self, key: &str) -> bool {
        self.mind.user.copied.as_deref() == Some(key)
    }

    pub fn buried(&self) -> bool {
        self.mind.user.buried
    }

    pub fn account(&self) -> Option<&Person> {
        let now = self.kit.p.accounts.as_ref().map(|_| self.read(What::Account))?;
        self.kit.p.accounts.as_ref()?.0.iter().find(|one| one.name == now)
    }

    pub fn name(&self) -> String {
        self.account().map_or_else(|| self.kit.shown(self.mind).0, |one| one.name.clone())
    }

    pub fn text(&self) -> Option<String> {
        if let Some(account) = self.account() {
            return account.text.clone();
        }
        match &self.mind.user.saved {
            Some(_) => Some(self.kit.shown(self.mind).1),
            None => self.kit.p.text.clone(),
        }
    }

    pub fn voice<N>(&self) -> Part<N> {
        part("span", "sr-only").key("said").set("role", "status").say(self.mind.said.clone())
    }

    pub fn farewell<N>(&self, name: String) -> Option<Part<N>> {
        self.mind.user.gone.map(|_| farewell(format!("{}-undo", self.kit.id), &name, Act::User(Deed::Undo)))
    }

    pub fn choice<N>(&self, who: &User<()>) -> Vec<Part<N>> {
        let what = if self.kit.does(What::Select) {
            What::Select
        } else if self.kit.does(What::Pick) {
            What::Pick
        } else {
            return Vec::new();
        };
        let on = self.chosen();
        let input = part("input", "ot-us-hit")
            .set("type", if what == What::Pick { "radio" } else { "checkbox" })
            .set("aria-label", who.who())
            .put("name", who.field.clone())
            .when(who.field.is_some(), "value", &who.value.clone().unwrap_or_else(|| who.who()))
            .when(on, "checked", "")
            .when(who.off(), "disabled", "")
            .on("change", Act::User(Deed::Turn(what)));
        vec![input, part("span", "ot-us-check").set("aria-hidden", "true").set("data-round", (what == What::Pick).to_string()).add(tick())]
    }

    pub fn form<N>(&self, who: &User<()>) -> Option<Part<N>> {
        let (name, text) = self.mind.user.edit.clone()?;
        let field = |id: &str, label: &str, value: String, deed: Deed| {
            part("input", "ot-us-input").set("id", format!("{}-{id}", self.kit.id)).set("type", "text").set("form", "").set("aria-label", label).set("value", value).set("autocomplete", "off").on("input", Act::User(deed)).on("keydown", Act::User(Deed::EditKey))
        };
        let tools = part("span", "ot-us-end")
            .add(button("ot-us-btn", Act::User(Deed::Save)).set("data-kind", "fill").say("Save"))
            .add(button("ot-us-btn", Act::User(Deed::Cancel)).set("data-kind", "line").say("Cancel"));
        Some(part("div", "ot-us-form").set("role", "group").set("aria-label", format!("Edit {}", who.who())).add(field("name", "Name", name, Deed::Name)).add(field("text", "Role", text, Deed::Text)).add(tools))
    }

    pub fn buttons<N>(&self, stage: &Stage) -> Vec<Part<N>> {
        let p = &self.kit.p;
        let name = self.name();
        let off = p.off();
        let mut out: Vec<Part<N>> = Vec::new();
        if self.blocked() {
            out.push(button("ot-us-btn", Act::User(Deed::Turn(What::Block))).set("data-kind", "line").set("aria-label", format!("Unblock {name}")).add(mark(icons::ban())).add(span("", "Unblock")));
            return out;
        }
        let turn = |what: What, on: bool, label: String, words: [&str; 3], icon: icons::Icon| {
            let part = turner(Turn { act: Act::User(Deed::Turn(what)), on, fresh: self.mind.user.fresh, label, words, loud: true }, icon);
            part.on("pointerout", Act::User(Deed::Calm)).when(off, "disabled", "")
        };
        if self.invites() {
            let answer = self.read(What::Invite);
            let set = |to: &str| Act::User(Deed::Set(What::Invite, to.into()));
            if answer.is_empty() {
                out.push(button("ot-us-btn", set("accepted")).set("data-kind", "fill").set("aria-label", format!("Accept {name}")).when(off, "disabled", "").say("Accept"));
                out.push(button("ot-us-btn", set("declined")).set("data-kind", "line").set("aria-label", format!("Decline {name}")).when(off, "disabled", "").say("Decline"));
            } else {
                let good = answer == "accepted";
                out.push(part("span", "ot-us-answer").key(answer).set("data-good", good.to_string()).all(good.then(tick)).say(if good { "Accepted" } else { "Declined" }));
                out.push(button("ot-us-btn", set("")).set("data-kind", "quiet").say("Undo"));
            }
        }
        if p.has("follow") {
            out.push(turn(What::Follow, self.on(What::Follow), format!("Follow {name}"), ["Follow", "Following", "Unfollow"], icons::plus()));
        }
        if p.has("connect") {
            let now = self.read(What::Connect);
            let words = if now == "pending" { ["Connect", "Pending", "Withdraw"] } else { ["Connect", "Connected", "Disconnect"] };
            let label = if now == "pending" { format!("Connection with {name} is pending") } else { format!("Connect with {name}") };
            out.push(turn(What::Connect, !now.is_empty(), label, words, icons::user_plus()).set("data-now", if now.is_empty() { "none" } else { &now }));
        }
        if p.has("wave") || p.wave.is_some() {
            let waves = self.mind.user.waves;
            let sign = p.wave.clone().filter(|sign| !sign.trim().is_empty()).unwrap_or_else(|| "👋".into());
            let hand = part("span", "ot-us-hand").set("aria-hidden", "true").set("data-beat", match waves { 0 => "none", odd if odd % 2 == 1 => "a", _ => "b" }).say(sign);
            out.push(button("ot-us-btn", Act::User(Deed::Wave)).set("data-kind", "line").set("aria-label", format!("Wave at {name}")).when(off, "disabled", "").add(hand).add(span("", if waves == 0 { "Wave" } else { "Waved" })));
        }
        if let Some(roles) = &p.role_menu {
            let id = self.kit.list_id(What::Role);
            out.push(role_menu(&id, &name, &self.read(What::Role), &roles.0, &|role| Act::User(Deed::Set(What::Role, role)), &|at| Act::User(Deed::Step(What::Role, at)), None));
        }
        let small = |label: String, deed: Deed, icon: icons::Icon| button("ot-us-round", Act::User(deed)).set("title", label.clone()).set("aria-label", label).when(off, "disabled", "").add(Kid::from(Visual::from(icon)));
        if p.has("mute") {
            let on = self.on(What::Mute);
            out.push(small(format!("Mute {name}"), Deed::Turn(What::Mute), if on { icons::bell_off() } else { icons::bell() }).set("aria-pressed", on.to_string()));
        }
        if p.has("block") {
            out.push(small(format!("Block {name}"), Deed::Turn(What::Block), icons::ban()));
        }
        if p.has("edit") && self.mind.user.edit.is_none() {
            out.push(small(format!("Edit {name}"), Deed::Edit, icons::pencil()).set("id", format!("{}-edit", self.kit.id)));
        }
        if p.has("remove") {
            out.push(small(format!("Remove {name}"), Deed::Remove, icons::x()));
        }
        if stage.as_name == "mini" && p.accounts.is_some() {
            out.clear();
        }
        out
    }

    pub fn switch<N>(&self, stage: &Stage) -> Option<Switch<N>> {
        let all = &self.kit.p.accounts.as_ref()?.0;
        let id = self.kit.list_id(What::Account);
        let now = self.read(What::Account);
        let size = stage.who.look.size;
        let rows = all.iter().enumerate().map(|(at, one)| {
            let mut who = of_person(one);
            who.look.size = size;
            let on = one.name == now;
            let face = Stage { who: &who, live: None, as_name: "row" }.face::<N>(Some(32.0));
            button("ot-us-option", Act::User(Deed::Set(What::Account, one.name.clone())))
                .set("id", format!("{id}-{at}"))
                .set("role", "menuitemradio")
                .set("aria-checked", on.to_string())
                .set("popovertarget", id.clone())
                .set("popovertargetaction", "hide")
                .when(on, "autofocus", "")
                .on("keydown", Act::User(Deed::Step(What::Account, at)))
                .add(face)
                .add(part("span", "").add(part("b", "").say(one.name.clone())).all(one.text.clone().map(|text| span("ot-us-dim", text))))
                .add(tick())
        });
        let list = part("div", "grid").set("role", "menu").set("aria-label", "Accounts").all(rows);
        let panel = part("div", cx(&["ot-us-pop", POP_CARD, POP_MOTION, POP_SURFACE])).set("id", id.clone()).set("popover", "auto").set("role", "dialog").set("aria-label", "Switch account").add(list);
        Some(Switch { id, panel })
    }
}
