pub mod item;

use super::stat::figure::cells;
use super::{part, quote_css as css, Kid, Part, Ticked};
use crate::kit::folk::Texts;
use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::when::tongue;
use crate::kit::{cx, short_hash, BORDER};
use crate::{icons, Color, Num, Radius, Size, Strs, Variant, Visual};
use item::{exact, glyphs, pick, rtl, told, verses, words, Replies, Reply, Saying, Sayings};

const QUOTE_SIZES: [&str; 5] = [
    "text-sm leading-6",
    "text-base leading-7",
    "text-lg leading-8 sm:text-xl sm:leading-9",
    "text-xl leading-9 sm:text-2xl sm:leading-10",
    "text-2xl leading-10 sm:text-4xl sm:leading-[1.25]",
];
const MARK_SIZES: [&str; 5] = ["h-6 text-5xl", "h-7 text-6xl", "h-9 text-7xl", "h-10 text-8xl", "h-12 text-9xl"];
const KINDS: [&str; 13] = ["pull", "hero", "callout", "epigraph", "verse", "book", "post", "letter", "remark", "definition", "stat", "scripture", "legal"];
const SKINS: [&str; 7] = ["paper", "tape", "sticky", "chalk", "film", "neon", "aurora"];
const BARS: [&str; 8] = ["solid", "gradient", "dashed", "dotted", "double", "beam", "brush", "glow"];
const MARKS: [&str; 8] = ["big", "giant", "hung", "pair", "drawn", "corner", "badge", "none"];
const STYLES: [&str; 8] = ["marker", "underline", "wavy", "circle", "box", "gradient", "serif", "bold"];
const ENTERS: [&str; 7] = ["words", "light", "lines", "rise", "blur", "wipe", "focus"];
const FONTS: [&str; 4] = ["serif", "sans", "mono", "hand"];
const BUCKETS: usize = 40;

props! {
    Quote [
        "center", "card", "plain", "pull", "left", "right", "hero", "callout", "epigraph", "verse", "book", "post", "letter", "remark", "definition", "stat", "scripture", "legal",
        "paper", "tape", "sticky", "chalk", "film", "neon", "aurora", "live", "tilt", "dropcap", "numbered", "exact", "switch", "auto", "like", "save", "copy", "share", "speak", "closed", "full"
    ] {
        by: String,
        role: String,
        avatar: String,
        cite: String,
        text_class: String,
        by_class: String,
        mark_class: String,
        text: String,
        title: String,
        topic: String,
        source: String,
        href: String,
        date: String,
        place: String,
        page: String,
        chapter: String,
        spoken: String,
        sort: String,
        number: String,
        first: Num,
        logo: Visual,
        icon: Visual,
        tags: Strs,
        lang: String,
        translation: String,
        translation_lang: String,
        marks: String,
        bar: String,
        font: String,
        mark: Strs,
        mark_style: String,
        enter: String,
        signature: String,
        sign_path: String,
        image: String,
        photo: String,
        cover: String,
        alt: String,
        fold: Num,
        likes: Num,
        every: Num,
        label: String,
        dialogue: Texts,
        interview: Texts,
        thread: Replies,
        items: Sayings,
        onlike: Ticked,
        onsave: Ticked,
        done: String,
    }
}

