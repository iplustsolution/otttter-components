use std::cell::RefCell;
use std::rc::Rc;

use super::live::{Clock, Deed, Kit, Mood, Orders, Tap, Want};
use super::Player;
use crate::kit::tick::{Ask, Deeds, Kid, Mind, Part, Press, Slots};
use crate::Color;

#[derive(Clone, Debug, PartialEq)]
pub struct Reel {
    pub media: String,
    pub stage: String,
    pub wants: Vec<Want>,
    pub later: Vec<(u32, Deed)>,
}

#[derive(Clone, Debug, Default)]
pub struct Seat {
    name: String,
    awake: bool,
    pub mood: Mood,
    clock: Rc<RefCell<Clock>>,
}

impl PartialEq for Seat {
    fn eq(&self, other: &Seat) -> bool {
        (&self.name, self.awake, &self.mood) == (&other.name, other.awake, &other.mood)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Cast {
    pub house: String,
    pub item: String,
    pub color: Option<Color>,
    pub src: String,
    pub poster: String,
    pub label: String,
    pub subtitles: Option<String>,
    pub ratio: Option<(f64, f64)>,
    pub frame: &'static str,
    pub words: &'static [&'static str],
    pub plays: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Projector(Option<fn(Cast) -> Show>);

impl PartialEq for Projector {
    fn eq(&self, other: &Projector) -> bool {
        self.0.is_some() == other.0.is_some()
    }
}

impl Projector {
    pub fn ready() -> Projector {
        Projector(Some(show))
    }

    pub fn show(self, cast: Cast) -> Option<Show> {
        self.0.map(|make| make(cast))
    }
}

pub trait Stage {
    fn waits(&self, mind: &Mind) -> bool;
    fn runs(&self, mind: &Mind) -> bool;
    fn leaves(&self, mind: &Mind, deed: &Deed, press: &Press) -> bool;
    fn sit(&self, mind: &mut Mind);
    fn plays(&self, mind: &mut Mind, deed: &Deed, press: &Press) -> Orders;
    fn reel(&self, wants: Vec<Want>, later: Vec<(u32, Deed)>) -> Reel;
    fn part(&self, mind: &Mind) -> Part<()>;
}

pub type Show = Box<dyn Stage>;

struct Guest {
    kit: Kit,
    plays: bool,
}

pub fn show(cast: Cast) -> Show {
    let mut player = Player::<()> {
        src: Some(cast.src),
        poster: Some(cast.poster).filter(|src| !src.is_empty()),
        label: Some(cast.label).filter(|label| !label.is_empty()),
        subtitles: cast.subtitles.map(Into::into),
        ratio: cast.ratio.map(|(wide, tall)| format!("{wide}/{tall}")),
        frame_class: Some(cast.frame.into()),
        ..Player::default()
    };
    player.look.color = cast.color;
    for word in cast.words {
        player.look.set_in(word, Player::<()>::WORDS);
    }
    let name = format!("in{:x}", crate::kit::hash(&format!("{} {}", cast.house, cast.item)));
    let mut kit = Kit::new(player, &name).0;
    kit.guest = true;
    Box::new(Guest { kit, plays: cast.plays })
}

impl Guest {
    fn seat<'a>(&self, mind: &'a Mind) -> Option<&'a Seat> {
        mind.film.as_deref().filter(|seat| seat.name == self.kit.uid)
    }
}

impl Stage for Guest {
    fn waits(&self, mind: &Mind) -> bool {
        !self.seat(mind).is_some_and(|seat| seat.awake)
    }

    fn runs(&self, mind: &Mind) -> bool {
        self.seat(mind).is_some_and(|seat| seat.mood.on)
    }

    fn leaves(&self, mind: &Mind, deed: &Deed, press: &Press) -> bool {
        *deed == Deed::Key && press.key == "Escape" && !self.seat(mind).is_some_and(|seat| seat.mood.panel.is_some() || seat.mood.full)
    }

    fn sit(&self, mind: &mut Mind) {
        if self.seat(mind).is_some() {
            return;
        }
        let serial = mind.film.as_ref().map_or(0, |seat| seat.clock.borrow().serial);
        mind.film = Some(Box::new(Seat {
            name: self.kit.uid.clone(),
            awake: false,
            mood: Mood { live: true, on: self.plays, ..Mood::default() },
            clock: Rc::new(RefCell::new(Clock { serial, ..Clock::default() })),
        }));
    }

    fn plays(&self, mind: &mut Mind, deed: &Deed, press: &Press) -> Orders {
        self.sit(mind);
        let wakes = *deed == Deed::Wake;
        let Some(seat) = mind.film.as_mut().filter(|seat| !(wakes && seat.awake)) else { return Orders::default() };
        let tap = press.tap.as_deref().cloned().unwrap_or_else(|| Tap { key: press.key.clone(), value: press.value.clone(), ..Tap::default() });
        let mut orders = self.kit.act(&mut seat.mood, &mut seat.clock.borrow_mut(), deed, &tap);
        if wakes {
            seat.awake = true;
            orders.wants.extend(self.plays.then_some(Want::Play));
        }
        orders
    }

    fn reel(&self, wants: Vec<Want>, later: Vec<(u32, Deed)>) -> Reel {
        Reel { media: self.kit.media(), stage: self.kit.stage(), wants, later }
    }

    fn part(&self, mind: &Mind) -> Part<()> {
        let slots = Slots { kids: Vec::new(), reveal: None, panels: Vec::new() };
        let asleep = Mood::default();
        self.kit.draw(self.seat(mind).map_or(&asleep, |seat| &seat.mood), slots).key(self.kit.uid.clone())
    }
}

impl dyn Stage {
    pub fn act<V>(&self, mind: &mut Mind, deed: &Deed, press: &Press, deeds: &mut Deeds<V>) {
        let Orders { wants, calls, later } = self.plays(mind, deed, press);
        deeds.calls.extend(calls);
        if !wants.is_empty() || !later.is_empty() {
            deeds.ask = Some(Ask::Film(self.reel(wants, later)));
        }
    }

    pub fn draw<N>(&self, mind: &Mind) -> Part<N> {
        lent(self.part(mind))
    }
}

fn lent<N>(part: Part<()>) -> Part<N> {
    let Part { tag, attrs, acts, kids, key, main } = part;
    let kids = kids
        .into_iter()
        .filter_map(|kid| match kid {
            Kid::Text(text) => Some(Kid::Text(text)),
            Kid::Draw(svg) => Some(Kid::Draw(svg)),
            Kid::Part(part) => Some(Kid::Part(lent(part))),
            Kid::Own(()) => None,
        })
        .collect();
    Part { tag, attrs, acts, kids, key, main }
}

pub fn seated(mind: &mut Mind, show: Option<Show>) {
    match show {
        Some(show) => show.sit(mind),
        None => mind.film = None,
    }
}
