use std::collections::BTreeSet;
use std::rc::Rc;

use super::card::{card, percent, Classes, Face, Own};
use super::note::ToastNote;
use super::paint::{hue, rule};
use super::queue::{self, Toasts};
use super::room::{Deed, Finger, Mode, Out, Room, Rules, Seat, Way};
use super::words::{Speech, ToastPairs, Word};
use super::SHADE;
use crate::kit::tick::toast_css::{looks, sheet};
use crate::kit::tick::{part, Act, Kid, Part};
use crate::{Look, Num, Radius, Size, Variant};

pub type Drawn<N> = Rc<dyn Fn(ToastNote) -> N>;
pub type Told = Rc<dyn Fn(Vec<ToastNote>)>;

pub fn drawer<N>(draw: impl Fn(ToastNote) -> N + 'static) -> Drawn<N> {
    Rc::new(draw)
}

pub fn teller(tell: impl Fn(Vec<ToastNote>) + 'static) -> Told {
    Rc::new(tell)
}

props! {
    Toaster [
        "top", "bottom", "left", "right", "center", "inline", "framed", "list", "one", "island", "strip", "line", "ring", "border", "noclose", "haptic", "sound", "quiet", "compact", "roomy", "rim", "aurora", "neon",
        "clay", "crystal", "holo", "terminal", "paper", "metal", "pill",
    ] {
        name: String,
        queue: &'static str,
        max: Num,
        time: Num,
        width: Num,
        height: Num,
        gap: Num,
        edge: Num,
        hotkey: String,
        lang: String,
        words: ToastPairs,
        looks: String,
        remember: String,
        past: Told,
        draw: Drawn<N>,
        card_class: String,
        title_class: String,
        text_class: String,
        icon_class: String,
        close_class: String,
        button_class: String,
        badge_class: String,
    }
}

#[derive(Clone)]
pub struct Kit<N> {
    pub queue: &'static str,
    pub rules: Rules,
    pub uid: String,
    look: Look,
    looks: String,
    name: Option<String>,
    sizes: String,
    clock: Option<&'static str>,
    hotkey: Option<String>,
    remember: Option<String>,
    past: Option<Told>,
    draw: Option<Drawn<N>>,
    classes: Classes,
}

pub fn words_of(look: &Look) -> String {
    let mut out: Vec<&str> = looks().filter(|name| look.has(name)).collect();
    out.push(match look.variant {
        Some(Variant::Glass) => "glass",
        Some(Variant::Solid | Variant::Raised | Variant::Shadow | Variant::Glow) => "solid",
        Some(Variant::Soft) => "soft",
        Some(Variant::Outline | Variant::Dashed) => "outline",
        Some(Variant::Gradient) => "gradient",
        _ => "",
    });
    out.push(match look.radius {
        Some(Radius::None) => "square",
        Some(Radius::Full) => "round",
        _ => "",
    });
    out.push(match (look.sized, look.size) {
        (true, Size::Xs | Size::Sm) => "compact",
        (true, Size::Lg | Size::Xl) => "roomy",
        _ => "",
    });
    out.retain(|word| !word.is_empty());
    out.join(" ")
}

pub fn clock_of(look: &Look) -> Option<&'static str> {
    ["line", "ring", "border"].into_iter().find(|name| look.has(name))
}

fn long(value: &Num) -> String {
    let value = value.get().max(0.0);
    format!("{value}px")
}