fn known(all: &[&'static str], name: Option<&str>) -> Option<&'static str> {
    let name = name?.trim();
    all.iter().find(|known| **known == name).copied()
}

impl<N> Quote<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn color(&self) -> Color {
        match self.look.color {
            Some(Color::Default) | None => Color::Primary,
            Some(color) => color,
        }
    }

    fn card(&self) -> bool {
        self.has("card") || matches!(self.look.variant, Some(Variant::Outline | Variant::Shadow | Variant::Glass | Variant::Raised | Variant::Solid))
    }

    pub fn root_class(&self) -> String {
        let look = &self.look;
        let center = look.has("center");
        let tone = self.color().tone();
        let frame = if look.has("plain") {
            String::new()
        } else if self.card() {
            cx(&[
                "border bg-white p-6 shadow-[0_30px_60px_-40px_rgba(28,25,23,0.45)] sm:p-9 dark:bg-stone-900 dark:shadow-none",
                BORDER,
                look.radius_or(Radius::Xl).class(),
            ])
        } else if look.variant == Some(Variant::Soft) {
            if center {
                cx(&["p-6 sm:p-8", tone.fill_soft, look.radius_or(Radius::Xl).class()])
            } else {
                cx(&["rounded-r-2xl border-l-4 p-6 sm:p-8", tone.line, tone.fill_soft])
            }
        } else if center {
            String::new()
        } else {
            cx(&["border-l-4 pl-5 sm:pl-7", tone.line])
        };
        look.finish(&cx(&["relative w-full min-w-0 max-w-2xl", &frame, if center { "mx-auto text-center" } else { "" }]))
    }

    pub fn mark_classes(&self) -> String {
        crate::tw(&cx(&["block select-none font-serif leading-none", self.look.pick(MARK_SIZES), self.color().tone().text]), self.mark_class.as_deref())
    }

    pub fn text_classes(&self) -> String {
        crate::tw(&cx(&["text-pretty font-medium tracking-[-0.01em] text-stone-900 dark:text-stone-100", self.look.pick(QUOTE_SIZES)]), self.text_class.as_deref())
    }

    pub fn by_classes(&self) -> String {
        crate::tw(&cx(&["mt-5 flex items-center gap-3 sm:mt-6", if self.look.has("center") { "justify-center text-left" } else { "" }]), self.by_class.as_deref())
    }

    pub fn face_class(&self) -> String {
        let color = Color::from_text(self.by.as_deref().unwrap_or(""));
        cx(&["flex size-11 shrink-0 items-center justify-center rounded-full text-sm font-bold text-white", color.tone().fill])
    }

    pub fn initials(&self) -> String {
        crate::kit::initials(self.by.as_deref().unwrap_or(""))
    }

    fn kind(&self) -> &'static str {
        KINDS.into_iter().find(|kind| self.has(kind)).unwrap_or("block")
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn surface(&self, kind: &str) -> Option<&'static str> {
        if self.has("plain") {
            return None;
        }
        match self.look.variant {
            Some(Variant::Soft) => Some("soft"),
            Some(Variant::Solid) => Some("solid"),
            Some(Variant::Glass) => Some("glass"),
            Some(Variant::Outline) => Some("outline"),
            Some(Variant::Dashed) => Some("dashed"),
            Some(Variant::Shadow | Variant::Raised) => Some("card"),
            _ if self.has("card") => Some("card"),
            _ => match kind {
                "callout" => Some("soft"),
                "post" | "letter" => Some("card"),
                "remark" => Some("outline"),
                _ => None,
            },
        }
    }

    fn fronted(&self, kind: &str) -> bool {
        self.avatar.is_some() || matches!(kind, "block" | "hero" | "callout" | "post")
    }

    fn spread(&self) -> bool {
        self.dialogue.is_some() || self.interview.is_some() || self.thread.is_some()
    }

    pub fn votes(&mut self) -> (Option<Ticked>, Option<Ticked>) {
        let (liked, saved) = (self.onlike.take(), self.onsave.take());
        self.look.words.extend(liked.as_ref().map(|_| "like"));
        self.look.words.extend(saved.as_ref().map(|_| "save"));
        (liked, saved)
    }

    fn shown_date(&self) -> Option<(String, Option<String>)> {
        let text = self.date.clone()?;
        Some(match Date::parse(&text) {
            Some(date) => {
                let words = tongue(self.lang.as_deref());
                let pattern = match words.order {
                    "mdy" => "mmmm d, yyyy",
                    "ymd" => "yyyy-mm-dd",
                    _ => "d mmmm yyyy",
                };
                (words.write(date, pattern), Some(date.to_string()))
            }
            None => (text, None),
        })
    }

    pub fn shared(&self) -> (String, String) {
        let place = self.source.as_deref().or(self.title.as_deref()).unwrap_or("");
        let text = told(self.text.as_deref().unwrap_or(""), self.by.as_deref().unwrap_or(""), place);
        (text, self.href.clone().unwrap_or_default())
    }
}

pub fn host(link: &str) -> &str {
    let rest = link.split_once("://").map_or(link, |(_, rest)| rest);
    let name = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    name.strip_prefix("www.").unwrap_or(name)
}

fn sign<N>(class: &str, visual: impl Into<Visual>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::from(visual.into()))
}

fn drawn<N>(svg: &str) -> Kid<N> {
    Kid::Draw(svg.into())
}

fn face<N>(by: &str, avatar: Option<String>) -> Part<N> {
    let letters = crate::kit::initials(by);
    part("span", "ot-bq-face")
        .set("aria-hidden", "true")
        .set("data-bq-hue", hue(Color::from_text(by)))
        .add(if letters.is_empty() { Kid::from(Visual::from(icons::user())) } else { Kid::Text(letters) })
        .all(avatar.map(|src| part("img", "").set("src", src).set("alt", "").set("loading", "lazy")))
}

impl<N: From<String>> Quote<N> {
    fn pieces(&self, text: &str, at: &mut usize, total: usize, split: bool) -> Vec<Kid<N>> {
        let style = known(&STYLES, self.mark_style.as_deref()).unwrap_or("marker");
        let finds = self.mark.as_ref().map(|mark| mark.0.clone()).unwrap_or_default();
        let mut step = || {
            let bucket = if total > BUCKETS { *at * BUCKETS / total } else { *at };
            *at += 1;
            bucket.to_string()
        };
        let mut out: Vec<Kid<N>> = Vec::new();
        for (piece, on) in pick(text, &finds) {
            match (on, split) {
                (true, true) => out.push(part("mark", "ot-bq-mark ot-bq-w").set("data-bq-style", style).set("data-bq-i", step()).say(piece).into()),
                (true, false) => out.push(part("mark", "ot-bq-mark").set("data-bq-style", style).say(piece).into()),
                (false, false) => out.push(Kid::Text(piece)),
                (false, true) => {
                    if piece.starts_with(char::is_whitespace) && !out.is_empty() {
                        out.push(Kid::Text(" ".into()));
                    }
                    for (word, gap) in words(&piece) {
                        let long = word.chars().count() > 24;
                        out.push(part("span", if long { "ot-bq-w ot-bq-long" } else { "ot-bq-w" }).set("data-bq-i", step()).say(word).into());
                        if gap {
                            out.push(Kid::Text(" ".into()));
                        }
                    }
                }
            }
        }
        out
    }

