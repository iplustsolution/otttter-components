pub mod draw;
pub mod live;
pub mod row;
pub mod words;

pub use live::{Deed, Kit, Mood};
pub use row::{poppage, poprow, popstep, PopNote, PopPage, PopPages, PopRow, PopRows, PopSlots, PopStep, PopSteps};
pub use words::PopWords;

use super::pop_css as css;
use super::{part, Kid, Part};
use crate::kit::cx;
use crate::kit::entry::Tell;
use crate::kit::list::RowTell;
use crate::kit::many::Listed;
use crate::kit::overlay::button_look;
use crate::kit::sect::{Bell, Run};
use crate::{icons, Color, Num, Radius, Strs, Variant, Visual};
use draw::{act, draw as mark, press, View};
use live::Kind;
use words::{Speech, Word};

const WRAP: &str = "relative inline-flex max-w-full [anchor-scope:--ot,--ot-po] [anchor-name:--ot]";
const SHELL: &str = "ot-po [--po-d:0%] dark:[--po-d:100%]";
const SKINS: [&str; 7] = ["frost", "night", "neon", "aurora", "paper", "terminal", "crystal"];
const SIDES: [&str; 4] = ["top", "bottom", "left", "right"];
const TARGETS: [&str; 4] = ["email", "whatsapp", "x", "telegram"];

