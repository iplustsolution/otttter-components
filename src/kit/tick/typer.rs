use super::typer_css as css;
use super::{part, Act, Kid, Part};
use crate::kit::color::math::Rgba;
use crate::kit::entry::Tell;
use crate::kit::glint::pen;
use crate::kit::sect::Run;
use crate::kit::shine::paint::Paper;
use crate::kit::shine::{drawing, tint};
use crate::kit::{cx, short_hash};
use crate::{Color, Num, Strs, Variant, Visual};

pub mod flow;
pub mod plan;
pub mod scene;

use plan::{shared, Track, Typist, Unit};

const MODES: [&str; 9] = ["fade", "blur", "rise", "wave", "flip", "slot", "glitch", "scramble", "decode"];
const CARETS: [&str; 4] = ["bar", "block", "underscore", "thin"];
const LETTERS: f64 = 58.0;
const PLAY: &str = "<svg viewBox=\"0 0 16 16\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M5 3.2v9.6q0 .9.8.4l7-4.7q.6-.5 0-1l-7-4.7q-.8-.5-.8.4z\"/></svg>";
const PAUSE: &str = "<svg viewBox=\"0 0 16 16\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M4.2 3h2.4v10H4.2zM9.4 3h2.4v10H9.4z\"/></svg>";
const AGAIN: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3 8a5 5 0 1 0 1.6-3.7L3 5.8M3 2.8v3h3\"/></svg>";

