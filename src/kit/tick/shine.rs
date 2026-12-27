use super::shine_css as css;
use super::{part, Part};
use crate::kit::color::math::{parse, short, Rgba};
use crate::kit::many_css::hue;
use crate::kit::{cx, short_hash};
use crate::{Color, Num, Size, Strs, Variant, Visual};

pub mod cut;
pub mod paint;

use paint::{hexes, preset, readable, Paint, Paper, Stop, LARGE, NEAR};

const PRINT: &str = "bg-gradient-to-r bg-clip-text text-transparent print:text-black";
const USUAL: [&str; 3] = ["from-orange-700 to-amber-700", "from-orange-600 to-amber-600", "dark:from-orange-400 dark:to-amber-300"];
const CLASSIC: [(&str, [&str; 3]); 6] = [
    ("sunset", ["from-orange-700 via-pink-600 to-purple-600", "from-orange-600 via-pink-500 to-purple-600", "dark:from-orange-400 dark:via-pink-400 dark:to-purple-400"]),
    ("ocean", ["from-sky-700 via-blue-600 to-indigo-600", "from-sky-600 via-blue-500 to-indigo-600", "dark:from-sky-400 dark:via-blue-400 dark:to-indigo-400"]),
    ("forest", ["from-lime-700 via-emerald-700 to-teal-700", "from-lime-600 via-emerald-600 to-teal-700", "dark:from-lime-400 dark:via-emerald-400 dark:to-teal-400"]),
    ("candy", ["from-pink-600 via-fuchsia-600 to-violet-600", "from-pink-500 via-fuchsia-500 to-violet-500", "dark:from-pink-400 dark:via-fuchsia-400 dark:to-violet-400"]),
    ("fire", ["from-amber-700 via-orange-700 to-red-600", "from-amber-600 via-orange-600 to-red-600", "dark:from-yellow-300 dark:via-orange-400 dark:to-red-500"]),
    ("aurora", ["from-emerald-700 via-cyan-700 to-violet-600", "from-emerald-600 via-cyan-600 to-violet-500", "dark:from-emerald-300 dark:via-cyan-400 dark:to-violet-400"]),
];

pub type Tint = (&'static str, [&'static str; 3], [Stop; 2]);