type PopSpot = (usize, Bell<usize>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopLength(pub String);

impl PopLength {
    fn write(&self) -> Option<String> {
        let text = self.0.trim();
        let split = text.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(text.len());
        let (number, unit) = text.split_at(split);
        let value: f64 = number.parse().ok()?;
        let unit = if unit.is_empty() { "px" } else { unit };
        ["px", "rem", "em", "ch", "%", "vw", "dvh", "vh"].contains(&unit).then(|| format!("{}{unit}", live::write(value.min(9_999.0))))
    }
}

impl From<&str> for PopLength {
    fn from(text: &str) -> PopLength {
        PopLength(text.into())
    }
}

impl From<String> for PopLength {
    fn from(text: String) -> PopLength {
        PopLength(text)
    }
}

impl From<i32> for PopLength {
    fn from(value: i32) -> PopLength {
        PopLength(value.to_string())
    }
}

impl From<usize> for PopLength {
    fn from(value: usize) -> PopLength {
        PopLength(value.to_string())
    }
}

impl From<f64> for PopLength {
    fn from(value: f64) -> PopLength {
        PopLength(live::write(value))
    }
}

props! {
    Pop [
        "top", "bottom", "left", "right", "start", "end", "center", "auto", "plain",
        "no_arrow", "matched", "fit", "modal", "sheet", "persistent", "spotlight", "outside", "hover", "inline", "close", "stay", "loading", "busy", "flush",
        "feedback", "calc", "emojis",
        "frost", "night", "neon", "aurora", "paper", "terminal", "crystal"
    ] {
        label: String,
        trigger: N,
        title: String,
        icon: Visual,
        trigger_class: String,
        panel_class: String,
        text: String,
        badge: String,
        emblem: Visual,
        width: PopLength,
        height: PopLength,
        offset: PopLength,
        wait: Num,
        footer: N,
        note: String,
        yes: String,
        no: String,
        done: String,
        failed: String,
        rows: PopRows,
        pages: PopPages,
        steps: PopSteps,
        share: String,
        targets: Strs,
        rename: String,
        link: String,
        reactions: Strs,
        colors: Strs,
        filter: Strs,
        columns: Strs,
        slots: PopSlots,
        value: Strs,
        placeholder: String,
        remember: String,
        lang: String,
        words: PopWords,
        at: PopSpot,
        onopen: Run,
        onclose: Tell,
        onyes: Run,
        onno: Run,
        onretry: Run,
        onpick: Tell,
        onsave: Tell,
        onsend: Bell<PopNote>,
        onfilter: Listed,
        onrow: RowTell,
        onstep: Bell<usize>,
    }
}

pub struct Setting {
    pub named: bool,
    pub asks: bool,
    pub items: bool,
}

fn colored(class: &str, solid: bool) -> String {
    class
        .split_whitespace()
        .filter(|word| {
            let name = word.rsplit(':').next().unwrap_or(word).trim_start_matches('!');
            let fill = name.starts_with("bg-") && !["bg-gradient", "bg-linear", "bg-radial", "bg-conic", "bg-[url", "bg-clip", "bg-none", "bg-cover", "bg-center"].iter().any(|odd| name.starts_with(odd));
            let line = name.strip_prefix("border-").is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()) && !["x", "y", "t", "b", "l", "r", "s", "e", "dashed", "dotted", "double", "none", "solid", "collapse", "separate"].contains(&rest.split('-').next().unwrap_or(rest)));
            fill || (line && !solid)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl<N> Pop<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn wrap_classes(&self) -> String {
        self.look.finish(WRAP)
    }

    pub fn trigger_classes(&self) -> String {
        button_look(&self.look, None, Variant::Outline, self.trigger_class.as_deref())
    }

    pub fn native(&self) -> bool {
        !self.has("hover") && !self.has("inline")
    }

    pub fn haspopup(&self) -> Option<&'static str> {
        (!self.has("hover")).then_some("dialog")
    }

    pub fn kind(&self) -> Kind {
        match () {
            () if self.steps.is_some() => Kind::Tour,
            () if self.share.is_some() => Kind::Share,
            () if self.has("feedback") => Kind::Feedback,
            () if self.rename.is_some() => Kind::Rename,
            () if self.link.is_some() => Kind::Link,
            () if self.has("calc") => Kind::Calc,
            () if self.has("emojis") || self.reactions.is_some() || self.colors.is_some() => Kind::Pick,
            () if self.filter.is_some() => Kind::Filter,
            () if self.columns.is_some() => Kind::Columns,
            () if self.slots.is_some() => Kind::Slots,
            () => Kind::None,
        }
    }

    pub fn kit(&mut self, id: &str) -> Kit {
        let kind = self.kind();
        let given = [&self.rename, &self.link].into_iter().flatten().next().cloned();
        let value = self.value.take().unwrap_or_default().0;
        let options = [&self.reactions, &self.colors, &self.filter, &self.columns].into_iter().flatten().next().cloned().unwrap_or_default().0;
        Kit {
            id: id.into(),
            kind,
            back: format!("{id}-trigger"),
            open: None,
            persistent: self.has("persistent"),
            remember: self.remember.clone(),
            given: given.unwrap_or_else(|| if kind == Kind::Calc { value.first().cloned().unwrap_or_default() } else { String::new() }),
            chosen: if kind == Kind::Columns && value.is_empty() { options.clone() } else { value },
            options,
            days: self.slots.clone().unwrap_or_default().0,
            enters: (kind == Kind::Tour || self.has("modal")).then(|| self.enters(id)),
            aims: self.steps.iter().flat_map(|steps| &steps.0).map(|step| step.aim().map(Into::into)).collect(),
            at: self.at.take(),
            holds: self.rows.iter().flat_map(|rows| &rows.0).chain(self.pages.iter().flat_map(|pages| &pages.0).flat_map(|page| &page.rows)).map(|row| (row.name(), row.hold.clone(), row.run.clone())).collect(),
            onopen: self.onopen.take(),
            onclose: self.onclose.take(),
            onyes: self.onyes.take(),
            onno: self.onno.take(),
            onretry: self.onretry.take(),
            onpick: self.onpick.take(),
            onsave: self.onsave.take(),
            onsend: self.onsend.take(),
            onfilter: self.onfilter.take(),
            onrow: self.onrow.take(),
            onstep: self.onstep.take(),
        }
    }

    pub fn enters(&self, id: &str) -> String {
        match self.kind() {
            Kind::Tour => format!("{id}-go"),
            Kind::Rename | Kind::Link | Kind::Calc => format!("{id}-field"),
            _ if self.has("modal") => format!("{id}-in"),
            _ => id.into(),
        }
    }

    fn head(&mut self, view: &mut View, id: &str) -> Option<Part<N>> {
        let closes = self.has("close");
        let rich = closes || self.text.is_some() || self.badge.is_some() || self.emblem.is_some();
        let title = self.title.take().map(|title| part("p", "ot-po-title").set("id", format!("{id}-title")).say(title));
        if !rich {
            return title.map(|title| part("div", "ot-po-h").add(title));
        }
        view.want("head");
        let tile = self.emblem.take().map(|icon| view.tile(icon, None));
        let text = self.text.take().map(|text| part("p", "ot-po-text").set("id", format!("{id}-text")).say(text));
        let badge = self.badge.take().map(|badge| {
            view.want("rows");
            part("span", "ot-po-flag").say(badge)
        });
        let close = closes.then(|| view.shuts(press("ot-po-ib ot-po-x", Deed::Quit("button")), true).set("aria-label", view.say.say(Word::Close)).add(mark(icons::x())));
        Some(part("div", "ot-po-h").set("data-rich", "").all(tile).add(part("div", "ot-po-words").all(title).all(text)).all(badge).all(close))
    }

    fn foot(&mut self, view: &mut View) -> Option<Part<N>> {
        let (own, note, no, yes) = (self.footer.take(), self.note.take(), self.no.take(), self.yes.take());
        if own.is_none() && note.is_none() && no.is_none() && yes.is_none() {
            return None;
        }
        view.want("foot");
        view.want("btn");
        let busy = self.has("busy");
        let last = format!("{}-last", view.kit.id);
        let no = no.map(|text| view.shuts(press("ot-po-btn", Deed::No), true).when(yes.is_none(), "id", &last).say(text));
        let yes = yes.map(|text| {
            let button = view.shuts(press("ot-po-btn", Deed::Yes), !self.has("stay") && !busy).set("id", last).set("data-main", "");
            let button = if busy { button.set("aria-disabled", "true").set("data-busy", "").add(part("i", "").set("aria-hidden", "true")) } else { button };
            button.add(part("span", "").say(text))
        });
        let note = note.map(|text| part("span", "ot-po-tally").say(text));
        Some(part("div", "ot-po-f").all(note).all(own.map(Kid::Own)).all(no).all(yes))
    }

    fn padded(&self) -> Option<f64> {
        self.panel_class.as_deref()?.split_whitespace().filter_map(|word| word.strip_prefix("p-")?.parse().ok()).next_back()
    }

    fn sided(&self) -> bool {
        let theirs = self.panel_class.as_deref().unwrap_or_default();
        theirs.split_whitespace().any(|word| ["px-", "py-", "pt-", "pb-", "pl-", "pr-", "p-["].iter().any(|start| word.starts_with(start)))
    }

    fn own_rules(&self, id: &str) -> String {
        let mut out = String::new();
        let mut rule = |on: &str, name: &str, length: &Option<PopLength>| {
            if let Some(length) = length.as_ref().and_then(PopLength::write) {
                out.push_str(&format!("[id=\"{id}\"]{on}{{{name}:{length}}}"));
            }
        };
        rule(".ot-po", "--po-o", &self.offset);
        rule(".ot-po", "--po-w", &self.width);
        rule(".ot-po", "--po-tall", &self.height);
        if let Some(pad) = self.padded() {
            out.push_str(&format!("[id=\"{id}\"].ot-po{{--po-pad:{}rem}}", live::write(pad / 4.0)));
        }
        if let Some(wait) = self.wait {
            out.push_str(&format!("[id=\"{id}\"].ot-po{{--po-wait:{}ms}}", live::write(wait.get().clamp(0.0, 5_000.0).round())));
        }
        out
    }
}