props! {
    Typewriter [
        "loop", "once", "slow", "fast", "nocursor", "steady", "mistakes", "cues", "words", "lines", "fade", "blur", "rise", "wave", "flip", "slot", "glitch", "scramble", "decode", "clear", "select",
        "full", "bar", "block", "underscore", "thin", "solid", "smooth", "load", "hover", "scroll", "terminal", "code", "chat", "search", "ai", "controls", "skip", "sound"
    ] {
        text: String,
        type_class: String,
        words: Strs,
        before: String,
        after: String,
        lines: Strs,
        value: String,
        thinking: String,
        streaming: bool,
        lang: String,
        title: String,
        label: String,
        cursor: Visual,
        name: String,
        speed: Num,
        delay: Num,
        hold: Num,
        times: Num,
        at: Num,
        replay: Num,
        playing: bool,
        onstart: Run,
        onend: Run,
        onloop: Run,
        ontype: Tell,
        onword: Tell,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mood {
    pub held: bool,
    pub done: bool,
    pub take: u32,
}

pub struct Drawn<N> {
    pub parts: Vec<Part<N>>,
    pub heard: Vec<(String, String)>,
}

#[derive(Default)]
pub struct Sheet {
    outside: String,
    inside: String,
}

impl Sheet {
    fn add(&mut self, rules: &str) {
        self.inside.push_str(rules);
    }

    fn pair(&mut self, (keys, rules): (&str, &str)) {
        self.outside.push_str(keys);
        self.inside.push_str(rules);
    }

    fn done<N>(self) -> Part<N> {
        part("style", "").say(format!("{}@layer components{{{}}}", self.outside, self.inside))
    }
}

pub struct Cast<N> {
    pub kids: Vec<Kid<N>>,
    pub typist: Typist,
}

fn quoted(text: &str) -> String {
    let safe: String = text.chars().map(|c| if matches!(c, '"' | '\\' | '<' | '>' | '{' | '}' | '(' | ')') || c.is_control() { format!("\\{:x} ", u32::from(c)) } else { c.to_string() }).collect();
    format!("\"{safe}\"")
}

impl<N> Typewriter<N> {
    fn mode(&self) -> &'static str {
        MODES.into_iter().find(|mode| self.look.has(mode)).unwrap_or("")
    }

    fn eased(&self) -> bool {
        !matches!(self.mode(), "" | "scramble" | "decode")
    }

    fn pace(&self) -> f64 {
        match self.speed.map(Num::get).filter(|speed| speed.is_finite() && *speed > 0.0) {
            Some(speed) => 1000.0 / speed.clamp(0.5, 200.0),
            None if self.look.has("fast") => LETTERS / 2.0,
            None if self.look.has("slow") => LETTERS * 2.0,
            None => LETTERS,
        }
    }

    pub fn typist(&self) -> Typist {
        let look = &self.look;
        let long = || self.text.as_ref().map_or(0, |text| text.chars().count()) > 90;
        let unit = if look.has("lines") {
            Unit::Line
        } else if look.has("words") || (matches!(self.mode(), "fade" | "blur") && long()) {
            Unit::Word
        } else {
            Unit::Letter
        };
        let mut typist = Typist::new(unit, self.pace() * if unit == Unit::Word { 1.7 } else { 1.0 });
        typist.steady = look.has("steady") || (self.eased() && unit == Unit::Letter);
        typist.cues = look.has("cues");
        typist.slips = look.has("mistakes") && self.mode().is_empty();
        typist
    }

    fn hue(&self) -> Option<Color> {
        self.look.color.filter(|color| *color != Color::Default)
    }

    fn caret(&self) -> Option<&'static str> {
        let look = &self.look;
        if look.has("nocursor") {
            None
        } else if self.name.is_some() {
            Some("name")
        } else if self.cursor.is_some() {
            Some("sign")
        } else {
            CARETS.into_iter().find(|caret| look.has(caret)).or(if self.eased() { None } else { Some("bar") })
        }
    }

    fn colors(&self) -> String {
        let stop = tint(self.hue().unwrap_or(Color::Sky)).2[0];
        let (day, night) = (pen(stop, Paper::Light), pen(stop, Paper::Dark));
        let caret = if self.hue().is_some() || self.name.is_some() { format!("color-mix(in srgb,{} var(--tw-k),{})", night.hex(), day.hex()) } else { "currentColor".into() };
        let bubble = Rgba::from_oklch(0.55, stop.1.min(0.2), stop.2).hex();
        let mut out = format!("--tw-c:{caret}");
        if self.look.has("chat") || self.look.has("search") {
            out.push_str(&format!(";--tw-b:{bubble}"));
        }
        if self.look.has("select") {
            out.push_str(";--tw-g:color-mix(in oklab,#3b82f6 38%,transparent)");
        }
        match (&self.name, &self.cursor) {
            (Some(name), _) => out.push_str(&format!(";--tw-e:{}", quoted(name))),
            (None, Some(Visual::Text(text))) => out.push_str(&format!(";--tw-e:{}", quoted(text))),
            (None, Some(Visual::Svg(svg))) => out.push_str(&format!(";--tw-e:{}", drawing(svg))),
            _ => {}
        }
        out
    }

    fn loops(&self) -> bool {
        self.look.has("loop") || self.times.is_some() || (self.words.is_some() && !self.look.has("once"))
    }

    fn plan(&self, casts: &[Cast<N>], alike: impl Fn(usize, usize) -> usize) -> (Vec<Track>, f64) {
        let loops = self.loops();
        let hold = self.hold.map(Num::get).filter(|hold| hold.is_finite() && *hold >= 0.0).map_or(1700.0, |hold| hold * 1000.0);
        let count = casts.len();
        let pace = self.pace();
        let mut time = 0.0;
        let mut tracks = Vec::new();
        for (at, cast) in casts.iter().enumerate() {
            let len = cast.typist.len();
            let from = if count > 1 && (at > 0 || loops) { alike((at + count - 1) % count, at) } else { 0 };
            let mut track = Track::default();
            track.show(time, from);
            time = track.write(&cast.typist, time, from);
            if loops || at + 1 < count {
                let keep = if count > 1 { alike(at, (at + 1) % count) } else { 0 };
                time += hold;
                if self.look.has("select") {
                    track.light(time, time + 420.0);
                    time += 420.0;
                } else if self.look.has("clear") {
                    track.wipe(time, len, keep, 0.0);
                } else {
                    let size = if cast.typist.unit == Unit::Letter { 0.46 } else { 1.0 };
                    time = track.wipe(time, len, keep, pace * size);
                }
                if keep == 0 {
                    time += pace * 5.0;
                }
                if count > 1 {
                    track.hide(time);
                }
            }
            tracks.push(track);
        }
        (tracks, time + 30.0)
    }

    pub fn class(&self) -> String {
        self.look.finish("")
    }

    pub fn draw(mut self, typed: Option<(Vec<N>, Typist)>, mood: Option<&Mood>) -> Drawn<N> {
        if self.look.has("chat") {
            let cast = self.chat();
            return self.stage(vec![cast], |_, _| 0, mood);
        }
        if self.look.has("terminal") {
            let cast = self.terminal();
            return self.stage(vec![cast], |_, _| 0, mood);
        }
        if self.look.has("code") {
            let cast = self.source();
            return self.stage(vec![cast], |_, _| 0, mood);
        }
        if let Some(words) = self.words.take().filter(|words| !words.is_empty()) {
            let casts = words
                .iter()
                .map(|word| {
                    let mut typist = self.typist();
                    Cast { kids: typist.cut(word, ""), typist }
                })
                .collect();
            let plain = !(self.look.has("full") || self.look.has("select") || self.look.has("words") || self.look.has("lines") || self.look.has("cues") || self.eased());
            return self.stage(casts, move |one, two| if plain { shared(&words.0[one], &words.0[two]) } else { 0 }, mood);
        }
        let cast = match (self.text.take(), typed) {
            (None, Some((nodes, typist))) => Cast { kids: nodes.into_iter().map(Kid::Own).collect(), typist },
            (text, _) => {
                let mut typist = self.typist();
                Cast { kids: typist.cut(&text.unwrap_or_default(), ""), typist }
            }
        };
        self.stage(vec![cast], |_, _| 0, mood)
    }

    fn stage(mut self, casts: Vec<Cast<N>>, alike: impl Fn(usize, usize) -> usize, mood: Option<&Mood>) -> Drawn<N> {
        let look = self.look.clone();
        let kept = (1..casts.len()).any(|at| alike(at - 1, at) > 0);
        let (tracks, total) = self.plan(&casts, alike);
        let said: Vec<String> = casts.iter().map(|cast| cast.typist.said.trim().to_string()).collect();
        let framed = self.scene();
        let caret = if look.has("chat") { None } else { self.caret() };
        let mode = self.mode();
        let mut sheet = Sheet::default();
        sheet.outside.push_str(css::COUNT);
        sheet.add(css::BASE);
        let colors = self.colors();
        let delay = self.delay.map(Num::get).filter(|delay| delay.is_finite()).map_or(0.0, |delay| delay * 1000.0);
        let at = self.at.map(|at| at.get().clamp(0.0, 1.0));
        let take = mood.map_or(0, |mood| mood.take) + self.replay.map_or(0, |replay| replay.get().max(0.0) as u32);
        let done = mood.is_some_and(|mood| mood.done);
        let held = at.is_some() || self.playing == Some(false) || mood.is_some_and(|mood| mood.held);
        let name = format!("ot-tw-{}", short_hash(&format!("{said:?}{look:?}{colors}{total}{delay}{at:?}{:?}{:?}", self.before, self.times)));
        sheet.add(&format!(".{name}{{{colors}}}"));
        for cast in &casts {
            sheet.add(&cast.typist.rules());
        }
        let count = match self.times.map(|times| times.get().max(1.0) as u32) {
            Some(times) => format!("{times} backwards"),
            None if self.loops() => "infinite both".into(),
            None => "both".into(),
        };
        let start = at.map_or(delay, |at| -at * total);
        let spread = |len: usize| if self.eased() { (len as f64 + 4.0) / (len as f64).max(1.0) } else { 1.0 };
        let mut runs = String::new();
        for (line, (track, cast)) in tracks.iter().zip(&casts).enumerate() {
            let keys = format!("{name}-{line}{}", if take % 2 == 1 { "r" } else { "" });
            sheet.outside.push_str(&track.frames(&keys, total, spread(cast.typist.len())));
            sheet.add(&format!(".{name} .l{line}{{--tw-l:{}}}", cast.typist.len()));
            if let (Some(_), Some(first)) = (caret, cast.typist.starts.iter().next_back()) {
                sheet.add(&format!(".{name} .l{line} .w{first}>i:nth-child({})::after{{display:none}}", cast.typist.len() - first));
            }
            if !done {
                runs.push_str(&format!(".{name} .l{line}{{animation:{keys} {total:.0}ms linear {start:.0}ms {count}}}"));
            }
        }
        let clock = if take % 2 == 1 { "ot-tw-tock" } else { "ot-tw-tick" };
        let mut calm = String::new();
        let mut heard = Vec::new();
        let mut ticks: Vec<Part<N>> = Vec::new();
        let span = if self.loops() { total } else { 1.0 };
        let repeat = count.replace(" both", "").replace("both", "1");
        if !done && (self.onstart.is_some() || self.onend.is_some() || self.onloop.is_some()) {
            runs.push_str(&format!(".{name} .e{{animation:{clock} {total:.0}ms linear {:.0}ms {repeat}}}", start + 1.0));
            calm = format!("@media(prefers-reduced-motion:reduce){{.{name} .e{{animation:{clock} 1ms 1ms}}}}");
            ticks.push(part("u", "ot-tw-run ot-tw-tick e").on("animationstart", Act::Down("start".into())).on("animationend", Act::Down("end".into())).on("animationiteration", Act::Down("loop".into())));
        }
        let wants = self.ontype.is_some() || self.onword.is_some();
        for (track, cast) in tracks.iter().zip(&casts).filter(|_| !done && (wants || look.has("sound"))) {
            for (beat, from, to) in &track.words {
                let Some((_, word, far)) = cast.typist.marks.iter().find(|(at, ..)| at == beat) else {
                    continue;
                };
                let mut tick = |when: f64, act: Act| {
                    let index = ticks.len();
                    runs.push_str(&format!(".{name} .e{index}{{animation:{clock} {span:.0}ms linear {:.0}ms {repeat}}}", start + when.max(1.0)));
                    ticks.push(part("u", format!("ot-tw-run ot-tw-tick e{index}")).on("animationstart", act.clone()).on("animationiteration", act));
                };
                if wants {
                    tick(*to, Act::Place(heard.len()));
                    heard.push((word.clone(), cast.typist.said[..*far].trim().to_string()));
                }
                if look.has("sound") {
                    tick(*from, Act::Column(word.chars().count()));
                }
            }
        }
        sheet.add(&format!("@media(prefers-reduced-motion:no-preference){{{runs}}}{calm}@media print{{.{name} .ot-tw-run{{animation:none!important}}}}"));
        if !ticks.is_empty() {
            sheet.pair(css::TICK);
        }
        let mut worn = vec!["ot-tw-run ot-tw-line"];
        if self.eased() {
            sheet.outside.push_str(css::SMOOTH);
        }
        let shaped = format!("ot-tw-{mode}");
        match mode {
            "" => {}
            "scramble" | "decode" => {
                sheet.pair(css::CODES);
                worn.push("ot-tw-code");
                sheet.add(if mode == "decode" { css::DECODE } else { css::SCRAMBLE });
                worn.push(if mode == "decode" { "ot-tw-far" } else { "ot-tw-near" });
            }
            _ => {
                sheet.add(css::MODES.iter().find(|(name, _)| *name == mode).map_or("", |(_, rules)| rules));
                worn.push(&shaped);
            }
        }
        if casts.iter().any(|cast| cast.typist.beats.iter().any(|beat| beat.slip)) {
            sheet.pair(css::SLIP);
        }
        let shape = format!("ot-tw-c-{}", caret.unwrap_or_default());
        if let Some(caret) = caret {
            sheet.pair(css::CARET);
            sheet.add(css::CARETS.iter().find(|(name, _)| *name == caret).map_or("", |(_, rules)| rules));
            worn.push(&shape);
            if look.variant == Some(Variant::Glow) {
                sheet.add(css::HALO);
                worn.push("ot-tw-halo");
            }
            if look.has("smooth") {
                sheet.add(css::EASE);
                worn.push("ot-tw-ease");
            } else if !look.has("solid") && caret != "name" {
                sheet.add(css::BLINK);
                worn.push("ot-tw-blink");
            }
        }
        let worn = worn.join(" ");
        let many = casts.len() > 1;
        let rows = look.has("terminal") || look.has("code");
        let sided = many && (self.before.is_some() || kept);
        let (before, after) = (self.before.take(), self.after.take());
        let voiced = casts.iter().any(|cast| cast.typist.voiced);
        let body: Vec<Part<N>> = casts
            .into_iter()
            .enumerate()
            .map(|(line, cast)| {
                let class = crate::tw(&format!("l{line} {worn}"), self.type_class.as_deref());
                let edge = |text: &Option<String>| text.clone().filter(|_| many).map(|text| part("span", "ot-tw-tail").say(text));
                let mut made = part("span", class).all(edge(&before));
                let mut kids = cast.kids;
                if caret.is_some() {
                    made = made.add(part("b", "a"));
                    match kids.last_mut() {
                        Some(Kid::Part(row)) if rows => row.kids.push(Kid::Part(part("b", ""))),
                        _ => kids.push(Kid::Part(part("b", ""))),
                    }
                }
                made.all(kids).all(edge(&after))
            })
            .collect();
        let mut eye = part("span", "");
        if voiced {
            sheet.add(css::BIT);
        } else {
            eye = eye.set("aria-hidden", "true");
        }
        let mut wear: Vec<&str> = Vec::new();
        if held {
            sheet.add(css::HELD);
            wear.push("ot-tw-held");
        } else if look.has("scroll") {
            sheet.add(css::SCROLL);
            wear.push("ot-tw-scroll");
        } else if look.has("hover") {
            sheet.add(css::HOVER);
            wear.push("ot-tw-hover");
        } else if !look.has("load") {
            sheet.pair(css::EYE);
            wear.push("ot-tw-eye");
        }
        let full = [before.clone().unwrap_or_default(), said.join(", "), after.clone().unwrap_or_default()].concat();
        let block = if many {
            sheet.add(css::STACK);
            vec![part("span", cx(&["ot-tw-stack", if sided { "ot-tw-side" } else { "" }])).all(body)]
        } else {
            body
        };
        let flag = if colors.contains("--tw-k") { "[--tw-k:0%] dark:[--tw-k:100%]" } else { "" };
        let front = cx(&[&name, "ot-tw", &wear.join(" "), flag]);
        if framed {
            let root = self.frame(&mut sheet, &front, full, block, ticks);
            return Drawn { parts: vec![sheet.done(), root], heard };
        }
        let edge = |text: Option<String>| text.filter(|_| !many).map(Kid::Text);
        eye = eye.all(edge(before)).all(block).all(edge(after)).all(ticks);
        let mut root = part("span", look.finish(&front)).put("id", look.id.clone());
        if !voiced {
            root = root.add(part("span", "sr-only ot-tw-said").say(full));
        }
        root = root.add(eye);
        root.main = true;
        if look.has("skip") && !done {
            root = root.on("click", Act::Settle);
        }
        if look.has("controls") {
            sheet.add(css::TOOLS);
            let still = mood.is_some_and(|mood| mood.held);
            let tool = |label: &str, act: Act, svg: &str| part("button", "").set("type", "button").set("aria-label", label).on("click", act).add(Kid::Draw(svg.to_string()));
            root = root.add(part("span", "ot-tw-tools").add(tool(if still { "Play" } else { "Pause" }, Act::Flip, if still { PLAY } else { PAUSE })).add(tool("Replay", Act::Retry, AGAIN)));
        }
        Drawn { parts: vec![sheet.done(), root], heard }
    }
}

