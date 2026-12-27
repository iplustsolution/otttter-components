use std::borrow::Cow;

use super::clip::{clock, spoken};
use super::live::{Again, Deed, Kit, Mood, Phase, Row, BACKS, INKS, SIZES};
use super::{caption, sort};
use crate::icons;
use crate::kit::many_css::{hex, hue};
use crate::kit::tick::{film_css, part, Act, Kid, Part, Slots};
use crate::kit::{cx, hash, initials};
use crate::{Color, Num};

pub(super) const VARS: &str = "[--vp-p:#fff] [--vp-ink:#1c1917] [--vp-dim:#57534e] [--vp-line:rgb(28_25_23/0.12)] [--vp-wash:rgb(28_25_23/0.06)] [--vp-mix:#1c1917] dark:[--vp-p:#1c1917] dark:[--vp-ink:#fafaf9] dark:[--vp-dim:#a8a29e] dark:[--vp-line:rgb(255_255_255/0.14)] dark:[--vp-wash:rgb(255_255_255/0.09)] dark:[--vp-mix:#fff]";
const NIGHT: &str = "[--vp-p:#1c1917] [--vp-ink:#fafaf9] [--vp-dim:#d6d3d1] [--vp-line:rgb(255_255_255/0.2)] [--vp-wash:rgb(255_255_255/0.09)] [--vp-mix:#fff]";
const FACES: [&str; 6] = ["#0ea5e9", "#8b5cf6", "#f59e0b", "#10b981", "#ec4899", "#ef4444"];
const KEYS: [(&str, &str); 14] = [
    ("Space or K", "Play or pause"),
    ("← →", "5 seconds back or ahead"),
    ("J L", "Skip back or ahead"),
    ("↑ ↓", "Louder or quieter"),
    ("M", "Sound off or on"),
    ("F", "Full screen"),
    ("T", "Theater"),
    ("I", "Picture in picture"),
    ("C", "Subtitles off or on"),
    ("< >", "Slower or faster"),
    ("0 – 9", "Jump to 0 % – 90 %"),
    ("Page ↑ ↓", "Next or last chapter"),
    (", .", "One frame, while paused"),
    ("N P", "Next or last in the list"),
];

pub(super) fn act(deed: Deed) -> Act {
    Act::Film(deed)
}

pub(super) fn glyph(name: &str) -> String {
    let icon = match name {
        "speed" => icons::gauge(),
        "text" => icons::captions(),
        "quality" => icons::sliders_horizontal(),
        "repeat" => icons::repeat(),
        "one" => icons::repeat_1(),
        "part" => icons::scan_line(),
        "sleep" => icons::moon(),
        "pip" => icons::picture_in_picture_2(),
        "link" => icons::link(),
        "download" => icons::download(),
        "keys" => icons::keyboard(),
        "chapters" => icons::list_video(),
        "dress" => icons::a_large_small(),
        "gear" => icons::settings(),
        "full" => icons::maximize(),
        "less" => icons::minimize(),
        "theater" => icons::rectangle_horizontal(),
        "next" => icons::skip_forward(),
        "prev" => icons::skip_back(),
        "heart" => icons::heart(),
        "share" => icons::share_2(),
        "queue" => icons::list_music(),
        "lyrics" => icons::mic_vocal(),
        "transcript" => icons::message_square_text(),
        "shuffle" => icons::shuffle(),
        "again" => icons::rotate_ccw(),
        "goto" => icons::rotate_cw(),
        "close" => icons::x(),
        "left" => icons::chevron_left(),
        "right" => icons::chevron_right(),
        "check" => icons::check(),
        "find" => icons::search(),
        "info" => icons::info(),
        _ => icons::play(),
    };
    icon.to_string()
}

pub(super) fn sign<N>(class: &str, name: &str) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::Draw(glyph(name)))
}

pub(super) fn button<N>(class: &str, label: impl Into<String>, deed: Deed) -> Part<N> {
    part("button", class).set("type", "button").set("aria-label", label).on("click", act(deed))
}

pub(super) fn tool<N>(name: &str, label: &str, deed: Deed) -> Part<N> {
    button("ot-vp-tool", label, deed).set("data-tip", label).add(Kid::Draw(glyph(name)))
}

fn speaker(level: f64) -> String {
    let waves = if level <= 0.0 {
        "<path class=\"ot-vp-off\" d=\"M16 9l6 6M22 9l-6 6\"/>".to_string()
    } else {
        format!("<path d=\"M15.5 9a4.2 4.2 0 0 1 0 6\"/><path d=\"M18.4 6.1a8.3 8.3 0 0 1 0 11.8\" opacity=\"{}\"/>", if level > 0.5 { "1" } else { ".28" })
    };
    format!("<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M11 5L6.5 9H3v6h3.5L11 19z\" fill=\"currentColor\"/>{waves}</svg>")
}

fn turn(ahead: bool) -> String {
    let (arc, tip) = if ahead { ("M12 4a8.5 8.5 0 1 0 7.4 4.3", "M12 1v6l4.2-3z") } else { ("M12 4a8.5 8.5 0 1 1-7.4 4.3", "M12 1v6L7.8 4z") };
    format!("<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.9\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"{arc}\"/><path d=\"{tip}\" fill=\"currentColor\" stroke=\"none\"/></svg>")
}

