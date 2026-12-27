use crate::kit::button::Bit;
use crate::kit::press::{absolute, shown_keys, spoken_keys};
use crate::kit::{cx, fx, BORDER, FOCUS_RING, SURFACE};
use crate::{Color, Num, Radius, Variant, Visual};

props! {
    Linkto [
        "underline", "plain", "grow", "external", "newtab", "bold",
        "slide", "center", "double", "rise", "marker", "sweep", "wavy", "dashes", "dots", "sketch", "brackets",
        "rainbow", "sheen", "halo", "bolder", "lift", "pop", "dim", "appear", "colorful", "always", "fly",
        "arrow", "back", "card", "full", "stretch", "skip", "smooth", "visited", "current", "disabled", "roll", "dot",
        "ripple", "spotlight", "tilt", "magnetic", "beam", "glint", "sparkle",
    ] {
        href: String,
        icon: Visual,
        end: Visual,
        target: String,
        rel: String,
        label: String,
        title: String,
        arrow_class: String,
        text_class: String,
        speed: Num,
        thick: Num,
        motion: String,
        sub: String,
        picture: String,
        badge: String,
        tip: String,
        keys: String,
        preview: String,
        preview_text: String,
        preview_picture: String,
        download: String,
        email: String,
        phone: String,
        sms: String,
        whatsapp: String,
        map: String,
        subject: String,
        message: String,
        copy: String,
        share: String,
        hotkey: String,
        leave: String,
        auto: Num,
    }
}

const LINES: [&str; 18] = [
    "slide", "center", "double", "rise", "marker", "sweep", "wavy", "dashes", "dots", "sketch", "brackets", "rainbow", "sheen", "halo", "roll", "bolder", "lift", "pop",
];

