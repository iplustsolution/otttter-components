use super::{glyph, Dot, Glyph, Mine, Now, Say, Saver, SHAPES};
use crate::kit::entry::Tell;
use crate::kit::form::{step, POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::presence::presence;
use crate::kit::tick::dot_css::{sheet, OUTER};
use crate::kit::tick::{part, Act, Deeds, Engine, Kid, Mind, Part, Press, Slots};
use crate::kit::{cx, Pairs};
use crate::{icons, Look, Strs, Variant};

const USUAL: [&str; 5] = ["online", "away", "busy", "dnd", "offline"];
const TIMES: [&str; 4] = ["30 min", "1 hour", "4 hours", "1 day"];

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Pick(usize),
    Key(usize),
    Type,
    Wipe,
    Kept,
    Ready(usize),
    Time(usize),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub at: Option<usize>,
}

pub struct Kit {
    look: Look,
    texts: Option<Pairs>,
    options: Vec<String>,
    times: Vec<String>,
    ready: Vec<String>,
    label: Option<String>,
    placeholder: Option<String>,
    name: Option<String>,
    remember: Option<String>,
    panel_class: Option<String>,
    label_class: Option<String>,
    left: u32,
    change: Option<Tell>,
    saved: Option<Saver>,
    id: String,
}

pub fn minutes(text: &str) -> u32 {
    let text = text.trim().to_ascii_lowercase();
    let digits: String = text.chars().take_while(|letter| letter.is_ascii_digit() || *letter == '.').collect();
    let count: f64 = digits.parse().unwrap_or(0.0);
    let each = match text[digits.len()..].trim_start().chars().next() {
        Some('h') => 60.0,
        Some('d') => 1440.0,
        Some('w') => 10_080.0,
        _ => 1.0,
    };
    (count * each).round() as u32
}

impl<N> Dot<N> {
    pub fn first(&self) -> String {
        self.options.as_ref().and_then(|all| all.get(0)).unwrap_or(USUAL[0]).into()
    }
}

