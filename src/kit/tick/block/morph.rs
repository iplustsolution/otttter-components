use super::diff::pairs;
use super::draw::{act, span, tool, View};
use super::item::CodeFile;
use super::live::Deed;
use crate::icons;
use crate::kit::ink::{read, Ink};
use crate::kit::tick::{button, part, Part};

#[derive(Clone, Debug, PartialEq)]
pub struct Tok {
    pub id: usize,
    pub ink: Ink,
    pub text: String,
    pub x: usize,
    pub y: usize,
}

fn wide(text: &str, from: usize) -> usize {
    text.chars().fold(from, |at, letter| match letter {
        '\t' => at + 4 - at % 4,
        _ if letter as u32 >= 0x1100 => at + 2,
        _ => at + 1,
    })
}

fn split(code: &str, lang: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    for (y, line) in read(code, lang).into_iter().enumerate() {
        let mut x = 0;
        for (ink, text) in line {
            let mut rest = text;
            while !rest.is_empty() {
                let blank = rest.len() - rest.trim_start().len();
                x = wide(&rest[..blank], x);
                rest = &rest[blank..];
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                if end > 0 {
                    out.push(Tok { id: 0, ink, text: rest[..end].into(), x, y });
                    x = wide(&rest[..end], x);
                }
                rest = &rest[end..];
            }
        }
    }
    out
}

pub fn track(files: &[CodeFile]) -> Vec<Vec<Tok>> {
    let mut next = 0;
    let mut all: Vec<Vec<Tok>> = Vec::with_capacity(files.len());
    for file in files {
        let mut now = split(&file.code, file.read());
        let texts = |list: &[Tok]| list.iter().map(|tok| tok.text.clone()).collect::<Vec<String>>();
        let held = all.last().map(|last| (pairs(&texts(last), &texts(&now)), last)).map(|(same, last)| same.into_iter().map(|(a, b)| (b, last[a].id)).collect::<Vec<_>>()).unwrap_or_default();
        let mut held = held.into_iter().peekable();
        for (at, tok) in now.iter_mut().enumerate() {
            tok.id = match held.next_if(|(place, _)| *place == at) {
                Some((_, id)) => id,
                None => {
                    next += 1;
                    next
                }
            };
        }
        all.push(now);
    }
    all
}

pub fn merge<'a>(now: &'a [Tok], past: &'a [Tok]) -> Vec<(&'a Tok, bool)> {
    let mut out = Vec::with_capacity(now.len() + past.len());
    let known: std::collections::HashSet<usize> = now.iter().map(|tok| tok.id).collect();
    let mut past = past.iter().peekable();
    let kept: std::collections::HashSet<usize> = past.clone().map(|tok| tok.id).collect();
    for tok in now {
        if kept.contains(&tok.id) {
            while let Some(old) = past.next_if(|old| old.id != tok.id) {
                if !known.contains(&old.id) {
                    out.push((old, true));
                }
            }
            past.next();
        }
        out.push((tok, false));
    }
    out.extend(past.filter(|old| !known.contains(&old.id)).map(|old| (old, true)));
    out
}