impl<N> Kit<N> {
    pub fn new(mut p: Toaster<N>, uid: &str) -> Kit<N> {
        let island = p.look.has("island");
        let mode = match () {
            () if island || p.look.has("one") => Mode::One,
            () if p.look.has("list") => Mode::List,
            () if p.look.has("strip") => Mode::One,
            () => Mode::Pile,
        };
        let usual = if mode == Mode::List { 5 } else { 3 };
        let mut looks = words_of(&p.look);
        if let Some(more) = p.looks.take() {
            looks = format!("{looks} {more}");
        }
        let mut sizes = String::from(match () {
            () if p.look.has("strip") => "--ts-w:100%;--ts-edge:0px;--ts-gap:0px;",
            () if island => "--ts-edge:.75rem;",
            () => "",
        });
        for (name, value) in [("w", &p.width), ("gap", &p.gap), ("edge", &p.edge)] {
            if let Some(value) = value {
                sizes += &format!("--ts-{name}:{};", long(value));
            }
        }
        if let Some(height) = p.height.filter(|_| p.look.has("framed")) {
            sizes += &format!("--ts-clip:2.5rem;position:relative;inset:auto;width:100%;height:{};", long(&height));
        }
        Kit {
            queue: p.queue.unwrap_or(""),
            rules: Rules {
                mode,
                top: p.look.has("top") || island && !p.look.has("bottom"),
                newest: island && !p.look.has("one"),
                max: p.max.map_or(usual, |max| max.get().clamp(1.0, 20.0) as usize),
                time: p.time.map(|time| time.get().clamp(0.0, 86_400_000.0) as u32),
                speech: Speech { lang: p.lang.take(), own: p.words.take().unwrap_or_default() },
            },
            uid: uid.into(),
            looks: looks.trim().into(),
            name: p.name.take(),
            sizes,
            clock: clock_of(&p.look),
            hotkey: p.hotkey.take(),
            remember: p.remember.take(),
            past: p.past.take(),
            draw: p.draw.take(),
            classes: Classes {
                card: p.card_class.take(),
                title: p.title_class.take(),
                text: p.text_class.take(),
                icon: p.icon_class.take(),
                close: p.close_class.take(),
                button: p.button_class.take(),
                badge: p.badge_class.take(),
            },
            look: p.look,
        }
    }

    fn alone(&self) -> bool {
        !self.look.has("inline") && !self.look.has("framed")
    }

    fn deck(&self) -> String {
        self.look.id.clone().unwrap_or_else(|| format!("{}-deck", self.uid))
    }

    fn lift(&self) -> String {
        format!("{}-lift", self.uid)
    }

    pub fn lifts(&self, out: &Out) -> Vec<String> {
        if self.alone() { vec![self.lift(); out.raise] } else { Vec::new() }
    }

    pub fn hotkey(&self) -> String {
        self.hotkey.clone().or_else(|| self.alone().then(|| "f8".into())).unwrap_or_default()
    }

    pub fn elsewhere(&self) -> bool {
        queue::rests(self.queue).iter().any(|other| *other != self.uid)
    }

    pub fn holds(&self, holds: bool) {
        queue::rest(self.queue, &self.uid, holds);
    }

    pub fn feels(&self) -> (bool, bool) {
        (self.look.has("haptic"), self.look.has("sound"))
    }

    pub fn id(&self, key: u32) -> String {
        format!("{}-{key}", self.uid)
    }

    pub fn remembers(&self) -> Option<&str> {
        self.remember.as_deref()
    }

    pub fn send(&self, out: &Out) {
        for (id, count) in &out.count {
            queue::count(self.queue, *id, *count);
        }
        for (id, slot, value) in &out.tell {
            queue::tell(self.queue, *id, slot, value);
        }
        for (id, why) in &out.shut {
            queue::shut(self.queue, *id, why);
        }
        if out.recall {
            Toasts::of(self.queue).recall();
        }
        if !out.shut.is_empty() || out.recall {
            self.report();
        }
    }

    pub fn report(&self) {
        if let Some(past) = &self.past {
            past(queue::past(self.queue));
        }
    }

    pub fn sweep(&self) {
        for token in queue::homes(self.queue) {
            if !queue::alive(&token) {
                queue::strip(self.queue, &token);
            }
        }
    }

    fn face<'a>(&'a self, room: &Room, seat: &'a Seat, front: bool) -> Face<'a> {
        let look = format!("{} {}", self.looks, seat.note.look);
        Face {
            speech: &self.rules.speech,
            clock: self.clock.filter(|_| front || self.rules.mode != Mode::Pile),
            classes: &self.classes,
            closable: !self.look.has("noclose") && !look.split_whitespace().any(|word| word == "noclose"),
            seat: Some(seat),
            laps: room.laps,
            copied: room.copied == Some(seat.key),
            look: look.trim().into(),
        }
    }