impl Kit {
    pub fn new<N>(mut p: Dot<N>, uid: &str) -> (Kit, Slots<N>) {
        let kids = std::mem::take(&mut p.kids);
        let list = |all: Option<Strs>, usual: &[&str]| all.map_or_else(|| usual.iter().map(ToString::to_string).collect(), |all| all.0);
        let kit = Kit {
            id: p.look.id_with("status", uid),
            texts: p.texts,
            options: list(p.options, &USUAL),
            times: list(p.times, &TIMES),
            ready: list(p.messages, &[]),
            label: p.label,
            placeholder: p.placeholder,
            name: p.name,
            remember: p.remember,
            panel_class: p.panel_class,
            label_class: p.label_class,
            left: p.now.map_or(0, |left| left.get() as u32),
            change: p.change,
            saved: p.saved,
            look: p.look,
        };
        (kit, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn words(&self) -> Say<'_> {
        Say(&self.texts)
    }

    fn title(&self) -> String {
        self.label.clone().unwrap_or_else(|| self.words().word("set status", "Set your status"))
    }

    fn given<'a>(&'a self, status: &'a str) -> &'a str {
        if status.trim().is_empty() {
            self.options.first().map_or(USUAL[0], String::as_str)
        } else {
            status
        }
    }

    fn at(&self, status: &str) -> Option<usize> {
        let status = self.given(status);
        let same = |one: &String| one.eq_ignore_ascii_case(status) || presence(one).is_some_and(|one| presence(status) == Some(one));
        self.options.iter().position(same)
    }

    fn now(&self, status: &str) -> Now {
        self.words().state(self.given(status))
    }

    fn sign<N>(&self, now: &Now, size: &str) -> Part<N> {
        match now.glyph {
            Glyph::Shape(_) => glyph(now, now.color.tone(), size),
            _ => part("span", ""),
        }
    }

    fn wide(&self) -> bool {
        self.look.has("message") || self.look.has("timed") || !self.ready.is_empty()
    }

    fn writes(&self) -> bool {
        self.look.has("message") || !self.ready.is_empty()
    }

    fn lasting(&self) -> String {
        self.clears(self.left)
    }

    fn clears(&self, wait: u32) -> String {
        self.words().fill("clears", "Clears in {}", self.words().stretch(wait))
    }

    fn tell(&self, deeds: &mut Deeds<Mine>, mine: &Mine) {
        if let Some(saved) = self.saved.clone() {
            let mine = mine.clone();
            deeds.call(move || saved(&mine));
        }
    }

    fn message<N>(&self, value: &Mine) -> Part<N> {
        let words = self.words();
        let title = words.word("message", "Message");
        let mut write = part("div", "ot-dt-write").add(
            part("input", "")
                .set("type", "text")
                .set("id", format!("{}-text", self.id))
                .set("aria-label", title.clone())
                .set("placeholder", self.placeholder.clone().unwrap_or_else(|| words.word("placeholder", "What is happening?")))
                .set("maxlength", "80")
                .set("autocomplete", "off")
                .set("form", "")
                .set("value", value.message.clone())
                .on("input", Act::Dot(Deed::Type))
                .on("change", Act::Dot(Deed::Kept)),
        );
        if !value.message.is_empty() {
            write = write.add(
                part("button", "ot-dt-wipe").key("wipe").set("type", "button").set("aria-label", words.word("clear message", "Clear the message")).on("click", Act::Dot(Deed::Wipe)).add(Kid::Draw(icons::x().to_string())),
            );
        }
        let chips = (!self.ready.is_empty()).then(|| {
            part("div", "ot-dt-chips").all(self.ready.iter().enumerate().map(|(at, text)| {
                part("button", "ot-dt-chip").set("type", "button").set("aria-pressed", (value.message == *text).to_string()).on("click", Act::Dot(Deed::Ready(at))).say(text.clone())
            }))
        });
        part("div", "ot-dt-part").add(part("span", "").set("aria-hidden", "true").say(title)).add(write).all(chips)
    }

    fn timing<N>(&self, value: &Mine) -> Part<N> {
        let words = self.words();
        let title = words.word("clear after", "Clear after");
        let chip = |at: usize, text: String, on: bool| part("button", "ot-dt-chip").set("type", "button").set("aria-pressed", on.to_string()).on("click", Act::Dot(Deed::Time(at))).say(text);
        let never = chip(0, words.word("never", "Never"), value.minutes == 0);
        let more = self.times.iter().enumerate().map(|(at, text)| chip(at + 1, text.clone(), value.minutes > 0 && value.minutes == minutes(text)));
        part("div", "ot-dt-part").add(part("span", "").set("aria-hidden", "true").say(title.clone())).add(part("div", "ot-dt-chips").set("role", "group").set("aria-label", title).add(never).all(more))
    }

    fn set<N>(&self, mind: &Mind, value: &Mine) -> Part<N> {
        let chosen = self.at(&value.status);
        let stop = mind.dot.at.or(chosen).unwrap_or(0);
        let closes = !self.wide();
        let rows = self.options.iter().enumerate().map(|(at, option)| {
            let now = self.now(option);
            let mut row = part("button", "ot-dt-one")
                .set("type", "button")
                .set("id", format!("{}-{at}", self.id))
                .set("role", "radio")
                .set("aria-checked", (chosen == Some(at)).to_string())
                .set("tabindex", if stop == at { "0" } else { "-1" })
                .when(chosen.unwrap_or(0) == at, "autofocus", "")
                .on("click", Act::Dot(Deed::Pick(at)))
                .on("keydown", Act::Dot(Deed::Key(at)));
            if closes {
                row = row.set("popovertarget", self.pop()).set("popovertargetaction", "hide");
            }
            row.add(part("span", "ot-dt-key").add(self.sign(&now, "size-3.5"))).add(part("span", "").say(now.say)).add(Kid::Draw(icons::check().stroke_width(2.5).to_string()))
        });
        part("div", "ot-dt-set").set("role", "radiogroup").set("aria-label", self.title()).all(rows)
    }

    fn pop(&self) -> String {
        format!("{}-pop", self.id)
    }
}

impl Engine for Kit {
    type Value = Mine;

