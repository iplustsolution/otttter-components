use super::peek_css::{self as css, Want};
use super::{part, sign, Act, Kid, Part, Ticked};
use crate::kit::many_css::hue;
use crate::kit::sect::Run;
use crate::kit::when::tongue;
use crate::{icons, Num, Radius, Visual};

pub mod card;
pub mod draw;
pub mod scene;
pub mod words;

pub use card::{Kind, Peek};

props! {
    HoverCard [
        "top", "bottom", "left", "right", "start", "end", "center", "delay", "instant", "inline", "tap", "pin", "mark", "scroll", "no_arrow",
        "loading", "failed", "missing", "private", "glass", "night", "aurora", "paper", "terminal",
    ] {
        trigger: N,
        card: Peek,
        title: String,
        text: String,
        icon: Visual,
        footer: N,
        delay: Num,
        close: Num,
        gap: Num,
        width: String,
        label: String,
        lang: String,
        skin: String,
        loading: bool,
        failed: String,
        onopen: Run,
        onretry: Run,
        onact: Ticked,
        card_class: String,
    }
}

const RADII: [&str; 6] = ["rounded-none", "rounded-lg", "rounded-xl", "rounded-2xl", "rounded-3xl", "rounded-[2rem]"];
const CARD: &str = "ot-hc-card block border border-[var(--hc-line)] bg-[var(--hc-face)] text-start text-sm leading-6 text-[var(--hc-body)] shadow-[inset_0_1px_0_var(--hc-top),0_1px_2px_rgb(0_0_0/0.05),0_8px_16px_-8px_rgb(0_0_0/0.14),0_28px_64px_-20px_var(--hc-far)]";
const PIN: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M12 17v5M9 3v7.500a2 2 0 0 1-1.100 1.800l-1.800.9A2 2 0 0 0 5 15v1a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-1a2 2 0 0 0-1.100-1.800l-1.800-.9A2 2 0 0 1 15 10.500V3M7.500 3h9\"/></svg>";
const WIDTHS:[&str; 5] = ["w-56", "w-64", "w-72", "w-80", "w-96"];
const WIDE: [&str; 5] = ["w-60", "w-[17.5rem]", "w-80", "w-[23rem]", "w-[26rem]"];

pub enum Grip<N> {
    Word(String),
    Tied(N),
    Loose(N),
    Under(N),
    Bare,
}

#[derive(Clone, Default)]
pub struct Calls {
    pub act: Option<Ticked>,
    pub retry: Option<Run>,
    pub wake: Option<Run>,
    pub leave: Option<Run>,
}

impl Calls {
    pub fn run(&self, act: &Act, on: bool) {
        let call = |run: &Option<Run>| run.iter().for_each(|run| run());
        match act {
            Act::Flip => self.act.iter().for_each(|tell| tell(on)),
            Act::Retry => call(&self.retry),
            Act::Up => call(&self.leave),
            _ => call(&self.wake),
        }
    }
}

fn gather<N>(part: &Part<N>, classes: &mut Vec<String>, hues: &mut Vec<String>) {
    for (name, value) in &part.attrs {
        let into: &mut Vec<String> = match *name {
            "class" => classes,
            "data-hue" => hues,
            _ => continue,
        };
        for word in value.split_whitespace() {
            if !into.iter().any(|known| known == word) {
                into.push(word.into());
            }
        }
    }
    for kid in &part.kids {
        if let Kid::Part(inner) = kid {
            gather(inner, classes, hues);
        }
    }
}

fn length(text: &str) -> Option<String> {
    let text = text.trim();
    let digits = text.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%');
    let unit = &text[digits.len()..];
    let number: f64 = digits.parse().ok()?;
    (number > 0.0 && ["", "px", "rem", "em", "ch", "vw", "%"].contains(&unit)).then(|| format!("{number}{}", if unit.is_empty() { "px" } else { unit }))
}

fn whole(number: Option<Num>, most: f64) -> Option<u32> {
    number.map(|number| number.get()).filter(|number| number.is_finite()).map(|number| number.clamp(0.0, most).round() as u32)
}

impl<N> HoverCard<N> {
    pub fn still(&self) -> bool {
        self.look.has("inline")
    }