const STYLES: [(&str, &str); 23] = [
    ("slide", "$s{padding-bottom:.15em;background:var(--ot-paint,linear-gradient(currentColor,currentColor)) no-repeat 0 100%/100% var(--ot-w,1.5px)}\
@media(prefers-reduced-motion:no-preference){$s$h{animation:ot-k-slide var(--ot-speed,.6s) cubic-bezier(.65,0,.35,1)}}\
@keyframes ot-k-slide{0%{background-position:100% 100%;background-size:100% var(--ot-w,1.5px)}50%{background-position:100% 100%;background-size:0 var(--ot-w,1.5px)}50.1%{background-position:0 100%;background-size:0 var(--ot-w,1.5px)}to{background-position:0 100%;background-size:100% var(--ot-w,1.5px)}}"),
    ("center", "$s{padding-bottom:.15em;background:var(--ot-paint,linear-gradient(currentColor,currentColor)) no-repeat 50% 100%/0 var(--ot-w,1.5px);transition:background-size var(--ot-speed,.35s) cubic-bezier(.3,.9,.3,1)}$s$h{background-size:100% var(--ot-w,1.5px)}"),
    ("double", "$s{padding-block:.15em;background:var(--ot-paint,linear-gradient(currentColor,currentColor)) no-repeat 0 100%/0 var(--ot-w,1.5px),var(--ot-paint,linear-gradient(currentColor,currentColor)) no-repeat 100% 0/0 var(--ot-w,1.5px);transition:background-size var(--ot-speed,.4s) cubic-bezier(.3,.9,.3,1)}$s$h{background-size:100% var(--ot-w,1.5px),100% var(--ot-w,1.5px)}"),
    ("rise", "$s{padding-inline:.15em;margin-inline:-.15em;background:linear-gradient(currentColor,currentColor) no-repeat 0 100%/100% var(--ot-w,1.5px),linear-gradient(color-mix(in oklab,currentColor 18%,transparent),color-mix(in oklab,currentColor 18%,transparent)) no-repeat 0 100%/100% 0;transition:background-size var(--ot-speed,.3s) cubic-bezier(.3,.9,.3,1)}$s$h{background-size:100% var(--ot-w,1.5px),100% 100%}"),
    ("marker", "$s{padding-inline:.15em;margin-inline:-.15em;background:linear-gradient(100deg,transparent 1%,rgb(250 204 21/.45) 3% 96%,transparent 99%) no-repeat 0 82%/0 52%;transition:background-size var(--ot-speed,.45s) cubic-bezier(.5,0,.2,1)}$s$h{background-size:100% 52%}"),
    ("sweep", "$s{padding:.1em .35em;margin-inline:-.35em;border-radius:.35em;background:linear-gradient(color-mix(in oklab,currentColor 15%,transparent),color-mix(in oklab,currentColor 15%,transparent)) no-repeat 0 0/0 100%;transition:background-size var(--ot-speed,.35s) cubic-bezier(.3,.9,.3,1)}$s$h{background-size:100% 100%}"),
    ("under", "$s{position:relative}$s::after{content:\"\";position:absolute;inset:auto 0 -.22em;pointer-events:none;background:var(--ot-paint,currentColor);clip-path:inset(0 100% 0 0);transition:clip-path var(--ot-speed,.4s) cubic-bezier(.3,.9,.3,1)}$s$h::after{clip-path:inset(0)}"),
    ("wavy", "$s::after{height:6px;mask:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='16' height='6'%3E%3Cpath d='M-4 5Q0-1 4 3T12 3T20 3' fill='none' stroke='%23000' stroke-width='1.6'/%3E%3C/svg%3E\") repeat-x 0 0/16px 6px}\
@media(prefers-reduced-motion:no-preference){$s$h::after{animation:ot-k-wave .8s linear infinite}}@keyframes ot-k-wave{to{mask-position:16px 0}}"),
    ("dashes", "$s::after{height:var(--ot-w,2px);mask:repeating-linear-gradient(90deg,#000 0 6px,transparent 6px 10px) 0 0/10px 100%}\
@media(prefers-reduced-motion:no-preference){$s$h::after{animation:ot-k-march .5s linear infinite}}@keyframes ot-k-march{to{mask-position:10px 0}}"),
    ("dots", "$s::after{height:3px;mask:radial-gradient(circle,#000 1.4px,transparent 1.6px) 0 0/7px 3px}\
@media(prefers-reduced-motion:no-preference){$s$h::after{animation:ot-k-dots .5s linear infinite}}@keyframes ot-k-dots{to{mask-position:7px 0}}"),
    ("sketch", "$s::after{height:.5em;bottom:-.38em;mask:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 10' preserveAspectRatio='none'%3E%3Cpath d='M1 5C22 1 60 1 99 3C70 3 40 5 22 8C45 6 62 6 78 8' fill='none' stroke='%23000' stroke-width='1.7' stroke-linecap='round' vector-effect='non-scaling-stroke'/%3E%3C/svg%3E\") no-repeat 0 0/100% 100%;transition-duration:var(--ot-speed,.6s)}"),
    ("brackets", "$s::before,$s::after{opacity:0;transition:opacity var(--ot-speed,.25s),translate var(--ot-speed,.25s) cubic-bezier(.34,1.56,.64,1)}$s::before{content:\"[\"/\"\";translate:.6em 0}$s::after{content:\"]\"/\"\";translate:-.6em 0}$s$h::before,$s$h::after{opacity:1;translate:0 0}"),
    ("rainbow", "$s{background:linear-gradient(90deg,currentColor,oklch(from currentColor l max(c,.14) calc(h + 60)),oklch(from currentColor l max(c,.14) calc(h + 120)),oklch(from currentColor l max(c,.14) calc(h - 60)),currentColor) 0 0/300% 100%;-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent}\
@media(prefers-reduced-motion:no-preference){$s{animation:ot-k-rainbow calc(var(--ot-speed,.6s)*10) linear infinite}}@keyframes ot-k-rainbow{to{background-position:-300% 0}}"),
    ("sheen", "@media(prefers-reduced-motion:no-preference){$s$h{background:linear-gradient(105deg,currentColor 42%,color-mix(in oklab,currentColor 25%,transparent) 50%,currentColor 58%) 100% 0/250% 100%;-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;animation:ot-k-sheen calc(var(--ot-speed,.5s)*2.4) ease-in-out infinite}}@keyframes ot-k-sheen{to{background-position:0 0}}"),
    ("halo", "$s{transition:text-shadow var(--ot-speed,.3s)}$s$h{text-shadow:0 0 .45em color-mix(in oklab,currentColor 65%,transparent),0 0 1.1em color-mix(in oklab,currentColor 45%,transparent)}"),
    ("bolder", "$s{-webkit-text-stroke:0 currentColor;transition:-webkit-text-stroke-width var(--ot-speed,.2s)}$s$h{-webkit-text-stroke-width:.035em}"),
    ("lift", "@media(prefers-reduced-motion:no-preference){$s{transition:translate var(--ot-speed,.25s) cubic-bezier(.34,1.56,.64,1),box-shadow .25s,background-color .15s}$s$h{translate:0 -.15em}}"),
    ("pop", "@media(prefers-reduced-motion:no-preference){$s{transition:scale var(--ot-speed,.25s) cubic-bezier(.34,1.56,.64,1),background-color .15s}$s$h{scale:1.06}$s:active{scale:.96}}"),
    ("dim", "$s{transition:opacity var(--ot-speed,.25s)}:has(>$s:hover)>$s:not(:hover),li:has(~li $s:hover) $s,li:has($s:hover)~li $s{opacity:.45}"),
    ("appear", "@media(prefers-reduced-motion:no-preference){$s{transition:opacity var(--ot-speed,.5s),translate var(--ot-speed,.5s) cubic-bezier(.3,.9,.3,1);@starting-style{opacity:0;translate:0 .6em}}$s:nth-child(2){transition-delay:.07s}$s:nth-child(3){transition-delay:.14s}$s:nth-child(4){transition-delay:.21s}$s:nth-child(n+5){transition-delay:.28s}}"),
    ("fly", "$s>.ot-go{overflow:hidden}@media(prefers-reduced-motion:no-preference){$s$h>.ot-go>svg{animation:ot-k-fly var(--ot-speed,.4s) cubic-bezier(.5,0,.3,1)}$s$h>.ot-go[data-go=side]>svg{animation-name:ot-k-side}$s$h>.ot-go[data-go=back]>svg{animation-name:ot-k-back}}\
@keyframes ot-k-fly{49%{translate:110% -110%}50%{translate:-110% 110%}}@keyframes ot-k-side{49%{translate:110% 0}50%{translate:-110% 0}}@keyframes ot-k-back{49%{translate:-110% 0}50%{translate:110% 0}}"),
    ("smooth", "@media(prefers-reduced-motion:no-preference){:root:has($s:is(:focus,:active)){scroll-behavior:smooth}}"),
    ("peek", ".ot-pop{-webkit-text-fill-color:currentColor}$s{position:relative;anchor-name:--ot-link;anchor-scope:--ot-link}\
.ot-pop{position:absolute;bottom:100%;left:50%;translate:-50% 0;z-index:50;margin-block:.6rem;pointer-events:none;display:none;opacity:0;scale:.94;transition:opacity .22s,scale .3s cubic-bezier(.34,1.4,.64,1),display .22s allow-discrete}\
@supports(position-area:top){.ot-pop{position:fixed;bottom:auto;left:auto;translate:none;position-anchor:--ot-link;position-area:top;position-try-fallbacks:flip-block}}\
@media(hover:hover){$s:hover>.ot-pop{display:block;opacity:1;scale:1;transition-delay:.12s;@starting-style{opacity:0;scale:.94}}}\
$s:focus-visible>.ot-pop,.ot-pop[data-open]{display:block;opacity:1;scale:1;@starting-style{opacity:0;scale:.94}}\
@media(prefers-reduced-motion:reduce){.ot-pop{transition:none}}"),
];