    fn lines(&self, text: &str, split: bool) -> Vec<Kid<N>> {
        let mut at = 0;
        if split {
            let total = words(text).len();
            return vec![part("span", "ot-bq-read").say(text).into(), part("span", "ot-bq-seen").set("aria-hidden", "true").all(self.pieces(text, &mut at, total, true)).into()];
        }
        self.pieces(text, &mut at, 0, false)
    }

    fn row(&self, line: &str, class: &str, at: usize) -> Part<N> {
        part("span", class).set("data-bq-i", at.min(BUCKETS).to_string()).all(self.lines(line, false))
    }

    fn paragraph(&self) -> Part<N> {
        let (open, close) = glyphs(self.lang.as_deref());
        let marks = known(&MARKS, self.marks.as_deref());
        let base = part("p", "ot-bq-p");
        match marks {
            Some(name @ ("hung" | "pair")) => base.set("data-bq-marks", name).set("data-bq-open", open).set("data-bq-close", close),
            _ => base,
        }
    }

    fn told(&mut self, kind: &str) -> Vec<Part<N>> {
        let Some(text) = self.text.take() else {
            let kids = std::mem::take(&mut self.kids);
            return if kids.is_empty() { Vec::new() } else { vec![Part { tag: "div", ..self.paragraph().all(kids.into_iter().map(Kid::Own)) }] };
        };
        let enter = known(&ENTERS, self.enter.as_deref());
        let first = self.first.map_or(1, |first| first.get() as i64);
        let number = |at: usize| match &self.chapter {
            Some(chapter) if kind == "scripture" => format!("{chapter}:{}", first + at as i64),
            Some(chapter) => format!("{chapter}.{}", first + at as i64),
            None => (first + at as i64).to_string(),
        };
        let parts: Vec<Part<N>> = match kind {
            "verse" => {
                let mut at = 0;
                let stanzas = verses(&text);
                stanzas
                    .iter()
                    .map(|stanza| {
                        self.paragraph().all(stanza.iter().map(|line| {
                            at += 1;
                            self.row(line, "ot-bq-line", at - 1)
                        }))
                    })
                    .collect()
            }
            "remark" => vec![part("p", "ot-bq-p").all(verses(&text).join(&"").iter().enumerate().map(|(at, line)| self.row(line, "ot-bq-line", at)))],
            "scripture" => vec![self.paragraph().all(verses(&text).concat().iter().enumerate().flat_map(|(at, line)| {
                let mut row: Vec<Kid<N>> = vec![part("sup", "ot-bq-no").say(number(at)).into(), Kid::Text("\u{a0}".into())];
                row.extend(self.lines(line, false));
                row.push(Kid::Text(" ".into()));
                row
            }))],
            "legal" => verses(&text).concat().iter().enumerate().map(|(at, line)| part("p", "ot-bq-p ot-bq-clause").add(part("span", "ot-bq-no").say(number(at))).add(part("span", "").all(self.lines(line, false)))).collect(),
            "definition" => {
                let all = verses(&text).concat();
                match all.as_slice() {
                    [] => Vec::new(),
                    [one] => vec![part("p", "ot-bq-p").all(self.lines(one, false))],
                    many => vec![part("ol", "ot-bq-means").all(many.iter().map(|line| part("li", "").all(self.lines(line, false))))],
                }
            }
            _ if matches!(enter, Some("words" | "light")) => vec![self.paragraph().all(self.lines(&text, true))],
            _ => {
                let many = verses(&text);
                if many.len() < 2 {
                    vec![self.paragraph().all(self.lines(&text, false))]
                } else {
                    many.iter().map(|lines| self.paragraph().all(self.lines(&lines.join(" "), false))).collect()
                }
            }
        };
        self.text = Some(text);
        parts
    }

    fn words(&mut self, kind: &'static str) -> Part<N> {
        let sized = matches!(kind, "block" | "callout" | "scripture" | "book");
        let base = cx(&["ot-bq-say", if sized { self.look.pick(QUOTE_SIZES) } else { "" }]);
        let class = crate::tw(&base, self.text_class.as_deref());
        let lines = self.told(kind);
        let fold = self.fold.map(|fold| fold.get().round().clamp(1.0, 40.0));
        let drop = self.has("dropcap");
        let quote = part("blockquote", if fold.is_some() { "ot-bq-clip" } else { class.as_str() })
            .put("cite", self.cite.take())
            .put("lang", self.lang.clone())
            .when(drop, "data-bq-drop", "")
            .all(lines);
        match fold {
            None => quote,
            Some(fold) => part("div", cx(&["ot-bq-fold", &class])).set("data-bq-fold", fold.to_string()).add(quote).add(
                part("label", "ot-bq-more")
                    .add(part("input", "sr-only").set("type", "checkbox"))
                    .add(part("span", "ot-bq-open").say("Read more"))
                    .add(part("span", "ot-bq-shut").say("Show less")),
            ),
        }
    }

