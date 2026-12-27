pub mod art;

use super::{part, rule_css as css, Kid, Part};
use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::when::{tongue, Word};
use crate::kit::{cx, BORDER, MUTED};
use crate::{icons, Color, Num, Size, Variant, Visual};
use art::{color, ornament, Shape, ORNAMENTS, TILES, WHOLE};

const SPACE_Y: [&str; 5] = ["my-2", "my-4", "my-6", "my-8", "my-12"];
const SPACE_X: [&str; 5] = ["mx-1", "mx-2", "mx-3", "mx-4", "mx-6"];
const LINES: [&str; 9] = ["double", "groove", "inset", "hairline", "gradient", "glow", "crease", "ticket", "cut"];

props! {
    Divider [
        "vertical", "dotted", "thick", "strong", "fade", "start", "end",
        "double", "groove", "inset", "hairline", "gradient", "glow", "crease", "ticket", "cut", "wave", "zigzag", "scallop", "rope", "film", "barcode", "ruler", "pulse", "dots", "diamonds", "stars", "stitch",
        "cross", "chevrons", "brush", "sketch", "beam", "flow", "draw", "short", "middle", "bleed", "over", "under", "pill", "box", "badge", "unread", "sticky", "reading", "decorative", "auto", "upright", "open",
        "ornament", "asterism", "up", "flip", "live"
    ] {
        line_class: String,
        label_class: String,
        icon: Visual,
        count: Num,
        date: String,
        today: String,
        lang: String,
        start_text: String,
        end_text: String,
        value: Num,
        thickness: Num,
        above: Num,
        below: Num,
        height: Num,
        out: Num,
        top: Num,
        layers: Num,
        fade: String,
        ornament: String,
        shape: String,
        from: String,
        to: String,
        page: String,
        label: String,
        name: String,
        body: Vec<N>,
        between: Vec<N>,
    }
}

fn whole(number: Option<Num>, low: f64, high: f64) -> Option<String> {
    number.map(|number| number.get()).filter(|number| number.is_finite()).map(|number| format!("{}", (number.clamp(low, high) * 100.0).round() / 100.0))
}

pub fn spoken(date: &str, today: Option<&str>, lang: Option<&str>) -> (String, Option<String>) {
    let words = tongue(lang);
    let today = today.and_then(Date::parse);
    let Some(day) = Date::parse(date) else { return (date.to_string(), None) };
    let away = today.map(|today| today.days() - day.days());
    let text = match away {
        Some(0) => words.word(Word::Today).to_string(),
        Some(1) => words.word(Word::Yesterday).to_string(),
        Some(2..=6) => words.day(day.weekday()).to_string(),
        _ => {
            let year = today.map_or(true, |today| today.year != day.year);
            words.write(day, match (words.order, year) {
                ("mdy", true) => "mmmm d, yyyy",
                ("mdy", false) => "mmmm d",
                ("ymd", true) => "yyyy-mm-dd",
                ("ymd", false) => "mmmm d",
                (_, true) => "d mmmm yyyy",
                (_, false) => "dddd, d mmmm",
            })
        }
    };
    (text, Some(day.to_string()))
}

impl<N> Divider<N> {
    pub fn vertical(&self) -> bool {
        self.look.has("vertical")
    }

