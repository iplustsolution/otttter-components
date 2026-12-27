use super::plan::Unit;
use super::{css, Cast, Sheet, Typewriter};
use crate::kit::cx;
use crate::kit::ink;
use crate::kit::tick::{part, Kid, Part};

const LENS: &str = "<svg viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" aria-hidden=\"true\"><circle cx=\"9\" cy=\"9\" r=\"5.6\"/><path d=\"M13.3 13.3L17 17\"/></svg>";

fn tone(line: &str) -> &'static str {
    let low = line.trim_start().to_lowercase();
    if low.starts_with("error") || low.starts_with('✗') || low.starts_with("failed") {
        "ot-tw-bad"
    } else if low.starts_with("warning") || low.starts_with('!') {
        "ot-tw-warn"
    } else if low.starts_with('✓') || low.starts_with('✔') || low.starts_with("finished") || low.starts_with("done") || low.starts_with("ok") {
        "ot-tw-ok"
    } else {
        "ot-tw-out"
    }
}

impl<N> Typewriter<N> {
    pub(super) fn scene(&self) -> bool {
        ["terminal", "code", "chat", "search"].iter().any(|word| self.look.has(word))
    }

    fn script(&mut self) -> Vec<String> {
        match self.lines.take() {
            Some(lines) => lines.0,
            None => self.text.take().unwrap_or_default().lines().map(str::to_string).collect(),
        }
    }

    pub(super) fn terminal(&mut self) -> Cast<N> {
        let mut typist = self.typist();
        typist.unit = Unit::Letter;
        let pace = typist.pace;
        let mut kids: Vec<Kid<N>> = Vec::new();
        for line in self.script() {
            let row = part("span", "ot-tw-row");
            let command = ["$ ", "> ", "# ", "% "].iter().find_map(|sign| line.strip_prefix(sign).map(|rest| (*sign, rest.to_string())));
            let row = match command {
                Some((sign, rest)) => {
                    let row = row.add(typist.whole("ot-tw-ps", sign, 60.0));
                    typist.rest(pace * 9.0);
                    let row = row.all(typist.cut(&rest, ""));
                    typist.rest(pace * 7.0);
                    row
                }
                None if line.trim().is_empty() => row,
                None => {
                    let row = row.add(typist.whole(tone(&line), &line, 40.0));
                    typist.rest(pace * 5.0);
                    row
                }
            };
            typist.said.push('\n');
            kids.push(Kid::Part(row));
        }
        Cast { kids, typist }
    }

    pub(super) fn source(&mut self) -> Cast<N> {
        let mut typist = self.typist();
        typist.unit = Unit::Letter;
        typist.steady = true;
        let code = self.script().join("\n");
        let lang = self.lang.take().unwrap_or_else(|| "rust".to_string());
        let mut kids: Vec<Kid<N>> = Vec::new();
        for line in ink::read(&code, &lang) {
            let mut row = part("span", "ot-tw-row");
            for (ink, text) in line {
                row = row.all(typist.cut(text, ink.class()));
            }
            typist.rest(typist.pace * 5.0);
            typist.said.push('\n');
            kids.push(Kid::Part(row));
        }
        Cast { kids, typist }
    }

    pub(super) fn chat(&mut self) -> Cast<N> {
        let mut typist = self.typist();
        let pace = typist.pace;
        let mut kids: Vec<Kid<N>> = Vec::new();
        for line in self.script() {
            let (mine, text) = match (line.strip_prefix("me:"), line.strip_prefix("them:")) {
                (Some(text), _) => (true, text.trim()),
                (None, Some(text)) => (false, text.trim()),
                _ => (false, line.trim()),
            };
            let at = typist.step(260.0, 500.0 + pace * (text.chars().count().min(60) as f64) * 0.4);
            typist.step(120.0, 700.0);
            typist.said.push_str(if mine { "Me: " } else { "Them: " });
            typist.said.push_str(text);
            typist.said.push('\n');
            let dots = part("i", "ot-tw-dots").all((0..3).map(|_| part::<N>("u", "")));
            kids.push(Kid::Part(part("span", cx(&["ot-tw-msg", if mine { "me" } else { "" }, &format!("w{at}")])).add(dots).add(part("i", "ot-tw-text").say(text))));
        }
        Cast { kids, typist }
    }

    pub(super) fn frame(&mut self, sheet: &mut Sheet, front: &str, said: String, body: Vec<Part<N>>, ticks: Vec<Part<N>>) -> Part<N> {
        let look = self.look.clone();
        let id = look.id.clone();
        let title = self.title.take();
        let heard = part("span", "sr-only ot-tw-said").say(said);
        if look.has("search") {
            sheet.add(css::SEARCH);
            let label = self.label.take().unwrap_or_else(|| "Search".to_string());
            let mut field = part("input", "").set("type", "search").set("placeholder", " ").set("aria-label", label).put("id", id);
            field.main = true;
            let stack = part("span", "ot-tw-stack").set("aria-hidden", "true").all(body).all(ticks);
            sheet.add(css::STACK);
            return part("label", look.finish(&cx(&["ot-tw-find", front]))).add(Kid::Draw(LENS.to_string())).add(field).add(stack);
        }
        if look.has("chat") {
            sheet.pair(css::CHAT);
            let mut root = part("div", look.finish(&cx(&["ot-tw-chat", front]))).put("id", id).add(heard).add(part("div", "").set("aria-hidden", "true").all(body).all(ticks));
            root.main = true;
            return root;
        }
        sheet.add(css::TERMINAL);
        let code = look.has("code");
        let mut bar = part("div", "ot-tw-bar").set("aria-hidden", "true");
        if !code || title.is_some() {
            bar = bar.all((0..3).map(|_| part::<N>("i", ""))).all(title.map(Kid::Text));
        }
        let shell = if code {
            sheet.add(css::CODE);
            sheet.add(ink::INK);
            cx(&["ot-tw-card bg-white text-stone-900 dark:bg-[#0f0e13] dark:text-stone-100", ink::PAPER, front])
        } else {
            cx(&["ot-tw-term", front])
        };
        let mut root = part("div", look.finish(&shell)).put("id", id).add(heard);
        root.main = true;
        if !bar.kids.is_empty() {
            root = root.add(bar);
        }
        root.add(part("div", "ot-tw-page").set("aria-hidden", "true").all(body).all(ticks))
    }
}
