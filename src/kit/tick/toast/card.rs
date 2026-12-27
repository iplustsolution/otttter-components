use super::note::{ToastButton, ToastFile, ToastNote};
use super::paint::{hue, slug};
use super::room::{Deed, Seat};
use super::words::{Speech, Word};
use crate::kit::tick::{part, sign, Act, Kid, Part};
use crate::kit::when::tongue;
use crate::{icons, tw, Visual};

const DISC: &str = "<circle class=\"ot-ts-bg\" cx=\"10\" cy=\"10\" r=\"10\"/>";
const PEAK: &str = "<path class=\"ot-ts-bg\" d=\"M8.27 1.9a2 2 0 0 1 3.46 0l7.6 13.1a2 2 0 0 1-1.73 3H2.4a2 2 0 0 1-1.73-3z\"/>";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Classes {
    pub card: Option<String>,
    pub title: Option<String>,
    pub text: Option<String>,
    pub icon: Option<String>,
    pub close: Option<String>,
    pub button: Option<String>,
    pub badge: Option<String>,
}

pub struct Face<'a> {
    pub speech: &'a Speech,
    pub look: String,
    pub clock: Option<&'static str>,
    pub classes: &'a Classes,
    pub closable: bool,
    pub seat: Option<&'a Seat>,
    pub laps: u32,
    pub copied: bool,
}

pub struct Own<N> {
    pub mark: Option<N>,
    pub actions: Vec<N>,
    pub kids: Vec<N>,
    pub close: Option<N>,
    pub whole: Option<N>,
}

impl<N> Default for Own<N> {
    fn default() -> Self {
        Own { mark: None, actions: Vec::new(), kids: Vec::new(), close: None, whole: None }
    }
}

impl Face<'_> {
    pub fn has(&self, word: &str) -> bool {
        self.look.split_whitespace().any(|own| own == word)
    }

    fn act<N>(&self, piece: Part<N>, event: &'static str, deed: impl FnOnce(u32) -> Deed) -> Part<N> {
        match self.seat {
            Some(seat) if seat.here() || seat.gone == Some(super::room::Way::Time) => piece.on(event, Act::Toast(deed(seat.key))),
            _ => piece,
        }
    }

    fn press<N>(&self, piece: Part<N>, place: usize) -> Part<N> {
        let piece = self.act(piece, "click", |key| Deed::Press(key, place));
        self.act(piece, "pointerdown", |key| Deed::Grab(key, Some(place)))
    }

    fn row(&self) -> bool {
        self.has("pill") || self.has("island") || self.has("strip")
    }
}

fn svg<N>(draw: &str) -> Kid<N> {
    Kid::Draw(format!("<svg class=\"ot-ts-shape\" viewBox=\"0 0 20 20\" fill=\"none\" aria-hidden=\"true\">{draw}</svg>"))
}

pub fn glyph(kind: &str) -> Option<String> {
    let stroke = |path: &str| format!("<path class=\"ot-ts-ink\" d=\"{path}\"/>");
    let shape = match kind {
        "good" | "success" => format!("{DISC}{}", stroke("M5.9 10.4l2.8 2.8 5.5-5.8")),
        "bad" | "danger" | "error" => format!("{DISC}{}{}", stroke("M7 7l6 6"), stroke("M13 7l-6 6")),
        "warn" | "warning" | "caution" => format!("{PEAK}{}{}", stroke("M10 6.9v4.4"), stroke("M10 14.4v.02")),
        "info" | "neutral" | "note" => format!("{DISC}{}{}", stroke("M10 9.3v4.6"), stroke("M10 6.2v.02")),
        "important" => format!("{DISC}{}{}", stroke("M10 5.6v5"), stroke("M10 14v.02")),
        "tip" | "discovery" | "ai" => format!("{DISC}<path class=\"ot-ts-star\" d=\"M10 4.2c.5 3.500 2.300 5.300 5.800 5.800-3.500.5-5.300 2.300-5.800 5.800-.5-3.500-2.300-5.300-5.800-5.800 3.500-.5 5.300-2.300 5.800-5.800z\"/>"),
        _ => return None,
    };
    Some(shape)
}

