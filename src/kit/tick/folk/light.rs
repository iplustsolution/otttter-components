use super::super::{part, Kid, Part};
use super::{mark, plus, sentence, size_in, Avatars, Bit, Person};
use crate::kit::form::{POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::many_css::{hex, hue};
use crate::kit::tick::folk_css::{self as css, SKIN_NAMES};
use crate::kit::{cx, display::calm, presence::presence, Avatar};
use crate::{icons, Look, Num, Radius, Size, Visual};

pub type Maker<'a, N> = &'a dyn Fn(Avatar<N>, bool) -> N;

pub(super) const SIDES: [&str; 5] = ["[--fk-s:1.5rem] [--fk-g:1.5px]", "[--fk-s:2rem] [--fk-g:2px]", "[--fk-s:2.5rem] [--fk-g:2px]", "[--fk-s:3rem] [--fk-g:2.5px]", "[--fk-s:4rem] [--fk-g:3px]"];
const REMS: [f64; 5] = [1.5, 2.0, 2.5, 3.0, 4.0];
const LETTERS: [&str; 5] = ["text-[0.625rem]", "text-xs", "text-sm", "text-base", "text-xl"];
const WORDS: [&str; 5] = ["text-xs", "text-xs", "text-sm", "text-sm", "text-base"];
const LAYOUTS: [&str; 7] = ["orbit", "pile", "honeycomb", "cascade", "tile", "cursors", "grid"];
const PULLS: [(&str, &str); 21] = [
    ("space-x-0", "0rem"), ("-space-x-0", "0rem"), ("-space-x-px", "-1px"), ("-space-x-0.5", "-.125rem"), ("-space-x-1", "-.25rem"), ("-space-x-1.5", "-.375rem"), ("-space-x-2", "-.5rem"), ("-space-x-2.5", "-.625rem"), ("-space-x-3", "-.75rem"),
    ("-space-x-3.5", "-.875rem"), ("-space-x-4", "-1rem"), ("-space-x-5", "-1.25rem"), ("-space-x-6", "-1.5rem"), ("-space-x-7", "-1.75rem"), ("-space-x-8", "-2rem"), ("space-x-0.5", ".125rem"), ("space-x-1", ".25rem"), ("space-x-1.5", ".375rem"),
    ("space-x-2", ".5rem"), ("space-x-3", ".75rem"), ("space-x-4", "1rem"),
];
const HOLE: &str = "radial-gradient(circle_calc(var(--fk-s)/2_+_var(--fk-g)),#0000_calc(100%_-_.5px),#000)";
const DOTS: &str = "radial-gradient(circle_var(--fk-p,0px),#0000_calc(100%_-_.5px),#000),radial-gradient(circle_var(--fk-q,0px),#0000_calc(100%_-_.5px),#000)";
const DOTS_AT: &str = "calc(var(--fk-u)_-_var(--fk-s)_*_2.5)_calc(var(--fk-s)_*_-.645),calc(var(--fk-v)_-_var(--fk-s)_*_2.5)_calc(var(--fk-s)_*_-.645)";
const LEAN: &str = "[text-indent:calc((min(var(--fk-s),var(--fk-r))_-_min(var(--fk-s),var(--fk-l)))_*_.7)]";
const RIGHT: &str = "min(var(--fk-s),var(--fk-x)_-_var(--fk-g))";
const LEFT: &str = "max(0px,var(--fk-s)_-_var(--fk-y)_+_var(--fk-g))";
const HOT: &str = ":is(:hover,:focus-visible,:has(:focus-visible))";

pub(super) const SEAT: &str = "relative inline-flex shrink-0";

pub(super) fn corner(size: Size, radius: Option<Radius>) -> Option<&'static str> {
    Some(match radius? {
        Radius::None => size.pick(["[--fk-c:.375rem]", "[--fk-c:.375rem]", "[--fk-c:.5rem]", "[--fk-c:.75rem]", "[--fk-c:1rem]"]),
        Radius::Sm => "[--fk-c:.375rem]",
        Radius::Md => "[--fk-c:.5rem]",
        Radius::Lg => "[--fk-c:.75rem]",
        Radius::Xl => "[--fk-c:1rem]",
        Radius::Full => return None,
    })
}

pub(super) struct Cut {
    pub first: bool,
    pub spread: bool,
    pub lift: bool,
    pub stacked: bool,
}

