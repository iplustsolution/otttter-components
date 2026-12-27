#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::color::math::{parse, Blend, Rgba, FORMATS};
use otttter_components::kit::color::{first, Deed, Kit, Rail, Spot};
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::Swatch;
use otttter_components::swatch;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: String,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Swatch<()>)) -> Hand {
        let mut p = Swatch::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Swatch::<()>::WORDS));
        set(&mut p);
        let now = first(&p);
        Hand { kit: Kit::new(p, "o1").0, mind: Mind::default(), now }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Color(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn act(&mut self, deed: Deed) -> Deeds<String> {
        self.with(deed, Press::default())
    }

    fn put(&mut self, deed: Deed, value: &str) -> Deeds<String> {
        self.with(deed, Press { value: value.into(), ..Press::default() })
    }

    fn key(&mut self, spot: Spot, key: &str, shift: bool) {
        self.with(Deed::Key(spot), Press { key: key.into(), shift, ..Press::default() });
        self.act(Deed::Settle);
    }

    fn down(&mut self, spot: Spot, x: f64, y: f64) {
        self.with(Deed::Hold(spot), Press { offset: (x, y), page: (100.0 + x, 200.0 + y), buttons: 1, ..Press::default() });
    }

    fn drag(&mut self, x: f64, y: f64) {
        self.with(Deed::Move, Press { page: (100.0 + x, 200.0 + y), buttons: 1, ..Press::default() });
    }
}

#[test]
fn every_way_to_write_a_color_is_read() {
    for text in [
        "#f97316", "f97316", "#F97316", "rgb(249 115 22)", "rgb(249, 115, 22)", "rgba(249,115,22,1)", "rgb(249 115 22 / 100%)", "hsb(24.6 91.2% 97.65%)", "hsl(24.58 94.98% 53.14%)", " #f97316; ",
    ] {
        assert_eq!(parse(text).map(Rgba::hex).as_deref(), Some("#f97316"), "{text}");
    }
    assert_eq!(parse("#fa0").map(Rgba::hex).as_deref(), Some("#ffaa00"));
    assert_eq!(parse("#fa08").map(Rgba::hex).as_deref(), Some("#ffaa0088"));
    assert_eq!(parse("tomato").map(Rgba::hex).as_deref(), Some("#ff6347"));
    assert_eq!(parse("Dark Slate Grey").map(Rgba::hex).as_deref(), Some("#2f4f4f"));
    assert_eq!(parse("transparent").map(|color| color.a), Some(0.0));
    assert_eq!(parse("cmyk(0% 100% 100% 0%)").map(Rgba::hex).as_deref(), Some("#ff0000"));
    assert_eq!(parse("hwb(0 0% 0%)").map(Rgba::hex).as_deref(), Some("#ff0000"));
    assert_eq!(parse("oklch(62.8% 0.2577 29.23)").map(Rgba::hex).as_deref(), Some("#ff0000"));
    for text in ["", "#", "#12", "#12345", "#ggg", "rgb(1 2)", "rgb(1 2 3", "rgb(a b c)", "rgb(1 2 3 4 5)", "nonsense", "héé", "url(x)", "rgb(NaN 1 1)", "hsl(inf 1% 1%)"] {
        assert_eq!(parse(text), None, "{text}");
    }
}

#[test]
fn every_format_comes_back_as_the_same_color() {
    for code in ["#f97316", "#000000", "#ffffff", "#3b82f6", "#22c55e", "#0c0a09", "#ff00ff", "#808080"] {
        let color = Rgba::from_hex(code).unwrap();
        assert_eq!(color.tone().rgba().hex(), code);
        for format in FORMATS {
            let again = parse(&color.write(format)).unwrap();
            for (one, two) in [(color.r, again.r), (color.g, again.g), (color.b, again.b)] {
                assert!((one - two).abs() < 0.02, "{code} as {format}: {}", color.write(format));
            }
        }
    }
    let half = Rgba { a: 0.5, ..Rgba::from_hex("#f97316").unwrap() };
    assert_eq!(half.write("rgb"), "rgb(249 115 22 / 50%)");
    assert_eq!(half.hex(), "#f9731680");
}

#[test]
fn shades_contrast_and_names() {
    let blue = parse("#3b82f6").unwrap();
    let shades = blue.shades();
    assert_eq!(shades.len(), 11);
    assert!(shades.iter().any(|(_, color)| color.hex() == "#3b82f6"));
    assert!(shades.windows(2).all(|two| two[0].1.glow() > two[1].1.glow()));
    let (white, black) = (parse("#fff").unwrap(), parse("#000").unwrap());
    assert!((black.contrast(white) - 21.0).abs() < 0.01);
    assert!((white.contrast(white) - 1.0).abs() < 0.01);
    let pale = parse("#fde047").unwrap();
    assert!(pale.contrast(white) < 4.5);
    assert!(pale.fixed(white, 4.5).unwrap().contrast(white) >= 4.5);
    assert_eq!(pale.fixed(white, 22.0), None);
    assert_eq!(parse("#ff6347").unwrap().name(), "Tomato");
    assert_eq!(parse("#fe6246").unwrap().name(), "Tomato");
}