    fn mark_sign(&self, kind: &str, boxed: bool) -> Option<Part<N>> {
        let usual = match kind {
            _ if self.spread() => "none",
            "block" | "callout" if self.skin().is_none() => "big",
            "hero" => "giant",
            _ => "none",
        };
        let asked = known(&MARKS, self.marks.as_deref());
        let name = if self.has("plain") && asked.is_none() { "none" } else { asked.unwrap_or(usual) };
        let (open, _) = glyphs(self.lang.as_deref());
        let class = |own: &str| crate::tw(own, self.mark_class.as_deref());
        match name {
            "big" if kind == "callout" && asked.is_none() => Some(sign(&class("ot-bq-ico"), self.icon.clone().unwrap_or_else(|| icons::quote().into()))),
            "big" | "giant" => {
                let set = match open.trim() {
                    "\u{ab}" | "\u{bb}" => Some("mid"),
                    "\u{201e}" => Some("low"),
                    "\u{300c}" => Some("full"),
                    _ => None,
                };
                Some(part("span", class(if name == "big" { "ot-bq-big" } else { "ot-bq-giant" })).set("aria-hidden", "true").put("data-bq-set", set.map(Into::into)).say(open.trim()))
            }
            "drawn" => Some(part("span", class("ot-bq-pen")).set("aria-hidden", "true").add(drawn(css::PEN))),
            "corner" => Some(part("span", class("ot-bq-nook")).set("aria-hidden", "true")),
            "badge" if boxed => Some(part("span", class("ot-bq-badge")).set("aria-hidden", "true").add(self.icon.clone().map_or_else(|| Kid::from(Visual::from(icons::quote())), Kid::from))),
            "badge" => Some(sign(&class("ot-bq-ico"), self.icon.clone().unwrap_or_else(|| icons::quote().into()))),
            _ => None,
        }
    }

    fn link(&mut self) -> Option<Part<N>> {
        let href = self.href.take()?;
        let text = self.source.take().unwrap_or_else(|| host(&href).to_string());
        let href = if self.has("exact") { exact(&href, self.text.as_deref().unwrap_or("")) } else { href };
        Some(part("a", "ot-bq-link").set("href", href).add(part("span", "").say(text)).add(sign("", icons::arrow_up_right())))
    }

    fn caption(&mut self, kind: &str) -> Option<Part<N>> {
        let by = self.by.take();
        let mut facts: Vec<Kid<N>> = Vec::new();
        let title = if kind == "book" { self.title.take() } else { None };
        let shown = self.shown_date();
        if title.is_some() {
            facts.extend(by.clone().map(Kid::Text));
        }
        facts.extend(self.role.take().map(Kid::Text));
        facts.extend(self.link().map(Kid::from));
        facts.extend(self.source.take().map(|source| part("cite", "ot-bq-from").say(source).into()));
        facts.extend(self.page.take().map(|page| Kid::Text(if page.trim().chars().all(|letter| letter.is_ascii_digit() || letter == '-' || letter == '\u{2013}') { format!("p. {}", page.trim()) } else { page })));
        if kind != "letter" {
            facts.extend(self.place.take().map(Kid::Text));
            if let Some((text, stamp)) = shown {
                facts.push(part("time", "").put("datetime", stamp).say(text).into());
            }
        }
        let hand = self.signature.take();
        let path = self.sign_path.take();
        let logo = self.logo.take().map(|logo| sign("ot-bq-logo", logo));
        if by.is_none() && title.is_none() && facts.is_empty() && hand.is_none() && path.is_none() && logo.is_none() {
            return None;
        }
        let front = by.as_deref().filter(|_| self.fronted(kind) && title.is_none()).map(|by| face(by, self.avatar.take()));
        let mut who: Vec<Part<N>> = Vec::new();
        if let Some(path) = path {
            let svg = format!("<svg viewBox=\"0 0 200 60\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"{}\"/></svg>", path.chars().filter(|letter| letter.is_ascii_alphanumeric() || " .,-".contains(*letter)).collect::<String>());
            who.push(part("span", "ot-bq-sign ot-bq-ink").set("aria-hidden", "true").add(Kid::Draw(svg)));
        }
        if let Some(hand) = hand {
            who.push(part("span", "ot-bq-sign").when(by.is_some(), "aria-hidden", "true").say(hand));
        }
        match (title, by) {
            (Some(title), _) => who.push(part("cite", "ot-bq-name ot-bq-title").say(title)),
            (None, Some(by)) => who.push(part("cite", "ot-bq-name").say(by)),
            _ => {}
        }
        if !facts.is_empty() {
            let mut row = part("span", "ot-bq-facts");
            for (at, fact) in facts.into_iter().enumerate() {
                if at > 0 {
                    row = row.add(part("i", "").set("aria-hidden", "true").say("\u{b7}"));
                }
                row = row.add(match fact {
                    Kid::Text(text) => part("span", "").say(text).into(),
                    other => other,
                });
            }
            who.push(row);
        }
        Some(part("figcaption", crate::tw("ot-bq-by", self.by_class.as_deref())).all(front).add(part("div", "ot-bq-who").all(who)).all(logo))
    }

    fn vote(&mut self, name: &'static str, icon: icons::Icon, count: Option<i64>) -> Part<N> {
        let base = part("label", "ot-bq-do ot-bq-vote").set("data-bq-vote", name);
        let title = if name == "like" { "Like" } else { "Save" };
        let shown: Vec<Part<N>> = match count {
            Some(count) => vec![part("span", "ot-bq-less").say(crate::kit::grouped(count as f64)), part("span", "ot-bq-plus").say(crate::kit::grouped((count + 1) as f64))],
            None => vec![part("span", "ot-bq-less").say(title), part("span", "ot-bq-plus").say(if name == "like" { "Liked" } else { "Saved" })],
        };
        base.add(part("input", "sr-only").set("type", "checkbox").set("aria-label", title).set("data-bq-do", name)).add(sign("", icon)).add(part("span", "").set("aria-hidden", "true").all(shown))
    }