impl<N: From<String>> Pop<N> {
    pub fn draw(mut self, kit: &Kit, mood: &Mood, trigger: Option<N>, setting: &Setting) -> Part<N> {
        let id = kit.id.clone();
        let speech = Speech { lang: self.lang.take(), own: self.words.take().unwrap_or_default() };
        let (hover, inline, modal, sheet) = (self.has("hover"), self.has("inline"), self.has("modal"), self.has("sheet"));
        let tour = kit.kind == Kind::Tour;
        let bound = kit.open.is_some();
        let native = !bound && !hover && !inline;
        let mut view = View { kit, mood, say: &speech, native, wants: Vec::new(), hues: Vec::new() };
        let tint = self.look.color.filter(|color| *color != Color::Default && !self.has("plain"));
        let main = view.hue(self.look.color.unwrap_or_default());
        let own = self.own_rules(&id);
        let titled = self.title.is_some() || tour || mood.page.is_some();
        let told = self.text.is_some() && mood.page.is_none();
        let steps = self.steps.take().unwrap_or_default().0;
        let step = steps.get(kit.step(mood));
        let aim = step.and_then(PopStep::aim).map(str::to_string);
        let pages = self.pages.take().map(|pages| pages.0).unwrap_or_default();
        let paged = !pages.is_empty();
        let turned = mood.page.as_ref().and_then(|now| pages.iter().find(|page| page.id == *now)).cloned();
        let head = match &turned {
            Some(page) => Some(view.turned(page)),
            None if tour => None,
            None => self.head(&mut view, &id),
        };
        let (own_foot, busy) = (self.yes.is_some() || self.no.is_some(), self.has("busy"));
        let foot = if tour || turned.is_some() { None } else { self.foot(&mut view) };
        let placeholder = self.placeholder.take();
        let kids = std::mem::take(&mut self.kids);
        let mut inner: Vec<Part<N>> = Vec::new();
        let alone = [&self.done, &self.failed].iter().any(|state| state.is_some()) || self.has("loading");
        if let Some(text) = self.failed.take() {
            inner.push(view.state("bad", &text, kit.onretry.is_some()));
        } else if let Some(text) = self.done.take() {
            inner.push(view.state("good", &text, false));
        } else if self.has("loading") {
            inner.push(view.bones());
        } else {
            let title = self.label.clone().unwrap_or_default();
            let made = match kit.kind {
                Kind::Tour => {
                    inner.extend(view.tour(&steps));
                    None
                }
                Kind::Share => {
                    let targets = self.targets.take().map_or_else(|| TARGETS.iter().map(ToString::to_string).collect(), |all| all.0);
                    Some(view.share(&self.share.take().unwrap_or_default(), &targets, &title))
                }
                Kind::Feedback => Some(view.feedback(placeholder)),
                Kind::Rename | Kind::Link => Some(view.rename(placeholder)),
                Kind::Calc => Some(view.calc()),
                Kind::Pick if self.reactions.is_some() => Some(view.picks("reactions")),
                Kind::Pick if self.colors.is_some() => Some(view.picks("colors")),
                Kind::Pick => Some(view.emojis()),
                Kind::Filter => Some(view.filter()),
                Kind::Columns => Some(view.columns()),
                Kind::Slots => Some(view.slots()),
                Kind::None => None,
            };
            inner.extend(made);
            let rows = self.rows.take().map(|rows| rows.0);
            match (&turned, rows) {
                (Some(page), _) => inner.push(view.leaf(&page.id, &page.rows)),
                (None, Some(rows)) if paged => inner.push(view.leaf("", &rows)),
                (None, Some(rows)) => inner.push(view.rows(&rows)),
                (None, None) => {}
            }
        }
        let body = part("div", "ot-po-b").when(alone && self.has("loading"), "aria-busy", "true").all(inner);
        let body = if alone || turned.is_some() { body } else { body.all(kids.into_iter().map(Kid::Own)) };
        let sided = self.sided();
        let theirs = self.panel_class.take().unwrap_or_default();
        let skin = SKINS.into_iter().find(|skin| self.has(skin));
        let arrow = !self.has("no_arrow") && !(tour && aim.is_none()) && !(inline && trigger.is_none());
        let end = modal && !inline;
        if modal || sheet || tour {
            view.want("modal");
        }
        let takes = !setting.asks && native && kit.kind == Kind::None;
        let last = foot.as_ref().filter(|_| own_foot && !busy).map_or_else(|| format!("{id}-end"), |_| format!("{id}-last"));
        let inside = part("div", cx(&["ot-po-p", &theirs])).when(end, "id", &format!("{id}-in")).when(end, "tabindex", "-1").when(end && takes, "autofocus", "").all(head).add(body).all(foot);
        let point = |class: &str, solid: bool| arrow.then(|| part("i", cx(&[class, &colored(&theirs, solid)])).set("aria-hidden", "true"));
        let blocks = (modal || self.has("outside") || self.has("spotlight")) && !inline && !hover;
        let shade = blocks.then(|| {
            view.want("modal");
            let clear = !modal;
            let base = if kit.persistent { part("i", "ot-po-shade") } else { view.shuts(press("ot-po-shade", Deed::Quit("outside")), true).set("tabindex", "-1") };
            base.set("aria-hidden", "true").when(clear, "data-clear", "")
        });
        let hole = ((self.has("spotlight") || tour) && !inline).then(|| part("i", "ot-po-hole").set("aria-hidden", "true"));
        let edge = |to: String| end.then(|| part("span", "ot-po-edge").set("tabindex", "0").on("focus", act(Deed::Edge(to))));
        let stop = end.then(|| part("span", "ot-po-edge").set("id", format!("{id}-end")).set("tabindex", "-1"));
        let marks = (bound && (kit.onopen.is_some() || modal || tour || paged)) || native && (paged || kit.onopen.is_some() || kit.onclose.is_some() || matches!(kit.kind, Kind::Tour | Kind::Rename | Kind::Link | Kind::Feedback | Kind::Share));
        let signal = |class: &str, deed: Deed| marks.then(|| part("i", class).set("aria-hidden", "true").on("animationstart", act(deed)));
        let shown = kit.shown(mood);
        let side = step.and_then(|step| step.side).or_else(|| SIDES.into_iter().find(|side| self.has(side))).unwrap_or(if self.has("auto") { "auto" } else { "bottom" });
        let align = ["start", "end"].into_iter().find(|align| self.has(align) && side != "auto");
        let wakes = native && !setting.asks && !setting.items && matches!(kit.kind, Kind::None | Kind::Filter | Kind::Columns | Kind::Slots) && !end;
        let keyed = tour || (kit.onclose.is_some() && native) || (bound && !kit.persistent) || hover;
        let mut panel = part("div", SHELL)
            .set("id", id.clone())
            .when(native, "popover", if kit.persistent || tour { "manual" } else { "auto" })
            .set("role", if hover || inline { "group" } else { "dialog" })
            .when(end, "aria-modal", "true")
            .put("aria-labelledby", if titled { Some(format!("{id}-title")) } else { (!setting.named && !inline).then(|| kit.back.clone()) })
            .when(told, "aria-describedby", &format!("{id}-text"))
            .set("tabindex", "-1")
            .when(wakes, "autofocus", "")
            .set("data-side", side)
            .put("data-align", align.map(Into::into))
            .set("data-size", self.look.pick(["xs", "sm", "md", "lg", "xl"]))
            .put("data-round", self.look.radius.map(|radius: Radius| radius.name().to_string()))
            .set("data-hue", main)
            .when(tint.is_some(), "data-tint", "")
            .put("data-skin", skin.map(Into::into))
            .put("data-kind", self.kind_name(kit.kind).map(Into::into))
            .when(self.has("matched"), "data-match", "")
            .when(self.has("fit"), "data-fit", "")
            .when(self.has("flush"), "data-flush", "")
            .when(sided, "data-pad", "")
            .when(modal, "data-modal", "")
            .when(modal || sheet, "data-sheet", "")
            .when(hover, "data-hover", "")
            .when(inline, "data-inline", "")
            .when(mood.away, "data-away", "")
            .when(bound, "data-open", if shown { "true" } else { "false" })
            .when(bound && !shown, "inert", "");
        if keyed && !hover {
            panel = panel.on("keydown", act(Deed::Key));
        }
        if mood.live && native {
            panel = panel.key(format!("{id}-{}", mood.turn));
        }
        panel.main = true;
        let panel = panel
            .all(shade)
            .all(hole)
            .all(edge(last))
            .all(point("ot-po-a", false))
            .add(inside)
            .all(point("ot-po-a ot-po-n", true))
            .all(stop)
            .all(edge(format!("{id}-in")))
            .all(signal("ot-po-on", Deed::Opened))
            .all(signal("ot-po-off", Deed::Closed).filter(|_| native));
        let goes: String = id.chars().filter(char::is_ascii_alphanumeric).collect();
        let route = tour.then(|| {
            let rule = match &aim {
                Some(aim) => format!("[id=\"{aim}\"]:not(.ot-po){{anchor-name:--po-{goes};scroll-margin-block:38vh}}[id=\"{id}\"].ot-po,[id=\"{id}\"] .ot-po-hole{{position-anchor:--po-{goes}}}[id=\"{id}\"].ot-po{{--po-at:--po-{goes}}}"),
                None => format!("@supports(anchor-scope:--a){{[id=\"{id}\"].ot-po{{position-area:none;inset:0;margin:auto}}}}"),
            };
            part("style", "").say(rule)
        });
        let wrap = part("span", self.wrap_classes());
        let mut wrap = if inline { part("span", self.look.finish("ot-po-in-wrap relative inline-flex max-w-full flex-col items-center")).when(side == "top", "data-up", "") } else { wrap };
        if hover {
            wrap = wrap.set("data-po-hover", "").when(mood.hushed, "data-hush", "").on("pointerleave", act(Deed::Rest)).on("keydown", act(Deed::Key));
        }
        let sheet = css::sheet(&view.wants, &view.hues, &own, &css::Shape { side, aligned: align.is_some(), skin, hover, inline, tour });
        wrap.all(trigger.map(Kid::Own)).add(part("style", "").say(sheet)).all(route).add(panel)
    }