#[test]
fn dragging_paints_and_settles_once() {
    let mut hand = Hand::new(&["recent"], |p| {
        p.value = Some("#ff0000".into());
        p.change = Some(otttter_components::kit::entry::teller(|new| hear(format!("change {new}"))));
        p.done = Some(otttter_components::kit::entry::teller(|new| hear(format!("done {new}"))));
    });
    hand.down(Spot::Plane, 256.0, 0.0);
    assert_eq!(hand.now, "#ff0000");
    hand.drag(128.0, 0.0);
    assert_eq!(hand.now, "#ff8080");
    hand.drag(-900.0, -50.0);
    assert_eq!(hand.now, "#ffffff");
    hand.drag(9000.0, 9000.0);
    assert_eq!(hand.now, "#000000");
    hand.drag(256.0, 0.0);
    assert_eq!(hand.now, "#ff0000", "the hue is kept through white and black");
    hand.drag(128.0, 0.0);
    let deeds = hand.act(Deed::Drop);
    assert_eq!(deeds.later.len(), 1);
    assert_eq!(heard(), ["change #ff8080", "change #ffffff", "change #000000", "change #ff0000", "change #ff8080", "done #ff8080"]);
    hand.with(Deed::Move, Press { page: (300.0, 300.0), buttons: 1, ..Press::default() });
    assert_eq!(hand.now, "#ff8080");
    for (_, act) in deeds.later {
        let Act::Color(deed) = act else { panic!() };
        hand.act(deed);
    }
    assert_eq!(hand.mind.color.recent, ["#ff8080"]);
}

#[test]
fn a_drag_that_left_the_window_ends() {
    let mut hand = Hand::new(&[], |p| p.value = Some("#ff0000".into()));
    hand.down(Spot::Plane, 128.0, 0.0);
    hand.with(Deed::Move, Press { page: (100.0, 200.0), buttons: 0, ..Press::default() });
    assert_eq!(hand.now, "#ff8080");
    assert_eq!(hand.mind.color.hold, None);
}

#[test]
fn wheel_ring_and_grid() {
    let mut wheel = Hand::new(&[], |p| {
        p.shape = Some("wheel".into());
        p.value = Some("#ffffff".into());
    });
    wheel.down(Spot::Wheel, 256.0, 128.0);
    assert_eq!(wheel.now, "#80ff00");
    wheel.drag(128.0, 128.0);
    assert_eq!(wheel.now, "#ffffff");
    let mut ring = Hand::new(&[], |p| {
        p.shape = Some("ring".into());
        p.value = Some("#ff0000".into());
    });
    ring.down(Spot::Ring, 128.0, 250.0);
    assert_eq!(ring.now, "#00ffff");
    let mut grid = Hand::new(&[], |p| {
        p.shape = Some("grid".into());
        p.value = Some("#ff0000".into());
    });
    grid.down(Spot::Grid, 1.0, 1.0);
    assert_eq!(grid.now, "#ffffff");
    grid.key(Spot::Grid, "ArrowRight", false);
    assert_eq!(grid.now, "#e8e8e8");
}

#[test]
fn keys_and_rails() {
    let mut hand = Hand::new(&["alpha", "undo"], |p| p.value = Some("#ff0000".into()));
    for _ in 0..4 {
        hand.key(Spot::Plane, "ArrowLeft", false);
    }
    assert_eq!(hand.now, "#ff0a0a");
    hand.key(Spot::Plane, "ArrowDown", true);
    hand.key(Spot::Plane, "ArrowDown", true);
    assert_eq!(hand.now, "#cc0808");
    hand.key(Spot::Plane, "a", false);
    assert_eq!(hand.now, "#cc0808");
    hand.put(Deed::Rail(Rail::Hue), "120");
    assert_eq!(hand.now, "#08cc08");
    hand.put(Deed::Rail(Rail::Clear), "50");
    assert_eq!(hand.now, "#08cc0880");
    hand.act(Deed::Settle);
    hand.act(Deed::Turn(true));
    assert_eq!(hand.now, "#cc0808");
    for _ in 0..9 {
        hand.act(Deed::Turn(true));
    }
    assert_eq!(hand.now, "#ff0000");
    for _ in 0..4 {
        hand.act(Deed::Turn(false));
    }
    assert_eq!(hand.now, "#ff0a0a");
}