fn day(date: &str, speech: &Speech) -> (String, String) {
    let mut iso = date.split('-');
    if let (Some(_), Some(Ok(month)), Some(Ok(day))) = (iso.next(), iso.next().map(str::parse::<u32>), iso.next().map(str::parse::<u32>)) {
        return (tongue(speech.lang.as_deref()).short_month(month).into(), day.to_string());
    }
    let (month, day) = date.trim().rsplit_once(' ').unwrap_or(("", date));
    (month.into(), day.into())
}

fn picture(source: &str) -> bool {
    source.contains('/') || source.starts_with("data:")
}

fn image<N>(class: &str, source: &str) -> Part<N> {
    part("img", class).set("src", source).set("alt", "").set("loading", "lazy").set("draggable", "false")
}

fn mark<N>(note: &ToastNote, face: &Face, own: Option<N>) -> Option<Part<N>> {
    let base = |more: &str| tw(&format!("ot-ts-mark{more}"), face.classes.icon.as_deref());
    if let Some(own) = own {
        return Some(part("span", base(" ot-ts-own")).set("aria-hidden", "true").add(Kid::Own(own)));
    }
    if !note.avatar.is_empty() {
        let inner: Kid<N> = if picture(&note.avatar) { image("ot-ts-img", &note.avatar).into() } else { Kid::Text(note.avatar.clone()) };
        let mut out = part("span", base(" ot-ts-face")).set("aria-hidden", "true").add(part("span", "ot-ts-head").add(inner));
        if face.has("call") {
            out = out.add(part("span", "ot-ts-wave")).add(part("span", "ot-ts-wave"));
        } else if let Some(shape) = glyph(&note.kind).filter(|_| !matches!(note.kind.as_str(), "neutral" | "info" | "note")) {
            out = out.add(part("span", "ot-ts-small").key(note.kind.clone()).add(svg(&shape)));
        }
        return Some(out);
    }
    if !note.date.is_empty() {
        let (month, day) = day(&note.date, face.speech);
        return Some(part("span", base(" ot-ts-date")).set("aria-hidden", "true").add(part("span", "").say(month)).add(part("span", "").say(day)));
    }
    if face.has("music") && !note.image.is_empty() {
        let bars = part("span", "ot-ts-eq").all((0..4).map(|_| part::<N>("i", "")));
        return Some(part("span", base(" ot-ts-cover")).set("aria-hidden", "true").add(image("ot-ts-img", &note.image)).add(bars));
    }
    let mut own = note.visual();
    if own.is_none() && !note.busy() {
        own = match () {
            () if face.has("achievement") => Some(icons::trophy().into()),
            () if face.has("call") => Some(icons::phone().into()),
            () if face.has("update") => Some(icons::rocket().into()),
            () => None,
        };
    }
    if let Some(visual) = own.filter(|_| !note.busy()) {
        let class = if matches!(visual, Visual::Svg(_)) { " ot-ts-own" } else { " ot-ts-own ot-ts-emoji" };
        let mut out = part("span", base(class)).set("aria-hidden", "true").add(part("span", "ot-ts-pop").key(note.kind.clone()).add(Kid::from(visual)));
        if face.has("achievement") {
            out = out.add(part("span", "ot-ts-party").all((0..14).map(|_| part::<N>("i", ""))));
        }
        return Some(out);
    }
    let shape = glyph(&note.kind);
    if shape.is_none() && !note.busy() {
        return None;
    }
    let mut out = part("span", base("")).set("aria-hidden", "true").when(note.busy(), "data-busy", "").add(part("span", "ot-ts-arc").key("arc"));
    if let Some(shape) = shape {
        out = out.add(part("span", "ot-ts-pop").key(note.kind.clone()).add(svg(&shape)));
    }
    Some(out)
}

fn clock<N>(face: &Face, kind: &str) -> Part<N> {
    let ring = "<svg viewBox=\"0 0 28 28\" fill=\"none\" aria-hidden=\"true\"><circle cx=\"14\" cy=\"14\" r=\"13\"/></svg>";
    let out = part("span", "ot-ts-clock").set("aria-hidden", "true").set("data-kind", kind).key(format!("clock {} {}", face.laps, face.seat.map_or(0, |seat| seat.told + seat.nod)));
    if kind == "ring" { out.add(Kid::Draw(ring.into())) } else { out }
}