pub(super) fn cut(look: &Look, size: Size, how: &Cut) -> (String, Option<String>) {
    let square = corner(size, look.radius);
    let mut mine = look.class.clone();
    let mut pull = None;
    let mut own = false;
    if let Some(class) = &look.class {
        let found = class.split_whitespace().find(|word| word.trim_start_matches('-').starts_with("space-x-"));
        if let Some(word) = found {
            pull = PULLS.iter().find(|(name, _)| *name == word).map(|(_, far)| *far);
            own = pull.is_none();
            if !own {
                mine = Some(class.split_whitespace().filter(|other| *other != word).collect::<Vec<_>>().join(" "));
            }
        }
    }
    let step = match pull {
        Some(far) => format!("[--fk-n:calc(var(--fk-s)_+_{far})]"),
        None if look.has("tight") => "[--fk-n:calc(var(--fk-s)_*_.58)]".into(),
        None if look.has("loose") => "[--fk-n:calc(var(--fk-s)_*_.9)]".into(),
        None => "[--fk-n:calc(var(--fk-s)_*_.75)]".into(),
    };
    let mut out: Vec<String> = vec!["isolate flex items-center".into(), SIDES[size as usize].into(), step];
    out.extend(square.map(Into::into));
    if own {
        return (out.join(" "), mine);
    }
    let away = "calc(var(--fk-s)_*_1.2)";
    let mut add = |rule: String| out.push(rule);
    add("[&>*+*]:ms-[calc(var(--fk-n)_-_var(--fk-s))]".into());
    add("[&>*]:transition-[margin,translate] [&>*]:duration-250 [&>*]:ease-[cubic-bezier(.2,.9,.3,1)] motion-reduce:[&>*]:transition-none".into());
    add("[&>*]:[--fk-x:var(--fk-r)] [&>*]:[--fk-y:var(--fk-l)] rtl:[&>*]:[--fk-x:var(--fk-l)] rtl:[&>*]:[--fk-y:var(--fk-r)]".into());
    if how.first {
        add(format!("[--fk-r:{away}] [--fk-l:var(--fk-n)] [&>:first-child]:[--fk-l:{away}] [&>{HOT}]:[--fk-l:{away}] [&>:has(+{HOT})]:[--fk-r:var(--fk-n)]"));
    } else {
        add(format!("[--fk-r:var(--fk-n)] [--fk-l:{away}] [&>:last-child]:[--fk-r:{away}] [&>{HOT}]:[--fk-r:{away}] [&>{HOT}+*]:[--fk-l:var(--fk-n)]"));
    }
    add(format!("[&>{HOT}]:z-20!"));
    if how.stacked {
        add((1..=9).map(|at| format!("[&>:nth-child({at})]:z-{}", 10 - at)).collect::<Vec<_>>().join(" "));
        let (dot, mark) = ("calc(var(--fk-s)_*_.14_+_var(--fk-g))", "calc(var(--fk-s)_*_.21_+_var(--fk-g))");
        add(format!("[&>[data-hole=dot]]:[--fk-p:{dot}] [&>[data-hole=dot]+*]:[--fk-q:{dot}] [&>[data-hole=mark]]:[--fk-p:{mark}] [&>[data-hole=mark]+*]:[--fk-q:{mark}]"));
        add("[&>*]:[--fk-u:calc(var(--fk-s)_*_.855)] rtl:[&>*]:[--fk-u:calc(var(--fk-s)_*_.145)] [&>*]:[--fk-v:calc(var(--fk-s)_*_.855_-_var(--fk-n))] rtl:[&>*]:[--fk-v:calc(var(--fk-s)_*_.145_+_var(--fk-n))]".into());
    }
    if how.spread {
        add("hover:[--fk-n:calc(var(--fk-s)_+_.25rem)] [&>:hover]:-translate-y-1".into());
    }
    if how.lift {
        add("[&>:hover]:-translate-y-[calc(var(--fk-s)_*_.12)] [&>:hover~*]:translate-x-[calc(var(--fk-s)_-_var(--fk-n)_+_var(--fk-g))] rtl:[&>:hover~*]:-translate-x-[calc(var(--fk-s)_-_var(--fk-n)_+_var(--fk-g))]".into());
        add(format!("[&>:hover+*]:[--fk-l:{away}]!"));
    }
    let cover = "[&>*>:first-child]:";
    let mut layers = |image: String, size: String, at: String, mix: &str| {
        add(format!("{cover}[mask-image:{image}] {cover}[mask-size:{size}] {cover}[mask-position:{at}] {cover}[mask-composite:{mix}] {cover}[mask-repeat:no-repeat]"));
        add(format!("{cover}{LEAN} {cover}transition-[mask-position,mask-size,opacity,scale,text-indent]{cover}duration-250 {cover}ease-[cubic-bezier(.2,.9,.3,1)] motion-reduce:{cover}transition-none"));
    };
    let (dots, dots_size, dots_at, dots_mix) =
        if how.stacked { (format!("{DOTS},"), "500%_300%,500%_300%,", format!("{DOTS_AT},"), "intersect,intersect,") } else { (String::new(), "", String::new(), "") };
    if square.is_some() {
        let turn = "calc(var(--fk-c)_+_var(--fk-g))";
        let bend = |at: &str| format!("radial-gradient(circle_{turn}_at_{at},#0000_calc(100%_-_.5px),#000)");
        let tile = "calc(var(--fk-c)_+_var(--fk-g)_+_1px)_var(--fk-c)";
        layers(
            format!("{dots}linear-gradient(#000,#000),{},{},{},{}", bend("100%_100%"), bend("100%_0"), bend("0_100%"), bend("0_0")),
            format!("{dots_size}calc({RIGHT}_-_{LEFT})_100%,{tile},{tile},{tile},{tile}"),
            format!("{dots_at}{LEFT}_0,calc({RIGHT}_-_1px)_0,calc({RIGHT}_-_1px)_100%,calc({LEFT}_-_var(--fk-c)_-_var(--fk-g))_0,calc({LEFT}_-_var(--fk-c)_-_var(--fk-g))_100%"),
            &format!("{dots_mix}add,add,add,add,add"),
        );
    } else {
        layers(
            format!("{dots}{HOLE},{HOLE}"),
            "500%_300%".into(),
            format!("{dots_at}calc(var(--fk-s)_*_-2_+_var(--fk-x))_calc(var(--fk-s)_*_-1),calc(var(--fk-s)_*_-2_-_var(--fk-y))_calc(var(--fk-s)_*_-1)"),
            "intersect",
        );
        add(format!("{cover}[mask-clip:no-clip]"));
    }
    (out.join(" "), mine)
}

enum Seat<N> {
    One(Box<Person>),
    Own(N),
}

struct Stage<'a, N> {
    p: &'a Avatars<()>,
    size: Size,
    make: Maker<'a, N>,
    tips: bool,
    apart: bool,
    skins: String,
}

fn blank<N>(tag: &'static str, class: &str) -> Part<N> {
    part(tag, class)
}

fn dot<N>(key: &str) -> Option<Kid<N>> {
    presence(key).map(|one| Kid::Draw(one.svg().replacen("fill=\"currentColor\"", &format!("fill=\"{}\"", bright(key, hue(one.color))), 1)))
}