#[macro_export]
macro_rules! typewriter {
    (@view $p:ident $a:tt $b:tt [$($o:tt)*]) => { $crate::__weigh_typer!([$($o)*] light $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start typewriter Typewriter; text: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start typewriter Typewriter; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_typer {
    ([] light $p:ident $a:tt) => {{
        let __typed = $crate::__typer_kids!($p);
        $crate::__shine_draw!($p.draw(__typed, ::core::option::Option::None).parts, $a)
    }};
    ([] flow $p:ident $a:tt) => {{
        let __runs = keep($crate::kit::typer::flow::Flow::default());
        let mut __now = __runs.with(::core::clone::Clone::clone);
        if __now.grow($p.value.as_deref().unwrap_or_default()) {
            __runs.set(::core::clone::Clone::clone(&__now));
        }
        $crate::__shine_draw!($p.pour(&__now), $a)
    }};
    ([] told $p:ident $a:tt) => {{
        let __typed = $crate::__typer_kids!($p);
        let __bells = $p.bells();
        let __drawn = $p.draw(__typed, ::core::option::Option::None);
        let __heard = __drawn.heard;
        $crate::__glint_live!(__drawn.parts, $a, move |__act: &$crate::kit::tick::Act| $crate::__typer_ring!(__bells, __heard, __act))
    }};
    ([] rich $p:ident $a:tt) => {{
        let __mood: State<$crate::kit::typer::Mood> = state($crate::kit::typer::Mood::default());
        let __typed = $crate::__typer_kids!($p);
        let __bells = $p.bells();
        let __drawn = $p.draw(__typed, ::core::option::Option::Some(&__mood.get()));
        let __heard = __drawn.heard;
        $crate::__glint_live!(__drawn.parts, $a, move |__act: &$crate::kit::tick::Act| {
            let __next = __mood.get().after(__act);
            if __next != __mood.get() {
                __mood.set(__next);
            }
            $crate::__typer_ring!(__bells, __heard, __act)
        })
    }};
    ([value $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_typer!([$($o)*] flow $($n)*) };
    ([(controls) $($o:tt)*] flow $($n:tt)*) => { $crate::__weigh_typer!([$($o)*] flow $($n)*) };
    ([(controls) $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_typer!([$($o)*] rich $($n)*) };
    ([(skip) $($o:tt)*] flow $($n:tt)*) => { $crate::__weigh_typer!([$($o)*] flow $($n)*) };
    ([(skip) $($o:tt)*] $k:ident $($n:tt)*) => { $crate::__weigh_typer!([$($o)*] rich $($n)*) };
    ([onstart $($o:tt)*] $($n:tt)*) => { $crate::__weigh_typer!([bell $($o)*] $($n)*) };
    ([onend $($o:tt)*] $($n:tt)*) => { $crate::__weigh_typer!([bell $($o)*] $($n)*) };
    ([onloop $($o:tt)*] $($n:tt)*) => { $crate::__weigh_typer!([bell $($o)*] $($n)*) };
    ([ontype $($o:tt)*] $($n:tt)*) => { $crate::__weigh_typer!([bell $($o)*] $($n)*) };
    ([onword $($o:tt)*] $($n:tt)*) => { $crate::__weigh_typer!([bell $($o)*] $($n)*) };
    ([bell $($o:tt)*] light $($n:tt)*) => { $crate::__weigh_typer!([$($o)*] told $($n)*) };
    ([(sound) $($o:tt)*] light $($n:tt)*) => { $crate::__weigh_typer!([$($o)*] told $($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_typer!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __typer_ring {
    ($bells:ident, $heard:ident, $act:ident) => {
        match $act {
            $crate::kit::tick::Act::Down(__name) => $bells.ring(__name),
            $crate::kit::tick::Act::Place(__at) => {
                if let ::core::option::Option::Some((__word, __text)) = $heard.get(*__at) {
                    $bells.tell(__word, __text);
                }
            }
            $crate::kit::tick::Act::Column(__count) => {
                for __at in 0..(*__count).min(16) as u32 {
                    timer::after(__at * $bells.pace, move || audio::play(&audio::Tone { frequency: 1500.0 + f64::from(__at % 5) * 130.0, milliseconds: 14, volume: 0.035, ..::core::default::Default::default() }));
                }
            }
            _ => {}
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __typer_kids {
    ($p:ident) => {{
        fn __walk(node: Node, typist: &mut $crate::kit::typer::plan::Typist) -> Node {
            match node {
                Node::Text(__text) => Node::from(typist.voice::<Node>(&__text).into_iter().map(|__kid| match __kid {
                    $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                    $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                    $crate::kit::tick::Kid::Own(__own) => __own,
                    $crate::kit::tick::Kid::Part(__part) => $crate::kit::badge::build(
                        __part,
                        &mut |__tag, __attrs, __kids, _| Node::element(__tag, __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect(), __kids),
                        |__svg| markup(__svg),
                    ),
                }).collect::<::std::vec::Vec<Node>>()),
                Node::Element { tag: "br", attrs, children } => {
                    typist.turn();
                    Node::element("br", attrs, children)
                }
                Node::Element { tag, attrs, children } => {
                    let __from = typist.len();
                    let __children = children.into_iter().map(|__kid| __walk(__kid, typist)).collect();
                    Node::element("span", ::std::vec![::otttter::Attr { name: "class", value: ::otttter::Value::Text(typist.bit(__from)) }], ::std::vec![Node::element($crate::kit::typer::renamed(tag), attrs, __children)])
                }
                Node::Fragment(__all) => Node::from(__all.into_iter().map(|__kid| __walk(__kid, typist)).collect::<::std::vec::Vec<Node>>()),
                __other => __other,
            }
        }
        if !$p.kids.is_empty() {
            if let ::core::option::Option::Some(__text) = $p.text.take() {
                $p.kids.insert(0, Node::from(__text));
            }
        }
        $crate::__shine_text!($p);
        if $p.text.is_none() && !$p.kids.is_empty() {
            let mut __typist = $p.typist();
            let __kids = ::std::mem::take(&mut $p.kids);
            let __nodes = __kids.into_iter().map(|__kid| __walk(__kid, &mut __typist)).collect::<::std::vec::Vec<Node>>();
            ::core::option::Option::Some((__nodes, __typist))
        } else {
            ::core::option::Option::None
        }
    }};
}

pub fn renamed(tag: &'static str) -> &'static str {
    match tag {
        "i" => "em",
        "b" => "strong",
        tag => tag,
    }
}

#[derive(Clone)]
pub struct Bells {
    start: Option<Run>,
    end: Option<Run>,
    turn: Option<Run>,
    text: Option<Tell>,
    word: Option<Tell>,
    pub pace: u32,
}

impl Bells {
    pub fn ring(&self, name: &str) {
        let bell = match name {
            "start" => &self.start,
            "end" => &self.end,
            _ => &self.turn,
        };
        if let Some(bell) = bell {
            bell();
        }
    }

    pub fn tell(&self, word: &str, text: &str) {
        if let Some(tell) = &self.word {
            tell(word.to_string());
        }
        if let Some(tell) = &self.text {
            tell(text.to_string());
        }
    }
}

impl<N> Typewriter<N> {
    pub fn bells(&self) -> Bells {
        Bells { start: self.onstart.clone(), end: self.onend.clone(), turn: self.onloop.clone(), text: self.ontype.clone(), word: self.onword.clone(), pace: self.pace() as u32 }
    }
}

impl Mood {
    pub fn after(&self, act: &Act) -> Mood {
        match act {
            Act::Flip => Mood { held: !self.held, done: false, take: self.take },
            Act::Retry => Mood { held: false, done: false, take: self.take + 1 },
            Act::Settle => Mood { done: true, ..self.clone() },
            _ => self.clone(),
        }
    }
}
