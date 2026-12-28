use std::rc::Rc;

pub mod alert;
pub mod alert_css;
pub mod auth;
pub mod auth_css;
pub mod badge;
pub mod badge_css;
pub mod block;
pub mod block_css;
pub mod bone;
pub mod bone_css;
pub mod cal;
pub mod cal_css;
pub mod callout;
pub mod callout_css;
pub mod card;
pub mod card_css;
pub mod cheat;
pub mod cheat_css;
pub mod chip;
pub mod chip_css;
pub mod clock;
pub mod clock_css;
pub mod cmd;
pub mod cmd_css;
pub mod color;
pub mod color_css;
pub mod css;
pub mod ctx;
pub mod ctx_css;
pub mod day;
pub mod day_css;
pub mod dock;
pub mod dock_css;
pub mod dot;
pub mod dot_css;
pub mod drawer;
pub mod drawer_css;
pub mod drop;
pub mod drop_css;
pub mod face;
pub mod face_css;
pub mod feature;
pub mod feature_css;
pub mod facts;
pub mod facts_css;
pub mod fault;
pub mod fault_css;
pub mod film;
pub mod film_css;
pub mod flip;
pub mod flow;
pub mod flow_css;
pub mod fold;
pub mod fold_css;
pub mod folk;
pub mod folk_css;
pub mod gallery;
pub mod gallery_css;
pub mod glint;
pub mod glint_css;
pub mod group;
pub mod head;
pub mod head_css;
pub mod inbox;
pub mod inbox_css;
pub mod kanban;
pub mod kanban_css;
pub mod keycap;
pub mod keycap_css;
pub mod lightbox;
pub mod lightbox_css;
pub mod line;
pub mod line_css;
pub mod list;
pub mod list_css;
pub mod load;
pub mod load_css;
pub mod pager;
pub mod pager_css;
pub mod mega;
pub mod mega_css;
pub mod menu;
pub mod menu_css;
pub mod menubar;
pub mod menubar_css;
pub mod month;
pub mod month_css;
pub mod modal;
pub mod modal_css;
pub mod navbar;
pub mod navbar_css;
pub mod one;
pub mod outcome;
pub mod outcome_css;
pub mod pace;
pub mod pace_css;
pub mod peek;
pub mod peek_css;
pub mod photo;
pub mod photo_css;
pub mod pricing;
pub mod pricing_css;
pub mod pop;
pub mod pop_css;
pub mod praise;
pub mod praise_css;
pub mod prose;
pub mod prose_css;
pub mod quote;
pub mod quote_css;
pub mod ring;
pub mod ring_css;
pub mod rule;
pub mod rule_css;
pub mod rate;
pub mod rate_css;
pub mod scenery;
pub mod reader;
pub mod reader_css;
pub mod sect;
pub mod sect_css;
pub mod seg;
pub mod side;
pub mod side_css;
pub mod shine;
pub mod shine_css;
pub mod skip;
pub mod skip_css;
pub mod slide;
pub mod slide_css;
pub mod snip;
pub mod snip_css;
pub mod solo;
pub mod spin;
pub mod spin_css;
pub mod stat;
pub mod stat_css;
pub mod stay;
pub mod stay_css;
pub mod stepper;
pub mod stepper_css;
pub mod strip;
pub mod strip_css;
pub mod sure;
pub mod sure_css;
pub mod trail;
pub mod trail_css;
pub mod tip;
pub mod tip_css;
pub mod tabs;
pub mod tabs_css;
pub mod table;
pub mod table_css;
pub mod tag;
pub mod tag_css;
pub mod toast;
pub mod toast_css;
pub mod toc;
pub mod toc_css;
pub mod tree;
pub mod tree_css;
pub mod typer;
pub mod typer_css;
pub mod user;
pub mod user_css;
pub mod void;
pub mod void_css;

use crate::kit::field::{ERROR, MESSAGE};
use crate::kit::many_css::hue;
use crate::kit::cx;
use crate::{icons, Look, Num, Variant, Visual};

pub use css::OUTER;

pub type Ticked = Rc<dyn Fn(bool)>;

pub fn ticker(tell: impl Fn(bool) + 'static) -> Ticked {
    Rc::new(tell)
}