    pub fn calls(&self) -> Calls {
        Calls { act: self.onact.clone(), retry: self.onretry.clone(), wake: None, leave: None }
    }

    fn at(&self) -> String {
        let find = |words: &[&'static str]| words.iter().copied().find(|word| self.look.has(word));
        let side = find(&["top", "bottom", "left", "right"]).unwrap_or("bottom");
        find(&["start", "end"]).map_or_else(|| side.to_string(), |align| format!("{side}-{align}"))
    }

    fn worn(&self) -> Option<&'static str> {
        let named = self.skin.as_deref().and_then(|skin| css::SKINS.into_iter().find(|known| *known == skin.trim()));
        named.or_else(|| css::SKINS.into_iter().find(|skin| self.look.has(skin)))
    }

    fn halt(&self) -> Option<&'static str> {
        if self.failed.is_some() || self.look.has("failed") {
            Some("failed")
        } else if self.look.has("missing") {
            Some("missing")
        } else {
            self.look.has("private").then_some("locked")
        }
    }

    fn waits(&self) -> bool {
        self.loading.unwrap_or_else(|| self.look.has("loading"))
    }

    pub fn busy(&self, kids: bool) -> bool {
        if self.waits() {
            return false;
        }
        match self.halt() {
            Some(why) => why == "failed" && self.onretry.is_some(),
            None => kids || self.look.has("pin") || self.card.as_ref().is_some_and(Peek::busy),
        }
    }

    pub fn ties(&self, id: &str, busy: bool, button: bool) -> Vec<(&'static str, String)> {
        let mut ties = vec![("interestfor", id.to_string())];
        if busy {
            ties.push(("aria-haspopup", "dialog".into()));
            ties.push(("aria-details", id.into()));
        } else {
            ties.push(("aria-describedby", id.into()));
        }
        if button {
            ties.push(("popovertarget", id.into()));
            ties.push(("popovertargetaction", "show".into()));
        }
        ties
    }

    fn name(&self) -> String {
        let given = |text: Option<&String>| text.map(|text| text.trim().to_string()).filter(|text| !text.is_empty());
        given(self.label.as_ref()).or_else(|| given(self.title.as_ref())).or_else(|| given(self.card.as_ref().map(|card| &card.title))).unwrap_or_default()
    }

    fn body(&mut self) -> (Part<N>, bool) {
        let lang = self.lang.take();
        let lazy = self.loading.is_some();
        let card = self.card.take();
        let plain = Peek::default();
        let draw = draw::Draw { one: card.as_ref().unwrap_or(&plain), lang: lang.as_deref(), hears: self.onact.is_some() };
        if self.waits() {
            return (draw.bones().key("wait"), false);
        }
        if let Some(why) = self.halt() {
            let icon = match why {
                "failed" => icons::cloud_off(),
                "missing" => icons::ghost(),
                _ => icons::lock(),
            };
            let text = self.failed.take().filter(|text| !text.is_empty()).unwrap_or_else(|| words::say(lang.as_deref(), why).into());
            let retry = (why == "failed" && self.onretry.is_some()).then(|| part("button", "ot-hc-retry").set("type", "button").on("click", Act::Retry).say(words::say(lang.as_deref(), "retry")));
            return (part("span", "ot-hc-halt").set("data-why", why).add(sign("ot-hc-round-icon", icon)).add(part("span", "").say(text)).all(retry).key(why), false);
        }
        let kids = std::mem::take(&mut self.kids);
        if card.is_some() {
            let drawn = draw.whole().all(kids.into_iter().map(Kid::Own)).all(self.footer.take().map(|foot| part("span", "ot-hc-foot").add(Kid::Own(foot))));
            return (if lazy { fresh(drawn) } else { drawn }, false);
        }
        let head = self.title.take().map(|title| part("span", if self.icon.is_some() { "ot-hc-title mb-1 flex items-center gap-2 font-semibold text-[var(--hc-ink)]" } else { "ot-hc-title mb-1 block font-semibold text-[var(--hc-ink)]" }).all(self.icon.take().map(|icon| sign("inline-flex", icon))).say(title));
        let lead = self.text.take().map(|text| part("span", "ot-hc-lead").say(text));
        let foot = self.footer.take().map(|foot| part("span", "ot-hc-end").add(Kid::Own(foot)));
        (part("", "").all(head).all(lead).all(kids.into_iter().map(Kid::Own)).all(foot), true)
    }

    pub fn view(mut self, uid: &str, grip: Grip<N>, open: Option<bool>, busy: bool, wakes: bool) -> Part<N> {
        let id = self.look.id_with("hovercard", uid);
        let (still, at, skin, name) = (self.still(), self.at(), self.worn(), self.name());
        let lang = self.lang.clone();
        let about = |name: &str| words::say(lang.as_deref(), "about").replace("{name}", name);
        let ties = self.ties(&id, busy, true);
        let known = self.card.is_some() || self.waits() || self.halt().is_some();
        let (body, own) = self.body();
        let class = {
            let radius = self.look.radius_or(Radius::Lg).pick(RADII);
            let width = if known { self.look.pick(WIDE) } else { self.look.pick(WIDTHS) };
            let base = format!("{CARD} {} {width} {radius}{}", if own { "ot-hc-own p-4" } else { "p-0" }, if self.look.has("scroll") { " ot-hc-scroll" } else { "" });
            crate::tw(&base, self.card_class.as_deref())
        };
        let tinted = self.look.color.map(hue);
        let wide = self.width.as_deref().and_then(length);
        let pin = (self.look.has("pin") && !still && !self.waits()).then(|| {
            let say = words::say(lang.as_deref(), "pin");
            part("label", "ot-hc-pin").set("title", say).add(part("input", "").set("type", "checkbox").set("aria-label", say)).add(Kid::Draw(PIN.into()))
        });
        let mut panel = part("span", class).put("data-skin", skin.map(str::to_string)).when(wide.is_some(), "data-wide", "").when(tongue(lang.as_deref()).code == "ar", "dir", "rtl").all(pin);
        if own {
            panel.kids.extend(body.kids);
        } else {
            panel = panel.add(body);
        }
        let (mut classes, mut hues) = (Vec::new(), Vec::new());
        gather(&panel, &mut classes, &mut hues);
        let mut extra = String::new();
        if let Some(wide) = &wide {
            extra.push_str(&format!(".ot-hc-card[data-wide=\"{wide}\"]{{width:min({wide},calc(100vw - 16px))!important}}"));
            panel.attrs.iter_mut().filter(|(name, _)| *name == "data-wide").for_each(|(_, value)| value.clone_from(wide));
        }
        let mut times = Vec::new();
        for (key, set, most) in [("data-in", self.delay.take(), 5000.0), ("data-out", self.close.take(), 5000.0), ("data-gap", self.gap.take(), 80.0)] {
            if let Some(number) = whole(set, most) {
                let (name, unit) = match key {
                    "data-in" => ("in", "ms"),
                    "data-out" => ("out", "ms"),
                    _ => ("gap", "px"),
                };
                extra.push_str(&format!(".ot-hc.ot-hc[{key}=\"{number}\"]{{--hc-{name}:{number}{unit}}}"));
                times.push((key, number.to_string()));
            }
        }
        if let Some(hue) = tinted {
            hues.retain(|known| known != hue);
            hues.push(hue.into());
        }
        let sheet = |at: Option<&str>| css::sheet(&Want { at, skin, mark: self.look.has("mark"), own, classes: &classes, hues: &hues, extra: extra.clone() });
        let vars = css::paint(skin);
        if still {
            let shell = part("span", self.look.finish(&format!("ot-hc-still {vars}"))).put("id", self.look.id.clone()).when(!name.is_empty(), "role", "group").when(!name.is_empty(), "aria-label", &name);
            let mut shell = shell.add(part("style", "").say(sheet(None))).add(panel);
            shell.main = true;
            return shell;
        }
        let no_arrow = self.look.has("no_arrow") || skin == Some("glass");
        let worn = self.card_class.as_deref().unwrap_or_default();
        let words = worn.split_whitespace().filter(|word| ["bg-", "border-", "dark:bg-", "dark:border-"].iter().any(|start| word.starts_with(start)) && !word.contains("gradient")).collect::<Vec<_>>().join(" ");
        let near = match at.split('-').next() {
            Some("top") => "b",
            Some("left") => "r",
            Some("right") => "l",
            _ => "t",
        };
        let sole = [near];
        let arrow = |front: bool| {
            let ends: &[&str] = if front { &sole } else if matches!(near, "t" | "b") { &["t", "b"] } else { &["l", "r", "t", "b"] };
            part("span", if front { "ot-hc-tail ot-hc-fore" } else { "ot-hc-tail" }).set("aria-hidden", "true").all(ends.iter().map(|end| part("i", crate::tw("ot-hc-arrow", Some(&words))).set("data-end", *end)))
        };
        let mut shell = part("span", format!("ot-hc-pop {vars}"))
            .set("id", id.clone())
            .set("popover", "hint")
            .set("role", if busy { "dialog" } else { "tooltip" })
            .when(busy, "aria-label", &if name.is_empty() { about("").trim().to_string() } else { name.clone() })
            .set("data-at", at.clone())
            .put("data-open", open.map(|on| on.to_string()));
        shell = shell.add(part("button", "ot-hc-shield").set("type", "button").set("tabindex", "-1").set("popovertarget", id.clone()).set("popovertargetaction", "hide").set("aria-label", words::say(lang.as_deref(), "close")));
        if no_arrow {
            shell = shell.add(panel);
        } else {
            shell = shell.add(panel).add(arrow(false)).add(arrow(true));
        }
        let button = |class: &str| ties.iter().fold(part("button", class).set("type", "button"), |button, (name, value)| button.set(name, value.clone()));
        let mut root = part("span", self.look.finish("ot-hc group/hc relative inline-flex max-w-full"));
        root.main = true;
        for (name, value) in times {
            root = root.set(name, value);
        }
        let wait = if self.look.has("instant") { Some("now") } else { self.look.has("delay").then_some("slow") };
        root = root.put("data-wait", wait.map(str::to_string)).when(self.look.has("mark"), "data-mark", "");
        if wakes {
            root = root.on("pointerenter", Act::Settle).on("focusin", Act::Settle).on("pointerleave", Act::Up);
        }
        let mut tapped = false;
        root = match grip {
            Grip::Word(text) => {
                tapped = true;
                root.add(button("ot-hc-word").say(text))
            }
            Grip::Loose(node) => {
                tapped = true;
                root.add(button("ot-hc-hold").add(Kid::Own(node)))
            }
            Grip::Under(node) => {
                tapped = true;
                root.add(Kid::Own(node)).add(button("ot-hc-over").set("aria-label", about(&name).trim()))
            }
            Grip::Tied(node) => root.add(Kid::Own(node)),
            Grip::Bare => root,
        };
        if self.look.has("mark") {
            root = root.add(sign("ot-hc-mark", icons::file_text()));
        }
        if self.look.has("tap") && !tapped {
            root = root.add(part("button", "ot-hc-tap").set("type", "button").set("popovertarget", id).set("popovertargetaction", "show").set("aria-label", about(&name).trim()).add(sign("", icons::info())));
        }
        root.add(part("style", "").say(sheet(Some(&at)))).add(part("span", "ot-hc-gate").add(shell))
    }
}