fn fold<N>(name: &'static str, now: Option<Part<N>>, was: Option<Part<N>>) -> Option<Part<N>> {
    let gone = now.is_none();
    let inner = now.or(was)?;
    Some(part("div", "ot-ts-fold").set("data-part", name).when(gone, "data-gone", "").key(name).add(part("div", "ot-ts-in").add(inner)))
}

fn title<N>(note: &ToastNote, was: Option<&ToastNote>, face: &Face) -> Part<N> {
    let kind = face.speech.kind(&note.kind).filter(|_| face.seat.is_some());
    let mut line = part("div", "ot-ts-title")
        .key("title")
        .add(
            part("p", tw("ot-ts-now", face.classes.title.as_deref()))
                .key(note.title.clone())
                .all(kind.map(|kind| part::<N>("span", "ot-ts-sr").say(format!("{kind}: "))))
                .say(note.title.clone()),
        );
    if let Some(old) = was.filter(|old| old.title != note.title) {
        line = line.add(part("p", tw("ot-ts-now ot-ts-was", face.classes.title.as_deref())).key(format!("was {}", old.title)).set("aria-hidden", "true").say(old.title.clone()));
    }
    if !note.badge.is_empty() {
        line = line.add(part("span", tw("ot-ts-badge", face.classes.badge.as_deref())).key("badge").say(note.badge.clone()));
    }
    if note.count > 1 {
        line = line.add(
            part("span", "ot-ts-count")
                .key(format!("count {}", note.count))
                .add(part("span", "").set("aria-hidden", "true").say(format!("\u{d7}{}", note.count)))
                .add(part("span", "ot-ts-sr").say(face.speech.count(Word::Times, note.count as usize))),
        );
    }
    line
}

fn heading<N>(note: &ToastNote, face: &Face) -> Option<Part<N>> {
    let stamp = !note.stamp.is_empty() && !(face.has("music") && note.progress.is_some());
    (stamp || !note.from.is_empty()).then(|| {
        part("div", "ot-ts-app").add(part("span", "").say(note.from.clone())).all(stamp.then(|| part::<N>("span", "ot-ts-stamp").say(note.stamp.clone())))
    })
}

pub fn percent(value: f64) -> String {
    format!("{:.0}", value.clamp(0.0, 100.0))
}

fn bar<N>(value: f64, name: &str) -> Part<N> {
    part("div", "ot-ts-bar")
        .set("role", "progressbar")
        .set("aria-label", name)
        .set("aria-valuemin", "0")
        .set("aria-valuemax", "100")
        .set("aria-valuenow", percent(value))
        .set("data-v", percent(value))
        .add(part("i", ""))
}

fn progress<N>(note: &ToastNote, face: &Face) -> Option<Part<N>> {
    note.progress.map(|value| {
        let number = if face.has("music") { note.stamp.clone() } else { format!("{}%", percent(value)) };
        part("div", "ot-ts-going").add(bar(value, &note.title)).all((!number.is_empty()).then(|| part::<N>("span", "ot-ts-number").set("aria-hidden", "true").say(number)))
    })
}

fn steps<N>(note: &ToastNote, speech: &Speech) -> Option<Part<N>> {
    note.steps.map(|(at, all)| {
        part("div", "ot-ts-steps")
            .set("role", "img")
            .set("aria-label", speech.count(Word::Step, at as usize).replace("{m}", &all.to_string()))
            .all((1..=all.min(12)).map(|step| part::<N>("i", "").set("data-on", if step < at { "past" } else if step == at { "now" } else { "next" })))
    })
}

fn file<N>(file: &ToastFile) -> Part<N> {
    let done = file.progress >= 100.0;
    let state = match (file.failed, done) {
        (true, _) => glyph("bad"),
        (_, true) => glyph("good"),
        _ => None,
    };
    let end: Part<N> = match state {
        Some(shape) => part("span", "ot-ts-end").key("end").add(svg(&shape)),
        None => part("span", "ot-ts-end").key("number").say(format!("{}%", percent(file.progress))),
    };
    part("li", "ot-ts-file")
        .key(file.name.clone())
        .set("data-state", if file.failed { "bad" } else if done { "good" } else { "busy" })
        .add(part("span", "ot-ts-name").say(file.name.clone()))
        .add(part("span", "ot-ts-size").say(file.size.clone()))
        .add(end)
        .add(bar(if file.failed { 100.0 } else { file.progress }, &file.name))
}

