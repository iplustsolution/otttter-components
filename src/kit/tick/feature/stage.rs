use super::super::{part, Kid, Part};
use super::{css, scene, Ink};
use crate::kit::{cx, short_hash, Feature};
use crate::{icons, Num, Visual};

const MOCKS: [&str; 5] = ["browser", "phone", "terminal", "chat", "editor"];
const POWER: &str = "<svg viewBox=\"0 0 22 12\" fill=\"none\" stroke=\"currentColor\" aria-hidden=\"true\"><rect x=\".6\" y=\".6\" width=\"18\" height=\"10.8\" rx=\"3.2\" opacity=\".5\"/><path d=\"M20.800 4.200v3.600\" stroke-width=\"1.6\" stroke-linecap=\"round\" opacity=\".5\"/><rect x=\"2.4\" y=\"2.4\" width=\"12\" height=\"7.2\" rx=\"1.8\" fill=\"currentColor\" stroke=\"none\"/></svg>";

fn pieces<N>(line: &str) -> Vec<Kid<N>> {
    let mut out: Vec<Kid<N>> = Vec::new();
    let mut plain = String::new();
    let letters: Vec<char> = line.chars().collect();
    let mut at = 0;
    let mark = |out: &mut Vec<Kid<N>>, plain: &mut String, tag: &'static str, text: String| {
        if !plain.is_empty() {
            out.push(Kid::Text(std::mem::take(plain)));
        }
        out.push(part(tag, "").say(text).into());
    };
    while at < letters.len() {
        let letter = letters[at];
        let rest: String = letters[at..].iter().collect();
        if rest.starts_with("//") && !plain.ends_with(':') || letter == '#' && plain.trim().is_empty() && !rest.starts_with("#[") {
            mark(&mut out, &mut plain, "u", rest);
            break;
        }
        if letter == '"' {
            let end = letters[at + 1..].iter().position(|next| *next == '"').map_or(letters.len(), |end| at + end + 2);
            mark(&mut out, &mut plain, "i", letters[at..end].iter().collect());
            at = end;
            continue;
        }
        if letter.is_alphabetic() || letter == '_' {
            let end = letters[at..].iter().position(|next| !next.is_alphanumeric() && *next != '_').map_or(letters.len(), |end| at + end);
            let word: String = letters[at..end].iter().collect();
            match letters.get(end) {
                Some('!' | '(') => mark(&mut out, &mut plain, "b", word),
                Some(':') if letters.get(end + 1) != Some(&':') => mark(&mut out, &mut plain, "s", word),
                _ => plain.push_str(&word),
            }
            at = end;
            continue;
        }
        plain.push(letter);
        at += 1;
    }
    if !plain.is_empty() {
        out.push(Kid::Text(plain));
    }
    out
}

fn listing<N>(text: &str, shell: bool) -> Part<N> {
    let line = |line: &str| {
        let row = part("span", "");
        match (shell, line.strip_prefix("$ ")) {
            (true, Some(typed)) => row.add(part("b", "").say("$ ")).say(typed),
            (true, None) if line.trim_start().starts_with(['\u{2713}', '\u{2714}']) => row.add(part("i", "").say(line)),
            (true, None) => row.add(part("u", "").say(line)),
            _ => row.all(pieces(line)),
        }
    };
    part("pre", "ot-ft-code").when(!shell, "data-lines", "").when(shell, "data-tail", "").add(part("code", "").all(text.trim_matches('\n').lines().map(line)))
}

impl<N: From<String>> Feature<N> {
    fn picture(&mut self) -> Option<Part<N>> {
        if let Some(src) = self.video.take() {
            let live = self.look.has("live");
            let video = part("video", "ot-ft-pic").set("src", src).set("playsinline", "").set("preload", "metadata").put("poster", self.poster.take()).put("aria-label", self.alt.take().or_else(|| self.title.clone()));
            let video = if live { video.set("autoplay", "").set("muted", "").set("loop", "") } else { video.set("controls", "") };
            return Some(part("div", "ot-ft-view ot-ft-shot").add(video));
        }
        let image = self.image.take()?;
        Some(part("div", "ot-ft-view ot-ft-shot").add(part("img", "ot-ft-pic").set("src", image).set("alt", self.alt.take().unwrap_or_default()).set("loading", "lazy").set("decoding", "async")))
    }