#[test]
fn typing_waits_for_a_whole_color() {
    let mut hand = Hand::new(&[], |p| p.value = Some("#ff0000".into()));
    for part in ["#", "#22c", "#22c55", "tom", "rgb(1 2"] {
        hand.put(Deed::Text, part);
        assert_eq!(hand.now, "#ff0000", "{part}");
    }
    hand.put(Deed::Text, "#22C55E");
    assert_eq!(hand.now, "#22c55e");
    hand.put(Deed::Text, "rgb(1 2 3)");
    assert_eq!(hand.now, "#010203");
    hand.put(Deed::Typed, "tomato");
    assert_eq!(hand.now, "#ff6347");
    hand.put(Deed::Typed, "#22c55e80");
    assert_eq!(hand.now, "#22c55e", "no opacity without the word");
    hand.put(Deed::Typed, "purpleish");
    assert!(hand.mind.color.bad);
    assert_eq!(hand.now, "#22c55e");
    hand.put(Deed::Typed, "#fff");
    assert!(!hand.mind.color.bad);
}

#[test]
fn confirm_waits_for_apply() {
    let mut hand = Hand::new(&["confirm"], |p| {
        p.value = Some("#ff0000".into());
        p.done = Some(otttter_components::kit::entry::teller(hear));
    });
    hand.act(Deed::Open);
    hand.act(Deed::Pick("#00ff00".into()));
    assert_eq!(hand.now, "#ff0000");
    hand.act(Deed::Cancel);
    hand.act(Deed::Apply);
    assert_eq!(hand.now, "#ff0000");
    hand.act(Deed::Pick("#00ff00".into()));
    hand.act(Deed::Pick("#0000ff".into()));
    hand.act(Deed::Apply);
    assert_eq!(hand.now, "#0000ff");
    assert_eq!(heard(), ["#0000ff"]);
}

#[test]
fn stored_formats_and_first_colors() {
    let stored = |store: &str| Hand::new(&[], |p| { p.value = Some("#ff0000".into()); p.store = Some(store.into()); }).now;
    assert_eq!(stored("rgb"), "rgb(255 0 0)");
    assert_eq!(stored("hsl"), "hsl(0 100% 50%)");
    assert_eq!(stored("cmyk"), "#ff0000");
    let mut hand = Hand::new(&[], |p| { p.value = Some("#ff0000".into()); p.store = Some("oklch".into()); });
    hand.put(Deed::Rail(Rail::Hue), "120");
    hand.down(Spot::Plane, 0.0, 0.0);
    hand.drag(256.0, 0.0);
    assert_eq!(parse(&hand.now).unwrap().tone().h.round(), 120.0, "{}", hand.now);
    assert_eq!(Hand::new(&[], |_| {}).now, "#ef4444");
    assert_eq!(Hand::new(&[], |p| p.presets = Some(["Sea #0ea5e9", "#fff"].into())).now, "#0ea5e9");
    assert_eq!(Hand::new(&[], |p| p.value = Some("ABC".into())).now, "#aabbcc");
    assert_eq!(Hand::new(&["clear"], |_| {}).now, "");
}

#[test]
fn saving_copying_dropping_and_remembering() {
    let mut hand = Hand::new(&["saves", "recent"], |p| {
        p.value = Some("#ff0000".into());
        p.kept = Some(otttter_components::kit::many::lister(|all| hear(all.join(" "))));
        p.remember = Some("ink".into());
    });
    hand.act(Deed::Save("#ff0000".into()));
    hand.act(Deed::Save("#00ff00".into()));
    hand.act(Deed::Save("#ff0000".into()));
    assert_eq!(heard(), ["#ff0000", "#ff0000 #00ff00", "#00ff00"]);
    assert_eq!(hand.act(Deed::Copy("#abc".into())).ask, Some(Ask::Copy("#abc".into())));
    assert_eq!(hand.act(Deed::Dropper).ask, Some(Ask::Dropper));
    hand.with(Deed::Dropped, Press { value: "#123456".into(), checked: true, ..Press::default() });
    assert_eq!(hand.now, "#123456");
    hand.put(Deed::Dropped, "the user went away");
    assert!(!hand.mind.color.lost);
    hand.put(Deed::Dropped, "the eye dropper is not supported in this browser");
    assert!(hand.mind.color.lost);
    let text = hand.kit.save(&hand.mind, &hand.now);
    let mut again = Mind::default();
    assert_eq!(hand.kit.load(&mut again, &text), "#123456");
    assert_eq!(again.color.saved, Some(vec!["#00ff00".to_string()]));
    let bad = hand.kit.load(&mut again, "");
    assert_eq!((bad.as_str(), again.color.saved), ("", Some(Vec::new())));
}