fn rows<N>(note: &ToastNote) -> Option<Part<N>> {
    (!note.rows.is_empty()).then(|| part("dl", "ot-ts-rows").all(note.rows.iter().map(|(name, value)| part::<N>("div", "").key(name.clone()).add(part("dt", "").say(name.clone())).add(part("dd", "").key(value.clone()).say(value.clone())))))
}

fn code<N>(note: &ToastNote, face: &Face) -> Option<Part<N>> {
    (!note.code.is_empty()).then(|| {
        let word = face.speech.say(if face.copied { Word::Copied } else { Word::Copy });
        let icon = if face.copied { icons::check() } else { icons::copy() };
        let out = part("button", "ot-ts-code").set("type", "button").set("aria-label", format!("{word} {}", note.code)).add(part("span", "").say(note.code.clone())).add(sign("ot-ts-copy", icon).key(word));
        let out = face.act(out, "click", Deed::Copy);
        face.act(out, "pointerdown", |_| Deed::Still)
    })
}

fn choices<N>(note: &ToastNote, face: &Face) -> Option<Part<N>> {
    (!note.choices.is_empty()).then(|| {
        part("div", "ot-ts-choices").set("role", "group").set("aria-label", note.title.clone()).all(
            note.choices.iter().enumerate().map(|(at, name)| face.act(part::<N>("button", "ot-ts-choice").set("type", "button").say(name.clone()), "click", |key| Deed::Choose(key, at))),
        )
    })
}

fn field<N>(note: &ToastNote, face: &Face) -> Option<Part<N>> {
    let hint = note.field.clone()?;
    let input = part("input", "ot-ts-input").set("type", "text").set("placeholder", hint.clone()).set("aria-label", hint).set("autocomplete", "off").set("enterkeyhint", "send");
    let input = face.act(face.act(face.act(input, "input", Deed::Type), "keydown", Deed::TypeKey), "pointerdown", |_| Deed::Rest);
    let send = part("button", "ot-ts-send").set("type", "button").set("aria-label", face.speech.say(Word::Send)).add(sign("", icons::arrow_up()));
    Some(part("div", "ot-ts-field").add(input).add(face.act(send, "click", Deed::Send)))
}

fn press<N>(button: &ToastButton, place: usize, face: &Face) -> Part<N> {
    let call = face.has("call");
    let name = match (&button.name, button.undo, call, place) {
        (name, _, _, _) if !name.is_empty() => name.clone(),
        (_, true, _, _) => face.speech.say(Word::Undo),
        (_, _, _, 0) => face.speech.say(Word::Accept),
        _ => face.speech.say(Word::Decline),
    };
    let class = tw(if place == 0 { "ot-ts-press ot-ts-first" } else { "ot-ts-press" }, face.classes.button.as_deref());
    let out = if button.href.is_empty() { part("button", class).set("type", "button") } else { part("a", class).set("href", button.href.clone()).set("draggable", "false") };
    let out = if call { out.set("aria-label", name).add(sign("", icons::phone())) } else { out.say(name) };
    face.press(out.key(format!("{place} {} {}", button.name, button.href)), place)
}

fn beside(note: &ToastNote, face: &Face) -> bool {
    let bare = note.rows.is_empty() && note.files.is_empty() && note.choices.is_empty() && note.field.is_none() && note.image.is_empty() && note.amount.is_empty();
    face.row() || face.has("call") || note.buttons.len() == 1 && bare && note.text.chars().count() <= 64 && note.buttons[0].name.chars().count() <= 14
}

