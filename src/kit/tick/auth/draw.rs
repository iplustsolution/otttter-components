use std::rc::Rc;

use super::super::{auth_css, button, css, part, sign, Act, Face, Kid, Mind, Part, Slots};
use super::{read, scene, Deed, Kit, Mood, Slot};
use crate::kit::form::Choice;
use crate::kit::many_css::hue;
use crate::kit::secret::clock;
use crate::kit::shop::shop_brand;
use crate::kit::text::level_of;
use crate::kit::initials;
use crate::{icons, Color, Strs, Visual};

pub const LAYOUTS: [&str; 9] = ["split", "cover", "glass", "float", "bento", "minimal", "compact", "drawer", "plain"];
const SPINNER: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9\"/></svg>";
const TICK: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M5 12.6l4.6 4.6L19 7.4\"/></svg>";

type Given<N> = Vec<(&'static str, N)>;

fn take<N>(given: &mut Given<N>, name: &str) -> Option<N> {
    let at = given.iter().position(|(known, _)| *known == name)?;
    Some(given.swap_remove(at).1)
}

fn act(deed: Deed) -> Act {
    Act::Auth(deed)
}

fn slip<N>(key: &str, open: bool, inside: Part<N>) -> Part<N> {
    part("div", "ot-au-slip").key(key).set("data-open", open.to_string()).add(part("div", "").add(inside))
}

fn brand(name: &str) -> Visual {
    let mark = match name.to_lowercase().as_str() {
        "instagram" => icons::instagram(),
        "tiktok" => icons::tiktok(),
        "line" => icons::line(),
        "kakaotalk" | "kakao" => icons::kakaotalk(),
        "telegram" => icons::telegram(),
        "wechat" => icons::wechat(),
        "whatsapp" => icons::whatsapp(),
        "vk" => icons::vk(),
        "bluesky" => icons::bluesky(),
        "mastodon" => icons::mastodon(),
        "strava" => icons::strava(),
        "stack overflow" => icons::stack_overflow(),
        _ => return shop_brand(name).map_or_else(|| Visual::Text(name.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect()).unwrap_or_default()), Visual::Svg),
    };
    mark.into()
}

fn husk<N>(mut part: Part<N>) -> Part<N> {
    part.attrs.retain(|(name, _)| matches!(*name, "class" | "type" | "placeholder" | "rows") || name.starts_with("data-"));
    part.acts.clear();
    part.main = false;
    if part.tag == "form" {
        part.tag = "div";
    }
    part.kids = part.kids.into_iter().map(|kid| match kid {
        Kid::Part(inner) => Kid::Part(husk(inner)),
        kid => kid,
    }).collect();
    part
}

impl Kit {
    fn at(&self, page: &str) -> Kit {
        Kit { p: Rc::clone(&self.p), uid: self.uid.clone(), id: self.id.clone(), now: page.into(), given: self.given.clone() }
    }