#[test]
fn a_frozen_picker_only_shows() {
    for words in [&["readonly"][..], &["disabled"], &["loading"]] {
        let mut hand = Hand::new(words, |p| p.value = Some("#ff0000".into()));
        hand.act(Deed::Pick("#00ff00".into()));
        hand.down(Spot::Plane, 0.0, 0.0);
        hand.act(Deed::Random);
        assert_eq!(hand.now, "#ff0000");
        hand.act(Deed::Format(1));
        assert_eq!(hand.mind.color.format, 1);
    }
}

#[test]
fn gradients_are_read_and_written() {
    let text = "linear-gradient(90deg, #ff0000 0%, #0000ff 100%)";
    let blend = Blend::parse(text).unwrap();
    assert_eq!(blend.write("hex"), text);
    assert_eq!(blend.at(0.5).hex(), "#800080");
    assert_eq!(Blend::parse("conic-gradient(from 45deg, rgb(255 0 0) 0%, tomato 50%, #00f)").map(|blend| (blend.kind, blend.angle, blend.stops.len())), Some((2, 45.0, 3)));
    assert_eq!(Blend::parse("radial-gradient(circle, red, blue)").unwrap().write("hex"), "radial-gradient(circle, #ff0000 0%, #0000ff 100%)");
    for bad in ["", "red", "linear-gradient(red)", "linear-gradient(90deg, red, nope)", "linear-gradient(", "linear-gradient())"] {
        assert_eq!(Blend::parse(bad), None, "{bad}");
    }
}

#[test]
fn gradient_stops_move_split_and_leave() {
    let mut hand = Hand::new(&["gradient"], |p| p.value = Some("linear-gradient(90deg, #ff0000 0%, #0000ff 100%)".into()));
    hand.down(Spot::Bar, 128.0, 5.0);
    assert_eq!(hand.now, "linear-gradient(90deg, #ff0000 0%, #800080 50%, #0000ff 100%)");
    hand.drag(300.0, 5.0);
    assert_eq!(hand.now, "linear-gradient(90deg, #ff0000 0%, #800080 100%, #0000ff 100%)");
    hand.drag(64.0, 5.0);
    hand.act(Deed::Drop);
    assert_eq!(hand.now, "linear-gradient(90deg, #ff0000 0%, #800080 25%, #0000ff 100%)");
    hand.act(Deed::Pick("#00ff00".into()));
    assert_eq!(hand.now, "linear-gradient(90deg, #ff0000 0%, #00ff00 25%, #0000ff 100%)");
    hand.key(Spot::Stop(1), "ArrowRight", true);
    assert_eq!(hand.now, "linear-gradient(90deg, #ff0000 0%, #00ff00 35%, #0000ff 100%)");
    hand.act(Deed::Flip);
    hand.act(Deed::Kind(1));
    assert_eq!(hand.now, "radial-gradient(circle, #0000ff 0%, #00ff00 65%, #ff0000 100%)");
    hand.key(Spot::Stop(1), "Delete", false);
    hand.key(Spot::Stop(1), "Delete", false);
    assert_eq!(hand.now, "radial-gradient(circle, #0000ff 0%, #ff0000 100%)");
    hand.act(Deed::Kind(0));
    hand.put(Deed::Angle, "45");
    assert_eq!(hand.now, "linear-gradient(45deg, #0000ff 0%, #ff0000 100%)");
}

#[test]
fn a_page_with_every_kind_of_picker() {
    let html = page(|| {
        let accent = state("#f97316".to_string());
        div![
            swatch!("Accent", bind: accent, hint: "Your brand"),
            swatch!("Glass", value: "#3b82f680", alpha, named, recent, saves, shades, harmony, contrast: "#fff", undo, random, clear, confirm, native, sliders),
            swatch!("Wheel", shape: "wheel", inline, name: "wheel", required),
            swatch!("Ring", shape: "ring", inline, format: "oklch", store: "rgb"),
            swatch!("Grid", shape: "grid", trigger: "field", glow),
            swatch!("Bars", shape: "sliders", trigger: "bar", formats: ["cmyk", "hsb"]),
            swatch!(shape: "none", trigger: "dot", closes, palettes: ["pastel", "skin"], groups: ["Brand: #f97316 #22c55e"]),
            swatch!("Blend", gradient, alpha, inline),
            swatch!("Locked", lock: "Ask the owner", value: "red"),
            swatch!("Wrong", error: "Too pale", neon, clay, aurora, raised),
            swatch!("Later", loading: true, change: |new: String| drop(new), done: hear, kept: |all: Vec<String>| drop(all)),
        ]
    });
    assert!(html.contains("aria-label=\"Accent: #F97316\""));
    assert!(html.contains("name=\"wheel\""));
    assert!(html.contains("Ask the owner") && html.contains("Too pale"));
    assert!(html.contains("Dodger blue, #3B82F680") || html.contains("Royal blue, #3B82F680"));
    assert!(!html.contains("NaN") && !html.contains(" style="));
}