    fn act(&self, mind: &mut Mind, value: &Mine, act: &Act, press: &Press) -> Deeds<Mine> {
        let mut deeds = Deeds::default();
        let Act::Dot(deed) = act else { return deeds };
        let mut new = value.clone();
        mind.live = true;
        match deed {
            Deed::Pick(at) => {
                let Some(option) = self.options.get(*at) else { return deeds };
                new.status = option.clone();
                mind.dot.at = None;
                mind.said = self.words().fill("status set", "Status set to {}", self.now(option).say);
                deeds.tone = Some(660.0);
                if let Some(change) = self.change.clone().filter(|_| value.status != new.status) {
                    let status = new.status.clone();
                    deeds.call(move || change(status));
                }
                self.tell(&mut deeds, &new);
            }
            Deed::Key(at) => {
                let texts: Vec<String> = self.options.iter().map(|option| self.now(option).say).collect();
                let next = match (press.key.as_str(), step(&texts, *at, &press.key)) {
                    ("ArrowUp", Some(None)) => texts.len() - 1,
                    ("ArrowDown", Some(Some(same))) if same == *at => 0,
                    (_, Some(Some(next))) => next,
                    _ => return deeds,
                };
                mind.dot.at = Some(next);
                deeds.focus = Some(format!("{}-{next}", self.id));
                return deeds;
            }
            Deed::Type => new.message = press.value.clone(),
            Deed::Kept => self.tell(&mut deeds, &new),
            Deed::Wipe => {
                new.message = String::new();
                deeds.focus = Some(format!("{}-text", self.id));
                self.tell(&mut deeds, &new);
            }
            Deed::Ready(at) => {
                let text = self.ready.get(*at).cloned().unwrap_or_default();
                new.message = if new.message == text { String::new() } else { text };
                deeds.tone = Some(620.0);
                self.tell(&mut deeds, &new);
            }
            Deed::Time(at) => {
                new.minutes = at.checked_sub(1).and_then(|at| self.times.get(at)).map_or(0, |text| minutes(text));
                new.until = 0.0;
                mind.said = match new.minutes {
                    0 => self.words().word("stays", "Your status stays until you change it"),
                    wait => self.clears(wait),
                };
                deeds.tone = Some(580.0);
                self.tell(&mut deeds, &new);
            }
        }
        deeds.value = Some(new);
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Mine, slots: Slots<N>) -> Part<N> {
        let now = self.now(&value.status);
        let words = self.words();
        let size = self.look.pick(["text-xs", "text-[0.8125rem]", "text-sm", "text-base", "text-lg"]);
        let paint = match self.look.variant {
            Some(Variant::Ghost | Variant::Link) => Some("ghost"),
            Some(Variant::Soft) => Some("soft"),
            _ => None,
        };
        let waits = value.until > 0.0 && self.left > 0;
        let second = match (value.message.is_empty(), waits) {
            (false, _) => Some(value.message.clone()),
            (true, true) => Some(self.lasting()),
            _ => None,
        };
        let face = part("span", "ot-dt-now")
            .add(part("span", crate::tw("", self.label_class.as_deref())).say(now.say.clone()))
            .all(second.clone().map(|text| part("span", "").say(text)));
        let named = second.map_or_else(|| format!("{}: {}", self.title(), now.say), |second| format!("{}: {}, {second}", self.title(), now.say));
        let open = part("button", "ot-dt-open")
            .set("type", "button")
            .set("popovertarget", self.pop())
            .set("aria-haspopup", "dialog")
            .set("aria-label", named)
            .put("data-look", paint.map(Into::into))
            .when(self.look.has("disabled"), "disabled", "")
            .add(part("span", "ot-dt-new inline-flex").key(now.key).add(self.sign(&now, self.look.pick(SHAPES))))
            .add(face)
            .add(Kid::Draw(icons::chevron_down().to_string()));
        let panel_class = crate::tw(&cx(&["ot-dt-panel", POP_CARD, POP_MOTION, POP_SURFACE]), self.panel_class.as_deref());
        let mut panel = part("div", panel_class).set("id", self.pop()).set("popover", "auto").set("role", "dialog").set("aria-label", self.title()).add(self.set(mind, value));
        if self.writes() {
            panel = panel.add(self.message(value));
        }
        if self.look.has("timed") {
            panel = panel.add(self.timing(value));
        }
        panel = panel.all(slots.kids.into_iter().map(Kid::Own));
        if self.wide() {
            let done = part("button", "ot-dt-done").set("type", "button").set("popovertarget", self.pop()).set("popovertargetaction", "hide").say(words.word("done", "Done"));
            panel = panel.add(part("div", "ot-dt-end").all(waits.then(|| part("span", "").say(self.lasting()))).add(done));
        }
        let mut root = part("div", self.look.finish(&cx(&["ot-dt-pick", size, OUTER]))).when(mind.live, "data-live", "true").add(open).add(panel);
        root.main = true;
        if let Some(name) = &self.name {
            root = root.add(part("input", "").set("type", "hidden").set("name", name.clone()).set("value", value.status.clone()));
        }
        root.add(part("span", "sr-only").set("role", "status").say(mind.said.clone())).add(part("style", "").add(Kid::Text(sheet(&["pick"]).unwrap_or_default())))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _mind: &Mind, value: &Mine) -> String {
        format!("{}\n{}\n{}\n{}", value.status, value.minutes, value.until, value.message)
    }

    fn load(&self, _mind: &mut Mind, text: &str) -> Mine {
        let mut lines = text.splitn(4, '\n');
        let mut next = || lines.next().unwrap_or_default().to_string();
        let status = Some(next()).filter(|status| self.at(status).is_some()).unwrap_or_else(|| self.options.first().cloned().unwrap_or_default());
        Mine { status, minutes: next().parse().unwrap_or(0), until: next().parse().unwrap_or(0.0), message: next() }
    }

    fn feels(&self) -> (bool, bool) {
        (self.look.has("haptic"), self.look.has("sound"))
    }
}