    fn style(&self) -> &'static str {
        if self.look.variant == Some(Variant::Dashed) {
            "border-dashed"
        } else if self.look.has("dotted") {
            "border-dotted"
        } else {
            ""
        }
    }

    fn color(&self) -> &'static str {
        let strong = self.look.has("strong");
        match (self.look.color, strong) {
            (Some(Color::Default) | None, false) => BORDER,
            (Some(Color::Default) | None, true) => "border-stone-900/40 dark:border-white/40",
            (Some(color), false) => color.tone().line_soft,
            (Some(color), true) => color.tone().line,
        }
    }

    fn fade_color(&self) -> &'static str {
        match self.look.color {
            Some(Color::Default) | None => "text-stone-900/20 dark:text-white/25",
            Some(color) => color.tone().text,
        }
    }

    pub fn line_alone(&self) -> String {
        let look = &self.look;
        let fade = look.has("fade");
        let thick = look.has("thick");
        let base = if self.vertical() {
            if fade {
                cx(&["min-h-4 shrink-0 self-stretch border-0 bg-gradient-to-b from-transparent via-current to-transparent", if thick { "w-0.5" } else { "w-px" }, self.fade_color(), look.pick(SPACE_X)])
            } else {
                cx(&["min-h-4 shrink-0 self-stretch border-0", if thick { "border-l-2" } else { "border-l" }, self.style(), self.color(), look.pick(SPACE_X)])
            }
        } else if fade {
            cx(&["w-full shrink-0 border-0 bg-gradient-to-r from-transparent via-current to-transparent", if thick { "h-0.5" } else { "h-px" }, self.fade_color(), look.pick(SPACE_Y)])
        } else {
            cx(&["w-full shrink-0 border-0", if thick { "border-t-2" } else { "border-t" }, self.style(), self.color(), look.pick(SPACE_Y)])
        };
        crate::tw(&look.finish(&base), self.line_class.as_deref())
    }

    pub fn row_class(&self) -> String {
        let look = &self.look;
        if self.vertical() {
            look.finish(&cx(&["flex min-h-8 shrink-0 flex-col items-center gap-2 self-stretch text-xs font-medium", look.pick(SPACE_X)]))
        } else {
            look.finish(&cx(&["flex w-full min-w-0 items-center gap-3 text-xs font-medium uppercase tracking-[0.12em]", look.pick(SPACE_Y)]))
        }
    }

    pub fn side(&self, first: bool) -> String {
        let look = &self.look;
        let short = (first && look.has("start")) || (!first && look.has("end"));
        let fade = look.has("fade");
        let thick = look.has("thick");
        let base = if self.vertical() {
            if fade {
                cx(&[if first { "bg-gradient-to-b from-transparent to-current" } else { "bg-gradient-to-b from-current to-transparent" }, if thick { "w-0.5" } else { "w-px" }, self.fade_color(), if short { "h-4" } else { "flex-1" }])
            } else {
                cx(&["w-0", if thick { "border-l-2" } else { "border-l" }, self.style(), self.color(), if short { "h-4" } else { "flex-1" }])
            }
        } else if fade {
            cx(&[if first { "bg-gradient-to-r from-transparent to-current" } else { "bg-gradient-to-r from-current to-transparent" }, if thick { "h-0.5" } else { "h-px" }, self.fade_color(), if short { "w-6 shrink-0" } else { "min-w-4 flex-1" }])
        } else {
            cx(&["h-0", if thick { "border-t-2" } else { "border-t" }, self.style(), self.color(), if short { "w-6 shrink-0" } else { "min-w-4 flex-1" }])
        };
        crate::tw(&base, self.line_class.as_deref())
    }

    pub fn label_classes(&self) -> String {
        let color = match self.look.color {
            Some(Color::Default) | None => MUTED,
            Some(color) => color.tone().text,
        };
        crate::tw(&cx(&["inline-flex shrink-0 items-center gap-1.5 text-center [&_svg]:size-4", color]), self.label_class.as_deref())
    }

    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn line_name(&self) -> &'static str {
        let known = LINES.iter().copied().chain(TILES.iter().map(|tile| tile.name)).chain(WHOLE.iter().map(|(name, ..)| *name)).find(|name| self.has(name));
        match known {
            Some("crease") => "fold",
            Some("cut") => "dashed",
            Some(name) => name,
            None if self.look.variant == Some(Variant::Dashed) || self.has("flow") => "dashed",
            None if self.has("dotted") => "dotted",
            None => "solid",
        }
    }

    fn hued(&self, line: &str) -> Option<&'static str> {
        let usual = match line {
            _ if self.has("unread") => Some(Color::Danger),
            "gradient" | "glow" => Some(Color::Primary),
            _ if self.value.is_some() || self.has("reading") => Some(Color::Primary),
            _ => None,
        };
        self.look.color.filter(|color| *color != Color::Default).or(usual).map(hue)
    }

    fn lone(&self, line: &str, side: Option<&'static str>) -> Part<N> {
        let known = self.value.is_some() || self.has("reading");
        let simple = TILES.iter().all(|tile| tile.name != line) && line != "brush" && line != "sketch";
        let share = self.value.map(|value| value.get()).filter(|value| value.is_finite()).map(|value| {
            let value = value.clamp(0.0, 100.0);
            Num::from(match (side, self.has("start"), self.has("end")) {
                (None, ..) | (Some("a"), false, true) | (Some("b"), true, _) => value,
                (Some("a"), true, _) => if value > 0.0 { 100.0 } else { 0.0 },
                (Some("a"), ..) => (value * 2.0).min(100.0),
                (_, _, true) => if value < 100.0 { 0.0 } else { 100.0 },
                _ => (value * 2.0 - 100.0).max(0.0),
            })
        });
        let fill = part("i", "ot-dv-fill").put("data-dv-v", whole(share, 0.0, 100.0));
        let paint = part("b", "").all(known.then_some(fill)).all((self.has("beam") || self.has("live")).then(|| part("i", "ot-dv-beam")));
        let base = part("span", crate::tw("ot-dv-line", self.line_class.as_deref())).set("data-dv-line", line).put("data-dv-part", side.map(Into::into)).when(known, "data-dv-known", if simple { "flat" } else { "drawn" });
        let line = match (side, self.value) {
            (Some("b"), _) => base.set("aria-hidden", "true"),
            _ if self.has("decorative") || self.has("reading") => base.set("aria-hidden", "true"),
            (_, Some(_)) => base
                .set("role", "progressbar")
                .set("aria-label", self.label.clone().unwrap_or_else(|| "Progress".into()))
                .set("aria-valuemin", "0")
                .set("aria-valuemax", "100")
                .put("aria-valuenow", whole(self.value, 0.0, 100.0)),
            _ => base.set("role", "separator").when(self.vertical() && !self.has("auto"), "aria-orientation", "vertical").put("aria-label", self.label.clone()),
        };
        line.add(paint)
    }
}

