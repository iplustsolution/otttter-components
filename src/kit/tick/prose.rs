pub mod blocks;
pub mod draw;
pub mod inline;
pub mod link;

use super::head::words::joined;
use super::prose_css::{self as css, Theme, THEMES};
use super::{part, Kid, Part};
use crate::kit::many_css::{hex, hue};
use crate::kit::nav::slug;
use crate::kit::{cx, ink, short_hash};
use crate::{icons, Color, Num};
use draw::{contents, count, Pen, Rules};
use std::collections::HashMap;

const SIZES: [&str; 5] = ["text-sm leading-6", "text-[0.9375rem] leading-7", "text-base leading-7", "text-lg leading-8", "text-xl leading-9"];
const ALWAYS: &str = "min-w-0 max-w-[65ch] text-pretty text-stone-700 dark:text-stone-300 [&>:first-child]:mt-0 [&>:last-child]:mb-0";
const TAGS: [(&str, &str); 31] = [
    ("h1", "[&_h1]:mb-6 [&_h1]:mt-0 [&_h1]:text-[2.25em] [&_h1]:font-bold [&_h1]:leading-[1.1] [&_h1]:tracking-[-0.025em] [&_h1]:text-stone-900 dark:[&_h1]:text-white"),
    ("h2", "[&_h2]:mb-4 [&_h2]:mt-[2em] [&_h2]:text-[1.5em] [&_h2]:font-semibold [&_h2]:leading-[1.3] [&_h2]:tracking-[-0.015em] [&_h2]:text-stone-900 dark:[&_h2]:text-white"),
    ("h3", "[&_h3]:mb-3 [&_h3]:mt-[1.6em] [&_h3]:text-[1.25em] [&_h3]:font-semibold [&_h3]:leading-[1.4] [&_h3]:text-stone-900 dark:[&_h3]:text-white"),
    ("h4", "[&_h4]:mb-2 [&_h4]:mt-[1.5em] [&_h4]:font-semibold [&_h4]:text-stone-900 dark:[&_h4]:text-white"),
    ("p", "[&_p]:my-[1.25em]"),
    ("a", "[&_a]:font-medium [&_a]:text-orange-600 [&_a]:underline [&_a]:decoration-orange-500/40 [&_a]:underline-offset-4 [&_a:hover]:decoration-orange-500 dark:[&_a]:text-orange-400"),
    ("strong", "[&_strong]:font-semibold [&_strong]:text-stone-900 dark:[&_strong]:text-white"),
    ("ul", "[&_ul]:my-[1.25em] [&_ul]:list-disc [&_ul]:pl-[1.6em]"),
    ("ol", "[&_ol]:my-[1.25em] [&_ol]:list-decimal [&_ol]:pl-[1.6em]"),
    ("li", "[&_li]:my-[0.5em] [&_li]:pl-[0.3em] [&_li::marker]:text-stone-400 dark:[&_li::marker]:text-stone-500"),
    ("code", "[&_code]:rounded-md [&_code]:bg-stone-900/[0.06] [&_code]:px-[0.4em] [&_code]:py-[0.15em] [&_code]:font-mono [&_code]:text-[0.875em] [&_code]:text-stone-900 dark:[&_code]:bg-white/10 dark:[&_code]:text-stone-100"),
    ("pre", "[&_pre]:my-[1.6em] [&_pre]:overflow-x-auto [&_pre]:rounded-xl [&_pre]:bg-stone-950 [&_pre]:p-4 [&_pre]:text-[0.875em] [&_pre]:leading-[1.7] [&_pre]:text-stone-100 dark:[&_pre]:ring-1 dark:[&_pre]:ring-white/10 [&_pre_code]:bg-transparent [&_pre_code]:p-0 [&_pre_code]:text-[1em] [&_pre_code]:text-stone-100 dark:[&_pre_code]:bg-transparent"),
    ("blockquote", "[&_blockquote]:my-[1.6em] [&_blockquote]:border-l-4 [&_blockquote]:border-orange-500 [&_blockquote]:pl-[1em] [&_blockquote]:italic [&_blockquote]:text-stone-800 dark:[&_blockquote]:text-stone-200"),
    ("hr", "[&_hr]:my-[2.5em] [&_hr]:border-stone-900/10 dark:[&_hr]:border-white/10"),
    ("img", "[&_img]:my-[2em] [&_img]:h-auto [&_img]:max-w-full [&_img]:rounded-xl"),
    ("table", "[&_table]:my-[2em] [&_table]:w-full [&_table]:text-[0.875em]"),
    ("th", "[&_th]:border-b [&_th]:border-stone-900/15 [&_th]:py-2 [&_th]:pr-4 [&_th]:text-left [&_th]:font-semibold [&_th]:text-stone-900 dark:[&_th]:border-white/15 dark:[&_th]:text-white"),
    ("td", "[&_td]:border-b [&_td]:border-stone-900/10 [&_td]:py-2 [&_td]:pr-4 dark:[&_td]:border-white/10"),
    ("h5", "[&_h5]:mb-2 [&_h5]:mt-[1.5em] [&_h5]:text-[0.9em] [&_h5]:font-semibold [&_h5]:text-stone-900 dark:[&_h5]:text-white"),
    ("h6", "[&_h6]:mb-2 [&_h6]:mt-[1.5em] [&_h6]:text-[0.85em] [&_h6]:font-semibold [&_h6]:text-stone-600 dark:[&_h6]:text-stone-400"),
    ("mark", "[&_mark]:rounded [&_mark]:bg-yellow-300/50 [&_mark]:px-[0.2em] [&_mark]:text-stone-900 dark:[&_mark]:bg-yellow-400/25 dark:[&_mark]:text-white"),
    ("kbd", "[&_kbd]:rounded-md [&_kbd]:border [&_kbd]:border-b-2 [&_kbd]:border-stone-900/15 [&_kbd]:px-[0.45em] [&_kbd]:py-[0.1em] [&_kbd]:font-mono [&_kbd]:text-[0.8em] dark:[&_kbd]:border-white/20"),
    ("dl", "[&_dl]:my-[1.25em]"),
    ("dt", "[&_dt]:mt-[1em] [&_dt]:font-semibold [&_dt]:text-stone-900 dark:[&_dt]:text-white"),
    ("dd", "[&_dd]:mt-[0.25em]"),
    ("figure", "[&_figure]:my-[2em] [&_figure>img]:my-0"),
    ("figcaption", "[&_figcaption]:mt-[0.8em] [&_figcaption]:text-[0.875em] [&_figcaption]:text-stone-500 dark:[&_figcaption]:text-stone-400"),
    ("details", "[&_details]:my-[1.25em]"),
    ("summary", "[&_summary]:cursor-pointer [&_summary]:font-semibold [&_summary]:text-stone-900 dark:[&_summary]:text-white"),
    ("video", "[&_video]:my-[2em] [&_video]:max-w-full [&_video]:rounded-xl"),
    ("iframe", "[&_iframe]:my-[2em] [&_iframe]:aspect-video [&_iframe]:h-auto [&_iframe]:w-full [&_iframe]:rounded-xl"),
];
const GROUPS: [(&str, &[&str]); 7] = [
    ("mark", &["mark"]),
    ("kbd", &["kbd", "samp"]),
    ("dl", &["dl"]),
    ("media", &["img", "video", "iframe", "figure", "svg", "canvas"]),
    ("table", &["table"]),
    ("details", &["details"]),
    ("form", &["fieldset"]),
];
const BODY: [&str; 13] = ["dropcap", "lead", "justify", "hyphens", "numbered", "striped", "breakout", "external", "focus", "columns", "leading", "progress", "fold"];
const RULES: [&str; 6] = ["dots", "stars", "leaf", "fade", "bold", "wave"];
const LINKS: [&str; 3] = ["plain", "marker", "sweep"];
const DYES: [&str; 4] = ["auto", "paper", "sepia", "night"];