const ON: &str = ":is(:hover,:focus-visible,[aria-current=page])";
const ARROW: &str = "ot-go inline-flex shrink-0 opacity-70 transition duration-300 group-hover/link:opacity-100 motion-reduce:transform-none";
const CHIPS: [&str; 5] = ["gap-1 px-2 py-0.5 text-xs", "gap-1.5 px-2.5 py-1 text-sm", "gap-1.5 px-3 py-1.5 text-sm", "gap-2 px-4 py-2 text-base", "gap-2 px-5 py-2.5 text-lg"];
const TEXTS: [&str; 5] = ["text-xs", "text-sm", "", "text-lg", "text-xl"];
const PANEL: &str = "ot-pop w-max max-w-[min(18rem,90vw)] overflow-hidden whitespace-normal rounded-xl border text-left text-sm font-normal normal-case leading-5 tracking-normal no-underline shadow-xl shadow-stone-900/15 dark:shadow-black/50";
const HINT: &str = "ot-pop w-max max-w-56 whitespace-normal rounded-lg bg-stone-900 px-2.5 py-1.5 text-center text-xs font-medium normal-case leading-4 tracking-normal text-white shadow-lg dark:bg-white dark:text-stone-900";
const KEYS: &str = "rounded-md border border-current/40 px-1.5 py-px font-sans text-[0.75em] font-medium";
const LIVE: &str = "ml-0.5 size-[0.45em] shrink-0 rounded-full bg-red-600 motion-safe:animate-pulse dark:bg-red-500";
pub const PANEL_PICTURE: &str = "block aspect-video w-72 max-w-full object-cover";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Go {
    #[default]
    Asleep,
    Idle,
    Asking,
    Copied,
    Missed,
    Counting(u32),
    Paused(u32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trip {
    pub asks: bool,
    pub copies: bool,
    pub auto: u32,
}

impl Trip {
    pub fn first(self) -> Go {
        if self.auto > 0 {
            Go::Counting(self.auto)
        } else {
            Go::Idle
        }
    }

    pub fn opens(self, step: Go) -> bool {
        step == Go::Asleep || !self.copies && (!self.asks || step == Go::Asking)
    }

    pub fn wait(self, step: Go) -> Option<u32> {
        match step {
            Go::Asking => Some(6000),
            Go::Copied | Go::Missed => Some(1800),
            Go::Counting(_) => Some(1000),
            _ => None,
        }
    }

    pub fn tick(self, step: Go) -> (Go, bool) {
        match step {
            Go::Counting(left) if left > 1 => (Go::Counting(left - 1), false),
            Go::Counting(_) => (Go::Idle, true),
            _ => (Go::Idle, false),
        }
    }

    pub fn rest(self, step: Go, over: bool) -> Go {
        match (step, over) {
            (Go::Counting(left), true) => Go::Paused(left),
            (Go::Paused(left), false) => Go::Counting(left),
            _ => step,
        }
    }
}

pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~@".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn digits(number: &str) -> String {
    number.chars().enumerate().filter(|(at, letter)| letter.is_ascii_digit() || *at == 0 && *letter == '+').map(|(_, letter)| letter).collect()
}

pub fn site(href: &str) -> &str {
    let rest = href.split_once("://").map_or(href, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    host.strip_prefix("www.").unwrap_or(host)
}

impl<N> Linkto<N> {
    pub fn settle(&mut self) -> Option<String> {
        let ask = |pairs: &[(&str, &Option<String>)]| {
            let all: Vec<String> = pairs.iter().filter_map(|(name, value)| value.as_deref().map(|value| format!("{name}={}", encode(value)))).collect();
            if all.is_empty() { String::new() } else { format!("?{}", all.join("&")) }
        };
        let (href, words) = if let Some(email) = &self.email {
            (format!("mailto:{}{}", encode(email), ask(&[("subject", &self.subject), ("body", &self.message)])), email)
        } else if let Some(phone) = &self.phone {
            (format!("tel:{}", digits(phone)), phone)
        } else if let Some(sms) = &self.sms {
            (format!("sms:{}{}", digits(sms), ask(&[("body", &self.message)])), sms)
        } else if let Some(number) = &self.whatsapp {
            (format!("https://wa.me/{}{}", digits(number).trim_start_matches('+'), ask(&[("text", &self.message)])), number)
        } else if let Some(place) = &self.map {
            (format!("https://www.google.com/maps/search/?api=1&query={}", encode(place)), place)
        } else {
            return None;
        };
        let words = words.clone();
        self.href.get_or_insert(href);
        self.kids.is_empty().then_some(words)
    }

    pub fn new_tab(&self) -> bool {
        match self.target.as_deref() {
            Some(target) => target == "_blank",
            None => self.look.has("newtab") || self.look.has("external") || self.href.as_deref().is_some_and(|href| href.starts_with("http://") || href.starts_with("https://")),
        }
    }

    pub fn target_attr(&self) -> Option<String> {
        self.target.clone().or_else(|| self.new_tab().then(|| "_blank".to_string()))
    }

    pub fn rel_attr(&self) -> Option<String> {
        let safe = self.new_tab().then_some("noopener noreferrer");
        match (safe, self.rel.as_deref()) {
            (Some(safe), Some(rel)) => Some(format!("{safe} {rel}")),
            (safe, rel) => safe.or(rel).map(str::to_string),
        }
    }

    pub fn off(&self) -> bool {
        self.look.has("disabled")
    }

    pub fn href_attr(&mut self) -> Option<String> {
        let href = self.href.take().unwrap_or_else(|| "#".into());
        (!self.off()).then_some(href)
    }

    fn chip(&self) -> Option<Variant> {
        self.look.variant.filter(|variant| *variant != Variant::Link)
    }

    fn pops(&self) -> bool {
        self.tip.is_some() || self.leave.is_some() || self.previews()
    }

    fn previews(&self) -> bool {
        self.preview.is_some() || self.preview_text.is_some() || self.preview_picture.is_some()
    }

    pub fn styles(&self) -> Option<String> {
        let mut names: Vec<&str> = STYLES.iter().map(|(name, _)| *name).filter(|name| self.look.has(name)).collect();
        if ["wavy", "dashes", "dots", "sketch"].iter().any(|name| self.look.has(name)) {
            names.insert(0, "under");
        }
        if self.pops() {
            names.push("peek");
        }
        (!names.is_empty()).then(|| names.join(" "))
    }

    fn effects(&self) -> Vec<&'static str> {
        ["ripple", "spotlight", "tilt", "magnetic", "beam", "glint", "sparkle", "roll"].into_iter().filter(|name| self.look.has(name)).collect()
    }

    pub fn fx_attr(&self) -> Option<String> {
        let names = self.effects();
        (!names.is_empty()).then(|| names.join(" "))
    }

    fn moves(&self) -> Option<(&'static str, String)> {
        fx::motion(self.motion.as_deref()?, self.look.has("always"))
    }

    pub fn motion_attr(&self) -> Option<&'static str> {
        self.moves().map(|(name, _)| name)
    }

    pub fn css(&self) -> Option<String> {
        let on = if self.look.has("always") { "" } else { ON };
        let mut all = String::new();
        if let Some(names) = self.styles() {
            all.push_str("@layer components{");
            for name in names.split(' ') {
                if let Some((_, style)) = STYLES.iter().find(|(known, _)| *known == name) {
                    all.push_str(&style.replace("$s", &format!("[data-link~={name}]")).replace("$h", on));
                }
            }
            all.push('}');
        }
        all.extend(fx::css(&self.effects()));
        all.extend(self.moves().map(|(_, style)| style));
        (!all.is_empty()).then_some(all)
    }

    pub fn class(&self) -> String {
        let look = &self.look;
        if look.has("skip") {
            return look.finish(&cx(&["sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-[100] focus:rounded-lg focus:px-4 focus:py-2 focus:font-semibold focus:shadow-lg", look.tone_or(Color::Primary).solid, FOCUS_RING, look.tone_or(Color::Primary).focus]));
        }
        let tone = look.tone_or(Color::Primary);
        let chip = self.chip();
        let card = look.has("card");
        let quiet = chip.is_some() || card || LINES.iter().any(|name| look.has(name));
        let line = if look.has("plain") {
            "no-underline hover:opacity-80"
        } else if look.has("underline") {
            "underline underline-offset-4 decoration-current/40 hover:decoration-current"
        } else if quiet {
            "no-underline"
        } else if look.has("grow") {
            "bg-[linear-gradient(currentColor,currentColor)] bg-[length:0%_1.5px] bg-left-bottom bg-no-repeat pb-0.5 transition-[background-size] duration-300 hover:bg-[length:100%_1.5px]"
        } else {
            "underline-offset-4 decoration-current/40 hover:underline"
        };
        let paint = chip.map(|variant| variant.paint(tone)).unwrap_or_default();
        let shape = if card {
            cx(&["group/link flex w-full min-w-0 items-center gap-3 border p-4 text-left shadow-sm transition duration-200 hover:shadow-lg [&_svg]:size-[1.25em] [&_svg]:shrink-0", if chip.is_some() { "" } else { SURFACE }, if chip.is_some() { "border-transparent" } else { BORDER }, look.radius_or(Radius::Xl).class(), &paint])
        } else if chip.is_some() {
            cx(&["group/link inline-flex max-w-full items-center transition duration-150 [&_svg]:size-[1em] [&_svg]:shrink-0", look.pick(CHIPS), look.radius_or(Radius::Full).class(), &paint])
        } else {
            cx(&["group/link inline-flex max-w-full items-center gap-1 rounded-sm transition duration-150 [&_svg]:size-[1em] [&_svg]:shrink-0", tone.ink])
        };
        let mut paces = String::new();
        if let Some(speed) = self.speed {
            paces.push_str(&format!("[--ot-speed:{speed}s] "));
        }
        if let Some(thick) = self.thick {
            paces.push_str(&format!("[--ot-w:{thick}px] "));
        }
        if look.has("colorful") {
            paces.push_str("[--ot-paint:linear-gradient(90deg,#f97316,#ec4899,#8b5cf6,#0ea5e9)]");
        }
        look.finish(&cx(&[
            &shape,
            line,
            if chip.is_some() && !card { "" } else { look.pick(TEXTS) },
            if look.has("bold") { "font-semibold" } else { "font-medium" },
            FOCUS_RING,
            tone.focus,
            if self.effects().is_empty() { "" } else { "relative isolate" },
            if look.has("full") && !card { "w-full" } else { "" },
            if look.has("stretch") { "before:absolute before:inset-0 before:z-10 before:content-['']" } else { "" },
            if look.has("visited") { "visited:text-violet-700 dark:visited:text-violet-300" } else { "" },
            if look.has("current") { "aria-[current=page]:font-bold aria-[current=page]:underline aria-[current=page]:decoration-2 aria-[current=page]:decoration-current" } else { "" },
            if self.off() { "pointer-events-none opacity-50" } else { "" },
            &paces,
        ]))
    }

    pub fn arrow_classes(&self) -> String {
        crate::tw("inline-flex opacity-70 transition group-hover/link:-translate-y-0.5 group-hover/link:translate-x-0.5 group-hover/link:opacity-100", self.arrow_class.as_deref())
    }

    fn arrow_bit(&self, go: &'static str, nudge: &str, icon: impl ToString) -> Bit {
        let nudge = if self.look.has("fly") { "" } else { nudge };
        Bit { go: Some(go), visual: Some(Visual::Svg(icon.to_string())), hidden: true, class: crate::tw(&cx(&[ARROW, nudge]), self.arrow_class.as_deref()), ..Bit::default() }
    }

    pub fn under(&self) -> Vec<Bit> {
        let names = self.effects();
        let tint = if self.look.has("card") && self.chip().is_none() { cx(&["[--ot-glare:18%]", self.look.tone_or(Color::Primary).text]) } else { String::new() };
        let mut bits: Vec<Bit> = names.iter().filter_map(|name| fx::layer(name)).map(|class| Bit { class: cx(&[class, &tint]), hidden: true, ..Bit::default() }).collect();
        if names.iter().any(|name| fx::aimed(name)) {
            bits.push(Bit { class: "ot-zone".into(), cells: 15, hidden: true, ..Bit::default() });
        }
        if self.look.has("back") {
            bits.push(self.arrow_bit("back", "group-hover/link:-translate-x-1", crate::icons::arrow_left()));
        }
        bits
    }

    pub fn icon_class(&self) -> String {
        if self.look.has("card") {
            let tone = self.look.tone_or(Color::Primary);
            let paint = if self.chip().is_some() { "bg-current/10" } else { tone.fill_soft };
            cx(&["ot-icon grid size-10 shrink-0 place-items-center rounded-lg transition duration-300", paint, if self.chip().is_some() { "" } else { tone.text }])
        } else {
            "ot-icon inline-flex".into()
        }
    }

    pub fn text_classes(&self) -> String {
        let base = if self.look.has("card") { "flex min-w-0 flex-1 flex-col items-start leading-snug" } else if self.sub.is_some() { "flex min-w-0 flex-col items-start leading-tight" } else { "min-w-0" };
        crate::tw(base, self.text_class.as_deref())
    }

    pub fn sub_class(&self) -> &'static str {
        if self.look.has("card") {
            "mt-0.5 text-[0.875em] font-normal opacity-80"
        } else {
            "max-w-full text-[0.8em] font-normal opacity-90"
        }
    }

    pub fn beside(&self, step: Go) -> Vec<Bit> {
        let mut bits = Vec::new();
        let says = |class: &str, text: String| Bit { class: class.into(), text: Some(text), ..Bit::default() };
        if let Some(badge) = &self.badge {
            bits.push(says(&cx(&["shrink-0 rounded-full px-1.5 py-px text-[0.7em] font-semibold leading-normal no-underline", self.look.tone_or(Color::Primary).soft]), badge.clone()));
        }
        if self.look.has("dot") {
            bits.push(Bit { class: LIVE.into(), hidden: true, ..Bit::default() });
        }
        if let Some(keys) = self.keys.clone().or_else(|| self.hotkey.as_deref().map(shown_keys)) {
            bits.push(Bit { hidden: true, ..says(KEYS, keys) });
        }
        if let Go::Counting(left) | Go::Paused(left) = step {
            bits.push(says("inline-block min-w-[1.5em] text-center tabular-nums opacity-80", left.to_string()));
        }
        if self.look.has("arrow") {
            bits.push(self.arrow_bit("side", "group-hover/link:translate-x-1", crate::icons::arrow_right()));
        }
        if self.look.has("external") {
            bits.push(self.arrow_bit("out", "group-hover/link:-translate-y-0.5 group-hover/link:translate-x-0.5", crate::icons::arrow_up_right()));
        }
        bits
    }

    pub fn hint(&self, step: Go) -> Option<Bit> {
        let open = step == Go::Asking;
        let text = if open { self.leave.clone() } else { self.tip.clone() }?;
        Some(Bit { class: HINT.into(), text: Some(text), hidden: true, open, ..Bit::default() })
    }

    pub fn panel(&self) -> Option<String> {
        self.previews().then(|| cx(&[PANEL, SURFACE, BORDER]))
    }

    pub fn panel_site(&self) -> Option<String> {
        self.href.as_deref().filter(|href| href.contains("://")).map(|href| site(href).to_string())
    }

    pub fn described(&self) -> Option<String> {
        let all: Vec<&str> = [&self.tip, &self.preview, &self.preview_text].into_iter().filter_map(|text| text.as_deref()).collect();
        (!all.is_empty()).then(|| all.join(". "))
    }

    pub fn keys_attr(&self) -> Option<String> {
        self.hotkey.as_deref().map(spoken_keys)
    }

    pub fn trip(&self) -> Trip {
        if self.off() {
            return Trip::default();
        }
        Trip { asks: self.leave.is_some(), copies: self.copy.is_some() || self.share.is_some(), auto: self.auto.map_or(0, |seconds| seconds.get().max(0.0) as u32) }
    }

    pub fn status(&mut self, step: Go) -> Option<String> {
        match step {
            Go::Copied => {
                self.icon = Some(Visual::Svg(crate::icons::check().to_string()));
                Some("Copied".into())
            }
            Go::Missed => {
                self.icon = Some(Visual::Svg(crate::icons::x().to_string()));
                Some("Could not copy".into())
            }
            Go::Asking => self.leave.as_ref().map(|leave| format!("{leave} Press again to go on.")),
            _ => None,
        }
    }

    pub fn shared(&self, now: &str) -> Option<String> {
        self.share.as_deref().map(|url| absolute(now, url))
    }
}

