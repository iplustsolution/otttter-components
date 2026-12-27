use super::super::stat::figure::{cells, Format};
use super::super::{button, part, sign, strip_css, Act, Kid, Part, Slots};
use super::live::{Deed, Kit, Mood, Seat};
use super::paint::{colors, dim, label, main_button, tile, well, Ground, PAPER, RAISED, SKINNED};
use super::place::{split, Place};
use super::{count, BannerLine, Net};
use crate::kit::color::math::parse;
use crate::kit::feedback::still;
use crate::kit::many_css::{hex, hue};
use crate::kit::cx;
use crate::{icons, tw, Color, Num, Visual};

const ROW: &str = "isolate flex min-w-0 flex-wrap items-center gap-y-2.5 [&_svg]:shrink-0";
const ROWS: [&str; 5] = ["gap-x-2 px-3 py-1.5 text-xs", "gap-x-2.5 px-4 py-2 text-xs", "gap-x-3 px-4 py-2.5 text-sm", "gap-x-3 px-6 py-3 text-base", "gap-x-4 px-8 py-4 text-lg"];
const PILLS: [&str; 5] = ["gap-x-2 px-3 py-1 text-xs", "gap-x-2 px-3.5 py-1.5 text-xs", "gap-x-2.5 px-4 py-2 text-sm", "gap-x-3 px-5 py-2.5 text-base", "gap-x-3.5 px-6 py-3 text-lg"];
const STACKS: [&str; 5] = [
    "gap-3 p-3 text-xs [--bn-gap:0.75rem]",
    "gap-3 p-3.5 text-[0.8125rem] [--bn-gap:0.75rem]",
    "gap-4 p-4 text-sm [--bn-gap:1rem]",
    "gap-4 p-5 text-base [--bn-gap:1rem]",
    "gap-5 p-6 text-lg [--bn-gap:1.25rem]",
];
const FEET: [&str; 5] = [
    "pb-[max(0.375rem,env(safe-area-inset-bottom))]",
    "pb-[max(0.5rem,env(safe-area-inset-bottom))]",
    "pb-[max(0.625rem,env(safe-area-inset-bottom))]",
    "pb-[max(0.75rem,env(safe-area-inset-bottom))]",
    "pb-[max(1rem,env(safe-area-inset-bottom))]",
];
const HEADS: [&str; 5] = [
    "pt-[calc(0.375rem+env(safe-area-inset-top))]",
    "pt-[calc(0.5rem+env(safe-area-inset-top))]",
    "pt-[calc(0.625rem+env(safe-area-inset-top))]",
    "pt-[calc(0.75rem+env(safe-area-inset-top))]",
    "pt-[calc(1rem+env(safe-area-inset-top))]",
];
const CROSSES: [&str; 5] = ["top-[min(50%,1rem)] size-6 [&_svg]:size-3.5", "top-[min(50%,1.25rem)] size-7 [&_svg]:size-3.5", "top-[min(50%,1.625rem)] size-8 [&_svg]:size-4", "top-[min(50%,1.875rem)] size-9 [&_svg]:size-4", "top-[min(50%,2.25rem)] size-10 [&_svg]:size-5"];
const CROSS: &str = "absolute end-1.5 z-10 grid -translate-y-1/2 cursor-pointer place-items-center rounded-full opacity-80 transition duration-150 hover:bg-current/15 hover:opacity-100 active:scale-90 focus-visible:opacity-100 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-current has-[:focus-visible]:opacity-100 has-[:focus-visible]:outline-2 has-[:focus-visible]:-outline-offset-2 has-[:focus-visible]:outline-current motion-reduce:transition-none";
const LABEL: &str = "-my-1 inline-flex h-[1.75em] items-center gap-[0.4em] whitespace-nowrap rounded-full px-[0.7em] text-[0.79em] font-semibold leading-none ring-1 ring-inset";
const LINK: &str = "group/bn whitespace-nowrap rounded-sm font-semibold [unicode-bidi:isolate] decoration-current/50 underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current after:absolute after:content-['']";
const ARROW: &str = "<svg viewBox=\"0 0 10 10\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.7\" stroke-linecap=\"round\" stroke-linejoin=\"round\" class=\"ms-[0.4em] inline-block size-[0.72em] align-baseline overflow-visible rtl:-scale-x-100\" aria-hidden=\"true\"><path class=\"opacity-0 transition duration-200 group-hover/bn:opacity-100 motion-reduce:transition-none\" d=\"M-1 5h7.5\"/><path class=\"transition duration-200 group-hover/bn:translate-x-[3px] motion-reduce:transition-none\" d=\"M1 1l4 4-4 4\"/></svg>";
const BUTTON: &str = "relative z-10 inline-flex cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap rounded-full font-semibold leading-none transition duration-150 active:scale-[0.97] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current disabled:cursor-default aria-disabled:cursor-default motion-reduce:transition-none";
const BUTTONS: [&str; 5] = ["h-6 px-2.5 text-[0.92em]", "h-6 px-3 text-[0.92em]", "h-7 px-3 text-[0.93em]", "h-8 px-3.5 text-[0.9em]", "h-10 px-4 text-[0.88em]"];
const QUIET: &str = "ring-1 ring-inset ring-current/25 hover:bg-current/10";
const TILE: &str = "grid size-9 shrink-0 place-items-center rounded-[0.7rem] ring-1 ring-inset [&_svg]:size-[1.15rem]";
const TOOL: &str = "relative z-10 grid size-6 shrink-0 cursor-pointer place-items-center rounded-full opacity-80 transition duration-150 hover:bg-current/15 hover:opacity-100 focus-visible:opacity-100 focus-visible:outline-2 focus-visible:outline-current motion-reduce:transition-none [&_svg]:size-3.5";
const FLOWS: &str = "me-[0.65em] inline-flex align-[-0.2em] [&_svg]:size-[1.15em]";
const PAUSE: &str = "<svg viewBox=\"0 0 12 12\" fill=\"currentColor\" aria-hidden=\"true\"><rect x=\"2\" y=\"1.5\" width=\"2.75\" height=\"9\" rx=\"1\"/><rect x=\"7.25\" y=\"1.5\" width=\"2.75\" height=\"9\" rx=\"1\"/></svg>";
const PLAY: &str = "<svg viewBox=\"0 0 12 12\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M3 2.3v7.4a.8.8 0 0 0 1.22.68l6-3.7a.8.8 0 0 0 0-1.36l-6-3.7A.8.8 0 0 0 3 2.3z\"/></svg>";

fn does<N>(class: &str, deed: Deed) -> Part<N> {
    button(class, Act::Strip(deed))
}

fn drawn<N>(svg: &str) -> Part<N> {
    part("span", "[&_svg]:size-3").add(Kid::Draw(svg.into()))
}

fn gap<N>() -> Part<N> {
    part("span", "[word-spacing:0.45em]").say(" ")
}

fn hushed<N>(mut piece: Part<N>) -> Part<N> {
    if piece.tag == "a" {
        piece = piece.set("tabindex", "-1");
    }
    piece.kids = piece.kids.into_iter().map(|kid| if let Kid::Part(inner) = kid { Kid::Part(hushed(inner)) } else { kid }).collect();
    piece
}