pub const SKINS: [&str; 10] = ["glow", "neon", "aurora", "holo", "clay", "raised", "cyber", "crystal", "terminal", "sketch"];
const BURSTS: [&str; 4] = ["burst", "ripple", "halo", "fill"];
const CHECK: &str = "M3.6 8.5l2.9 2.9 5.9-6.6";
const MARKS: [(&str, &str, bool); 11] = [
    ("check", CHECK, false),
    ("cross", "M4.4 4.4l7.2 7.2M11.6 4.4l-7.2 7.2", false),
    ("plus", "M8 3.6v8.8M3.6 8h8.8", false),
    ("double", "M1.9 8.7l2.6 2.6 5.1-5.9M7.6 11l.3.3 6.2-5.9", false),
    ("scribble", "M2.9 9.4c1.6.9 2.6 2 3.5 3.6 1.3-4.3 3.6-7.5 8-10.9", false),
    ("dot", "M8 4.6a3.4 3.4 0 1 1 0 6.8a3.4 3.4 0 1 1 0-6.8z", true),
    ("square", "M5.4 4h5.2q1.4 0 1.4 1.4v5.2q0 1.4-1.4 1.4h-5.2q-1.4 0-1.4-1.4v-5.2q0-1.4 1.4-1.4z", true),
    ("star", "M8 1.9l1.85 3.85 4.2.56-3.08 2.92.77 4.17L8 11.35 4.26 13.4l.77-4.17L1.95 6.31l4.2-.56z", true),
    ("heart", "M8 13.6C4 10.9 2 8.7 2 6.1 2 4.2 3.4 3 5 3c1.3 0 2.4.7 3 1.9C8.6 3.7 9.7 3 11 3c1.6 0 3 1.2 3 3.1 0 2.6-2 4.8-6 7.5z", true),
    ("bolt", "M9.2 1.6L3.3 9h3.9l-.7 5.4L12.7 7H8.6z", true),
    ("flag", "M4 2.2h1.4v.6h7.2l-1.9 3.1 1.9 3.1H5.4v4.8H4z", true),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Tick(String),
    Yes,
    No,
    Down(String),
    Over(String),
    Up,
    Held(u32),
    Hush(u32),
    Expire(u32),
    Settle,
    Flip,
    Place(usize),
    Undo,
    All,
    Clear,
    Invert,
    Group(String),
    Branch(String),
    Column(usize),
    Fold(String),
    Preset(usize),
    More,
    Typed,
    Wipe,
    Write,
    WriteKey,
    Make,
    Arrow(String),
    Say(String),
    Retry,
    Next,
    Slide,
    Drop,
    Goto(f64),
    Nudge(f64),
    Play,
    Hand(usize),
    Type(usize),
    TypeKey(usize),
    File(u32, drop::Deed),
    Color(color::Deed),
    Tag(tag::Deed),
    Cal(cal::Deed),
    Day(day::Deed),
    Stay(stay::Deed),
    Clock(clock::Deed),
    Cmd(cmd::Deed),
    Auth(auth::Deed),
    Sect(sect::Deed),
    Chip(chip::Deed),
    Folk(folk::Deed),
    Dot(dot::Deed),
    User(user::Deed),
    Card(card::rich::Deed),
    Stat(stat::Deed),
    Price(pricing::Deed),
    Pop(pop::Deed),
    Praise(praise::rich::Deed),
    Table(table::Deed),
    Line(line::Deed),
    Facts(facts::Deed),
    Fault(fault::Deed),
    Keys(keycap::Deed),
    Cheat(cheat::Deed),
    Snip(snip::Deed),
    Tree(tree::Deed),
    List(list::Deed),
    Gallery(gallery::Deed),
    Block(block::Deed),
    Film(film::Deed),
    Drawer(drawer::Deed),
    Box(lightbox::Deed),
    Kanban(kanban::Deed),
    Strip(strip::Deed),
    Sure(sure::live::Deed),
    Toast(toast::room::Deed),
    Inbox(inbox::room::Deed),
    Alert(alert::live::Deed),
    Callout(callout::live::Deed),
    Scenery(scenery::live::Deed),
    Modal(modal::live::Deed),
    Ctx(ctx::Deed),
    Side(side::Deed),
    Dock(dock::Deed),
    Tabs(tabs::Deed),
    Accord(fold::live::Deed),
    Pager(pager::Deed),
    Steps(stepper::Deed),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Copy(String),
    Dropper,
    Select(String),
    See(String, String),
    Snip(snip::Wish),
    Box(lightbox::Wish),
    Film(film::Reel),
}

