pub mod item;
pub mod rich;
pub mod set;

use self::item::{cut, day, source, Voted};
use self::rich::Deed;
use super::praise_css as css;
use super::{part, sign, Act, Kid, Part};
use crate::kit::display::{muted, panel_round, surface};
use crate::kit::folk::Texts;
use crate::kit::many_css::hue;
use crate::kit::stat::figure::cells;
use crate::kit::text::level_of;
use crate::kit::{cx, fx, short_hash, Avatar, FOCUS_RING};
use crate::{icons, Color, Look, Num, Radius, Size, Strs, Variant, Visual};

const KINDS: [&str; 12] = ["hero", "split", "cover", "bubble", "post", "strip", "letter", "note", "film", "case", "stamp", "compact"];
const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];
const LIGHT: [&str; 5] = ["metal", "paper", "letter", "note", "stamp"];
const STYLES: [&str; 6] = ["marker", "underline", "wavy", "gradient", "box", "bold"];
const STAR: &str = "l2.5 5.2 5.7.8-4.1 4 1 5.7-5.1-2.7-5.1 2.7 1-5.7-4.1-4 5.7-.8z";
const PAD: [&str; 5] = ["p-4", "p-5", "p-6 sm:p-8", "p-8 sm:p-10", "p-10 sm:p-12"];
const WORDS: [&str; 5] = [
    "text-sm leading-6",
    "text-sm leading-6",
    "text-base leading-7 sm:text-lg sm:leading-8",
    "text-lg leading-8 sm:text-xl sm:leading-9",
    "text-xl leading-9 sm:text-2xl sm:leading-10",
];
const SMALL: [&str; 5] = ["text-sm leading-5", "text-sm leading-6", "text-[0.9375rem] leading-6", "text-base leading-7", "text-lg leading-8"];
const TITLES: [&str; 5] = ["text-sm", "text-base", "text-lg", "text-xl", "text-2xl"];
const PILL: &str = "inline-flex items-center rounded-full border border-current/10 bg-current/[0.05] px-2.5 py-1 text-xs font-medium leading-none";
const TAP: &str = "ot-qt-tap relative inline-flex cursor-pointer select-none items-center gap-1.5 rounded-full border border-current/15 px-3 py-1.5 text-[0.8125rem] font-medium leading-none tabular-nums has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 [&_svg]:size-4";
const FILL: &str = "h-auto min-h-full max-h-full w-full object-cover";
const LONG: usize = 44;