impl<N: From<String>> Divider<N> {
    fn tag(&mut self) -> Option<Part<N>> {
        let mut kids: Vec<Kid<N>> = Vec::new();
        if let Some(icon) = self.icon.take() {
            kids.push(part("span", "contents").set("aria-hidden", "true").add(Kid::from(icon)).into());
        }
        if let Some(date) = self.date.take() {
            let (text, stamp) = spoken(&date, self.today.as_deref(), self.lang.as_deref());
            kids.push(part("time", "").put("datetime", stamp).put("lang", self.lang.clone()).say(text).into());
        }
        let own = std::mem::take(&mut self.kids);
        if own.is_empty() && self.has("unread") && kids.is_empty() {
            kids.push(Kid::Text("New messages".into()));
        }
        kids.extend(own.into_iter().map(Kid::Own));
        if let Some(count) = self.count.take() {
            kids.push(part("span", "ot-dv-count").say(crate::kit::grouped(count.get())).into());
        }
        if self.body.is_some() {
            kids.push(part("span", "ot-dv-turn").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::chevron_down()))).into());
        }
        (!kids.is_empty()).then(|| part("span", crate::tw("ot-dv-tag", self.label_class.as_deref())).all(kids))
    }

    fn art(&self) -> Option<Part<N>> {
        let asked = self.ornament.as_deref().map(str::trim);
        let name = match asked {
            Some(name) if ORNAMENTS.iter().any(|one| one.name == name) => name,
            Some(_) => "flourish",
            None if self.has("asterism") => "asterism",
            None if self.has("ornament") => "flourish",
            None => return None,
        };
        Some(part("span", "ot-dv-art").set("aria-hidden", "true").all(ornament(name).map(Kid::Draw)))
    }

    fn section(&mut self, name: &'static str) -> Part<N> {
        let up = self.has("up");
        let hangs = up || matches!(name, "drips" | "arrow");
        let layers = self.layers.map_or(1, |layers| layers.get().clamp(1.0, 3.0) as usize);
        let paint = |text: Option<String>| text.filter(|text| color(text).is_some()).map(|text| text.trim().to_string());
        let line_class = self.line_class.take().unwrap_or_default();
        let mut root = part("div", self.look.finish(&cx(&["ot-dv-shape", css::MIXES])))
            .put("id", self.look.id.clone())
            .set("aria-hidden", "true")
            .set("data-dv-shape", name)
            .when(hangs, "data-dv-hangs", "")
            .when(up, "data-dv-up", "")
            .when(self.has("flip"), "data-dv-flip", "")
            .when(self.has("live"), "data-dv-live", "")
            .when(layers > 1 && name != "arrow", "data-dv-layers", "")
            .put("data-dv-tall", whole(self.height, 4.0, 800.0))
            .put("data-dv-from", paint(self.from.take()))
            .put("data-dv-to", paint(self.to.take()))
            .all((0..if name == "arrow" { 1 } else { layers }).rev().map(|deep| part("i", line_class.clone()).when(deep > 0, "data-dv-deep", if deep == 1 { "1" } else { "2" })));
        root.main = true;
        root
    }

    fn rule(&mut self) -> Part<N> {
        let line = self.line_name();
        let short = ["short", "middle", "bleed"].into_iter().find(|name| self.has(name));
        let frame = [("pill", "pill"), ("box", "box"), ("badge", "solid")].into_iter().find(|(name, _)| self.has(name)).map(|(_, frame)| frame);
        let place = ["over", "under", "start", "end"].into_iter().find(|name| self.has(name));
        let dated = self.date.is_some() || self.has("unread");
        let tag = self.tag();
        let art = if tag.is_none() { self.art() } else { None };
        let caps = tag.is_some() && frame.is_none() && !dated && self.body.is_none() && !self.vertical() && !matches!(place, Some("over" | "under"));
        let (one, two) = (self.start_text.take(), self.end_text.take());
        let side = |text: String| part("span", "ot-dv-side").say(text);
        let inner = self.between.is_some();
        let fade = self.fade.as_deref().map(str::trim).filter(|fade| matches!(*fade, "start" | "end")).or_else(|| (self.has("fade") || self.fade.is_some()).then_some("both"));
        let root = part("div", if inner { cx(&["ot-dv", css::MIXES]) } else { self.look.finish(&cx(&["ot-dv", css::MIXES])) })
            .set("data-dv-size", Size::name(self.look.size))
            .put("data-dv-hue", self.hued(line).map(Into::into))
            .put("data-dv-len", short.map(Into::into))
            .put("data-dv-frame", frame.map(Into::into))
            .put("data-dv-place", place.map(Into::into))
            .put("data-dv-fade", fade.map(Into::into))
            .when(caps, "data-dv-caps", "")
            .when(self.has("strong"), "data-dv-strong", "")
            .when(self.has("thick"), "data-dv-thick", "")
            .when(self.has("beam") || self.has("live"), "data-dv-beam", "")
            .when(self.has("flow"), "data-dv-flow", "")
            .when(self.has("draw"), "data-dv-draw", "")
            .when(self.has("sticky") || self.has("reading"), "data-dv-sticky", "")
            .when(self.has("reading"), "data-dv-reading", "")
            .when(self.has("upright"), "data-dv-upright", "")
            .when(self.vertical() && !self.has("auto") && !inner, "data-dv-up", "")
            .when(self.has("auto") && !inner, "data-dv-auto", "")
            .when(inner, "data-dv-inner", "")
            .put("data-dv-w", whole(self.thickness, 0.5, 200.0))
            .put("data-dv-a", whole(self.above, 0.0, 800.0))
            .put("data-dv-b", whole(self.below, 0.0, 800.0))
            .put("data-dv-tall", whole(self.height, 4.0, 400.0))
            .put("data-dv-out", whole(self.out, 0.0, 400.0))
            .put("data-dv-top", whole(self.top, 0.0, 800.0))
            .put("data-dv-page", self.page.take().filter(|page| color(page).is_some()));
        let root = root.all(self.has("cut").then(|| part("span", "ot-dv-cut").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::scissors()))))).all(one.map(side));
        let middle = tag.or(art);
        let root = match (middle, place) {
            (None, _) => root.add(self.lone(line, None)),
            (Some(middle), Some("over")) => root.add(middle).add(self.lone(line, None)),
            (Some(middle), Some("under")) => root.add(self.lone(line, None)).add(middle),
            (Some(middle), _) => root.add(self.lone(line, Some("a"))).add(middle).add(self.lone(line, Some("b"))),
        };
        root.all(two.map(side))
    }

    pub fn draw(mut self) -> Part<N> {
        let mut root = if let Some((name, _)) = self.shape.take().and_then(|name| Shape::find(name.trim())) {
            self.section(name)
        } else if let Some(panes) = self.between.take() {
            self.between = Some(Vec::new());
            let rule = self.rule();
            let mut panes = panes.into_iter().map(|pane| part("div", "ot-dv-pane").add(Kid::Own(pane)));
            let row = part("div", "ot-dv-row").all(panes.next()).add(rule).all(panes);
            part("div", self.look.finish("ot-dv-panes")).put("id", self.look.id.clone()).add(row)
        } else {
            let mut row = self.rule();
            match self.body.take() {
                Some(body) => {
                    row.tag = "summary";
                    for (_, value) in row.attrs.iter_mut().filter(|(name, _)| *name == "class") {
                        *value = cx(&["ot-dv", css::MIXES]);
                    }
                    for kid in &mut row.kids {
                        if let Kid::Part(line) = kid {
                            for (_, value) in line.attrs.iter_mut().filter(|(name, value)| *name == "role" && value == "separator") {
                                *value = "presentation".into();
                            }
                        }
                    }
                    part("details", self.look.finish("ot-dv-fold")).put("id", self.look.id.clone()).put("name", self.name.take()).when(self.has("open"), "open", "").add(row).add(part("div", "").all(body.into_iter().map(Kid::Own)))
                }
                None => row.put("id", self.look.id.clone()),
            }
        };
        root.main = true;
        let style = css::sheet(&root);
        root.add(part("style", "").say(style))
    }
}

