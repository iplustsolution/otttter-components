#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::film::clip::{clock, language, lines, seconds, spoken, spoken_at, wave};
use otttter_components::kit::film::live::{Again, Phase, INKS, SIZES};
use otttter_components::kit::film::{answers, chapters, picks, tells, tie, Clock, Deed, Kit, Mood, Tap, Want};
use otttter_components::kit::tick::{film_css, Kid, Part};
use otttter_components::kit::Player;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

const TALK: &str = "WEBVTT\n\nNOTE hello\n\n1\n00:00.000 --> 00:03.000\n<v Maya>Good <b>morning</b> &amp; welcome\n\n2\n00:03.000 --> 00:06.000 align:start\nTwo\nrows\n\n00:20.000 --> 00:10.000\nbackwards";
const WORDS: [&str; 34] = [
    "audio", "square", "portrait", "classic", "autoplay", "muted", "loop", "plain", "ultrawide", "hover", "sticky", "live", "like", "download", "transcript", "shuffle", "nonext", "together", "haptic", "compact", "voice",
    "podcast", "music", "mini", "vinyl", "dock", "minimal", "floating", "cinema", "neon", "retro", "phone", "browser", "glass",
];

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
    page
}

fn paint(part: Part<()>, out: &mut String) {
    out.push_str(&format!("<{}", part.tag));
    for (name, value) in part.attrs {
        out.push_str(&format!(" {name}=\"{value}\""));
    }
    out.push('>');
    for kid in part.kids {
        match kid {
            Kid::Text(text) => out.push_str(&text),
            Kid::Draw(svg) => out.push_str(&markup(svg).to_string()),
            Kid::Own(()) => {}
            Kid::Part(part) => paint(part, out),
        }
    }
    out.push_str(&format!("</{}>", part.tag));
}

struct Hall {
    p: fn() -> Player<()>,
    kit: Kit,
    mood: Mood,
    clock: Clock,
    now: f64,
    later: Vec<(u32, Deed)>,
}