    fn kind_name(&self, kind: Kind) -> Option<&'static str> {
        Some(match kind {
            Kind::None => return None,
            Kind::Pick if self.reactions.is_some() => "reactions",
            Kind::Pick => "picks",
            Kind::Calc => "calc",
            Kind::Tour => "tour",
            _ => "own",
        })
    }
}

#[macro_export]
macro_rules! pop {
    (@view $p:ident $a:tt [$($b:expr)?] []) => { $crate::__pop!(@light $p $a [$($b)?]) };
    (@view $p:ident $a:tt [$($b:expr)?] $o:tt) => { $crate::__pop!(@live $p $a [$($b)?]) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start pop Pop; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start pop Pop; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pop {
    (@tie ()) => { ::core::option::Option::None };
    (@tie ($o:ident)) => { ::core::option::Option::Some(($o.get(), $crate::kit::tick::ticker(move |__on| $o.set(__on)))) };
    (@esc ()) => { || {} };
    (@esc ($o:ident)) => { move || $o.set(false) };
    (@nest $kids:expr) => {{
        fn __said(attrs: &[::otttter::Attr], name: &str) -> ::core::option::Option<::std::string::String> {
            attrs.iter().find(|attr| attr.name == name).and_then(::otttter::Attr::rendered).map(|(_, text)| text.to_string())
        }
        fn __walk(node: Node, ways: &mut ::std::vec::Vec<(::std::string::String, ::std::string::String)>, asks: &mut bool) -> Node {
            match node {
                Node::Element { tag, mut attrs, children } => {
                    if let (::core::option::Option::Some(to), ::core::option::Option::Some(id)) = (__said(&attrs, "popovertarget"), __said(&attrs, "id")) {
                        ways.push((to, id));
                    }
                    if __said(&attrs, "popover").is_some() {
                        let back = __said(&attrs, "id").and_then(|id| ways.iter().find(|(to, _)| *to == id).map(|(_, back)| back.clone()));
                        if let (::core::option::Option::Some(back), false) = (back, attrs.iter().any(|attr| attr.name == "keydown" || attr.name == "onkeydown")) {
                            attrs.push(::otttter::Attr { name: "keydown", value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |e: ::otttter::Event| {
                                if e.key == "Escape" {
                                    let back = back.clone();
                                    timer::after(20, move || page::focus(&back));
                                }
                            })) });
                        }
                        return Node::Element { tag, attrs, children };
                    }
                    *asks = *asks || __said(&attrs, "autofocus").is_some();
                    Node::Element { tag, attrs, children: children.into_iter().map(|child| __walk(child, ways, asks)).collect() }
                }
                Node::Fragment(nodes) => Node::Fragment(nodes.into_iter().map(|child| __walk(child, ways, asks)).collect()),
                other => other,
            }
        }
        let (mut __ways, mut __asks) = (::std::vec::Vec::new(), false);
        let __kids: ::std::vec::Vec<Node> = $kids.into_iter().map(|__kid| __walk(__kid, &mut __ways, &mut __asks)).collect();
        (__kids, __asks)
    }};
    (@patch $kids:expr, $kit:ident $native:ident ()) => {
        if $native { $crate::__patch!($kids, ["popovertarget": $kit.id.clone(), "popovertargetaction": "hide",]) } else { Node::from($kids) }
    };
    (@patch $kids:expr, $kit:ident $native:ident ($o:ident)) => {{
        let __after = $kit.back.clone();
        $crate::__patch!($kids, [onclick: move |_| { $o.set(false); page::focus(&__after); },])
    }};
    (@aim $p:ident $kit:ident $native:ident $t:ident $class:ident $first:ident $last:ident ($o:ident)) => {{
        let (__into, __quiet) = ($p.enters(&$kit.id), $first.is_some());
        $crate::__aim!($t, $class, [aria-haspopup: "dialog", aria-expanded: $o.get().to_string(), aria-controls: $kit.id.clone(),
            onclick: move |_| {
                let __on = !$o.get();
                $o.set(__on);
                if __on && !__quiet {
                    let __into = __into.clone();
                    timer::after(30, move || page::focus(&__into));
                }
            },
            onkeydown: move |__e: Event| match (__e.key.as_str(), &$first, &$last) {
                ("ArrowDown", ::core::option::Option::Some(__to), _) | ("ArrowUp", _, ::core::option::Option::Some(__to)) => page::focus(__to),
                ("Escape", ..) => $o.set(false),
                _ => {}
            },])
    }};
    (@aim $p:ident $kit:ident $native:ident $t:ident $class:ident $first:ident $last:ident ()) => {
        if !$native {
            $crate::__aim!($t, $class, [aria-controls: $kit.id.clone(),])
        } else if $first.is_none() {
            $crate::__aim!($t, $class, ["popovertarget": $kit.id.clone(), aria-haspopup: "dialog",])
        } else {
            $crate::__aim!($t, $class, ["popovertarget": $kit.id.clone(), aria-haspopup: "dialog",
                onkeydown: move |__e: Event| match (__e.key.as_str(), &$first, &$last) {
                    ("ArrowDown", ::core::option::Option::Some(__to), _) | ("ArrowUp", _, ::core::option::Option::Some(__to)) => page::focus(__to),
                    _ => {}
                },])
        }
    };
    (@dress $p:ident $kit:ident $a:tt $native:ident $o:tt) => {{
        if $p.trigger.is_none() && !$p.look.has("inline") {
            let __icon = $crate::__icon!($p.icon.take(), "inline-flex");
            let __label = $p.label.clone().unwrap_or_else(|| "Open".into());
            $p.trigger = ::core::option::Option::Some(button![class: $p.trigger_classes(), "type": "button", __icon, span![class: "truncate", __label]]);
        }
        let (__own, _) = $crate::__pk_split!($a, ["-"]);
        let __named = __own.iter().any(|__attr| (__attr.name == "aria-label" || __attr.name == "aria-labelledby") && __attr.rendered().is_some());
        let __kids: ::std::vec::Vec<Node> = ::std::mem::take(&mut $p.kids);
        let __bare = __kids.is_empty();
        let (__kids, __asks) = $crate::__pop!(@nest __kids);
        let (__kids, __ids) = $crate::__roving!(__kids, $kit.id.clone(), ::core::option::Option::None, $crate::__pop!(@esc $o));
        let (__first, __last) = (__ids.first().cloned(), __ids.last().cloned());
        let __items = __first.is_some();
        let __trigger = $p.trigger.take().map(|__t: Node| {
            let __class = if ::core::matches!(__t, Node::Text(_)) { $p.trigger_classes() } else { $crate::kit::overlay::PLAIN_TRIGGER.to_string() };
            let __t = $crate::__pop!(@aim $p $kit $native __t __class __first __last $o);
            $crate::__fill!(__t, [id: ::std::format!("{}-trigger", $kit.id),])
        });
        if let ::core::option::Option::Some(__back) = $crate::__id_in!(&__trigger) {
            $kit.back = __back;
        }
        if !__bare {
            $p.kids = ::std::vec![$crate::__pop!(@patch __kids, $kit $native $o)];
        }
        (__trigger, $crate::kit::pop::Setting { named: __named, asks: __asks, items: __items }, __own)
    }};
    (@raise $part:expr, $own:ident, $tell:ident) => {
        $crate::kit::alert::raise(
            $part,
            &mut |__bare| {
                let mut __attrs: ::std::vec::Vec<::otttter::Attr> = __bare.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                for (__event, __act) in __bare.acts {
                    let $crate::kit::tick::Act::Pop(__deed) = __act else { continue };
                    let __tell = ::core::clone::Clone::clone(&$tell);
                    __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                        __tell(&__deed, $crate::kit::pop::live::Poke { value: __e.value, key: __e.key, code: __e.code, command: __e.ctrl || __e.meta })
                    })) });
                }
                let mut __node = Node::element(__bare.tag, __attrs, __bare.kids);
                if __bare.main {
                    __node = $crate::__pk_merge!(__node, ::std::mem::take(&mut $own));
                }
                match __bare.key {
                    ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __node),
                    ::core::option::Option::None => __node,
                }
            },
            |__svg| markup(__svg),
        )
    };
    (@light $p:ident $a:tt []) => { $crate::__pop!(@easy $p $a ()) };
    (@light $p:ident $a:tt [$o:expr]) => {{
        let __o = $o;
        $crate::__pop!(@easy $p $a (__o))
    }};
    (@live $p:ident $a:tt []) => { $crate::__pop!(@full $p $a ()) };
    (@live $p:ident $a:tt [$o:expr]) => {{
        let __o = $o;
        $crate::__pop!(@full $p $a (__o))
    }};
    (@easy $p:ident $a:tt $o:tt) => {{
        let __uid = uid();
        let __name = $p.look.id_with("pop", &__uid);
        let mut __kit = $p.kit(&__name);
        __kit.open = $crate::__pop!(@tie $o);
        let __native = $p.native() && __kit.open.is_none();
        let (__trigger, __setting, mut __own) = $crate::__pop!(@dress $p __kit $a __native $o);
        let __part = $p.draw(&__kit, &::core::default::Default::default(), __trigger, &__setting);
        let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::pop::live::Deed, $crate::kit::pop::live::Poke)> = ::std::rc::Rc::new(move |__deed, __poke| {
            let __done = __kit.act(&mut ::core::default::Default::default(), __deed, &__poke);
            for __call in __done.calls {
                __call();
            }
            for __ask in __done.asks {
                if let $crate::kit::pop::live::Ask::Focus(__id) = __ask {
                    timer::after(0, move || page::focus(&__id));
                }
            }
        });
        $crate::__pop!(@raise __part, __own, __tell)
    }};
    (@full $p:ident $a:tt $o:tt) => {{
        struct __Run {
            kit: $crate::kit::pop::live::Kit,
            mood: State<$crate::kit::pop::live::Mood>,
        }
        type __Hub = ::std::rc::Rc<::std::cell::RefCell<::core::option::Option<::std::rc::Rc<__Run>>>>;
        fn __go(hub: &__Hub, deed: &$crate::kit::pop::live::Deed, poke: &$crate::kit::pop::live::Poke) {
            let ::core::option::Option::Some(run) = hub.borrow().clone() else { return };
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, deed, poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            for __call in __done.calls {
                __call();
            }
            for __ask in __done.asks {
                match __ask {
                    $crate::kit::pop::live::Ask::Focus(__id) => {
                        timer::after(20, move || page::focus(&__id));
                    }
                    $crate::kit::pop::live::Ask::Copy(__text) => {
                        let __hub = ::core::clone::Clone::clone(hub);
                        clipboard::write_then(&__text, move |__end| __go(&__hub, &$crate::kit::pop::live::Deed::Copied(__end.is_ok()), &::core::default::Default::default()));
                    }
                    $crate::kit::pop::live::Ask::Keep(__name, __text) => storage::local::set(&__name, &__text),
                    $crate::kit::pop::live::Ask::See(__id) => {
                        timer::after(20, move || page::scroll_into_view(&__id, page::Scroll::Smooth));
                    }
                }
            }
            for (__wait, __next) in __done.later {
                let __hub = ::core::clone::Clone::clone(hub);
                timer::after(__wait, move || __go(&__hub, &__next, &::core::default::Default::default()));
            }
        }
        let __uid = uid();
        let __name = $p.look.id_with("pop", &__uid);
        let __hub: __Hub = ::otttter::keep::<__Hub>(::core::default::Default::default()).get();
        let __mood: State<$crate::kit::pop::live::Mood> = state($crate::kit::pop::live::Mood::default());
        let mut __kit = $p.kit(&__name);
        __kit.open = $crate::__pop!(@tie $o);
        let __native = $p.native() && __kit.open.is_none();
        let (__trigger, __setting, mut __own) = $crate::__pop!(@dress $p __kit $a __native $o);
        let __saved = __kit.remember.clone();
        let __part = $p.draw(&__kit, &__mood.get(), __trigger, &__setting);
        *__hub.borrow_mut() = ::core::option::Option::Some(::std::rc::Rc::new(__Run { kit: __kit, mood: __mood }));
        let __mine = ::core::clone::Clone::clone(&__hub);
        effect((), move || __go(&__mine, &$crate::kit::pop::live::Deed::Wake(__saved.as_deref().and_then(storage::local::get)), &::core::default::Default::default()));
        let __tell: ::std::rc::Rc<dyn Fn(&$crate::kit::pop::live::Deed, $crate::kit::pop::live::Poke)> = ::std::rc::Rc::new(move |__deed, __poke| __go(&__hub, __deed, &__poke));
        $crate::__pop!(@raise __part, __own, __tell)
    }};
}