fn bright(key: &str, name: &'static str) -> String {
    match key {
        "online" | "ok" | "mobile" => "#10b981".into(),
        "away" | "slow" => "#f59e0b".into(),
        "offline" | "unknown" => "#a8a29e".into(),
        _ => hex(name).into(),
    }
}

pub(super) fn state<N>(person: &Person) -> Option<Part<N>> {
    let one = person.presence()?;
    let mut line = blank("small", "");
    if let Some(kid) = dot(one.key) {
        line = line.add(kid);
    }
    Some(line.say(one.say))
}

pub(super) fn tip<N>(person: &Person, apart: bool, more: Option<String>) -> Part<N> {
    blank("span", "ot-fk-tip").set("aria-hidden", "true").when(apart, "data-own", "true").add(blank("span", "").say(person.name.clone()))
        .all(person.text.as_ref().map(|text| blank("small", "").say(text.clone())))
        .all(more.map(|text| blank("small", "").say(text)))
        .all(state(person))
}

pub(super) fn badge<N>(text: &str) -> Part<N> {
    let one = mark(text);
    let made = blank("span", "ot-fk-mark").set("data-kind", one.kind);
    let made = if one.say.is_empty() { made.set("aria-hidden", "true") } else { made.set("role", "img").set("aria-label", one.say) };
    made.add(Kid::from(one.draw))
}

fn lamp<N>(person: &Person) -> Option<Part<N>> {
    let one = person.presence()?;
    Some(blank("span", "ot-fk-mark").set("data-kind", "dot").set("role", "img").set("aria-label", one.say).all(dot(one.key)))
}

fn dial<N>(share: f64) -> Part<N> {
    let left = 59.69 * (1.0 - share);
    blank("span", "contents").set("aria-hidden", "true").add(Kid::Draw(format!(
        "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"3.4\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9.5\" opacity=\".2\"/><circle cx=\"12\" cy=\"12\" r=\"9.5\" stroke-dasharray=\"59.69\" stroke-dashoffset=\"{left:.1}\" stroke-linecap=\"round\"/></svg>"
    )))
}

fn ringed<N>(share: f64, color: &str) -> Kid<N> {
    let left = 115.61 * (1.0 - share);
    Kid::Draw(format!(
        "<svg viewBox=\"0 0 40 40\" class=\"ot-fk-ringed\" aria-hidden=\"true\"><circle cx=\"20\" cy=\"20\" r=\"18.4\" fill=\"none\" stroke=\"currentColor\" stroke-opacity=\".14\" stroke-width=\"3.2\"/><circle cx=\"20\" cy=\"20\" r=\"18.4\" fill=\"none\" stroke=\"{color}\" stroke-width=\"3.2\" stroke-dasharray=\"115.61\" stroke-dashoffset=\"{left:.1}\" stroke-linecap=\"round\" transform=\"rotate(-90 20 20)\"/></svg>"
    ))
}