props! {
    Testimonial [
        "center", "plain", "hero", "split", "cover", "bubble", "post", "strip", "letter", "note", "film", "case", "stamp", "compact",
        "reverse", "verified", "faceless", "typed", "featured", "like", "lift", "beam", "shine", "loading",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"
    ] {
        text: String,
        name: String,
        role: String,
        src: String,
        stars: Num,
        text_class: String,
        title: String,
        level: Num,
        company: String,
        logo: Visual,
        face: String,
        handle: String,
        date: String,
        source: String,
        href: String,
        link: String,
        mark: Strs,
        mark_style: String,
        quotes: String,
        lines: Num,
        more_text: String,
        less_text: String,
        lang: String,
        translated: String,
        original: String,
        original_lang: String,
        result: Texts,
        before: String,
        after: String,
        change_text: String,
        pros: Strs,
        cons: Strs,
        aspects: Texts,
        tags: Strs,
        product: String,
        product_image: String,
        image: String,
        alt: String,
        images: Strs,
        alts: Strs,
        video: String,
        poster: String,
        length: String,
        audio: String,
        reply: String,
        reply_by: String,
        reply_src: String,
        reply_date: String,
        likes: Num,
        helpful: Num,
        onlike: Voted,
        onhelpful: Voted,
        ribbon: String,
        to: String,
        sign: String,
        name_class: String,
        loading: bool,
        key: String,
        hits: Strs,
        reel: Reel,
        uid: String,
        bare: bool,
        still: bool,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reel {
    pub stage: u8,
    pub hear: bool,
    pub at: f64,
    pub up: bool,
    pub long: f64,
}

impl Reel {
    pub fn step(&self, does: &str, at: f64, long: f64) -> Reel {
        let mut new = self.clone();
        match does {
            "watch" => new.stage = 1,
            "sheet" => new.stage = if self.stage == 1 { 2 } else { 0 },
            "listen" => {
                new.hear = !self.hear;
                new.up = true;
            }
            "time" if self.hear => {
                new.at = at;
                if long.is_finite() && long > 0.0 {
                    new.long = long;
                }
            }
            "end" => {
                new.hear = false;
                new.up = false;
                new.at = 0.0;
            }
            _ => {}
        }
        new
    }
}

fn number(value: Option<Num>) -> Option<f64> {
    value.map(Num::get).filter(|value| value.is_finite())
}

fn clock(seconds: f64) -> String {
    let all = if seconds.is_finite() { seconds.max(0.0) as u64 } else { 0 };
    format!("{}:{:02}", all / 60, all % 60)
}

pub fn score_text(score: f64) -> String {
    if (score * 10.0).round() % 10.0 == 0.0 { format!("{score:.0}") } else { format!("{score:.1}") }
}

pub fn stars<N>(score: f64, class: &str, moves: bool) -> Part<N> {
    let score = score.clamp(0.0, 5.0);
    let row: String = (0..5).map(|at| format!("M{} 1.8{STAR}", 10 + at * 22)).collect();
    let wide = score.floor() * 22.0 + score.fract() * 20.0;
    let pen = "fill=\"currentColor\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linejoin=\"round\"";
    let svg = format!("<svg viewBox=\"0 0 108 20\" class=\"h-full w-auto\" aria-hidden=\"true\"><path {pen} opacity=\".2\" d=\"{row}\"/><svg width=\"{wide:.1}\" height=\"20\"><path {pen} d=\"{row}\"/></svg></svg>");
    let label = format!("{} out of 5 stars", score_text(score));
    part("div", cx(&[if moves { "ot-qt-stars" } else { "" }, "inline-flex shrink-0", class])).set("role", "img").set("aria-label", label).add(Kid::Draw(svg))
}

pub fn numeral<N>(text: &str) -> Part<N> {
    part("span", "ot-qt-num").add(part("span", "sr-only").say(text)).add(cells(text, false))
}

pub fn picture<N>(src: String, alt: String, seed: &str, class: &str) -> Part<N> {
    let drawn = Kid::Draw(crate::kit::card::art::art("mesh", seed, None));
    part("span", cx(&["relative block overflow-hidden", class]))
        .add(part("span", "absolute inset-0 [&>svg]:size-full!").set("aria-hidden", "true").add(drawn))
        .add(part("img", cx(&["relative text-[0px]", FILL])).set("src", src).set("alt", alt).set("loading", "lazy"))
}

pub fn brand<N>(logo: Option<Visual>, company: Option<&str>, class: &str) -> Option<Part<N>> {
    let name = company.unwrap_or_default();
    let word = |text: &str| part("span", "truncate font-semibold tracking-tight").say(text);
    let whole = part("span", cx(&["inline-flex min-w-0 items-center gap-2", class]));
    match logo {
        Some(Visual::Text(src)) if src.starts_with('/') || src.starts_with("http") => Some(whole.add(part("img", "h-[1.6em] w-auto").set("src", src).set("alt", name).set("loading", "lazy"))),
        Some(Visual::Text(text)) => Some(whole.add(word(&text))),
        Some(drawn) => Some(whole.add(sign("inline-flex shrink-0 [&>svg]:size-[1.35em]", drawn)).all((!name.is_empty()).then(|| word(name)))),
        None => (!name.is_empty()).then(|| whole.add(word(name))),
    }
}

struct Plan {
    kind: &'static str,
    skin: Option<&'static str>,
    filled: bool,
    inked: bool,
    lively: bool,
    center: bool,
}

impl<N> Testimonial<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn kind(&self) -> &'static str {
        self.look.words.iter().find_map(|word| KINDS.iter().find(|kind| *kind == word)).copied().unwrap_or("card")
    }

    fn plan(&self) -> Plan {
        let kind = self.kind();
        let skin = SKINS.iter().copied().find(|skin| self.has(skin));
        let filled = matches!(kind, "cover" | "film") || skin.is_none() && !self.has("plain") && !matches!(kind, "hero" | "bubble") && surface(&self.look).1;
        let paper = matches!(kind, "letter" | "note" | "stamp");
        let lively = self.mark.is_some() || self.result.is_some() || self.after.is_some() || self.has("typed") || matches!(kind, "hero" | "case" | "split");
        Plan { kind, skin, filled, inked: filled || skin.is_some() || paper, lively, center: self.has("center") || matches!(kind, "hero" | "stamp") }
    }

    fn who(&self) -> String {
        self.name.clone().or_else(|| self.company.clone()).unwrap_or_else(|| "a customer".into())
    }

    fn key_text(&self) -> String {
        self.key.clone().unwrap_or_else(|| self.who())
    }

    fn size(&self) -> Size {
        match self.look.size {
            Size::Xs => Size::Xs,
            Size::Sm => Size::Sm,
            Size::Md => Size::Md,
            _ => Size::Lg,
        }
    }

    fn quote_classes(&self, plan: &Plan) -> String {
        let size = match plan.kind {
            "hero" => "ot-qt-huge",
            "case" | "split" => "ot-qt-large",
            "letter" => "ot-qt-hand",
            "strip" | "compact" => self.look.pick(["text-xs leading-5", "text-sm leading-5", "text-sm leading-6", "text-base leading-7", "text-lg leading-8"]),
            "post" | "bubble" | "film" => self.look.pick(SMALL),
            _ if self.title.is_some() || self.has("cover") => self.look.pick(SMALL),
            _ => self.look.pick(WORDS),
        };
        let weight = match plan.kind {
            "post" | "bubble" | "letter" | "compact" => "text-pretty",
            "hero" => "text-balance font-medium",
            _ if self.title.is_some() => "text-pretty tracking-[-0.01em]",
            _ => "text-pretty font-medium tracking-[-0.01em]",
        };
        let ink = if plan.inked { "" } else { "text-stone-900 dark:text-stone-100" };
        crate::tw(&cx(&[weight, size, ink]), self.text_class.as_deref())
    }

    fn marked(&self, text: &str) -> Vec<Kid<N>> {
        let style = STYLES.iter().copied().find(|name| self.mark_style.as_deref().map(str::trim) == Some(name)).unwrap_or("marker");
        let typed = self.has("typed");
        let marks = self.mark.as_ref().map(|marks| marks.0.clone()).unwrap_or_default();
        let hits = self.hits.as_ref().map(|hits| hits.0.clone()).unwrap_or_default();
        let found = |piece: &str| cut(piece, &hits, true).into_iter().map(|(piece, hit)| if hit { part("mark", "ot-qt-hit").say(piece).into() } else { Kid::Text(piece) }).collect::<Vec<Kid<N>>>();
        let mark = |piece: String| part("mark", if typed { "ot-qt-mark ot-qt-word" } else { "ot-qt-mark" }).set("data-qt-mark", style).all(found(&piece));
        let mut out: Vec<Kid<N>> = Vec::new();
        for (piece, on) in cut(text, &marks, false) {
            if on {
                out.push(mark(piece).into());
            } else if typed {
                for word in piece.split_inclusive(char::is_whitespace) {
                    let bare = word.trim_end();
                    if !bare.is_empty() {
                        out.push(part("span", "ot-qt-word").say(bare).into());
                    }
                    if bare.len() < word.len() {
                        out.push(Kid::Text(" ".into()));
                    }
                }
            } else {
                out.extend(found(&piece));
            }
        }
        out
    }

    fn quote(&mut self, plan: &Plan) -> Part<N> {
        let text = self.text.take().unwrap_or_default();
        let inline = matches!(self.quotes.as_deref(), Some("inline")) || matches!(plan.kind, "hero" | "strip" | "film") && self.quotes.is_none();
        let around = if inline { "before:content-['\u{201c}'] after:content-['\u{201d}']" } else { "" };
        let mut words = part("p", around).put("lang", self.lang.take()).all(self.marked(&text));
        let quote = part("blockquote", self.quote_classes(plan)).put("cite", self.href.clone());
        if let Some(original) = self.original.take() {
            words = Part { attrs: vec![("class", cx(&["ot-qt-now", around]))], ..words };
            return quote.add(words).add(part("p", cx(&["ot-qt-was", around])).put("lang", self.original_lang.take()).say(original));
        }
        let lines = number(self.lines).map(|lines| lines.clamp(1.0, 40.0).round() as usize);
        let Some(lines) = lines.filter(|_| plan.kind != "strip") else {
            return quote.add(words);
        };
        let (more, less) = (self.more_text.take().unwrap_or_else(|| "Read more".into()), self.less_text.take().unwrap_or_else(|| "Read less".into()));
        let tap = fold_tap("ot-qt-inline", format!("{more}: {}", self.who()), more, less, false);
        let class = quote.attrs.first().map(|(_, class)| class.clone()).unwrap_or_default();
        let quote = Part { attrs: quote.attrs.into_iter().filter(|(name, _)| *name != "class").collect(), ..quote };
        quote.set("class", cx(&["ot-qt-fold", &class])).set("data-qt-lines", lines.to_string()).add(part("div", "ot-qt-clip").add(words)).add(tap)
    }

    fn stars_part(&self, plan: &Plan) -> Option<Part<N>> {
        let score = number(self.stars)?;
        let size = match plan.kind {
            "hero" => "h-6",
            "strip" | "compact" | "post" => "h-3.5",
            _ => self.look.pick(["h-3.5", "h-4", "h-[1.125rem]", "h-5", "h-6"]),
        };
        let paint = if plan.filled && !matches!(plan.kind, "cover" | "film") { "text-current" } else { "text-amber-400" };
        Some(stars(score, &cx(&[size, paint]), plan.lively))
    }

    fn face(&mut self, size: Size) -> Option<Part<N>> {
        let name = self.name.clone().filter(|_| !self.has("faceless"))?;
        let mut look = Look { size, ..Look::default() };
        if self.has("sketch") {
            look.words.push("sketch");
        }
        if self.src.is_none() && self.face.is_none() && self.inks(&self.plan()) != css::MIXES {
            look.class = Some("bg-white! text-stone-900! [&_*]:text-stone-900!".into());
        }
        let mut avatar: Avatar<N> = Avatar { look, name: Some(name), src: self.src.take(), art: self.face.take(), alt: Some(String::new()), ..Avatar::default() };
        let mut view = avatar.view();
        view.main = false;
        Some(view)
    }

    fn sealed(&self) -> Option<Part<N>> {
        self.has("verified").then(|| part("span", "inline-flex shrink-0 text-sky-500 [&_svg]:size-[1.15em]").set("role", "img").set("aria-label", "Verified").set("title", "Verified").add(Kid::Draw(css::SEAL.into())))
    }

    fn person(&mut self, plan: &Plan, end: Vec<Kid<N>>) -> Option<Part<N>> {
        let size = match plan.kind {
            "hero" => Size::Lg,
            "strip" | "compact" => Size::Sm,
            _ => self.size(),
        };
        let quiet = muted(plan.inked);
        let face = if plan.kind == "compact" { None } else { self.face(size) };
        let (role, company, handle) = (self.role.take(), self.company.clone(), self.handle.take());
        let line = match (role, company, plan.kind) {
            (_, _, "post") if handle.is_some() => None,
            (Some(role), Some(company), _) if !role.contains(company.as_str()) => Some(format!("{role}, {company}")),
            (role, company, _) => role.or(company),
        };
        let line = match (line, handle) {
            (Some(line), Some(handle)) => Some(format!("{line} \u{b7} {handle}")),
            (line, handle) => line.or(handle),
        };
        if self.name.is_none() && line.is_none() && end.is_empty() {
            return None;
        }
        let class = match (plan.center, plan.kind) {
            (true, _) if face.is_none() => "mt-auto flex items-center justify-center gap-3",
            (true, _) => "mt-auto flex items-center justify-center gap-3 text-left",
            (_, "post") => "flex items-center gap-3",
            _ => "mt-auto flex items-center gap-3",
        };
        let ink = if plan.inked { "truncate font-semibold" } else { "truncate font-semibold text-stone-900 dark:text-white" };
        let seal = self.sealed();
        let name = self.name.clone().map(|name| {
            let class = crate::tw(ink, self.name_class.as_deref());
            match seal {
                Some(seal) => part("div", "flex min-w-0 items-center gap-1").add(part("span", class).say(name)).add(seal),
                None => part("div", class).say(name),
            }
        });
        let words = part("div", "min-w-0").all(name).all(line.map(|line| part("div", cx(&["truncate text-sm", quiet])).say(line)));
        let end = (!end.is_empty()).then(|| part("div", if plan.center { "ml-2 shrink-0" } else { "ml-auto shrink-0" }).all(end));
        let deep = matches!(plan.kind, "compact" | "split" | "cover" | "film" | "case");
        Some(part(if deep { "div" } else { "figcaption" }, class).all(face).add(words).all(end))
    }

    fn glyph(&self, plan: &Plan) -> Option<Part<N>> {
        let style = self.quotes.as_deref().map(str::trim);
        let usual = matches!(plan.kind, "card") && plan.skin != Some("terminal");
        let color = if plan.inked { "text-current" } else { self.look.tone_or(Color::Primary).text };
        match style {
            Some("none" | "inline") => None,
            None if !usual => None,
            Some("drawn") => Some(part("span", cx(&["ot-qt-pen", color])).set("aria-hidden", "true").add(Kid::Draw(css::PEN.into()))),
            Some("corner") => Some(part("span", "ot-qt-corner").set("aria-hidden", "true").add(Kid::Draw(css::GLYPH.into()))),
            Some("bar") => Some(part("span", "ot-qt-edge").set("aria-hidden", "true")),
            _ => {
                let color = if plan.inked { "text-current opacity-15" } else { color };
                Some(part("span", cx(&["pointer-events-none absolute right-5 top-3 -z-10 select-none font-serif text-8xl leading-none opacity-20", color])).set("aria-hidden", "true").say("\u{201c}"))
            }
        }
    }

    fn origin(&self, icon_only: bool) -> Option<Kid<N>> {
        let (icon, label) = source(self.source.as_deref().filter(|name| !name.trim().is_empty())?);
        let icon = icon.map(|icon| sign("inline-flex items-center font-bold leading-none [&_svg]:size-4", icon));
        Some(match icon {
            Some(icon) if icon_only => part("span", "inline-flex opacity-70").add(icon).add(part("span", "sr-only").say(format!("Posted on {label}"))).into(),
            icon => part("span", "inline-flex items-center gap-1.5").all(icon).say(label).into(),
        })
    }

    fn head(&mut self, plan: &Plan) -> Option<Part<N>> {
        let stars = self.stars_part(plan);
        let ribbon = self.ribbon.take().map(|text| part("span", "ot-qt-ribbon").say(text));
        let origin = self.origin(true).filter(|_| !plan.center && matches!(plan.kind, "note" | "letter" | "compact"));
        if ribbon.is_none() && origin.is_none() {
            return stars;
        }
        Some(part("div", cx(&["flex w-full flex-wrap items-center gap-x-3 gap-y-2", if plan.center { "justify-center" } else { "" }])).all(stars).all(ribbon).all(origin.map(|origin| part("span", "ml-auto").add(origin))))
    }

    fn title_part(&mut self, plan: &Plan) -> Option<Part<N>> {
        let title = self.title.take()?;
        let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level_of(self.level, 3)) - 1];
        let ink = if plan.inked { "" } else { "text-stone-950 dark:text-white" };
        Some(part(tag, cx(&["-mb-3 text-balance font-semibold leading-snug tracking-tight", self.look.pick(TITLES), ink])).say(title))
    }

    fn tongue(&mut self, plan: &Plan) -> Option<Part<N>> {
        let from = self.translated.take()?;
        let line = part("div", cx(&["-mt-3 flex flex-wrap items-center gap-x-2 gap-y-1 text-[0.8125rem]", muted(plan.inked)])).add(sign("inline-flex [&_svg]:size-4", icons::languages())).say(format!("Translated from {from}"));
        if self.original.is_some() {
            let input = part("input", "sr-only").set("type", "checkbox").set("aria-label", format!("Show the original in {from}"));
            let tap = part("label", "ot-qt-tongue relative cursor-pointer rounded-md font-semibold underline decoration-current/30 underline-offset-4 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2").add(input);
            return Some(line.add(tap.add(part("span", "ot-qt-show").say("Show original")).add(part("span", "ot-qt-hide").say("Show translation"))));
        }
        Some(line)
    }

    fn gallery(&mut self) -> Option<Part<N>> {
        let images = self.images.take().filter(|images| !images.is_empty())?;
        let alts = self.alts.take().unwrap_or_default();
        let who = self.who();
        let seed = short_hash(&format!("{}{}", self.key_text(), images.0.join(" ")));
        let still = self.still.is_some();
        let row = images.0.into_iter().enumerate().map(|(at, src)| {
            let alt = alts.get(at).map_or_else(|| format!("Photo {} by {who}", at + 1), Into::into);
            let thumb = picture(src.clone(), if still { alt.clone() } else { String::new() }, &src, "size-16 rounded-xl border border-current/10");
            if still {
                return part("li", "").add(thumb);
            }
            let id = format!("photo-{seed}-{at}");
            let open = part("button", cx(&["ot-qt-thumb block cursor-zoom-in rounded-xl", FOCUS_RING])).set("type", "button").set("popovertarget", id.clone()).set("aria-label", format!("Open {alt}")).add(thumb);
            let shut = part("button", "ot-qt-shut").set("type", "button").set("popovertarget", id.clone()).set("popovertargetaction", "hide").set("aria-label", "Close").add(Kid::from(Visual::from(icons::x())));
            let sheet = part("div", "ot-qt-sheet").set("id", id).set("popover", "auto").set("role", "dialog").set("aria-label", alt.clone()).add(part("img", "").set("src", src).set("alt", alt).set("loading", "lazy")).add(shut);
            part("li", "").add(open).add(sheet)
        });
        Some(part("ul", "flex flex-wrap gap-2").all(row))
    }

    fn watch(&mut self, whole: bool) -> Option<Part<N>> {
        let video = self.video.take()?;
        let reel = self.reel.clone().unwrap_or_default();
        let who = self.who();
        let id = format!("video-{}", self.uid.clone().unwrap_or_else(|| short_hash(&video)));
        let poster = self.poster.take().or_else(|| if whole { self.image.take() } else { None });
        let back = match poster.clone() {
            Some(src) => picture(src, String::new(), &video, "size-full"),
            None => part("span", "block size-full [&>svg]:size-full!").set("aria-hidden", "true").add(Kid::Draw(crate::kit::card::art::art("waves", &who, None))),
        };
        let play = part("span", "ot-qt-play").set("aria-hidden", "true").add(Kid::Draw(css::PLAY.into()));
        let long = self.length.take().map(|long| part("span", "ot-qt-long").say(long));
        let open = part("button", cx(&[if whole { "ot-qt-watch absolute inset-0 rounded-[inherit]" } else { "ot-qt-watch relative aspect-video w-full rounded-xl" }, FOCUS_RING]))
            .set("type", "button")
            .set("popovertarget", id.clone())
            .set("aria-haspopup", "dialog")
            .set("aria-label", format!("Play the video of {who}"))
            .set("data-qt-do", "watch")
            .add(back)
            .add(play)
            .all(long);
        let film = (reel.stage > 0).then(|| part("video", "").set("src", video).put("poster", poster).set("controls", "").set("autoplay", "").set("playsinline", "").set("aria-label", format!("Video of {who}")));
        let shut = part("button", "ot-qt-shut").set("type", "button").set("popovertarget", id.clone()).set("popovertargetaction", "hide").set("aria-label", "Close").add(Kid::from(Visual::from(icons::x())));
        let sheet = part("div", "ot-qt-sheet").set("id", id).set("popover", "auto").set("role", "dialog").set("aria-label", format!("Video of {who}")).set("data-qt-do", "sheet").all(film).add(shut);
        Some(part("div", if whole { "contents" } else { "w-full" }).add(open).add(sheet))
    }

    fn voice(&mut self) -> Option<Part<N>> {
        let audio = self.audio.take()?;
        let reel = self.reel.clone().unwrap_or_default();
        let who = self.who();
        let mut dice = crate::kit::hash(&format!("{who}{audio}"));
        let bars: String = (0..LONG).map(|at| {
            dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let swell = (at as f64 * 0.42).sin().abs() * 9.0 + (at as f64 * 0.17).cos().abs() * 5.0;
            let tall = (3.0 + swell + f64::from(dice >> 24) / 255.0 * 9.0).min(24.0);
            format!("M{} {:.1}v{tall:.1}", at * 5 + 2, 14.0 - tall / 2.0)
        }).collect();
        let wide = (LONG * 5) as f64;
        let done = if reel.long > 0.0 { (reel.at / reel.long).clamp(0.0, 1.0) * wide } else { 0.0 };
        let pen = "fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.600\" stroke-linecap=\"round\"";
        let wave = format!("<svg viewBox=\"0 0 {wide} 28\" aria-hidden=\"true\"><path {pen} opacity=\".28\" d=\"{bars}\"/><svg class=\"ot-qt-heard\" width=\"{done:.1}\" height=\"28\"><path {pen} d=\"{bars}\"/></svg></svg>");
        let time = match (reel.hear || reel.at > 0.0, self.length.take()) {
            (true, _) => clock(reel.at),
            (_, Some(long)) => long,
            _ => "Listen".into(),
        };
        let play = part("button", cx(&["ot-qt-listen", FOCUS_RING])).set("type", "button").set("aria-label", format!("{} the voice note of {who}", if reel.hear { "Pause" } else { "Play" })).set("data-qt-do", "listen").add(Kid::Draw(if reel.hear { css::PAUSE } else { css::PLAY }.into()));
        let sound = reel.up.then(|| part("audio", "").put("id", self.uid.as_ref().map(|uid| format!("voice-{uid}"))).set("src", audio).set("autoplay", "").set("data-qt-do", "sound"));
        Some(part("div", "ot-qt-voice").when(reel.hear, "data-on", "").add(play).add(part("span", "ot-qt-wave").set("aria-hidden", "true").add(Kid::Draw(wave))).add(part("span", "ot-qt-time").say(time)).all(sound))
    }

    fn points(&mut self) -> Option<Part<N>> {
        let (pros, cons) = (self.pros.take().unwrap_or_default(), self.cons.take().unwrap_or_default());
        if pros.is_empty() && cons.is_empty() {
            return None;
        }
        let side = |all: Strs, good: bool| {
            let (icon, said, tone) = if good { (icons::plus(), "Good", "text-emerald-700 dark:text-emerald-400") } else { (icons::minus(), "Not so good", "text-rose-700 dark:text-rose-400") };
            (!all.is_empty()).then(|| part("ul", "grid content-start gap-1.5").set("aria-label", said).all(all.0.into_iter().map(|text| part("li", "flex items-start gap-2").add(sign(&cx(&["mt-0.5 inline-flex shrink-0 [&_svg]:size-4", tone]), icon.clone())).add(part("span", "min-w-0").say(text)))))
        };
        Some(part("div", "ot-qt-points text-sm").all(side(pros, true)).all(side(cons, false)))
    }

    fn scores(&mut self) -> Option<Part<N>> {
        let aspects = self.aspects.take().filter(|all| !all.0.is_empty())?;
        let rows = aspects.0.into_iter().map(|(name, score)| {
            let level = score.trim().parse::<f64>().unwrap_or(0.0).clamp(0.0, 5.0);
            let bar = format!("<svg viewBox=\"0 0 100 1\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"{}\" height=\"1\" fill=\"currentColor\"/></svg>", level * 20.0);
            part("div", "ot-qt-score").add(part("dt", "truncate").say(name)).add(part("dd", "contents").add(part("span", "ot-qt-bar").set("aria-hidden", "true").add(Kid::Draw(bar))).add(part("span", "font-semibold tabular-nums").say(score)))
        });
        Some(part("dl", "ot-qt-scores text-sm").all(rows))
    }

    fn numbers(&mut self) -> Option<Part<N>> {
        let shift = match (self.before.take(), self.after.take()) {
            (before, Some(after)) => {
                let was = before.map(|before| part("s", "ot-qt-before").add(part("span", "sr-only").say("Before ")).say(before));
                let arrow = was.is_some().then(|| sign("ot-qt-arrow", icons::arrow_right()));
                let text = self.change_text.take().map(|text| part("dt", "").say(text));
                Some(part("div", "").all(text).add(part("dd", "ot-qt-shift").all(was).all(arrow).add(numeral(&after))))
            }
            _ => None,
        };
        let all = self.result.take().unwrap_or_default().0;
        if all.is_empty() && shift.is_none() {
            return None;
        }
        let rows = all.into_iter().map(|(number, text)| part("div", "").add(part("dt", "").say(text)).add(part("dd", "").add(numeral(&number))));
        Some(part("dl", "ot-qt-nums").all(rows).all(shift))
    }

    fn bought(&mut self, plan: &Plan) -> Option<Part<N>> {
        let product = self.product.take()?;
        let image = self.product_image.take().map(|src| picture(src, String::new(), &product, "size-10 shrink-0 rounded-lg"));
        let words = part("span", "min-w-0").add(part("span", cx(&["block text-xs", muted(plan.inked)])).say("Bought")).add(part("span", "block truncate text-sm font-medium").say(product));
        Some(part("div", "flex w-fit max-w-full items-center gap-3 rounded-xl border border-current/10 p-1.5 pr-4").all(image).add(words))
    }

    fn vote(&self, name: &'static str, count: Option<f64>) -> Part<N> {
        let who = self.who();
        let key = self.key_text();
        let (icon, label) = if name == "like" { (icons::heart(), format!("Like what {who} said")) } else { (icons::thumbs_up(), format!("What {who} said is helpful")) };
        let show = |count: f64| crate::kit::chart::compact(count, "", "");
        let input = part("input", "sr-only").set("type", "checkbox").set("value", key.clone()).set("aria-label", label).set("data-qt-do", name).on("change", Act::Praise(Deed::Vote(name, key)));
        let words = (name == "helpful").then(|| part("span", "").say("Helpful"));
        part("label", TAP).set("data-qt-vote", name).add(input).add(sign("inline-flex", icon)).all(words).all(count.into_iter().flat_map(|count| [part("span", "ot-qt-less").say(show(count)), part("span", "ot-qt-plus").say(show(count + 1.0))]))
    }

    fn foot(&mut self, plan: &Plan) -> Option<Part<N>> {
        let date = self.date.take().map(|date| {
            let shown = day(&date);
            part("time", "").when(item::age(&date).is_some(), "datetime", &date).say(shown)
        });
        let href = self.href.take();
        let known = self.source.is_some().then(|| source(self.source.as_deref().unwrap_or_default()).1);
        let origin = if matches!(plan.kind, "post" | "note" | "letter" | "compact") && !plan.center { None } else { self.origin(false) };
        let quiet = muted(plan.inked);
        let link = href.map(|href| {
            let text = self.link.take().unwrap_or_else(|| match (known, plan.kind) {
                (_, "case") => "Read the story".into(),
                (Some(known), _) => format!("View on {known}"),
                _ => "Read more".into(),
            });
            let class = cx(&["ot-qt-go inline-flex items-center gap-1 rounded-md font-semibold", if plan.inked { "" } else { self.look.tone_or(Color::Primary).text }, FOCUS_RING]);
            part("a", class).set("href", href).when(plan.kind == "post", "data-whole", "").say(text).add(sign("inline-flex [&_svg]:size-4", icons::arrow_right()))
        });
        let mut votes: Vec<Part<N>> = Vec::new();
        if self.has("like") || self.likes.is_some() {
            votes.push(self.vote("like", number(self.likes)));
        }
        if let Some(count) = number(self.helpful) {
            votes.push(self.vote("helpful", Some(count)));
        }
        let lines: Vec<Kid<N>> = origin.into_iter().chain(date.map(Kid::from)).collect();
        if lines.is_empty() && votes.is_empty() && link.is_none() {
            return None;
        }
        let mut said = part("span", cx(&["inline-flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1", quiet]));
        for (at, line) in lines.into_iter().enumerate() {
            if at > 0 {
                said = said.add(part("span", "opacity-60").set("aria-hidden", "true").say("\u{b7}"));
            }
            said = said.add(line);
        }
        let votes = (!votes.is_empty()).then(|| part("span", "inline-flex flex-wrap gap-2").all(votes));
        let class = cx(&["flex w-full flex-wrap items-center gap-x-4 gap-y-3 text-[0.8125rem]", if plan.center { "justify-center" } else { "" }]);
        let ends = votes.is_some() || link.is_some();
        Some(part("div", class).all((!said.kids.is_empty()).then_some(said)).all(ends.then(|| part("span", if plan.center { "inline-flex flex-wrap items-center gap-4" } else { "ml-auto inline-flex flex-wrap items-center gap-4 first:ml-0" }).all(votes).all(link))))
    }

    fn answer(&mut self, plan: &Plan) -> Option<Part<N>> {
        let reply = self.reply.take()?;
        let by = self.reply_by.take().unwrap_or_else(|| "the team".into());
        let mut avatar: Avatar<N> = Avatar { look: Look { size: Size::Xs, ..Look::default() }, name: Some(by.clone()), src: self.reply_src.take(), alt: Some(String::new()), ..Avatar::default() };
        let mut face = avatar.view();
        face.main = false;
        let date = self.reply_date.take().map(|date| part("span", cx(&["ml-auto shrink-0 text-xs", muted(plan.inked)])).say(day(&date)));
        let head = part("p", "flex items-center gap-2 text-[0.8125rem] font-semibold").add(face).add(part("span", "min-w-0 truncate").say(format!("Reply from {by}"))).all(date);
        Some(part("div", "ot-qt-reply").add(head).add(part("p", "text-sm leading-6").say(reply)))
    }

    fn tag_row(&mut self) -> Option<Part<N>> {
        let tags = self.tags.take().filter(|tags| !tags.is_empty())?;
        Some(part("ul", "flex flex-wrap gap-1.5").all(tags.0.into_iter().map(|tag| part("li", PILL).say(tag))))
    }

    fn bones(&self, plan: &Plan) -> Vec<Part<N>> {
        let bone = |class: &str| part("span", cx(&["ot-qt-bone block", class]));
        let person = part("div", if plan.center { "mt-auto flex items-center justify-center gap-3" } else { "mt-auto flex items-center gap-3" }).add(bone("size-10 rounded-full!")).add(part("div", "grid gap-2").add(bone("h-3.5 w-28")).add(bone("h-3 w-40 max-w-full")));
        let words = part("div", cx(&["grid gap-3", if plan.center { "w-full justify-items-center" } else { "" }])).add(bone("h-4 w-full")).add(bone("h-4 w-11/12")).add(bone("h-4 w-3/5"));
        vec![bone("h-4 w-24"), words, person, part("span", "sr-only").say("Loading a quote")]
    }

    fn frame(&self, plan: &Plan, styled: bool) -> String {
        let look = &self.look;
        let bubble = plan.kind == "bubble";
        let bare = self.has("plain") || bubble || plan.kind == "hero" && look.variant.is_none() && plan.skin.is_none();
        let paper = matches!(plan.kind, "note" | "letter" | "stamp");
        let radius = look.radius_or(match plan.kind {
            "strip" | "compact" => Radius::Lg,
            "note" => Radius::None,
            _ => Radius::Xl,
        });
        let pad = match plan.kind {
            "strip" => "py-3 pl-3 pr-5",
            "compact" => "p-4",
            "post" => look.pick(["p-3", "p-4", "p-5", "p-6", "p-7"]),
            "split" | "film" | "cover" => "",
            "case" => "ot-qt-pads",
            _ => look.pick(PAD),
        };
        let paint = if bare || paper || plan.skin.is_some() || matches!(plan.kind, "cover" | "film") { String::new() } else { surface(look).0 };
        let gap = match plan.kind {
            "strip" | "split" => "gap-0",
            "post" | "compact" | "bubble" => "gap-4",
            _ if look.size == Size::Xs || look.size == Size::Sm => "gap-4",
            _ => "gap-6",
        };
        cx(&[
            "relative isolate flex h-full w-full min-w-0 flex-col break-words",
            gap,
            if styled { "ot-qt" } else { "overflow-hidden" },
            if bare { "" } else { panel_round(radius) },
            &paint,
            if bare { "" } else { pad },
            if plan.center { "items-center text-center" } else { "" },
            if styled { self.inks(plan) } else { "" },
        ])
    }

    fn inks(&self, plan: &Plan) -> &'static str {
        if LIGHT.iter().any(|word| self.has(word)) {
            css::DAY
        } else if self.has("terminal") || matches!(plan.kind, "cover" | "film") {
            css::NIGHT
        } else if plan.filled {
            css::SAME
        } else {
            css::MIXES
        }
    }

    pub fn draw(mut self) -> Part<N> {
        let mut plan = self.plan();
        let waits = self.loading.unwrap_or_else(|| self.has("loading"));
        if waits && !matches!(plan.kind, "card" | "note" | "letter" | "stamp") {
            plan = Plan { kind: "card", filled: false, inked: plan.skin.is_some(), ..plan };
        }
        let id = self.look.id.take();
        let layers = self.layers();
        let mut inner = if waits { self.bones(&plan) } else { self.inner(&plan) };
        let styled = !layers.is_empty() || plan.kind != "card" || plan.skin.is_some() || waits || self.has("featured") || self.has("lift") || inner.iter().any(css::uses);
        let class = self.look.finish(&self.frame(&plan, styled));
        let color = self.look.color.unwrap_or(if plan.kind == "note" { Color::Amber } else { Color::Primary });
        let glyph = if waits { None } else { self.glyph(&plan) };
        inner.splice(0..0, layers.into_iter().chain(glyph));
        let seen = plan.lively && self.still.is_none();
        let mut root = part("figure", class)
            .put("id", id)
            .when(waits, "aria-busy", "true")
            .when(styled, "data-qt", plan.kind)
            .when(styled, "data-qt-hue", if plan.filled { "same" } else { hue(color) })
            .put("data-cd-skin", plan.skin.map(Into::into))
            .when(seen, "data-qt-see", "")
            .when(self.has("featured"), "data-qt-star", "")
            .when(self.has("lift"), "data-qt-lift", "")
            .when(self.has("reverse"), "data-qt-back", "")
            .all(inner);
        root.main = true;
        if styled && self.bare != Some(true) {
            let sheet = css::sheet(&root, &[color], &self.borrowed());
            root = root.add(part("style", "").say(sheet));
        }
        root
    }

    fn borrowed(&self) -> Vec<&'static str> {
        [("beam", "beam"), ("shine", "glint")].into_iter().filter(|(word, _)| self.has(word)).map(|(_, name)| name).collect()
    }

    fn layers(&self) -> Vec<Part<N>> {
        self.borrowed().into_iter().filter_map(fx::layer).map(|class| part("span", class).set("aria-hidden", "true")).collect()
    }

    fn inner(&mut self, plan: &Plan) -> Vec<Part<N>> {
        let logo = self.logo.take();
        let company = self.company.clone();
        let shown = company.clone().filter(|_| logo.is_some() || plan.kind == "case");
        let mut kids: Vec<Kid<N>> = std::mem::take(&mut self.kids).into_iter().map(Kid::Own).collect();
        let tongue = self.tongue(plan);
        let mut out: Vec<Part<N>> = Vec::new();
        match plan.kind {
            "strip" => {
                let stars = self.stars_part(plan);
                let quote = self.quote(plan);
                let face = self.face(Size::Sm);
                let words = part("div", "ot-qt-who").all(self.name.take().map(|name| part("span", "font-semibold").say(name))).all(self.role.take().or(company).map(|role| part("span", muted(plan.inked)).say(role)));
                out.push(part("div", "ot-qt-line").all(face).add(quote).add(words).all(stars).all(kids));
            }
            "compact" => {
                let face = self.face(self.size());
                let head = self.head(plan);
                let quote = self.quote(plan);
                let person = self.person(plan, kids);
                let foot = self.foot(plan);
                out.push(part("div", "flex min-w-0 items-start gap-3").all(face).add(part("div", "grid min-w-0 flex-1 gap-2").all(head).add(quote).all(person).all(foot)));
            }
            "post" => {
                kids.extend(self.origin(true));
                out.extend(self.person(plan, kids));
                out.extend(self.stars_part(plan));
                out.push(self.quote(plan));
                out.extend(tongue);
                out.extend(self.post_picture());
                out.extend(self.extras(plan));
                out.extend(self.foot(plan));
            }
            "bubble" => {
                let look = surface(&self.look);
                let lined = matches!(self.look.variant, Some(Variant::Outline | Variant::Ghost | Variant::Dashed | Variant::Glass));
                let class = cx(&["ot-qt-bubble grid gap-3 rounded-3xl", if self.look.variant.is_none() { "" } else { &look.0 }, self.look.pick(["px-3 py-2.5", "px-4 py-3", "px-5 py-4", "px-6 py-5", "px-7 py-6"])]);
                let mut bubble = part("div", class).when(self.look.variant.is_none(), "data-plain", "").when(!lined, "data-tail", "").all(self.head(plan)).add(self.quote(plan)).all(tongue);
                bubble = bubble.all(self.extras(plan));
                out.push(bubble);
                out.extend(self.person(plan, kids));
                out.extend(self.foot(plan));
            }
            "split" | "cover" | "film" => {
                let place = part("div", if plan.kind == "split" { "ot-qt-side" } else { "ot-qt-behind" });
                let place = match self.watch(true) {
                    Some(watch) => place.add(watch),
                    None => place.add(self.side_picture()),
                };
                let mut body = part("div", "ot-qt-body").all(brand(logo, shown.as_deref(), "text-lg")).all(self.head(plan)).all(self.title_part(plan)).add(self.quote(plan)).all(tongue);
                body = body.all(self.extras(plan)).all(self.person(plan, kids)).all(self.foot(plan));
                if plan.kind == "split" {
                    out.push(part("div", "ot-qt-split").add(place).add(body));
                } else {
                    out.extend([place, body]);
                }
            }
            "case" => {
                let top = brand(logo, shown.as_deref(), "text-lg");
                let numbers = self.numbers();
                let mut main = part("div", "ot-qt-tale").all(top).all(self.head(plan)).all(self.title_part(plan)).add(self.quote(plan)).all(tongue);
                main = main.all(self.extras(plan)).all(self.person(plan, kids)).all(self.foot(plan));
                out.push(part("div", "ot-qt-case").add(main).all(numbers));
            }
            _ => {
                out.extend(brand(logo, shown.as_deref(), if plan.kind == "hero" { "text-xl opacity-80" } else { "text-base" }));
                out.extend(self.head(plan));
                if let Some(to) = self.to.take() {
                    out.push(part("p", "ot-qt-hand -mb-3").say(to));
                }
                out.extend(self.title_part(plan));
                out.push(self.quote(plan));
                out.extend(tongue);
                if let Some(sign) = self.sign.take() {
                    out.push(part("p", "ot-qt-sign").set("aria-hidden", "true").say(sign));
                }
                out.extend(self.extras(plan));
                let ends = if self.name.is_some() { std::mem::take(&mut kids) } else { Vec::new() };
                out.extend(self.person(plan, ends));
                if !kids.is_empty() {
                    out.push(part("div", "contents").all(kids));
                }
                out.extend(self.foot(plan));
            }
        }
        out.extend(self.answer(plan));
        out
    }

    fn extras(&mut self, plan: &Plan) -> Vec<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        out.extend(self.watch(false));
        out.extend(self.voice());
        out.extend(self.numbers());
        out.extend(self.scores());
        out.extend(self.points());
        out.extend(self.gallery());
        out.extend(self.bought(plan));
        out.extend(self.tag_row());
        out
    }

    fn post_picture(&mut self) -> Option<Part<N>> {
        let src = self.image.take()?;
        let alt = self.alt.take().unwrap_or_default();
        Some(picture(src.clone(), alt, &src, "aspect-[16/9] w-full rounded-xl border border-current/10"))
    }

    fn side_picture(&mut self) -> Part<N> {
        let who = self.who();
        match (self.image.take(), self.face.clone()) {
            (Some(src), _) => {
                let alt = self.alt.take().unwrap_or_default();
                picture(src, alt, &who, "size-full")
            }
            (None, Some(face)) => part("span", "ot-qt-drawn").set("aria-hidden", "true").add(Kid::Draw(crate::kit::face::art::art(&face, &who))),
            _ => part("span", "ot-qt-drawn").set("aria-hidden", "true").add(Kid::Draw(crate::kit::card::art::art("mesh", &who, self.look.color.map(hue)))),
        }
    }
}

