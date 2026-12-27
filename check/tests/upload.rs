#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::drop::{judge, size_text, starts, Deed, Job, Kit, News, Stage, Tray, Weight};
use otttter_components::kit::tick::{Act, Press};
use otttter_components::kit::{drop, Upfile, Upload};
use otttter_components::upload;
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

fn file(id: u32, name: &str, size: u64) -> Upfile {
    let mime = match name.rsplit('.').next() {
        Some("png") => "image/png",
        Some("jpg") => "image/jpeg",
        Some("pdf") => "application/pdf",
        Some("txt") => "text/plain",
        _ => "",
    };
    Upfile { id, name: name.into(), size, mime: mime.into(), modified: f64::from(id), token: format!("t{id}"), ..Upfile::default() }
}

struct Hand {
    kit: Kit,
    tray: Tray,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Upload<()>)) -> Hand {
        let mut p = Upload::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Upload::<()>::WORDS));
        set(&mut p);
        let kit = Kit::new(p, "o1").0;
        let tray = Tray::new(starts(&kit, None));
        Hand { kit, tray }
    }

    fn run(jobs: Vec<Job>) -> Vec<Job> {
        let (calls, rest): (Vec<Job>, Vec<Job>) = jobs.into_iter().partition(|job| matches!(job, Job::Call(_)));
        for call in calls {
            if let Job::Call(call) = call {
                call();
            }
        }
        rest
    }

    fn tell(&mut self, news: News) -> Vec<Job> {
        Self::run(self.kit.hear(&mut self.tray, news))
    }

    fn put(&mut self, id: u32, deed: Deed, press: Press) -> Vec<Job> {
        Self::run(self.kit.act(&mut self.tray, &Act::File(id, deed), &press))
    }

    fn act(&mut self, id: u32, deed: Deed) -> Vec<Job> {
        self.put(id, deed, Press::default())
    }

    fn stages(&self) -> Vec<&'static str> {
        self.tray.files.iter().map(|file| file.stage.name()).collect()
    }

    fn why(&self, id: u32) -> String {
        self.tray.file(id).map(|file| file.why.clone()).unwrap_or_default()
    }

    fn answer(&mut self, id: u32, status: u16, body: &str) -> Vec<Job> {
        self.tell(News::Answer { id, status, body: body.into() })
    }
}

fn kept(jobs: &[Job]) -> Vec<u32> {
    jobs.iter().rev().find_map(|job| if let Job::Keep(ids) = job { Some(ids.clone()) } else { None }).expect("the input is told")
}

fn sent(jobs: &[Job]) -> Vec<u32> {
    jobs.iter().filter_map(|job| if let Job::Send(id, _) = job { Some(*id) } else { None }).collect()
}

#[test]
fn files_pile_up_and_the_form_gets_exactly_what_is_listed() {
    let mut hand = Hand::new(&["multiple"], |_| {});
    let jobs = hand.tell(News::Added(vec![file(1, "a.png", 10), file(2, "b.txt", 20)]));
    assert_eq!(kept(&jobs), [1, 2]);
    assert_eq!(jobs.iter().filter(|job| matches!(job, Job::Look(..))).count(), 2);
    assert_eq!(kept(&hand.tell(News::Added(vec![file(3, "c.pdf", 30)]))), [1, 2, 3]);
    assert_eq!(kept(&hand.tell(News::Nothing)), [1, 2, 3], "closing the chooser keeps the files");
    let jobs = hand.act(2, Deed::Remove);
    assert_eq!(kept(&jobs), [1, 3]);
    assert!(jobs.iter().any(|job| matches!(job, Job::Free(ids) if ids == &[2])));
    assert_eq!(hand.tray.names(), ["a.png", "c.pdf"]);
    hand.act(0, Deed::Gone);
    assert_eq!(hand.tray.files.len(), 2);
    assert_eq!(kept(&hand.tell(News::Reset)), [0u32; 0]);
    assert!(hand.tray.files.is_empty());
}