impl Kit {
    fn say(&self, text: &str) -> String {
        self.p.says.as_ref().and_then(|all| all.0.iter().find(|(from, _)| from == text)).map_or_else(|| text.into(), |(_, to)| to.clone())
    }

    fn own(&self, given: &Option<String>, usual: &str) -> String {
        given.clone().unwrap_or_else(|| self.say(usual))
    }

    fn centered(&self) -> bool {
        !(self.has("start") || self.has("split") || self.spot.stacked())
    }

    fn hue(&self) -> Color {
        self.p.look.color.or(self.kind.map(|kind| kind.color)).unwrap_or(Color::Primary)
    }

    fn ink(&self) -> String {
        self.p.own.or_else(|| parse(hex(hue(self.hue())))).map(colors).unwrap_or_default()
    }

    fn art(&self) -> Option<&str> {
        self.p.art.as_deref().map(str::trim).filter(|art| strip_css::ARTS.contains(art))
    }

    fn bar(&self) -> Option<&str> {
        let name = self.p.above.as_deref()?.trim().trim_start_matches('#');
        let fits = !name.is_empty() && !name.starts_with(|letter: char| letter.is_ascii_digit()) && name.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_'));
        (fits && matches!(self.spot.place, Place::Flow | Place::Over) && !self.spot.low).then_some(name)
    }

    fn vars(&self) -> Option<String> {
        let mut out = Vec::new();
        if let Some(bar) = self.bar() {
            out.push(format!("anchor-name:--ot-bn-{bar};view-timeline:--ot-bn-{bar} block"));
        }
        let tinted = self.p.own.is_some() || self.skin.is_some() || self.art().is_some() || self.p.photo.is_some() || self.p.video.is_some();
        if tinted || ["beam", "shine", "confetti"].iter().any(|word| self.has(word)) {
            out.push(self.ink());
        }
        if let Some(given) = &self.p.colors {
            let all: Vec<_> = given.iter().filter_map(|text| parse(text).or_else(|| Color::parse(text).and_then(|color| parse(hex(hue(color)))))).collect();
            for (at, name) in ["a", "b", "c"].iter().enumerate() {
                if let Some(color) = all.get(at.min(all.len().saturating_sub(1))) {
                    out.push(format!("--bn-{name}:{}", super::paint::capped(*color, 0.0).hex()));
                }
            }
        }
        if let Some(under) = self.p.under {
            out.push(format!("--bn-under:{}px", under.get().max(0.0)));
        }
        let turns = self.lines().len() > 1 || self.p.time.is_some();
        if turns {
            let seconds = if self.lines().len() > 1 { self.p.every.map_or(6.0, Num::get) } else { self.p.time.map_or(8.0, Num::get) };
            out.push(format!("--bn-every:{}s", seconds.max(1.0)));
        }
        (!out.is_empty()).then(|| out.join(";"))
    }

    fn line(&self) -> BannerLine {
        let kind = self.kind;
        let some = |text: &str| (!text.is_empty()).then(|| self.say(text));
        let after = self.p.after.clone().filter(|_| self.ended());
        BannerLine {
            text: after.or_else(|| self.p.text.clone()).or_else(|| kind.and_then(|kind| some(kind.text))).unwrap_or_default(),
            title: self.p.title.clone(),
            label: self.p.label.clone().or_else(|| kind.and_then(|kind| some(kind.label))),
            icon: None,
            href: self.p.href.clone(),
            link: self.p.link.clone(),
        }
    }

    fn voice(&self, held: bool) -> Option<String> {
        held.then(|| if self.kind.is_some_and(|kind| kind.urgent) { "alert" } else { "status" }.into())
    }

    fn dot<N>(&self) -> Part<N> {
        part("span", "ot-bn-dot").set("aria-hidden", "true")
    }

    fn pill<N>(&self, text: &str, place: &str) -> Part<N> {
        let look = match self.paint.ground {
            Ground::Tint => cx(&[&still(self.paint.tone.solid), "ring-transparent"]),
            Ground::Quiet | Ground::Paper => cx(&[self.paint.tone.fill_soft, self.paint.tone.ink, "ring-current/15"]),
            _ if self.skin == Some("terminal") => "bg-current/10 ring-current/40".into(),
            _ => label(&self.paint).into(),
        };
        let dot = self.kind.is_some_and(|kind| kind.dot);
        let mut pill = part("span", tw(&cx(&[LABEL, place, &look]), self.p.label_class.as_deref()));
        if dot {
            pill = pill.add(self.dot());
        }
        pill.say(text)
    }

    fn icon(&self) -> Option<Visual> {
        self.p.icon.clone().or_else(|| self.kind.filter(|kind| !kind.dot).map(|kind| Visual::from((kind.icon)())))
    }

    fn lead<N>(&self, flows: bool) -> Option<Part<N>> {
        if let Some(face) = &self.p.avatar {
            let size = if self.spot.stacked() { "size-9" } else if flows { "-my-1 me-[0.6em] inline-block size-[1.65em] align-[-0.5em]" } else { "size-[1.65em]" };
            return Some(part("img", cx(&["shrink-0 rounded-full bg-current/15 object-cover ring-1 ring-current/15", size])).set("src", face.clone()).set("alt", self.p.alt.clone().unwrap_or_default()));
        }
        if let Some(image) = &self.p.image {
            let size = if self.spot.stacked() { "size-11 rounded-[0.7rem]" } else { "size-9 rounded-[0.55rem]" };
            return Some(part("img", cx(&["shrink-0 bg-current/10 object-cover ring-1 ring-black/10 dark:ring-white/10", size])).set("src", image.clone()).set("alt", self.p.alt.clone().unwrap_or_default()));
        }
        let icon = self.icon();
        if icon.is_none() && self.kind.is_some_and(|kind| kind.dot && kind.label.is_empty()) {
            return Some(if flows { part("span", "me-[0.7em] inline-block align-[0.1em]").add(self.dot()) } else { self.dot() });
        }
        let icon = icon?;
        let class = match (self.spot.stacked(), flows) {
            (true, _) => cx(&[TILE, tile(&self.paint)]),
            (_, true) => FLOWS.into(),
            _ => "inline-flex shrink-0 [&_svg]:size-[1.15em]".into(),
        };
        Some(sign(&tw(&class, self.p.icon_class.as_deref()), icon))
    }

    fn link<N>(&self, line: &BannerLine) -> Option<Part<N>> {
        let href = line.href.clone()?;
        let text = line.link.clone().unwrap_or_else(|| self.say("Learn more"));
        let reach = if self.has("whole") { "after:inset-0" } else { "relative after:-inset-x-1.5 after:-inset-y-2.5" };
        Some(part("a", tw(&cx(&[LINK, reach]), self.p.link_class.as_deref())).set("href", href).on("click", Act::Strip(Deed::Do)).say(text).add(Kid::Draw(ARROW.into())))
    }