#[derive(Clone, Debug, Default)]
pub struct Press {
    pub key: String,
    pub value: String,
    pub data: String,
    pub checked: bool,
    pub shift: bool,
    pub alt: bool,
    pub command: bool,
    pub button: i32,
    pub buttons: i32,
    pub page: (f64, f64),
    pub offset: (f64, f64),
    pub delta: f64,
    pub scroll: f64,
    pub tap: Option<Box<film::Tap>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mind {
    pub live: bool,
    pub ghosts: Vec<String>,
    pub shakes: usize,
    pub shaken: String,
    pub note: Option<String>,
    pub said: String,
    pub typed: String,
    pub writing: String,
    pub made: Vec<String>,
    pub shut: Option<Vec<String>>,
    pub more: bool,
    pub undo: Option<(String, Vec<String>)>,
    pub asks: bool,
    pub down: bool,
    pub held: bool,
    pub stamp: u32,
    pub from: Option<String>,
    pub brush: Option<(String, bool)>,
    pub painted: bool,
    pub touched: bool,
    pub way: bool,
    pub beat: bool,
    pub play: bool,
    pub middle: (f64, f64),
    pub grip: Option<usize>,
    pub last: usize,
    pub pull: Option<(f64, Vec<f64>)>,
    pub hover: Option<f64>,
    pub color: color::Mood,
    pub tag: tag::Mood,
    pub cal: cal::Mood,
    pub day: day::Mood,
    pub stay: stay::Mood,
    pub clock: clock::Mood,
    pub auth: auth::Mood,
    pub sect: sect::Mood,
    pub chip: chip::Mood,
    pub folk: folk::Mood,
    pub dot: dot::Mood,
    pub user: user::Mood,
    pub card: card::rich::Mood,
    pub stat: stat::Mine,
    pub price: pricing::rich::Mood,
    pub praise: praise::rich::Mood,
    pub line: line::Mood,
    pub facts: facts::Mood,
    pub fault: fault::Mood,
    pub snip: snip::Mood,
    pub list: list::Mood,
    pub gallery: gallery::Mood,
    pub block: block::Mood,
    pub boxed: lightbox::Mood,
    pub film: Option<Box<film::Seat>>,
    pub strip: strip::Mood,
    pub pager: pager::Mood,
    pub steps: stepper::Mood,
}

impl Mind {
    pub fn renew(&mut self) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        self.stamp
    }

    pub fn ghost(&self, key: &str) -> bool {
        self.ghosts.iter().any(|ghost| ghost == key)
    }

    fn haunt(&mut self, key: &str) {
        if !self.ghost(key) {
            self.ghosts.push(key.into());
        }
    }

    fn refuse(&mut self, key: &str, why: Option<String>) {
        self.shakes += 1;
        self.shaken = key.into();
        self.note = why;
    }
}

pub struct Deeds<V> {
    pub value: Option<V>,
    pub focus: Option<String>,
    pub hold: Option<String>,
    pub calls: Vec<Box<dyn FnOnce()>>,
    pub later: Vec<(u32, Act)>,
    pub tone: Option<f64>,
    pub ask: Option<Ask>,
    pub bring: Option<String>,
}

impl<V> Default for Deeds<V> {
    fn default() -> Self {
        Deeds { value: None, focus: None, hold: None, calls: Vec::new(), later: Vec::new(), tone: None, ask: None, bring: None }
    }
}

impl<V> Deeds<V> {
    fn call(&mut self, run: impl FnOnce() + 'static) {
        self.calls.push(Box::new(run));
    }
}

pub enum Kid<N> {
    Text(String),
    Draw(String),
    Own(N),
    Part(Part<N>),
}

pub struct Part<N> {
    pub tag: &'static str,
    pub attrs: Vec<(&'static str, String)>,
    pub acts: Vec<(&'static str, Act)>,
    pub kids: Vec<Kid<N>>,
    pub key: Option<String>,
    pub main: bool,
}

impl<N> From<Part<N>> for Kid<N> {
    fn from(part: Part<N>) -> Kid<N> {
        Kid::Part(part)
    }
}

impl<N> From<Visual> for Kid<N> {
    fn from(visual: Visual) -> Kid<N> {
        match visual {
            Visual::Svg(svg) => Kid::Draw(svg),
            Visual::Text(text) => Kid::Text(text),
        }
    }
}

pub fn part<N>(tag: &'static str, class: impl Into<String>) -> Part<N> {
    let class = class.into();
    Part { tag, attrs: if class.is_empty() { Vec::new() } else { vec![("class", class)] }, acts: Vec::new(), kids: Vec::new(), key: None, main: false }
}

fn button<N>(class: &str, act: Act) -> Part<N> {
    part("button", class).set("type", "button").on("click", act)
}

fn sign<N>(class: &str, visual: impl Into<Visual>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::from(visual.into()))
}

impl<N> Part<N> {
    fn set(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.attrs.push((name, value.into()));
        self
    }

    fn put(self, name: &'static str, value: Option<String>) -> Self {
        match value {
            Some(value) => self.set(name, value),
            None => self,
        }
    }

    fn when(self, on: bool, name: &'static str, value: &str) -> Self {
        if on {
            self.set(name, value)
        } else {
            self
        }
    }

