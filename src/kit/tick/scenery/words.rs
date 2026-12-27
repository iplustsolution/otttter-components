pub const KEYS: &str = "copy|copied|refused|again|retrying|trying|online|done|send|sent|wrong|meant|next|go|stay|request|details|rate|thanks|print|save|share|places|days|hours|minutes|seconds|used|bad|poor|fine|good|great|ended|noterm|total|clear|ask|upgrade|connect|setup|home|signin|back|continue|open|status|contact|renew|find|wipe|track|mail|update|undo|view";

pub const ENGLISH: &str = "Copy|Copied|Copy it by hand|Try again|Trying again in {left}|Trying…|You are back online|{n} of {all} done|Send|Thank you. We have it.|Type it like name@example.com|Did you mean|You go on in {left}|Go now|Stay here|Request|What happened|How was it?|Thank you|Print|Save|Share|Places to go|days|hours|minutes|seconds|{n} of {all} used|Bad|Poor|Fine|Good|Great|The time is up|No results for “{term}”|Total|Clear filters|Ask for access|See plans|Connect|Set it up|Go home|Sign in|Go back|Continue|Open|See status|Contact us|Send a new link|Find a page|Clear the search|Track the order|Open your mail|Update now|Undo|View it";

pub fn nth(all: &'static str, at: usize) -> &'static str {
    all.split('|').nth(at).unwrap_or_default()
}

pub fn place(key: &str) -> Option<usize> {
    KEYS.split('|').position(|known| known == key)
}

pub fn english(key: &str) -> &'static str {
    place(key).map_or("", |at| nth(ENGLISH, at))
}

pub fn filled(text: &str, all: &[(&str, &str)]) -> String {
    all.iter().fold(text.to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}