fn fresh<N>(mut part: Part<N>) -> Part<N> {
    if let Some((_, class)) = part.attrs.iter_mut().find(|(name, _)| *name == "class") {
        class.push_str(" ot-hc-fresh");
    }
    part.key("ready")
}

#[macro_export]
macro_rules! hovercard {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __uid = uid();
        let __open: ::core::option::Option<bool> = $crate::__now!([$($o)*]);
        let __id: ::std::string::String = $p.look.id_with("hovercard", &__uid);
        let __busy = $p.busy($crate::__peek_acts!(@any $p.kids.iter().chain($p.footer.iter())));
        let __grip = $crate::__peek_grip!($p, __id, __busy);
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        let __calls = $crate::__peek_calls!($p [$($b)*]);
        let __wakes = __calls.wake.is_some();
        $crate::__peek_node!($p.view(&__uid, __grip, __open, __busy, __wakes), __calls, __own)
    }};
    ($($t:tt)*) => { $crate::__go!(@start hovercard HoverCard; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __peek_acts {
    (@any $nodes:expr) => {{
        fn __acts(node: &Node) -> bool {
            match node {
                Node::Element { tag, attrs, children } => matches!(*tag, "button" | "input" | "select" | "textarea" | "summary") || (*tag == "a" && attrs.iter().any(|attr| attr.name == "href")) || children.iter().any(__acts),
                Node::Fragment(nodes) => nodes.iter().any(__acts),
                Node::Kept(node) => __acts(node),
                _ => false,
            }
        }
        $nodes.into_iter().any(__acts)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __peek_grip {
    ($p:ident, $id:expr, $busy:expr) => {{
        fn __tie(node: Node, ties: &[(&'static str, ::std::string::String)], done: &mut bool) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } if !*done && (tag == "button" || (tag == "a" && attrs.iter().any(|attr| attr.name == "href"))) => {
                    *done = true;
                    for (name, value) in ties {
                        if !attrs.iter().any(|have| have.name == *name) {
                            attrs.push(::otttter::Attr { name, value: ::otttter::Value::Text(value.clone()) });
                        }
                    }
                    Node::Element { tag, attrs, children }
                }
                Node::Element { tag, attrs, children } => Node::Element { tag, attrs, children: children.into_iter().map(|child| __tie(child, ties, done)).collect() },
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|child| __tie(child, ties, done)).collect()),
                other => other,
            }
        }
        fn __flat(node: &Node) -> bool {
            match node {
                Node::Element { tag, children, .. } => matches!(*tag, "span" | "b" | "i" | "em" | "strong" | "img" | "svg" | "code" | "kbd" | "abbr" | "mark" | "small" | "sup" | "sub" | "time" | "style" | "s" | "u" | "picture" | "source") && children.iter().all(__flat),
                Node::Fragment(nodes) => nodes.iter().all(__flat),
                Node::Text(_) => true,
                _ => false,
            }
        }
        match $p.trigger.take() {
            _ if $p.still() => $crate::kit::peek::Grip::Bare,
            ::core::option::Option::None => $crate::kit::peek::Grip::Bare,
            ::core::option::Option::Some(Node::Text(__text)) => $crate::kit::peek::Grip::Word(__text),
            ::core::option::Option::Some(__node) => {
                let mut __done = false;
                let __node = __tie(__node, &$p.ties(&$id, $busy, false), &mut __done);
                if __done {
                    $crate::kit::peek::Grip::Tied(__node)
                } else if __flat(&__node) {
                    $crate::kit::peek::Grip::Loose(__node)
                } else {
                    $crate::kit::peek::Grip::Under(__node)
                }
            }
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __peek_calls {
    ($p:ident [wake]) => {{
        let mut __calls = $p.calls();
        let __told = keep(false);
        let __turn = keep(0u32);
        if let ::core::option::Option::Some(__open) = $p.onopen.take() {
            let (__mine, __went) = (__turn.clone(), __told.clone());
            __calls.wake = ::core::option::Option::Some(::std::rc::Rc::new(move || {
                if __went.get() {
                    return;
                }
                let __now = __mine.get().wrapping_add(1);
                __mine.set(__now);
                let (__mine, __went, __open) = (__mine.clone(), __went.clone(), ::std::rc::Rc::clone(&__open));
                timer::after(90, move || {
                    if __mine.get() == __now && !__went.get() {
                        __went.set(true);
                        __open();
                    }
                });
            }));
            __calls.leave = ::core::option::Option::Some(::std::rc::Rc::new(move || __turn.set(__turn.get().wrapping_add(1))));
        }
        __calls
    }};
    ($p:ident $b:tt) => { $p.calls() };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __peek_node {
    ($part:expr, $calls:expr, $own:ident) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, calls: &$crate::kit::peek::Calls, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = calls.clone();
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| __mine.run(&__act, __e.checked))) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, calls, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if let ::core::option::Option::Some(__mine) = __mine {
                __made = $crate::__pk_merge!(__made, __mine);
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        __node($part, &$calls, &mut $own)
    }};
}
