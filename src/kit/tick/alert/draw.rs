use super::item::AlertItem;
use super::live::{Clock, Deed, Kit, Mood, What, FOCUS, POINTER};
use super::sign::Sign;
use super::words::{filled, say, Kind};
use super::{art, shade, Alert, Tone, OWN_SHADE};
use crate::kit::feedback::{default_icon, CLOSE_BOX};
use crate::kit::many_css::hue;
use crate::kit::tick::badge::count::clock;
use crate::kit::tick::quote::item::rtl;
use crate::kit::tick::stat::figure::cells;
use crate::kit::tick::{alert_css as css, part, Act, Kid, Part};
use crate::kit::{cx, initials};
use crate::{icons, Color, Visual};

pub const HEADS: [&str; 5] = ["h2", "h3", "h4", "h5", "h6"];
const FACE: [&str; 6] = ["bg-[#4338ca]", "bg-[#0f766e]", "bg-[#b45309]", "bg-[#be185d]", "bg-[#1d4ed8]", "bg-[#7e22ce]"];

pub fn icon<N>(visual: impl Into<Visual>) -> Kid<N> {
    Kid::from(visual.into())
}

pub fn hushed<N>(class: impl Into<String>, kid: impl Into<Kid<N>>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(kid)
}

pub fn full(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

pub fn tint_of(code: &str) -> Option<(String, String, String)> {
    let (light, dark) = super::item::own(code)?;
    Some((light.trim_start_matches('#').to_string(), light, dark))
}

pub fn face<N>(name: &str, class: &str, src: Option<String>) -> Part<N> {
    let at = name.bytes().fold(0u32, |sum, letter| sum.wrapping_mul(31).wrapping_add(u32::from(letter))) as usize % FACE.len();
    let letters = part("span", "").say(initials(name));
    part("span", cx(&[class, FACE[at]])).set("aria-hidden", "true").add(letters).all(src.map(|src| part("img", "").set("src", src).set("alt", "").set("loading", "lazy")))
}

fn figures<N>(left: i64) -> Vec<Kid<N>> {
    let shown = clock(left);
    let text = if left < 60 { format!("{} s", left.max(0)) } else { shown.shown };
    vec![part("span", "sr-only").say(shown.said).into(), cells(&text, true).into()]
}

fn morph<N>() -> Part<N> {
    let glyph = |sign: Sign, name: &str| format!("<path class=\"ot-al-glyph ot-al-glyph-{name}\" d=\"{}\"/>", sign.strokes().unwrap_or_default());
    let all: String = [(Sign::Done, "done"), (Sign::Careful, "careful"), (Sign::Stop, "stop"), (Sign::Info, "info")].into_iter().map(|(sign, name)| glyph(sign, name)).collect();
    let hoop = "<circle class=\"ot-al-rail\" cx=\"12\" cy=\"12\" r=\"9.1\"/><g class=\"ot-al-spun\"><circle class=\"ot-al-hoop\" cx=\"12\" cy=\"12\" r=\"9.1\"/></g>";
    part("span", "ot-al-morph").add(part("i", "")).add(Kid::Draw(format!("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\">{hoop}{all}</svg>")))
}

struct Scene<'a> {
    kit: &'a Kit,
    mood: &'a Mood,
    now: f64,
    rich: bool,
    swaps: bool,
    tone: Tone,
}

impl Scene<'_> {
    fn acts(&self) -> bool {
        self.rich || self.kit.open.is_some()
    }

    fn said(&self, name: &str) -> Option<bool> {
        self.mood.said.filter(|(known, ..)| *known == name).map(|(_, good, _)| good)
    }
}