    fn sentence<N>(&self, line: &BannerLine, kids: Vec<N>, lead: Option<Part<N>>) -> Part<N> {
        let prompt = (self.skin == Some("terminal")).then(|| part("span", "me-[0.6em] font-bold opacity-75").set("aria-hidden", "true").say("$"));
        let mut block = part("div", tw(if self.centered() { "min-w-0 font-medium text-balance" } else { "min-w-0 font-medium text-pretty" }, self.p.text_class.as_deref())).all(prompt).all(lead);
        if let Some(text) = &line.label {
            block = block.add(self.pill(text, "me-1.5 align-[0.12em]")).say(" ");
        }
        if let Some(title) = &line.title {
            block = block.add(part("b", tw("font-semibold", self.p.title_class.as_deref())).say(title.clone())).say(" ");
        }
        let words = |text: String| if line.title.is_some() { Kid::Part(part("span", dim(&self.paint)).say(text)) } else { Kid::Text(text) };
        let plain = kids.is_empty() || self.ended() && self.p.after.is_some();
        block = match (&self.p.short, plain) {
            (Some(short), true) => block.add(part("span", "ot-bn-long").say(line.text.clone())).add(part("span", "ot-bn-short").say(short.clone())),
            (_, true) if line.text.is_empty() => block,
            (_, true) => block.add(words(line.text.clone())),
            (_, false) => block.all(kids.into_iter().map(Kid::Own)),
        };
        match self.link(line) {
            Some(link) => block.add(gap()).add(link),
            None => block,
        }
    }

    fn turns<N>(&self, seat: &Seat, mood: &Mood) -> Part<N> {
        let at = self.at(seat);
        let lines = self.lines();
        let kids = lines.iter().enumerate().map(|(place, line)| {
            let mut row = part("div", if self.centered() { "ot-bn-turn justify-center" } else { "ot-bn-turn" }).key(format!("turn{place}")).when(place == at, "data-bn-on", "").when(place != at, "inert", "").when(place != at, "aria-hidden", "true");
            if mood.moved && (place == at || place == mood.from) {
                row = row.set("data-bn-way", if mood.way < 0 { "back" } else { "next" });
            }
            let lead = match &line.icon {
                Some(icon) => Some(sign(FLOWS, icon.clone())),
                None => self.lead(true),
            };
            let said = self.sentence(line, Vec::new(), lead);
            row.add(if place == at { said } else { hushed(said) })
        });
        let mut stage = part("div", "ot-bn-turns").set("role", "group").set("aria-roledescription", self.say("carousel")).all(kids);
        if lines.len() > 1 {
            stage = stage.on("pointerdown", Act::Strip(Deed::Hold)).on("pointerup", Act::Strip(Deed::Lift));
        }
        stage
    }

    fn rudder<N>(&self, seat: &Seat, mood: &Mood) -> Part<N> {
        let (at, all) = (self.at(seat), self.lines().len());
        let still = mood.halt || self.has("paused");
        let mut row = part("div", "ot-bn-rudder").when(still, "data-bn-halt", "");
        let arrows = self.has("arrows");
        if arrows {
            row = row.add(does(TOOL, Deed::Back).set("aria-label", self.say("Previous message")).add(sign("rtl:-scale-x-100", icons::chevron_left())));
        }
        let pips: Vec<Part<N>> = if all > 8 {
            vec![part("span", "tabular-nums text-[0.86em]").say(format!("{} / {all}", at + 1)), part("i", "ot-bn-beat").key(format!("beat{at}")).on("animationend", Act::Strip(Deed::Next))]
        } else {
            (0..all)
                .map(|place| {
                    let dot = does("ot-bn-pip", Deed::Turn(place)).set("aria-label", format!("{} {} / {all}", self.say("Message"), place + 1)).when(place == at, "aria-current", "true");
                    if place == at { dot.add(part("i", "ot-bn-fill").key(format!("fill{at}")).on("animationend", Act::Strip(Deed::Next))) } else { dot.add(part("i", "")) }
                })
                .collect()
        };
        if self.has("nodots") {
            row = row.add(part("i", "ot-bn-beat").key(format!("beat{at}")).on("animationend", Act::Strip(Deed::Next)));
        } else {
            row = row.add(part("div", "ot-bn-pips").all(pips));
        }
        if arrows {
            row = row.add(does(TOOL, Deed::Next).set("aria-label", self.say("Next message")).add(sign("rtl:-scale-x-100", icons::chevron_right())));
        }
        let (name, icon) = if still { ("Play", PLAY) } else { ("Pause", PAUSE) };
        row.add(does(TOOL, Deed::Halt).set("aria-label", self.say(name)).add(drawn(icon)))
    }

    fn ticker<N>(&self, kids: Vec<N>) -> Part<N> {
        let line = self.line();
        let one = [line];
        let lines = if self.lines().is_empty() { &one[..] } else { self.lines() };
        let long: usize = lines.iter().map(|line| line.text.chars().count() + line.label.as_ref().map_or(0, |label| label.chars().count()) + 8).sum();
        let speed = self.p.speed.map_or(50.0, Num::get).max(5.0);
        let seconds = (long as f64 * 7.6 / speed).max(10.0);
        let group = |copy: bool, mut kids: Vec<N>| {
            let mut run = part("div", "ot-bn-group").when(copy, "aria-hidden", "true").when(copy, "inert", "");
            for line in lines {
                run = run.add(part("span", "ot-bn-news").add(self.sentence(line, std::mem::take(&mut kids), line.icon.clone().map(|icon| sign(FLOWS, icon))))).add(part("i", "ot-bn-gap").set("aria-hidden", "true"));
            }
            if copy { hushed(run) } else { run }
        };
        let halt = part("label", cx(&[TOOL, "ot-bn-halt"]))
            .add(part("input", "sr-only").set("type", "checkbox").set("aria-label", self.say("Pause")))
            .add(drawn(PAUSE))
            .add(drawn(PLAY));
        part("div", "ot-bn-tick")
            .when(self.has("reverse"), "data-bn-back", "")
            .add(part("div", "ot-bn-belt").set("style", format!("--bn-belt:{seconds:.1}s")).add(group(false, kids)).add(group(true, Vec::new())))
            .add(halt)
    }

    fn clock<N>(&self, brief: bool) -> Option<Part<N>> {
        let pulse = self.p.pulse.as_ref()?;
        let end = pulse.end.filter(|_| !pulse.over())?;
        let left = count::seconds(end - pulse.now);
        let (now, before) = (count::parts(left), count::parts(left + 1));
        let style = self.p.clock.as_deref().map(str::trim).filter(|name| strip_css::CLOCKS.contains(name)).unwrap_or("plain");
        let units: Vec<String> = (0..4).map(|at| self.p.units.as_ref().and_then(|units| units.get(at)).map_or_else(|| count::SHORT[at].to_string(), Into::into)).collect();
        let first = if now[0] > 0 { 0 } else if now[1] > 0 || style != "plain" { 1 } else { 2 };
        let mut face = part("span", tw("ot-bn-clock", self.p.clock_class.as_deref())).set("role", "timer").set("aria-label", count::said(left, &|word| self.say(word))).set("data-bn-clock", style);
        let last = if brief { 4.min(first + 2) } else { 4 };
        for at in first..last {
            let pad = at > first || style != "plain";
            let write = |value: u64| if pad { format!("{value:02}") } else { value.to_string() };
            let (shown, old) = (write(now[at]), write(before[at]));
            let old: Vec<char> = if old.len() == shown.len() { old.chars().collect() } else { shown.chars().collect() };
            let mut number = part("b", "ot-bn-num");
            for (place, digit) in shown.chars().enumerate() {
                let rolls = pulse.live && old[place] != digit;
                let mut cell = part("span", "ot-bn-d").key(format!("{at}{place}{digit}")).say(digit);
                if rolls {
                    cell = cell.set("data-bn-w", old[place]);
                    if style == "flip" {
                        cell = cell.set("data-bn-v", digit).add(part("i", "").set("data-bn-w", old[place]));
                    }
                }
                number = number.add(cell);
            }
            let mut unit = part("span", "ot-bn-unit").set("aria-hidden", "true").key(format!("unit{at}")).add(number);
            if style != "colon" {
                unit = unit.add(part("small", "").say(units[at].clone()));
            }
            face = face.add(unit);
        }
        Some(face)
    }