impl<N> Stage<'_, N> {
    fn round(&self) -> &'static str {
        Avatar::<()> { look: Look { size: self.size, radius: self.p.look.radius, ..Look::default() }, ..Avatar::default() }.round()
    }

    fn cover(&self, person: &Person, size: Size, plain: bool) -> Kid<N> {
        let p = self.p;
        let mut look = Look { size, radius: p.look.radius, color: person.color.or(p.look.color), variant: p.look.variant, ..Look::default() };
        if person.ring || p.has("ring") {
            look.words.push("ring");
        }
        let own = Avatar { look, name: Some(person.name.clone()), src: person.src.clone(), icon: person.icon.clone(), art: person.drawn(p.art.as_deref()), ..Avatar::default() };
        let tone = own.color().tone();
        let made = (self.make)(own, self.tips || plain);
        if plain || (person.level.is_none() && !person.speaking && self.skins.is_empty()) {
            return Kid::Own(made);
        }
        let mut cover = blank("span", &cx(&["ot-fk-cover", self.round(), if self.skins.is_empty() { "" } else { tone.ink }]))
            .when(person.speaking, "data-talk", "true")
            .when(!self.skins.is_empty(), "data-skin", &self.skins)
            .add(Kid::Own(made));
        if let Some(share) = person.level {
            cover = cover.add(ringed(share, if share >= 1.0 { "#10b981" } else { "#3b82f6" }));
        }
        Kid::Part(cover)
    }

    fn seat(&self, seat: Seat<N>, class: &str) -> Part<N> {
        let base = crate::tw(&cx(&[SEAT, class]), self.p.item_class.as_deref());
        let person = match seat {
            Seat::Own(node) => return blank("span", &cx(&[&base, "size-(--fk-s) [&>*]:size-full!"])).add(Kid::Own(node)),
            Seat::One(person) => *person,
        };
        let hole = if person.mark.is_some() { Some("mark") } else { person.status.as_ref().map(|_| "dot") };
        let made = match &person.href {
            Some(href) => blank("a", &cx(&[&base, self.round(), "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current"])).set("href", href.clone()),
            None => blank("span", &base),
        };
        made.put("data-hole", hole.map(Into::into))
            .add(self.cover(&person, self.size, false))
            .all(person.mark.as_deref().map(badge).or_else(|| lamp(&person)))
            .all(self.tips.then(|| tip(&person, self.apart, person.count.map(|count| Num(count).to_string()))))
    }

    fn seats(&self, seats: Vec<Seat<N>>, class: &str) -> Vec<Part<N>> {
        let mut seen: Vec<String> = Vec::new();
        let keyed = self.p.has("pop");
        seats
            .into_iter()
            .map(|seat| {
                let key = match (&seat, keyed) {
                    (Seat::One(person), true) => {
                        let copies = seen.iter().filter(|name| **name == person.name).count();
                        seen.push(person.name.clone());
                        Some(format!("{} {copies}", person.name))
                    }
                    _ => None,
                };
                let made = self.seat(seat, class);
                match key {
                    Some(key) => made.key(key),
                    None => made,
                }
            })
            .collect()
    }

    fn bubble(&self, text: String) -> Part<N> {
        blank("span", &crate::tw(
            &cx(&[
                "inline-flex size-(--fk-s) shrink-0 select-none items-center justify-center bg-stone-200 font-semibold tabular-nums text-stone-700 dark:bg-stone-700 dark:text-stone-100",
                if text.len() > 4 { "text-[calc(var(--fk-s)*.27)]" } else { LETTERS[self.size as usize] },
                self.round(),
            ]),
            self.p.more_class.as_deref(),
        ))
        .set("dir", "ltr")
        .say(text)
    }

    fn more(&self, rest: usize, all: usize, panel: Option<&str>) -> Part<N> {
        let text = plus(rest);
        let say = format!("{rest} {}", self.p.word("more"));
        if let Some(id) = panel {
            return blank("button", &cx(&[SEAT, "ot-fk-door [anchor-name:--ot]"])).set("type", "button").set("popovertarget", id).set("aria-haspopup", "dialog").set("aria-label", format!("Show all {all} people")).add(self.bubble(text));
        }
        if let Some(href) = &self.p.more_href {
            return blank("a", &cx(&[SEAT, "ot-fk-door"])).set("href", href.clone()).set("aria-label", say).add(self.bubble(text));
        }
        blank("span", SEAT).set("role", "img").set("aria-label", say.clone()).set("title", say).add(self.bubble(text))
    }

    fn row(&self, person: &Person, size: Size, rank: Option<usize>, top: f64) -> Part<N> {
        let state = person.presence();
        let words = blank("span", "ot-fk-who")
            .add(blank("b", "").say(person.name.clone()))
            .all(person.text.as_ref().map(|text| blank("small", "").say(text.clone())))
            .all(person.level.or_else(|| person.count.filter(|_| rank.is_some() && top > 0.0).map(|count| (count / top).clamp(0.0, 1.0))).map(|share| {
                blank("span", "contents").set("aria-hidden", "true").add(Kid::Draw(format!("<svg class=\"ot-fk-bar\" aria-hidden=\"true\"><rect width=\"100%\" height=\"100%\" rx=\"3\"/><rect width=\"{:.1}%\" height=\"100%\" rx=\"3\"/></svg>", share * 100.0)))
            }));
        let end = match (person.count, state) {
            (Some(count), _) => Some(blank("span", "ot-fk-end").when(rank.is_some(), "data-big", "true").say(crate::kit::grouped(count))),
            (None, Some(one)) => {
                let line = blank("span", "ot-fk-end").say(one.say);
                Some(match dot(one.key) {
                    Some(kid) => Part { kids: std::iter::once(kid).chain(line.kids).collect(), ..line },
                    None => line,
                })
            }
            _ => None,
        };
        let face = blank("span", &cx(&[SEAT, SIDES[size as usize]])).add(blank("span", "inline-flex").set("aria-hidden", "true").add(self.cover(person, size, true))).all(person.mark.as_deref().map(badge));
        let line = match &person.href {
            Some(href) => blank("a", "ot-fk-row").set("href", href.clone()),
            None => blank("span", "ot-fk-row"),
        };
        blank("li", self.p.item_class.as_deref().unwrap_or_default()).add(
            line.all(rank.map(|at| blank("span", "ot-fk-rank").set("data-at", at.to_string()).say(at.to_string()))).add(face).add(words).all(end),
        )
    }

    fn rows(&self, people: &[Person], size: Size, ranked: bool) -> Vec<Part<N>> {
        let top = people.iter().filter_map(|person| person.count).fold(0.0, f64::max);
        let mut out = Vec::new();
        for (group, some) in groups(people) {
            if let Some(name) = &group {
                out.push(blank("p", "ot-fk-head").say(name.clone()).add(blank("span", "").say(some.len().to_string())));
            }
            let mut list = blank("ul", "ot-fk-list").put("aria-label", group);
            for (at, person) in some.into_iter().enumerate() {
                list = list.add(self.row(person, size, ranked.then_some(at + 1), top));
            }
            out.push(list);
        }
        out
    }

    fn panel(&self, id: &str, people: &[Person], total: usize) -> Part<N> {
        let title = self.p.label.clone().unwrap_or_else(|| capital(self.p.word("people")));
        blank("div", &crate::tw(&cx(&["ot-fk-panel", POP_CARD, POP_MOTION, POP_SURFACE]), self.p.panel_class.as_deref()))
            .set("id", id)
            .set("popover", "auto")
            .set("role", "dialog")
            .set("aria-label", title.clone())
            .add(blank("p", "ot-fk-title").say(title).add(blank("span", "").say(total.to_string())))
            .all(self.rows(people, Size::Sm, false))
    }
}

pub(super) fn capital(text: &str) -> String {
    let mut left = text.chars();
    left.next().map(|first| first.to_uppercase().chain(left).collect()).unwrap_or_default()
}

pub(super) fn groups(people: &[Person]) -> Vec<(Option<String>, Vec<&Person>)> {
    let mut out: Vec<(Option<String>, Vec<&Person>)> = Vec::new();
    for person in people {
        match out.iter_mut().find(|(name, _)| *name == person.group) {
            Some((_, some)) => some.push(person),
            None => out.push((person.group.clone(), vec![person])),
        }
    }
    out
}

fn given(value: Option<Num>) -> Option<usize> {
    value.map(|value| value.get().max(0.0) as usize)
}

struct Room<'a, N> {
    stage: Stage<'a, N>,
    layout: &'static str,
    people: Vec<Person>,
    total: usize,
    panel: Option<String>,
    first: bool,
    stacked: bool,
}