const TINTS: [Tint; 23] = [
    ("ink", ["from-stone-950 to-stone-500", "from-stone-950 to-stone-500", "dark:from-white dark:to-stone-400"], [(0.2, 0.01, 60.0), (0.6, 0.012, 60.0)]),
    ("slate", ["from-slate-900 to-slate-500", "from-slate-900 to-slate-500", "dark:from-slate-200 dark:to-slate-400"], [(0.3, 0.04, 262.0), (0.65, 0.045, 257.0)]),
    ("gray", ["from-gray-900 to-gray-500", "from-gray-900 to-gray-500", "dark:from-gray-200 dark:to-gray-400"], [(0.3, 0.03, 260.0), (0.65, 0.025, 264.0)]),
    ("zinc", ["from-zinc-900 to-zinc-500", "from-zinc-900 to-zinc-500", "dark:from-zinc-200 dark:to-zinc-400"], [(0.3, 0.008, 286.0), (0.65, 0.015, 286.0)]),
    ("neutral", ["from-neutral-900 to-neutral-500", "from-neutral-900 to-neutral-500", "dark:from-neutral-200 dark:to-neutral-400"], [(0.3, 0.0, 0.0), (0.65, 0.0, 0.0)]),
    ("stone", ["from-stone-900 to-stone-500", "from-stone-900 to-stone-500", "dark:from-stone-200 dark:to-stone-400"], [(0.3, 0.008, 50.0), (0.65, 0.012, 58.0)]),
    ("red", ["from-red-600 to-rose-600", "from-red-500 to-rose-500", "dark:from-red-400 dark:to-rose-400"], [(0.64, 0.24, 28.0), (0.66, 0.24, 5.0)]),
    ("orange", ["from-orange-700 to-red-600", "from-orange-600 to-red-500", "dark:from-orange-400 dark:to-red-400"], [(0.72, 0.19, 50.0), (0.64, 0.23, 25.0)]),
    ("amber", ["from-amber-700 to-orange-700", "from-amber-600 to-orange-600", "dark:from-amber-400 dark:to-orange-400"], [(0.78, 0.17, 72.0), (0.7, 0.2, 45.0)]),
    ("yellow", ["from-yellow-700 to-amber-700", "from-yellow-700 to-amber-600", "dark:from-yellow-400 dark:to-amber-400"], [(0.86, 0.17, 95.0), (0.77, 0.17, 70.0)]),
    ("lime", ["from-lime-700 to-emerald-700", "from-lime-600 to-emerald-600", "dark:from-lime-400 dark:to-emerald-400"], [(0.82, 0.21, 128.0), (0.7, 0.16, 160.0)]),
    ("green", ["from-green-700 to-teal-700", "from-green-600 to-teal-600", "dark:from-green-400 dark:to-teal-400"], [(0.74, 0.2, 148.0), (0.68, 0.13, 185.0)]),
    ("emerald", ["from-emerald-700 to-cyan-700", "from-emerald-600 to-cyan-600", "dark:from-emerald-400 dark:to-cyan-400"], [(0.72, 0.17, 160.0), (0.7, 0.14, 215.0)]),
    ("teal", ["from-teal-700 to-sky-700", "from-teal-600 to-sky-600", "dark:from-teal-400 dark:to-sky-400"], [(0.72, 0.13, 182.0), (0.68, 0.16, 237.0)]),
    ("cyan", ["from-cyan-700 to-blue-600", "from-cyan-600 to-blue-500", "dark:from-cyan-400 dark:to-blue-400"], [(0.74, 0.14, 212.0), (0.62, 0.2, 260.0)]),
    ("sky", ["from-sky-700 to-indigo-600", "from-sky-600 to-indigo-500", "dark:from-sky-400 dark:to-indigo-400"], [(0.7, 0.16, 235.0), (0.58, 0.23, 277.0)]),
    ("blue", ["from-blue-600 to-violet-600", "from-blue-500 to-violet-500", "dark:from-blue-400 dark:to-violet-400"], [(0.62, 0.21, 260.0), (0.6, 0.25, 293.0)]),
    ("indigo", ["from-indigo-600 to-purple-600", "from-indigo-500 to-purple-500", "dark:from-indigo-400 dark:to-purple-400"], [(0.58, 0.23, 277.0), (0.63, 0.26, 304.0)]),
    ("violet", ["from-violet-600 to-fuchsia-600", "from-violet-500 to-fuchsia-500", "dark:from-violet-400 dark:to-fuchsia-400"], [(0.6, 0.25, 293.0), (0.67, 0.28, 322.0)]),
    ("purple", ["from-purple-600 to-pink-600", "from-purple-500 to-pink-500", "dark:from-purple-400 dark:to-pink-400"], [(0.63, 0.26, 304.0), (0.66, 0.24, 354.0)]),
    ("fuchsia", ["from-fuchsia-600 to-rose-600", "from-fuchsia-500 to-rose-500", "dark:from-fuchsia-400 dark:to-rose-400"], [(0.67, 0.28, 322.0), (0.65, 0.24, 14.0)]),
    ("pink", ["from-pink-600 to-rose-600", "from-pink-500 to-rose-500", "dark:from-pink-400 dark:to-rose-400"], [(0.66, 0.24, 350.0), (0.65, 0.24, 16.0)]),
    ("rose", ["from-rose-600 to-orange-700", "from-rose-500 to-orange-600", "dark:from-rose-400 dark:to-orange-400"], [(0.65, 0.24, 14.0), (0.71, 0.19, 48.0)]),
];
const SIZES: [&str; 5] = [
    "text-sm",
    "text-lg",
    "",
    "text-4xl font-bold tracking-tight sm:text-5xl lg:text-6xl",
    "text-5xl font-extrabold tracking-[-0.04em] sm:text-7xl lg:text-8xl",
];