    fn row(&self, room: &Room, seat: &Seat, at: usize) -> Part<N> {
        let island = self.look.has("island");
        let face = self.face(room, seat, at == 0);
        let key = seat.key;
        let pull = room.pull.filter(|pull| pull.key == key && pull.far);
        let mut own = Own::default();
        if let Some(draw) = &self.draw {
            own.whole = Some(draw(seat.note.clone()));
        }
        let mut body = card(&seat.note, &face, own)
            .set("id", self.id(key))
            .set("tabindex", "-1")
            .on("pointerdown", Act::Toast(Deed::Grab(key, None)))
            .on("pointerup", Act::Toast(Deed::Let))
            .on("pointercancel", Act::Toast(Deed::Lost))
            .on("keydown", Act::Toast(Deed::Key(key)))
            .on("focusin", Act::Toast(Deed::Focus(key)));
        if room.pull.is_some() {
            body = body.on("pointermove", Act::Toast(Deed::Drag));
        }
        if face.has("island") {
            body = body.set("data-size", size(&seat.note));
        }
        let gone = seat.gone.map(|way| match way {
            Way::Again => "again",
            way => way.thrown().unwrap_or("time"),
        });
        part("li", "ot-ts-row")
            .set("data-n", key.to_string())
            .put("data-at", seat.here().then(|| at.min(4).to_string()))
            .put("data-gone", gone.map(Into::into))
            .put("data-back", (at > 0 && !seat.gone.is_some_and(|way| way.thrown().is_some())).then(|| at.min(4).to_string()))
            .when(at >= self.rules.max, "data-deep", "")
            .when(pull.is_some(), "data-pull", "")
            .key(if island { "island".into() } else { format!("row {key}") })
            .add(part("div", "ot-ts-lay").add(body))
    }

    fn rows(&self, room: &Room) -> Vec<Part<N>> {
        let open = room.open();
        let shown = room.shown(&self.rules);
        if self.look.has("island") {
            let now = room.seats.iter().find(|seat| shown.contains(&seat.key)).or_else(|| room.seats.iter().find(|seat| !seat.here()));
            return now.map(|seat| self.row(room, seat, 0)).into_iter().collect();
        }
        let mut at = 0;
        let mut out = Vec::new();
        for seat in &room.seats {
            if !seat.here() {
                out.push(self.row(room, seat, at));
                continue;
            }
            if !shown.contains(&seat.key) {
                continue;
            }
            if self.rules.mode != Mode::Pile || open || at <= self.rules.max {
                out.push(self.row(room, seat, at));
            }
            at += 1;
        }
        out
    }

    fn live(&self, room: &Room) -> String {
        let mut out = String::new();
        let scope = format!(".ot-ts-{}", self.uid);
        for seat in &room.seats {
            let mut vars = String::new();
            if seat.all > 0.0 && self.clock.is_some() {
                vars += &format!("--ts-time:{:.0}ms;--ts-from:-{:.0}ms;", seat.all, seat.begun);
            }
            if let Some(pull) = room.pull.filter(|pull| pull.key == seat.key && pull.far) {
                vars += &format!("--ts-{}:{:.1}px;", if pull.across { "x" } else { "y" }, pull.shift);
            }
            if !vars.is_empty() {
                out += &format!("{scope} .ot-ts-row[data-n=\"{}\"]{{{vars}}}", seat.key);
            }
        }
        out
    }