#[macro_export]
macro_rules! divider {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_divider!($o $p $a) };
    ($($t:tt)*) => { $crate::__go!(@start divider Divider; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_divider {
    ([] $p:ident $a:tt) => { $crate::__divider!(@plain $p $a) };
    ([line_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_divider!([$($o)*] $p $a) };
    ([label_class $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_divider!([$($o)*] $p $a) };
    ([($(vertical)? $(dotted)? $(thick)? $(strong)? $(fade)? $(start)? $(end)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(glass)? $(raised)? $(dashed)? $(shadow)? $(flat)? $(bordered)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(round)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $p:ident $a:tt) => { $crate::__weigh_divider!([$($o)*] $p $a) };
    ([$($o:tt)+] $p:ident $a:tt) => { $crate::__divider!(@drawn $p $a) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __divider {
    (@plain $p:ident [$($a:tt)*]) => {{
        let __orient = $p.vertical().then_some("vertical");
        if $p.kids.is_empty() {
            if $p.vertical() {
                div![class: $p.line_alone(), role: "separator", aria-orientation: __orient, id: $p.look.id.take(), $($a)*]
            } else {
                hr![class: $p.line_alone(), id: $p.look.id.take(), $($a)*]
            }
        } else {
            div![
                class: $p.row_class(), role: "separator", aria-orientation: __orient, id: $p.look.id.take(), $($a)*
                span![class: $p.side(true), aria-hidden: "true"],
                span![class: $p.label_classes(), ::std::mem::take(&mut $p.kids)],
                span![class: $p.side(false), aria-hidden: "true"],
            ]
        }
    }};
    (@drawn $p:ident $a:tt) => {{
        if $p.date.is_some() {
            $crate::__today!($p);
        }
        let (mut __own, _) = $crate::__card!(@own $a);
        $crate::kit::badge::build(
            $p.draw(),
            &mut |__tag, __attrs, __kids, __main| {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = __attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __node = Node::element(__tag, __attrs, __kids);
                if __main { $crate::__pk_merge!(__node, ::std::mem::take(&mut __own)) } else { __node }
            },
            |__svg| markup(__svg),
        )
    }};
}