    fn meter<N>(&self) -> Option<Part<N>> {
        let value = self.p.value?.get();
        let max = self.p.max.map_or(100.0, Num::get).max(f64::MIN_POSITIVE);
        let share = (value / max * 100.0).clamp(0.0, 100.0);
        Some(
            part("span", "ot-bn-meter")
                .set("role", "progressbar")
                .set("aria-label", self.p.name.clone().unwrap_or_else(|| self.say("Progress")))
                .set("aria-valuemin", "0")
                .set("aria-valuemax", "100")
                .set("aria-valuenow", format!("{share:.0}"))
                .when(share >= 100.0, "data-bn-full", "")
                .add(part("i", "").set("style", format!("width:{share:.2}%"))),
        )
    }

    fn code<N>(&self) -> Option<Part<N>> {
        let code = self.p.code.clone()?;
        let note = self.p.pulse.as_ref().map_or("", |pulse| pulse.note.as_str()).to_string();
        let copied = self.own(&self.p.copied, if note == "refused" { "Press and hold to copy" } else { "Copied" });
        Some(
            does("ot-bn-code", Deed::Copy)
                .set("aria-label", format!("{} {code}", self.say("Copy the code")))
                .when(!note.is_empty(), "data-bn-note", &note)
                .add(part("span", "ot-bn-swap").add(part("span", "").say(code)).add(part("span", "").set("role", "status").say(if note.is_empty() { String::new() } else { copied })))
                .add(sign("ot-bn-copy", icons::copy()))
                .add(sign("ot-bn-tock", icons::check())),
        )
    }

    fn tally<N>(&self, held: bool) -> Option<Part<N>> {
        if self.p.rating.is_none() && self.p.count.is_none() {
            return None;
        }
        let mut row = part("span", cx(&["inline-flex items-center gap-1.5 whitespace-nowrap text-[0.93em] tabular-nums", if held { "translate-y-[0.1em]" } else { "" }, dim(&self.paint)]));
        if let Some(rating) = self.p.rating.map(Num::get) {
            row = row.add(part("span", "ot-bn-stars").set("role", "img").set("aria-label", format!("{rating} {}", self.say("out of 5 stars"))).set("style", format!("--bn-share:{:.1}%", rating.clamp(0.0, 5.0) * 20.0)));
        }
        if let Some(count) = self.p.count.map(Num::get) {
            let shown = Format::default().write(count);
            let figure = if held { cells(&shown, false) } else { part("b", "font-semibold").say(shown.clone()) };
            row = row.add(figure);
            if held {
                row = row.add(part("span", "sr-only").say(shown));
            }
            row = row.say(self.p.count_text.clone().unwrap_or_default());
        }
        Some(row)
    }

