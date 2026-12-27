pub enum Taken<N, A> {
    Thing { tag: &'static str, attrs: Vec<A>, kids: Vec<N> },
    Words(String),
    Many(Vec<N>),
    Held(N, Box<dyn FnOnce(N) -> N>),
}

pub struct Hands<'a, N, A> {
    pub take: &'a dyn Fn(N) -> Taken<N, A>,
    pub make: &'a dyn Fn(Taken<N, A>) -> N,
    pub read: &'a dyn Fn(&A) -> Option<(&'static str, String)>,
    pub note: &'a dyn Fn(&'static str, String) -> A,
}

pub const LAST: usize = 63;
pub const GUESSES: [(&str, &str); 6] = [("1", "9ch"), ("2", "13ch"), ("3", "17ch"), ("4", "22ch"), ("5", "28ch"), ("6", "36ch")];

const RAW: [&str; 16] = ["style", "script", "template", "noscript", "title", "option", "optgroup", "datalist", "head", "meta", "link", "br", "hr", "wbr", "source", "track"];
const FLOWS: [&str; 24] = [
    "p", "h1", "h2", "h3", "h4", "h5", "h6", "li", "td", "th", "dd", "dt", "blockquote", "figcaption", "caption", "label", "summary", "a", "span", "b", "strong", "em", "small", "address",
];
const INLINE: [&str; 22] = [
    "a", "b", "strong", "em", "i", "u", "s", "span", "small", "code", "mark", "abbr", "time", "sub", "sup", "cite", "q", "del", "ins", "dfn", "samp", "bdi",
];
const EMPTIES: [&str; 11] = ["p", "h1", "h2", "h3", "h4", "h5", "h6", "td", "dd", "dt", "figcaption"];
const SOLID: [&str; 4] = ["img", "video", "kbd", "button"];
const FLAT: [&str; 7] = ["canvas", "iframe", "embed", "object", "audio", "progress", "meter"];
const OURS: [(&str, &str); 8] = [("ot-bd", "a"), ("ot-cp", "a"), ("ot-av", "a"), ("ot-kc", "a"), ("ot-gg", "r"), ("ot-pg-track", "a"), ("ot-pg-rail", "a"), ("ot-gr", "c")];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Leave,
    Walk,
    One(&'static str),
    Through(&'static str),
}

fn step(tokens: &[&str], start: &str) -> Option<f64> {
    tokens.iter().filter_map(|token| token.strip_prefix(start)).find_map(|rest| rest.parse::<f64>().ok())
}

fn sized(tokens: &[&str]) -> Option<f64> {
    step(tokens, "size-").or_else(|| step(tokens, "h-").filter(|_| tokens.iter().any(|token| token.starts_with("w-"))))
}

pub fn fate(tag: &str, read: &dyn Fn(&str) -> Option<String>) -> Fate {
    match read("data-bone").as_deref() {
        Some("keep" | "skip") => return Fate::One("k"),
        Some("one" | "block") => return Fate::One("a"),
        Some("round") => return Fate::One("r"),
        Some("shape") => return Fate::One("s"),
        Some("hide") => return Fate::One("h"),
        _ => {}
    }
    if RAW.contains(&tag) {
        return Fate::Leave;
    }
    let class = read("class").unwrap_or_default();
    let tokens: Vec<&str> = class.split_whitespace().filter(|token| !token.contains(':') || token.starts_with('[')).collect();
    let has = |token: &str| tokens.contains(&token);
    let starts = |start: &str| tokens.iter().any(|token| token.starts_with(start));
    if has("sr-only") || has("hidden") || has("ot-sk") {
        return Fate::Leave;
    }
    if tag == "svg" || FLAT.contains(&tag) {
        return Fate::One("s");
    }
    match (tag, read("type").as_deref()) {
        ("input", Some("hidden")) => return Fate::Leave,
        ("input", Some("range")) => return Fate::One("s"),
        ("input", Some("checkbox" | "radio" | "submit" | "button" | "image" | "color")) => return Fate::One("a"),
        ("input" | "textarea" | "select", _) => return Fate::One("f"),
        _ => {}
    }
    if tag == "button" && ["text-left", "text-start", "grid", "block"].iter().any(|token| has(token)) {
        return Fate::Walk;
    }
    if SOLID.contains(&tag) {
        return Fate::One("a");
    }
    if let Some((_, mark)) = OURS.iter().find(|(own, _)| has(own)) {
        return if *mark == "c" { Fate::Through("c") } else { Fate::One(mark) };
    }
    match read("role").as_deref() {
        Some("img") if !starts("bg-") && !starts("rounded") => return Fate::One("s"),
        Some("img" | "switch" | "slider" | "meter") => return Fate::One("a"),
        Some("progressbar") => return Fate::One(if has("inline-grid") { "r" } else { "a" }),
        _ => {}
    }
    if has("bg-clip-text") || has("text-transparent") {
        return Fate::Through("c");
    }
    let painted = tokens.iter().any(|token| token.strip_prefix("bg-").is_some_and(|rest| !["transparent", "none", "clip", "cover", "center", "fixed"].iter().any(|start| rest.starts_with(start))));
    let lined = has("border") || starts("border-stone") || starts("ring-1");
    let roomy = starts("px-") || starts("p-") || starts("h-");
    if (has("inline-flex") || has("inline-block") || has("inline")) && (painted || lined) && roomy {
        return Fate::One("a");
    }
    let high = step(&tokens, "h-");
    if painted && lined && has("flex") && starts("px-") && high.is_some_and(|high| high <= 16.0) {
        return Fate::One("f");
    }
    if painted && sized(&tokens).is_some_and(|size| size <= 24.0) && (starts("rounded") || has("overflow-hidden")) {
        return Fate::One("a");
    }
    if painted && has("rounded-full") && (has("size-full") || high.is_some_and(|high| high <= 6.0)) {
        return Fate::One("a");
    }
    if !painted && has("absolute") && has("pointer-events-none") && read("aria-hidden").as_deref() == Some("true") {
        return Fate::One("h");
    }
    Fate::Walk
}

fn ground(class: &str) -> Option<&'static str> {
    const DARK: [&str; 6] = ["bg-black", "bg-stone-800", "bg-stone-900", "bg-stone-950", "bg-zinc-900", "bg-slate-900"];
    let has = |token: &str| class.split_whitespace().any(|own| own == token);
    let turns = class.split_whitespace().any(|token| token.starts_with("dark:bg-"));
    if turns {
        None
    } else if has("dark") || has("text-white") && class.split_whitespace().any(|token| token.starts_with("bg-")) || DARK.iter().any(|token| has(token)) {
        Some("d")
    } else {
        (has("bg-white") && class.contains("text-")).then_some("l")
    }
}