    fn foot(&mut self) -> Option<Part<N>> {
        let mut row: Vec<Part<N>> = Vec::new();
        if let Some(tags) = self.tags.take().filter(|tags| !tags.is_empty()) {
            row.push(part("ul", "ot-bq-tags").set("role", "list").all(tags.iter().map(|tag| part("li", "").say(tag.clone()))));
        }
        let mut acts: Vec<Part<N>> = Vec::new();
        let likes = self.likes.map(|likes| likes.get() as i64);
        if self.has("like") || likes.is_some() {
            acts.push(self.vote("like", icons::heart(), likes));
        }
        if self.has("save") {
            acts.push(self.vote("save", icons::bookmark(), None));
        }
        let done = self.done.take().unwrap_or_default();
        let press = |name: &'static str, icon: icons::Icon, text: &str| part("button", "ot-bq-do").set("type", "button").set("data-bq-do", name).add(sign("", icon)).add(part("span", "").say(text));
        if self.has("copy") {
            acts.push(if done == "copied" { press("copy", icons::check(), "Copied") } else { press("copy", icons::copy(), "Copy") });
        }
        if self.has("share") {
            acts.push(press("share", icons::share(), "Share"));
        }
        if self.has("speak") {
            acts.push(if done == "speaking" { press("speak", icons::square(), "Stop") } else { press("speak", icons::volume_2(), "Listen") });
        }
        if ["copy", "share", "speak"].into_iter().any(|word| self.has(word)) {
            let said = match done.as_str() {
                "copied" => "Copied to the clipboard",
                "refused" => "Your browser did not allow it",
                "mute" => "This browser cannot read aloud",
                _ => "",
            };
            let seen = matches!(done.as_str(), "refused" | "mute");
            acts.push(part("span", if seen { "ot-bq-said" } else { "sr-only" }).set("role", "status").say(said));
        }
        if !acts.is_empty() {
            row.push(part("div", "ot-bq-acts").all(acts));
        }
        (!row.is_empty()).then(|| part("div", "ot-bq-foot").all(row))
    }

    fn people(&mut self, all: Texts, asks: bool) -> Part<N> {
        part("dl", if asks { "ot-bq-asks" } else { "ot-bq-talk" }).all(all.0.into_iter().enumerate().map(|(at, (who, line))| {
            let head = if asks {
                part("dt", "").all(self.lines(&who, false))
            } else {
                part("dt", "").set("data-bq-hue", hue(Color::from_text(&who))).say(who)
            };
            part("div", "").set("data-bq-i", at.min(BUCKETS).to_string()).add(head).add(part("dd", "").all(self.lines(&line, false)))
        }))
    }

    fn posts(&self, all: &[Reply]) -> Vec<Part<N>> {
        let mut out = Vec::new();
        let mut at = 0;
        while at < all.len() {
            let one = &all[at];
            let under = all[at + 1..].iter().take_while(|next| next.depth > one.depth).count();
            let head = part("summary", "")
                .add(face(&one.by, None))
                .add(part("b", "").say(one.by.clone()))
                .all((!one.date.is_empty()).then(|| part("time", "").say(one.date.clone())))
                .add(sign("ot-bq-turn", icons::chevron_down()));
            let words = part("blockquote", "").all(verses(&one.text).iter().map(|lines| part("p", "").all(self.lines(&lines.join(" "), false))));
            out.push(part("details", "ot-bq-msg").when(!self.has("closed") || one.depth == 0, "open", "").set("data-bq-deep", (one.depth % 6).to_string()).add(head).add(part("div", "").add(words).all(self.posts(&all[at + 1..=at + under]))));
            at += under + 1;
        }
        out
    }

    fn other(&mut self) -> Vec<Part<N>> {
        let Some(text) = self.translation.take() else { return Vec::new() };
        let tongue = self.translation_lang.take();
        let (first, second) = (rtl(self.lang.as_deref()), rtl(tongue.as_deref()));
        let words = part("p", "ot-bq-was").when(first != second, "dir", if second { "rtl" } else { "ltr" }).put("lang", tongue).say(text);
        if !self.has("switch") {
            return vec![words];
        }
        let label = part("label", "ot-bq-swap")
            .add(part("input", "sr-only").set("type", "checkbox"))
            .add(sign("", icons::languages()))
            .add(part("span", "ot-bq-less").say("Show translation"))
            .add(part("span", "ot-bq-plus").say("Show original"));
        vec![words, label]
    }

