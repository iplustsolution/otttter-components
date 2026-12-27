use super::{css, Sheet, Typewriter};
use crate::kit::shine::cut::words;
use crate::kit::tick::{part, Kid, Part};
use crate::kit::{cx, short_hash};

const STEPS: usize = 24;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flow {
    runs: Vec<(usize, usize)>,
    text: String,
}

fn count(text: &str) -> usize {
    words(text).iter().filter(|word| !word.trim().is_empty()).count()
}

impl Flow {
    pub fn grow(&mut self, text: &str) -> bool {
        if text == self.text {
            return false;
        }
        if !text.starts_with(self.text.trim_end()) {
            self.runs.clear();
        }
        let have = self.runs.last().map_or(0, |(from, size)| from + size);
        let now = count(text);
        if now > have {
            self.runs.push((have, now - have));
        }
        self.text = text.to_string();
        true
    }

    pub fn step(&self, word: usize) -> usize {
        match self.runs.iter().rev().find(|(from, _)| word >= *from) {
            Some((from, size)) => (word - from) * STEPS / (*size).max(STEPS),
            None => 0,
        }
    }
}

impl<N> Typewriter<N> {
    pub fn pour(mut self, flow: &Flow) -> Vec<Part<N>> {
        let look = self.look.clone();
        let text = self.value.take().unwrap_or_default();
        let busy = self.streaming.unwrap_or(false);
        let colors = self.colors();
        let name = format!("ot-tw-{}", short_hash(&colors));
        let pace = self.pace() * 0.5;
        let mut sheet = Sheet::default();
        sheet.pair(css::STREAM);
        sheet.add(&format!(".{name}{{{colors}}}"));
        sheet.add(&(1..STEPS).map(|step| format!(".ot-tw-flow .d{step}{{animation-delay:{:.0}ms}}", pace * step as f64)).collect::<String>());
        let flag = if colors.contains("--tw-k") { "[--tw-k:0%] dark:[--tw-k:100%]" } else { "" };
        let mut root = part("div", look.finish(&cx(&[&name, "ot-tw-flow", flag]))).put("id", look.id.clone()).set("aria-live", "polite").set("aria-busy", if busy { "true" } else { "false" });
        root.main = true;
        let mut kids: Vec<Kid<N>> = Vec::new();
        if text.trim().is_empty() {
            if busy {
                kids.push(Kid::Part(part("span", "ot-tw-wait").say(self.thinking.take().unwrap_or_else(|| "Thinking\u{2026}".to_string()))));
            }
        } else {
            let mut at = 0;
            for word in words(&text) {
                let bare = word.trim_end();
                if !bare.is_empty() {
                    let step = flow.step(at);
                    kids.push(Kid::Part(part("span", if step > 0 { format!("ot-tw-new d{step}") } else { "ot-tw-new".into() }).say(bare)));
                    at += 1;
                }
                if bare.len() < word.len() {
                    kids.push(Kid::Text(word[bare.len()..].to_string()));
                }
            }
            if busy && !look.has("nocursor") {
                kids.push(Kid::Part(part("b", "").set("aria-hidden", "true")));
            }
        }
        vec![sheet.done(), root.all(kids)]
    }
}