fn flows(tag: &str, class: &str) -> bool {
    FLOWS.contains(&tag) && !class.split_whitespace().any(|token| token.contains("flex") || token.contains("grid") || token.starts_with("ot-"))
}

fn plain(class: &str) -> bool {
    const BOXY: [&str; 13] = ["flex", "grid", "block", "absolute", "fixed", "size-", "w-", "h-", "bg-", "rounded", "p-", "px-", "ot-"];
    !class.split_whitespace().any(|token| BOXY.iter().any(|start| token.contains(start)) || token == "sr-only" || token == "hidden")
}

fn bold(tag: &str, class: &str) -> bool {
    matches!(tag, "h1" | "h2" | "h3" | "h4" | "b" | "strong" | "th") || class.split_whitespace().any(|token| matches!(token, "font-semibold" | "font-bold" | "font-extrabold" | "font-black"))
}

#[derive(Clone, Copy)]
struct Around {
    flows: bool,
    bold: bool,
    holds: bool,
}

pub struct Walk<'a, N, A> {
    hands: &'a Hands<'a, N, A>,
    on: bool,
    more: String,
    pub seen: usize,
}

impl<'a, N, A> Walk<'a, N, A> {
    pub fn new(hands: &'a Hands<'a, N, A>, on: bool, more: Option<String>) -> Walk<'a, N, A> {
        Walk { hands, on, more: more.filter(|_| on).unwrap_or_default(), seen: 0 }
    }

    pub fn all(&mut self, nodes: Vec<N>) -> Vec<N> {
        self.list(nodes, Around { flows: false, bold: false, holds: false })
    }

    fn turn(&mut self) -> A {
        let at = self.seen.min(LAST);
        self.seen += 1;
        (self.hands.note)("data-sk-i", at.to_string())
    }

    fn bar(&mut self, inner: Vec<N>, bold: bool, guess: Option<&'static str>) -> N {
        let hands = self.hands;
        let class = match (guess.is_some(), bold) {
            (true, true) => "ot-sk-t ot-sk-d ot-sk-e",
            (true, false) => "ot-sk-t ot-sk-e",
            (false, true) => "ot-sk-t ot-sk-d",
            _ => "ot-sk-t",
        };
        let mut attrs = vec![(hands.note)("class", crate::kit::cx(&[class, &self.more])), self.turn()];
        attrs.extend(guess.map(|guess| (hands.note)("data-sk-e", guess.into())));
        let bar = (hands.make)(Taken::Thing { tag: "span", attrs, kids: inner });
        (hands.make)(Taken::Thing { tag: "span", attrs: vec![(hands.note)("class", "ot-sk-w".into())], kids: vec![bar] })
    }

    fn guess(&self, bold: bool) -> &'static str {
        let at = (self.seen * 5 + usize::from(!bold) * 2) % if bold { 4 } else { 6 };
        GUESSES[at].0
    }

    fn phrase(&self, one: &Taken<N, A>) -> bool {
        match one {
            Taken::Words(_) => true,
            Taken::Thing { tag, attrs, .. } => {
                let read = |name: &str| attrs.iter().filter_map(self.hands.read).find(|(own, _)| *own == name).map(|(_, value)| value);
                INLINE.contains(tag) && read("data-bone").is_none() && plain(&read("class").unwrap_or_default())
            }
            _ => false,
        }
    }

    fn list(&mut self, nodes: Vec<N>, around: Around) -> Vec<N> {
        let hands = self.hands;
        let taken: Vec<Taken<N, A>> = nodes.into_iter().map(hands.take).collect();
        let blank = taken.iter().all(|one| match one {
            Taken::Words(text) => text.trim().is_empty(),
            Taken::Many(kids) => kids.is_empty(),
            _ => false,
        });
        if blank && self.on && (around.holds || !taken.is_empty() && around.flows) {
            let guess = self.guess(around.bold);
            return vec![self.bar(Vec::new(), around.bold, Some(guess))];
        }
        let mut out = Vec::new();
        let mut run: Vec<Taken<N, A>> = Vec::new();
        for one in taken {
            let joins = if around.flows { self.phrase(&one) } else { matches!(one, Taken::Words(_)) };
            if joins {
                run.push(one);
                continue;
            }
            self.close(&mut run, around, &mut out);
            out.push(self.one(one, around));
        }
        self.close(&mut run, around, &mut out);
        out
    }

    fn close(&mut self, run: &mut Vec<Taken<N, A>>, around: Around, out: &mut Vec<N>) {
        let hands = self.hands;
        let spoken = run.iter().any(|one| matches!(one, Taken::Words(text) if !text.trim().is_empty()));
        let run = std::mem::take(run);
        if spoken {
            let inner = run.into_iter().map(hands.make).collect();
            out.push(self.bar(inner, around.bold, None));
        } else {
            for one in run {
                let made = self.one(one, around);
                out.push(made);
            }
        }
    }

    fn one(&mut self, one: Taken<N, A>, around: Around) -> N {
        let hands = self.hands;
        match one {
            Taken::Words(text) => (hands.make)(Taken::Words(text)),
            Taken::Many(kids) => {
                let kids = self.list(kids, Around { holds: false, ..around });
                (hands.make)(Taken::Many(kids))
            }
            Taken::Held(inner, back) => back(self.list(vec![inner], Around { holds: false, ..around }).remove(0)),
            Taken::Thing { tag, mut attrs, kids } => {
                let read = |name: &str| attrs.iter().filter_map(hands.read).find(|(own, _)| *own == name).map(|(_, value)| value);
                let class = read("class").unwrap_or_default();
                let fate = fate(tag, &read);
                match fate {
                    Fate::Leave => (hands.make)(Taken::Thing { tag, attrs, kids }),
                    Fate::One(mark) => {
                        attrs.push((hands.note)("data-sk", mark.into()));
                        if mark != "k" {
                            attrs.push(self.turn());
                        }
                        (hands.make)(Taken::Thing { tag, attrs, kids })
                    }
                    Fate::Walk | Fate::Through(_) => {
                        if let Fate::Through(mark) = fate {
                            attrs.push((hands.note)("data-sk", mark.into()));
                        } else if let Some(ground) = ground(&class) {
                            attrs.push((hands.note)("data-sk-on", ground.into()));
                        }
                        let inside = Around { flows: flows(tag, &class), bold: bold(tag, &class) || around.bold && INLINE.contains(&tag), holds: EMPTIES.contains(&tag) };
                        let kids = self.list(kids, inside);
                        (hands.make)(Taken::Thing { tag, attrs, kids })
                    }
                }
            }
        }
    }
}