props! {
    Gradient [
        "sunset", "ocean", "forest", "candy", "fire", "aurora", "sunrise", "dawn", "dusk", "midnight", "galaxy", "neon", "cyber", "electric",
        "acid", "ice", "mint", "lagoon", "tropic", "citrus", "peach", "flamingo", "blush", "lavender", "berry", "grape", "horizon", "lava",
        "autumn", "moss", "graphite", "rainbow", "holo", "gold", "silver", "platinum", "chrome", "steel", "bronze", "copper", "rosegold", "foil",
        "animate", "bold", "vivid", "raw", "radial", "conic", "mesh", "steps", "split", "down", "diagonal", "back", "whole", "flow", "spin",
        "shimmer", "thinking", "loading", "hover", "reveal", "scroll", "pointer", "letters", "words", "wave", "underline", "framed", "grain",
        "pulse", "slow", "fast"
    ] {
        text: String,
        preset: String,
        colors: Strs,
        dark: Strs,
        from: String,
        via: String,
        to: String,
        angle: Num,
        seconds: Num,
        image: String,
        icon: Visual,
        stroke: Num,
    }
}

pub fn tint(color: Color) -> &'static Tint {
    TINTS.iter().find(|(name, ..)| *name == hue(color)).unwrap_or(&TINTS[0])
}

pub fn address(url: &str) -> Option<String> {
    let url = url.trim();
    let scheme = url.split(['/', '?', '#']).next().and_then(|first| first.split_once(':')).map(|(scheme, _)| scheme.to_ascii_lowercase());
    let picture = scheme.as_deref() == Some("data") && url.get(..11).is_some_and(|start| start.eq_ignore_ascii_case("data:image/"));
    if url.is_empty() || !(picture || matches!(scheme.as_deref(), None | Some("http" | "https" | "blob"))) {
        return None;
    }
    Some(url.chars().flat_map(|c| if matches!(c, '"' | '\'' | '(' | ')' | '<' | '>' | '\\' | '{' | '}') || c.is_whitespace() || c.is_control() { format!("%{:02X}", u32::from(c)).chars().collect() } else { vec![c] }).collect())
}