    fn figure(&mut self, kind: &'static str, boxed: bool) -> Part<N> {
        let mut out: Vec<Part<N>> = Vec::new();
        let mark = self.mark_sign(kind, boxed);
        let over = matches!(kind, "block" | "callout" | "hero") || mark.is_some();
        out.extend(self.topic.take().map(|topic| part("p", "ot-bq-topic").say(topic)));
        if over {
            out.extend(mark);
        }
        let shown = self.shown_date();
        match kind {
            "letter" => {
                let place = self.place.take();
                if place.is_some() || shown.is_some() {
                    let day = shown.map(|(text, stamp)| part("time", "").put("datetime", stamp).say(text));
                    out.push(part("p", "ot-bq-where").all(place.map(|place| part("span", "").say(place))).all(day));
                }
                out.extend(self.title.take().map(|title| part("p", "ot-bq-dear").say(title)));
            }
            "definition" => {
                let mut head = part("p", "ot-bq-term").all(self.title.take().map(|title| part("dfn", "").say(title)));
                head = head.all(self.spoken.take().map(|spoken| part("span", "").say(spoken))).all(self.sort.take().map(|sort| part("i", "").say(sort)));
                out.push(head);
            }
            "stat" => {
                if let Some(number) = self.number.take() {
                    out.push(part("p", "ot-bq-count").add(cells(&number, true)).add(part("span", "sr-only").say(number)));
                }
            }
            "remark" => {
                let name = self.source.take();
                out.push(part("p", "ot-bq-file").add(sign("", icons::code())).add(part("span", "").say(name.unwrap_or_else(|| "note".into()))));
            }
            "book" => {}
            _ => out.extend(self.title.take().map(|title| part("p", "ot-bq-head").say(title))),
        }
        let switched = self.translation.is_some() && self.has("switch");
        let (talk, asks, thread) = (self.dialogue.take(), self.interview.take(), self.thread.take());
        let mut body: Vec<Part<N>> = Vec::new();
        if let Some(all) = talk {
            body.push(self.people(all, false));
        } else if let Some(all) = asks {
            body.push(self.people(all, true));
        } else if let Some(all) = thread {
            body.push(part("div", "ot-bq-thread").all(self.posts(&all.0)));
        } else {
            body.push(self.words(kind));
        }
        let mut other = self.other();
        let swap = if switched { other.pop() } else { None };
        body.extend(other);
        let caption = self.caption(kind);
        let foot = self.foot();
        let first = kind == "post";
        let mut fig = part("figure", "ot-bq-fig");
        let (before, after) = if first { (caption, None) } else { (None, caption) };
        fig = fig.all(before).all(out).all(body).all(swap);
        if first {
            return fig.all(foot);
        }
        match (foot, after) {
            (Some(foot), Some(after)) => fig.add(Part { kids: after.kids.into_iter().chain([Kid::Part(foot)]).collect(), ..after }),
            (foot, after) => fig.all(foot).all(after),
        }
    }

    fn cover_art(&mut self) -> Option<Part<N>> {
        let title = self.title.clone().unwrap_or_default();
        Some(match self.cover.take() {
            Some(src) => part("span", "ot-bq-cover").add(part("img", "").set("src", src).set("alt", self.alt.take().unwrap_or_default()).set("loading", "lazy")),
            None => part("span", "ot-bq-cover").set("aria-hidden", "true").add(part("b", "").say(title)).all(self.by.clone().map(|by| part("small", "").say(by))),
        })
    }

    fn reel(&mut self, all: Sayings, kind: &'static str) -> Vec<Part<N>> {
        let count = all.0.len();
        let auto = self.has("auto") && count > 1;
        let label = self.label.take().unwrap_or_else(|| "Quotes".into());
        let name = format!("bq-{}", short_hash(&all.0.iter().map(|one| one.text.as_str()).collect::<String>()));
        let look = self.look.clone();
        let (font, marks, mark, style) = (self.font.clone(), self.marks.clone(), self.mark.clone(), self.mark_style.clone());
        let slides = all.0.into_iter().map(|one: Saying| {
            let full = |text: String| (!text.is_empty()).then_some(text);
            let mut inner: Quote<N> = Quote { look: look.clone(), text: Some(one.text), by: full(one.by), role: full(one.role), avatar: full(one.avatar), font: font.clone(), marks: marks.clone(), mark: mark.clone(), mark_style: style.clone(), ..Quote::default() };
            inner.look.words.retain(|word| !["like", "save", "copy", "share", "speak"].contains(word));
            inner.figure(kind, false)
        });
        let row = part("div", "ot-bq-reel").set("role", "group").set("aria-label", label.clone()).set("tabindex", "0").all(slides);
        if !auto {
            return vec![row];
        }
        let every = self.every.map_or(6.0, |every| every.get().clamp(2.0, 60.0));
        let dot = |at: usize| {
            let title = if at == 0 { "Play".to_string() } else { format!("Quote {at}") };
            part("label", "").add(part("input", "sr-only").set("type", "radio").set("name", name.clone()).set("aria-label", title).when(at == 0, "checked", "")).add(if at == 0 { sign("", icons::play()) } else { part("i", "") })
        };
        let dots = part("div", "ot-bq-dots").set("role", "group").set("aria-label", format!("{label}: choose one")).all((0..=count).map(dot));
        vec![part("div", "ot-bq-turner").set("data-bq-many", format!("{count}x{every}")).add(row).add(dots)]
    }