impl<N> Room<'_, N> {
    fn stack(&self, mut seats: Vec<Seat<N>>, rest: usize, extra: &str, mine: bool) -> Part<N> {
        let p = self.stage.p;
        let how = Cut { first: self.first, spread: p.has("spread"), lift: p.has("lift"), stacked: self.stacked };
        let (class, own) = cut(&p.look, self.stage.size, &how);
        let class = cx(&[&class, extra]);
        let class = if mine { crate::tw(&class, own.as_deref()) } else { class };
        let all = seats.len();
        let late = if p.has("expand") && rest > 0 { seats.split_off(given(p.max).unwrap_or(all).min(all)) } else { Vec::new() };
        let hidden = !late.is_empty();
        let mut flow = blank("div", &cx(&[&class, if hidden { "group/fk" } else { "" }])).all(self.stage.seats(seats, ""));
        if hidden {
            flow = flow.all(self.stage.seats(late, "hidden! group-has-checked/fk:inline-flex! transition-[opacity,scale,translate,margin] starting:scale-50 starting:opacity-0"));
            let count = rest.to_string();
            let toggle = blank("label", &cx(&[SEAT, "cursor-pointer", self.stage.round(), "has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-current"]))
                .add(self.stage.bubble(String::new()).add(blank("span", "group-has-checked/fk:hidden").set("aria-hidden", "true").say(format!("+{count}"))).add(
                    blank("span", "hidden group-has-checked/fk:inline-flex [&_svg]:size-[1.1em]").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::minus().stroke_width(2.6)))),
                ))
                .add(blank("input", "sr-only").set("type", "checkbox").set("aria-label", format!("Show {count} {}", p.word("more"))));
            return flow.add(toggle);
        }
        if rest > 0 {
            flow = flow.add(self.stage.more(rest, self.total, self.panel.as_deref()));
        }
        flow
    }

    fn fitted(&self, seats: Vec<Seat<N>>, rest: usize) -> (Part<N>, String, String) {
        let given = seats.len();
        let look = &self.stage.p.look;
        let side = REMS[self.stage.size as usize];
        let step = side * if look.has("tight") { 0.58 } else if look.has("loose") { 0.9 } else { 0.75 };
        let key = format!("{}-{given}-{}-{:.0}", self.stage.size.name(), usize::from(rest > 0), step * 1000.0);
        let mut flow = self.stack(seats, 0, "ot-fk-flow", false);
        for shown in 1..=given {
            let left = given - shown + rest;
            if left > 0 {
                flow = flow.add(self.stage.more(left, self.total, None).set("data-b", shown.to_string()));
            }
        }
        (flow, css::fit(&key, side, step, given, rest), key)
    }

    fn telling(&self) -> Option<Part<N>> {
        let p = self.stage.p;
        let names: Vec<String> = self.people.iter().map(|person| if p.has("short") { person.name.split_whitespace().next().unwrap_or_default().to_string() } else { person.name.clone() }).collect();
        let typing = p.has("typing");
        if !(typing || p.say.is_some() || p.before.is_some()) || self.total == 0 {
            return None;
        }
        let bits = sentence(&names, self.total, given(p.spell).unwrap_or(2), &|key| p.word(key).to_string());
        let mut line = blank("span", "").all(p.before.as_ref().map(|text| Kid::Text(format!("{text} "))));
        for bit in bits {
            line = match bit {
                Bit::Text(text) => line.say(text),
                Bit::Name(name) => line.add(blank("b", "").say(name)),
                Bit::More(text) => match (&self.panel, &p.more_href) {
                    (Some(id), _) => line.add(blank("button", "ot-fk-more [anchor-name:--ot]").set("type", "button").set("popovertarget", id.clone()).set("aria-haspopup", "dialog").say(text)),
                    (None, Some(href)) => line.add(blank("a", "ot-fk-more").set("href", href.clone()).say(text)),
                    _ => line.add(blank("b", "").say(text)),
                },
            };
        }
        let end = if typing { Some(p.word(if self.total == 1 { "is typing" } else { "are typing" })) } else { p.say.as_deref() };
        Some(line.all(end.map(|text| Kid::Text(if text.starts_with([',', '.', '!', ':']) { text.to_string() } else { format!(" {text}") }))))
    }

    fn online(&self) -> Option<Part<N>> {
        let p = self.stage.p;
        let count = given(p.online).or_else(|| p.has("online").then(|| self.people.iter().filter(|person| person.here()).count()))?;
        let mut line = blank("span", "ot-fk-here");
        if let Some(kid) = dot(if count > 0 { "online" } else { "offline" }) {
            line = line.add(kid);
        }
        Some(line.say(format!("{count} {}", p.word("online"))))
    }

    fn caption(&self) -> Option<Part<N>> {
        let p = self.stage.p;
        let lines: Vec<Part<N>> = [self.telling(), self.online()].into_iter().flatten().collect();
        if lines.is_empty() && p.text.is_none() {
            return None;
        }
        let first = lines.is_empty();
        Some(blank("div", &crate::tw(&cx(&["ot-fk-say", WORDS[self.stage.size as usize]]), p.text_class.as_deref())).when(p.has("typing"), "role", "status").all(lines).all(p.text.as_ref().map(|text| blank(if first { "span" } else { "small" }, "").say(text.clone()))))
    }

    fn invite(&self) -> Option<Part<N>> {
        let p = self.stage.p;
        let say = p.add.clone().or_else(|| (p.add_href.is_some() || p.onadd.is_some()).then(|| "Add people".into()))?;
        let class = cx(&[
            "inline-flex size-(--fk-s) shrink-0 cursor-pointer items-center justify-center border-[1.5px] border-dashed border-current/35 opacity-75 transition hover:border-solid hover:bg-current/[0.06] hover:opacity-100 active:scale-95 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current motion-reduce:transition-none [&_svg]:size-[46%]",
            self.stage.round(),
        ]);
        let made = match &p.add_href {
            Some(href) => blank("a", &class).set("href", href.clone()),
            None => Part { main: true, ..blank("button", &class).set("type", "button") },
        };
        Some(made.set("aria-label", say.clone()).set("title", say).add(Kid::from(Visual::from(icons::plus()))))
    }

    fn meter(&self) -> Option<Part<N>> {
        let share = self.stage.p.progress?.get().clamp(0.0, 1.0);
        let text = format!("{:.0}%", share * 100.0);
        Some(blank("span", &cx(&["ot-fk-dial", WORDS[self.stage.size as usize]])).set("role", "progressbar").set("aria-label", "Progress").set("aria-valuenow", format!("{:.0}", share * 100.0)).set("aria-valuemin", "0").set("aria-valuemax", "100").add(dial(share)).say(text))
    }
}