    fn on(mut self, event: &'static str, act: Act) -> Self {
        self.acts.push((event, act));
        self
    }

    fn add<K: Into<Kid<N>>>(mut self, kid: K) -> Self {
        self.kids.push(kid.into());
        self
    }

    fn all<K: Into<Kid<N>>>(mut self, kids: impl IntoIterator<Item = K>) -> Self {
        self.kids.extend(kids.into_iter().map(Into::into));
        self
    }

    fn say(self, text: impl Into<String>) -> Self {
        self.add(Kid::Text(text.into()))
    }

    fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
}

pub trait Engine {
    type Value: Clone + PartialEq + 'static;

    fn act(&self, mind: &mut Mind, value: &Self::Value, act: &Act, press: &Press) -> Deeds<Self::Value>;
    fn draw<N>(&self, mind: &Mind, value: &Self::Value, slots: Slots<N>) -> Part<N>;
    fn hotkeys(&self) -> Vec<(String, Act)>;
    fn remember(&self) -> Option<String>;
    fn save(&self, mind: &Mind, value: &Self::Value) -> String;
    fn load(&self, mind: &mut Mind, text: &str) -> Self::Value;
    fn feels(&self) -> (bool, bool);
    fn waits(&self, _: &Mind, _: &Self::Value) -> bool {
        false
    }
}

pub struct Slots<N> {
    pub kids: Vec<N>,
    pub reveal: Option<N>,
    pub panels: Vec<N>,
}

fn whole(number: Option<Num>) -> Option<usize> {
    number.map(|number| number.get().max(0.0) as usize)
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

pub fn worded(look: &Look) -> impl Fn(&[&'static str]) -> Option<String> + '_ {
    |names| {
        let found: Vec<&str> = names.iter().copied().filter(|name| look.has(name)).collect();
        (!found.is_empty()).then(|| found.join(" "))
    }
}

struct Face<'a> {
    look: &'a Look,
    mark: Option<&'a str>,
    motion: Option<&'a str>,
    own: Option<&'a Visual>,
    off: Option<&'a Visual>,
    box_class: Option<&'a str>,
    radio: bool,
}

impl Face<'_> {
    fn known(&self) -> &str {
        let usual = match (self.look.has("sketch"), self.radio) {
            (_, true) => "dot",
            (true, _) => "scribble",
            _ => "check",
        };
        self.mark.filter(|name| MARKS.iter().any(|(known, ..)| known == name)).unwrap_or(usual)
    }

    fn mark<N>(&self) -> Part<N> {
        let (_, path, solid) = MARKS.iter().find(|(name, ..)| *name == self.known()).copied().unwrap_or(MARKS[0]);
        let dash = "<path class=\"ot-ck-z\" d=\"M4 8h8\"/>";
        let kind = match (solid, self.known()) {
            (true, _) => "ot-ck-solid",
            (_, "scribble") => "ot-ck-a ot-ck-long",
            _ => "ot-ck-a",
        };
        let shape = if self.own.is_some() { String::new() } else { format!("<path class=\"{kind}\" d=\"{path}\"/>") };
        part("span", "ot-ck-mark").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 16 16\" aria-hidden=\"true\">{shape}{dash}</svg>")))
    }

    fn boxed<N>(&self, input: Part<N>) -> Part<N> {
        let mut boxed = part("span", "ot-ck-box").add(input).add(part("span", "ot-ck-fx").set("aria-hidden", "true"));
        if self.look.has("terminal") {
            boxed = boxed.add(part("span", "ot-ck-type").set("aria-hidden", "true"));
        }
        boxed = boxed.add(self.mark());
        if let Some(off) = self.off {
            boxed = boxed.add(sign("ot-ck-rest", off.clone()));
        }
        if let Some(own) = self.own {
            boxed = boxed.add(sign("ot-ck-own", own.clone()));
        }
        boxed
    }

    fn input<N>(&self, id: &str, on: bool, mixed: bool) -> Part<N> {
        part("input", crate::tw("ot-ck-in", self.box_class))
            .set("id", id)
            .set("type", if self.radio { "radio" } else { "checkbox" })
            .when(on, "checked", "")
            .when(mixed, "aria-checked", "mixed")
    }

    fn root<N>(&self, uid: &str, base: &str, mind: &Mind) -> Part<N> {
        let look = self.look;
        let size = look.pick(["xs", "sm", "md", "lg", "xl"]);
        let round = look.radius.map(|radius| radius.pick(["0", "sm", "md", "lg", "xl", "full"])).or(self.radio.then_some("full"));
        let paint = match look.variant {
            Some(Variant::Soft) => Some("soft"),
            Some(Variant::Outline | Variant::Dashed) => Some("outline"),
            Some(Variant::Ghost | Variant::Link) => Some("ghost"),
            Some(Variant::Gradient) => Some("gradient"),
            Some(Variant::Glass) => Some("glass"),
            _ => None,
        };
        let words = worded(look);
        part("div", look.finish(&cx(&["ot-ck", base, OUTER, &format!("ot-ck-{uid}")])))
            .set("data-hue", look.color.map_or("ink", hue))
            .set("data-size", size)
            .put("data-round", round.map(Into::into))
            .put("data-paint", paint.map(Into::into))
            .put("data-skin", words(&SKINS))
            .put("data-burst", words(&BURSTS))
            .put("data-motion", self.motion.map(Into::into))
            .when(mind.live, "data-live", "true")
            .when(look.has("full"), "data-full", "true")
    }

    fn style<N>(&self, wants: &css::Wants, more: &str) -> Part<N> {
        part("style", "").add(Kid::Text(css::sheet(wants) + more))
    }
}