    fn talks(&mut self) -> Option<Part<N>> {
        let talk = self.talk.take()?.0;
        let typing = |text: &str| matches!(text.trim(), "..." | "\u{2026}");
        let rows = talk.into_iter().map(|(who, text)| {
            let me = matches!(who.trim().to_lowercase().as_str(), "me" | "you" | "user" | "guest");
            let row = part("li", if typing(&text) { "ot-ft-dots" } else { "" }).when(me, "data-me", "");
            if typing(&text) {
                row.all((0..3).map(|_| part("i", ""))).add(part("span", "sr-only").say(format!("{who} is typing")))
            } else {
                row.add(part("span", "sr-only").say(format!("{who}: "))).say(text)
            }
        });
        Some(part("ol", "ot-ft-talk").all(rows))
    }

    fn frame(&mut self, kind: &'static str, inner: Vec<Part<N>>, own: Option<N>) -> Part<N> {
        let address = self.address.take();
        let lights = || (0..3).map(|_| part("i", ""));
        let shell = part("div", "ot-ft-mock").set("data-ft-mock", kind);
        let view = part("div", "ot-ft-view").all(inner).all(own.map(|own| part("div", "ot-ft-body").add(Kid::Own(own))));
        let bar = part("div", "ot-ft-bar");
        match kind {
            "phone" => {
                let clock = part("div", "ot-ft-clock").set("aria-hidden", "true").say(address.unwrap_or_else(|| "9:41".into())).add(part("i", "")).add(Kid::Draw(POWER.into()));
                shell.add(clock).add(view)
            }
            "chat" => {
                let face = part("span", "ot-ft-face").set("aria-hidden", "true").add(Kid::from(Visual::from(icons::sparkles())));
                shell.add(bar.add(face).add(part("span", "").say(address.unwrap_or_else(|| "Assistant".into()))).add(part("small", "").say("Online"))).add(view)
            }
            _ => {
                let usual = match kind {
                    "browser" => "your-site.com",
                    "terminal" => "Terminal",
                    _ => "main.rs",
                };
                shell.add(bar.set("aria-hidden", "true").all(lights()).add(part("span", "ot-ft-at").say(address.unwrap_or_else(|| usual.into()))).all((kind != "editor").then(|| part("b", "")))).add(view)
            }
        }
    }

    pub fn stage(&mut self, ink: &mut Ink) -> Option<Part<N>> {
        if !self.staged() {
            return None;
        }
        ink.want("stage");
        let shell = self.code.as_deref().is_some_and(|code| code.trim_start().starts_with("$ "));
        let named = self.mock.take().and_then(|mock| MOCKS.into_iter().find(|kind| *kind == mock.trim().to_lowercase()));
        let demo = self.demo.take();
        let kind = named.or(if demo.is_some() || self.scene.is_some() || self.image.is_some() || self.video.is_some() {
            None
        } else if self.talk.is_some() {
            Some("chat")
        } else if shell {
            Some("terminal")
        } else {
            Some("editor")
        });
        let mut inner: Vec<Part<N>> = Vec::new();
        let mut ground = kind.is_some() || demo.is_some();
        if demo.is_none() {
            if let Some(name) = self.scene.take() {
                let name = scene::known(&name);
                ink.draws(name);
                ground = true;
                inner.push(scene::drawing(name));
            } else if let Some(picture) = self.picture() {
                inner.push(picture);
            } else if let Some(talk) = self.talks() {
                inner.push(talk);
            } else if let Some(code) = self.code.take() {
                ink.want("panel");
                inner.push(listing(&code, shell || kind == Some("terminal")));
            }
        }
        let tall = self.tall.map(Num::get).filter(|tall| tall.is_finite() && *tall > 0.0);
        let key = tall.map(|tall| {
            let vars = format!("--ft-tall:{}rem", tall / 16.0);
            let key = short_hash(&vars);
            ink.rule(css::sizes(&key, &vars));
            key
        });
        let class = cx(&["ot-ft-stage", if ground { "ot-ft-ground" } else { "" }, if key.is_some() { "ot-ft-tall" } else { "" }]);
        let mut stage = part("div", crate::tw(&class, self.stage_class.as_deref())).put("data-ft-key", key);
        stage = match kind {
            Some(kind) => {
                ink.want("mock");
                match kind {
                    "phone" => ink.want("phone"),
                    "chat" => ink.want("chat"),
                    "browser" => {}
                    _ => ink.want("terminal"),
                }
                if self.talk.is_some() || kind != "chat" && inner.iter().any(|piece| piece.tag == "ol") {
                    ink.want("chat");
                }
                stage.add(part("div", "ot-ft-set-off").add(self.frame(kind, inner, demo)))
            }
            None => stage.all(inner).all(demo.map(|demo| part("div", "ot-ft-free").add(Kid::Own(demo)))),
        };
        if self.look.has("locked") {
            stage = stage.add(part("div", "ot-ft-lock").add(part("span", "").add(Kid::from(Visual::from(icons::lock()))).add(part("span", "sr-only").say("Locked"))));
        }
        Some(stage)
    }
}