    fn field<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let hint = self.p.field.clone()?;
        let (busy, failed) = (self.state() == "busy", self.state() == "failed");
        let id = format!("{}-field", self.uid);
        let mut input = part("input", "ot-bn-input")
            .set("id", id.clone())
            .set("type", "email")
            .set("name", "email")
            .set("autocomplete", "email")
            .set("inputmode", "email")
            .set("placeholder", hint.clone())
            .set("aria-label", hint)
            .set("value", mood.typed.clone())
            .on("input", Act::Strip(Deed::Type))
            .on("keydown", Act::Strip(Deed::SendKey));
        if mood.wrong || failed {
            input = input.set("aria-invalid", "true").set("aria-describedby", format!("{id}-bad"));
        }
        let text = self.p.cta.clone().unwrap_or_else(|| self.say("Join"));
        let mut send = does(&tw(&cx(&["ot-bn-send", BUTTON, &main_button(&self.paint)]), self.p.cta_class.as_deref()), Deed::Send).when(busy, "aria-disabled", "true");
        send = if busy { send.add(sign("ot-bn-spin", icons::loader_circle())).add(part("span", "sr-only").say(self.say("Sending"))) } else { send.say(text) };
        let mut row = part("div", "ot-bn-ask").when(mood.wrong, "data-bn-shake", if mood.shakes % 2 == 0 { "even" } else { "odd" }).add(part("div", "ot-bn-field").add(input).add(send));
        if mood.wrong || failed {
            let text = if failed { self.own(&self.p.failed, "That did not work. Please try again.") } else { self.own(&self.p.bad, "Please check the address.") };
            row = row.add(part("p", "ot-bn-bad").set("id", format!("{id}-bad")).set("role", "alert").say(text));
        }
        Some(row)
    }

    fn scale<N>(&self) -> Option<Part<N>> {
        let scale = self.p.rate.as_ref()?;
        let kind = match scale {
            super::RateScale::Faces => "faces",
            super::RateScale::Thumbs => "thumbs",
            super::RateScale::Stars => "stars",
            super::RateScale::Numbers(..) => "numbers",
            super::RateScale::Words(_) => "words",
        };
        let end = |at: usize| self.p.ends.as_ref().and_then(|ends| ends.get(at)).map(|text| part("span", "ot-bn-end").say(text));
        let votes = scale.answers().into_iter().map(|(shown, said)| {
            let said = self.say(&said);
            does("ot-bn-vote", Deed::Rate(said.clone())).set("aria-label", said).add(part("span", "").set("aria-hidden", "true").say(shown))
        });
        let stacked = self.spot.stacked();
        let room = match (stacked, kind) {
            (true, "stars") => "ot-bn-scale me-auto",
            (true, _) => "ot-bn-scale w-full [&>*]:flex-1",
            _ => "ot-bn-scale",
        };
        let row = part("div", room).set("role", "group").set("data-bn-scale", kind).set("aria-label", self.line().text);
        let (low, high) = (end(0), end(1));
        Some(match (stacked, low.is_some() || high.is_some()) {
            (true, true) => part("div", "grid gap-1.5").add(row.all(votes)).add(part("div", "flex justify-between").all(low).all(high)),
            _ => row.all(low).all(votes).all(high),
        })
    }

    fn main<N>(&self, mood: &Mood) -> Option<Part<N>> {
        if self.p.field.is_some() || self.ended() && self.p.after.is_some() {
            return None;
        }
        let text = self.p.cta.clone().or_else(|| Some(self.say(self.offers())).filter(|text| !text.is_empty()))?;
        let class = tw(&cx(&[BUTTON, self.p.look.pick(BUTTONS), &main_button(&self.paint)]), self.p.cta_class.as_deref());
        let (busy, done) = (self.state() == "busy", self.state() == "done");
        let waits = mood.wait.is_some();
        let base = match &self.p.cta_href {
            Some(href) => part("a", class).set("href", href.clone()).on("click", Act::Strip(Deed::Do)),
            None => does(&class, Deed::Do).when(busy || waits, "aria-disabled", "true").when(waits, "data-bn-waits", ""),
        };
        Some(match (busy, done, waits) {
            (true, ..) => base.add(sign("ot-bn-spin", icons::loader_circle())).say(text),
            (_, true, _) => base.add(sign("ot-bn-pop inline-flex [&_svg]:size-[1.1em]", icons::check())).say(self.own(&self.p.done, "Done")),
            (_, _, true) => base.add(part("span", "").say(self.own(&self.p.thanks, "Sent"))).add(part("span", "tabular-nums opacity-80").say(count::brief(mood.left))),
            _ => base.say(text),
        })
    }

    fn second<N>(&self) -> Option<Part<N>> {
        let text = self.p.cta2.clone()?;
        let class = cx(&[BUTTON, self.p.look.pick(BUTTONS), QUIET]);
        Some(match &self.p.cta2_href {
            Some(href) => part("a", class).set("href", href.clone()).on("click", Act::Strip(Deed::Second)).say(text),
            None => does(&class, Deed::Second).say(text),
        })
    }

    fn opener<N>(&self, mood: &Mood, text: String) -> Part<N> {
        let edge = if self.centered() || self.spot.place == Place::Card { "" } else { "-ms-3" };
        does(&cx(&[BUTTON, self.p.look.pick(BUTTONS), "ot-bn-more hover:bg-current/10", edge]), Deed::More)
            .set("id", format!("{}-more", self.uid))
            .set("aria-expanded", if mood.panel { "true" } else { "false" })
            .set("aria-controls", format!("{}-panel", self.uid))
            .say(text)
            .add(sign("ot-bn-chev", icons::chevron_down()))
    }

    fn buttons<N>(&self, mood: &Mood, more: bool) -> Vec<Part<N>> {
        if self.consents() {
            let class = tw(&cx(&[BUTTON, self.p.look.pick(BUTTONS), &main_button(&self.paint), "min-w-24"]), self.p.cta_class.as_deref());
            let mut all = Vec::new();
            if self.p.cookies.as_ref().is_some_and(|uses| uses.0.iter().any(|one| !one.always)) {
                all.push(self.opener(mood, self.own(&self.p.settings, "Settings")));
            }
            all.push(does(&class, Deed::Reject).say(self.own(&self.p.reject, "Reject")));
            all.push(does(&class, Deed::Accept).say(self.own(&self.p.accept, "Accept")));
            return all;
        }
        let opener = more.then(|| self.opener(mood, self.own(&self.p.more_text, "Details")));
        [opener, self.second(), self.main(mood)].into_iter().flatten().collect()
    }

    fn uses<N>(&self, mood: &Mood) -> Part<N> {
        let uses = self.p.cookies.iter().flat_map(|uses| &uses.0).enumerate().map(|(at, one)| {
            let id = format!("{}-use{at}", self.uid);
            let on = one.always || mood.drafts.contains(&one.name);
            let mut words = part("label", "ot-bn-use-words").set("for", id.clone()).add(part("b", "").say(one.name.clone()));
            if let Some(text) = &one.text {
                words = words.add(part("span", dim(&self.paint)).say(text.clone()));
            }
            let row = part("li", "ot-bn-use").key(format!("use{at}")).add(words);
            if one.always {
                return row.add(part("span", "ot-bn-always").set("id", id).say(self.own(&self.p.always, "Always on")));
            }
            row.add(
                part("input", "ot-bn-switch dark:[--bn-thumb:#1c1917]")
                    .set("id", id)
                    .set("type", "checkbox")
                    .set("role", "switch")
                    .when(on, "checked", "")
                    .on("change", Act::Strip(Deed::Flip(one.name.clone()))),
            )
        });
        let save = does(&cx(&[BUTTON, self.p.look.pick(BUTTONS), &main_button(&self.paint)]), Deed::Save).set("id", format!("{}-save", self.uid)).say(self.own(&self.p.save, "Save my choice"));
        part("div", "ot-bn-uses").add(part("ul", "").all(uses)).add(part("div", "flex justify-end").add(save))
    }

    fn panel<N>(&self, mood: &Mood, panels: Vec<N>) -> Option<Part<N>> {
        if panels.is_empty() && !self.consents() {
            return None;
        }
        let mut inner = part("div", tw("ot-bn-panel-in", self.p.panel_class.as_deref()));
        inner = if self.consents() { inner.add(self.uses(mood)) } else { inner.all(panels.into_iter().map(Kid::Own)) };
        Some(
            part("div", "ot-bn-panel")
                .set("id", format!("{}-panel", self.uid))
                .when(mood.panel, "data-bn-open", "")
                .when(!mood.panel, "inert", "")
                .add(inner),
        )
    }

    fn cross<N>(&self, held: bool) -> Option<Part<N>> {
        if !self.closes() {
            return None;
        }
        let size = match self.spot.place {
            Place::Card | Place::Corner => "end-2.5 top-6 size-8 [&_svg]:size-4",
            Place::Side => "bottom-1.5 left-1/2 end-auto translate-y-0 -translate-x-1/2 size-6 [&_svg]:size-3.5",
            _ => self.p.look.pick(CROSSES),
        };
        let class = tw(&cx(&[CROSS, size]), self.p.close_class.as_deref());
        let name = self.own(&self.p.close_text, "Dismiss");
        Some(if held {
            does(&class, Deed::Close).set("aria-label", name).add(sign("inline-flex", icons::x()))
        } else {
            part("label", class)
                .set("title", name.clone())
                .add(part("input", "sr-only").set("type", "checkbox").set("aria-label", name).set("data-bn-x", "").on("change", Act::Strip(Deed::Shut)))
                .add(sign("inline-flex", icons::x()))
        })
    }

    fn folder<N>(&self) -> Option<Part<N>> {
        self.has("fold").then(|| {
            does(&cx(&[CROSS, self.p.look.pick(CROSSES)]), Deed::Fold).set("id", format!("{}-fold", self.uid)).set("aria-label", self.say("Make it small")).add(sign("inline-flex", if self.spot.low { icons::chevron_down() } else { icons::chevron_up() }))
        })
    }

    fn layers<N>(&self) -> Vec<Part<N>> {
        let layer = |class: &str| part("span", class).set("aria-hidden", "true");
        let mut all = Vec::new();
        if !self.paint.veil.is_empty() {
            all.push(layer(&cx(&["pointer-events-none absolute inset-0 -z-20 rounded-[inherit]", &self.paint.veil])));
        }
        if let Some(photo) = &self.p.photo {
            all.push(part("img", "ot-bn-photo").set("src", photo.clone()).set("alt", ""));
        }
        if let Some(video) = &self.p.video {
            let film = part("video", "ot-bn-photo").set("src", video.clone()).put("poster", self.p.poster.clone()).set("autoplay", "").set("muted", "").set("loop", "").set("playsinline", "").set("aria-hidden", "true").set("tabindex", "-1");
            all.push(film);
        }
        if self.p.photo.is_some() || self.p.video.is_some() {
            all.push(layer("ot-bn-scrim"));
        }
        if self.skin.is_some_and(|skin| matches!(skin, "aurora" | "crystal" | "holo" | "metal")) {
            all.push(layer("ot-bn-sky"));
        }
        if let Some(art) = self.art() {
            let shade = match self.paint.ground {
                Ground::Deep | Ground::Night => "",
                Ground::Ink if art == "sparks" => "dark:opacity-50",
                Ground::Ink => "dark:opacity-30",
                _ if art == "mesh" => "opacity-20",
                _ => "opacity-60",
            };
            all.push(layer(&cx(&["ot-bn-art", shade])).set("data-bn-art", art).when(self.has("moving"), "data-bn-moving", ""));
        }
        if self.has("noise") {
            all.push(layer("ot-bn-grain"));
        }
        if self.has("shine") {
            all.push(layer("ot-bn-shine"));
        }
        if self.has("beam") {
            all.push(layer("ot-bn-beam").when(self.spot.boxed(), "data-bn-round", ""));
        }
        all
    }

    fn bits<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let when = if self.p.until.is_some() { self.ended() } else if self.p.field.is_some() || self.p.rate.is_some() { self.answered(mood) } else { true };
        (self.has("confetti") && when).then(|| part("span", "ot-bn-bits").key("bits").set("aria-hidden", "true").all((0..strip_css::BITS).map(|_| part("i", ""))))
    }

    fn timer<N>(&self) -> Option<Part<N>> {
        let paused = self.p.pulse.as_ref().is_some_and(|pulse| pulse.hidden);
        self.p.time.map(|_| part("i", "ot-bn-time").set("aria-hidden", "true").when(paused, "data-bn-halt", "").on("animationend", Act::Strip(Deed::Shut)))
    }

    fn surface(&self) -> String {
        let spot = &self.spot;
        let round = self.p.look.radius.map_or(spot.round(), |radius| radius.class());
        cx(&[&self.paint.surface, round, if self.skin.is_some() { SKINNED } else { "" }, if self.sinks() { well(&self.paint) } else { "" }])
    }

    fn sinks(&self) -> bool {
        self.consents() || self.p.code.is_some() || self.p.until.is_some() || self.p.value.is_some() || self.p.field.is_some() || self.p.rate.is_some()
    }

    fn dressed<N>(&self, mut strip: Part<N>, mood: &Mood, held: bool) -> Part<N> {
        if let Some(skin) = self.skin {
            strip = strip.set("data-bn-skin", skin);
        }
        let mut kids: Vec<Kid<N>> = self.layers().into_iter().map(Kid::Part).collect();
        kids.append(&mut strip.kids);
        strip.kids = kids;
        strip.all([self.cross(held), self.folder(), self.timer(), self.bits(mood)].into_iter().flatten())
    }

    fn thanks<N>(&self) -> Part<N> {
        part("div", "ot-bn-thanks inline-flex items-center gap-2 font-medium outline-none")
            .set("id", format!("{}-said", self.uid))
            .set("tabindex", "-1")
            .add(sign("ot-bn-pop inline-flex [&_svg]:size-[1.2em]", icons::circle_check()))
            .say(self.own(&self.p.thanks, "Thank you."))
    }

    fn product<N>(&self, held: bool, kids: Vec<N>) -> Part<N> {
        let line = self.line();
        let mut words = part("div", "grid min-w-0 gap-0.5 text-start leading-snug");
        let mut first = part("div", tw("font-semibold", self.p.title_class.as_deref()));
        if let Some(label) = &line.label {
            first = first.add(self.pill(label, "me-1.5 align-[0.12em]")).say(" ");
        }
        words = words.add(first.say(line.title.clone().unwrap_or_else(|| line.text.clone())));
        let mut text = part("div", tw(&cx(&["text-[0.93em]", dim(&self.paint)]), self.p.text_class.as_deref()));
        if line.title.is_some() && kids.is_empty() {
            text = text.say(line.text.clone());
        }
        text = text.all(kids.into_iter().map(Kid::Own));
        if let Some(link) = self.link(&line) {
            text = text.add(gap()).add(link);
        }
        if !text.kids.is_empty() {
            words = words.add(text);
        }
        let grows = if self.has("split") { "flex-[1_1_9rem]" } else { "" };
        part("div", cx(&["flex min-w-0 items-center gap-3", grows])).all(self.lead(false)).add(words.all(self.tally(held)))
    }

    fn row<N>(&self, seat: &Seat, mood: &Mood, held: bool, slots: Slots<N>) -> (Vec<Kid<N>>, Option<Part<N>>) {
        let Slots { kids, reveal, panels } = slots;
        let asks = self.p.field.is_some() || self.p.rate.is_some();
        if asks && self.answered(mood) {
            return (vec![self.thanks().into()], None);
        }
        let mut row: Vec<Kid<N>> = Vec::new();
        let (ticks, turns, product) = (self.has("marquee"), !self.lines().is_empty(), self.p.image.is_some());
        let mut extras: Vec<Part<N>> = [self.tally(held).filter(|_| !product), self.clock(false), self.meter(), self.code(), self.scale(), self.field(mood)].into_iter().flatten().collect();
        if ticks {
            row.extend(self.lead(false).map(Kid::Part));
        }
        row.push(if ticks {
            self.ticker(kids).into()
        } else if turns {
            self.turns(seat, mood).into()
        } else if product {
            self.product(held, kids).into()
        } else if extras.is_empty() {
            self.sentence(&self.line(), kids, self.lead(true)).put("role", self.voice(held)).into()
        } else {
            let line = self.line();
            extras.extend(self.link(&line));
            self.sentence(&BannerLine { href: None, ..line }, kids, self.lead(true)).put("role", self.voice(held)).into()
        });
        row.extend(extras.into_iter().map(Kid::Part));
        let buttons = self.buttons(mood, !panels.is_empty());
        if !buttons.is_empty() || reveal.is_some() {
            let tight = if reveal.is_none() { "-my-1" } else { "" };
            let group = part("div", cx(&["inline-flex max-w-full shrink-0 flex-wrap items-center justify-center gap-2", tight])).all(buttons);
            row.push(group.all(reveal.into_iter().map(Kid::Own)).into());
        }
        if !ticks && self.lines().len() > 1 {
            let wide = self.spot.full();
            if wide && self.centered() {
                row.insert(0, part("i", "flex-1 max-sm:hidden").set("aria-hidden", "true").into());
            }
            row.push(part("div", if wide { "flex flex-1 justify-center sm:justify-end" } else { "flex" }).add(self.rudder(seat, mood)).into());
        }
        (row, self.panel(mood, panels))
    }

    fn flat<N>(&self, (class, yours): (&str, Option<&str>), seat: &Seat, mood: &Mood, held: bool, slots: Slots<N>) -> Part<N> {
        let pills = matches!(self.spot.place, Place::Float | Place::Tab | Place::Notch | Place::Inline);
        let hand = if self.centered() { "justify-center text-center" } else if self.has("split") { "justify-between text-start" } else { "justify-start text-start" };
        let room = match (self.closes() || self.has("fold"), self.centered() && !pills) {
            (true, true) => "pe-11 sm:ps-11",
            (true, false) => "pe-11",
            _ => "",
        };
        let edge = match self.spot.place {
            Place::Foot => self.p.look.pick(FEET),
            Place::Over => self.p.look.pick(HEADS),
            _ => "",
        };
        let size = self.p.look.pick(if pills { PILLS } else { ROWS });
        let wide = if matches!(self.spot.place, Place::Float | Place::Tab | Place::Notch) { "" } else { "w-full" };
        let (row, panel) = self.row(seat, mood, held, slots);
        let base = cx(&[class, ROW, wide, hand, size, room, edge, &self.surface()]);
        let mut strip = part("div", tw(&base, yours)).all(row);
        if matches!(self.spot.place, Place::Tab | Place::Notch) && self.skin.is_none() {
            strip = strip.add(part("span", "ot-bn-ears").set("aria-hidden", "true").when(self.spot.low, "data-bn-low", ""));
        }
        let strip = match panel {
            Some(panel) => strip.add(panel),
            None => strip,
        };
        self.dressed(strip, mood, held)
    }

    fn stack<N>(&self, yours: Option<&str>, mood: &Mood, held: bool, slots: Slots<N>) -> Part<N> {
        let Slots { kids, reveal, panels } = slots;
        let tall = if self.consents() || !panels.is_empty() { "max-h-[calc(100svh-1.5rem)] overflow-y-auto overscroll-contain" } else { "" };
        let base = cx(&["ot-bn-in relative isolate flex min-w-0 flex-col text-start [&_svg]:shrink-0", self.p.look.pick(STACKS), tall, &self.surface()]);
        let strip = part("div", tw(&base, yours));
        let asks = self.p.field.is_some() || self.p.rate.is_some();
        if asks && self.answered(mood) {
            return self.dressed(strip.add(self.thanks()), mood, held);
        }
        let line = self.line();
        let mut words = part("div", "grid min-w-0 gap-1").put("role", self.voice(held));
        if let Some(label) = &line.label {
            words = words.add(part("div", "mb-0.5 flex").add(self.pill(label, "")));
        }
        if let Some(title) = &line.title {
            words = words.add(part("p", tw("text-[1.07em] font-semibold leading-snug", self.p.title_class.as_deref())).say(title.clone()));
        }
        let mut body = part("div", tw(&cx(&["leading-relaxed text-pretty", if line.title.is_some() { dim(&self.paint) } else { "font-medium" }]), self.p.text_class.as_deref()));
        body = if kids.is_empty() || self.ended() && self.p.after.is_some() { body.say(line.text.clone()) } else { body.all(kids.into_iter().map(Kid::Own)) };
        if let Some(link) = self.link(&line) {
            body = body.add(gap()).add(link);
        }
        words = words.add(body).all(self.tally(held));
        let closes = self.closes();
        let head = part("div", cx(&["flex min-w-0 items-start gap-3", if closes { "pe-8" } else { "" }, if self.spot.place == Place::Card { "flex-[1_1_18rem]" } else { "" }])).all(self.lead(false)).add(words);
        let more = [self.clock(false), self.meter(), self.code(), self.scale(), self.field(mood)].into_iter().flatten();
        let buttons = self.buttons(mood, !panels.is_empty());
        let hand = match (self.spot.place, self.consents()) {
            (Place::Card, true) => "ms-auto grid w-full shrink-0 grid-cols-2 max-sm:[&>.ot-bn-more]:col-span-2 sm:flex sm:w-auto",
            (Place::Card, false) => "flex flex-1 flex-wrap justify-end",
            (_, true) => "grid grid-cols-2 [&>.ot-bn-more]:col-span-2 [&>.ot-bn-more]:justify-self-start",
            _ => "flex flex-wrap",
        };
        let mut group = part("div", cx(&["items-center gap-2", hand]));
        let any = !buttons.is_empty() || reveal.is_some();
        group = group.all(buttons).all(reveal.into_iter().map(Kid::Own));
        let strip = if self.spot.place == Place::Card {
            let row = part("div", "flex min-w-0 flex-wrap items-center gap-x-6 gap-y-3").add(head).all(more);
            strip.add(if any { row.add(group) } else { row })
        } else {
            let strip = strip.add(head).all(more);
            if any { strip.add(group) } else { strip }
        };
        self.dressed(strip.all(self.panel(mood, panels)), mood, held)
    }

    fn side<N>(&self, yours: Option<&str>, mood: &Mood, held: bool, slots: Slots<N>) -> Part<N> {
        let line = self.line();
        let kids = slots.kids;
        let (tag, reach) = if line.href.is_some() { ("a", "after:absolute after:inset-0 after:rounded-[inherit] after:content-[''] rounded-sm focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-current") } else { ("div", "") };
        let mut words = part(tag, tw(&cx(&["font-semibold", reach]), self.p.text_class.as_deref())).put("href", line.href.clone());
        words = if kids.is_empty() { words.say(line.text.clone()) } else { words.all(kids.into_iter().map(Kid::Own)) };
        let room = if self.closes() { "pb-10" } else { "" };
        let base = cx(&["ot-bn-in ot-bn-side relative isolate flex items-center gap-2 pb-4 pl-2 pr-2 pt-4 text-sm leading-none shadow-lg [&_svg]:shrink-0", room, &self.surface()]);
        let mut strip = part("div", tw(&base, yours)).when(self.spot.left, "data-bn-left", "").when(line.href.is_some(), "data-bn-link", "").all(self.lead(false));
        if let Some(label) = &line.label {
            strip = strip.add(self.pill(label, ""));
        }
        self.dressed(strip.add(words), mood, held)
    }

    fn ribbon<N>(&self, yours: Option<&str>, slots: Slots<N>) -> Part<N> {
        let line = self.line();
        let turn = if self.spot.left == self.spot.low { "rotate-45 rtl:-rotate-45" } else { "-rotate-45 rtl:rotate-45" };
        let (hand, edge) = (if self.spot.left { "-start-12" } else { "-end-12" }, if self.spot.low { "bottom-5" } else { "top-5" });
        let base = cx(&["ot-bn-in pointer-events-auto absolute isolate flex w-40 items-center justify-center py-1 text-center text-xs font-semibold shadow-md", turn, hand, edge, &self.surface()]);
        let mut strip = part("div", tw(&base, yours)).put("data-bn-skin", self.skin.map(Into::into));
        strip = match slots.kids.is_empty() {
            true => strip.say(if line.text.is_empty() { line.label.unwrap_or_default() } else { line.text }),
            false => strip.all(slots.kids.into_iter().map(Kid::Own)),
        };
        for kid in self.layers() {
            strip = strip.add(kid);
        }
        strip
    }

    fn island<N>(&self, yours: Option<&str>, seat: &Seat, mood: &Mood, held: bool, slots: Slots<N>) -> Part<N> {
        let grown = self.grown(seat);
        let line = self.line();
        let Slots { kids, reveal, panels } = slots;
        let id = |name: &str| format!("{}-{name}", self.uid);
        let word = self.p.short.clone().or_else(|| line.title.clone()).unwrap_or_else(|| line.text.clone());
        let mut pill = does("ot-bn-pill", Deed::Grow).set("id", id("pill")).set("aria-expanded", if grown { "true" } else { "false" }).set("aria-controls", id("body")).when(grown, "inert", "").all(self.lead(false));
        if let (Some(label), true) = (&line.label, self.kind.is_some_and(|kind| kind.dot)) {
            pill = pill.add(self.pill(label, ""));
        }
        pill = pill.add(part("span", "min-w-0 truncate").say(word));
        pill = match (self.clock(true), self.meter()) {
            (Some(clock), _) => pill.add(clock),
            (_, Some(meter)) => pill.add(meter),
            _ => pill.all(self.tally(held)),
        };
        let mut words = part("div", "grid min-w-0 flex-1 gap-0.5").add(part("p", tw("text-[0.9375rem] font-semibold leading-snug", self.p.title_class.as_deref())).say(line.title.clone().unwrap_or_else(|| line.text.clone())));
        if line.title.is_some() || !kids.is_empty() {
            let body = part("div", tw(&cx(&["leading-normal", dim(&self.paint)]), self.p.text_class.as_deref()));
            words = words.add(if kids.is_empty() { body.say(line.text.clone()) } else { body.all(kids.into_iter().map(Kid::Own)) });
        }
        if let Some(label) = &line.label {
            words.kids.insert(0, part("div", "mb-1.5 flex").add(self.pill(label, "")).into());
        }
        words = words.add(part("div", "mt-0.5 flex empty:hidden").all(self.tally(held)));
        let shrink = does(&cx(&[TOOL, "size-8 -me-1 -mt-1"]), Deed::Shrink).set("id", id("shrink")).set("aria-label", self.say("Make it small")).add(sign("inline-flex", icons::minimize_2()));
        let head = part("div", "flex items-start gap-3 text-sm").all(self.lead(false)).add(words).add(shrink);
        let mut body = part("div", tw("ot-bn-body-in", self.p.panel_class.as_deref())).add(head);
        body = body.all([self.clock(false), self.meter()].into_iter().flatten()).all(panels.into_iter().map(Kid::Own));
        let buttons = self.buttons(mood, false);
        if !buttons.is_empty() || reveal.is_some() {
            body = body.add(part("div", "flex flex-wrap gap-2 [&>*]:flex-1").all(buttons).all(reveal.into_iter().map(Kid::Own)));
        }
        if let Some(link) = self.link(&line) {
            body = body.add(part("div", "text-sm").add(link));
        }
        let ground = if self.skin.is_some() { cx(&[SKINNED, well(&self.paint)]) } else { "[--bn-well:rgb(255_255_255/0.16)]".into() };
        let mut isle = part("div", tw(&cx(&["ot-bn-in ot-bn-isle", &ground]), yours)).put("data-bn-skin", self.skin.map(Into::into)).when(grown, "data-bn-big", "");
        isle = isle.add(pill).add(part("div", "ot-bn-body").set("id", id("body")).when(!grown, "inert", "").add(body));
        for layer in self.layers() {
            isle = isle.add(layer);
        }
        isle.all(self.bits(mood))
    }

    fn nub<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let text = self.has("fold").then(|| self.own(&self.p.mini, "Show the message"))?;
        let class = if self.skin.is_some() { "ot-bn-nub".to_string() } else { cx(&["ot-bn-nub", &still(self.paint.tone.solid)]) };
        let mut nub = does(&class, Deed::Fold).set("id", format!("{}-nub", self.uid)).when(!mood.small, "inert", "").when(self.p.mini.is_none(), "aria-label", &text).when(self.spot.low, "data-bn-low", "");
        if let Some(icon) = self.icon() {
            nub = nub.add(sign("inline-flex [&_svg]:size-3.5", icon));
        }
        if self.p.mini.is_some() {
            nub = nub.say(text);
        }
        Some(nub.add(sign("inline-flex [&_svg]:size-3.5", if self.spot.low { icons::chevron_up() } else { icons::chevron_down() })))
    }

    fn reopen<N>(&self, shows: bool) -> Option<Part<N>> {
        let text = self.p.again.clone()?;
        let ready = self.p.pulse.as_ref().map_or(true, |pulse| !pulse.waiting && !pulse.early());
        let mut button = does(&cx(&["ot-bn-again", PAPER, RAISED]), Deed::Again).set("id", format!("{}-again", self.uid)).when(shows || !ready, "inert", "");
        if let Some(icon) = self.icon() {
            button = button.add(sign("inline-flex [&_svg]:size-4", icon));
        }
        Some(button.say(text))
    }

    pub fn whole<N>(&self, seat: &Seat, mood: &Mood, held: bool, slots: Slots<N>) -> Part<N> {
        let shows = self.shows(seat);
        let spot = &self.spot;
        let alone = !held && !self.has("close") && !spot.under && self.bar().is_none() && matches!(spot.place, Place::Flow | Place::Foot | Place::Inline) && !self.has("enter");
        let mut root = if alone {
            self.flat((spot.plain(), self.p.look.class.as_deref()), seat, mood, held, slots)
        } else {
            let (placed, painted) = split(self.p.look.class.as_deref());
            let painted = Some(painted.as_str());
            let strip = match spot.place {
                Place::Card | Place::Corner => self.stack(painted, mood, held, slots),
                Place::Side => self.side(painted, mood, held, slots),
                Place::Ribbon => self.ribbon(painted, slots),
                Place::Island => self.island(painted, seat, mood, held, slots),
                _ => self.flat((if spot.place == Place::Notch { "ot-bn-in pointer-events-auto relative w-fit justify-self-center" } else { "ot-bn-in relative" }, painted), seat, mood, held, slots),
            };
            let away = self.p.pulse.as_ref().is_some_and(|pulse| pulse.away);
            let mut shell = part("div", tw(&cx(&["ot-bn", &spot.shell()]), Some(&placed)))
                .set("data-bn-way", spot.moves())
                .when(!shows, "data-bn-shut", "")
                .when(mood.small, "data-bn-small", "")
                .when(self.p.pulse.as_ref().is_some_and(|pulse| pulse.waiting), "data-bn-waiting", "")
                .when(self.has("enter") || !spot.pushes() && !mood.moved, "data-bn-enter", "")
                .when(away, "data-bn-away", "");
            if held {
                shell = shell.on("keydown", Act::Strip(Deed::Key));
            }
            if spot.place == Place::Notch {
                shell = shell.when(spot.low, "data-bn-low", "").add(part("span", cx(&["ot-bn-line", self.paint.tone.fill])).set("aria-hidden", "true"));
            }
            shell.add(strip).all([self.nub(mood), self.reopen(shows)].into_iter().flatten())
        };
        let paused = self.p.pulse.as_ref().is_some_and(|pulse| pulse.hidden);
        if self.lines().len() > 1 && paused {
            root = root.set("data-bn-sleep", "");
        }
        let id = if self.uid.is_empty() { self.p.look.id.clone() } else { Some(self.root()) };
        root = root.when(held && self.p.again.is_some(), "tabindex", "-1").set("role", "region").set("aria-label", self.named()).put("id", id).put("style", self.vars());
        let mut sheet = strip_css::sheet(&root);
        if let Some(bar) = self.bar() {
            sheet.push_str(&strip_css::pushed(bar, spot.sticky || spot.place == Place::Over, self.has("hides")));
        }
        if !sheet.is_empty() {
            root.kids.insert(0, Kid::Part(part("style", "").add(Kid::Text(sheet))));
        }
        root.main = true;
        root
    }

    fn named(&self) -> String {
        let kind = match (self.kind, self.p.pulse.as_ref().map(|pulse| pulse.net)) {
            (_, Some(Net::Lost | Net::Back)) => "Connection",
            (Some(kind), _) if kind.name == "cookies" => "Cookies",
            _ => "Announcement",
        };
        self.p.name.clone().unwrap_or_else(|| self.say(kind))
    }
}
