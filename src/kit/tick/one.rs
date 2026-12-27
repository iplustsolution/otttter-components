use super::{message, part, question_box, samples, sign, spinner, undo_button, whole, Act, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots, Ticked};
use crate::kit::tick::css::Wants;
use crate::kit::tick::flip::{Shape, Track};
use crate::{icons, Num, Visual};

props! {
    Check [
        "card", "tile", "chip", "row", "end", "bare", "full", "hide_box", "hide_label", "indeterminate", "disabled", "required", "checked", "readonly",
        "optional", "loading", "autofocus", "strike", "undo", "haptic", "sound", "lock",
        "burst", "ripple", "halo", "fill",
        "glow", "neon", "aurora", "holo", "clay", "raised", "cyber", "crystal", "terminal", "sketch",
    ] {
        label: String,
        hint: String,
        error: String,
        checked: bool,
        disabled: bool,
        indeterminate: bool,
        loading: bool,
        name: String,
        value: String,
        mark: String,
        motion: String,
        icon: Visual,
        off_icon: Visual,
        face: Visual,
        image: String,
        badge: String,
        detail: String,
        tip: String,
        on_text: String,
        on_hint: String,
        good: String,
        warn: String,
        missing: String,
        lock: String,
        reveal: N,
        confirm: String,
        yes: String,
        no: String,
        hold: Num,
        off_after: Num,
        hotkey: String,
        remember: String,
        change: Ticked,
        box_class: String,
        label_class: String,
        hint_class: String,
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Check { look: $from.look, kids: Vec::new(), reveal: None, $($field: $from.$field,)* }
    };
}

pub struct Kit {
    p: Check<()>,
    id: String,
    uid: String,
    track: Option<Track>,
}

impl Kit {
    pub fn new<N>(p: impl Shape<N>, uid: &str) -> (Kit, Slots<N>) {
        let (mut p, track) = p.split();
        let slots = Slots { kids: std::mem::take(&mut p.kids), reveal: p.reveal.take(), panels: Vec::new() };
        let p = bare!(p: label hint error checked disabled indeterminate loading name value mark motion icon off_icon face image badge detail tip on_text on_hint good warn missing lock confirm yes no hold off_after hotkey remember change box_class label_class hint_class);
        (Kit { id: p.look.id_with(if track.is_some() { "switch" } else { "check" }, uid), uid: uid.into(), p, track }, slots)
    }

    fn question(&self, on: bool) -> Option<&String> {
        if on {
            self.p.confirm.as_ref()
        } else {
            self.track.as_ref().and_then(|track| track.ask.as_ref())
        }
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn busy(&self) -> bool {
        self.p.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn locked(&self) -> bool {
        self.has("readonly") || self.has("lock") || self.p.lock.is_some()
    }

    fn holds(&self) -> usize {
        whole(self.p.hold).unwrap_or(0).min(10_000)
    }

    fn refuse(&self, mind: &mut Mind, deeds: &mut Deeds<bool>, why: Option<String>, wait: u32) {
        mind.haunt("");
        if wait > 40 {
            mind.refuse("", why);
            deeds.tone = Some(220.0);
        }
        deeds.later.push((wait, Act::Settle));
    }

    fn turn(&self, mind: &mut Mind, deeds: &mut Deeds<bool>, was: bool, on: bool) {
        mind.note = None;
        mind.asks = false;
        if was == on {
            return;
        }
        let stamp = mind.renew();
        deeds.value = Some(on);
        deeds.tone = Some(if on { 740.0 } else { 520.0 });
        if let Some(tell) = self.p.change.clone() {
            deeds.call(move || tell(on));
        }
        if self.has("undo") {
            mind.undo = Some((String::new(), Vec::new()));
            deeds.later.push((6000, Act::Hush(stamp)));
        }
        let fuse = self.p.off_after.map_or(0, |seconds| (seconds.get().clamp(0.0, 86_400.0) * 1000.0) as u32);
        if on && fuse > 0 {
            deeds.later.push((fuse, Act::Expire(stamp)));
        }
    }

    fn ask(&self, mind: &mut Mind, deeds: &mut Deeds<bool>, was: bool, on: bool) {
        if on != was && self.question(on).is_some() {
            mind.asks = true;
            deeds.focus = Some(format!("{}-yes", self.id));
        } else {
            self.turn(mind, deeds, was, on);
        }
    }

    fn layout(&self) -> &'static str {
        ["card", "tile", "chip", "row"].into_iter().find(|word| self.has(word)).unwrap_or("plain")
    }

    fn words<N>(&self, mind: &Mind, on: bool, kids: Vec<N>) -> Option<Part<N>> {
        let p = &self.p;
        let changed = on && p.on_text.is_some();
        let label = p.on_text.clone().filter(|_| on).or_else(|| p.label.clone());
        if label.is_none() && kids.is_empty() && p.hint.is_none() {
            return None;
        }
        let mut name = part("span", crate::tw("ot-ck-name", p.label_class.as_deref()));
        if let Some(label) = label {
            let text = part("span", "ot-ck-said").say(label);
            name = name.add(if p.on_text.is_some() { text.key(if changed { "on" } else { "off" }) } else { text });
        }
        name = name.all(kids.into_iter().map(Kid::Own));
        if self.has("required") {
            name = name.add(part("span", "ot-ck-star").set("aria-hidden", "true").say("*"));
        }
        if self.has("optional") {
            name = name.add(part("span", "ot-ck-quiet").say("Optional"));
        }
        if let Some(badge) = &p.badge {
            name = name.add(part("span", "ot-ck-badge").say(badge.clone()));
        }
        let hint = p.on_hint.clone().filter(|_| on).or_else(|| p.hint.clone());
        let mut words = part("span", if self.has("hide_label") || self.has("bare") { "sr-only" } else { "ot-ck-words" }).add(name);
        if let Some(hint) = hint.filter(|_| self.said(mind, on).is_none()) {
            let line = part("span", crate::tw("ot-ck-hint", p.hint_class.as_deref())).set("id", format!("{}-hint", self.id)).say(hint);
            words = words.add(if p.on_hint.is_some() { line.key(if on { "hint on" } else { "hint off" }) } else { line });
        }
        Some(words)
    }

    fn said(&self, mind: &Mind, on: bool) -> Option<(&'static str, String)> {
        let p = &self.p;
        let missing = || p.missing.clone().filter(|_| self.has("required") && mind.touched && !on);
        p.error
            .clone()
            .or_else(missing)
            .map(|text| ("bad", text))
            .or_else(|| mind.note.clone().map(|text| ("note", text)))
            .or_else(|| p.good.clone().filter(|_| on).map(|text| ("good", text)))
            .or_else(|| p.warn.clone().map(|text| ("warn", text)))
            .or_else(|| p.lock.clone().map(|text| ("lock", text)))
    }

    fn face<N>(&self) -> Option<Part<N>> {
        let p = &self.p;
        match (&p.image, &p.face) {
            (Some(image), _) => Some(part("img", "ot-ck-face").set("src", image.clone()).set("alt", "").set("loading", "lazy")),
            (None, Some(face)) => Some(sign("ot-ck-face", face.clone())),
            _ => None,
        }
    }
}

impl Engine for Kit {
    type Value = bool;