fn waiting<N>(p: &Avatars<()>, stage: &Stage<'_, N>) -> Part<N> {
    let count = given(p.max).or_else(|| p.names.as_ref().map(|names| names.0.len())).filter(|count| *count > 0).unwrap_or(4).min(12);
    let (class, own) = cut(&p.look, stage.size, &Cut { first: false, spread: false, lift: false, stacked: false });
    let mut flow = blank("div", &crate::tw(&class, own.as_deref())).set("role", "group").set("aria-busy", "true").set("aria-label", p.label.clone().unwrap_or_else(|| "Loading people".into())).put("id", p.look.id.clone());
    for _ in 0..count {
        flow = flow.add(blank("span", SEAT).add(blank("span", &cx(&["block size-(--fk-s) animate-pulse bg-stone-300 motion-reduce:animate-none dark:bg-stone-700", stage.round()]))));
    }
    flow
}

fn nobody<N>(p: &Avatars<()>, stage: &Stage<'_, N>, text: &str) -> Part<N> {
    let ring = blank("span", &cx(&["inline-flex size-(--fk-s) shrink-0 items-center justify-center border-[1.5px] border-dashed border-current/35 [&_svg]:size-[46%]", stage.round()])).set("aria-hidden", "true").add(Kid::from(Visual::from(icons::users())));
    blank("div", &p.look.finish(&cx(&["flex items-center gap-2.5 text-stone-500 dark:text-stone-400", SIDES[stage.size as usize], WORDS[stage.size as usize]]))).set("role", "group").put("aria-label", p.label.clone()).put("id", p.look.id.clone()).add(ring).add(blank("span", "").say(text))
}