#[test]
fn a_single_box_swaps_its_file() {
    let mut hand = Hand::new(&[], |_| {});
    hand.tell(News::Added(vec![file(1, "a.png", 10)]));
    let jobs = hand.tell(News::Added(vec![file(2, "b.png", 10), file(3, "c.png", 10)]));
    assert_eq!(kept(&jobs), [2]);
    assert_eq!(hand.why(3), "Only one file can be added");
    hand.tell(News::Added(vec![file(4, "d.png", 10)]));
    assert_eq!(hand.tray.files.len(), 1, "old refusals go away");
}

#[test]
fn every_limit_says_why() {
    let mut hand = Hand::new(&["multiple"], |p| {
        p.accept = Some("images, .pdf".into());
        p.max_size = Some("1 KB".into());
        p.min_size = Some(5.into());
        p.max = Some(3.into());
        p.max_total = Some("2KB".into());
        p.min_width = Some(100.into());
        p.check = Some(judge(|file: Upfile| if file.name.contains(' ') { "No spaces, please" } else { "" }));
    });
    let mut again = file(9, "a.png", 900);
    again.modified = 1.0;
    hand.tell(News::Added(vec![file(1, "a.png", 900), file(2, "b.txt", 10), file(3, "c.png", 2000), file(4, "d.pdf", 1), again, file(5, "e f.png", 10), file(6, "g.PDF", 900), file(7, "h.png", 900), file(8, "i.png", 10), file(10, "j.png", 10)]));
    let whys: Vec<String> = [1, 2, 3, 4, 9, 5, 6, 7, 8, 10].iter().map(|id| hand.why(*id)).collect();
    assert_eq!(whys, ["", "Only images and PDF can be added", "2 KB is over the limit of 1 KB", "Smaller than 5 B", "Already added", "No spaces, please", "", "All files together can be 2 KB", "", "Only 3 files can be added"]);
    hand.tell(News::Seen { id: 1, width: 40, height: 40, seconds: 0.0, image: String::new(), text: String::new() });
    assert_eq!(hand.why(1), "Must be at least 100 pixels wide");
    assert_eq!(hand.tray.names(), ["g.PDF", "i.png"]);
}