fn player(words: &[&'static str], set: impl FnOnce(&mut Player<()>)) -> Player<()> {
    let mut p = Player::<()>::default();
    for word in words {
        if *word == "glass" {
            p.look.variant = Some(Variant::Glass);
        } else {
            p.look.set_in(word, Player::<()>::WORDS);
        }
    }
    set(&mut p);
    p
}

fn film() -> Player<()> {
    player(&["like", "transcript"], |p| {
        p.src = Some("/film.mp4".into());
        p.title = Some("House".into());
        p.subtitles = Some([("en", TALK), ("hi", "/hi.vtt")].into());
        p.chapters = Some([("0:00", "One"), ("0:30", "Two"), ("1:00", "Three")].into());
        p.quality = Some([("720p", "/film.mp4"), ("480p", "/small.mp4")].into());
        p.cues = Some([cuecard(10, "Look"), cuecard("0:40", "Which?").choices(["A", "B"]).right(1).because("B is")].into());
        p.remember = Some("spot".into());
        p.share = Some("https://a.example/f?x=1".into());
        p.preview = Some("/frames.jpg".into());
        p.count = Some(48.into());
        p.heat = Some([1, 5, 3].into());
        p.marks = Some([("0:20", "Ad")].into());
        p.comments = Some([("0:04", "Maya Chen", "Nice")].into());
        p.related = Some([("More", "/more", "/more.jpg")].into());
        p.onseek = Some(tells(|time| hear(format!("seek {time}"))));
        p.onchapter = Some(chapters(|at, name| hear(format!("chapter {at} {name}"))));
        p.onanswer = Some(answers(|cue, choice| hear(format!("answer {cue} {choice}"))));
    })
}

fn songs() -> Player<()> {
    player(&["music"], |p| {
        p.playlist = Some(["a", "b", "c"].map(|name| playitem(format!("/{name}.m4a")).title(name).length(60).lyrics("[00:01]la\n[00:05]lo")).into());
        p.onnext = Some(picks(|at| hear(format!("next {at}"))));
    })
}

fn sources() -> Player<()> {
    player(&[], |p| p.sources = Some(["/a.webm", "/a.mp4"].into()))
}

impl Hall {
    fn new(p: fn() -> Player<()>) -> Hall {
        let mut hall = Hall { p, kit: Kit::new(p(), "o1").0, mood: Mood::default(), clock: Clock::default(), now: 1000.0, later: Vec::new() };
        hall.act(Deed::Wake);
        hall.tap(Deed::Seen, Tap { length: 100.0, paused: true, sound: Some((1.0, false)), ..Tap::default() });
        heard();
        hall
    }

    fn tap(&mut self, deed: Deed, tap: Tap) -> Vec<Want> {
        let orders = self.kit.act(&mut self.mood, &mut self.clock, &deed, &Tap { now: self.now, ..tap });
        orders.calls.into_iter().for_each(|call| call());
        self.later = orders.later;
        orders.wants
    }

    fn act(&mut self, deed: Deed) -> Vec<Want> {
        self.tap(deed, Tap::default())
    }

    fn key(&mut self, key: &str) -> Vec<Want> {
        self.tap(Deed::Key, Tap { key: key.into(), ..Tap::default() })
    }

    fn at(&mut self, deed: Deed, time: f64) -> Vec<Want> {
        self.tap(deed, Tap { time, length: 100.0, ..Tap::default() })
    }

    fn play(&mut self, time: f64) {
        self.at(Deed::Began, time);
        self.at(Deed::Rolling, time);
    }

    fn html(&self) -> String {
        let mut out = String::new();
        paint(self.kit.draw(&self.mood, Kit::new((self.p)(), "o1").1), &mut out);
        out
    }
}

#[test]
fn times_are_read_and_written() {
    assert_eq!(["12", "1:05", "1:00:01.5", "00:01,250", "x", "", "-3", ":5"].map(seconds), [Some(12.0), Some(65.0), Some(3601.5), Some(1.25), None, None, None, None]);
    assert_eq!([clock(5.9, false), clock(3725.0, false), clock(5.0, true), clock(f64::NAN, false)], ["0:05", "1:02:05", "0:00:05", "0:00"]);
    assert_eq!([spoken(0.0), spoken(61.0), spoken(7200.0)], ["0 seconds", "1 minute 1 second", "2 hours"]);
    assert_eq!((language("hi-IN"), language("xx")), (Some("हिन्दी"), None));
}

#[test]
fn subtitle_files_and_lyrics_are_read() {
    let talk = lines(TALK);
    assert_eq!(talk.iter().map(|line| line.text.as_str()).collect::<Vec<_>>(), ["Good morning & welcome", "Two\nrows"]);
    assert_eq!(talk[0].who.as_deref(), Some("Maya"));
    assert_eq!([2.9, 3.0, 6.0].map(|time| spoken_at(&talk, time)), [Some(0), Some(1), None]);
    let srt = lines("1\r\n00:00:01,000 --> 00:00:02,500\r\n<i>Hi</i>\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nYou");
    assert_eq!((srt.len(), srt[0].to, srt[0].text.as_str()), (2, 2.5, "Hi"));
    let song = lines("[ar:Nobody]\n[00:01.50]one\n[00:04.00][00:09.00]again\n[00:06.00]");
    assert_eq!(song.iter().map(|line| (line.from, line.text.as_str())).collect::<Vec<_>>(), [(1.5, "one"), (4.0, "again"), (9.0, "again")]);
    assert_eq!(spoken_at(&song, 7.0), None, "an empty line ends the one before");
    assert!(lines("").is_empty() && lines("<html>nothing</html>").is_empty());
    assert!(wave("a", 44).iter().all(|bar| (0.08..=1.0).contains(bar)) && wave("a", 44) == wave("a", 44));
}

#[test]
fn a_seek_stays_inside_the_film_and_is_told() {
    let mut hall = Hall::new(film);
    assert_eq!(hall.act(Deed::Goto(35.0)), [Want::Seek(35.0), Want::Play]);
    assert_eq!(heard(), ["chapter 1 Two", "seek 35"]);
    hall.play(35.0);
    assert!(hall.act(Deed::Goto(500.0)).contains(&Want::Seek(100.0)));
    assert!(hall.act(Deed::Skip(-500.0)).contains(&Want::Seek(0.0)));
    assert_eq!(hall.mood.skip.map(|(ahead, by, _)| (ahead, by)), Some((false, 500.0)));
    let wants = hall.at(Deed::Sought, 20.0);
    assert!(wants.iter().any(|want| matches!(want, Want::Keep(name, text) if name == "spot" && text.starts_with("20.0;"))), "a jump is remembered too");
}

#[test]
fn a_server_without_ranges_is_named() {
    let mut hall = Hall::new(film);
    hall.play(1.0);
    hall.act(Deed::Goto(50.0));
    hall.at(Deed::Sought, 0.0);
    assert_eq!(hall.mood.said, "This server cannot jump inside a file");
}

#[test]
fn keys_do_what_the_list_says() {
    let mut hall = Hall::new(film);
    assert!(hall.key("k").contains(&Want::Play));
    hall.play(10.0);
    assert!(hall.key("k").contains(&Want::Pause));
    assert!(hall.key("ArrowRight").contains(&Want::Seek(15.0)));
    assert!(hall.key("j").contains(&Want::Seek(5.0)));
    assert!(hall.key("PageUp").contains(&Want::Seek(30.0)));
    assert!(hall.key("7").contains(&Want::Seek(70.0)));
    assert!(hall.key("ArrowDown").contains(&Want::Volume(0.95)));
    assert_eq!(hall.key("m"), [Want::Mute(true)]);
    assert_eq!(hall.key("m"), [Want::Mute(false)]);
    assert!(hall.key(">").contains(&Want::Speed(1.25)));
    hall.key("c");
    assert_eq!(hall.mood.text, Some(0));
    assert_eq!(hall.key("f"), [Want::Full(true)]);
    hall.act(Deed::NoFull);
    assert!(hall.mood.wide, "without full screen the film fills the window");
    hall.key("Escape");
    assert!(!hall.mood.wide);
    let before = hall.mood.anchor;
    assert!(hall.tap(Deed::Key, Tap { key: "k".into(), other: true, ..Tap::default() }).is_empty(), "shortcuts of the browser stay its own");
    assert_eq!(hall.mood.anchor, before);
}

#[test]
fn the_menu_works_without_a_mouse() {
    let mut hall = Hall::new(film);
    assert_eq!(hall.act(Deed::Panel("main")), [Want::Focus("o1-row0".into())]);
    assert_eq!(hall.key("ArrowUp").len(), 1);
    assert_eq!(hall.key("ArrowDown"), [Want::Focus("o1-row0".into())]);
    hall.act(Deed::Panel("speed"));
    assert_eq!(hall.mood.spot, 2, "the chosen one has the focus");
    hall.key("ArrowLeft");
    assert_eq!(hall.mood.panel, Some("main"));
    assert_eq!(hall.key("Escape"), [Want::Focus("o1-gear".into())]);
    assert_eq!(hall.mood.panel, None);
}

#[test]
fn another_quality_keeps_the_time() {
    let mut hall = Hall::new(film);
    hall.play(12.0);
    assert_eq!(hall.act(Deed::Quality(0)), [], "the same one changes nothing");
    assert_eq!(hall.act(Deed::Quality(1)), [Want::Seek(12.0), Want::Play]);
    assert!(hall.html().contains("/small.mp4"));
    hall.at(Deed::Rested, 0.0);
    assert!(hall.mood.on, "the pause of the old file is not one of the viewer");
    assert!(hall.at(Deed::Known, 0.0).contains(&Want::Seek(12.0)));
}

#[test]
fn a_question_stops_the_film_until_it_is_answered() {
    let mut hall = Hall::new(film);
    hall.play(39.9);
    hall.at(Deed::Moved, 39.95);
    assert!(hall.at(Deed::Moved, 40.1).contains(&Want::Pause));
    assert_eq!(hall.mood.cue, Some(1));
    hall.act(Deed::Answer(1, 0));
    assert_eq!(hall.mood.said, "Not quite");
    hall.act(Deed::Answer(1, 1));
    assert_eq!(heard().last().map(String::as_str), Some("answer 1 0"), "only the first answer counts");
    assert!(hall.html().contains("B is"));
    assert_eq!(hall.act(Deed::Pass(1)), [Want::Play]);
    hall.at(Deed::Moved, 40.2);
    assert_eq!(hall.mood.cue, None);
    hall.act(Deed::Goto(11.0));
    assert_eq!(hall.mood.cue, Some(0), "a note shows by itself");
}

#[test]
fn a_list_plays_on_and_can_be_mixed() {
    let mut hall = Hall::new(songs);
    hall.act(Deed::Finish);
    assert_eq!(hall.later, [(0, Deed::Next)]);
    assert!(hall.act(Deed::Next).contains(&Want::Play));
    assert_eq!((hall.mood.at, heard()), (1, vec!["next 1".to_string()]));
    hall.act(Deed::Pick(2));
    hall.act(Deed::Finish);
    assert!(hall.later.is_empty(), "the last one ends the list");
    hall.act(Deed::Repeat);
    assert_eq!(hall.mood.again, Again::All);
    hall.act(Deed::Next);
    assert_eq!(hall.mood.at, 0);
    hall.act(Deed::Shuffle);
    let mut order = hall.mood.order.clone();
    assert_eq!(order[0], 0);
    order.sort_unstable();
    assert_eq!(order, [0, 1, 2]);
}

#[test]
fn the_countdown_survives_other_keys() {
    let mut hall = Hall::new(|| player(&[], |p| p.playlist = Some([playitem("/a.mp4"), playitem("/b.mp4")].into())));
    hall.act(Deed::Finish);
    let Some((1000, count)) = hall.later.pop() else { panic!("the next film counts down") };
    hall.key("m");
    hall.act(count.clone());
    assert_eq!(hall.mood.left, Some(4));
    hall.act(Deed::Stay);
    hall.act(count);
    assert_eq!((hall.mood.left, hall.mood.at), (None, 0));
}

#[test]
fn the_place_comes_back() {
    let mut hall = Hall::new(film);
    let wants = hall.tap(Deed::Recalled, Tap { value: "42.0;0.5;0;1.5;1;0;1;2;0;1".into(), length: 100.0, ..Tap::default() });
    assert!(wants.contains(&Want::Seek(42.0)) && wants.contains(&Want::Volume(0.5)) && wants.contains(&Want::Speed(1.5)));
    assert!(wants.contains(&Want::Fetch("/hi.vtt".into())));
    assert_eq!((hall.mood.resumed, hall.mood.liked, hall.mood.text), (Some(42.0), true, Some(1)));
    assert!(hall.html().contains("Continues at 0:42") && !hall.html().contains("Which?"));
    assert!(hall.act(Deed::Again).contains(&Want::Seek(0.0)));
    let calm = hall.mood.clone();
    for broken in ["", "x", ";;;", "NaN;NaN;NaN;NaN;NaN;NaN;NaN;NaN;NaN;NaN", "9;9;9;9;99;99;99;99;99;9"] {
        hall.tap(Deed::Recalled, Tap { value: broken.into(), ..Tap::default() });
        hall.html();
        hall.mood = calm.clone();
    }
}

#[test]
fn a_missing_file_is_told_and_can_be_tried_again() {
    let mut hall = Hall::new(film);
    hall.act(Deed::Broken);
    assert_eq!(hall.mood.phase, Phase::Failed);
    assert!(hall.html().contains("This film cannot be played"));
    hall.act(Deed::Retry);
    assert!(hall.html().contains("/film.mp4#try1"));
    let mut hall = Hall::new(sources);
    hall.tap(Deed::Refused, Tap { value: "The play() request was interrupted".into(), ..Tap::default() });
    assert_eq!(hall.mood.phase, Phase::Fresh);
    hall.tap(Deed::Refused, Tap { value: "NotAllowedError: the user did not interact".into(), ..Tap::default() });
    assert_eq!(hall.mood.said, "Press play to start");
}

#[test]
fn a_part_repeats_and_a_cut_ends() {
    let mut hall = Hall::new(film);
    hall.play(3.0);
    hall.act(Deed::Part);
    hall.at(Deed::Rolling, 5.0);
    hall.act(Deed::Part);
    assert_eq!(hall.mood.part, (Some(3.0), Some(5.0)));
    assert!(hall.at(Deed::Moved, 5.1).contains(&Want::Seek(3.0)));
    let mut cut = Hall::new(|| {
        player(&[], |p| {
            p.src = Some("/a.mp4".into());
            p.poster = Some("/a.jpg".into());
            p.start = Some("0:10".into());
            p.end = Some("0:14".into());
        })
    });
    assert_eq!(cut.clock.owed, Some(10.0), "the poster stays until the first play");
    assert_eq!(cut.act(Deed::Toggle), [Want::Seek(10.0), Want::Play]);
    cut.play(10.0);
    assert!(cut.at(Deed::Moved, 14.0).contains(&Want::Pause));
    assert_eq!(cut.mood.phase, Phase::Over);
    assert!(cut.act(Deed::Toggle).contains(&Want::Seek(10.0)));
}

#[test]
fn only_one_player_is_heard() {
    let mut first = Hall::new(film);
    first.act(Deed::Began);
    let mut second = Hall { kit: Kit::new(songs(), "o2").0, ..Hall::new(songs) };
    assert!(second.act(Deed::Began).contains(&Want::Quiet("o1-film".into())));
}

#[test]
fn playing_changes_nothing_to_draw() {
    let mut hall = Hall::new(film);
    hall.play(45.0);
    hall.at(Deed::Moved, 45.0);
    let before = hall.mood.clone();
    for step in 1..=16 {
        hall.now += 250.0;
        hall.at(Deed::Moved, 45.0 + f64::from(step) * 0.25);
    }
    assert_eq!(hall.mood, before);
}

#[test]
fn state_can_be_bound_both_ways() {
    let mut hall = Hall::new(|| {
        player(&[], |p| {
            p.src = Some("/a.mp4".into());
            p.playing = Some(tie(|| true, |on| hear(format!("on {on}"))));
            p.at = Some(tie(|| 30.0, |at| hear(format!("at {at}"))));
        })
    });
    assert_eq!(hall.act(Deed::Wanted), [Want::Play]);
    hall.play(30.0);
    assert_eq!(hall.act(Deed::Wanted), []);
    hall.at(Deed::Rested, 31.0);
    assert_eq!(heard(), ["on true", "on false"]);
}

#[test]
fn every_kind_draws_in_every_state() {
    for word in WORDS {
        for start in [film as fn() -> Player<()>, songs, sources] {
            let mut p = start();
            let mut again = start();
            for p in [&mut p, &mut again] {
                if word == "glass" {
                    p.look.variant = Some(Variant::Glass);
                } else {
                    p.look.set_in(word, Player::<()>::WORDS);
                }
            }
            let (kit, slots) = Kit::new(p, "o1");
            let mut out = String::new();
            paint(kit.draw(&Mood::default(), slots), &mut out);
            assert!(word == "hover" || out.contains(" controls"), "{word}: before WebAssembly the browser's controls are there");
            let mut hall = Hall { kit, ..Hall::new(start) };
            for deed in [Deed::Panel("main"), Deed::Panel("speed"), Deed::Panel("text"), Deed::Panel("dress"), Deed::Panel("quality"), Deed::Panel("chapters"), Deed::Panel("sleep"), Deed::Panel("keys")] {
                hall.act(deed);
                hall.html();
            }
            hall.mood.panel = None;
            hall.key("m");
            hall.html();
            hall.act(Deed::Skip(10.0));
            hall.act(Deed::Full);
            hall.mood.slow = true;
            hall.mood.cue = Some(0);
            hall.mood.over = Some(0.5);
            hall.html();
            hall.act(Deed::Finish);
            hall.html();
            hall.act(Deed::Broken);
            hall.html();
            for side in ["queue", "transcript", "chapters", "lyrics"] {
                hall.mood.side = Some(side);
                hall.html();
            }
        }
    }
    assert_eq!((SIZES.len(), INKS.len()), (4, 4));
}

#[test]
fn a_light_player_has_no_state() {
    let light = page(|| {
        div![
            (0..200).map(|_| player!("/a.mp4", nocontrols, muted, class: "w-20")).collect::<Vec<_>>(),
            player!("/a.mp4", native, poster: "/a.jpg", caption: "One"),
            player!("/a.m4a", native, audio, title: "Song", artist: "Band"),
            player!("/a.mp4", background, poster: "/a.jpg", label: "Welcome", h2!["Hello"]),
        ]
    });
    assert!(!light.contains("data-on"), "no handlers");
    assert!(!light.contains("ot-vp-stage"));
    assert_eq!(light.matches(" controls").count(), 2);
    assert_eq!(light.matches(" autoplay").count(), 1);
    let flat = page(|| player!("/a.mp4", nocontrols, class: "w-20"));
    assert!(flat.len() < 700, "{} bytes", flat.len());
}

#[test]
fn old_uses_keep_working() {
    let old = page(|| {
        let picked = state(0);
        div![
            player!("/media/intro.mp4", poster: "/media/intro.jpg", caption: "A two-minute tour", onended: move || picked.set(1)),
            player!(src: String::from("/a"), kind: "video/webm", subtitles: "/a.vtt", lang: "es", square, autoplay, loop, muted, media_class: "object-cover", frame_class: "rounded-none"),
            player!("/song.mp3", audio, title: "Song", artist: "Band", cover: "/c.jpg", plain),
            player!("/song.mp3", audio, label: "A song"),
        ]
    });
    assert!(old.contains("type=\"video/webm\"") && old.contains("srclang=\"es\"") && old.contains("A two-minute tour"));
    assert_eq!(old.matches(" controls").count(), 4);
    assert!(old.contains("aria-label=\"A song\""));
}

#[test]
fn the_sheets_are_whole() {
    for css in [film_css::HERO, film_css::ORDER, film_css::BASE, film_css::STAGE, film_css::SCREENS, film_css::PANEL, film_css::SIDE, film_css::SOUND, film_css::CARDS, film_css::STICKY, film_css::PEEK, film_css::LOOKS, film_css::TINTS] {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        assert!(!css.contains("url("));
    }
}