pub fn light<N>(mut p: Avatars<N>, make: Maker<'_, N>, class_of: &dyn Fn(&N) -> Option<String>) -> Part<N> {
    let kids = std::mem::take(&mut p.kids);
    let mut p = p.bare();
    let busy = p.busy();
    let layout = if p.has("list") || p.has("ranked") { "list" } else { LAYOUTS.into_iter().find(|name| p.has(name)).unwrap_or(if p.has("named") { "grid" } else { "stack" }) };
    let size = match (p.look.sized, layout) {
        (false, "orbit" | "pile" | "honeycomb" | "tile" | "cascade") => Size::Lg,
        (false, _) => kids.iter().find_map(|kid| class_of(kid).as_deref().and_then(size_in)).unwrap_or(p.look.size),
        _ => p.look.size,
    };
    let skins: Vec<&str> = SKIN_NAMES.into_iter().filter(|name| p.has(name)).collect();
    let apart = matches!(layout, "orbit" | "pile" | "honeycomb" | "cascade");
    if busy {
        return waiting(&p, &Stage { p: &p, size, make, tips: false, apart, skins: String::new() });
    }
    let people = p.people();
    let count = people.len() + kids.len();
    let total = given(p.total).unwrap_or(count);
    let telling = p.has("typing") || p.say.is_some() || p.before.is_some();
    let top = match (given(p.max), layout) {
        (Some(most), _) => most,
        (None, "stack") if telling => 3,
        (None, "tile") => 4,
        _ => count,
    };
    let shown = top.min(count);
    let rest = total.saturating_sub(shown);
    let tips = p.has("tips") && !matches!(layout, "list" | "tile" | "cursors") && !p.has("named");
    let stage = Stage { p: &p, size, make, tips, apart, skins: skins.join(" ") };
    if let (0, 0, Some(text)) = (count, total, &p.empty) {
        return nobody(&p, &stage, text);
    }
    let marks = people.iter().any(|person| person.mark.is_some() || person.status.is_some());
    let covers = !skins.is_empty() || people.iter().any(|person| person.level.is_some() || person.speaking);
    let stacked = layout == "stack" && marks;
    let grouped = people.iter().any(|person| person.group.is_some()) && layout == "stack";
    let door = p.has("everyone") && !people.is_empty() && (rest > 0 || telling || layout == "tile");
    let panel = door.then(|| p.look.id.as_ref().map_or_else(|| format!("people-{}", crate::kit::short_hash(&people.iter().map(|person| person.name.as_str()).chain(p.label.as_deref()).collect::<Vec<_>>().join("|"))), |id| format!("{id}-everyone")));
    let first = if p.has("last") { false } else { p.has("first") || stacked };
    let room = Room { stage, layout, total, panel, first, stacked: stacked && first, people };
    let mut seats: Vec<Seat<N>> = room.people.iter().cloned().map(Box::new).map(Seat::One).chain(kids.into_iter().map(Seat::Own)).collect();
    let mut sheet = Sheet::default();
    sheet.want(tips, css::TIP);
    sheet.want(marks, css::MARK);
    sheet.want(covers, css::COVER);
    sheet.want(!skins.is_empty(), &css::skins(&skins));
    sheet.want(room.panel.is_some() || layout == "list" || grouped, css::LIST);
    sheet.want(room.panel.is_some() || p.more_href.is_some(), css::PANEL);
    sheet.want(p.has("pop"), css::POP);
    let extras = [room.caption(), room.meter(), room.invite()];
    let fits = p.has("fit") && layout == "stack" && !telling && count <= 40;
    let dressed = !sheet.0.is_empty() || extras.iter().any(Option::is_some) || layout != "stack" || p.has("capsule") || fits || grouped;
    let bubble = if telling { 0 } else { rest };
    if !dressed {
        if !p.has("expand") {
            seats.truncate(shown);
        }
        let flow = room.stack(seats, bubble, "", true);
        return flow.set("role", "group").put("aria-label", p.label.clone()).put("id", p.look.id.clone());
    }
    sheet.want(extras.iter().any(Option::is_some), css::SAY);
    if !p.has("expand") || layout != "stack" || grouped {
        seats.truncate(shown);
    }
    let motion = if p.has("pop") { "ot-fk-flow ot-fk-pop" } else { "ot-fk-flow" };
    let mut fitting = None;
    let bodies: Vec<Part<N>> = match layout {
        "stack" if grouped => {
            groups(&room.people)
                .into_iter()
                .map(|(name, some)| {
                    let all = some.len();
                    let most = given(p.max).unwrap_or(all).min(all);
                    let seats = some.into_iter().take(most).cloned().map(Box::new).map(Seat::One).collect();
                    blank("div", "grid gap-1.5").set("role", "group").put("aria-label", name.clone())
                        .all(name.map(|name| blank("p", "ot-fk-head p-0!").say(name).add(blank("span", "").say(all.to_string()))))
                        .add(room.stack(seats, all - most, motion, false))
                })
                .collect()
        }
        "stack" if fits => {
            let (flow, css, key) = room.fitted(seats, rest);
            sheet.want(true, &css);
            fitting = Some(key);
            vec![flow]
        }
        "stack" => vec![room.stack(seats, bubble, motion, false)],
        "list" => {
            let rows = room.rows_of(shown);
            let end = (rest > 0).then(|| {
                let text = format!("{rest} {}", p.word("more"));
                match (&room.panel, &p.more_href) {
                    (Some(id), _) => blank("button", "ot-fk-row [anchor-name:--ot]").set("type", "button").set("popovertarget", id.clone()).set("aria-haspopup", "dialog"),
                    (None, Some(href)) => blank("a", "ot-fk-row").set("href", href.clone()),
                    _ => blank("p", "ot-fk-row m-0"),
                }
                .add(blank("span", "ot-fk-who").add(blank("small", "").say(text)))
            });
            vec![blank("div", "w-full min-w-0").all(rows).all(end)]
        }
        "grid" => {
            sheet.want(true, css::GRID);
            let named = p.has("named");
            let subs: Vec<Option<Part<N>>> = seats
                .iter()
                .map(|seat| match seat {
                    Seat::One(person) if named => Some(blank("span", "ot-fk-sub").set("aria-hidden", "true").add(blank("b", "").say(person.name.clone())).all(person.text.as_ref().map(|text| blank("small", "").say(text.clone())))),
                    _ => None,
                })
                .collect();
            let made = room.stage.seats(seats, "").into_iter().zip(subs).map(|(seat, sub)| seat.all(sub));
            let more = (rest > 0).then(|| room.stage.more(rest, total, room.panel.as_deref()));
            vec![blank("div", &cx(&["ot-fk-grid", motion, SIDES[size as usize]])).when(named, "data-named", "true").all(made).all(more)]
        }
        "pile" => {
            sheet.want(true, css::PILE);
            let more = (rest > 0).then(|| room.stage.more(rest, total, room.panel.as_deref()));
            vec![blank("div", &cx(&["ot-fk-pile", motion, SIDES[size as usize]])).all(room.stage.seats(seats, "")).all(more)]
        }
        "honeycomb" => {
            sheet.want(true, css::COMB);
            for seat in &mut seats {
                if let Seat::One(person) = seat {
                    person.status = person.status.take().filter(|_| tips);
                }
            }
            let mut cells = room.stage.seats(seats, "");
            cells.extend((rest > 0).then(|| room.stage.more(rest, total, None)));
            let wide = given(p.cols).unwrap_or_else(|| (cells.len() as f64).sqrt().ceil() as usize + 1).clamp(2, 24);
            let mut comb = blank("div", &cx(&["ot-fk-comb", SIDES[size as usize]]));
            let mut cells = cells.into_iter().peekable();
            let mut at = 0;
            while cells.peek().is_some() {
                let row: Vec<Part<N>> = cells.by_ref().take(wide - at % 2).collect();
                comb = comb.add(blank("div", motion).all(row));
                at += 1;
            }
            vec![comb]
        }
        "cascade" => {
            sheet.want(true, css::CASCADE);
            let mut row = blank("div", &cx(&["ot-fk-cascade", motion]));
            let last = seats.len().saturating_sub(1);
            for (at, seat) in seats.into_iter().enumerate() {
                let sized = |at: usize| Size::ALL[(size as usize).saturating_sub(at)];
                let next = ["[--fk-m:1.5rem]", "[--fk-m:2rem]", "[--fk-m:2.5rem]", "[--fk-m:3rem]", "[--fk-m:4rem]"][sized(at + 1) as usize];
                let stage = Stage { size: sized(at), skins: room.stage.skins.clone(), ..room.stage };
                row = row.add(stage.seat(seat, &cx(&[SIDES[sized(at) as usize], if at < last { next } else { "" }])));
            }
            vec![row]
        }
        "tile" => {
            sheet.want(true, css::TILE);
            let more = if total > 4 { total - 3 } else { 0 };
            seats.truncate(if more > 0 { 3 } else { 4 });
            let cells = seats.len() + usize::from(more > 0);
            let mut grid = blank("span", "ot-fk-cells").set("data-n", cells.to_string());
            for seat in seats {
                let kid = match seat {
                    Seat::One(person) => room.stage.cover(&person, size, true),
                    Seat::Own(node) => Kid::Own(node),
                };
                grid = grid.add(blank("span", "ot-fk-cell").add(kid));
            }
            if more > 0 {
                grid = grid.add(blank("span", "ot-fk-cell").add(room.stage.bubble(plus(more))));
            }
            let state = p.status.as_deref().and_then(presence);
            let mut names = room.people.iter().map(|person| person.name.as_str()).collect::<Vec<_>>().join(", ");
            if let Some(one) = &state {
                names = format!("{names} ({})", one.say);
            }
            let tile = match &room.panel {
                Some(id) => blank("button", "ot-fk-tile ot-fk-door [anchor-name:--ot]").set("type", "button").set("popovertarget", id.clone()).set("aria-haspopup", "dialog"),
                None => blank("span", "ot-fk-tile").set("role", "img"),
            };
            let side = corner(size, p.look.radius).unwrap_or_default();
            let tile = Part { attrs: tile.attrs.into_iter().map(|(name, value)| if name == "class" { (name, cx(&[&value, SIDES[size as usize], side])) } else { (name, value) }).collect(), ..tile };
            vec![tile.set("aria-label", p.label.clone().unwrap_or(names)).when(state.is_some(), "data-state", "true").add(grid.set("aria-hidden", "true")).all(state.and_then(|one| dot(one.key)).map(|kid| blank("span", "ot-fk-state").set("aria-hidden", "true").add(kid)))]
        }
        "orbit" => {
            let mut around = room.stage.seats(seats, "");
            sheet.want(true, &css::orbit(around.len(), p.has("spin")));
            let of = around.len().max(1);
            around.iter_mut().for_each(|seat| seat.key = None);
            let core = match &p.center {
                Some(visual) => Some(Kid::from(visual.clone())),
                None => (rest > 0).then(|| Kid::Text(plus(rest))),
            };
            vec![blank("div", &cx(&["ot-fk-orbit", SIDES[size as usize]])).set("data-of", of.to_string()).add(blank("span", "ot-fk-path").set("aria-hidden", "true")).add(blank("div", &cx(&["ot-fk-wheel", motion])).when(p.has("spin"), "data-spin", "true").all(around)).all(core.map(|kid| blank("span", "ot-fk-core").add(kid)))]
        }
        _ => {
            sheet.want(true, css::CURSOR);
            let flags = room.people.iter().take(shown).map(|person| {
                let color = person.color.or(p.look.color).unwrap_or_else(|| person.tint());
                let made = match &person.href {
                    Some(href) => blank("a", "").set("href", href.clone()),
                    None => blank("span", ""),
                };
                let shape = format!("<svg viewBox=\"0 0 18 18\" aria-hidden=\"true\"><path d=\"M2 1.6 16 7.4l-6 2-2.6 6.2z\" fill=\"{}\" stroke=\"#fff\" stroke-width=\"1.5\" stroke-linejoin=\"round\"/></svg>", hex(hue(color)));
                made.add(blank("span", "contents").set("aria-hidden", "true").add(Kid::Draw(shape))).add(blank("span", &cx(&["ot-fk-flag", &calm(color.tone().solid)])).say(person.name.clone()))
            });
            vec![blank("div", &cx(&["ot-fk-cursors", motion])).all(flags)]
        }
    };
    let dots = p.has("typing").then(|| blank("span", "ot-fk-dots").set("aria-hidden", "true").all((0..3).map(|_| blank("i", ""))));
    let capsule = if p.has("capsule") { "w-fit rounded-full bg-white/80 p-1.5 pe-4 shadow-[0_1px_2px_rgba(28,25,23,.06),0_8px_24px_-12px_rgba(28,25,23,.35)] ring-1 ring-stone-900/10 backdrop-blur-md dark:bg-stone-900/75 dark:ring-white/15" } else { "" };
    let gap = if grouped { "gap-x-7 gap-y-4" } else { "gap-x-2.5 gap-y-1.5" };
    let wrap = if fits { "" } else { "flex-wrap" };
    let (_, mine) = if layout == "stack" { cut(&p.look, size, &Cut { first: false, spread: false, lift: false, stacked: false }) } else { (String::new(), p.look.class.clone()) };
    let mut root = blank("div", &crate::tw(&cx(&["ot-fk relative isolate flex max-w-full items-center [anchor-scope:--ot,--fk-tip]", wrap, gap, capsule, SIDES[size as usize]]), mine.as_deref()))
        .set("role", "group")
        .put("aria-label", p.label.clone())
        .put("id", p.look.id.clone())
        .when(p.has("below"), "data-below", "true");
    for body in bodies {
        root = root.add(match &fitting {
            Some(key) => blank("div", "ot-fk-fit").set("data-fit", key.clone()).add(body),
            None => body,
        });
    }
    root = root.all(dots).all(extras.into_iter().flatten());
    if tips && !apart {
        root = root.add(blank("span", "ot-fk-pill").set("aria-hidden", "true"));
    }
    if let Some(id) = &room.panel {
        root = root.add(room.stage.panel(id, &room.people, total));
    }
    if sheet.0.is_empty() {
        return root;
    }
    root.add(part("style", "").add(Kid::Text(sheet.0)))
}

#[derive(Default)]
struct Sheet(String);

impl Sheet {
    fn want(&mut self, on: bool, text: &str) {
        if on {
            self.0.push_str(text);
        }
    }
}

impl<N> Room<'_, N> {
    fn rows_of(&self, shown: usize) -> Vec<Part<N>> {
        let size = if self.layout == "list" && !self.stage.p.look.sized { Size::Sm } else { self.stage.size };
        self.stage.rows(&self.people[..shown.min(self.people.len())], size, self.stage.p.has("ranked"))
    }
}