impl<N: From<String>> Alert<N> {
    fn word(&self, key: &str) -> &'static str {
        say(self.lang.as_deref(), key)
    }

    fn lines(&self, text: String) -> Vec<Kid<N>> {
        let Some(left) = self.left.filter(|_| text.contains("{left}")) else { return vec![Kid::Text(text)] };
        let mut out: Vec<Kid<N>> = Vec::new();
        for (at, piece) in text.split("{left}").enumerate() {
            if at > 0 {
                out.push(part("span", "whitespace-nowrap tabular-nums").set("role", "timer").set("aria-live", "off").all(figures(left)).into());
            }
            if !piece.is_empty() {
                out.push(Kid::Text(piece.to_string()));
            }
        }
        out
    }

    fn wording(&self, scene: &Scene<'_>, tag: &'static str, class: String, text: String) -> Part<N> {
        let made = part(tag, if scene.swaps { cx(&[&class, "ot-al-word"]) } else { class }).all(self.lines(text.clone()));
        if scene.swaps { made.key(format!("{tag}{text}")) } else { made }
    }

    fn turned(&mut self, back: bool) {
        let counts = |text: &Option<String>| text.as_deref().is_some_and(|text| text.contains("{left}"));
        if back {
            self.title = self.after.take().or(self.title.take());
            self.text = None;
        } else if self.left.is_some_and(|left| left <= 0) && self.after.is_some() {
            if counts(&self.title) {
                self.title = self.after.take();
            } else {
                self.text = self.after.take();
            }
        }
    }

    fn sign_part(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        let given = self.icon.take();
        let asked = self.mark_name();
        if self.has("plain") || asked == "none" {
            return None;
        }
        let tone = scene.tone;
        if self.state.is_some() || tone.loading {
            return Some(hushed(cx(&["ot-al-sign", &self.sign_classes(false)]), morph()));
        }
        let kind = self.own_kind();
        let usual = || kind.map_or_else(|| default_icon(tone.color), Kind::icon);
        let own = |visual: Option<Visual>| -> Kid<N> { icon(visual.unwrap_or_else(usual)) };
        let filled = |this: &Self, given: Option<Visual>| match given {
            Some(visual) => hushed(cx(&["ot-al-sign", &this.sign_classes(true)]), icon(visual)),
            None => hushed(cx(&["ot-al-sign", &this.sign_classes(false)]), Kid::Draw(tone.sign.svg("var(--al-p)"))),
        };
        Some(match asked {
            "tile" => hushed("ot-al-tile", own(given)),
            "ring" => hushed("ot-al-ring", filled(self, given)),
            "pulse" => hushed(cx(&["ot-al-wave", &self.sign_classes(false)]), given.map_or_else(|| Kid::Draw(tone.sign.svg("var(--al-p)")), icon)),
            "duotone" => hushed("ot-al-duo", own(given)),
            "line" => hushed(cx(&["ot-al-sign", &self.sign_classes(true)]), own(given)),
            "drawn" => {
                let shape = match tone.sign {
                    Sign::Careful => css::PEN[1],
                    Sign::Stop | Sign::Halt => css::PEN[2],
                    Sign::Spark => css::PEN[3],
                    _ => css::PEN[0],
                };
                let glyph = tone.sign.strokes().map(|path| format!("<path d=\"{path}\"/>")).unwrap_or_default();
                let pen = format!("<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"{shape}\"/>{glyph}</svg>");
                hushed("ot-al-pen", Kid::Draw(pen))
            }
            _ => filled(self, given),
        })
    }

    fn picture(&mut self, class: &str) -> Option<Part<N>> {
        let alt = self.alt.clone().unwrap_or_default();
        let class = crate::tw(class, self.media_class.as_deref());
        let src = self.image.take()?;
        Some(part("span", class).add(part("img", "").set("src", src).set("alt", alt).set("loading", "lazy").set("decoding", "async")))
    }

    fn lead_part(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        if let Some(lead) = self.lead.take() {
            return Some(part("div", "ot-al-lead").add(Kid::Own(lead)));
        }
        if self.avatar.is_some() || self.by.is_some() {
            let src = self.avatar.take();
            let name = self.by.clone().unwrap_or_default();
            let sign = hushed::<N>("", Kid::Draw(scene.tone.sign.svg("var(--al-p)")));
            let shown = face(&name, &crate::tw("ot-al-face", self.media_class.as_deref()), src).all((!self.has("plain")).then(|| Part { tag: "i", ..sign }));
            return Some(part("div", "ot-al-lead").add(shown));
        }
        if let Some(made) = self.picture("ot-al-pic") {
            return Some(part("div", "ot-al-lead").add(made));
        }
        if let Some(svg) = self.art.take().as_deref().and_then(art::scene) {
            return Some(part("div", "ot-al-lead").add(hushed(crate::tw("ot-al-art", self.media_class.as_deref()), Kid::Draw(svg)).set("data-al-art", "")));
        }
        self.sign_part(scene).map(|sign| part("div", "ot-al-lead").add(sign))
    }

    fn side_part(&mut self) -> Option<Part<N>> {
        if let Some(made) = self.picture("ot-al-side") {
            return Some(made);
        }
        let name = self.art.take()?;
        let (class, svg) = if name.trim() == "map" { ("ot-al-side ot-al-wide", art::streets()) } else { ("ot-al-side", art::scene(&name)?) };
        Some(hushed(crate::tw(class, self.media_class.as_deref()), Kid::Draw(svg)).set("data-al-art", ""))
    }

    fn copy_mark(&self, scene: &Scene<'_>, name: &str) -> (Kid<N>, &'static str) {
        match scene.said(name) {
            Some(true) => (icon(icons::check()), self.word("copied")),
            Some(false) => (icon(icons::x()), self.word("refused")),
            None => (icon(icons::copy()), self.word("copy")),
        }
    }

    fn head(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        let title = self.title.take();
        let level = self.level.map(|level| HEADS[(level.get() as usize).clamp(2, 6) - 2]);
        let class = cx(&["ot-al-title", &self.title_classes()]);
        let title = title.and_then(full).map(|title| self.wording(scene, level.unwrap_or("p"), class, title));
        let badge = self.badge.take().map(|badge| part("span", crate::tw("ot-al-badge", self.badge_class.as_deref())).say(badge));
        let count = self.count.take().map(|count| part("span", "ot-al-count").say(crate::kit::number(count.get())));
        let code = self.code.take().map(|code| {
            if !(scene.rich && self.has("copy")) {
                return part("code", "ot-al-code").say(code);
            }
            let (sign, told) = self.copy_mark(scene, "code");
            let name = format!("{told}: {code}");
            part("button", "ot-al-code")
                .set("type", "button")
                .set("aria-label", name)
                .put("data-al-said", scene.said("code").map(|good| if good { "yes" } else { "no" }.into()))
                .on("click", Act::Alert(Deed::Copy("code")))
                .say(code)
                .add(sign)
        });
        let stamp = self.stamp.take().and_then(full).map(|stamp| part("span", "ot-al-stamp").say(stamp));
        let tail = self.tail.take();
        let extra: Vec<Kid<N>> = [badge, count, code, stamp].into_iter().flatten().map(Kid::Part).chain(tail.map(Kid::Own)).collect();
        if extra.is_empty() {
            return title;
        }
        Some(part("div", "ot-al-head").all(title).all(extra))
    }

    fn steps_part(&mut self) -> Option<Part<N>> {
        let steps = self.steps.take()?.0;
        let here = self.step.map(|step| step.get() as usize);
        Some(part("ol", "ot-al-steps").all(steps.into_iter().enumerate().map(|(at, step)| {
            let place = here.map(|here| if at + 1 < here { "done" } else if at + 1 == here { "here" } else { "next" });
            let mark = part("i", "").set("aria-hidden", "true").all((place == Some("done")).then(|| icon(icons::check())));
            part("li", "").put("data-al-at", place.map(Into::into)).when(place == Some("here"), "aria-current", "step").add(mark).add(part("span", "").say(step))
        })))
    }

    fn meter(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        let idle = self.progress.is_none();
        if idle && !(self.has("loading") && self.steps.is_none()) {
            return None;
        }
        let share = self.progress.take().map(|share| (share.get().clamp(0.0, 100.0) * 10.0).round() / 10.0);
        let track = part("div", "ot-al-track")
            .set("role", "progressbar")
            .set("aria-label", self.progress_text.clone().or_else(|| self.label.clone()).unwrap_or_else(|| self.word(if scene.tone.loading { "loading" } else { "summary" }).into()))
            .when(share.is_some(), "aria-valuemin", "0")
            .when(share.is_some(), "aria-valuemax", "100")
            .put("aria-valuenow", share.map(|share| share.to_string()))
            .put("data-al-bar", share.map(|share| share.to_string()))
            .when(share.is_none(), "data-al-busy", "")
            .add(part("i", ""));
        Some(part("div", "ot-al-meter").add(track).all(self.progress_text.take().map(|text| part("span", "").say(text))))
    }

    fn folk(&mut self) -> Option<Part<N>> {
        let people = self.people.take()?.0;
        let shown = people.iter().take(4).map(|name| face(name, "", None));
        let more = people.len().saturating_sub(4);
        let names = people.join(", ");
        let faces = part("span", "ot-al-faces").set("role", "img").set("aria-label", names.clone()).all(shown).all((more > 0).then(|| part("span", "bg-[#57534e]").set("aria-hidden", "true").say(format!("+{more}"))));
        Some(part("div", "ot-al-folk").add(faces).add(part("span", "").say(self.people_text.take().unwrap_or(names))))
    }

    fn fold(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        let details = self.details.take()?;
        let name = self.details_text.take().unwrap_or_else(|| self.word("details").into());
        let copy = (scene.rich && self.has("copy")).then(|| {
            let (sign, told) = self.copy_mark(scene, "details");
            part("button", "ot-al-copy").set("type", "button").put("data-al-said", scene.said("details").map(|good| if good { "yes" } else { "no" }.into())).on("click", Act::Alert(Deed::Copy("details"))).add(sign).say(told)
        });
        let log = part("div", "ot-al-log").add(part("pre", "").set("tabindex", "0").set("role", "group").set("aria-label", name.clone()).say(details)).all(copy);
        Some(part("details", crate::tw("ot-al-fold", self.details_class.as_deref())).add(part("summary", "").add(icon(icons::chevron_right())).say(name)).add(log))
    }

    fn wait(&self, scene: &Scene<'_>) -> Option<Part<N>> {
        let clock = scene.mood.clock.as_ref().filter(|clock| clock.what == What::Retry && clock.since.is_some());
        let first = scene.kit.wait(0).filter(|_| !scene.mood.live);
        let (left, span, key) = match (clock, first) {
            (Some(clock), _) => (clock.left(scene.now), spans(clock), clock.stamp),
            (None, Some(first)) => ((first / 1000.0).ceil() as i64, format!("{first:.0}-0"), 0),
            _ => return None,
        };
        let text = self.word("retrying");
        let (before, after) = text.split_once("{left}").unwrap_or((text, ""));
        let digits = part("span", "whitespace-nowrap").set("role", "timer").set("aria-live", "off").all(figures(left));
        let ring = part("i", "").set("aria-hidden", "true").set("data-al-clock", span).key(format!("wait{key}"));
        Some(part("p", "ot-al-wait").add(ring).add(part("span", "").say(before.to_string()).add(digits).say(after.to_string())))
    }

    fn ask(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        let word = self.confirm.clone()?;
        let sentence = self.confirm_text.take().unwrap_or_else(|| self.word("confirm").into());
        let (before, after) = sentence.split_once("{word}").map(|(before, after)| (before.to_string(), after.to_string())).unwrap_or_else(|| (sentence.clone(), String::new()));
        let typed: Vec<char> = scene.mood.typed.trim().chars().collect();
        let right = word.chars().zip(&typed).take_while(|(one, two)| one == *two).count();
        let off = typed.len() > right;
        let letters = word.chars().enumerate().map(|(at, letter)| part("i", "").when(at < right, "data-al-lit", "").say(if letter == ' ' { "\u{a0}".to_string() } else { letter.to_string() }));
        let shown = part("b", "").add(part("span", "sr-only").say(word.clone())).add(part("span", "").set("aria-hidden", "true").all(letters));
        let input = part("input", "")
            .set("type", "text")
            .set("autocomplete", "off")
            .set("autocapitalize", "none")
            .set("spellcheck", "false")
            .set("aria-label", filled(&sentence, &[("word", &word)]))
            .when(off, "data-al-off", "")
            .on("input", Act::Alert(Deed::Type))
            .on("keydown", Act::Alert(Deed::Key));
        Some(part("label", "ot-al-ask").add(part("span", "").say(before).add(shown).say(after)).add(input))
    }

    fn button(&self, scene: &Scene<'_>, class: String, text: String, href: Option<String>, deed: Deed) -> Part<N> {
        let main = deed == Deed::Main;
        let heard = if main { scene.kit.onaction.is_some() } else { scene.kit.onsecond.is_some() };
        if let Some(href) = href {
            let link = part("a", class).set("href", href).say(text);
            return if heard { link.on("click", Act::Alert(deed)) } else { link };
        }
        if !heard && !scene.acts() {
            return part("label", class).add(closer(scene)).say(text);
        }
        let busy = main && (self.busy == Some(true) || scene.tone.loading && self.busy.is_none());
        let locked = main && !scene.kit.sure(scene.mood);
        part("button", class)
            .set("type", "button")
            .when(busy, "aria-busy", "true")
            .when(busy || locked, "disabled", "")
            .on("click", Act::Alert(deed))
            .all(busy.then(|| part("span", "ot-al-spin").set("aria-hidden", "true")))
            .say(text)
    }

    fn acts_part(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        let retries = scene.kit.retry.is_some() || scene.kit.onretry.is_some();
        let main = self.cta.take().or_else(|| (retries || self.confirm.is_some()).then(|| self.word(if retries { "retry" } else { "yes" }).to_string()));
        let main = main.map(|text| {
            let class = crate::tw(if self.confirm.is_some() { "ot-al-btn ot-al-main ot-al-sure" } else { "ot-al-btn ot-al-main" }, self.main_class.as_deref());
            let href = self.href.take();
            self.button(scene, class, text, href, Deed::Main)
        });
        let second = self.cta2.take().map(|text| {
            let class = crate::tw("ot-al-btn ot-al-next", self.second_class.as_deref());
            let href = self.href2.take();
            self.button(scene, class, text, href, Deed::Second)
        });
        let later = scene.kit.snooze.filter(|_| scene.rich).map(|_| {
            let text = self.snooze_text.take().unwrap_or_else(|| self.word("snooze").into());
            part("button", crate::tw("ot-al-btn ot-al-next", self.second_class.as_deref())).set("type", "button").on("click", Act::Alert(Deed::Snooze)).say(text)
        });
        let link = self.link.take().map(|link| {
            let text = self.more.take().unwrap_or_else(|| self.word("details").into());
            part("a", crate::tw("ot-al-link", self.link_class.as_deref())).set("href", link).say(text).add(icon(icons::arrow_right()))
        });
        let own = self.action.take().map(Kid::Own);
        let all: Vec<Kid<N>> = [main, second, later, link].into_iter().flatten().map(Kid::Part).chain(own).collect();
        (!all.is_empty()).then(|| part("div", crate::tw("ot-al-acts", self.actions_class.as_deref())).all(all))
    }

    fn body(&mut self, scene: &Scene<'_>) -> Part<N> {
        let source = self.source.take().map(|source| part("p", "ot-al-src").say(source));
        let titled = self.title.is_some();
        let head = self.head(scene);
        let text = self.text.take().and_then(full).map(|text| self.wording(scene, "p", self.text_classes(titled), text));
        let kids = std::mem::take(&mut self.kids);
        let own = (!kids.is_empty()).then(|| part("div", cx(&["mt-1", &self.text_classes(titled)])).all(kids.into_iter().map(Kid::Own)));
        let points = self.points.take().map(|points| part("ul", "ot-al-list").all(points.0.into_iter().map(|point| part("li", "").say(point))));
        let steps = self.steps_part();
        let quote = self.quote.take().map(|quote| part("blockquote", "ot-al-quote").say(quote));
        let side = |tag: &'static str, text: Option<String>| text.map(|text| part(tag, "").add(part("span", "").say(text)));
        let (was, now) = (side("del", self.was.take()), side("ins", self.now.take()));
        let diff = (was.is_some() || now.is_some()).then(|| part("div", "ot-al-diff").all(was).all(now));
        let meter = self.meter(scene);
        let folk = self.folk();
        let wait = self.wait(scene);
        let facts = self.facts.take().map(|facts| part("dl", "ot-al-facts").all(facts.0.into_iter().map(|(name, value)| part("div", "").add(part("dt", "").say(name)).add(part("dd", "").say(value)))));
        let fold = self.fold(scene);
        let ask = self.ask(scene);
        let tick = (scene.rich && self.has("choice")).then(|| {
            part("label", "ot-al-tick")
                .add(part("input", "").set("type", "checkbox").when(scene.mood.chosen, "checked", "").on("change", Act::Alert(Deed::Choose)))
                .add(part("i", "").set("aria-hidden", "true").add(icon(icons::check())))
                .say(self.word("never"))
        });
        let all = [source, head, text, wait, own, points, steps, quote, diff, meter, folk, facts, fold, ask, tick];
        part("div", crate::tw("ot-al-body min-w-0 [overflow-wrap:anywhere]", self.body_class.as_deref())).all(all.into_iter().flatten())
    }

    fn cross(&self, scene: &Scene<'_>, place: &str) -> Option<Part<N>> {
        let kit = scene.kit;
        let wanted = self.has("close") || kit.open.is_some() || scene.rich && (kit.time.is_some() || kit.undo.is_some() || kit.remember.is_some() || kit.onclose.is_some() && !kit.offline);
        if !wanted || self.has("noclose") {
            return None;
        }
        let name = self.close_text.clone().unwrap_or_else(|| self.word("dismiss").into());
        let class = cx(&[place, &self.close_classes()]);
        Some(if scene.acts() {
            part("button", class).set("type", "button").put("id", kit.mark.as_ref().map(|mark| format!("{mark}-close"))).set("aria-label", name).on("click", Act::Alert(Deed::Close)).add(icon(icons::x()))
        } else {
            part("label", class).set("title", name.clone()).add(closer(scene).set("aria-label", name)).add(icon(icons::x()))
        })
    }

    fn corner_part(&self, scene: &Scene<'_>) -> Option<Part<N>> {
        if !(scene.rich && self.has("copy") && scene.kit.copies.len() == 1) {
            return self.cross(scene, "ot-al-x");
        }
        let (sign, told) = self.copy_mark(scene, "all");
        let copy = part("button", self.close_classes()).set("type", "button").set("aria-label", told).on("click", Act::Alert(Deed::Copy("all"))).add(sign);
        Some(part("div", "ot-al-x flex").add(copy).all(self.cross(scene, "")))
    }

    fn burn_part(&self, scene: &Scene<'_>) -> Option<Part<N>> {
        let look = self.burn.as_deref().unwrap_or("line").trim();
        let clock = scene.mood.clock.as_ref().filter(|clock| matches!(clock.what, What::Close | What::Undo) && !scene.kit.offline && look != "none")?;
        let burn = part("i", "ot-al-burn").set("data-al-clock", spans(clock)).set("data-al-burn", if look == "rise" { "rise" } else { "line" }).when(clock.since.is_none(), "data-al-rest", "").key(format!("burn{}", clock.stamp));
        Some(part("span", "ot-al-rim").set("aria-hidden", "true").add(burn))
    }

    fn listed(&self, scene: &Scene<'_>) -> bool {
        scene.mood.list != self.has("list")
    }

    fn row(&self, item: AlertItem, place: &'static str, scene: &Scene<'_>) -> Part<N> {
        let color = item.shade();
        let sign = item.kind.map_or_else(|| Sign::of(color), |kind| kind.sign);
        let shown = place == "here" || self.listed(scene);
        let mark = match item.icon {
            Some(visual) => hushed(self.sign_classes(true), icon(visual)),
            None => hushed(self.sign_classes(false), Kid::Draw(sign.svg("var(--al-p)"))),
        };
        let stamp = full(item.stamp).map(|stamp| part("span", "ot-al-stamp").say(stamp));
        let title = part("p", self.title_classes()).say(item.title);
        let head = match stamp {
            Some(stamp) => part("div", "ot-al-head").add(title).add(stamp),
            None => title,
        };
        let text = full(item.text).map(|text| part("p", self.text_classes(true)).say(text));
        let link = |tag: &'static str| part(tag, "ot-al-link").say(item.cta.clone()).add(icon(icons::arrow_right()));
        let cta = (!item.cta.is_empty()).then(|| match full(item.href) {
            Some(href) => link("a").set("href", href),
            None => link("button").set("type", "button"),
        });
        let cta = cta.map(|cta| part("p", "mt-1").add(cta.on("click", Act::Alert(Deed::Pick(item.id.clone())))));
        let cross = part("button", self.close_classes()).set("type", "button").set("aria-label", self.close_text.clone().unwrap_or_else(|| self.word("dismiss").into())).on("click", Act::Alert(Deed::Drop(item.id.clone()))).add(icon(icons::x()));
        part("div", cx(&["ot-al-row", shade(hue(color))]))
            .key(item.id)
            .set("data-al-at", place)
            .when(!shown, "inert", "")
            .add(mark)
            .add(part("div", "ot-al-text [overflow-wrap:anywhere]").add(head).all(text).all(cta))
            .all((!self.has("noclose")).then_some(cross))
    }

    fn pile(&mut self, scene: &Scene<'_>) -> (Part<N>, usize) {
        let items = self.items.take().unwrap_or_default().0;
        let alive: Vec<AlertItem> = items.into_iter().filter(|item| !scene.mood.dropped.contains(&item.id)).collect();
        let (count, at) = (alive.len(), scene.mood.at.min(alive.len().saturating_sub(1)));
        let place = |each: usize| if each < at { "past" } else if each == at { "here" } else { "next" };
        let deck = part("div", "ot-al-deck").all(alive.into_iter().enumerate().map(|(each, item)| self.row(item, place(each), scene)));
        let tap = |name: &'static str, deed: Deed, kid: Kid<N>| part("button", "ot-al-tap").set("type", "button").set("aria-label", name).on("click", Act::Alert(deed)).add(kid);
        let list = self.listed(scene);
        let told = if list { filled(self.word("notices"), &[("all", &count.to_string())]) } else { filled(self.word("position"), &[("at", &(at + 1).to_string()), ("all", &count.to_string())]) };
        let turns = part("div", "ot-al-turns").add(tap(self.word("previous"), Deed::Turn(-1), icon(icons::chevron_left()))).add(tap(self.word("next"), Deed::Turn(1), icon(icons::chevron_right())));
        let every = part("button", "ot-al-tap").set("type", "button").set("aria-expanded", if list { "true" } else { "false" }).on("click", Act::Alert(Deed::List)).say(self.word(if list { "less" } else { "all" }));
        let none = part("button", "ot-al-tap").set("type", "button").on("click", Act::Alert(Deed::DropAll)).say(self.word("dismiss_all"));
        let bar = part("div", "ot-al-bar").add(part("span", "").set("aria-live", "polite").say(told)).all((!list).then_some(turns)).add(every).all((!self.has("noclose")).then_some(none));
        (part("div", "ot-al-pile").add(deck).all((count > 1).then_some(bar)), count)
    }

    fn plain(mut self, scene: &Scene<'_>, root: Part<N>) -> Part<N> {
        let titled = self.title.is_some();
        let title = self.title.take().map(|title| part("p", self.title_classes()).say(title));
        let text = self.text.take().map(|text| part("p", self.text_classes(titled)).say(text));
        let kids = std::mem::take(&mut self.kids);
        let more = (!kids.is_empty()).then(|| part("div", cx(&[if titled || text.is_some() { "mt-1" } else { "" }, &self.text_classes(titled)])).all(kids.into_iter().map(Kid::Own)));
        let action = self.action.take().map(|action| part("div", "mt-3 flex flex-wrap gap-2").add(Kid::Own(action)));
        let cross = self.cross(scene, "");
        let sign = if self.has("plain") {
            None
        } else {
            Some(match self.icon.take() {
                Some(visual) => hushed(self.sign_classes(true), icon(visual)),
                None => hushed(self.sign_classes(false), Kid::Draw(scene.tone.sign.svg("var(--al-p)"))),
            })
        };
        let body = part("div", crate::tw("min-w-0 flex-1 [overflow-wrap:anywhere]", self.body_class.as_deref())).all(title).all(text).all(more).all(action);
        root.all(sign).add(body).all(cross)
    }

    fn attention(&self, refused: u32) -> Option<&'static str> {
        let first = if self.has("shake") { 1 } else { 0 };
        let count = self.nudge.map_or(first, |nudge| nudge.get() as i64) + i64::from(refused);
        (count > 0).then_some(if count % 2 == 0 { "even" } else { "odd" })
    }

    pub fn draw(mut self, kit: &Kit, mood: &Mood, now: f64, rich: bool) -> Part<N> {
        let back = kit.offline && mood.net == Some(true);
        if kit.offline {
            self.state = Some(if back { "success".into() } else { self.state.take().unwrap_or_else(|| "warning".into()) });
        }
        let swaps = self.state.is_some() || self.after.is_some();
        self.turned(back);
        let scene = Scene { kit, mood, now, rich, swaps, tone: self.tone() };
        let styled = rich || self.styled() || kit.onaction.is_some() || kit.onsecond.is_some();
        let shown = kit.shown(mood) || mood.undoing && !mood.gone;
        let tint = self.tint.as_deref().and_then(tint_of);
        self.tint = tint.as_ref().map(|_| OWN_SHADE.into());
        let boxed = !scene.acts() && (self.has("close") || self.cta.is_some() || self.cta2.is_some());
        let shuts = scene.acts();
        let alive: Vec<Color> = self.items.iter().flat_map(|items| &items.0).filter(|item| !mood.dropped.contains(&item.id)).map(AlertItem::shade).collect();
        if self.tint.is_none() && self.look.color.is_none() {
            let at = if self.listed(&scene) { 0 } else { mood.at.min(alive.len().saturating_sub(1)) };
            self.look.color = alive.get(at).copied();
        }
        let layers = if self.listed(&scene) || mood.undoing { 0 } else { alive.len().saturating_sub(1) };
        let mut root = part("div", self.root_class(styled, boxed, shuts, layers))
            .put("role", self.role().map(Into::into))
            .put("id", self.look.id.take())
            .put("lang", self.lang.clone())
            .when(rtl(self.lang.as_deref()), "dir", "rtl")
            .when(!shown, "hidden", "");
        root.main = true;
        if !kit.known(mood) {
            return root;
        }
        if !styled {
            return self.plain(&scene, root);
        }
        let (layout, skin) = (self.layout(), self.skin());
        let sign = match scene.tone.sign {
            _ if scene.tone.loading => "loading",
            Sign::Done => "done",
            Sign::Careful => "careful",
            Sign::Stop | Sign::Halt => "stop",
            _ => "info",
        };
        let morphs = self.state.is_some() || scene.tone.loading;
        let held = rich && (kit.time.is_some() || kit.undo.is_some());
        root = root
            .put("aria-label", self.label.clone())
            .when(scene.tone.loading, "aria-busy", "true")
            .put("data-al", layout.map(Into::into))
            .put("data-al-skin", skin.map(Into::into))
            .put("data-al-tint", tint.as_ref().map(|(name, ..)| name.clone()))
            .put("data-al-state", morphs.then(|| sign.into()))
            .put("data-al-shake", self.attention(mood.refused).map(Into::into))
            .put("data-al-mark", Some(self.mark_name().to_string()).filter(|mark| mark != "sign"));
        if held {
            for (event, bit, on) in [("pointerenter", POINTER, true), ("pointerleave", POINTER, false), ("focusin", FOCUS, true), ("focusout", FOCUS, false)] {
                root = root.on(event, Act::Alert(Deed::Hold(bit, on)));
            }
        }
        if skin == Some("aurora") {
            root = root.add(part("span", "ot-al-sky").set("aria-hidden", "true").all((0..3).map(|_| part("i", ""))));
        }
        if skin == Some("holo") {
            root = root.add(part("span", "ot-al-foil").set("aria-hidden", "true"));
        }
        if self.has("beam") {
            root = root.add(part("span", "ot-al-beam").set("aria-hidden", "true")).set("data-al-beam", "");
        }
        let root = if mood.undoing {
            let text = self.undo_text.take().unwrap_or_else(|| self.word("dismissed").into());
            let back = part("button", "ot-al-btn ot-al-next").set("type", "button").put("id", kit.mark.as_ref().map(|mark| format!("{mark}-undo"))).on("click", Act::Alert(Deed::Undo)).say(self.word("undo"));
            root.add(part("div", "ot-al-gone").key("gone").add(part("span", "").say(text)).add(part("span", "ot-al-acts m-0").add(back)))
        } else if self.items.is_some() {
            let (pile, count) = self.pile(&scene);
            let named = self.label.is_some();
            let name = filled(self.word("notices"), &[("all", &count.to_string())]);
            let under = (layers > 0).then(|| part("span", "ot-al-under").set("aria-hidden", "true").all((0..layers.min(2)).map(|_| part("i", ""))));
            root.when(!named, "aria-label", &name).when(self.listed(&scene), "data-al-open", "").add(pile).all(under)
        } else {
            let side = if layout == Some("split") { self.side_part() } else { None };
            let lead = self.lead_part(&scene);
            let short = !(self.points.is_some() || self.steps.is_some() || self.facts.is_some() || self.quote.is_some() || self.was.is_some() || self.now.is_some() || self.details.is_some() || self.confirm.is_some());
            let body = self.body(&scene);
            let acts = self.acts_part(&scene);
            let foot = self.footer.take().map(|footer| part("div", crate::tw("ot-al-foot", self.footer_class.as_deref())).add(Kid::Own(footer)));
            let way = acts.is_some() && short && !matches!(layout, Some("line" | "stacked" | "center" | "split" | "card" | "side" | "float" | "corner" | "inline"));
            let inner = part("div", "ot-al-in").all(lead).add(body).all(acts).all(self.corner_part(&scene)).all(foot);
            let inner = match side {
                Some(side) => part("div", "ot-al-split flex-1").add(side).add(inner),
                None => inner,
            };
            root.when(way, "data-al-way", "auto").add(inner.key("full"))
        };
        let root = root.all(self.burn_part(&scene));
        let root = if layout == Some("inline") { worded(root) } else { root };
        let style = css::sheet(&root, tint.as_ref());
        root.add(part("style", "").say(style))
    }
}

fn worded<N>(mut part: Part<N>) -> Part<N> {
    if matches!(part.tag, "div" | "p") {
        part.tag = "span";
    }
    part.kids = part
        .kids
        .into_iter()
        .map(|kid| match kid {
            Kid::Part(inner) => Kid::Part(worded(inner)),
            other => other,
        })
        .collect();
    part
}

fn spans(clock: &Clock) -> String {
    format!("{:.0}-{:.0}", clock.all, clock.from)
}

fn closer<N>(scene: &Scene<'_>) -> Part<N> {
    let tick = part("input", CLOSE_BOX).set("type", "checkbox").set("data-close", "");
    if scene.kit.onclose.is_some() || scene.kit.focus.is_some() {
        tick.on("change", Act::Alert(Deed::Close))
    } else {
        tick
    }
}