pub fn themed(css: &str) -> String {
    const NIGHT: &str = "@media(prefers-color-scheme:dark){";
    let mut out = String::with_capacity(css.len() * 2);
    let mut rest = css;
    while let Some(at) = rest.find(NIGHT) {
        let body = &rest[at + NIGHT.len()..];
        let Some(end) = closing(body) else { break };
        let rules = &body[..end];
        out.push_str(&rest[..at]);
        if rules.contains(":root") || rules.contains("@keyframes") {
            out.push_str(&rest[at..at + NIGHT.len() + end + 1]);
        } else {
            out.push_str(&format!("{NIGHT}:where(:root:not([data-theme=light])){{{rules}}}}}:where(:root[data-theme=dark]){{{rules}}}"));
        }
        rest = &body[end + 1..];
    }
    out.push_str(rest);
    out
}

fn closing(body: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (at, byte) in body.bytes().enumerate() {
        match byte {
            b'{' => depth += 1,
            b'}' if depth == 0 => return Some(at),
            b'}' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn samples<N>() -> Part<N> {
    part("span", cx(&[ERROR, MESSAGE])).set("hidden", "").set("aria-hidden", "true")
}

fn message<N>(id: &str, tone: &str, text: &str) -> Part<N> {
    let class = match tone {
        "bad" => ERROR,
        "hint" => MESSAGE,
        _ => "ot-ck-say",
    };
    part("p", class)
        .set("id", format!("{id}-hint"))
        .set("data-tone", tone)
        .put("role", match tone {
            "bad" => Some("alert".into()),
            "note" => Some("status".into()),
            _ => None,
        })
        .key(format!("{tone} {text}"))
        .say(text)
}

fn question_box<N>(id: &str, question: &str, yes: Option<&String>, no: Option<&String>) -> Part<N> {
    let answers = part("span", "ot-ck-answers")
        .add(button("ot-ck-tool", Act::No).say(no.cloned().unwrap_or_else(|| "Cancel".into())))
        .add(button("ot-ck-tool ot-ck-sure", Act::Yes).set("id", format!("{id}-yes")).say(yes.cloned().unwrap_or_else(|| "Yes".into())));
    part("div", "ot-ck-ask").key("ask").set("role", "group").set("aria-label", question).add(part("span", "").say(question)).add(answers)
}

fn undo_button<N>() -> Part<N> {
    undo_button_for(Act::Undo)
}

fn undo_button_for<N>(act: Act) -> Part<N> {
    button("ot-ck-tool ot-ck-undo", act)
        .add(Kid::Draw("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9\"/></svg>".into()))
        .say("Undo")
}

fn spinner<N>() -> Part<N> {
    sign("ot-ck-spin", icons::loader_circle())
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_tick {
    ([] $light:ident $rich:ident $($n:tt)*) => { $crate::$light!($($n)*) };
    ([(horizontal) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([(cards) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([(card) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([(indeterminate) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([(required) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([(checked) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([label $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([hint $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([hints $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([name $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([value $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([checked $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([indeterminate $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([options $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([empty $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([page_size $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([box_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([label_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([hint_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([item_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([list_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([($(disabled)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tick!([$($o)*] $($n)*) };
    ([$new:tt $($o:tt)*] $light:ident $rich:ident $($n:tt)*) => { $crate::$rich!($($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __radios_rich {
    ($p:ident [$b:expr] $a:tt) => {{
        $crate::__wear_theme!($p [$b] |__chosen, __dark| __chosen.name().to_string(), |__new| theme::Theme::named(&__new), $crate::kit::entry::teller);
        $crate::__tick_run!($crate::kit::tick::solo::Kit, $crate::kit::Radios<Node>, $p, $b, $a)
    }};
    ($p:ident [] $a:tt) => {{
        let __own: State<::std::string::String> = state($p.value.take().unwrap_or_default());
        $crate::__radios_rich!($p [__own] $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __segment_rich {
    ($p:ident [$b:expr] $a:tt) => {{
        $crate::__wear_theme!($p [$b] |__chosen, __dark| __chosen.name().to_string(), |__new| theme::Theme::named(&__new), $crate::kit::entry::teller);
        $crate::__tick_run!($crate::kit::tick::solo::Kit, $crate::kit::Segment<Node>, $p, $b, $a)
    }};
    ($p:ident [] $a:tt) => {{
        let __own: State<::std::string::String> = state($p.first());
        $crate::__segment_rich!($p [__own] $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __slider_rich {
    ($p:ident [$b:expr] $a:tt) => {{
        let __bound = $b;
        $crate::__tick_run!($crate::kit::slide::Kit, $crate::kit::Slider<Node>, $p,
            move || $crate::kit::slide::read(&__bound.get()),
            move |__new| if let ::core::option::Option::Some(__new) = $crate::kit::slide::write(__new) { __bound.set(__new) }, $a)
    }};
    ($p:ident [] $a:tt) => {{
        let __own: State<f64> = state($crate::kit::slide::first(&$p));
        $crate::__tick_run!($crate::kit::slide::Kit, $crate::kit::Slider<Node>, $p, __own, $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __range_rich {
    ($p:ident [$b:expr] $a:tt) => {{
        let (__low, __high) = $b;
        $crate::__tick_run!($crate::kit::span::Kit, $crate::kit::Range<Node>, $p,
            move || ::std::vec![$crate::kit::slide::read(&__low.get()), $crate::kit::slide::read(&__high.get())],
            move |__new: ::std::vec::Vec<f64>| {
                if let ::core::option::Option::Some(__new) = __new.first().and_then(|__new| $crate::kit::slide::write(*__new)) { __low.set(__new) }
                if let ::core::option::Option::Some(__new) = __new.last().and_then(|__new| $crate::kit::slide::write(*__new)) { __high.set(__new) }
            }, $a)
    }};
    ($p:ident [] $a:tt) => {{
        let __own: State<::std::vec::Vec<f64>> = state($crate::kit::span::first(&$p));
        $crate::__tick_run!($crate::kit::span::Kit, $crate::kit::Range<Node>, $p, __own, $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __stars_rich {
    ($p:ident [$b:expr] $a:tt) => {{
        let __bound = $b;
        $crate::__tick_run!($crate::kit::rate::Kit, $crate::kit::Stars<Node>, $p,
            move || $crate::kit::slide::read(&__bound.get()),
            move |__new| if let ::core::option::Option::Some(__new) = $crate::kit::slide::write(__new) { __bound.set(__new) }, $a)
    }};
    ($p:ident [] $a:tt) => {{
        let (__score, __still) = ($p.first(), $p.shows());
        let __own: State<f64> = state(__score);
        $crate::__tick_run!($crate::kit::rate::Kit, $crate::kit::Stars<Node>, $p,
            move || if __still { __score } else { __own.get() },
            move |__new| __own.set(__new), $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_bar {
    ([] $kind:ident $light:ident $rich:ident $($n:tt)*) => { $crate::$light!($($n)*) };
    ([hint $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([min $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([max $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([step $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([gap $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([prefix $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([suffix $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([input_class $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([label_class $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([value_class $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([hint_class $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([(marks) $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([(novalue) $($o:tt)*] range $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] range $($n)*) };
    ([max $($o:tt)*] stars $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] stars $($n)*) };
    ([text $($o:tt)*] stars $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] stars $($n)*) };
    ([star_class $($o:tt)*] stars $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] stars $($n)*) };
    ([readonly $($o:tt)*] stars $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] stars $($n)*) };
    ([(readonly) $($o:tt)*] stars $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] stars $($n)*) };
    ([($(soft)? $(outline)? $(ghost)? $(dashed)? $(full)?) $($o:tt)*] stars $light:ident $rich:ident $($n:tt)*) => { $crate::$rich!($($n)*) };
    ([label $($o:tt)*] $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] $($n)*) };
    ([value $($o:tt)*] $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] $($n)*) };
    ([name $($o:tt)*] $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] $($n)*) };
    ([disabled $($o:tt)*] $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] $($n)*) };
    ([look $($o:tt)*] $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] $($n)*) };
    ([options $($o:tt)*] segment $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] segment $($n)*) };
    ([item_class $($o:tt)*] segment $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] segment $($n)*) };
    ([hint $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([min $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([max $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([step $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([suffix $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([input_class $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([label_class $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([value_class $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([hint_class $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([(marks) $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([(novalue) $($o:tt)*] slider $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] slider $($n)*) };
    ([($(full)? $(disabled)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(dashed)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_bar!([$($o)*] $($n)*) };
    ([$($o:tt)+] $kind:ident $light:ident $rich:ident $($n:tt)*) => { $crate::$rich!($($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __switch_rich {
    ($p:ident [$b:expr] $a:tt) => {{
        $crate::__wear_theme!($p [$b] |__chosen, __dark| __dark, |__new| if __new { theme::Theme::Dark } else { theme::Theme::Light }, $crate::kit::tick::ticker);
        $crate::__tick_run!($crate::kit::tick::one::Kit, $crate::kit::Switch<Node>, $p, $b, $a)
    }};
    ($p:ident [] $a:tt) => {{
        let __own: State<bool> = state($p.on());
        $crate::__switch_rich!($p [__own] $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __wear_theme {
    ($p:ident [$value:expr] |$chosen:ident, $dark:ident| $now:expr, |$new:ident| $next:expr, $tell:path) => {
        if let ::core::option::Option::Some(__motion) = $p.wears() {
            let (__mark, __value, __told) = (uid(), $value, $p.change.take());
            let __from = __mark.clone();
            effect_with_cleanup((), move || {
                let __watch = theme::watch(move |$chosen, $dark| {
                    let _ = ($chosen, $dark);
                    let __now = $now;
                    if __value.get() != __now {
                        __value.set(__now);
                    }
                });
                move || __watch.stop()
            });
            $p.theme = ::core::option::Option::Some(__mark);
            $p.change = ::core::option::Option::Some($tell(move |$new| {
                if let ::core::option::Option::Some(__told) = &__told {
                    __told(::core::clone::Clone::clone(&$new));
                }
                theme::set_from($next, &__from, theme::Motion::named(&__motion));
            }));
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_new {
    ([] $light:ident $rich:ident $($n:tt)*) => { $crate::$light!($($n)*) };
    ([label $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([hint $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([value $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([checked $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([name $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([track_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([thumb_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([label_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([hint_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([($(disabled)? $(checked)? $(icons)? $(left)? $(right)? $(full)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_new!([$($o)*] $($n)*) };
    ([$($o:tt)+] $light:ident $rich:ident $($n:tt)*) => { $crate::$rich!($($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __check_light {
    ($p:ident [$b:expr] [$($a:tt)*]) => { $crate::__check!($p [checked: $b.get(), onclick: move |__e: Event| $b.set(__e.checked), $($a)*]) };
    ($p:ident [] [$($a:tt)*]) => { $crate::__check!($p [checked: $p.on(), $($a)*]) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __check_rich {
    ($p:ident [$b:expr] $a:tt) => { $crate::__tick_run!($crate::kit::tick::one::Kit, $crate::kit::Check<Node>, $p, $b, $a) };
    ($p:ident [] $a:tt) => {{
        let __own: State<bool> = state($p.on());
        $crate::__tick_run!($crate::kit::tick::one::Kit, $crate::kit::Check<Node>, $p, __own, $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __checkgroup_rich {
    ($p:ident [$b:expr] $a:tt) => { $crate::__tick_run!($crate::kit::tick::group::Kit, $crate::kit::CheckGroup<Node>, $p, $b, $a) };
    ($p:ident [] $a:tt) => {{
        let __own: State<::std::vec::Vec<::std::string::String>> = state($crate::kit::tick::group::Kit::start(&mut $p));
        $crate::__tick_run!($crate::kit::tick::group::Kit, $crate::kit::CheckGroup<Node>, $p, __own, $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tick_run {
    ($Kit:ty, $Props:ty, $p:expr, $value:expr, $a:tt) => {{
        let __held = $value;
        $crate::__tick_run!($Kit, $Props, $p, move || __held.get(), move |__new| __held.set(__new), $a)
    }};
    ($Kit:ty, $Props:ty, $p:expr, $read:expr, $write:expr, [$($a:tt)*]) => {{
        let (__attrs, _) = $crate::__pk_split!([$($a)*], ["-"]);
        $crate::__tick_run!(@with $Kit, $Props, $p, $read, $write, __attrs)
    }};
    (@with $Kit:ty, $Props:ty, $p:expr, $read:expr, $write:expr, $attrs:expr $(, $ask:ident)?) => {{
        type __Kit = $Kit;
        type __Value = <__Kit as $crate::kit::tick::Engine>::Value;
        struct __Run {
            kit: __Kit,
            mind: State<$crate::kit::tick::Mind>,
            read: ::std::boxed::Box<dyn ::core::ops::Fn() -> __Value>,
            write: ::std::boxed::Box<dyn ::core::ops::Fn(__Value)>,
        }
        $($crate::__film_guest!($ask);)?
        fn __go(run: &::std::rc::Rc<__Run>, act: &$crate::kit::tick::Act, press: &$crate::kit::tick::Press) {
            use $crate::kit::tick::Engine as _;
            let (__before, __value) = (run.mind.get(), (run.read)());
            let mut __mind = __before.clone();
            let __deeds = run.kit.act(&mut __mind, &__value, act, press);
            if __mind != __before {
                run.mind.set(__mind);
            }
            if let ::core::option::Option::Some(__new) = __deeds.value.filter(|__new| *__new != __value) {
                (run.write)(__new);
            }
            if let ::core::option::Option::Some(__tone) = __deeds.tone {
                let (__haptic, __sound) = run.kit.feels();
                if __haptic {
                    vibrate::pulse(12);
                }
                if __sound {
                    audio::play(&audio::Tone { frequency: __tone, milliseconds: 45, volume: 0.08, ..::core::default::Default::default() });
                }
            }
            for __call in __deeds.calls {
                __call();
            }
            $($crate::$ask!(run __deeds.ask);)?
            if let ::core::option::Option::Some(__bring) = __deeds.bring {
                let __still = window::scroll();
                page::scroll_into_view(&__bring, page::Scroll::Instant);
                page::scroll_to(__still.x, __still.y, page::Scroll::Instant);
            }
            if let ::core::option::Option::Some(__hold) = __deeds.hold {
                page::focus(&__hold);
            }
            if let ::core::option::Option::Some(__focus) = __deeds.focus {
                timer::after(0, move || page::focus(&__focus));
            }
            for (__wait, __act) in __deeds.later {
                let __later = ::std::rc::Rc::clone(run);
                timer::after(__wait, move || __go(&__later, &__act, &::core::default::Default::default()));
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &[::otttter::Attr]) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    let __tap = $crate::__film_guest!(__act __e $($ask)?);
                    __go(&__mine, &__act, &$crate::kit::tick::Press { key: __e.key, value: __e.value, data: __e.data, checked: __e.checked, shift: __e.shift, alt: __e.alt, command: __e.ctrl || __e.meta, button: __e.button, buttons: __e.buttons, page: (__e.page_x, __e.page_y), offset: (__e.offset_x, __e.offset_y), delta: __e.delta_y, scroll: __e.scroll_top, tap: __tap });
                })) });
            }
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if part.main {
                __made = $crate::__pk_merge!(__made, own.to_vec());
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __draw(p: $Props, read: ::std::boxed::Box<dyn ::core::ops::Fn() -> __Value>, write: ::std::boxed::Box<dyn ::core::ops::Fn(__Value)>, own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            use $crate::kit::tick::Engine as _;
            let __uid = uid();
            let __mind: State<$crate::kit::tick::Mind> = state($crate::kit::tick::Mind::default());
            let (__kit, __slots) = __Kit::new(p, &__uid);
            let (__now, __seen) = (read(), __mind.get());
            let __keys = __kit.hotkeys();
            let __name = __kit.remember();
            let __saved = __kit.save(&__seen, &__now);
            let __part = __kit.draw(&__seen, &__now, __slots);
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mind: __mind, read, write });
            if !__keys.is_empty() {
                let __newest = keep(::std::rc::Rc::clone(&__run));
                __newest.set(::std::rc::Rc::clone(&__run));
                for (__combo, __act) in __keys {
                    hotkey(&__combo, move || __go(&__newest.get(), &__act, &::core::default::Default::default()));
                }
            }
            if let ::core::option::Option::Some(__name) = __name {
                let (__read, __mine) = (keep(false), ::std::rc::Rc::clone(&__run));
                effect(__saved.clone(), move || {
                    if __read.get() {
                        return storage::local::set(&__name, &__saved);
                    }
                    __read.set(true);
                    if let ::core::option::Option::Some(__text) = storage::local::get(&__name) {
                        let mut __told = __mine.mind.get();
                        let __before = __told.clone();
                        let __kept = __mine.kit.load(&mut __told, &__text);
                        if __told != __before {
                            __mine.mind.set(__told);
                        }
                        if __kept != (__mine.read)() {
                            (__mine.write)(__kept);
                        }
                    }
                });
            }
            $($crate::__film_guest!(@wake __run __seen __now $ask);)?
            __node(__part, &__run, &own)
        }
        __draw($p, ::std::boxed::Box::new($read), ::std::boxed::Box::new($write), $attrs)
    }};
}