pub fn drawing(svg: &str) -> String {
    let named = if svg.contains("xmlns=") { svg.to_string() } else { svg.replacen("<svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"", 1) };
    let safe: String = named
        .chars()
        .map(|c| match c {
            '"' => "'".to_string(),
            '#' => "%23".into(),
            '%' => "%25".into(),
            '<' => "%3C".into(),
            '>' => "%3E".into(),
            '\n' | '\r' => " ".into(),
            c => c.to_string(),
        })
        .collect();
    format!("url(\"data:image/svg+xml,{safe}\")")
}

fn stops_of(list: &Strs) -> Vec<Stop> {
    list.iter().filter_map(|text| parse(text)).map(Rgba::oklch).collect()
}

struct Sheet {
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
}

impl<N> Gradient<N> {
    fn variant(&self, want: Variant) -> bool {
        self.look.variant == Some(want)
    }

    fn classic(&self) -> bool {
        self.look.words.iter().all(|word| matches!(*word, "animate" | "bold" | "vivid") || CLASSIC.iter().any(|(name, _)| name == word))
            && self.preset.as_deref().map_or(true, |name| CLASSIC.iter().any(|(known, _)| *known == name))
            && self.colors.is_none()
            && self.from.is_none()
            && self.to.is_none()
            && self.via.is_none()
            && self.angle.is_none()
            && self.seconds.is_none()
            && self.image.is_none()
            && self.icon.is_none()
            && !matches!(self.look.variant, Some(Variant::Outline | Variant::Glow | Variant::Raised | Variant::Shadow | Variant::Soft))
    }

    fn named(&self) -> Option<&'static paint::Preset> {
        self.preset.as_deref().and_then(preset).or_else(|| self.look.words.iter().find_map(|word| preset(word)))
    }

    fn large(&self) -> bool {
        self.look.has("vivid") || matches!(self.look.size, Size::Lg | Size::Xl)
    }

    pub fn animated(&self) -> bool {
        self.look.has("animate")
    }

    fn size(&self) -> String {
        cx(&[self.look.pick(SIZES), if self.look.has("bold") { "font-bold" } else { "" }])
    }

    pub fn class(&self) -> String {
        let look = &self.look;
        let tones = match (self.named(), look.color) {
            (Some(preset), _) => CLASSIC.iter().find(|(name, _)| *name == preset.name).map_or(&USUAL, |(_, tones)| tones),
            (None, Some(color)) => &tint(color).1,
            (None, None) => &USUAL,
        };
        look.finish(&cx(&[
            "box-decoration-clone pb-[0.08em]",
            PRINT,
            tones[usize::from(self.large())],
            tones[2],
            &self.size(),
            if self.animated() { "bg-[length:200%_auto] animate-[ot-pan_3s_ease-in-out_infinite_alternate] motion-reduce:animate-none" } else { "" },
        ]))
    }

    pub fn paint(&self) -> Paint {
        let own: Vec<Stop> = match &self.colors {
            Some(colors) => stops_of(colors),
            None => stops_of(&Strs([&self.from, &self.via, &self.to].into_iter().flatten().cloned().collect())),
        };
        let (stops, metal) = if !own.is_empty() {
            (own, false)
        } else if let Some(preset) = self.named() {
            (preset.stops.to_vec(), preset.metal)
        } else {
            (self.look.color.map_or_else(|| vec![(0.71, 0.19, 47.0), (0.8, 0.16, 75.0)], |color| tint(color).2.to_vec()), false)
        };
        let soft = if self.variant(Variant::Soft) { 0.55 } else { 1.0 };
        Paint { stops: stops.into_iter().map(|(l, c, h)| (l, c * soft, h)).collect(), metal, raw: self.look.has("raw"), want: if self.large() { LARGE } else { NEAR } }
    }

    fn night(&self) -> Paint {
        let day = self.paint();
        match self.dark.as_ref().map(stops_of).filter(|stops| !stops.is_empty()) {
            Some(stops) => Paint { stops, ..day },
            None => day,
        }
    }

    fn turn(&self) -> f64 {
        let look = &self.look;
        self.angle.map(Num::get).filter(|angle| angle.is_finite()).unwrap_or_else(|| {
            if look.has("down") || look.has("split") {
                180.0
            } else if look.has("diagonal") {
                125.0
            } else if look.has("back") {
                270.0
            } else {
                self.named().map_or(90.0, |preset| preset.angle)
            }
        })
    }

    fn picture(&self, paint: &Paint, paper: Paper) -> String {
        let look = &self.look;
        let turn = short(self.turn(), 1);
        let hard = |angle: &str, colors: Vec<Rgba>| {
            let each = 100.0 / colors.len().max(1) as f64;
            let bands: Vec<String> = colors.iter().enumerate().map(|(at, color)| format!("{} {}% {}%", color.hex(), short(each * at as f64, 1), short(each * (at + 1) as f64, 1))).collect();
            format!("linear-gradient({angle}deg,{})", bands.join(","))
        };
        if look.has("split") {
            return hard(&turn, paint.fitted(paper, 2));
        }
        if look.has("steps") {
            return hard(&turn, paint.fitted(paper, paint.stops.len().max(4)));
        }
        let mut colors = paint.smooth(paper);
        if look.has("mesh") {
            let at = |far: f64| colors[((colors.len() - 1) as f64 * far).round() as usize].hex();
            return format!(
                "radial-gradient(50% 60% at 50% 50%,{},transparent),radial-gradient(45% 65% at 50% 50%,{},transparent),radial-gradient(55% 55% at 50% 50%,{},transparent),linear-gradient({turn}deg,{},{})",
                at(1.0), at(0.5), at(0.2), at(0.0), at(0.7)
            );
        }
        if look.has("flow") || look.has("conic") || look.has("spin") {
            let around: Vec<Rgba> = colors.iter().rev().skip(1).copied().collect();
            colors.extend(around);
        }
        if look.has("pointer") {
            return format!("radial-gradient(circle at var(--gr-x) 50%,{})", hexes(&colors));
        }
        if look.has("conic") || look.has("spin") {
            return format!("conic-gradient(from calc(var(--gr-w,0deg) + {turn}deg),{})", hexes(&colors));
        }
        if look.has("radial") {
            return format!("radial-gradient(ellipse 75% 130% at 50% 110%,{})", hexes(&colors));
        }
        format!("linear-gradient({turn}deg,{})", hexes(&colors))
    }

    fn cut(&self) -> bool {
        self.look.has("letters") || self.look.has("words") || self.look.has("wave") || self.variant(Variant::Outline)
    }

    fn bits(&self, text: &str) -> Vec<Part<N>> {
        let words = cut::words(text);
        let whole = self.look.has("words");
        let total: usize = if whole { words.len() } else { words.iter().map(|word| cut::pieces(word.trim_end()).len()).sum() };
        let shade = |at: usize| format!("g{}", if total > 1 { at * (SHADES - 1) / (total - 1) } else { 0 });
        let mut at = 0;
        words
            .into_iter()
            .map(|word| {
                let bare = word.trim_end();
                let letters = if whole { vec![bare] } else { cut::pieces(bare) };
                let mut made = part("b", "");
                for letter in letters.into_iter().filter(|letter| !letter.is_empty()) {
                    made = made.add(part("i", shade(at)).say(letter));
                    at += 1;
                }
                part("span", "").add(made).say(&word[bare.len()..])
            })
            .collect()
    }

    fn seconds(&self) -> Option<f64> {
        let look = &self.look;
        self.seconds.map(Num::get).filter(|seconds| seconds.is_finite() && *seconds > 0.0).or_else(|| {
            let usual = if look.has("flow") {
                7.0
            } else if look.has("mesh") {
                12.0
            } else if look.has("spin") {
                8.0
            } else {
                2.6
            };
            if look.has("slow") {
                Some(usual * 2.0)
            } else if look.has("fast") {
                Some(usual / 2.0)
            } else {
                None
            }
        })
    }

    fn bare_thinking(&self) -> bool {
        (self.look.has("thinking") || self.look.has("loading")) && self.look.color.is_none() && self.named().is_none() && self.colors.is_none() && self.from.is_none()
    }

    fn vars(&self) -> String {
        let (day, night) = (self.paint(), self.night());
        let mut out = String::new();
        if self.bare_thinking() {
            out.push_str("--gr:linear-gradient(color-mix(in oklab,currentColor 64%,transparent) 0 0);--gr-z:currentColor;");
        } else if let Some(url) = self.image.as_deref().and_then(address) {
            out.push_str(&format!("--gr:url(\"{url}\");"));
        } else if self.cut() {
            out.push_str("");
        } else {
            out.push_str(&format!("--gr-a:{};--gr-b:{};", self.picture(&day, Paper::Light), self.picture(&night, Paper::Dark)));
        }
        let middle = |paint: &Paint| paint.stops.get(paint.stops.len() / 2).copied().unwrap_or((0.6, 0.0, 0.0));
        let pick = |light: Rgba, dark: Rgba| format!("color-mix(in srgb,{} var(--gr-d),{})", dark.hex(), light.hex());
        if self.passes() && !self.bare_thinking() {
            let (l, c, h) = middle(&day);
            out.push_str(&format!("--gr-z:{};", pick(readable((l + 0.25, c * 0.8, h), Paper::Light, LARGE), Rgba::from_oklch(0.98, 0.02, middle(&night).2))));
        }
        if matches!(self.look.variant, Some(Variant::Raised | Variant::Shadow)) {
            let deep = |(l, c, h): Stop| Rgba::from_oklch((l - 0.3).clamp(0.2, 0.34), c.min(0.12), h);
            out.push_str(&format!("--gr-e:{};", deep(middle(&day)).hex()));
        }
        if let Some(seconds) = self.seconds() {
            out.push_str(&format!("--gr-s:{}s;", short(seconds, 2)));
        }
        if let Some(stroke) = self.stroke.map(Num::get).filter(|stroke| stroke.is_finite() && *stroke > 0.0) {
            out.push_str(&format!("--gr-o:{}px;", short(stroke, 2)));
        }
        if let Some(Visual::Svg(svg)) = &self.icon {
            out.push_str(&format!("--gr-m:{};", drawing(svg)));
        }
        out
    }

    fn passes(&self) -> bool {
        self.look.has("shimmer") || self.look.has("thinking") || self.look.has("loading")
    }

    fn dyed(&self, name: &str) -> String {
        let (day, night) = (self.paint(), self.night());
        let slow = self.seconds().unwrap_or(2.4) / 2.4 * 0.07;
        day.fitted(Paper::Light, SHADES)
            .iter()
            .zip(night.fitted(Paper::Dark, SHADES))
            .enumerate()
            .map(|(at, (light, dark))| {
                let delay = if self.look.has("wave") { format!(";animation-delay:{}s", short(slow * at as f64, 2)) } else { String::new() };
                format!(".{name} .g{at}{{color:color-mix(in srgb,{} var(--gr-d),{}){delay}}}", dark.hex(), light.hex())
            })
            .collect()
    }

    pub fn draw(mut self) -> Vec<Part<N>> {
        if self.classic() {
            let kids = std::mem::take(&mut self.kids);
            let mut main = part("span", self.class()).put("id", self.look.id.take());
            main.main = true;
            main = match self.text.take() {
                Some(text) => main.say(text),
                None => main.all(kids.into_iter().map(super::Kid::Own)),
            };
            let pan = self.animated().then(|| part("style", "").say(css::PAN_CSS));
            return pan.into_iter().chain([main]).collect();
        }
        let vars = self.vars();
        let shades: Vec<String> = self.paint().fitted(Paper::Light, SHADES).iter().chain(&self.night().fitted(Paper::Dark, SHADES)).map(|shade| shade.hex()).collect();
        let name = format!("ot-gr-{}", short_hash(&format!("{vars}{:?}{}", self.look, shades.concat())));
        let mut sheet = Sheet { outside: String::new(), inside: String::new() };
        let look = self.look.clone();
        let text = self.text.take();
        let said = look.has("loading").then_some("status".to_string());
        let theme = if vars.contains("--gr-a") { "[--gr:var(--gr-a)] dark:[--gr:var(--gr-b)]" } else { "" };
        let flag = if vars.contains("var(--gr-d)") || self.cut() { "[--gr-d:0%] dark:[--gr-d:100%]" } else { "" };
        let size = self.size();
        let root = |more: &str| look.finish(&cx(&[&name, more, theme, flag, &size]));
        let deep = match look.variant {
            Some(Variant::Raised) => "ot-gr-deep",
            Some(Variant::Shadow) => "ot-gr-cast",
            _ => "",
        };
        match look.variant {
            Some(Variant::Raised) => sheet.add(css::DEEP),
            Some(Variant::Shadow) => sheet.add(css::CAST),
            _ => {}
        }
        let words = text.clone().filter(|_| self.cut());
        if let Some(words) = words {
            sheet.add(css::PIECES);
            sheet.add(&self.dyed(&name));
            let mut more = vec!["ot-gr-cut", deep];
            if self.variant(Variant::Outline) {
                sheet.add(css::HOLLOW);
                more.push("ot-gr-hollow mix-blend-multiply dark:mix-blend-screen");
            }
            if look.has("wave") {
                sheet.pair(css::WAVE);
                sheet.add("@media(prefers-reduced-motion:reduce){.ot-gr-wave i{animation:none}}");
                more.push("ot-gr-wave");
            }
            let mut main = part("span", root(&cx(&more))).put("id", look.id.clone()).put("role", said);
            main.main = true;
            main = main.add(part("span", "ot-gr-said").say(words.clone())).add(part("span", "").set("aria-hidden", "true").all(self.bits(&words)));
            return self.sheeted(sheet, &name, &vars, main);
        }
        sheet.add(css::BASE);
        let mut worn = vec!["ot-gr", deep];
        if self.image.is_some() {
            sheet.add(css::PICTURE);
            worn.push("ot-gr-pic");
            if self.animated() {
                sheet.pair(css::PAN);
                worn.push("ot-gr-pan");
            }
        } else if look.has("mesh") {
            sheet.add(css::MESH);
            worn.push("ot-gr-mesh");
            if self.animated() || look.has("flow") {
                sheet.pair(css::DRIFT);
                worn.push("ot-gr-drift");
            }
        } else if look.has("flow") {
            sheet.pair(css::FLOW);
            worn.push("ot-gr-flow");
        } else if self.animated() {
            sheet.pair(css::SWAY);
            worn.push("ot-gr-sway");
        }
        if look.has("spin") {
            sheet.pair(css::SPIN);
            worn.push("ot-gr-spin");
        }
        if look.has("grain") {
            sheet.add(css::GRAIN);
            worn.push("ot-gr-grain");
        }
        if self.passes() {
            sheet.pair(css::SHIMMER);
            worn.push("ot-gr-pass");
        }
        if look.has("underline") {
            sheet.add(css::LINE);
            worn.push("ot-gr-line");
        }
        if look.has("hover") || look.has("reveal") || look.has("scroll") {
            sheet.add(css::FILL);
            worn.push("ot-gr-fill");
        }
        if look.has("hover") {
            sheet.add(css::HOVER);
            worn.push("ot-gr-hover");
        }
        if look.has("reveal") {
            sheet.pair(css::REVEAL);
            worn.push("ot-gr-reveal");
        }
        if look.has("scroll") {
            sheet.pair((css::REVEAL.0, css::SCROLL));
            worn.push("ot-gr-scroll");
        }
        if look.has("whole") {
            sheet.add(css::WHOLE);
            worn.push("ot-gr-whole");
        }
        sheet.add(css::STILL);
        let framed = look.has("framed");
        let halo = self.variant(Variant::Glow) || look.has("pulse");
        let aimed = look.has("pointer");
        let icon = self.icon.is_some();
        let kids = std::mem::take(&mut self.kids);
        let fill = |piece: Part<N>| match text.clone() {
            Some(text) => piece.say(text),
            None => piece.all(kids.into_iter().map(super::Kid::Own)),
        };
        if !(framed || halo || aimed || icon) {
            let mut main = fill(part("span", root(&cx(&worn))).put("id", look.id.clone()).put("role", said));
            main.main = true;
            return self.sheeted(sheet, &name, &vars, main);
        }
        let mut core = fill(part("span", cx(&worn)));
        if halo {
            sheet.add(css::HALO);
            let mut class = "ot-gr-halo".to_string();
            if look.has("pulse") {
                sheet.pair(css::PULSE);
                class.push_str(" ot-gr-pulse");
            }
            core = part("span", class).put("data-gr", text).add(core);
        }
        let mut outer = Vec::new();
        if framed {
            sheet.add(css::FRAME);
            outer.push("ot-gr-frame");
        }
        if aimed {
            sheet.pair(css::POINT);
            outer.push("ot-gr-point");
        }
        let mut main = part("span", root(&cx(&outer))).put("id", look.id.clone()).put("role", said);
        main.main = true;
        if let Some(icon) = self.icon.take() {
            sheet.add(css::ICON);
            main = match icon {
                Visual::Svg(_) => main.add(part("span", "ot-gr-icon").set("aria-hidden", "true")),
                Visual::Text(text) => main.add(part("span", "me-[.34em]").set("aria-hidden", "true").say(text)),
            };
        }
        main = main.add(core);
        if aimed {
            main = main.add(part("i", "").set("aria-hidden", "true").all((0..8).map(|_| part::<N>("b", ""))));
        }
        self.sheeted(sheet, &name, &vars, main)
    }

    fn sheeted(&self, sheet: Sheet, name: &str, vars: &str, main: Part<N>) -> Vec<Part<N>> {
        let own = if vars.is_empty() { String::new() } else { format!(".{name}{{{}}}", vars.trim_end_matches(';')) };
        vec![part("style", "").say(format!("{}@layer components{{{}{own}}}", sheet.outside, sheet.inside)), main]
    }
}

const SHADES: usize = 14;

#[doc(hidden)]
#[macro_export]
macro_rules! __shine_text {
    ($p:ident) => {
        if $p.text.is_none() {
            $p.text = $p.kids.iter().map(|__kid| if let Node::Text(__text) = __kid { ::core::option::Option::Some(__text.as_str()) } else { ::core::option::Option::None }).collect::<::core::option::Option<::std::string::String>>().filter(|__text| !__text.is_empty());
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __shine_draw {
    ($parts:expr, [$($a:tt)*]) => {{
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let mut __nodes: ::std::vec::Vec<Node> = $parts.into_iter().map(|__part| $crate::kit::badge::build(
            __part,
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )).collect();
        if __nodes.len() == 1 { __nodes.remove(0) } else { Node::from(__nodes) }
    }};
}

#[macro_export]
macro_rules! gradient {
    (@view $p:ident $a:tt $b:tt $o:tt) => {{
        $crate::__shine_text!($p);
        $crate::__shine_draw!($p.draw(), $a)
    }};
    ($($t:tt)*) => { $crate::__go!(@start gradient Gradient; $($t)*) };
}