#[macro_export]
macro_rules! linkto {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] []) => {{
        if let ::core::option::Option::Some(__words) = $p.settle() {
            $p.kids.push(::core::convert::Into::into(__words));
        }
        let __blank = $p.new_tab();
        let __arrow = $p.look.has("external").then(|| span![class: if $p.look.has("fly") { "ot-go inline-flex opacity-70 transition group-hover/link:opacity-100".into() } else { $p.arrow_classes() }, aria-hidden: "true", markup($crate::icons::arrow_up_right().to_string())]);
        let __css = $p.css().map(|__css| tag!("style", __css));
        a![
            class: $p.class(), "target": $p.target_attr(), "rel": $p.rel_attr(), "href": $p.href_attr(),
            aria-label: $p.label.take(), "title": $p.title.take(), id: $p.look.id.take(), "download": $p.download.take(),
            aria-disabled: $p.off().then_some("true"), "role": $p.off().then_some("link"), "tabindex": $p.off().then_some("0"), data-link: $p.styles(),
            $($a)*
            __css,
            $crate::__icon!($p.icon.take(), "inline-flex"),
            ::std::mem::take(&mut $p.kids),
            __arrow,
            __blank.then(|| span![class: "sr-only", " (opens in a new tab)"]),
        ]
    }};
    (@view $p:ident $a:tt $b:tt [rich $($o:tt)*]) => {{
        if let ::core::option::Option::Some(__words) = $p.settle() {
            $p.kids.push(::core::convert::Into::into(__words));
        }
        $crate::__linkto!($p $a $crate::kit::link::Go::Asleep, true)
    }};
    (@view $p:ident $a:tt $b:tt [smart $($o:tt)*]) => { $crate::__linkgo!($p $a) };
    ($l:literal, $h:literal $(, $($t:tt)*)?) => { $crate::__go!(@start linkto Linkto; $l, href: $h $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start linkto Linkto; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __linkto {
    ($p:ident [$($a:tt)*] $step:expr, $opens:expr) => {{
        let __status = $p.status($step);
        let __blank = $p.new_tab();
        let __draw = |__bits: ::std::vec::Vec<$crate::kit::button::Bit>| -> ::std::vec::Vec<Node> {
            __bits.into_iter().map(|__bit| {
                let __cells: ::std::vec::Vec<Node> = (0..__bit.cells).map(|_| tag!("i")).collect();
                let __drawn = __bit.visual.map(|__visual| $crate::__vis!(__visual));
                span![class: __bit.class, data-go: __bit.go, data-open: __bit.open.then_some("true"), aria-hidden: __bit.hidden.then_some("true"), __cells, __drawn, __bit.text]
            }).collect()
        };
        let __class = $p.class();
        let __css = $p.css().map(|__css| tag!("style", __css));
        let __under = __draw($p.under());
        let __beside = __draw($p.beside($step));
        let __hint = __draw($p.hint($step).into_iter().collect());
        let (__described, __styles) = ($p.described(), $p.styles());
        let __panel: ::core::option::Option<Node> = $p.panel().map(|__panel| {
            let __picture = $p.preview_picture.take().map(|__src| img![class: $crate::kit::link::PANEL_PICTURE, src: __src, alt: ""]);
            let __title = $p.preview.take().map(|__title| span![class: "block font-semibold", __title]);
            let __text = $p.preview_text.take().map(|__text| span![class: "block text-stone-600 dark:text-stone-300", __text]);
            let __site = $p.panel_site().map(|__site| span![class: "mt-1 block text-xs text-stone-500 dark:text-stone-400", __site]);
            span![class: __panel, aria-hidden: "true", __picture, span![class: "block space-y-1 p-3", __title, __text, __site]]
        });
        let __picture = $p.picture.take().map(|__src| img![class: if $p.look.has("card") { "size-10 shrink-0 rounded-lg object-cover" } else { "size-[1.4em] shrink-0 rounded-full object-cover" }, src: __src, alt: ""]);
        let __icon = $crate::__icon!($p.icon.take(), $p.icon_class());
        let __end = $crate::__icon!($p.end.take(), "inline-flex shrink-0 transition duration-300 group-hover/link:translate-x-0.5");
        let __text_class = $p.text_classes();
        let __kids = ::std::mem::take(&mut $p.kids);
        let __words: Node = if $p.look.has("roll") {
            span![class: "ot-roll", span![__kids.clone()], span![aria-hidden: "true", __kids]]
        } else {
            span![__kids]
        };
        let __sub = $p.sub.take().map(|__sub| span![class: $p.sub_class(), __sub]);
        let __href = $p.href_attr().filter(|_| $opens);
        let __acts = !$opens && !$p.off();
        a![
            class: __class, "target": $p.target_attr(), "rel": $p.rel_attr(), "href": __href,
            aria-label: $p.label.take(), "title": $p.title.take(), id: $p.look.id.take(), "download": $p.download.take(),
            aria-disabled: $p.off().then_some("true"), "role": if __acts && $p.trip().copies { ::core::option::Option::Some("button") } else { (__acts || $p.off()).then_some("link") },
            "tabindex": (__acts || $p.off()).then_some("0"), aria-description: __described, aria-keyshortcuts: $p.keys_attr(),
            data-link: __styles, data-fx: $p.fx_attr(), data-motion: $p.motion_attr(),
            $($a)*
            __css, __under, __picture, __icon,
            if __sub.is_none() && $p.look.has("roll") { __words } else { span![class: __text_class, __words, __sub] },
            __beside, __end, __hint, __panel,
            __status.map(|__status| span![class: "sr-only", role: "status", __status]),
            __blank.then(|| span![class: "sr-only", " (opens in a new tab)"]),
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __linkgo {
    ($p:ident $a:tt) => {{
        if let ::core::option::Option::Some(__words) = $p.settle() {
            $p.kids.push(::core::convert::Into::into(__words));
        }
        let __trip = $p.trip();
        let __at = state($crate::kit::link::Go::Asleep);
        let __step = __at.get();
        let __opens = __trip.opens(__step);
        let __to = $p.href.clone().filter(|_| !$p.off());
        let __keys = $p.hotkey.clone();
        let (__copy, __share) = ($p.copy.clone(), $p.share.is_some().then(|| $p.shared(&navigate::href())).flatten());
        effect_with_cleanup((), move || {
            __at.set(__trip.first());
            || {}
        });
        let __timed = __to.clone();
        effect_with_cleanup(__step, move || {
            let __ticking = __trip.wait(__step).map(|__wait| {
                timer::every(__wait, move || {
                    let (__next, __goes) = __trip.tick(__at.get());
                    __at.set(__next);
                    if let ::core::option::Option::Some(__to) = __timed.as_ref().filter(|_| __goes) {
                        navigate::to(__to);
                    }
                })
            });
            move || {
                if let ::core::option::Option::Some(__ticking) = __ticking {
                    __ticking.stop();
                }
            }
        });
        let __act: ::std::rc::Rc<dyn Fn(bool)> = ::std::rc::Rc::new(move |__native: bool| {
            let __copied = move |__ok: bool| __at.set(if __ok { $crate::kit::link::Go::Copied } else { $crate::kit::link::Go::Missed });
            let __now = __at.get();
            if let ::core::option::Option::Some(__text) = &__copy {
                if !__native {
                    clipboard::write_then(__text, move |__done| __copied(__done.is_ok()));
                }
            } else if let ::core::option::Option::Some(__url) = &__share {
                let __content = share::Content { url: __url, ..::core::default::Default::default() };
                if __native {
                } else if share::can(&__content) {
                    share::send(&__content, move |__done| if __done.is_ok() { __copied(true) });
                } else {
                    clipboard::write_then(__url, move |__done| __copied(__done.is_ok()));
                }
            } else if __trip.asks && !__trip.opens(__now) {
                timer::after(0, move || __at.set($crate::kit::link::Go::Asking));
            } else {
                timer::after(0, move || __at.set($crate::kit::link::Go::Idle));
                if let ::core::option::Option::Some(__to) = __to.as_ref().filter(|_| !__native) {
                    navigate::to(__to);
                }
            }
        });
        if let ::core::option::Option::Some(__keys) = __keys {
            let __act = ::std::rc::Rc::clone(&__act);
            hotkey(&__keys, move || __act(false));
        }
        let mut __node: Node = $crate::__linkto!($p $a __step, __opens);
        let __click = ::std::rc::Rc::clone(&__act);
        __node = $crate::__join!(__node; onclick: move |_: ::otttter::Event| __click(__opens));
        if !__opens {
            __node = $crate::__join!(__node; onkeydown: move |__event: ::otttter::Event| if __event.key == "Enter" && !__event.repeat { __act(false) });
        }
        if __trip.auto > 0 {
            let __rest = move |__over: bool| __at.set(__trip.rest(__at.get(), __over));
            __node = $crate::__join!(__node;
                onpointerenter: move |_: ::otttter::Event| __rest(true),
                onpointerleave: move |_: ::otttter::Event| __rest(false),
                onfocus: move |_: ::otttter::Event| __rest(true),
                onblur: move |_: ::otttter::Event| __rest(false),
            );
        }
        __node
    }};
}