    pub fn draw(mut self) -> Part<N> {
        let kind = self.kind();
        let skin = self.skin();
        let surface = self.surface(kind);
        let pictured = self.image.is_some();
        let boxed = surface.is_some() || skin.is_some() || pictured;
        let night = matches!(skin, Some("chalk" | "film" | "neon")) || pictured || skin.is_none() && surface == Some("solid");
        let mixes = match skin {
            Some("paper" | "tape" | "sticky") => css::DAY,
            _ if night => css::NIGHT,
            _ => css::MIXES,
        };
        let color = self.color();
        let center = self.has("center") || kind == "hero" && !self.has("left");
        let plain = self.has("plain") || boxed || center || kind != "block" || self.spread() || self.items.is_some();
        let bar = known(&BARS, self.bar.as_deref()).or_else(|| (!plain && self.bar.is_none()).then_some("solid"));
        let enter = known(&ENTERS, self.enter.as_deref());
        let moves = enter.is_some() || self.mark.is_some() || self.marks.as_deref() == Some("drawn") || self.sign_path.is_some() || self.signature.is_some() || kind == "stat" || bar.is_some();
        let mut layers: Vec<Part<N>> = Vec::new();
        if let Some(src) = self.image.take() {
            let alt = self.alt.take().unwrap_or_default();
            layers.push(part("span", "ot-bq-back").add(part("img", "").set("src", src).set("alt", alt).set("loading", "lazy")));
        }
        if skin == Some("aurora") {
            layers.push(part("span", "ot-bq-sky").set("aria-hidden", "true").all((0..3).map(|_| part("i", ""))));
        }
        if let Some(bar) = bar {
            layers.push(part("span", "ot-bq-bar").set("aria-hidden", "true").set("data-bq-bar", bar).all((bar == "beam").then(|| part("i", ""))));
        }
        let font = known(&FONTS, self.font.as_deref());
        let look = self.look.clone();
        let radius = if boxed && !matches!(skin, Some("sticky" | "tape" | "film")) { look.radius_or(Radius::Xl).class() } else { "" };
        let mut root = part("div", look.finish(&cx(&["ot-bq", mixes, radius])))
            .put("id", look.id.clone())
            .when(rtl(self.lang.as_deref()), "dir", "rtl")
            .set("data-bq", kind)
            .set("data-bq-hue", hue(color))
            .set("data-bq-size", Size::name(look.size))
            .put("data-bq-box", if skin.is_some() || pictured { Some(String::new()) } else { surface.map(Into::into) })
            .put("data-bq-skin", skin.map(Into::into))
            .put("data-bq-font", font.map(Into::into))
            .put("data-bq-enter", enter.map(Into::into))
            .when(moves, "data-bq-see", "")
            .when(center, "data-bq-center", "")
            .when(bar.is_some(), "data-bq-barred", "")
            .when(self.has("tilt"), "data-bq-tilt", "")
            .when(self.has("live"), "data-bq-live", "")
            .when(self.has("left"), "data-bq-left", "")
            .when(self.has("full"), "data-bq-full", "")
            .when(self.has("numbered"), "data-bq-numbered", "")
            .when(self.has("switch") && self.translation.is_some(), "data-bq-switch", "")
            .when(look.variant == Some(Variant::Gradient), "data-bq-shine", "");
        root.main = true;
        let content = match self.items.take().filter(|items| !items.0.is_empty()) {
            Some(items) => self.reel(items, kind),
            None => {
                let side = self.photo.take().map(|src| part("span", "ot-bq-photo").add(part("img", "").set("src", src).set("alt", self.alt.take().unwrap_or_default()).set("loading", "lazy")));
                let side = if kind == "book" { self.cover_art() } else { side };
                let figure = self.figure(kind, boxed);
                match side {
                    Some(side) => vec![part("div", "ot-bq-duo").add(side).add(figure)],
                    None => vec![figure],
                }
            }
        };
        let root = root.all(layers).all(content);
        let style = css::sheet(&root);
        root.add(part("style", "").say(style))
    }
}