    pub fn draw(&self, room: &Room) -> Part<N> {
        let mut want = BTreeSet::from(["host"]);
        let sizes = if self.sizes.is_empty() { String::new() } else { format!(".ot-ts.ot-ts-{}{{{}}}", self.uid, self.sizes) };
        want.extend(self.clock);
        let notes: Vec<&ToastNote> = room.seats.iter().map(|seat| &seat.note).collect();
        let hues = paints(&notes, &self.looks, &mut want);
        let speech = &self.rules.speech;
        let here = room.here().count();
        let place = |words: [(&str, &'static str); 3], usual| words.into_iter().find(|(word, _)| self.look.has(word)).map_or(usual, |(_, name)| name);
        let across = place([("center", "center"), ("left", "left"), ("right", "right")], if self.look.has("island") || self.look.has("strip") { "center" } else { "end" });
        let inside = ["framed", "inline"].into_iter().find(|word| self.look.has(word));
        let line = |class: &str, role: &str, said: &(u32, String)| {
            part("p", class).set("role", role).set("aria-live", if role == "alert" { "assertive" } else { "polite" }).set("aria-atomic", "true").all((!said.1.is_empty()).then(|| part::<N>("span", "").key(said.0.to_string()).say(said.1.clone())))
        };
        let mut lane = part("ol", "ot-ts-lane")
            .key("lane")
            .set("role", "list")
            .when(room.open() || self.rules.mode != Mode::Pile, "data-open", "")
            .when(room.rests(), "data-rest", "")
            .when(here > 1 && room.open(), "data-many", "")
            .when(here > 5, "data-long", "")
            .set("data-x", across)
            .on("pointerenter", Act::Toast(Deed::Enter))
            .on("pointerleave", Act::Toast(Deed::Leave))
            .all(self.rows(room));
        if !room.waiting.is_empty() {
            let more = part("button", "ot-ts-chip ot-ts-new").set("type", "button").on("click", Act::Toast(Deed::Admit)).say(speech.count(Word::New, room.waiting.len()));
            lane = lane.add(part("li", "").key("new").add(more));
        }
        let mut root = part("section", self.look.finish(&format!("ot-ts ot-ts-{} {SHADE}", self.uid)))
            .set("aria-label", self.name.clone().unwrap_or_else(|| speech.say(Word::Name)))
            .put("id", if inside.is_none() { Some(self.deck()) } else { self.look.id.clone() })
            .when(inside.is_none(), "popover", "manual")
            .set("data-y", if self.rules.top { "top" } else { "bottom" })
            .set("data-x", across)
            .put("data-in", inside.map(Into::into))
            .on("focusout", Act::Toast(Deed::Blur));
        root.main = true;
        root = root
            .add(part("style", "").key("sheet").add(Kid::Text(sheet(&want, &hues, &sizes))))
            .add(part("style", "").key("live").add(Kid::Text(self.live(room))));
        if !self.look.has("quiet") {
            root = root.add(line("ot-ts-sr", "status", &room.quiet).key("quiet")).add(line("ot-ts-sr", "alert", &room.loud).key("loud"));
        }
        if inside.is_none() {
            root = root.add(part("button", "").key("lift").set("type", "button").set("id", self.lift()).set("hidden", "").set("popovertarget", self.deck()).set("popovertargetaction", "toggle"));
        }
        if room.pull.is_some_and(|pull| pull.far) {
            root = root.add(part("div", "ot-ts-hold").key("hold").on("pointermove", Act::Toast(Deed::Drag)).on("pointerup", Act::Toast(Deed::Let)));
        }
        root = root.add(lane);
        if here > 1 {
            let chip = |deed: Deed, word: Word| part::<N>("button", "ot-ts-chip").set("type", "button").on("click", Act::Toast(deed)).say(speech.say(word));
            root = root.add(part("div", "ot-ts-tools").key("tools").all(room.pinned.then(|| chip(Deed::Less, Word::Less).key("less"))).add(chip(Deed::Clear, Word::Clear).key("clear")));
        }
        root
    }

    pub fn act(&self, room: &mut Room, deed: Deed, finger: &Finger, now: f64) -> Out {
        room.act(deed, finger, now, &self.rules)
    }

    pub fn sync(&self, room: &mut Room, now: f64) -> Out {
        room.sync(queue::sheet(self.queue).1.notes, now, &self.rules)
    }
}

fn size(note: &ToastNote) -> &'static str {
    let more = !note.rows.is_empty() || !note.files.is_empty() || note.field.is_some() || !note.choices.is_empty() || !note.image.is_empty() || note.steps.is_some() || note.progress.is_some();
    let letters = note.title.chars().count().max(note.text.chars().count()) + note.buttons.len() * 8;
    match letters {
        _ if more => "x",
        0..=14 => "s",
        15..=24 => "m",
        _ => "l",
    }
}

pub fn paints(notes: &[&ToastNote], look: &str, want: &mut BTreeSet<&'static str>) -> String {
    let (mut hues, mut values) = (BTreeSet::new(), BTreeSet::new());
    let known: Vec<&'static str> = looks().collect();
    let wear = |text: &str, want: &mut BTreeSet<&'static str>| want.extend(known.iter().copied().filter(|name| text.split_whitespace().any(|word| word == *name)));
    wear(look, want);
    for note in notes {
        hues.insert(hue(note));
        wear(&note.look, want);
        let music = want.contains("music");
        for (on, name) in [
            (!note.avatar.is_empty(), "face"),
            (!note.date.is_empty(), "date"),
            (note.progress.is_some() || !note.files.is_empty(), "bar"),
            (note.steps.is_some(), "steps"),
            (!note.files.is_empty(), "files"),
            (!note.rows.is_empty(), "rows"),
            (!note.code.is_empty(), "code"),
            (!note.choices.is_empty(), "choices"),
            (note.field.is_some(), "field"),
            (!note.image.is_empty() && !music, "pic"),
            (!note.amount.is_empty(), "amount"),
        ] {
            if on {
                want.insert(name);
            }
        }
        values.extend(note.progress.map(percent));
        values.extend(note.files.iter().map(|file| if file.failed { "100".into() } else { percent(file.progress) }));
    }
    let mut out: String = hues.iter().map(|hue| rule(hue)).collect();
    for value in values {
        out += &format!(".ot-ts-bar[data-v=\"{value}\"]>i{{width:{value}%}}");
    }
    out
}

#[macro_export]
macro_rules! toaster {
    () => { $crate::__go!(@start toaster Toaster;) };
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_toaster!([$($o)*] $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start toaster Toaster; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_toaster {
    ([] $p:ident $a:tt) => { $crate::__toaster_host!($p $a) };
    ([kid $($o:tt)*] $p:ident [$($a:tt)*]) => {
        section![class: $p.region(), aria-label: $p.name.take().unwrap_or_else(|| "Notifications".into()), aria-live: "polite", id: $p.look.id.take(), $($a)*
            ::std::mem::take(&mut $p.kids)]
    };
    ([$one:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_toaster!([$($o)*] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toaster_host {
    ($p:ident $a:tt) => {{
        type __Kit = $crate::kit::toast::deck::Kit<Node>;
        type __Room = $crate::kit::toast::room::Room;
        type __Deed = $crate::kit::toast::room::Deed;
        #[derive(Clone)]
        struct __Run {
            kit: ::std::rc::Rc<__Kit>,
            room: State<__Room>,
        }
        fn __send(run: &__Run, out: $crate::kit::toast::room::Out) {
            run.kit.send(&out);
            for __lift in run.kit.lifts(&out) {
                ::otttter::functions::files::ask(&__lift);
            }
            let (__haptic, __sound) = run.kit.feels();
            if let ::core::option::Option::Some(__kind) = &out.feel {
                let (__pulse, __tones) = $crate::kit::toast::feel(__kind);
                if __haptic {
                    vibrate::pattern(__pulse);
                }
                if __sound {
                    for (__wait, __tone) in __tones.iter().copied() {
                        timer::after(__wait, move || audio::play(&audio::Tone { frequency: __tone, milliseconds: 90, volume: 0.05, ..::core::default::Default::default() }));
                    }
                }
            }
            if let ::core::option::Option::Some(__text) = &out.copy {
                ::otttter::functions::clipboard::write(__text);
            }
            for __key in out.blur {
                page::blur(&run.kit.id(__key));
            }
            for __key in out.focus {
                let __id = run.kit.id(__key);
                timer::after(30, move || page::focus(&__id));
            }
            for (__wait, __deed) in out.later {
                let __later = ::core::clone::Clone::clone(run);
                timer::after(__wait, move || __go(&__later, __deed, &::core::default::Default::default()));
            }
        }
        fn __go(run: &__Run, deed: __Deed, finger: &$crate::kit::toast::room::Finger) {
            let __before = run.room.get();
            let mut __room = __before.clone();
            let __out = run.kit.act(&mut __room, deed, finger, time::now());
            if __room.holds() != __before.holds() {
                run.kit.holds(__room.holds());
            }
            if __room != __before {
                run.room.set(__room);
            }
            __send(run, __out);
        }
        fn __sync(run: &__Run) {
            let mut __room = run.room.get();
            let __out = run.kit.sync(&mut __room, time::now());
            run.room.set(__room);
            __send(run, __out);
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &__Run, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                if let $crate::kit::tick::Act::Toast(__deed) = __act {
                    let __mine = ::core::clone::Clone::clone(run);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __go(&__mine, __deed, &$crate::kit::toast::room::Finger { x: __e.x, y: __e.y, buttons: __e.buttons, touch: __e.pointer_type == "touch", key: __e.key, value: __e.value });
                    })) });
                }
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, ::std::mem::take(own));
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __host(p: $crate::kit::Toaster<Node>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __room: State<__Room> = state(::core::default::Default::default());
            let __run = __Run { kit: ::std::rc::Rc::new(__Kit::new(p, &__uid)), room: __room };
            $crate::kit::toast::queue::plug($crate::__toast_wire!());
            let __mine = __run.clone();
            effect_with_cleanup((), move || {
                let __queue = __mine.kit.queue;
                if let ::core::option::Option::Some(__name) = __mine.kit.remembers() {
                    if $crate::kit::toast::queue::past(__queue).is_empty() {
                        if let ::core::option::Option::Some(__text) = storage::local::get(__name) {
                            $crate::kit::toast::queue::set_past(__queue, $crate::kit::toast::queue::Sheet::read(&__text).notes);
                        }
                    }
                }
                __mine.kit.sweep();
                __mine.kit.report();
                __sync(&__mine);
                __go(&__mine, __Deed::Hidden(::otttter::functions::visibility::hidden()), &::core::default::Default::default());
                let __one = __mine.clone();
                let __notes = ::otttter::functions::__private::open(&$crate::kit::toast::queue::place(__queue, ""), move || __sync(&__one));
                let __two = __mine.clone();
                let __past = ::otttter::functions::__private::open(&$crate::kit::toast::queue::place(__queue, "-past"), move || {
                    __two.kit.report();
                    if let ::core::option::Option::Some(__name) = __two.kit.remembers() {
                        storage::local::set(__name, &$crate::kit::toast::queue::Sheet { last: 1, notes: $crate::kit::toast::queue::past(__two.kit.queue) }.write());
                    }
                });
                let __three = __mine.clone();
                let __eyes = ::otttter::functions::visibility::watch(move |__hidden| __go(&__three, __Deed::Hidden(__hidden), &::core::default::Default::default()));
                let __four = __mine.clone();
                let __walk = ::otttter::functions::navigate::follow(move |_| {
                    for __wait in [60, 700, 2_500] {
                        let __kit = ::std::rc::Rc::clone(&__four.kit);
                        timer::after(__wait, move || __kit.sweep());
                    }
                });
                let __five = __mine.clone();
                let __others = ::otttter::functions::__private::open(&$crate::kit::toast::queue::place(__queue, "-rest"), move || __go(&__five, __Deed::Elsewhere(__five.kit.elsewhere()), &::core::default::Default::default()));
                move || {
                    __mine.kit.holds(false);
                    for __watch in [__notes, __past, __eyes, __walk, __others] {
                        __watch.stop();
                    }
                }
            });
            let __keys = __run.kit.hotkey();
            let __mine = __run.clone();
            hotkey(&__keys, move || __go(&__mine, __Deed::Hotkey, &::core::default::Default::default()));
            __node(__run.kit.draw(&__room.get()), &__run, &mut own)
        }
        let (__own, _) = $crate::__pk_split!($a, ["-"]);
        __host($p, __own)
    }};
}