#[test]
fn a_file_is_sent_tried_again_and_answered() {
    let mut hand = Hand::new(&["multiple"], |p| {
        p.url = Some("/up".into());
        p.at_once = Some(1.into());
        p.tries = Some(1.into());
        p.name = Some("photo".into());
        p.fields = Some([("album", 7)].into());
        p.headers = Some([("x-key", "k")].into());
        p.done = Some(drop::each(|file| hear(format!("done {} {}", file.name, file.url))));
        p.failed = Some(drop::each(|file| hear(format!("failed {}: {}", file.name, file.why))));
        p.all = Some(drop::heard(|files| hear(format!("all {}", files.len()))));
    });
    let jobs = hand.tell(News::Added(vec![file(1, "a.png", 1000), file(2, "b.png", 1000)]));
    let Some(Job::Send(1, mail)) = jobs.iter().find(|job| matches!(job, Job::Send(..))) else { panic!("the first one goes") };
    assert_eq!((mail.url.as_str(), mail.method.as_str(), mail.field.as_str(), mail.part), ("/up", "POST", "file", None));
    assert_eq!((mail.fields.clone(), mail.headers.clone()), (vec![("album".to_string(), "7".to_string())], vec![("x-key".to_string(), "k".to_string())]));
    assert_eq!(kept(&jobs), [0u32; 0], "a sent file does not go twice");
    assert_eq!(hand.stages(), ["sending", "waiting"]);
    hand.tell(News::Going { id: 1, sent: 550.0, total: 1100.0, at: 10.0 });
    assert_eq!(hand.tray.file(1).unwrap().percent(), 50);
    hand.tell(News::Going { id: 1, sent: 1100.0, total: 1100.0, at: 1010.0 });
    assert_eq!(hand.tray.speed, 500.0);
    let jobs = hand.tell(News::Broken { id: 1, why: "no connection".into() });
    assert!(jobs.iter().any(|job| matches!(job, Job::Later(1000, Act::File(1, Deed::Again)))));
    assert_eq!((hand.stages(), hand.why(1).as_str(), sent(&jobs)), (vec!["resting", "sending"], "No connection. Trying again", vec![2]));
    assert!(sent(&hand.act(1, Deed::Again)).is_empty(), "one at a time");
    assert_eq!(sent(&hand.answer(2, 201, "/files/b.png")), [1]);
    hand.answer(1, 503, "<h1>Busy</h1>");
    assert_eq!((hand.stages(), hand.why(1).as_str()), (vec!["failed", "done"], "The server answered 503"));
    assert_eq!(sent(&hand.act(1, Deed::Again)), [1]);
    hand.answer(1, 422, "This photo is blurred");
    assert_eq!(hand.why(1), "This photo is blurred");
    for (body, why) in [(r#"{"error":"Not a \"real\" photo\u0021"}"#, "Not a \"real\" photo!"), (r#"{ "message" : "Try a PNG" }"#, "Try a PNG"), (r#"{"error":"cut"#, "The server answered 415"), ("{}", "The server answered 415")] {
        hand.act(1, Deed::Again);
        hand.answer(1, 415, body);
        assert_eq!(hand.why(1), why);
    }
    assert_eq!(heard()[..3], ["done b.png /files/b.png", "failed a.png: The server answered 503", "failed a.png: This photo is blurred"]);
    hand.act(1, Deed::Again);
    hand.answer(1, 200, "ok");
    assert_eq!(heard(), ["done a.png ", "all 2"]);
}

#[test]
fn a_big_file_goes_in_parts_and_can_wait() {
    let mut hand = Hand::new(&[], |p| {
        p.url = Some("/up".into());
        p.chunk = Some(400.into());
    });
    let jobs = hand.tell(News::Added(vec![file(1, "a.zip", 1000)]));
    let part = |jobs: &[Job]| jobs.iter().find_map(|job| if let Job::Send(_, mail) = job { Some((mail.part, mail.fields.iter().map(|(name, value)| format!("{name}={value}")).collect::<Vec<_>>().join("&"))) } else { None }).expect("a part goes");
    assert_eq!(part(&jobs), (Some((0, 400)), "upload_id=t1&part=0&parts=3&size=1000".into()));
    assert_eq!(part(&hand.answer(1, 200, "")).0, Some((400, 800)));
    hand.tell(News::Going { id: 1, sent: 1.0, total: 2.0, at: 1.0 });
    assert_eq!(hand.tray.file(1).unwrap().percent(), 60);
    assert!(hand.act(1, Deed::Hold).iter().any(|job| matches!(job, Job::Stop(1))));
    assert!(sent(&hand.answer(1, 200, "")).is_empty(), "a late answer does not wake a paused file");
    assert_eq!(part(&hand.act(1, Deed::Go)).0, Some((400, 800)));
    assert_eq!(part(&hand.answer(1, 200, "")).0, Some((800, 1000)));
    hand.answer(1, 200, "");
    assert_eq!(hand.stages(), ["done"]);
}

#[test]
fn undo_brings_files_back_in_place() {
    let mut hand = Hand::new(&["multiple", "undo", "clear"], |_| {});
    hand.tell(News::Added(vec![file(1, "a.png", 1), file(2, "b.png", 1), file(3, "c.png", 1)]));
    let jobs = hand.act(2, Deed::Remove);
    assert!(!jobs.iter().any(|job| matches!(job, Job::Free(_))), "it can still come back");
    hand.act(0, Deed::Gone);
    assert_eq!(kept(&hand.act(0, Deed::Back)), [1, 2, 3]);
    hand.act(0, Deed::Clear);
    let stamp = hand.tray.stamp;
    assert!(hand.act(stamp - 1, Deed::Forget).iter().all(|job| !matches!(job, Job::Free(_))));
    assert!(hand.act(stamp, Deed::Forget).iter().any(|job| matches!(job, Job::Free(ids) if ids == &[1, 2, 3])));
    hand.act(0, Deed::Back);
    hand.act(0, Deed::Gone);
    assert!(hand.tray.files.is_empty());
}

#[test]
fn pictures_shrink_turn_and_crop_first() {
    let mut hand = Hand::new(&[], |p| {
        p.shrink = Some(1600.into());
        p.convert = Some("webp".into());
        p.crop = Some(2.into());
    });
    let jobs = hand.tell(News::Added(vec![file(1, "a.jpg", 5000)]));
    assert!(jobs.iter().any(|job| matches!(job, Job::Large(1, _))));
    hand.tell(News::Sized { id: 1, width: 400, height: 400 });
    hand.tell(News::Large { id: 1, image: "data:x".into() });
    let frame = hand.tray.frame.clone().expect("the cropper is open");
    assert_eq!((frame.x, frame.y), (0.0, 0.5));
    hand.put(1, Deed::Pan, Press { page: (0.0, 0.0), buttons: 1, ..Press::default() });
    hand.put(1, Deed::PanMove, Press { page: (0.0, 900.0), buttons: 1, ..Press::default() });
    assert_eq!(hand.tray.frame.as_ref().unwrap().y, 0.0);
    hand.put(1, Deed::Zoom, Press { value: "200".into(), ..Press::default() });
    assert!(hand.act(1, Deed::Turn).iter().any(|job| matches!(job, Job::Alter(1, make) if make.turns == 1 && make.area.is_none())));
    assert!(hand.act(1, Deed::CropDone).is_empty() || hand.tray.frame.is_some(), "it waits for the turn");
    assert!(hand.tell(News::Altered { id: 1, name: "a.jpg".into(), size: 5000, mime: "image/jpeg".into() }).iter().any(|job| matches!(job, Job::Large(1, _))));
    hand.tell(News::Large { id: 1, image: "data:y".into() });
    let jobs = hand.act(1, Deed::CropDone);
    let make = jobs.iter().find_map(|job| if let Job::Alter(_, make) = job { Some(make.clone()) } else { None }).expect("it is cut");
    let (x, y, width, height) = make.area.unwrap();
    assert!(x >= 0.0 && y >= 0.0 && x + width <= 1.0001 && y + height <= 1.0001);
    assert_eq!((make.most, make.mime.as_str()), (1600, "image/webp"));
    hand.tell(News::Altered { id: 1, name: "a.webp".into(), size: 900, mime: "image/webp".into() });
    let done = hand.tray.file(1).unwrap();
    assert_eq!((done.stage, done.was, done.size), (Stage::Ready, 5000, 900));
}

#[test]
fn files_move_by_hand_and_by_key() {
    let mut hand = Hand::new(&["multiple", "sort"], |_| {});
    hand.tell(News::Added(vec![file(1, "a.png", 1), file(2, "b.png", 1), file(3, "c.png", 1)]));
    hand.put(1, Deed::GripKey, Press { key: "ArrowDown".into(), ..Press::default() });
    assert_eq!(hand.tray.names(), ["b.png", "a.png", "c.png"]);
    hand.act(3, Deed::Grip);
    assert_eq!(kept(&hand.put(2, Deed::Over, Press { buttons: 1, ..Press::default() })), [3, 2, 1]);
    hand.act(0, Deed::Loose);
    hand.put(1, Deed::Over, Press { buttons: 1, ..Press::default() });
    assert_eq!(hand.tray.names(), ["c.png", "b.png", "a.png"]);
}

#[test]
fn a_bound_list_can_be_changed_from_outside() {
    let mut hand = Hand::new(&["multiple"], |p| p.files = Some([("old.pdf", "/files/old.pdf")].into()));
    assert_eq!(hand.tray.names(), ["old.pdf"]);
    hand.tell(News::Added(vec![file(1, "a.png", 1)]));
    assert_eq!(kept(&hand.tell(News::Names(vec!["a.png".into(), "x.pdf".into()]))), [1]);
    assert_eq!(hand.tray.names(), ["a.png", "x.pdf"]);
    hand.tell(News::Names(Vec::new()));
    assert!(hand.tray.files.is_empty());
}

#[test]
fn a_locked_box_takes_no_orders() {
    let mut hand = Hand::new(&["multiple"], |p| {
        p.lock = Some("Members only".into());
        p.files = Some(["a.pdf"].into());
    });
    let id = hand.tray.files[0].id;
    hand.act(id, Deed::Remove);
    hand.act(0, Deed::Locked);
    assert_eq!((hand.tray.names().len(), hand.tray.said.as_str(), hand.tray.shakes), (1, "Members only", 1));
}

#[test]
fn sizes_are_read_and_written() {
    assert_eq!((Weight::from("10MB").0, Weight::from("1.5 kb").0, Weight::from("2 GB").0, Weight::from(12).0, Weight::from("lots").0), (10 << 20, 1536, 2 << 30, 12, 0));
    assert_eq!([0, 999, 1024, 1_572_864, 250 << 20].map(size_text), ["0 B", "999 B", "1 KB", "1.5 MB", "250 MB"]);
}

#[test]
fn every_shape_draws_a_real_input() {
    for view in [
        (|| upload!("Photos", multiple, sort, undo, clear, totals, preview, paste, page, max: 5, max_size: "10MB", accept: "images, .pdf")) as fn() -> Node,
        || upload!("Album", shape: "grid", multiple, preview, sort, turn, files: [("a.png", "/a.png"), ("b.pdf", "/b.pdf")]),
        || upload!("Your photo", shape: "avatar", crop, name: "me", files: [("a.png", "/a.png")]),
        || upload!("Cover", shape: "cover", crop: 3, lock: "Members only"),
        || upload!("Contract", shape: "bar", folder, camera, required, glow, soft),
        || upload!("CSV", compact, url: "/up", manual, tries: 2, chunk: "5MB", primary, name: "sheet"),
        || upload!("Wait", loading, neon, outline),
    ] {
        let page = page(view);
        assert_eq!(page.matches("class=\"ot-up-in\"").count(), 1, "{page}");
        assert!(page.contains("data-drop=\"true\"") && page.contains("type=\"file\""));
    }
    let rules = page(|| upload!("Photos", multiple, max: 5, max_size: "10MB", accept: "images, .pdf"));
    assert!(rules.contains("Images and PDF, up to 10 MB each, 5 files at most") && rules.contains("accept=\"image/*,.pdf\""), "{rules}");
    let kept = page(|| upload!("Papers", name: "papers", files: [("a.pdf", "/a.pdf", 2048u64), ("b.pdf", "javascript:alert(1)", 1u64)], multiple));
    assert!(kept.contains("name=\"papers_kept\"") && kept.contains("href=\"/a.pdf\"") && !kept.contains("href=\"javascript"), "{kept}");
}

#[test]
fn every_binding_fits() {
    fn names() -> Node {
        let names = state(vec!["cv.pdf".to_string()]);
        upload!("CV", bind: names)
    }
    fn files() -> Node {
        let files = state(Vec::<Upfile>::new());
        upload!("CV", bind: files, change: move |all| hear(all.len()), refused: move |file| hear(file.why), removed: |file| hear(file.name), address: |file| format!("/up/{}", file.name))
    }
    fn one() -> Node {
        let file = state(None::<Upfile>);
        upload!("CV", bind: file)
    }
    assert!(page(names).contains("cv"));
    page(files);
    page(one);
}