    fn layout(&self) -> &'static str {
        LAYOUTS.into_iter().find(|name| self.has(name)).unwrap_or("card")
    }

    fn scene(&self) -> Option<&'static str> {
        let asked = scene::BACKDROPS.into_iter().find(|name| self.p.backdrop.as_deref() == Some(name));
        let usual = match self.layout() {
            _ if self.p.photo.is_some() || self.p.backdrop.as_deref() == Some("none") => None,
            "cover" | "glass" => Some("aurora"),
            "split" | "bento" => Some("mesh"),
            "drawer" => Some("beams"),
            _ => None,
        };
        asked.or(usual)
    }

    fn start(&self) -> bool {
        self.now == self.p.page("")
    }

    fn feeling(&self, mind: &Mind) -> &'static str {
        match self.message(&mind.auth) {
            _ if self.now == "done" || self.p.passed == Some(true) => "glad",
            _ if self.p.busy() => "busy",
            Some(("bad" | "lock", _)) => "sad",
            Some(("good", _)) => "glad",
            _ if mind.auth.tried.as_deref() == Some(self.now.as_str()) && self.slots(&self.main(&mind.auth)).into_iter().any(|slot| self.fault(&mind.auth, slot).is_some()) => "sad",
            _ => "calm",
        }
    }

    pub(super) fn paint<N>(&self, mind: &Mind, slots: Slots<N>) -> Part<N> {
        let mood = &mind.auth;
        let pulse = self.pulse();
        let (lay, scene, feeling) = (self.layout(), self.scene(), self.feeling(mind));
        let mut given: Given<N> = self.given.iter().copied().zip(slots.panels).collect();
        let face = Face { look: &self.p.look, mark: None, motion: None, own: None, off: None, box_class: None, radio: false };
        let moving = !pulse.shown.is_empty() && pulse.shown != self.now;
        let jolts = pulse.jolts.wrapping_add(mood.shakes);
        let mut wants = css::Wants::new(&self.p.look, None);
        wants.looks = false;
        wants.hues.extend(self.accounts(mood).iter().map(|(_, one)| hue(Color::from_text(&one.value))));
        wants.hues.extend(self.p.orgs.iter().flat_map(|all| &all.0).map(|one| hue(Color::from_text(&one.value))));
        wants.shape = auth_css::sheet(&self.p.look, lay, scene, self.has("mascot"), self.has("vivid"));
        let long = self.email(mood).chars().count().min(28) as f64;
        let more = format!(".ot-ck-{}{{--au-look:{:.2};--au-n:{}}}", self.uid, long / 14.0 - 1.0, self.length());
        let centered = matches!(lay, "card" | "glass" | "float" | "cover" | "plain" | "compact") && !self.has("start") && !self.has("terminal");
        let mut root = face.root(&self.uid, "ot-au", mind)
            .set("id", self.id.clone())
            .set("data-lay", lay)
            .set("data-page", self.now.clone())
            .set("data-mood", feeling)
            .when(centered, "data-center", "true")
            .when(self.has("flip"), "data-flip", "true")
            .when(self.has("morph"), "data-morph", "true")
            .when(self.has("vivid"), "data-vivid", "true")
            .when(mood.shown, "data-peek", "true")
            .when(pulse.seen.is_some(), "data-awake", "true")
            .when(moving, "data-moving", if rank(&self.now) >= rank(&pulse.shown) { "next" } else { "back" })
            .add(face.style(&wants, &more));
        let around = matches!(lay, "cover" | "glass" | "drawer") || (scene.is_some() && !matches!(lay, "split" | "bento"));
        if around {
            root = root.set("data-around", "true").all(self.photo()).all(scene.map(scene::backdrop));
        }
        let mut card = part("div", crate::tw("ot-au-card", self.p.card_class.as_deref())).key("card").when(jolts > 0, "data-shake", if jolts % 2 == 0 { "even" } else { "odd" });
        if self.has("beam") {
            card = card.add(part("span", "ot-au-beam").key("beam").set("aria-hidden", "true"));
        }
        if self.parent(mood).is_some() && !self.own() {
            card = card.add(button("ot-au-back", act(Deed::Back)).key("back").set("aria-label", self.word(mood, "back")).set("title", self.word(mood, "back")).add(Kid::Draw(icons::arrow_left().to_string())));
        }
        card = card.all(take(&mut given, "corner").map(|corner| part("div", "ot-au-corner").key("corner").add(Kid::Own(corner))));
        if !matches!(lay, "split" | "bento") || self.p.app.is_none() {
            card = card.all(self.logo("ot-au-logo"));
        }
        let sheet = self.sheet(mind, &mut given, slots.kids).key(format!("p {}", self.now));
        let mut stage = part("div", "ot-au-stage").key("stage").add(part("div", "ot-au-fold").key(format!("f {}", self.now)).add(sheet));
        if moving {
            let old = self.at(&pulse.shown);
            stage = stage.add(part("div", "ot-au-fold ot-au-ghost").key(format!("g {}", pulse.shown)).set("aria-hidden", "true").set("inert", "").add(husk(old.sheet(mind, &mut Vec::new(), Vec::new()))));
        }
        card = card.add(stage).all(self.foot());
        let mut main = part("div", "ot-au-main").key("main");
        if self.has("mascot") {
            main = main.add(scene::pet());
        }
        main = main.add(card);
        main = main.all(take(&mut given, "footer").map(|footer| part("div", "ot-au-under").key("under").add(Kid::Own(footer))));
        root = root.add(main);
        if matches!(lay, "split" | "bento") {
            root = root.add(self.side(lay, scene, take(&mut given, "side")));
        }
        root.add(part("p", "ot-au-live").key("live").set("role", "status").say(if self.p.busy() { self.say("One moment…") } else { mind.said.clone() }))
    }

    fn photo<N>(&self) -> Option<Part<N>> {
        self.p.photo.as_ref().map(|src| part("img", "ot-au-photo").key("photo").set("src", src.clone()).set("alt", "").set("decoding", "async"))
    }

    fn logo<N>(&self, class: &str) -> Option<Part<N>> {
        self.p.logo.clone().map(|logo| sign(class, logo).key("logo"))
    }

    fn sheet<N>(&self, mind: &Mind, given: &mut Given<N>, kids: Vec<N>) -> Part<N> {
        let mood = &mind.auth;
        let page = self.now.as_str();
        let mut sheet = part("div", "ot-au-page").all(self.hero()).add(self.titles(mood));
        if page == "password" && !self.email(mood).is_empty() {
            sheet = sheet.add(self.chip(mood));
        }
        sheet = sheet.add(self.alert(mood));
        let form = match page {
            "accounts" => Some(self.people(mood)),
            "org" => Some(self.orgs(mood)),
            "sent" => self.p.look.has("inbox").then(|| read::inbox(self.email(mood))).flatten().map(|(name, link)| {
                part("a", "ot-au-go").key("inbox").set("href", link).set("target", "_blank").set("rel", "noreferrer").add(part("span", "ot-au-go-text").say(self.say("Open {name}").replace("{name}", name)).add(Kid::Draw(icons::arrow_right().to_string())))
            }),
            "done" => Some(part("div", "ot-au-run").key("run").set("aria-hidden", "true").add(part("i", ""))),
            _ => Some(self.form(mind, given, kids)),
        };
        let other = self.others(mood);
        let line = !other.is_empty() && form.is_some() && page != "accounts";
        let words = self.p.divider.clone().unwrap_or_else(|| self.say("Or continue with"));
        let rule = line.then(|| part("div", "ot-au-or").key("or").set("role", "separator").set("aria-label", words.clone()).add(part("span", "").set("aria-hidden", "true").say(words)));
        if self.has("social_first") && matches!(page, "login" | "signup") {
            sheet = sheet.all(other).all(rule).all(form);
        } else {
            sheet = sheet.all(form).all(rule).all(other);
        }
        sheet.all(self.links(mood)).all(self.switch(mood))
    }

    fn hero<N>(&self) -> Option<Part<N>> {
        let icon = match self.now.as_str() {
            "done" => return Some(part("div", "ot-au-hero").key("hero").set("aria-hidden", "true").set("data-kind", "done").add(Kid::Draw(TICK.into()))),
            _ if self.has("mascot") || self.p.logo.is_some() => return None,
            "sent" => icons::mail_open(),
            "key" => icons::key_round(),
            "app" | "text" => icons::smartphone(),
            _ => return None,
        };
        Some(sign("ot-au-hero", icon).key("hero"))
    }

    fn titles<N>(&self, mood: &Mood) -> Part<N> {
        let start = self.start();
        let ours = |text: &Option<String>, key: &str| text.clone().filter(|_| start).unwrap_or_else(|| self.word(mood, &format!("{}.{key}", self.now)));
        let (title, text) = (ours(&self.p.title, "title"), ours(&self.p.text, "text"));
        let quiet = self.own() && self.p.text.is_none();
        let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level_of(self.p.level, 2)) - 1];
        part("div", "ot-au-titles").key("titles")
            .add(part(tag, crate::tw("ot-au-title", self.p.title_class.as_deref())).set("id", format!("{}-title", self.id)).set("tabindex", "-1").say(title))
            .all((!text.is_empty() && !quiet).then(|| part("p", "ot-au-text").say(text)))
    }

    fn avatar<N>(one: Option<&Choice>, name: &str) -> Part<N> {
        let known = one.and_then(|one| one.icon.clone());
        let letters = initials(&name.split('@').next().unwrap_or_default().replace(['.', '_', '-'], " "));
        let key = one.map_or(name, |one| one.value.as_str());
        let face = part("span", "ot-au-face").set("aria-hidden", "true").set("data-hue", hue(Color::from_text(key)));
        match known {
            Some(Visual::Text(src)) if src.starts_with('/') || src.starts_with("https:") => face.add(part("img", "").set("src", src).set("alt", "")),
            Some(icon) => face.add(Kid::from(icon)),
            None => face.say(letters),
        }
    }

    fn chip<N>(&self, mood: &Mood) -> Part<N> {
        let email = self.email(mood).trim();
        let known = self.p.accounts.iter().flat_map(|all| &all.0).find(|one| one.value == email);
        let name = known.and_then(|one| one.hint.as_deref()).unwrap_or(email);
        part("div", "ot-au-who").key("who")
            .add(Kit::avatar(known, name).set("data-small", "true"))
            .add(part("span", "ot-au-mail").say(email))
            .add(button("ot-au-link", act(Deed::Back)).set("aria-label", format!("{}: {email}", self.word(mood, "change"))).say(self.word(mood, "change")))
    }

    fn alert<N>(&self, mood: &Mood) -> Part<N> {
        let told = self.message(mood);
        let open = told.is_some();
        let inside = part("div", "ot-au-alert").all(told.map(|(tone, text)| {
            let icon = match tone {
                "good" => icons::circle_check(),
                "lock" => icons::lock(),
                "note" => icons::info(),
                _ => icons::circle_exclamation_point(),
            };
            let still = tone == "lock";
            part("p", "ot-au-told").key(if still { tone.to_string() } else { format!("{tone} {text}") }).set("data-tone", tone).when(!still, "role", if tone == "bad" { "alert" } else { "status" }).add(sign("ot-au-told-icon", icon)).add(part("span", "").say(text))
        }));
        slip("alert", open, inside)
    }

    fn form<N>(&self, mind: &Mind, given: &mut Given<N>, kids: Vec<N>) -> Part<N> {
        let mood = &mind.auth;
        let way = self.main(mood);
        let slots = self.slots(&way);
        let mut form = part("form", "ot-au-form").key("form").set("aria-labelledby", format!("{}-title", self.id)).on("submit", act(Deed::Submit));
        form.main = true;
        if !self.own() {
            form = form.set("novalidate", "");
        }
        if matches!(self.now.as_str(), "password" | "reset") {
            form = form.add(part("input", "").key("user").set("type", "text").set("name", "username").set("autocomplete", "username").set("value", self.email(mood)).set("readonly", "").set("hidden", "").set("aria-label", "Email"));
        }
        for slot in &slots {
            form = form.add(match slot {
                Slot::Code if self.now != "backup" => self.cells(mood),
                Slot::Accept => self.accept(mood, take(given, "terms")),
                slot => self.field(mood, *slot),
            });
        }
        if self.now == "login" && way == "sso" && self.ways().first() == Some(&"password") && !self.has("email_first") {
            form = form.add(slip("password", false, self.field(mood, Slot::Password)).set("inert", ""));
        } else if self.now == "login" && self.p.sso.is_some() && slots.contains(&Slot::Password) {
            let secret = form.kids.pop();
            form = form.add(part("div", "ot-au-slip").key("password").set("data-open", "true").add(part("div", "").all(secret)));
        }
        form = form.all(kids.into_iter().map(Kid::Own));
        if let Some((place, _)) = self.company(mood).filter(|_| way == "sso") {
            form = form.add(part("p", "ot-au-firm").key("firm").add(Kid::Draw(icons::shield_check().to_string())).add(part("span", "").say(self.say("{place} uses company sign-in. No password needed here.").replace("{place}", &place))));
        }
        let mut row = part("div", "ot-au-aside").key("aside");
        if self.has("remember_me") && matches!(self.now.as_str(), "login" | "password" | "code") && way != "sso" {
            let id = format!("{}-remember", self.id);
            row = row.add(self.tick(&id, mood.remember, act(Deed::Remember)).add(part("label", "").set("for", id).say(self.word(mood, "remember"))));
        }
        if matches!(self.now.as_str(), "login" | "password" | "signup") {
            row = row.all(take(given, "aside").map(Kid::Own));
        }
        if !row.kids.is_empty() {
            form = form.add(row);
        }
        form.add(self.go_button(mind, &way))
    }

    fn tick<N>(&self, id: &str, on: bool, deed: Act) -> Part<N> {
        part("span", "ot-au-tick").add(part("span", "ot-au-box-tick").add(part("input", "ot-au-tick-in").set("id", id).set("type", "checkbox").when(on, "checked", "").on("change", deed)).add(Kid::Draw(TICK.into())))
    }

    fn accept<N>(&self, mood: &Mood, terms: Option<N>) -> Part<N> {
        let id = format!("{}-accept", self.id);
        let wrong = self.shows(mood, Slot::Accept);
        let mut tick = self.tick(&id, mood.accepted, act(Deed::Type(Slot::Accept)));
        if wrong.is_some() {
            tick = tick.set("data-bad", "true");
        }
        part("div", "ot-au-field").key("accept").set("data-slot", "accept")
            .add(tick.add(part("label", "ot-au-terms").set("for", id.clone()).all(terms.map(Kid::Own))))
            .add(self.note(&id, wrong, Vec::new()))
    }

    fn note<N>(&self, id: &str, wrong: Option<String>, rest: Vec<Kid<N>>) -> Part<N> {
        let open = wrong.is_some() || !rest.is_empty();
        let mut line = part("div", "ot-au-note");
        if let Some(text) = wrong {
            line = line.add(part("p", "").key(text.clone()).set("id", format!("{id}-hint")).set("data-tone", "bad").set("role", "alert").say(text));
        } else if !rest.is_empty() {
            line = line.add(part("p", "").key("rest").set("id", format!("{id}-hint")).set("role", "status").all(rest));
        }
        slip("note", open, line)
    }

    fn label(&self, mood: &Mood, slot: Slot) -> String {
        let key = match slot {
            Slot::Email if self.has("username") && self.now == "login" => "username",
            Slot::Email => "email",
            Slot::Password if self.now == "reset" => "new",
            Slot::Password => "password",
            Slot::Again => "again",
            Slot::Name => "name",
            Slot::Phone => "phone",
            Slot::Code if self.now == "backup" => "backup",
            Slot::Code => "code",
            Slot::Invite => "invite",
            Slot::Accept => "",
            Slot::Extra(at) => return self.p.extra.as_ref().and_then(|all| all.0.get(at)).map(|one| one.text.clone()).unwrap_or_default(),
        };
        self.word(mood, key)
    }

    fn field<N>(&self, mood: &Mood, slot: Slot) -> Part<N> {
        let id = format!("{}-{}", self.id, slot.name());
        let text = self.text_of(mood, slot);
        let wrong = self.shows(mood, slot);
        let fresh = matches!(self.now.as_str(), "signup" | "reset");
        let secret = matches!(slot, Slot::Password | Slot::Again);
        let named = self.has("username") && self.now == "login";
        let extra = match slot {
            Slot::Extra(at) => self.p.extra.as_ref().and_then(|all| all.0.get(at)),
            _ => None,
        };
        let (kind, mode, fill, icon) = match slot {
            Slot::Email => (if named { "text" } else { "email" }, if named { "text" } else { "email" }, match (self.now.as_str(), self.ways().contains(&"passkey")) {
                ("login", true) => "username webauthn",
                ("login", false) => "username",
                _ => "email",
            }, Some(if named { icons::user() } else { icons::mail() })),
            Slot::Password | Slot::Again => (if mood.shown { "text" } else { "password" }, "text", if fresh { "new-password" } else { "current-password" }, Some(icons::lock())),
            Slot::Name => ("text", "text", "name", Some(icons::user())),
            Slot::Phone => ("tel", "tel", "tel", self.p.dial.is_none().then(icons::phone)),
            Slot::Invite => ("text", "text", "off", Some(icons::ticket())),
            Slot::Code => ("text", "text", "one-time-code", Some(icons::key_round())),
            _ => ("text", "text", if extra.is_some_and(|one| one.text == "Company") { "organization" } else { "on" }, None),
        };
        let hold = match slot {
            Slot::Email if !named => "you@example.com".to_string(),
            Slot::Phone => "555 010 9999".into(),
            Slot::Invite if !self.has("invited") => self.word(mood, "optional"),
            Slot::Extra(_) => extra.and_then(|one| one.hint.clone()).filter(|hint| !hint.is_empty()).unwrap_or_else(|| " ".into()),
            _ => " ".into(),
        };
        let sound = !secret && slot != Slot::Invite && self.left(mood, slot) && !text.trim().is_empty() && self.fault(mood, slot).is_none() && wrong.is_none();
        let rest = self.help(mood, slot);
        let told = wrong.is_some() || !rest.is_empty();
        let mut input = part("input", "ot-au-in")
            .set("id", id.clone())
            .set("type", kind)
            .set("name", match slot {
                Slot::Extra(_) => extra.map(|one| one.text.to_lowercase().replace(' ', "-")).unwrap_or_default(),
                Slot::Again => "password-again".into(),
                slot => slot.name(),
            })
            .set("autocomplete", fill)
            .set("placeholder", hold)
            .set("enterkeyhint", "go")
            .when(kind != "text" || mode != "text", "inputmode", mode)
            .when(secret || matches!(slot, Slot::Email | Slot::Code | Slot::Invite), "autocapitalize", "off")
            .when(secret || matches!(slot, Slot::Email | Slot::Code | Slot::Invite), "spellcheck", "false")
            .when(told, "aria-describedby", &format!("{id}-hint"))
            .when(wrong.is_some(), "aria-invalid", "true")
            .when(self.has("autofocus") && self.start() && self.p.landing(&self.now, super::Land::Page) == id, "autofocus", "")
            .on("input", act(Deed::Type(slot)))
            .on("change", act(Deed::Type(slot)))
            .on("animationstart", act(Deed::Type(slot)))
            .on("focusout", act(Deed::Leave(slot)));
        if secret {
            input = input.on("keydown", act(Deed::Keys));
        } else {
            input = input.set("value", text);
        }
        let mut line = part("div", crate::tw("ot-au-box", self.p.field_class.as_deref())).when(wrong.is_some(), "data-bad", "true").all(icon.map(|icon| sign("ot-au-icon", icon)));
        if let Some(dial) = self.p.dial.clone().filter(|_| slot == Slot::Phone) {
            line = line.add(part("span", "ot-au-dial").say(dial));
        }
        line = line.add(input);
        if sound {
            line = line.add(part("span", "ot-au-sound").key("sound").set("aria-hidden", "true").add(Kid::Draw(TICK.into())));
        }
        if slot == Slot::Password {
            line = line.add(button("ot-au-eye", act(Deed::Eye)).key("eye").set("aria-pressed", mood.shown.to_string()).set("aria-label", self.say("Show the password")).add(Kid::Draw(if mood.shown { icons::eye_off() } else { icons::eye() }.to_string())));
        }
        let mut field = part("div", "ot-au-field").key(slot.name()).set("data-slot", slot.name())
            .add(part("label", "ot-au-label").set("for", id.clone()).say(self.label(mood, slot)))
            .add(line);
        if slot == Slot::Password && fresh {
            field = field.add(self.strength(mood));
        }
        field = field.add(self.note(&id, wrong, rest));
        if slot == Slot::Password && !fresh && !self.has("noforgot") {
            field = field.add(button("ot-au-link ot-au-forgot", act(Deed::Go("forgot"))).key("forgot").say(self.word(mood, "forgot")));
        }
        field
    }

    fn help<N>(&self, mood: &Mood, slot: Slot) -> Vec<Kid<N>> {
        match slot {
            Slot::Email if self.left(mood, slot) => read::typo(self.email(mood)).map_or_else(Vec::new, |fixed| {
                vec![Kid::Text(format!("{} ", self.say("Did you mean"))), button("ot-au-link", act(Deed::Fix(fixed.clone()))).say(fixed).into(), Kid::Text("?".into())]
            }),
            Slot::Password if mood.caps => vec![Kid::Text(self.say("Caps Lock is on"))],
            _ => Vec::new(),
        }
    }

    fn strength<N>(&self, mood: &Mood) -> Part<N> {
        let text = self.secret(mood, false);
        let guard = self.guard(mood);
        let score = guard.score(text);
        let bars = part("span", "ot-au-bars").set("aria-hidden", "true").all((1..=4).map(|step| part("i", "").when(step <= score.level, "data-on", "true")));
        let mut meter = part("div", "ot-au-meter").set("data-level", score.level.to_string()).add(bars).add(part("p", "").add(part("b", "").say(self.say(score.word()))).say(if score.level == 0 { String::new() } else { format!(". {}", self.say(&score.says())) }));
        if self.p.rules.is_some() {
            meter = meter.add(part("ul", "ot-au-rules").all(guard.lines(text).into_iter().map(|(ok, says)| part("li", "").when(ok, "data-ok", "true").add(Kid::Draw(TICK.into())).say(self.say(&says)))));
        }
        slip("meter", !text.is_empty() || self.p.rules.is_some(), meter)
    }

    fn cells<N>(&self, mood: &Mood) -> Part<N> {
        let id = format!("{}-code", self.id);
        let size = self.length();
        let typed: Vec<char> = mood.code.chars().filter(char::is_ascii_digit).take(size).collect();
        let wrong = self.shows(mood, Slot::Code);
        let bad = wrong.is_some() || matches!(self.message(mood), Some(("bad", _)));
        let input = part("input", "ot-au-code-in").set("id", id.clone()).set("type", "text").set("name", "code").set("inputmode", "numeric").set("autocomplete", "one-time-code").set("enterkeyhint", "go")
            .set("value", mood.code.clone()).set("placeholder", " ").set("spellcheck", "false")
            .when(wrong.is_some(), "aria-describedby", &format!("{id}-hint")).when(wrong.is_some(), "aria-invalid", "true")
            .on("input", act(Deed::Type(Slot::Code))).on("animationstart", act(Deed::Type(Slot::Code)));
        let cells = (0..size).map(|at| {
            let have = typed.get(at);
            part("span", "ot-au-cell").when(have.is_some(), "data-on", "true").when(at == typed.len().min(size - 1), "data-at", "true").when(size == 6 && at == 3, "data-gap", "true")
                .all(have.map(|c| part("span", "").key(format!("{at}{c}")).say(c.to_string())))
        });
        part("div", "ot-au-field").key("code").set("data-slot", "code")
            .add(part("label", "ot-au-label ot-au-hide").set("for", id.clone()).say(self.word(mood, "code")))
            .add(part("div", "ot-au-code").when(bad, "data-bad", "true").add(input).add(part("span", "ot-au-cells").set("aria-hidden", "true").all(cells)))
            .add(self.note(&id, wrong, Vec::new()))
    }

    fn go_button<N>(&self, mind: &Mind, way: &str) -> Part<N> {
        let mood = &mind.auth;
        let elsewhere = self.p.busy() && !mood.way.is_empty() && mood.way != way;
        let busy = self.p.busy() && !elsewhere;
        let done = self.p.passed == Some(true);
        let own = self.p.button.clone().filter(|_| self.start() && way != "sso");
        let text = match self.company(mood).filter(|_| way == "sso") {
            Some((_, name)) => self.say("Continue with {name}").replace("{name}", &name),
            None => own.unwrap_or_else(|| match (self.now.as_str(), way) {
                ("login", "email") => self.word(mood, "sso.button"),
                ("login", "magic" | "phone" | "sso") => self.word(mood, &format!("{way}.button")),
                ("login", "code") => self.word(mood, "mail.button"),
                ("login", "passkey") => self.word(mood, "way.passkey"),
                (page, _) => self.word(mood, &format!("{page}.button")),
            }),
        };
        let mut go = part("button", crate::tw("ot-au-go", self.p.button_class.as_deref())).key("go").set("id", format!("{}-go", self.id)).set("type", "submit")
            .set("data-state", if done { "done" } else if busy { "busy" } else { "idle" })
            .when(busy, "aria-busy", "true")
            .when(busy || elsewhere || done || self.locked().is_some(), "aria-disabled", "true");
        if way == "passkey" {
            go = go.add(sign("ot-au-go-icon", icons::scan_face()));
        }
        go.add(part("span", "ot-au-go-text").say(text)).add(sign("ot-au-go-mark", Visual::Svg(if done { TICK } else { SPINNER }.into())).key(if done { "tick" } else { "spin" }))
    }

    fn last<N>(&self, mood: &Mood, way: &str) -> Option<Part<N>> {
        (mood.badge == way && !way.is_empty()).then(|| part("span", "ot-au-last").say(self.word(mood, "last")))
    }

    fn way<N>(&self, mood: &Mood, way: &str) -> Part<N> {
        let icon = match way {
            "magic" => icons::wand_sparkles(),
            "code" => icons::mail(),
            "passkey" => icons::scan_face(),
            "phone" => icons::smartphone(),
            "sso" => icons::shield_check(),
            _ => icons::key_round(),
        };
        let busy = self.p.busy() && mood.way == way;
        button("ot-au-way", act(Deed::Way(way.into()))).key(format!("w {way}")).when(busy, "aria-busy", "true").when(self.p.busy(), "aria-disabled", "true")
            .add(if busy { sign("ot-au-spin", Visual::Svg(SPINNER.into())) } else { sign("ot-au-mark", icon) })
            .add(part("span", "ot-au-name").say(self.word(mood, &format!("way.{way}"))))
            .all(self.last(mood, way))
    }

    fn social<N>(&self, mood: &Mood, at: usize, name: &str, small: bool) -> Part<N> {
        let way = name.to_lowercase();
        let busy = self.p.busy() && mood.way == way;
        let read = self.say("Continue with {name}").replace("{name}", name);
        let made = match self.p.links.as_ref().and_then(|links| links.get(at)) {
            Some(link) => part("a", "ot-au-way ot-au-social").set("href", link),
            None => button("ot-au-way ot-au-social", act(Deed::Way(way.clone()))),
        };
        let mark = brand(name);
        let letter = matches!(mark, Visual::Text(_));
        made.key(format!("s {way}")).set("aria-label", if mood.badge == way { format!("{read}. {}", self.word(mood, "last")) } else { read.clone() }).set("data-brand", way.replace(' ', "-")).when(small, "data-small", "true").when(small, "title", &read)
            .when(busy, "aria-busy", "true").when(self.p.busy(), "aria-disabled", "true")
            .add(if busy { sign("ot-au-spin", Visual::Svg(SPINNER.into())) } else { sign("ot-au-mark", mark).when(letter, "data-letter", "true") })
            .all((!small).then(|| part("span", "ot-au-name").say(if self.p.social_look.as_deref().is_some_and(|look| look != "grid") { read } else { name.to_string() })))
            .all(self.last(mood, &way))
    }

    fn others<N>(&self, mood: &Mood) -> Vec<Part<N>> {
        let page = self.now.as_str();
        let mut out = Vec::new();
        if page == "accounts" {
            return out;
        }
        if matches!(page, "app" | "text" | "key" | "backup") {
            let ways = self.p.two.iter().flat_map(Strs::iter).filter_map(|way| ["app", "text", "key", "backup"].into_iter().find(|known| known == way && *known != page));
            let rows: Vec<Part<N>> = ways.map(|way| {
                let icon = match way {
                    "app" => icons::smartphone(),
                    "text" => icons::message_square(),
                    "key" => icons::key_round(),
                    _ => icons::ticket(),
                };
                button("ot-au-way", act(Deed::Go(way))).key(format!("t {way}")).add(sign("ot-au-mark", icon)).add(part("span", "ot-au-name").say(self.word(mood, &format!("two.{way}"))))
            }).collect();
            return if rows.is_empty() { out } else { vec![part("div", "ot-au-ways").key("ways").all(rows)] };
        }
        let names: Vec<&String> = self.p.social.iter().flat_map(Strs::iter).collect();
        if matches!(page, "login" | "signup") && !names.is_empty() {
            let look = match self.p.social_look.as_deref() {
                Some(look @ ("list" | "grid" | "icons" | "main")) => look,
                _ if names.len() > 1 => "grid",
                _ => "list",
            };
            let most = self.p.social_shown.map_or(usize::MAX, |most| most.get().max(1.0) as usize);
            let cut = names.len() > most;
            let shown = if cut && !mood.more { most } else { names.len() };
            let list = part("div", "ot-au-socials").key("socials").set("data-look", look).all(names.iter().enumerate().take(shown).map(|(at, name)| self.social(mood, at, name, look == "icons" || (look == "main" && at > 0))));
            out.push(list);
            if cut {
                out.push(button("ot-au-link ot-au-more", act(Deed::More)).key("more").set("aria-expanded", mood.more.to_string()).say(self.word(mood, if mood.more { "less" } else { "more" })).add(Kid::Draw(icons::chevron_down().to_string())));
            }
        }
        if !self.own() && matches!(page, "login" | "password" | "magic" | "mail" | "phone" | "sso") {
            let main = self.main(mood);
            let here = match page {
                "login" => self.p.main_way(),
                _ => main.as_str(),
            };
            let all = self.ways();
            let rows: Vec<Part<N>> = all.iter().filter(|way| **way != here && (page != "password" || matches!(**way, "magic" | "code" | "passkey"))).map(|way| self.way(mood, way)).collect();
            if !rows.is_empty() {
                out.push(part("div", "ot-au-ways").key("ways").all(rows));
            }
        }
        out
    }

    fn people<N>(&self, mood: &Mood) -> Part<N> {
        let rows = self.accounts(mood).into_iter().map(|(at, one)| {
            let name = one.hint.as_deref().unwrap_or(&one.value);
            let row = button("ot-au-row", act(Deed::Account(at))).add(Kit::avatar(Some(one), name)).add(part("span", "ot-au-both").add(part("b", "").say(name)).all(one.hint.is_some().then(|| part("span", "").say(one.value.clone())))).add(sign("ot-au-next", icons::chevron_right()));
            part("li", "").key(one.value.clone()).add(row).add(button("ot-au-drop", act(Deed::Forget(at))).set("aria-label", self.say("Remove {email} from this list").replace("{email}", &one.value)).add(Kid::Draw(icons::x().to_string())))
        });
        let plus = part("span", "ot-au-face").set("aria-hidden", "true").set("data-plain", "true").add(Kid::Draw(icons::plus().to_string()));
        part("ul", "ot-au-rows").key("people").all(rows).add(part("li", "").key("another").add(button("ot-au-row", act(Deed::Another)).add(plus).add(part("span", "ot-au-both").add(part("b", "").say(self.word(mood, "another"))))))
    }

    fn orgs<N>(&self, mood: &Mood) -> Part<N> {
        let rows = self.p.orgs.iter().flat_map(|all| &all.0).enumerate().map(|(at, one)| {
            let busy = self.p.busy() && mood.org == one.value && mood.way == "org";
            let end = if busy { sign("ot-au-spin", Visual::Svg(SPINNER.into())) } else { sign("ot-au-next", icons::chevron_right()) };
            let row = button("ot-au-row", act(Deed::Org(at))).when(self.p.busy(), "aria-disabled", "true").when(busy, "aria-busy", "true").add(Kit::avatar(Some(one), &one.text).set("data-square", "true"))
                .add(part("span", "ot-au-both").add(part("b", "").say(one.text.clone())).all(one.hint.clone().map(|hint| part("span", "").say(hint)))).add(end);
            part("li", "").key(one.value.clone()).add(row)
        });
        let new = self.p.org_new.clone().map(|text| {
            let plus = part("span", "ot-au-face").set("aria-hidden", "true").set("data-plain", "true").set("data-square", "true").add(Kid::Draw(icons::plus().to_string()));
            part("li", "").key("new").add(button("ot-au-row", act(Deed::NewOrg)).add(plus).add(part("span", "ot-au-both").add(part("b", "").say(text))))
        });
        part("ul", "ot-au-rows").key("orgs").all(rows).all(new)
    }

    fn links<N>(&self, mood: &Mood) -> Option<Part<N>> {
        if !matches!(self.now.as_str(), "sent" | "code" | "text") {
            return None;
        }
        let wait = self.pulse().again();
        let text = if wait > 0 { self.word(mood, "resend.wait").replace("{time}", &clock(wait)) } else { self.word(mood, "resend") };
        let mut row = part("div", "ot-au-links").key("links").add(button("ot-au-link ot-au-again", act(Deed::Resend)).key("again").when(wait > 0 || self.p.busy(), "aria-disabled", "true").say(text));
        if self.locked() == Some(0) && !self.has("noforgot") {
            row = row.add(button("ot-au-link", act(Deed::Go("forgot"))).key("forgot").say(self.word(mood, "forgot")));
        }
        if self.now != "text" {
            row = row.add(button("ot-au-link", act(Deed::Back)).key("change").say(self.word(mood, "change")));
        }
        Some(row)
    }

    fn switch<N>(&self, mood: &Mood) -> Option<Part<N>> {
        if self.own() || self.has("nosignup") {
            return None;
        }
        let (ask, go, to) = match self.now.as_str() {
            "login" | "accounts" => ("signup.ask", "signup.go", "signup"),
            "signup" => ("login.ask", "login.go", "login"),
            _ => return None,
        };
        Some(part("p", "ot-au-switch").key("switch").say(format!("{} ", self.word(mood, ask))).add(button("ot-au-link", act(Deed::Go(to))).say(self.word(mood, go))))
    }

    fn foot<N>(&self) -> Option<Part<N>> {
        let status = self.p.status.clone().map(|text| part("span", "ot-au-status").set("data-tone", self.p.status_tone.clone().unwrap_or_else(|| "good".into())).add(part("i", "").set("aria-hidden", "true")).say(text));
        let safe = self.p.secured.clone().map(|text| part("span", "ot-au-safe").add(Kid::Draw(icons::lock().to_string())).say(text));
        (status.is_some() || safe.is_some()).then(|| part("div", "ot-au-foot").key("foot").all(status).all(safe))
    }

    fn quoted<N>(&self) -> Option<Part<N>> {
        let text = self.p.quote.clone()?;
        let mut quote = part("figure", "ot-au-quote").add(part("blockquote", "").say(text));
        if let Some(by) = &self.p.quote_by {
            let face = match &self.p.quote_face {
                Some(src) => part("span", "ot-au-face").set("aria-hidden", "true").add(part("img", "").set("src", src.clone()).set("alt", "")),
                None => part("span", "ot-au-face").set("aria-hidden", "true").say(initials(by)),
            };
            quote = quote.add(part("figcaption", "").add(face).add(part("span", "ot-au-both").add(part("b", "").say(by.clone())).all(self.p.quote_role.clone().map(|role| part("span", "").say(role)))));
        }
        Some(quote)
    }

    fn side<N>(&self, lay: &str, scene: Option<&'static str>, own: Option<N>) -> Part<N> {
        let name = self.p.app.clone().map(|app| part("p", "ot-au-app").all(self.logo("ot-au-app-logo")).add(part("span", "").say(app)));
        let points: Option<Part<N>> = self.p.points.as_ref().map(|points| part("ul", "ot-au-points").all(points.iter().map(|point| part("li", "").add(sign("ot-au-dot", Visual::Svg(TICK.into()))).add(part("span", "").say(point.clone())))));
        let stats: Vec<Part<N>> = self.p.stats.iter().flat_map(|all| &all.0).map(|one| part("div", "").add(part("dt", "").say(one.hint.clone().unwrap_or_default())).add(part("dd", "").say(one.text.clone()))).collect();
        let mut side = part("aside", crate::tw("ot-au-side", self.p.side_class.as_deref())).key("side").set("aria-label", self.p.app.clone().map_or_else(|| "About us".into(), |app| format!("About {app}")));
        if lay == "bento" {
            let tile = |class: &str| part("div", format!("ot-au-tile {class}"));
            side = side.add(tile("ot-au-tile-main").all(self.photo()).all(scene.map(scene::backdrop)).all(name).all(own.map(Kid::Own)))
                .all(self.quoted().map(|quote| tile("ot-au-tile-quote").add(quote)))
                .all(points.map(|points| tile("ot-au-tile-points").add(points)));
            if !stats.is_empty() {
                side = side.add(tile("ot-au-tile-stats").add(part("dl", "ot-au-stats").all(stats)));
            }
            return side;
        }
        side = side.all(self.photo()).all(scene.map(scene::backdrop)).all(name);
        let mut body = part("div", "ot-au-tell").all(own.map(Kid::Own)).all(points).all(self.quoted());
        if !stats.is_empty() {
            body = body.add(part("dl", "ot-au-stats").all(stats));
        }
        side.add(body)
    }
}

fn rank(page: &str) -> usize {
    super::PAGES.iter().position(|known| *known == page).unwrap_or_default()
}