props! {
    Prose [
        "wide", "center", "dropcap", "lead", "justify", "hyphens", "numbered", "striped", "breakout", "external", "focus",
        "invert", "paper", "anchors", "toc", "progress", "time", "fold", "streaming", "copy", "controls"
    ] {
        markdown: String,
        theme: String,
        accent: String,
        measure: Num,
        leading: Num,
        columns: Num,
        fold: Num,
        level: Num,
        font: String,
        toc: String,
        toc_title: String,
        hr: String,
        links: String,
        more: String,
        less: String,
        time: String,
        remember: String,
        lang: String,
        dir: String,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub level: u8,
    pub text: String,
    pub id: String,
}

#[derive(Clone, Debug, Default)]
pub struct Outline {
    pub heads: Vec<Head>,
    used: HashMap<String, usize>,
}

impl Outline {
    pub fn name(&mut self, level: u8, text: &str, id: Option<&str>) -> String {
        let made = id.is_none();
        let base = id.map_or_else(|| slug(text), str::to_string);
        let base = if base.is_empty() { "part".to_string() } else { base };
        let mut name = base.clone();
        while made && self.used.contains_key(&name) {
            let times = self.used.entry(base.clone()).or_insert(1);
            *times += 1;
            name = format!("{base}-{times}");
        }
        self.used.entry(name.clone()).or_insert(1);
        self.heads.push(Head { level, text: text.split_whitespace().collect::<Vec<_>>().join(" "), id: name.clone() });
        name
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reader {
    pub zoom: i8,
    pub face: usize,
    pub dye: usize,
}

impl Reader {
    pub fn read(text: &str) -> Reader {
        let mut all = text.split(' ').map(|part| part.parse::<i8>().unwrap_or(0));
        let mut next = |least: i8, most: i8| all.next().unwrap_or(0).clamp(least, most);
        Reader { zoom: next(-2, 3), face: next(0, 2) as usize, dye: next(0, 3) as usize }
    }

    pub fn text(self) -> String {
        format!("{} {} {}", self.zoom, self.face, self.dye)
    }

    pub fn press(self, what: &str) -> Reader {
        match what.split_once(':') {
            Some(("zoom", by)) => Reader { zoom: self.zoom.saturating_add(by.parse().unwrap_or(0)).clamp(-2, 3), ..self },
            Some(("face", at)) => Reader { face: at.parse().unwrap_or(0).min(2), ..self },
            Some(("dye", at)) => Reader { dye: at.parse().unwrap_or(0).min(3), ..self },
            _ => self,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Mood {
    pub reader: Reader,
    pub copied: Option<usize>,
}

fn low(value: &Option<String>) -> Option<String> {
    value.as_deref().map(|value| value.trim().to_lowercase())
}

fn one_of(value: &Option<String>, known: &[&'static str]) -> Option<String> {
    low(value).and_then(|value| known.iter().find(|known| **known == value)).map(|known| (*known).to_string())
}

fn clean(value: &str) -> String {
    value.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '#' | '(' | ')' | ',' | '.' | '%' | ' ' | '/' | '-')).take(80).collect()
}

fn sized(value: Option<Num>, least: f64, most: f64) -> Option<f64> {
    value.map(Num::get).filter(|value| value.is_finite()).map(|value| (value.clamp(least, most) * 100.0).round() / 100.0)
}

impl<N> Prose<N> {
    fn classes(&self, tags: Option<&[&str]>) -> String {
        let look = &self.look;
        let shown = TAGS.iter().filter(|(tag, _)| tags.map_or(true, |tags| tags.contains(tag))).map(|(_, class)| *class).collect::<Vec<_>>().join(" ");
        look.finish(&cx(&[ALWAYS, &shown, look.pick(SIZES), if look.has("wide") { "max-w-none" } else { "" }, if look.has("center") { "mx-auto" } else { "" }]))
    }

    pub fn class(&self) -> String {
        self.classes(None)
    }

    pub fn class_for(&self, tags: &[&str]) -> String {
        self.classes(Some(tags))
    }

    pub fn named(&self) -> bool {
        self.look.has("anchors") || self.toc_side().is_some()
    }

    fn toc_side(&self) -> Option<&'static str> {
        match low(&self.toc).as_deref() {
            Some("left") => Some("left"),
            Some("top") => Some("top"),
            Some("none" | "off") => None,
            Some(_) => Some("right"),
            None => self.look.has("toc").then_some("right"),
        }
    }

    fn themed(&self) -> &'static Theme {
        let name = low(&self.theme).unwrap_or_default();
        THEMES.iter().find(|theme| theme.name == name).unwrap_or(&THEMES[0])
    }

    fn numbers(&self, theme: &Theme) -> String {
        let mut out = String::new();
        let mut add = |name: &str, value: String| out.push_str(&format!("--ps-{name}:{value};"));
        match (&self.accent, self.look.color) {
            (Some(accent), _) => add("h", clean(hex(accent.trim()))),
            (None, Some(color)) if color != Color::Default => add("h", hex(hue(color)).to_string()),
            _ if theme.tint.is_empty() => add("h", hex("orange").to_string()),
            _ => {}
        }
        if let Some(measure) = sized(self.measure, 20.0, 200.0) {
            add("measure", format!("{measure}ch"));
        }
        if let Some(leading) = sized(self.leading, 1.0, 3.0) {
            add("lead", leading.to_string());
        }
        if let Some(columns) = sized(self.columns, 1.0, 6.0) {
            add("cols", columns.round().to_string());
        }
        if let Some(fold) = sized(self.fold, 6.0, 400.0) {
            add("fold", format!("{fold}rem"));
        }
        let serif = theme.serif && self.font.is_none();
        let face = match low(&self.font).as_deref() {
            Some("serif") => "var(--ps-serif)".to_string(),
            Some("mono") => "var(--ps-mono)".to_string(),
            Some("sans") => "var(--ps-sans)".to_string(),
            Some("rounded") => "ui-rounded,'SF Pro Rounded','Nunito',var(--ps-sans)".to_string(),
            Some(_) => format!("'{}',var(--ps-sans)", clean(self.font.as_deref().unwrap_or_default().trim())),
            None if serif => "var(--ps-serif)".to_string(),
            None => return out,
        };
        out + "font-family:" + &face + ";"
    }
}

impl<N: From<String>> Prose<N> {
    fn tools(&self, reader: Reader) -> Part<N> {
        let press = |what: String, name: &str, on: Option<bool>| {
            let button = part("button", "").set("type", "button").set("data-ps-do", what).set("aria-label", name).set("title", name);
            button.put("aria-pressed", on.map(|on| on.to_string()))
        };
        let zoom = part("div", "")
            .add(press("zoom:-1".into(), "Smaller text", None).when(reader.zoom <= -2, "disabled", "").add(part("span", "text-xs").say("A")))
            .add(press("zoom:1".into(), "Larger text", None).when(reader.zoom >= 3, "disabled", "").add(part("span", "text-lg").say("A")));
        let faces = [("Own font", "Aa", ""), ("Plain font", "Aa", "font-sans"), ("Book font", "Aa", "font-serif")];
        let faces = faces.iter().enumerate().skip(1).map(|(at, (name, words, class))| {
            let on = reader.face == at;
            press(format!("face:{}", if on { 0 } else { at }), name, Some(on)).add(part("span", *class).say(*words))
        });
        let names = ["Colors of the page", "White paper", "Warm paper", "Night"];
        let dyes = DYES.iter().zip(names).enumerate().map(|(at, (dye, name))| press(format!("dye:{at}"), name, Some(reader.dye == at)).add(part("span", "ot-ps-dye").set("data-ps-dye", *dye)));
        part("div", "ot-ps-tools").set("role", "group").set("aria-label", "Reading settings").add(zoom).add(part("div", "").all(faces)).add(part("div", "").all(dyes))
    }

    pub fn draw(mut self, said: &str, tags: &[&str], outline: Outline, mood: Option<Mood>) -> Part<N> {
        let theme = self.themed();
        let has = |look: &crate::Look, word: &str| look.has(word);
        let live = has(&self.look, "streaming");
        let anchors = has(&self.look, "anchors");
        let side = self.toc_side();
        let text = self.markdown.take();
        let start: String = text.as_deref().unwrap_or(said).chars().take(60).collect();
        let doc = blocks::read(text.as_deref().unwrap_or_default(), live);
        let linked = text.as_deref().is_some_and(|text| text.contains("](#"));
        let shift = sized(self.level, 1.0, 6.0).map_or(0, |level| level as u8 - 1);
        let rules = Rules {
            live,
            ids: anchors || side.is_some() || linked,
            anchors,
            external: has(&self.look, "external"),
            lit: theme.light_code,
            shift,
            copied: mood.filter(|_| has(&self.look, "copy")).map(|mood| mood.copied),
            salt: short_hash(&start),
        };
        let mut pen = Pen::new(rules, &doc.refs);
        pen.outline = outline;
        let mut kids: Vec<Kid<N>> = pen.blocks(&doc.blocks, true);
        kids.extend(pen.ending().map(Kid::from));
        if text.is_some() && tags.is_empty() && kids.is_empty() && live {
            kids.push(part("p", "").add(part("span", "ot-ps-caret").set("aria-hidden", "true")).into());
        }
        kids.extend(std::mem::take(&mut self.kids).into_iter().map(Kid::Own));
        if anchors {
            pen.want("hash");
        }
        let mut wants = std::mem::take(&mut pen.wants);
        let words = pen.words + count(said);
        let heads = std::mem::take(&mut pen.outline).heads;
        for (name, members) in GROUPS {
            if members.iter().any(|tag| tags.contains(tag)) {
                wants.push(name);
            }
        }

        let mut on: Vec<&'static str> = BODY.into_iter().filter(|word| has(&self.look, word)).collect();
        if self.leading.is_some() {
            on.push("leading");
        }
        if self.columns.is_some() {
            on.push("columns");
        }
        let first = doc.blocks.iter().find_map(|block| if let blocks::Block::Text(text) = block { Some(text.as_str()) } else { None }).unwrap_or(said);
        let first: String = first.chars().take(24).collect();
        if joined(&first) || !first.chars().any(char::is_alphanumeric) {
            on.retain(|word| *word != "dropcap");
        }
        wants.extend(on.iter().copied());
        let folds = (self.fold.is_some() || has(&self.look, "fold")) && !live;
        let on: Vec<&str> = on.into_iter().filter(|word| !matches!(*word, "progress" | "fold")).collect();
        let hr = one_of(&self.hr, &RULES);
        let links = one_of(&self.links, &LINKS);
        let paper = theme.paper || has(&self.look, "paper") || mood.is_some_and(|mood| mood.reader.dye > 0);
        let reader = mood.map(|mood| mood.reader).filter(|_| has(&self.look, "controls"));
        let time = self.time.take().or_else(|| has(&self.look, "time").then(|| "min read".to_string()));
        let toc = side.and_then(|side| contents(&heads, self.toc_title.take().unwrap_or_else(|| "On this page".into())).map(|toc| (side, toc)));
        for (name, wanted) in [
            ("rules", hr.is_some()),
            ("links", links.is_some()),
            ("paper", paper),
            ("tools", reader.is_some()),
            ("time", time.is_some()),
            ("fold", folds),
            ("toc", toc.is_some()),
            ("live", live),
            ("query", theme.name == "magazine"),
        ] {
            if wanted {
                wants.push(name);
            }
        }

        let night = theme.night || has(&self.look, "invert");
        let vars = match reader.map_or(0, |reader| reader.dye) {
            1 => cx(&["[--ps-ink:#1c1917] [--ps-text:#44403c] [--ps-dim:#6b645f] [--ps-line:rgb(28_25_23/0.13)] [--ps-wash:rgb(28_25_23/0.05)] [--ps-paper:#fff] [--ps-k:78%]"]),
            2 => css::SEPIA.to_string(),
            3 => css::NIGHT.to_string(),
            _ if night && !theme.night => css::NIGHT.to_string(),
            _ => theme.vars.to_string(),
        };
        let dyed = reader.is_some_and(|reader| reader.dye > 0);
        let inks = match (wants.contains(&"code"), theme.light_code, night || dyed) {
            (false, ..) => "",
            (true, true, false) => ink::PAPER,
            (true, true, true) if reader.is_some_and(|reader| matches!(reader.dye, 1 | 2)) => "[--ik-w:#a21caf] [--ik-n:#1d4ed8] [--ik-t:#0f766e] [--ik-s:#166534] [--ik-d:#b45309] [--ik-c:#6b645f] [--ik-p:#57534e] [--ik-f:#6d28d9] [--ik-k:#0369a1] [--ik-g:#be123c] [--ik-y:#166534] [--ik-x:#b91c1c]",
            _ => ink::NIGHT,
        };
        let own_color = self.accent.is_some() || self.look.color.is_some_and(|color| color != Color::Default);
        let class = self.look.finish(&cx(&["ot-ps-o", &vars, if own_color { "" } else { theme.tint }, inks, self.look.pick(SIZES)]));
        let mut rules = self.numbers(theme);
        let face = reader.map_or(0, |reader| reader.face);
        if face > 0 {
            rules.push_str(if face == 1 { "font-family:var(--ps-sans);" } else { "font-family:var(--ps-serif);" });
        }
        let key = short_hash(&rules);

        let mut body = part("div", if folds { "ot-ps ot-ps-fold" } else { "ot-ps" })
            .when(!theme.name.is_empty(), "data-ps", theme.name)
            .when(!on.is_empty(), "data-ps-on", &on.join(" "))
            .put("data-ps-hr", hr)
            .put("data-ps-a", links)
            .put("data-ps-zoom", reader.filter(|reader| reader.zoom != 0).map(|reader| reader.zoom.to_string()));
        if live {
            body = body.set("aria-busy", "true");
        }
        let time = time.map(|time| {
            let minutes = ((words as f64 / 220.0).ceil() as usize).max(1);
            part("div", "ot-ps-time").add(Kid::Draw(icons::clock().to_string())).say(format!("{minutes} {time}"))
        });
        let body = body.all(time).all(kids);
        let mid = has(&self.look, "center");
        let mut root = part("div", class)
            .put("id", self.look.id.take())
            .put("lang", self.lang.take())
            .put("dir", self.dir.take())
            .set("data-ps-n", key.clone())
            .when(mid, "data-ps-mid", "")
            .when(has(&self.look, "wide"), "data-ps-wide", "")
            .when(paper, "data-ps-paper", "");
        root.main = true;
        if wants.contains(&"progress") {
            root = root.add(part("div", "ot-ps-bar").set("aria-hidden", "true"));
        }
        root = root.all(reader.map(|reader| self.tools(reader)));
        root = match toc {
            Some((at, toc)) => root.add(part("div", "ot-ps-in").set("data-ps-at", at).add(toc).add(body)),
            None => root.add(body),
        };
        if folds {
            let more = self.more.take().unwrap_or_else(|| "Read more".into());
            let less = self.less.take().unwrap_or_else(|| "Show less".into());
            root = root.add(part("label", "ot-ps-more").add(part("input", "").set("type", "checkbox")).add(part("span", "ot-ps-m").say(more)).add(part("span", "ot-ps-l").say(less)));
        }
        let colors = if wants.contains(&"code") { ink::INK } else { "" };
        root.add(part("style", "").say(format!("{}@layer components{{.ot-ps-o[data-ps-n=\"{key}\"]{{{rules}}}}}{colors}", css::sheet(&wants, theme))))
    }
}

#[macro_export]
macro_rules! prose {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_prose!(plain $o $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start prose Prose; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_prose {
    ($m:ident [] $p:ident $a:tt) => { $crate::__prose!(@$m $p $a) };
    ($m:ident [($(wide)? $(center)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(glass)? $(gradient)? $(raised)? $(shadow)? $(glow)? $(dashed)? $(flat)? $(bordered)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(default)? $(ink)?
    ) $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_prose!($m [$($o)*] $p $a) };
    ($m:ident [lang $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_prose!($m [$($o)*] $p $a) };
    ($m:ident [dir $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_prose!($m [$($o)*] $p $a) };
    ($m:ident [(copy) $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_prose!(rich [$($o)*] $p $a) };
    ($m:ident [(controls) $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_prose!(rich [$($o)*] $p $a) };
    (rich [$x:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_prose!(rich [$($o)*] $p $a) };
    ($m:ident [$x:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_prose!(drawn [$($o)*] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __prose {
    (@plain $p:ident [$($a:tt)*]) => {{
        let __tags = $crate::__tags_in!($p.kids.iter());
        div![class: $p.class_for(&__tags), id: $p.look.id.take(), lang: $p.lang.take(), dir: $p.dir.take(), $($a)* ::std::mem::take(&mut $p.kids)]
    }};
    (@drawn $p:ident $a:tt) => { $crate::__prose!(@build $p $a [::core::option::Option::None] []) };
    (@rich $p:ident $a:tt) => {{
        let __copier = copier();
        let __mood = state($crate::kit::prose::Mood::default());
        let __now = __mood.get();
        if let ::core::option::Option::Some(__name) = $p.remember.take() {
            let __read = keep(false);
            effect(__now.reader, move || {
                if __read.get() {
                    return storage::local::set(&__name, &__now.reader.text());
                }
                __read.set(true);
                if let ::core::option::Option::Some(__kept) = storage::local::get(&__name).map(|__text| $crate::kit::prose::Reader::read(&__text)) {
                    if __kept != __mood.get().reader {
                        __mood.set($crate::kit::prose::Mood { reader: __kept, ..__mood.get() });
                    }
                }
            });
        }
        let __shown = $crate::kit::prose::Mood { copied: __now.copied.filter(|_| __copier.copied()), ..__now };
        $crate::__prose!(@build $p $a [::core::option::Option::Some(__shown)] [__copier __mood])
    }};
    (@build $p:ident [$($a:tt)*] [$shown:expr] [$($copier:ident $mood:ident)?]) => {{
        let __tags = $crate::__tags_in!($p.kids.iter());
        let __said = $crate::__words_apart!($p.kids.iter());
        let mut __outline = $crate::kit::prose::Outline::default();
        if $p.named() {
            let __marks = $p.look.has("anchors");
            $crate::__name_heads!($p.kids, __outline, __marks);
        }
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::kit::badge::build(
            $p.draw(&__said, &__tags, __outline, $shown),
            &mut |__tag, __attrs, __kids, __main| {
                let mut __wish: ::std::vec::Vec<(&'static str, ::std::string::String)> = ::std::vec::Vec::new();
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs
                    .into_iter()
                    .filter_map(|(__name, __value)| {
                        if ::core::matches!(__name, "data-ps-copy" | "data-ps-do") {
                            __wish.push((__name, __value));
                            return ::core::option::Option::None;
                        }
                        ::core::option::Option::Some(::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) })
                    })
                    .collect();
                let mut __node = Node::element(__tag, __attrs, __kids);
                $(
                    if let ::core::option::Option::Some((__name, __value)) = __wish.pop() {
                        let __more = button![onclick: move || {
                            let __was = $mood.get();
                            if __name == "data-ps-do" {
                                $mood.set($crate::kit::prose::Mood { reader: __was.reader.press(&__value), ..__was });
                            } else if let ::core::option::Option::Some((__at, __text)) = __value.split_once(':') {
                                $mood.set($crate::kit::prose::Mood { copied: __at.parse().ok(), ..__was });
                                $copier.copy(__text);
                            }
                        }];
                        if let Node::Element { attrs: __more, .. } = __more { __node = $crate::__pk_merge!(__node, __more); }
                    }
                )?
                if __main { __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)); }
                __node
            },
            |__svg| markup(__svg),
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tags_in {
    ($nodes:expr) => {{
        fn __look(__node: &Node, __out: &mut ::std::vec::Vec<&'static str>) {
            match __node {
                Node::Element { tag, children, .. } => {
                    if !__out.contains(tag) {
                        __out.push(*tag);
                    }
                    children.iter().for_each(|__kid| __look(__kid, __out));
                }
                Node::Fragment(children) => children.iter().for_each(|__kid| __look(__kid, __out)),
                Node::Slot(_, __kid) | Node::Part(_, __kid) | Node::Region(_, _, __kid) => __look(__kid, __out),
                Node::Kept(__kid) => __look(__kid, __out),
                _ => {}
            }
        }
        let mut __out = ::std::vec::Vec::new();
        $nodes.for_each(|__node: &Node| __look(__node, &mut __out));
        __out
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __words_apart {
    ($nodes:expr) => {{
        fn __read(__node: &Node, __out: &mut ::std::string::String) {
            match __node {
                Node::Text(__text) => __out.push_str(__text),
                Node::Element { tag: "style" | "svg" | "script", .. } => {}
                Node::Element { children, tag, .. } => {
                    children.iter().for_each(|__kid| __read(__kid, __out));
                    if ::core::matches!(*tag, "p" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "td" | "th" | "br" | "pre" | "dt" | "dd") {
                        __out.push(' ');
                    }
                }
                Node::Fragment(children) => children.iter().for_each(|__kid| __read(__kid, __out)),
                _ => {}
            }
        }
        let mut __out = ::std::string::String::new();
        $nodes.for_each(|__node: &Node| __read(__node, &mut __out));
        __out
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __name_heads {
    ($kids:expr, $outline:ident, $marks:ident) => {{
        fn __walk(__node: &mut Node, __outline: &mut $crate::kit::prose::Outline, __marks: bool) {
            match __node {
                Node::Element { tag, attrs, children } => {
                    if attrs.iter().any(|__attr| __attr.name == "class" && ::core::matches!(&__attr.value, ::otttter::Value::Text(__text) if __text.contains("not-prose"))) {
                        return;
                    }
                    let __level = match *tag {
                        "h1" => 1,
                        "h2" => 2,
                        "h3" => 3,
                        "h4" => 4,
                        "h5" => 5,
                        "h6" => 6,
                        _ => return children.iter_mut().for_each(|__kid| __walk(__kid, __outline, __marks)),
                    };
                    let __said = $crate::__words_apart!(children.iter());
                    let __known = attrs.iter().find(|__attr| __attr.name == "id").and_then(|__attr| match &__attr.value {
                        ::otttter::Value::Text(__text) => ::core::option::Option::Some(__text.clone()),
                        _ => ::core::option::Option::None,
                    });
                    let __id = __outline.name(__level, &__said, __known.as_deref());
                    if __known.is_none() {
                        attrs.push(::otttter::Attr { name: "id", value: ::otttter::Value::Text(__id.clone()) });
                    }
                    if __marks {
                        children.push(a![class: "ot-ps-hash", href: ::std::format!("#{__id}"), "aria-label": "Link to this part", "#"]);
                    }
                }
                Node::Fragment(children) => children.iter_mut().for_each(|__kid| __walk(__kid, __outline, __marks)),
                _ => {}
            }
        }
        $kids.iter_mut().for_each(|__node| __walk(__node, &mut $outline, $marks));
    }};
}