pub(super) fn stage<N>(view: &View, steps: &[CodeFile], files: &[CodeFile], at: usize) -> Vec<Part<N>> {
    let live = view.live;
    let last = files.len();
    let all = track(files);
    let file = &files[at.min(last - 1)];
    let past = live.and_then(|live| live.mood.from).and_then(|from| all.get(from));
    let toks = merge(&all[at], past.map_or(&[], |past| past.as_slice()));
    let most = |of: fn(&Tok) -> usize| all.iter().flatten().map(of).max().unwrap_or(0) + 1;
    let rows = file.code.split('\n').count();
    let mut code = part("div", "ot-cb-mv").set("aria-hidden", "true").set("data-h", rows.to_string()).set("data-cols", most(|tok| wide(&tok.text, tok.x)).min(160).to_string());
    if view.p.has("lines") || view.p.has("links") {
        code = code.set("data-w", rows.to_string().len().max(2).to_string()).all((0..rows).map(|y| part("i", "ot-cb-no").key(format!("n{y}")).set("data-y", y.to_string()).set("data-n", (y + file.start).to_string())));
    }
    let spots = |y: usize| y + file.start;
    code = code.all(file.tones.iter().flat_map(|(tone, lines)| lines.0.iter().map(move |(from, to)| (*tone, *from, *to))).enumerate().map(|(at, (tone, from, to))| {
        part("i", "ot-cb-bar").key(format!("b{at}")).set("data-k", tone).set("data-y", from.saturating_sub(file.start).to_string()).set("data-tall", (to + 1 - from).min(rows).to_string())
    }));
    code = code.all(toks.into_iter().map(|(tok, out)| {
        let class = if tok.ink == Ink::Plain { "ot-cb-t".to_string() } else { format!("ot-cb-t {}", tok.ink.class()) };
        let dim = !file.focus.0.is_empty() && !file.focus.has(spots(tok.y));
        part("span", class).key(format!("t{}", tok.id)).set("data-x", tok.x.min(160).to_string()).set("data-y", tok.y.to_string()).when(out, "data-gone", "").when(dim, "data-dim", "").say(tok.text.clone())
    }));
    let name = |at: usize, step: &CodeFile| if step.name.is_empty() { format!("Step {}", at + 1) } else { step.name.clone() };
    let mut screen = part("div", "ot-cb-screen").add(part("div", "ot-cb-pre").set("tabindex", "0").set("role", "group").set("aria-label", format!("Code, {}", name(at, file))).add(part("pre", "sr-only").say(file.code.clone())).add(code));
    if view.p.head() == "none" {
        screen = screen.all(view.copy());
    }
    let scrolls = view.p.has("scroll");
    let words = steps.iter().enumerate().map(|(now, step)| {
        let title = part("span", "ot-cb-say-t").add(span("ot-cb-num", (now + 1).to_string()).set("aria-hidden", "true")).add(span("", name(now, step)));
        let body = (!step.text.is_empty()).then(|| span("ot-cb-say-p", step.text.clone()));
        button("ot-cb-say", act(Deed::Step(now))).when(now == at, "aria-current", "step").add(title).all(body)
    });
    let mut tale = part("div", "ot-cb-tale").set("data-as", if scrolls { "scroll" } else { "list" });
    if scrolls {
        tale = tale.set("tabindex", "0").set("role", "group").set("aria-label", "Steps").on("scroll", act(Deed::Scrolled));
    }
    tale = tale.all(words);
    let play = live.is_some_and(|live| live.mood.play);
    let mut bar = part("div", "ot-cb-steps").add(tool(icons::chevron_left(), "Step back", Deed::Walk(false)).when(at == 0, "aria-disabled", "true"));
    let mut dots = part("span", "ot-cb-pips").set("aria-hidden", "true");
    for now in 0..last {
        let mut pip = part("i", "").when(now == at, "data-on", "").when(now < at, "data-past", "");
        if now == at && play {
            let secs = view.p.auto.map_or(4, |auto| auto.get().clamp(1.0, 60.0) as u32);
            pip = pip.add(part("i", "ot-cb-pace").key(format!("p{now}")).set("data-pace", secs.to_string()).on("animationend", act(Deed::Walk(true))));
        }
        dots = dots.add(pip);
    }
    bar = bar.add(dots).add(span("ot-cb-count", format!("{} / {last}", at + 1)).set("aria-hidden", "true"));
    if view.p.auto.is_some() {
        bar = bar.add(tool(if play { icons::pause() } else { icons::play() }, if play { "Pause" } else { "Play" }, Deed::Play));
    }
    bar = bar.add(tool(icons::chevron_right(), "Step ahead", Deed::Walk(true)).when(at + 1 == last && !play, "aria-disabled", "true"));
    vec![part("div", "ot-cb-show").on("keydown", act(Deed::StepKey)).add(tale).add(screen), bar]
}