fn body<N>(note: &ToastNote, face: &Face, name: &str) -> Option<Part<N>> {
    match name {
        "app" => heading(note, face),
        "amount" => (!note.amount.is_empty()).then(|| part("p", "ot-ts-amount").key(note.amount.clone()).say(note.amount.clone())),
        "text" => (!note.text.is_empty()).then(|| part("p", tw("ot-ts-text", face.classes.text.as_deref())).key(note.text.clone()).say(note.text.clone())),
        "image" => (!note.image.is_empty() && !face.has("music")).then(|| part("div", "ot-ts-pic").add(image("ot-ts-img", &note.image))),
        "progress" => progress(note, face),
        "steps" => steps(note, face.speech),
        "files" => (!note.files.is_empty()).then(|| part("ul", "ot-ts-files").all(note.files.iter().map(file::<N>))),
        "rows" => rows(note),
        "code" => code(note, face),
        "choices" => choices(note, face),
        "field" => field(note, face),
        "buttons" => (!note.buttons.is_empty() && !beside(note, face)).then(|| part("div", "ot-ts-actions").all(note.buttons.iter().enumerate().map(|(at, button)| press::<N>(button, at, face)))),
        _ => None,
    }
}

const BODY: [&str; 11] = ["amount", "text", "image", "progress", "steps", "files", "rows", "code", "choices", "field", "buttons"];

pub fn close<N>(face: &Face) -> Part<N> {
    let out = part("button", tw("ot-ts-x", face.classes.close.as_deref()))
        .key("close")
        .set("type", "button")
        .set("aria-label", face.speech.say(Word::Close))
        .add(Kid::Draw("<svg viewBox=\"0 0 14 14\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M3.2 3.2l7.6 7.6M10.8 3.2l-7.6 7.6\"/></svg>".into()));
    let out = face.act(out, "click", Deed::Close);
    face.act(out, "pointerdown", |_| Deed::Still)
}

pub fn card<N>(note: &ToastNote, face: &Face, own: Own<N>) -> Part<N> {
    let was = face.seat.and_then(|seat| seat.was.as_deref());
    let mut out = part("div", tw("ot-ts-card", face.classes.card.as_deref()))
        .set("data-hue", slug(&hue(note)))
        .set("data-kind", note.kind.clone())
        .when(!face.look.trim().is_empty(), "data-look", face.look.trim())
        .when(face.seat.is_some_and(|seat| seat.told > 0), "data-told", "")
        .when(face.seat.is_some_and(|seat| seat.nod % 2 == 1), "data-nod", "odd")
        .when(face.seat.is_some_and(|seat| seat.nod > 0 && seat.nod % 2 == 0), "data-nod", "even");
    let runs = face.seat.map_or(note.time.is_some_and(|time| time > 0), |seat| seat.all > 0.0);
    let mut clocks = face.clock.filter(|_| runs);
    let whole = own.whole.is_some();
    if let Some(whole) = own.whole {
        out = out.set("data-whole", "").add(part("div", "ot-ts-main").add(Kid::Own(whole)));
    } else {
        let mut mark = mark(note, face, own.mark);
        if clocks == Some("ring") && note.date.is_empty() && !face.has("music") {
            if let Some(round) = mark.take() {
                mark = Some(round.add(clock(face, "ring")));
                clocks = None;
            }
        }
        let plain = mark.is_none();
        out = out.when(plain, "data-plain", "").all(mark.map(|mark| mark.key("mark")));
        let mut main = part("div", "ot-ts-main").key("main").all(fold("app", heading(note, face), None)).add(title(note, was, face));
        main = main.all(BODY.into_iter().filter_map(|name| fold(name, body(note, face, name), was.and_then(|old| body(old, &Face { seat: None, look: face.look.clone(), ..*face }, name)))));
        if !own.kids.is_empty() {
            main = main.add(part("div", "ot-ts-kids").key("kids").all(own.kids.into_iter().map(Kid::Own)));
        }
        if !own.actions.is_empty() {
            main = main.add(part("div", "ot-ts-actions ot-ts-given").key("given").all(own.actions.into_iter().map(Kid::Own)));
        }
        out = out.add(main);
        if !note.buttons.is_empty() && beside(note, face) {
            out = out.add(part("div", "ot-ts-side").key("side").all(note.buttons.iter().enumerate().map(|(at, button)| press::<N>(button, at, face))));
        }
    }
    if let Some(close) = own.close {
        out = out.add(Kid::Own(close));
    } else if face.closable && face.seat.is_some() && !whole {
        out = out.add(close(face));
    }
    out.all(clocks.map(|kind| clock(face, if kind == "border" { "border" } else { "line" })))
}