#[macro_export]
macro_rules! quote {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_quote!($o $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start quote Quote; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_quote {
    ([] $p:ident $a:tt) => { $crate::__quote!(@plain $p $a) };
    ([by $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_quote!([$($o)*] $p $a) };
    ([role $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_quote!([$($o)*] $p $a) };
    ([avatar $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_quote!([$($o)*] $p $a) };
    ([cite $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_quote!([$($o)*] $p $a) };
    ([text_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_quote!([$($o)*] $p $a) };
    ([by_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_quote!([$($o)*] $p $a) };
    ([mark_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_quote!([$($o)*] $p $a) };
    ([($(center)? $(card)? $(plain)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(gradient)? $(glow)? $(glass)? $(raised)? $(dashed)? $(shadow)? $(flat)? $(bordered)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_quote!([$($o)*] $p $a) };
    ([$($o:tt)+] $p:ident $a:tt) => { $crate::__quote!(@wake [$($o)+] $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __quote {
    (@plain $p:ident [$($a:tt)*]) => {{
        let __mark: ::core::option::Option<Node> =
            (!$p.look.has("plain")).then(|| span![class: $p.mark_classes(), aria-hidden: "true", "\u{201C}"]);
        let __face: ::core::option::Option<Node> = match ($p.avatar.take(), $p.by.is_some()) {
            (::core::option::Option::Some(__src), _) => ::core::option::Option::Some(span![
                class: $crate::kit::cx(&[&$p.face_class(), "relative overflow-hidden ring-2 ring-white dark:ring-stone-800"]),
                aria-hidden: "true",
                $p.initials(),
                img![class: "absolute inset-0 h-auto max-h-full min-h-full w-full object-cover", src: __src, alt: "", loading: "lazy"],
            ]),
            (::core::option::Option::None, true) => ::core::option::Option::Some(span![class: $p.face_class(), aria-hidden: "true", $p.initials()]),
            _ => ::core::option::Option::None,
        };
        let __caption: ::core::option::Option<Node> = $p.by.take().map(|__by| figcaption![
            class: $p.by_classes(),
            __face,
            div![
                class: "min-w-0",
                cite![class: "block font-semibold not-italic text-stone-900 dark:text-white", __by],
                $p.role.take().map(|__r| div![class: "text-sm text-stone-500 dark:text-stone-400", __r]),
            ],
        ]);
        figure![
            class: $p.root_class(), id: $p.look.id.take(), $($a)*
            __mark,
            blockquote![class: $p.text_classes(), "cite": $p.cite.take(), p![::std::mem::take(&mut $p.kids)]],
            __caption,
        ]
    }};
    (@wake [] $p:ident $a:tt) => {{
        let __note: ::core::option::Option<State<::std::string::String>> = ::core::option::Option::None;
        $crate::__quote!(@drawn $p $a __note)
    }};
    (@wake [(copy) $($o:tt)*] $p:ident $a:tt) => { $crate::__quote!(@rich $p $a) };
    (@wake [(share) $($o:tt)*] $p:ident $a:tt) => { $crate::__quote!(@rich $p $a) };
    (@wake [(speak) $($o:tt)*] $p:ident $a:tt) => { $crate::__quote!(@rich $p $a) };
    (@wake [$light:tt $($o:tt)*] $p:ident $a:tt) => { $crate::__quote!(@wake [$($o)*] $p $a) };
    (@rich $p:ident $a:tt) => {{
        let __note: ::core::option::Option<State<::std::string::String>> = ::core::option::Option::Some(state(::std::string::String::new()));
        $p.done = __note.map(|__note| __note.get());
        $crate::__quote!(@drawn $p $a __note)
    }};
    (@drawn $p:ident $a:tt $note:ident) => {{
        if $p.text.is_none() && !$p.kids.is_empty() && $p.kids.iter().all(|__kid| ::core::matches!(__kid, Node::Text(_))) {
            $p.text = ::core::option::Option::Some($p.kids.drain(..).filter_map(|__kid| if let Node::Text(__text) = __kid { ::core::option::Option::Some(__text.to_string()) } else { ::core::option::Option::None }).collect());
        }
        let (mut __own, _) = $crate::__card!(@own $a);
        let (__liked, __saved) = $p.votes();
        let __sent = $p.shared();
        let __tongue = $p.lang.clone().unwrap_or_default();
        $crate::kit::badge::build(
            $p.draw(),
            &mut |__tag, __attrs, __kids, __main| {
                let __does = __attrs.iter().find(|(__name, _)| *__name == "data-bq-do").map(|(_, __does)| __does.clone());
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().filter(|(__name, _)| *__name != "data-bq-do").map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __vote = match __does.as_deref() { ::core::option::Option::Some("like") => __liked.clone(), ::core::option::Option::Some("save") => __saved.clone(), _ => ::core::option::Option::None };
                if let ::core::option::Option::Some(__tell) = __vote {
                    __attrs.push(::otttter::Attr { name: "change", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__event: ::otttter::Event| __tell(__event.checked))) });
                }
                if let (::core::option::Option::Some(__does), ::core::option::Option::Some(__note)) = (__does.filter(|__does| ["copy", "share", "speak"].contains(&__does.as_str())), $note) {
                    let (__words, __link, __tongue) = (__sent.0.clone(), __sent.1.clone(), __tongue.clone());
                    __attrs.push(::otttter::Attr { name: "click", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| $crate::__quote_act!(__note, __does, __words, __link, __tongue))) });
                }
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __quote_act {
    ($note:ident, $does:ident, $words:ident, $link:ident, $tongue:ident) => {{
        let __tell = move |__word: &str| {
            $note.set(__word.to_string());
            if __word != "speaking" {
                timer::after(2600, move || if $note.get() != "speaking" { $note.set(::std::string::String::new()) });
            }
        };
        match $does.as_str() {
            "speak" if $note.get() == "speaking" => {
                speech::cancel();
                $note.set(::std::string::String::new());
            }
            "speak" => {
                __tell("speaking");
                speech::speak_then(&$words, &speech::Voice { language: &$tongue, ..::core::default::Default::default() }, move |__end| {
                    if $note.get() == "speaking" {
                        match __end { ::core::result::Result::Ok(()) => $note.set(::std::string::String::new()), ::core::result::Result::Err(_) => __tell("mute") }
                    }
                });
            }
            __does => {
                let __content = share::Content { title: "", text: &$words, url: &$link };
                if __does == "share" && share::can(&__content) {
                    share::send(&__content, |_| {});
                } else {
                    let __all = if __does == "share" && !$link.is_empty() { ::std::format!("{}\n{}", $words, $link) } else { $words.clone() };
                    clipboard::write_then(&__all, move |__done| __tell(if __done.is_ok() { "copied" } else { "refused" }));
                }
            }
        }
    }};
}