pub(super) fn address(url: &str) -> Cow<'_, str> {
    if url.contains(['"', '\\', '<', '\n', '\r']) {
        Cow::Owned(url.replace('"', "%22").replace('\\', "%5C").replace('<', "%3C").replace(['\n', '\r'], ""))
    } else {
        Cow::Borrowed(url)
    }
}

pub(super) fn percent(part: f64, whole: f64) -> f64 {
    if whole > 0.0 {
        (part / whole * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    }
}

fn shape(values: &[f64]) -> String {
    let top = values.iter().copied().fold(0.0, f64::max).max(1e-9);
    let step = 1000.0 / (values.len().max(2) - 1) as f64;
    let spot = |at: usize| (at as f64 * step, 38.0 - 36.0 * (values[at] / top).clamp(0.0, 1.0));
    let mut path = format!("M0 40L0 {:.1}", spot(0).1);
    for at in 1..values.len() {
        let ((x0, y0), (x1, y1)) = (spot(at - 1), spot(at));
        let mid = (x0 + x1) / 2.0;
        path.push_str(&format!("C{mid:.1} {y0:.1} {mid:.1} {y1:.1} {x1:.1} {y1:.1}"));
    }
    path + "L1000 40Z"
}

pub(super) fn matched<N>(text: &str, find: &str) -> Vec<Kid<N>> {
    let (low, wanted) = (text.to_lowercase(), find.trim().to_lowercase());
    if wanted.is_empty() || low.len() != text.len() {
        return vec![Kid::Text(text.into())];
    }
    let (mut kids, mut from) = (Vec::new(), 0);
    for (at, _) in low.match_indices(&wanted) {
        if at < from || !text.is_char_boundary(at) || !text.is_char_boundary(at + wanted.len()) {
            continue;
        }
        kids.push(Kid::Text(text[from..at].into()));
        kids.push(part("mark", "ot-vp-found").say(&text[at..at + wanted.len()]).into());
        from = at + wanted.len();
    }
    kids.push(Kid::Text(text[from..].into()));
    kids
}

impl Kit {
    fn small(&self) -> &'static str {
        self.p.look.pick(["xs", "sm", "md", "lg", "xl"])
    }

    pub(super) fn vars(&self, mood: &Mood) -> String {
        let (len, now, rate) = (self.len(mood), mood.now(), mood.rate());
        let mut text = format!(
            ".ot-vp-{}{{--vp-n:{};--vp-len:{:.3}s;--vp-go:-{:.3}s;--vp-sp:{rate};--vp-x:{:.3}%;--vp-v:{:.0}%",
            self.uid,
            len.floor().max(1.0),
            if len > 0.0 { len / rate } else { 1.0 },
            if len > 0.0 { now.min(len) / rate } else { 0.0 },
            mood.over.map_or_else(|| percent(now, len), |over| over * 100.0),
            mood.loud() * 100.0,
        );
        if let (Some(columns), Some(over)) = (self.item(mood).preview.as_ref().map(|_| self.columns()), mood.over.or(mood.drag.map(|drag| percent(drag, len) / 100.0))) {
            let count = self.frames();
            let at = ((over * count as f64) as usize).min(count - 1);
            let rows = count.div_ceil(columns);
            let share = |at: usize, of: usize| if of > 1 { at as f64 / (of - 1) as f64 * 100.0 } else { 0.0 };
            text.push_str(&format!(";--vp-sx:{:.3}%;--vp-sy:{:.3}%", share(at % columns, columns), share(at / columns, rows)));
        }
        text + "}"
    }

    fn columns(&self) -> usize {
        self.p.columns.map_or(10.0, Num::get).clamp(1.0, 100.0) as usize
    }

    fn frames(&self) -> usize {
        self.p.count.map_or(100, |count| count.get().clamp(1.0, 4000.0) as usize)
    }

    pub(super) fn fixed(&self, mood: &Mood) -> String {
        let (item, len) = (self.item(mood), self.len(mood));
        let accent = match self.p.look.color {
            None if self.p.style() == "cinema" => "#d6b25e",
            color => hex(hue(color.unwrap_or(Color::Primary))),
        };
        let me = format!(".ot-vp-{}", self.uid);
        let mut text = format!("{me}{{--vp-h:{accent};--vp-ratio:{:.4}", self.p.ratio());
        if item.chapters.0.len() > 1 && len > 0.0 {
            text.push_str(";--vp-cut:linear-gradient(90deg");
            for mark in item.chapters.0.iter().filter(|mark| mark.at > 0.0 && mark.at < len) {
                let at = percent(mark.at, len);
                text.push_str(&format!(",#000 calc({at:.3}% - 1.5px),#0000 0 calc({at:.3}% + 1.5px),#000 0"));
            }
            text.push_str(",#000)");
        }
        if let Some(preview) = &item.preview {
            let columns = self.columns();
            text.push_str(&format!(";--vp-pic:url(\"{}\");--vp-pw:{}%;--vp-ph:{}%", address(preview), columns * 100, self.frames().div_ceil(columns) * 100));
        }
        text.push('}');
        if len > 0.0 {
            for (class, times) in [("mark", self.p.marks.as_ref().map(|marks| marks.0.iter().map(|mark| mark.at).collect::<Vec<_>>())), ("by", self.p.comments.as_ref().map(|notes| notes.0.iter().map(|note| note.at).collect()))] {
                for (at, time) in times.into_iter().flatten().enumerate() {
                    text.push_str(&format!("{me} .ot-vp-{class}{at}{{left:{:.3}%}}", percent(time, len)));
                }
            }
        }
        if let (Some(from), to) = mood.part {
            text.push_str(&format!("{me} .ot-vp-part{{left:{:.3}%;right:{:.3}%}}", percent(from, len), 100.0 - percent(to.unwrap_or(from), len)));
        }
        text
    }

    pub(super) fn film<N>(&self, mood: &Mood, tag: &'static str, class: String) -> Part<N> {
        let files = self.files(mood);
        let item = self.item(mood);
        let audio = tag == "audio";
        let single = files.len() == 1 && item.kind.is_none();
        let mut src = if mood.moved { files.get(mood.pick) } else { files.first().filter(|_| single) }.cloned();
        if let Some(src) = src.as_mut().filter(|_| mood.tries > 0) {
            src.push_str(&format!("#try{}", mood.tries));
        }
        let sources = files.iter().enumerate().filter(|_| !single && !mood.moved).map(|(at, file)| {
            let source = part("source", "").set("src", file.clone()).put("type", sort(file, item.kind.as_deref()).map(Into::into));
            if at + 1 == files.len() {
                source.on("error", act(Deed::Broken))
            } else {
                source
            }
        });
        let own = |src: &String| mood.live && !mood.lost.contains(src);
        let tracks = self.tracks(mood).iter().enumerate().filter(|(_, text)| !audio && !text.src.contains('\n') && !own(&text.src)).map(|(at, text)| {
            let lang = if text.lang.is_empty() { self.p.lang.clone().unwrap_or_else(|| "en".into()) } else { text.lang.clone() };
            let name = if text.name.is_empty() { "Subtitles".into() } else { text.name.clone() };
            let shown = if mood.live { mood.text == Some(at) } else { at == 0 };
            part("track", "").set("kind", "subtitles").set("src", text.src.clone()).set("srclang", lang).set("label", name).when(shown, "default", "")
        });
        let mut film = part(tag, class)
            .set("id", self.media())
            .put("src", src)
            .put("poster", item.image.clone().filter(|_| !audio))
            .when(!mood.live, "controls", "")
            .when(self.p.has("autoplay"), "autoplay", "")
            .when(self.p.has("autoplay") || self.p.has("muted"), "muted", "")
            .when(if mood.live { mood.again == Again::One && self.p.end.is_none() } else { self.p.has("loop") }, "loop", "")
            .when(!audio, "playsinline", "")
            .set("preload", "metadata")
            .put("aria-label", self.p.named().or_else(|| item.title.clone()))
            .when(mood.live, "tabindex", "-1")
            .all(sources)
            .all(tracks);
        for (name, deed) in [
            ("play", Deed::Began),
            ("playing", Deed::Rolling),
            ("pause", Deed::Rested),
            ("waiting", Deed::Stuck),
            ("seeking", Deed::Seeking),
            ("seeked", Deed::Sought),
            ("loadedmetadata", Deed::Known),
            ("timeupdate", Deed::Moved),
            ("ended", Deed::Finish),
            ("volumechange", Deed::Loud),
            ("error", Deed::Broken),
        ] {
            film = film.on(name, act(deed));
        }
        film.main = true;
        film
    }

    pub(super) fn root<N>(&self, mood: &Mood, base: &str) -> Part<N> {
        let phase = match mood.phase {
            Phase::Fresh => "fresh",
            Phase::Begun => "begun",
            Phase::Over => "over",
            Phase::Failed => "failed",
        };
        part("figure", self.p.look.finish(&cx(&["ot-vp m-0 w-full min-w-0", base, &format!("ot-vp-{}", self.uid), if self.guest { NIGHT } else { VARS }])))
            .put("id", self.p.look.id.clone())
            .set("data-size", self.small())
            .set("data-style", self.p.style())
            .set("data-phase", phase)
            .when(mood.live, "data-live", "")
            .when(mood.on, "data-on", "")
            .when(mood.roll && mood.drag.is_none(), "data-roll", "")
            .when(mood.turn, "data-turn", "")
            .when(mood.idle, "data-idle", "")
            .when(mood.wide, "data-wide", "")
            .when(mood.full, "data-full", "")
            .when(mood.drag.is_some(), "data-drag", "")
    }

    pub(super) fn shift<N>(&self, mood: &Mood, class: &str) -> Part<N> {
        let label = match (mood.phase == Phase::Over, mood.on) {
            (true, _) => "Play again",
            (_, true) => "Pause",
            _ => "Play",
        };
        button(class, label, Deed::Toggle).set("data-tip", label).when(mood.on, "data-go", "").add(if mood.phase == Phase::Over { sign("ot-vp-again", "again") } else { part("span", "ot-vp-glyph").set("aria-hidden", "true") })
    }

    pub(super) fn hop<N>(&self, ahead: bool) -> Part<N> {
        let by = if ahead { self.ahead() } else { self.back() };
        let label = format!("{} seconds {}", by.round(), if ahead { "ahead" } else { "back" });
        button("ot-vp-tool ot-vp-hop", label.clone(), Deed::Skip(if ahead { by } else { -by })).set("data-tip", label).add(Kid::Draw(turn(ahead))).add(part("b", "").set("aria-hidden", "true").say(by.round().to_string()))
    }

    pub(super) fn step<N>(&self, mood: &Mood, next: bool) -> Part<N> {
        let dead = next && self.beside(mood, true).is_none();
        let label = if next { "Next" } else { "Previous" };
        tool(if next { "next" } else { "prev" }, label, if next { Deed::Next } else { Deed::Prev }).when(dead, "aria-disabled", "true")
    }

    pub(super) fn volume<N>(&self, mood: &Mood) -> Part<N> {
        let level = mood.loud();
        let label = if level > 0.0 { "Sound off" } else { "Sound on" };
        let slider = part("input", "ot-vp-range")
            .set("type", "range")
            .set("form", "")
            .set("min", "0")
            .set("max", "100")
            .set("step", "1")
            .set("value", format!("{:.0}", level * 100.0))
            .set("aria-label", "Volume")
            .on("input", act(Deed::Volume))
            .on("keydown", act(Deed::Own));
        part("div", "ot-vp-volume").add(button("ot-vp-tool", label, Deed::Mute).set("data-tip", label).add(Kid::Draw(speaker(level)))).add(part("div", "ot-vp-slot").add(slider))
    }

    pub(super) fn times<N>(&self, mood: &Mood) -> Part<N> {
        let len = self.len(mood);
        let total = if len > 0.0 { clock(len, false) } else { "–:––".into() };
        part("button", "ot-vp-time")
            .set("type", "button")
            .set("aria-label", if mood.remain { "Show the time played" } else { "Show the time left" })
            .when(len >= 3600.0, "data-long", "")
            .when(mood.remain, "data-left", "")
            .on("click", act(Deed::Left))
            .add(part("span", "ot-vp-now").set("aria-hidden", "true").add(part("b", "").say(clock(mood.now(), len >= 3600.0))))
            .add(part("span", "ot-vp-of").set("aria-hidden", "true").say(total))
    }

    fn near(&self, mood: &Mood, time: f64) -> Option<(String, String)> {
        let reach = self.len(mood) * 0.012;
        let note = self.p.comments.iter().flat_map(|notes| &notes.0).find(|note| (note.at - time).abs() < reach).map(|note| (note.who.clone(), note.text.clone()));
        note.or_else(|| self.p.marks.iter().flat_map(|marks| &marks.0).find(|mark| (mark.at - time).abs() < reach).map(|mark| (String::new(), mark.text.clone())))
    }

    fn tip<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let len = self.len(mood);
        let time = mood.drag.or(mood.over.map(|over| over * len)).filter(|_| len > 0.0)?;
        let item = self.item(mood);
        let shot = item.preview.as_ref().map(|_| part("span", "ot-vp-shot"));
        let name = item.chapters.at(time).and_then(|at| item.chapters.0.get(at)).map(|mark| part("span", "ot-vp-tipname").say(mark.text.clone()));
        let near = self.near(mood, time).map(|(who, text)| part("span", "ot-vp-tipnote").all((!who.is_empty()).then(|| part("b", "").say(who))).say(text));
        Some(part("div", "ot-vp-tip").set("aria-hidden", "true").all(shot).all(near).all(name).add(part("span", "ot-vp-tiptime").say(clock(time, false))))
    }

    pub(super) fn line<N>(&self, mood: &Mood, wave: Option<Part<N>>) -> Part<N> {
        let (len, now) = (self.len(mood), mood.now());
        let item = self.item(mood);
        let chapter = item.chapters.at(now).and_then(|at| item.chapters.0.get(at)).map_or(String::new(), |mark| format!(", {}", mark.text));
        let input = part("input", "ot-vp-seek")
            .set("id", self.id("seek"))
            .set("type", "range")
            .set("form", "")
            .set("min", "0")
            .set("max", "1000")
            .set("step", "0.1")
            .set("value", format!("{:.1}", percent(now, len) * 10.0))
            .set("aria-label", "Seek")
            .set("aria-valuetext", if len > 0.0 { format!("{} of {}{chapter}", spoken(now), spoken(len)) } else { "Not loaded yet".into() })
            .when(len <= 0.0, "disabled", "")
            .on("input", act(Deed::Slide))
            .on("change", act(Deed::Slid));
        let heat = self.p.heat.as_ref().filter(|heat| heat.len() > 1).map(|heat| Kid::Draw(format!("<svg class=\"ot-vp-heat\" viewBox=\"0 0 1000 40\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><path d=\"{}\"/></svg>", shape(&heat.0))));
        let marks = self.p.marks.iter().flat_map(|marks| &marks.0).enumerate().map(|(at, _)| part("i", format!("ot-vp-mark ot-vp-mark{at}")));
        let notes = self.p.comments.iter().flat_map(|notes| &notes.0).enumerate().map(|(at, note)| part("i", format!("ot-vp-by ot-vp-by{at}")).set("data-face", (hash(&note.who) % 6).to_string()).say(initials(&note.who)));
        let waved = wave.is_some();
        let rail = wave.unwrap_or_else(|| part("div", "ot-vp-rail").add(part("i", "ot-vp-ghost")).add(part("i", "ot-vp-fill")).all(mood.part.0.map(|_| part("i", "ot-vp-part"))));
        part("div", "ot-vp-line")
            .set("dir", "ltr")
            .when(waved, "data-wave", "")
            .when(mood.over.is_some(), "data-over", "")
            .on("pointerenter", act(Deed::Enter))
            .on("pointermove", act(Deed::Point))
            .on("pointerleave", act(Deed::Away))
            .all(heat)
            .add(rail)
            .all((!waved).then(|| part("i", "ot-vp-run").add(part("i", "ot-vp-knob"))))
            .all(marks)
            .all(notes)
            .add(part("div", "ot-vp-edge").on("pointerenter", act(Deed::Edge)).add(input))
            .all(self.tip(mood))
    }

    pub(super) fn sheet<N>(&self, mood: &Mood, blocks: &[(u8, &str)]) -> Vec<Part<N>> {
        let mut text = String::from(film_css::ORDER);
        for (level, block) in blocks {
            text.push_str(&format!("@layer ot-vp{level}{{{block}}}"));
        }
        vec![part("style", "").key("sheet").say(text),part("style", "").key("fixed").say(self.fixed(mood)), part("style", "").key("vars").say(self.vars(mood))]
    }

    fn row<N>(&self, at: usize, row: Row) -> Part<N> {
        let id = self.id(&format!("row{at}"));
        let mark = match row.on {
            Some(on) => part("span", "ot-vp-tick").set("aria-hidden", "true").all(on.then(|| Kid::Draw(glyph("check")))),
            None if row.icon.is_empty() || row.icon.starts_with(|c: char| c.is_ascii_uppercase()) => part("span", "ot-vp-tick").set("aria-hidden", "true"),
            None => sign("ot-vp-tick", row.icon),
        };
        let body = |piece: Part<N>| {
            piece
                .set("id", id)
                .set("role", if row.on.is_some() { "menuitemradio" } else { "menuitem" })
                .put("aria-checked", row.on.map(|on| on.to_string()))
                .add(mark)
                .add(part("span", "ot-vp-name").say(row.name))
                .all((!row.value.is_empty()).then(|| part("span", "ot-vp-value").say(row.value)))
                .all(row.more.then(|| sign("ot-vp-more", "right")))
        };
        match row.href {
            Some(href) => body(part("a", "ot-vp-row").set("href", href).set("download", "")),
            None => body(part("button", "ot-vp-row").set("type", "button").on("click", act(row.deed))),
        }
    }

    pub(super) fn panel<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let page = mood.panel?;
        let title = match page {
            "main" => "Settings",
            "speed" => "Speed",
            "text" => "Subtitles",
            "dress" => "Subtitle style",
            "quality" => "Quality",
            "chapters" => "Chapters",
            "sleep" => "Sleep timer",
            _ => "Keyboard shortcuts",
        };
        let up = match page {
            "main" => None,
            "dress" => Some("text"),
            _ => Some("main"),
        };
        let back = up.map(|up| button("ot-vp-back", "Back", Deed::Panel(up)).set("id", self.id("back")).add(Kid::Draw(glyph("left"))));
        let head = part("div", "ot-vp-head").all(back).add(part("span", "ot-vp-title").say(title)).add(button("ot-vp-back", "Close", Deed::Shut).add(Kid::Draw(glyph("close"))));
        let body = if page == "keys" {
            part("dl", "ot-vp-keys").all(KEYS.iter().filter(|(key, _)| !self.guest || *key != "T").map(|(key, what)| part("div", "").add(part("dt", "").add(part("kbd", "").say(*key))).add(part("dd", "").say(*what))))
        } else {
            part("div", "ot-vp-rows").set("role", "menu").set("aria-label", title).all(self.rows(mood).into_iter().enumerate().map(|(at, row)| self.row(at, row)))
        };
        let sheet = part("div", "ot-vp-sheet").key(format!("page-{page}")).when(mood.back, "data-back", "").add(head).add(body);
        let panel = part("div", "ot-vp-panel").key("panel").set("role", "group").set("aria-label", title).add(sheet);
        Some(if self.guest { panel.on("pointerdown", act(Deed::Own)) } else { panel })
    }

    fn cue<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let at = mood.cue?;
        let card = self.p.cues.as_ref()?.0.get(at)?;
        let answer = mood.answers.iter().find(|(known, _)| *known == at).map(|(_, choice)| *choice);
        let choices = card.choices.iter().enumerate().map(|(choice, text)| {
            let state = match (answer, card.right) {
                (Some(_), Some(right)) if right == choice => Some("right"),
                (Some(mine), Some(_)) if mine == choice => Some("wrong"),
                (Some(mine), None) if mine == choice => Some("mine"),
                _ => None,
            };
            part("button", "ot-vp-choice").set("type", "button").put("data-state", state.map(Into::into)).when(answer.is_some(), "aria-disabled", "true").on("click", act(Deed::Answer(at, choice))).say(text.clone())
        });
        let verdict = answer.map(|mine| {
            let text = match card.right {
                Some(right) if right == mine => "That is right.",
                Some(_) => "Not quite.",
                None => "Thank you.",
            };
            part("p", "ot-vp-verdict").add(part("b", "").say(text)).all(card.because.clone().map(|why| Kid::Text(format!(" {why}"))))
        });
        let waits = !card.choices.is_empty() && answer.is_none();
        let go = card.stops.then(|| part("button", if waits { "ot-vp-link" } else { "ot-vp-cta" }).set("type", "button").on("click", act(Deed::Pass(at))).say(if waits { "Skip" } else { "Continue" }));
        let link = card.button.as_ref().map(|(text, href)| part("a", "ot-vp-cta").set("href", href.clone()).say(text.clone()));
        let words = part("div", "ot-vp-cuewords").all(card.title.clone().map(|text| part("p", "ot-vp-cuetitle").say(text))).all(card.text.clone().map(|text| part("p", "ot-vp-cuetext").say(text)));
        Some(
            part("div", "ot-vp-cue")
                .key(format!("cue{at}"))
                .set("role", "group")
                .set("aria-label", card.title.clone().unwrap_or_else(|| "Note".into()))
                .when(card.middle, "data-middle", "")
                .all(card.image.clone().map(|src| part("img", "ot-vp-cuepic").set("src", src).set("alt", "")))
                .add(words)
                .all((!card.choices.is_empty()).then(|| part("div", "ot-vp-choices").all(choices)))
                .all(verdict)
                .all((link.is_some() || go.is_some()).then(|| part("div", "ot-vp-cuefoot").all(link).all(go)))
                .all((!card.stops).then(|| button("ot-vp-shut", "Close", Deed::Pass(at)).add(Kid::Draw(glyph("close"))))),
        )
    }

    fn ended<N>(&self, mood: &Mood) -> Option<Part<N>> {
        if mood.phase != Phase::Over {
            return None;
        }
        let next = self.beside(mood, true).filter(|_| !self.p.has("nonext")).map(|at| {
            let item = &self.items[at];
            let wait = mood.left.map(|left| part("span", "ot-vp-count").say(left.to_string()).add(Kid::Draw("<svg viewBox=\"0 0 36 36\" aria-hidden=\"true\"><circle cx=\"18\" cy=\"18\" r=\"16\"/></svg>".into())));
            let words = part("span", "ot-vp-nextwords").add(part("small", "").say("Up next")).add(part("b", "").say(item.name()));
            let play = button("ot-vp-nextcard", format!("Play {}", item.name()), Deed::Pick(at)).all(item.image.clone().map(|src| part("img", "").set("src", src).set("alt", ""))).add(words).all(wait);
            part("div", "ot-vp-nextup").add(play).all(mood.left.map(|_| part("button", "ot-vp-link").set("type", "button").on("click", act(Deed::Stay)).say("Stay here")))
        });
        let related = self.p.related.as_ref().filter(|links| !links.0.is_empty()).map(|links| {
            part("div", "ot-vp-related").all(links.0.iter().take(6).map(|link| part("a", "").set("href", link.href.clone()).all((!link.image.is_empty()).then(|| part("img", "").set("src", link.image.clone()).set("alt", ""))).add(part("span", "").say(link.title.clone()))))
        });
        let again = part("button", "ot-vp-replay").set("type", "button").on("click", act(Deed::Toggle)).add(Kid::Draw(glyph("again"))).add(part("span", "").say("Play again"));
        Some(part("div", "ot-vp-ended").key("ended").add(part("div", "ot-vp-endrow").add(again).all(next)).all(related))
    }

    fn failed<N>(&self, mood: &Mood) -> Option<Part<N>> {
        (mood.phase == Phase::Failed).then(|| {
            let retry = part("button", "ot-vp-cta").set("type", "button").on("click", act(Deed::Retry)).add(Kid::Draw(glyph("again"))).say("Try again");
            part("div", "ot-vp-failed")
                .key("failed")
                .set("role", "alert")
                .add(sign("ot-vp-sad", "info"))
                .add(part("b", "").say(if self.sounds() { "This sound cannot be played" } else { "This film cannot be played" }))
                .add(part("span", "").say("The file may have moved, or your browser does not know its format."))
                .add(retry)
        })
    }

    fn subs<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let track = mood.text?;
        let line = self.talk(mood)?.get(mood.line?)?;
        let lang = self.tracks(mood).get(track).map(|text| text.lang.clone()).filter(|lang| !lang.is_empty());
        let [size, ink, back] = mood.dress;
        let rows = line.text.split('\n').map(|row| part("span", "").say(row));
        Some(
            part("div", "ot-vp-subs")
                .set("data-size", SIZES[(size + 1) % SIZES.len()])
                .set("data-ink", INKS[ink])
                .set("data-back", BACKS[back])
                .when(mood.top, "data-top", "")
                .add(part("p", "").put("lang", lang).set("dir", "auto").all(rows)),
        )
    }

    fn top<N>(&self, mood: &Mood, action: Option<N>) -> Option<Part<N>> {
        let item = self.item(mood);
        let logo = self.p.logo.clone().map(|src| part("img", "ot-vp-logo").set("src", src).set("alt", ""));
        let title = item.title.clone().map(|title| part("div", "ot-vp-heading").add(part("b", "").say(title)).all(item.artist.clone().map(|by| part("span", "").say(by))));
        let live = self.p.has("live").then(|| part("span", "ot-vp-live").say("Live"));
        let badge = self.p.badge.clone().map(|text| part("span", "ot-vp-badge").say(text));
        let like = self.p.has("like").then(|| self.heart(mood));
        let share = self.p.share.is_some().then(|| tool("share", "Share", Deed::Send));
        let left = [logo, title, live, badge].into_iter().flatten().collect::<Vec<_>>();
        let action = action.map(|node| part("div", "ot-vp-own").add(Kid::Own(node)));
        let right = [action, like, share].into_iter().flatten().collect::<Vec<_>>();
        (!left.is_empty() || !right.is_empty()).then(|| part("div", "ot-vp-top").add(part("div", "ot-vp-topleft").all(left)).add(part("div", "ot-vp-topright").all(right)))
    }

    pub(super) fn heart<N>(&self, mood: &Mood) -> Part<N> {
        tool("heart", if mood.liked { "Liked" } else { "Like" }, Deed::Like).set("aria-pressed", mood.liked.to_string()).when(mood.liked, "data-liked", "")
    }

    pub(super) fn gear<N>(&self, mood: &Mood) -> Part<N> {
        let open = mood.panel.is_some_and(|page| page != "chapters");
        tool("gear", "Settings", Deed::Panel("main")).set("id", self.id("gear")).set("aria-expanded", open.to_string())
    }

    fn bar<N>(&self, mood: &Mood) -> Part<N> {
        let item = self.item(mood);
        let bare = self.p.style() == "minimal";
        let chapter = mood.chapter.and_then(|at| item.chapters.0.get(at)).map(|mark| {
            part("button", "ot-vp-chapter").set("type", "button").set("aria-label", format!("Chapters, now {}", mark.text)).on("click", act(Deed::Panel("chapters"))).add(part("span", "").key(mark.text.clone()).say(mark.text.clone())).add(sign("", "right"))
        });
        let mut left = part("div", "ot-vp-side").add(self.shift(mood, "ot-vp-tool ot-vp-play"));
        if self.many() {
            left = left.add(self.step(mood, false)).add(self.step(mood, true));
        } else if !bare {
            left = left.add(self.hop(false)).add(self.hop(true));
        }
        left = left.add(self.volume(mood)).add(self.times(mood)).all(chapter.filter(|_| !bare));
        let mut right = part("div", "ot-vp-side");
        if mood.rate() != 1.0 {
            right = right.add(button("ot-vp-tool ot-vp-pill", format!("Speed {}", super::live::times(mood.rate())), Deed::Panel("speed")).say(super::live::times(mood.rate())));
        }
        if !self.tracks(mood).is_empty() {
            let on = mood.text.is_some();
            let to = if on { None } else { self.usual(mood) };
            right = right.add(tool("text", if on { "Subtitles off" } else { "Subtitles on" }, Deed::Text(to)).set("aria-pressed", on.to_string()));
        }
        right = right.add(self.gear(mood));
        if !bare {
            right = right.add(tool("pip", "Picture in picture", Deed::Tiny).set("data-wideonly", "").set("aria-pressed", mood.small.to_string()));
        }
        if !bare && !self.guest {
            right = right.add(tool("theater", if mood.wide { "Smaller" } else { "Theater" }, Deed::Wide).set("data-wideonly", "").set("aria-pressed", mood.wide.to_string()));
        }
        let large = mood.full || mood.wide;
        right = right.add(tool(if large { "less" } else { "full" }, if large { "Leave full screen" } else { "Full screen" }, Deed::Full));
        let bar = part("div", "ot-vp-bar");
        let bar = if self.guest { bar.on("pointerdown", act(Deed::Own)) } else { bar };
        bar.add(self.line(mood, None)).add(part("div", "ot-vp-tools").add(left).add(right))
    }

    fn over<N>(&self, mood: &Mood, action: Option<N>) -> Vec<Part<N>> {
        let calm = matches!(mood.phase, Phase::Fresh | Phase::Begun);
        let still = mood.cue.is_some_and(|at| self.p.cues.as_ref().is_some_and(|cues| cues.0.get(at).is_some_and(|cue| cue.stops)));
        let mut out = vec![part("div", "ot-vp-faces").key("faces")
            .add(button("", format!("{} seconds back", self.back()), Deed::Face(-1)).set("tabindex", "-1").set("aria-hidden", "true"))
            .add(button("ot-vp-face", if mood.on { "Pause" } else { "Play" }, Deed::Face(0)))
            .add(button("", format!("{} seconds ahead", self.ahead()), Deed::Face(1)).set("tabindex", "-1").set("aria-hidden", "true"))];
        out.push(part("div", "ot-vp-shade").key("shade").set("aria-hidden", "true"));
        let resumed = mood.resumed.filter(|_| mood.phase != Phase::Failed);
        if resumed.is_none() {
            out.extend(self.subs(mood).map(|piece| piece.key("subs")));
        }
        if calm && !still {
            out.push(self.shift(mood, "ot-vp-big").key("big").set("tabindex", "-1"));
        }
        if mood.slow {
            out.push(part("div", "ot-vp-wait").key("wait").set("role", "status").set("aria-label", "Loading").add(Kid::Draw("<svg viewBox=\"0 0 50 50\" aria-hidden=\"true\"><circle cx=\"25\" cy=\"25\" r=\"21\"/><circle cx=\"25\" cy=\"25\" r=\"21\"/></svg>".into())));
        }
        if let Some((ahead, total, serial)) = mood.skip {
            out.push(part("div", "ot-vp-skip").key(format!("skip{serial}")).set("data-side", if ahead { "right" } else { "left" }).set("aria-hidden", "true").add(part("i", "")).add(part("span", "").say(format!("{}{}", if ahead { "+" } else { "−" }, total.round()))));
        }
        if let Some((icon, text, serial)) = &mood.hint {
            let picture = if *icon == "volume" { speaker(mood.loud()) } else { glyph(icon) };
            out.push(part("div", "ot-vp-hint").key(format!("hint{serial}")).set("aria-hidden", "true").add(Kid::Draw(picture)).add(part("span", "").say(text.clone())));
        }
        if let Some(note) = mood.note.and_then(|at| self.p.comments.as_ref()?.0.get(at)) {
            out.push(part("div", "ot-vp-note").key(format!("note{}", mood.note.unwrap_or(0))).add(part("i", "").set("aria-hidden", "true").set("data-face", (hash(&note.who) % 6).to_string()).say(initials(&note.who))).add(part("p", "").add(part("b", "").say(note.who.clone())).say(note.text.clone())));
        }
        if resumed.is_none() {
            out.extend(self.cue(mood));
        }
        if let Some(time) = resumed {
            out.push(part("div", "ot-vp-resumed").key("resumed").add(part("span", "").say(format!("Continues at {}", clock(time, false)))).add(part("button", "ot-vp-link").set("type", "button").on("click", act(Deed::Again)).say("Start over")));
        }
        out.extend(self.ended(mood));
        out.extend(self.failed(mood));
        out.extend(self.top(mood, action).map(|piece| piece.key("top")));
        if mood.phase != Phase::Failed {
            out.push(self.bar(mood).key("bar"));
        }
        out.extend(self.panel(mood));
        out.push(part("p", "ot-vp-said").key("said").set("role", "status").say(mood.said.clone()));
        out
    }

    fn peek<N>(&self, mood: &Mood) -> Vec<Part<N>> {
        let mut out: Vec<Part<N>> = self.item(mood).image.clone().map(|src| part("img", "ot-vp-still").set("src", src).set("alt", "")).into_iter().collect();
        out.push(part("i", "ot-vp-thin").set("aria-hidden", "true").add(part("i", "ot-vp-fill")));
        out.push(self.times(mood));
        out.push(self.volume(mood));
        out.extend(self.p.badge.clone().map(|text| part("span", "ot-vp-badge ot-vp-corner").say(text)));
        out
    }

    pub(super) fn faces() -> String {
        FACES.iter().enumerate().map(|(at, color)| format!(".ot-vp [data-face=\"{at}\"]{{background:{color}}}")).collect()
    }

    pub(super) fn video<N>(&self, mood: &Mood, slots: Slots<N>) -> Part<N> {
        let hover = self.p.has("hover");
        let style = self.p.style();
        let sticky = self.p.has("sticky");
        let faces = Kit::faces();
        let mut blocks: Vec<(u8, &str)> = vec![(0, film_css::BASE), (1, film_css::STAGE)];
        if self.p.comments.is_some() {
            blocks.push((5, &faces));
        }
        if mood.live {
            blocks.extend([(4, film_css::PANEL), (4, film_css::SCREENS)]);
        }
        if style != "bar" {
            blocks.push((6, film_css::LOOKS));
        }
        if sticky {
            blocks.push((5, film_css::STICKY));
        }
        if hover {
            blocks.push((5, film_css::PEEK));
        }
        let side = self.side(mood);
        if !side.is_empty() {
            blocks.push((2, film_css::SIDE));
        }
        let film = self.film(mood, "video", self.p.media_classes(false)).key("film");
        let mut stage = part("div", cx(&["ot-vp-stage", &self.p.frame_classes()])).set("id", self.stage()).add(film).all(slots.kids.into_iter().map(Kid::Own));
        if hover {
            stage = stage.all(self.peek(mood)).on("pointerenter", act(Deed::Hover(true))).on("pointerleave", act(Deed::Hover(false)));
        } else {
            stage = stage
                .set("tabindex", "-1")
                .when(mood.keys, "data-keys", "")
                .when(mood.touch, "data-touch", "")
                .when(mood.panel.is_some(), "data-panel", "")
                .on("keydown", act(Deed::Key))
                .on("keyup", act(Deed::KeyUp))
                .on("pointermove", act(Deed::Stir))
                .on("pointerleave", act(Deed::Gone))
                .on("fullscreenchange", act(Deed::Fullness));
            if mood.live {
                stage = stage.all(self.over(mood, slots.reveal.filter(|_| self.packed.action)));
            }
        }
        let shell = matches!(style, "retro" | "phone" | "browser");
        let kept = if sticky || mood.wide { self.p.shape() } else { "" };
        let hold = part("div", cx(&["ot-vp-hold", kept])).when(sticky, "data-sticky", "").add(stage);
        let hold = if shell { self.shell(mood, style, hold) } else { hold };
        let side = (!side.is_empty()).then(|| self.beside_panel(mood, side));
        let set = part("div", "ot-vp-set").when(side.is_some(), "data-two", "").add(hold).all(side);
        self.root(mood, "").all(self.sheet(mood, &blocks)).add(set).all(caption(self.p.caption.clone()))
    }

    fn shell<N>(&self, mood: &Mood, style: &str, hold: Part<N>) -> Part<N> {
        let extra = match style {
            "browser" => part("div", "ot-vp-tabs").set("aria-hidden", "true").add(part("i", "")).add(part("i", "")).add(part("i", "")).add(part("span", "").say(self.item(mood).title.clone().unwrap_or_else(|| "your-site.com".into()))),
            "retro" => part("div", "ot-vp-knobs").set("aria-hidden", "true").add(part("i", "")).add(part("i", "")).add(part("b", "")),
            _ => part("div", "ot-vp-notch").set("aria-hidden", "true"),
        };
        let shell = part("div", "ot-vp-shell").set("data-shell", style.to_string());
        if style == "browser" {
            shell.add(extra).add(hold)
        } else {
            shell.add(hold).add(extra)
        }
    }
}