pub fn fold_tap<N>(class: &str, label: String, more: String, less: String, open: bool) -> Part<N> {
    let input = part("input", "sr-only").set("type", "checkbox").set("aria-label", label).when(open, "checked", "");
    part("label", cx(&["ot-qt-more", class])).add(input).add(part("span", "ot-qt-open").say(more)).add(part("span", "ot-qt-shutter").say(less))
}

#[macro_export]
macro_rules! testimonial {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_praise!($o $p $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start testimonial Testimonial; text: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start testimonial Testimonial; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_praise {
    ([] $p:ident $a:tt) => {{
        let __reel: ::core::option::Option<(State<$crate::kit::praise::Reel>, ::std::string::String)> = ::core::option::Option::None;
        $crate::__praise!($p $a __reel)
    }};
    ([$($o:tt)+] $p:ident $a:tt) => {{
        let __held: State<$crate::kit::praise::Reel> = state(::core::default::Default::default());
        $p.reel = ::core::option::Option::Some(__held.get());
        let __uid = uid();
        let __reel = ::core::option::Option::Some((__held, ::std::format!("voice-{__uid}")));
        $p.uid = ::core::option::Option::Some(__uid);
        $crate::__praise!($p $a __reel)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __praise {
    ($p:ident $a:tt $reel:ident) => {{
        let (mut __own, _) = $crate::__card!(@own $a);
        let (__liked, __helped) = ($p.onlike.take(), $p.onhelpful.take());
        $crate::kit::badge::build(
            $p.draw(),
            &mut |__tag, __attrs, __kids, __main| {
                let __does = __attrs.iter().find(|(__name, _)| *__name == "data-qt-do").map(|(_, __does)| __does.clone());
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().filter(|(__name, _)| *__name != "data-qt-do").map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                if let ::core::option::Option::Some(__does) = __does {
                    let __tell = match __does.as_str() { "like" => __liked.clone(), "helpful" => __helped.clone(), _ => ::core::option::Option::None };
                    if let ::core::option::Option::Some(__tell) = __tell {
                        __attrs.push(::otttter::Attr { name: "change", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| __tell(__event.value, __event.checked))) });
                    }
                    if let ::core::option::Option::Some((__reel, __voice)) = &$reel {
                        let __hears: &[(&'static str, &'static str)] = match __does.as_str() {
                            "watch" => &[("click", "watch")],
                            "sheet" => &[("toggle", "sheet")],
                            "listen" => &[("click", "listen")],
                            "sound" => &[("timeupdate", "time"), ("ended", "end")],
                            _ => &[],
                        };
                        for (__name, __step) in __hears {
                            let (__reel, __voice) = (*__reel, ::core::clone::Clone::clone(__voice));
                            __attrs.push(::otttter::Attr { name: __name, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| {
                                let __now = __reel.get();
                                if __now.up && *__step == "listen" {
                                    if __now.hear { media::pause(&__voice) } else { media::play(&__voice) }
                                }
                                __reel.set(__now.step(__step, __event.current_time, __event.duration));
                            })) });
                        }
                    }
                }
                let mut __node = Node::element(__tag, __attrs, __kids);
                if __main { __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)); }
                __node
            },
            |__svg| markup(__svg),
        )
    }};
}
