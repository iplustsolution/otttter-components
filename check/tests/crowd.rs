#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::*;

macro_rules! ten {
    () => {
        div![
            field!("A", float, glow, rules: ["email"]), field!("B", mask: "card", guide), field!("C", money, prefix: "$"), field!("D", suggest: ["x"], complete), field!("E", send, voice),
            field!("F", counter, max: 9), field!("G", eye, meter, checklist), field!("H", edit, big), field!("I", beam, clear), field!("J", copy, paste, lock),
        ]
    };
}

fn crowd() -> Node {
    div![ten!(), ten!(), ten!(), ten!(), ten!(), ten!()]
}

#[test]
fn sixty_rich_fields_fit_on_one_page() {
    let page = std::thread::Builder::new().stack_size(1024 * 1024).spawn(|| otttter_reactivity::Scope::new().render(|| crowd().to_string())).unwrap().join().unwrap();
    assert_eq!(page.matches("<input").count(), 60);
}