    fn act(&self, mind: &mut Mind, value: &bool, act: &Act, press: &Press) -> Deeds<bool> {
        let mut deeds = Deeds::default();
        let was = *value;
        match act {
            Act::Tick(_) => {
                mind.live = true;
                mind.touched = true;
                let swallow = self.holds() > 0 && std::mem::take(&mut mind.down);
                if self.busy() {
                    self.refuse(mind, &mut deeds, None, 20);
                } else if self.locked() {
                    self.refuse(mind, &mut deeds, Some(self.p.lock.clone().unwrap_or_else(|| "This cannot be changed".into())), 170);
                } else if swallow {
                    let done = std::mem::take(&mut mind.held);
                    self.refuse(mind, &mut deeds, Some("Keep holding to change this".into()), if done { 20 } else { 170 });
                } else {
                    self.ask(mind, &mut deeds, was, press.checked);
                    if mind.asks {
                        mind.haunt("");
                        deeds.later.push((20, Act::Settle));
                    }
                }
            }
            Act::Settle => mind.ghosts.clear(),
            Act::Flip if !self.locked() && !self.busy() && !self.p.off() => {
                mind.live = true;
                mind.touched = true;
                self.ask(mind, &mut deeds, was, !was);
            }
            Act::Yes => {
                self.turn(mind, &mut deeds, was, !was);
                deeds.focus = Some(self.id.clone());
            }
            Act::No => {
                mind.asks = false;
                deeds.focus = Some(self.id.clone());
            }
            Act::Down(_) if press.button == 0 && !self.p.off() && !self.locked() => {
                mind.live = true;
                mind.down = true;
                mind.held = false;
                let stamp = mind.renew();
                deeds.later.push((self.holds() as u32, Act::Held(stamp)));
            }
            Act::Up if mind.down && !mind.held => {
                mind.renew();
            }
            Act::Held(stamp) if *stamp == mind.stamp && mind.down => {
                self.ask(mind, &mut deeds, was, !was);
                mind.held = true;
            }
            Act::Hush(stamp) if *stamp == mind.stamp => mind.undo = None,
            Act::Expire(stamp) if *stamp == mind.stamp && was => self.turn(mind, &mut deeds, was, false),
            Act::Undo => {
                self.turn(mind, &mut deeds, was, !was);
                mind.undo = None;
                deeds.focus = Some(self.id.clone());
            }
            _ => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &bool, slots: Slots<N>) -> Part<N> {
        let p = &self.p;
        let shown = *value != mind.ghost("");
        let mixed = p.mixed() && !shown;
        let layout = self.layout();
        let face = Face {
            look: &p.look,
            mark: p.mark.as_deref(),
            motion: p.motion.as_deref(),
            own: p.icon.as_ref(),
            off: p.off_icon.as_ref(),
            box_class: p.box_class.as_deref(),
            radio: false,
        };
        let track = self.track.as_ref();
        let said = self.said(mind, *value);
        let hinted = said.is_some() || p.hint.is_some();
        let input = Part {
            main: true,
            ..face
                .input(&self.id, shown, mixed)
                .put("name", p.name.clone())
                .put("value", p.value.clone())
                .when(p.off(), "disabled", "")
                .when(self.has("required"), "required", "")
                .when(self.has("autofocus"), "autofocus", "")
                .when(self.locked(), "aria-readonly", "true")
                .when(self.busy(), "aria-busy", "true")
                .when(said.as_ref().is_some_and(|(tone, _)| *tone == "bad"), "aria-invalid", "true")
                .put("aria-describedby", hinted.then(|| format!("{}-hint", self.id)))
                .put("aria-label", track.filter(|_| p.label.is_none() && slots.kids.is_empty()).and_then(Track::name))
                .on("click", Act::Tick(String::new()))
        };
        let mut boxed = match track {
            Some(track) => track.control(&face, input, self.busy()),
            None => face.boxed(input).all(self.busy().then(spinner)),
        };
        if self.holds() > 0 {
            boxed = boxed.add(part("span", "ot-ck-charge").set("aria-hidden", "true").add(Kid::Draw("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"10.5\"/></svg>".into())));
        }
        let mut row = part("label", "ot-ck-item")
            .set("data-as", layout)
            .when(p.off(), "data-off", "true")
            .when(self.busy(), "data-busy", "true")
            .when(self.has("end"), "data-end", "true")
            .when(self.has("hide_box"), "data-boxless", "true")
            .when(self.has("strike"), "data-strike", "true")
            .when(mind.down && !mind.held, "data-down", "true")
            .when(mind.shakes > 0, "data-shake", if mind.shakes % 2 == 0 { "even" } else { "odd" });
        if self.holds() > 0 {
            row = row.on("pointerdown", Act::Down(String::new())).on("pointerup", Act::Up).on("pointerleave", Act::Up).on("pointercancel", Act::Up);
        }
        row = row.all(track.and_then(|track| track.side(0))).add(boxed).all(track.and_then(|track| track.side(1)));
        row = row.all(self.face()).all(self.words(mind, *value, slots.kids));
        if let Some(detail) = &p.detail {
            row = row.add(part("span", "ot-ck-detail").say(detail.clone()));
        }
        if self.locked() {
            row = row.add(sign("ot-ck-lock", icons::lock()));
        }
        let mut line = part("div", "ot-ck-line").add(row);
        if let Some(tip) = &p.tip {
            line = line.add(part("button", "ot-ck-tip").set("type", "button").set("aria-label", tip.clone()).add(Kid::from(Visual::from(icons::info()))).add(part("span", "ot-ck-bubble").set("aria-hidden", "true").say(tip.clone())));
        }
        if mind.undo.is_some() {
            line = line.add(undo_button().key("undo"));
        }
        let base = match layout {
            "plain" if self.has("end") || self.has("hide_box") || track.is_some_and(|track| !track.indents()) => "ot-ck-one",
            "plain" => "ot-ck-one ot-ck-under",
            "chip" => "ot-ck-one",
            _ => "ot-ck-one ot-ck-wide",
        };
        let mut root = face.root(&self.uid, base, mind);
        if let Some(track) = track {
            root = track.dress(root);
        }
        root = root.add(line);
        if let Some(question) = self.question(!*value).filter(|_| mind.asks) {
            root = root.add(question_box(&self.id, question, p.yes.as_ref(), p.no.as_ref()));
        }
        let reveals = slots.reveal.is_some();
        if let Some(reveal) = slots.reveal {
            root = root.add(part("div", "ot-ck-more").when(*value, "data-open", "true").add(part("div", "").add(Kid::Own(reveal))));
        }
        if let Some((tone, text)) = said {
            root = root.add(message(&self.id, tone, &text));
        }
        let mut more = String::new();
        if self.holds() > 0 {
            more.push_str(&format!(".ot-ck-{}{{--ck-hold:{}ms}}", self.uid, self.holds()));
        }
        more.extend(track.map(|track| track.css(&self.uid)));
        let asks = p.confirm.is_some() || track.is_some_and(|track| track.ask.is_some());
        let wants = Wants {
            layouts: layout != "plain" || self.has("hide_box"),
            extras: p.tip.is_some() || asks || reveals || self.holds() > 0,
            shape: track.map(|track| track.sheet(&face)).unwrap_or_default(),
            ..Wants::new(&p.look, p.motion.as_ref().filter(|_| track.is_none()))
        };
        root.add(samples()).add(face.style(&wants, &more))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.p.hotkey.iter().map(|keys| (keys.clone(), Act::Flip)).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, _: &Mind, value: &bool) -> String {
        if *value { "on" } else { "off" }.into()
    }

    fn load(&self, _: &mut Mind, text: &str) -> bool {
        text == "on"
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}

