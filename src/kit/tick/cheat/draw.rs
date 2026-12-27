use super::super::{part, Act, Kid, Part};
use super::live::{Deed, Group, Kit, Mood, Quiz, Take};
use super::rows::{KbdRow, Kept};
use super::words::Word;
use super::{Shape, SKINS};
use crate::kit::cx;
use crate::kit::keycap::names::{drawn, is_modifier, legend, KeyChord, KeyCombo, KeySystem, KeyWords, Legend};
use crate::kit::keycap::{self, KeyPairs, Keys};
use crate::kit::many_css::{hex, hue};
use crate::{icons, Strs, Visual};

const VARS: &str = "[--kh-p:#fff] [--kh-m:#1c1917] [--kh-dim:#57534e] [--kh-mix:#1c1917] [--kh-part:58%] [--kh-line:rgb(28_25_23/.08)] [--kh-wash:rgb(28_25_23/.045)] [--kh-c1:#fff] [--kh-c2:#f5f5f4] [--kh-cl:#d6d3d1] [--kh-cd:#c9c4bf] [--kh-ct:#44403c] [--kh-top:rgb(255_255_255/.9)] [--kh-far:rgb(28_25_23/.28)] [--kh-veil:rgb(12_10_9/.45)] [--kh-good:#047857] [--kh-bad:#b91c1c] [--kh-warn:#92400e] dark:[--kh-p:#211e1c] dark:[--kh-m:#fafaf9] dark:[--kh-dim:#a8a29e] dark:[--kh-mix:#fff] dark:[--kh-part:56%] dark:[--kh-line:rgb(255_255_255/.1)] dark:[--kh-wash:rgb(255_255_255/.055)] dark:[--kh-c1:#4a4541] dark:[--kh-c2:#322e2b] dark:[--kh-cl:#12100e] dark:[--kh-cd:#0c0a09] dark:[--kh-ct:#f5f5f4] dark:[--kh-top:rgb(255_255_255/.06)] dark:[--kh-far:rgb(0_0_0/.9)] dark:[--kh-veil:rgb(12_10_9/.62)] dark:[--kh-good:#34d399] dark:[--kh-bad:#fca5a5] dark:[--kh-warn:#fcd34d]";

pub struct Seats<N> {
    pub trigger: Option<N>,
    pub kids: Vec<N>,
}

struct Page<'a> {
    kit: &'a Kit,
    mood: &'a Mood,
    kept: &'a Kept,
    open: bool,
}

fn act(deed: Deed) -> Act {
    Act::Cheat(deed)
}

fn icon<N>(class: &str, svg: impl Into<Visual>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::from(svg.into()))
}

fn text<N>(class: &str, words: impl Into<String>) -> Part<N> {
    part("span", class).say(words)
}

fn tool<N>(class: &str, deed: Deed) -> Part<N> {
    part("button", cx(&["ot-kh-btn", class])).set("type", "button").on("click", act(deed))
}

fn face<N>(code: &str, system: KeySystem) -> Part<N> {
    match legend(code, system, KeyWords::Auto) {
        Legend::Icon(name) => part("span", "ot-kh-i").add(Kid::Draw(drawn(name))),
        Legend::Text(words) => text("ot-kh-t", words),
    }
}

pub fn pieces(words: &str, query: &str) -> Vec<(bool, String)> {
    let small = |letter: char| letter.to_lowercase().next().unwrap_or(letter);
    let letters: Vec<char> = words.chars().collect();
    let plain: Vec<char> = letters.iter().copied().map(small).collect();
    let mut hits = vec![false; letters.len()];
    for word in query.split_whitespace() {
        let word: Vec<char> = word.chars().map(small).collect();
        if let Some(at) = plain.windows(word.len()).position(|part| part == word) {
            hits[at..at + word.len()].fill(true);
        }
    }
    let mut out: Vec<(bool, String)> = Vec::new();
    for (letter, hit) in letters.into_iter().zip(hits) {
        match out.last_mut() {
            Some((known, piece)) if *known == hit => piece.push(letter),
            _ => out.push((hit, letter.to_string())),
        }
    }
    out
}

impl Page<'_> {
    fn say(&self, word: Word) -> String {
        self.kit.voice.say(word)
    }

    fn cap<N>(&self, code: &str) -> Part<N> {
        let (apple, other) = (legend(code, KeySystem::Apple, KeyWords::Auto), legend(code, KeySystem::Other, KeyWords::Auto));
        let cap = part("kbd", crate::tw("ot-kh-cap", self.kit.p.key_class.as_deref()));
        if apple == other {
            cap.add(face(code, KeySystem::Other))
        } else {
            cap.add(part("span", "ot-kh-os").set("data-os", "a").add(face(code, KeySystem::Apple))).add(part("span", "ot-kh-os").set("data-os", "b").add(face(code, KeySystem::Other)))
        }
    }

    fn chord<N>(&self, keys: &[String]) -> Part<N> {
        part("span", "ot-kh-chord").all(keys.iter().map(|key| self.cap(key)))
    }

    fn caps<N>(&self, keys: &str, live: bool) -> Part<N> {
        let mut set = part("span", "ot-kh-set").set("aria-hidden", "true");
        for (at, way) in KeyCombo::read(keys).ways.iter().enumerate() {
            if at > 0 {
                set = set.add(text("ot-kh-mid", self.say(Word::Or)));
            }
            let done = if live { self.kit.done(self.mood, way) } else { 0 };
            for (step, chord) in way.iter().enumerate() {
                if step > 0 {
                    set = set.add(text("ot-kh-mid", self.say(Word::Then)));
                }
                set = set.add(self.chord(chord).when(step < done, "data-done", ""));
            }
        }
        set
    }

    fn spoken(&self, keys: &str) -> String {
        let combo = KeyCombo::read(keys);
        if combo.is_empty() { self.say(Word::Unset) } else { combo.spoken(self.kit.system(self.mood)) }
    }

    fn head<N>(&self) -> Part<N> {
        let p = &self.kit.p;
        let quiz = self.mood.quiz.is_some();
        let hangs = self.kit.shape.hangs();
        let level = p.level.map_or(if hangs { 2 } else { 3 }, |level| level.get().clamp(1.0, 6.0) as usize);
        let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][level - 1];
        let title = p.title.clone().unwrap_or_else(|| self.say(Word::Title));
        let words = part("div", "ot-kh-words")
            .add(part(tag, "ot-kh-title").set("id", format!("{}-title", self.kit.uid)).say(title))
            .all(p.text.clone().map(|text| part("p", "ot-kh-text").set("id", format!("{}-about", self.kit.uid)).say(text)));
        let mut head = part("div", "ot-kh-head");
        if self.kit.shape != Shape::Popover {
            head = head.add(icon("ot-kh-badge", icons::keyboard()));
        }
        head = head.add(words);
        if self.kit.rich && !self.mood.peek {
            if p.has("practice") {
                let name = self.say(if quiz { Word::Done } else { Word::Practice });
                head = head.add(tool("ot-kh-soft", Deed::Practice).when(quiz, "data-on", "").add(icon("ot-kh-i", icons::graduation_cap())).add(text("ot-kh-name", name.clone())).set("aria-label", name));
            }
            if p.has("edit") && !quiz {
                let name = self.say(if self.mood.edit { Word::Done } else { Word::Change });
                let sign = if self.mood.edit { icons::check() } else { icons::pencil() };
                head = head.add(tool("ot-kh-soft", Deed::Edit).when(self.mood.edit, "data-on", "").add(icon("ot-kh-i", sign)).add(text("ot-kh-name", name.clone())).set("aria-label", name));
            }
            if p.has("print") {
                head = head.add(tool("ot-kh-icon", Deed::Print).set("aria-label", self.say(Word::Print)).add(icon("ot-kh-i", icons::printer())));
            }
        }
        if hangs && !self.mood.peek {
            let close = part("button", "ot-kh-btn ot-kh-icon ot-kh-x").set("type", "button").set("aria-label", self.say(Word::Close)).add(icon("ot-kh-i", icons::x()));
            head = head.add(if self.kit.rich { close.on("click", act(Deed::Close("button"))) } else { close.set("popovertarget", self.id()).set("popovertargetaction", "hide") });
        }
        head
    }

    fn id(&self) -> String {
        self.kit.p.look.id.clone().unwrap_or_else(|| self.kit.uid.clone())
    }

    fn find<N>(&self) -> Option<Part<N>> {
        let p = &self.kit.p;
        let searches = p.searches() && self.mood.quiz.is_none() && !self.mood.peek && self.kit.rich;
        let systems = p.has("systems") && !self.mood.peek;
        if !searches && !systems {
            return None;
        }
        let mut row = part("div", "ot-kh-tools");
        if searches {
            let hint = p.search.clone().unwrap_or_else(|| self.say(Word::Search));
            let mut field = part("span", "ot-kh-find").when(self.mood.listen, "data-listen", "").add(icon("ot-kh-i", icons::search()));
            field = if self.mood.listen {
                let heard = &self.mood.heard;
                let inner = if heard.is_empty() { text("ot-kh-ask", self.say(Word::Keys)) } else { self.caps(heard, false) };
                field.add(part("span", "ot-kh-heard").key("heard").set("role", "status").add(inner).all((!heard.is_empty()).then(|| text("sr-only", self.spoken(heard)))))
            } else {
                field.add(
                    part("input", "ot-kh-input")
                        .key("input")
                        .set("id", format!("{}-find", self.kit.uid))
                        .set("type", "text")
                        .set("role", "searchbox")
                        .set("form", "")
                        .set("autocomplete", "off")
                        .set("spellcheck", "false")
                        .set("enterkeyhint", "search")
                        .set("aria-label", hint.clone())
                        .set("placeholder", hint)
                        .set("value", self.mood.query.clone())
                        .on("input", act(Deed::Search)),
                )
            };
            if !self.mood.query.is_empty() {
                field = field.add(tool("ot-kh-icon ot-kh-small", Deed::Wipe).key("wipe").set("aria-label", self.say(Word::Cancel)).add(icon("ot-kh-i", icons::x())));
            }
            field = field.add(
                tool("ot-kh-icon ot-kh-small ot-kh-ear", Deed::Listen)
                    .key("ear")
                    .set("aria-label", self.say(Word::Find))
                    .set("title", self.say(Word::Find))
                    .set("aria-pressed", if self.mood.listen { "true" } else { "false" })
                    .add(icon("ot-kh-i", icons::keyboard())),
            );
            row = row.add(field);
        }
        if systems {
            let choose = |value: &str, name: &str, sign: &str| {
                let input = part("input", "sr-only").set("type", "radio").set("name", format!("{}-os", self.kit.uid)).set("form", "").set("value", value);
                part("label", "ot-kh-seg").set("data-os", value).add(input).add(part("span", "ot-kh-pill").set("aria-hidden", "true")).add(icon("ot-kh-i", Visual::Svg(drawn(sign)))).add(text("ot-kh-t", name))
            };
            row = row.add(part("span", "ot-kh-segs ot-kh-sys").set("role", "radiogroup").set("aria-label", "macOS / Windows").add(choose("a", "Mac", "command")).add(choose("b", "Windows", "windows")));
        }
        Some(row)
    }

    fn tabs<N>(&self) -> Option<Part<N>> {
        if !self.kit.has_tabs() || self.mood.quiz.is_some() || self.mood.peek {
            return None;
        }
        let names = self.kit.names();
        let total = self.kit.rows.len();
        let named = std::iter::once((0, self.say(Word::All), total)).chain(names.iter().enumerate().map(|(at, name)| (at + 1, if name.is_empty() { "…".to_string() } else { name.to_string() }, self.kit.rows.iter().filter(|row| row.group == *name).count())));
        let tabs = named.map(|(at, name, count)| {
            let chosen = if self.kit.rich { self.mood.tab == at } else { at == 0 };
            let input = part("input", "sr-only").set("type", "radio").set("form", "").set("name", format!("{}-tab", self.kit.uid)).set("value", at.to_string()).set("data-t", at.min(24).to_string()).when(chosen, "checked", "");
            let input = if self.kit.rich { input.on("change", act(Deed::Tab(at))) } else { input };
            part("label", "ot-kh-tab").add(input).add(text("", name)).add(text("ot-kh-count", count.to_string()).set("aria-hidden", "true"))
        });
        Some(part("div", "ot-kh-tabs").set("role", "radiogroup").set("aria-label", self.say(Word::Groups)).all(tabs))
    }

    fn row<N>(&self, at: usize) -> Part<N> {
        let row = &self.kit.rows[at];
        let mood = self.mood;
        let keys = self.kept.keys(row);
        let edit = mood.edit && !row.fixed && !row.off;
        let runs = self.kit.runs(row) && !mood.edit && !mood.peek;
        let take = mood.take.as_ref().filter(|take| take.row == at);
        let double = self.kit.doubles(self.kept, at, self.kit.system(mood)).filter(|_| take.is_none());
        let what = part("span", "ot-kh-what")
            .add(part("span", "ot-kh-line-1").add(self.marked(&row.text)).all(row.badge.clone().map(|badge| text("ot-kh-new", badge))).all(self.uses(row)))
            .all(row.hint.clone().map(|hint| text("ot-kh-hint", hint)));
        let mut line = if runs { part("button", "ot-kh-line ot-kh-go").set("type", "button").on("click", act(Deed::Choose(at))).put("aria-keyshortcuts", KeyCombo::read(keys).aria()) } else { part("div", "ot-kh-line") };
        let signs = self.kit.rows.iter().any(|two| two.group == row.group && two.icon.is_some());
        line = line.all(row.icon.clone().map(|sign| icon("ot-kh-tile", sign)).or_else(|| signs.then(|| part("span", "ot-kh-tile")))).add(what);
        line = match take {
            Some(take) => line.add(self.recorder(take)),
            None if edit => line.add(self.picker(at, row, keys)),
            None if keys.trim().is_empty() => line.add(text("ot-kh-unset", self.say(Word::Unset))),
            None => line.add(text("sr-only", self.spoken(keys))).add(self.caps(keys, true)),
        };
        let mut item = part("li", "ot-kh-row").key(row.id.clone()).set("id", format!("{}-r{at}", self.kit.uid)).when(mood.lit == Some(at), "data-lit", "").when(row.off, "data-off", "").when(take.is_some(), "data-take", "").add(line);
        if let Some((_, other)) = take.and_then(|take| take.clash.as_ref()) {
            let rival = &self.kit.rows[*other];
            let ask = part("div", "ot-kh-warn").set("role", "alert").key("clash").set("data-bad", "").add(icon("ot-kh-i", icons::triangle_exclamation_point())).add(text("ot-kh-say", self.kit.voice.with(Word::Used, &rival.text)));
            let no = tool("ot-kh-mini", Deed::Cancel).set("id", format!("{}-no", self.kit.uid)).say(self.say(Word::Cancel));
            let yes = (!rival.fixed).then(|| tool("ot-kh-mini ot-kh-sure", Deed::Replace).say(self.say(Word::Replace)));
            item = item.add(ask.add(part("span", "ot-kh-pair").add(no).all(yes)));
        } else if mood.warn == Some(at) && mood.edit {
            item = item.add(part("div", "ot-kh-warn").key("browser").set("role", "status").add(icon("ot-kh-i", icons::triangle_exclamation_point())).add(text("ot-kh-say", self.say(Word::Browser))));
        } else if let Some(other) = double {
            item = item.add(part("div", "ot-kh-warn").key("double").add(icon("ot-kh-i", icons::triangle_exclamation_point())).add(text("ot-kh-say", self.kit.voice.with(Word::Used, &self.kit.rows[other].text))));
        }
        item
    }

    fn marked<N>(&self, words: &str) -> Part<N> {
        let mut line = part("span", "");
        for (hit, piece) in pieces(words, &self.mood.query) {
            line = line.add(if hit { Kid::Part(part("mark", "ot-kh-mark").say(piece)) } else { Kid::Text(piece) });
        }
        line
    }

    fn uses<N>(&self, row: &KbdRow) -> Option<Part<N>> {
        let used = self.kept.used.iter().find(|(id, ..)| *id == row.id).map(|(_, keys, clicks)| keys.saturating_add(*clicks)).filter(|count| *count > 0 && self.kit.p.has("counts"));
        let known = self.kept.known.contains(&row.id) && self.kit.p.has("practice");
        used.map(|count| text("ot-kh-used", format!("{count}×"))).or_else(|| known.then(|| part("span", "ot-kh-known").set("role", "img").set("aria-label", self.say(Word::Right)).add(Kid::from(Visual::from(icons::check())))))
    }

    fn picker<N>(&self, at: usize, row: &KbdRow, keys: &str) -> Part<N> {
        let name = format!("{}: {}, {}", self.say(Word::Change), row.text, self.spoken(keys));
        let inner = if keys.trim().is_empty() { text("ot-kh-unset", self.say(Word::Unset)) } else { self.caps(keys, false) };
        let pick = part("button", "ot-kh-pick").set("type", "button").set("id", format!("{}-k{at}", self.kit.uid)).set("aria-label", name).on("click", act(Deed::Record(at))).add(inner).add(icon("ot-kh-i ot-kh-pen", icons::pencil()));
        let back = self.kept.is_own(row).then(|| {
            let name = self.say(Word::Reset);
            tool("ot-kh-icon ot-kh-small", Deed::Reset(at)).set("aria-label", format!("{name}: {}", row.text)).set("title", name).add(icon("ot-kh-i", icons::rotate_ccw()))
        });
        part("span", "ot-kh-edit").all(back).add(pick)
    }

    fn recorder<N>(&self, take: &Take) -> Part<N> {
        let mut chords: Vec<KeyChord> = take.got.clone();
        if !take.held.is_empty() {
            chords.push(take.held.clone());
        }
        let inner = if chords.is_empty() {
            text("ot-kh-ask", self.say(Word::Press))
        } else {
            let mut set = part("span", "ot-kh-set").set("aria-hidden", "true");
            for (at, chord) in chords.iter().enumerate() {
                if at > 0 {
                    set = set.add(text("ot-kh-mid", self.say(Word::Then)));
                }
                set = set.add(self.chord(chord));
            }
            set
        };
        part("span", "ot-kh-take").key("take").when(take.clash.is_some(), "data-bad", "").add(part("span", "ot-kh-dot").set("aria-hidden", "true")).add(inner)
    }

    fn group<N>(&self, group: Group) -> Part<N> {
        let many = self.kit.names().len() > 1 || !group.name.is_empty();
        let name = (many && !group.name.is_empty()).then(|| {
            let here = group.here.then(|| text("ot-kh-here", self.say(Word::Here)));
            part(if self.kit.shape.hangs() { "h3" } else { "h4" }, "ot-kh-group-name").add(text("", group.name.clone())).all(here)
        });
        let long = group.rows.len() > if many { 9 } else { 4 };
        part("section", "ot-kh-group").key(format!("group {}", group.at)).set("data-t", group.at.min(24).to_string()).when(long, "data-long", "").when(group.here, "data-here", "").all(name).add(part("ul", "ot-kh-list").set("role", "list").all(group.rows.into_iter().map(|at| self.row(at))))
    }

    fn board<N>(&self) -> Option<Part<N>> {
        let name = self.kit.p.board_name()?;
        let mut layers: Vec<String> = Vec::new();
        let mut lit: Vec<String> = Vec::new();
        let mut notes: Vec<(String, String)> = Vec::new();
        for row in self.kit.rows.iter().filter(|row| !row.off) {
            for chord in KeyCombo::read(self.kept.keys(row)).ways.concat() {
                let held: Vec<&str> = chord.iter().filter(|key| is_modifier(key)).map(String::as_str).collect();
                let layer = held.join("+");
                if !layer.is_empty() && !layers.contains(&layer) {
                    layers.push(layer.clone());
                }
                if self.mood.layer.is_empty() || self.mood.layer == layer {
                    if !self.mood.layer.is_empty() {
                        notes.extend(chord.iter().find(|key| !is_modifier(key)).map(|key| (key.clone(), row.text.clone())));
                    }
                    lit.extend(chord);
                }
            }
        }
        lit.sort_unstable();
        lit.dedup();
        let keys: Keys<()> = Keys { board: Some(name.to_string()), layout: self.kit.p.layout.clone(), lit: Some(Strs(lit)), notes: (!notes.is_empty()).then_some(KeyPairs(notes)), label: Some(self.say(Word::Title)), ..Keys::default() };
        let (kit, _) = keycap::kit(keys, Vec::new(), "");
        let mood = keycap::Mood { down: self.mood.down.clone(), system: self.kit.system(self.mood), ..keycap::Mood::default() };
        let plate: Part<N> = kit.draw(&mood, "", Vec::new(), false);
        let choice = (self.kit.rich && layers.len() > 1 && !self.mood.peek).then(|| {
            let all = tool("ot-kh-layer", Deed::Layer(self.mood.layer.clone())).set("aria-pressed", if self.mood.layer.is_empty() { "true" } else { "false" }).say(self.say(Word::All));
            let more = layers.iter().take(6).map(|layer| {
                let combo = KeyCombo::read(layer);
                tool("ot-kh-layer", Deed::Layer(layer.clone())).set("aria-pressed", if self.mood.layer == *layer { "true" } else { "false" }).set("aria-label", combo.spoken(self.kit.system(self.mood))).add(self.caps(layer, false))
            });
            part("div", "ot-kh-layers").set("role", "group").set("aria-label", self.say(Word::Groups)).add(all).all(more)
        });
        Some(part("div", "ot-kh-board").all(choice).add(plate))
    }

    fn quiz<N>(&self, quiz: &Quiz) -> Part<N> {
        let total = quiz.list.len();
        let voice = &self.kit.voice;
        let marks = part("div", "ot-kh-steps").set("aria-hidden", "true").all((0..total).map(|at| {
            let state = if at < quiz.at { if quiz.weak.contains(&quiz.list[at]) { "weak" } else { "done" } } else if at == quiz.at { "now" } else { "" };
            part("i", "").when(!state.is_empty(), "data-as", state)
        }));
        let Some(at) = quiz.list.get(quiz.at).copied() else {
            let arc = quiz.right * 214 / total.max(1);
            let turn = if arc > 0 { format!("<circle class=\"ot-kh-arc\" cx=\"40\" cy=\"40\" r=\"34\" stroke-dasharray=\"{arc} 214\"/>") } else { String::new() };
            let ring = format!("<svg viewBox=\"0 0 80 80\" aria-hidden=\"true\"><circle cx=\"40\" cy=\"40\" r=\"34\"/>{turn}</svg>");
            let score = part("div", "ot-kh-score").set("aria-hidden", "true").add(Kid::Draw(ring)).add(text("ot-kh-num", quiz.right.to_string()).add(text("", format!("/{total}"))));
            let weak = (!quiz.weak.is_empty()).then(|| part("ul", "ot-kh-list ot-kh-weak").set("role", "list").all(quiz.weak.iter().map(|at| self.row(*at))));
            let again = tool("ot-kh-soft", Deed::Practice).add(icon("ot-kh-i", icons::rotate_ccw())).say(self.say(Word::Again));
            return part("div", "ot-kh-quiz").key("score").add(score).add(part("p", "ot-kh-quiz-title").set("role", "status").say(voice.count(Word::Score, quiz.right, total))).all(weak).add(again);
        };
        let row = &self.kit.rows[at];
        let keys = self.kept.keys(row);
        let clear = quiz.shown || quiz.flash == Some(true);
        let way = KeyCombo::read(keys).ways.into_iter().next().unwrap_or_default();
        let done = if quiz.flash == Some(true) { way.len() } else { self.kit.done(self.mood, &way) };
        let mut set = part("span", "ot-kh-set ot-kh-big").set("aria-hidden", "true");
        for (step, chord) in way.iter().enumerate() {
            if step > 0 {
                set = set.add(text("ot-kh-mid", self.say(Word::Then)));
            }
            let seen = clear || step < done;
            set = set.add(part("span", "ot-kh-chord").when(step < done, "data-done", "").all(chord.iter().map(|key| if seen { self.cap(key) } else { part("kbd", "ot-kh-cap ot-kh-blank") })));
        }
        let verdict = match quiz.flash {
            Some(true) => part("span", "ot-kh-verdict").set("data-as", "good").key("good").add(icon("ot-kh-i", icons::check())).say(self.say(Word::Right)),
            Some(false) => part("span", "ot-kh-verdict").set("data-as", "bad").key("bad").add(icon("ot-kh-i", icons::x())).say(voice.with(Word::Wrong, &self.spoken(&quiz.pressed))),
            None => part("span", "ot-kh-verdict").key("wait").say(format!("{} / {total}", quiz.at + 1)),
        };
        part("div", "ot-kh-quiz")
            .key("ask")
            .put("data-flash", quiz.flash.map(|good| if good { "good" } else { "bad" }.to_string()))
            .add(marks)
            .add(part("p", "ot-kh-eyebrow").say(self.say(Word::Other)))
            .add(part("p", "ot-kh-quiz-title").key(row.id.clone()).say(row.text.clone()))
            .add(set)
            .all(clear.then(|| text("sr-only", self.spoken(keys))))
            .add(verdict)
            .add(part("div", "ot-kh-acts").add(tool("ot-kh-soft", Deed::Show).add(icon("ot-kh-i", icons::eye())).say(self.say(Word::Show))).add(tool("ot-kh-plain", Deed::Skip).say(self.say(Word::Skip))))
    }

    fn body<N>(&self) -> Part<N> {
        let mood = self.mood;
        let kit = self.kit;
        let mut body = part("div", "ot-kh-body");
        if kit.shape.hangs() {
            body = body.set("id", format!("{}-box", kit.uid)).set("tabindex", "0").set("role", "group").set("aria-labelledby", format!("{}-title", kit.uid)).when(!kit.rich, "autofocus", "");
        }
        if let Some(quiz) = &mood.quiz {
            return body.add(self.quiz(quiz));
        }
        if let Some(typed) = &mood.text {
            let area = part("textarea", "ot-kh-area")
                .set("id", format!("{}-text", kit.uid))
                .set("form", "")
                .set("rows", "7")
                .set("spellcheck", "false")
                .set("aria-label", self.say(Word::Import))
                .set("placeholder", kit.rows.iter().take(3).map(|row| format!("{} = {}", row.id, KeyCombo::read(&row.keys).text())).collect::<Vec<_>>().join("\n"))
                .on("input", act(Deed::Typed))
                .say(typed.clone());
            let acts = part("div", "ot-kh-acts").add(tool("ot-kh-plain", Deed::Import).say(self.say(Word::Cancel))).add(tool("ot-kh-soft ot-kh-main", Deed::Apply).say(self.say(Word::Apply)));
            body = body.add(part("div", "ot-kh-import").key("import").add(area).add(acts));
        }
        if let Some((at, clicks)) = kit.slow(self.kept).filter(|_| kit.p.has("counts") && !mood.edit && !mood.peek) {
            let row = &kit.rows[at];
            let words = kit.voice.count(Word::Clicked, clicks as usize, 0).replace("{x}", &row.text);
            body = body.add(part("p", "ot-kh-tip").key("tip").add(icon("ot-kh-i", icons::zap())).add(text("", words)).add(self.caps(self.kept.keys(row), false)).add(text("sr-only", self.spoken(self.kept.keys(row)))));
        }
        body = body.all(self.board());
        let groups = kit.groups(mood, self.kept);
        if groups.is_empty() {
            let query = if mood.listen { self.spoken(&mood.heard) } else { mood.query.trim().to_string() };
            let words = if kit.rows.is_empty() { kit.p.empty.clone().unwrap_or_else(|| self.say(Word::Unset)) } else { kit.voice.with(Word::Nothing, &query) };
            return body.add(part("div", "ot-kh-none").key("none").set("role", "status").add(icon("ot-kh-badge", icons::search())).add(text("", words)));
        }
        let few = groups.len() == 1 && groups[0].rows.len() < 5;
        body.add(part("div", "ot-kh-groups").key("groups").when(few, "data-few", "").put("data-cols", kit.p.columns.map(|columns| (columns.get().clamp(1.0, 4.0) as u32).to_string())).all(groups.into_iter().map(|group| self.group(group))))
    }

    fn foot<N>(&self, kids: Vec<N>) -> Option<Part<N>> {
        let mood = self.mood;
        let kit = self.kit;
        let editing = mood.edit && mood.quiz.is_none();
        let note = mood.note.as_ref().map(|(good, words)| {
            part("span", "ot-kh-note").key(format!("note {}", mood.noted)).set("data-as", if *good { "good" } else { "bad" }).add(icon("ot-kh-i", if *good { icons::check() } else { icons::triangle_exclamation_point() })).add(text("", words.clone())).all(mood.undo.is_some().then(|| tool("ot-kh-mini", Deed::Undo).say(self.say(Word::Undo))))
        });
        if !editing && note.is_none() && kids.is_empty() {
            return None;
        }
        let mut foot = part("div", "ot-kh-foot").add(part("span", "ot-kh-lead").all(note).all(kids.into_iter().map(Kid::Own)));
        if editing {
            if let Some(maps) = &kit.p.maps {
                let chips = maps.0.iter().enumerate().map(|(at, map)| tool("ot-kh-mini", Deed::Map(at + 1)).say(map.name.clone()));
                foot = foot.add(part("span", "ot-kh-maps").all(chips));
            }
            if kit.p.has("share") {
                foot = foot.add(tool("ot-kh-mini", Deed::Copy).add(icon("ot-kh-i", icons::copy())).say(self.say(Word::Copy))).add(tool("ot-kh-mini", Deed::Import).add(icon("ot-kh-i", icons::clipboard_paste())).say(self.say(Word::Import)));
            }
            foot = foot.add(tool("ot-kh-mini", Deed::ResetAll).when(self.kept.own.is_empty(), "disabled", "").add(icon("ot-kh-i", icons::rotate_ccw())).say(self.say(Word::ResetAll)));
        }
        Some(foot)
    }

    fn inside<N>(&self, kids: Vec<N>) -> Vec<Part<N>> {
        std::iter::once(self.head()).chain(self.find()).chain(self.tabs()).chain([self.body()]).chain(self.foot(kids)).collect()
    }

    fn hint<N>(&self, at: usize) -> Part<N> {
        let row = &self.kit.rows[at];
        let keys = self.kept.keys(row);
        let inner = [text("sr-only", self.spoken(keys)), self.caps(keys, true), text("", row.text.clone())];
        let scoped = !row.scope.is_empty() && !self.named(row);
        let item = part("li", "ot-kh-bit").key(row.id.clone()).when(scoped, "data-scope", &row.scope).when(self.mood.lit == Some(at), "data-lit", "").when(row.off, "data-off", "");
        if self.kit.runs(row) {
            item.add(part("button", "ot-kh-bit-go").set("type", "button").on("click", act(Deed::Choose(at))).all(inner))
        } else {
            item.all(inner)
        }
    }

    fn named(&self, row: &KbdRow) -> bool {
        self.kit.active(&Mood::default(), row)
    }

    fn bar<N>(&self, trigger: Option<N>, kids: Vec<N>) -> Part<N> {
        let most = self.kit.p.columns.map_or(8, |most| most.get().clamp(1.0, 40.0) as usize);
        let mut order: Vec<usize> = (0..self.kit.rows.len()).collect();
        order.sort_by_key(|at| self.kit.rows[*at].scope.is_empty());
        let (mut own, mut rest) = (Vec::new(), 0);
        for at in order {
            let row = &self.kit.rows[at];
            rest += usize::from(row.scope.is_empty());
            if !row.scope.is_empty() || rest <= most {
                own.push(at);
            }
        }
        part("div", "ot-kh-strip")
            .set("role", "group")
            .set("aria-label", self.kit.p.title.clone().unwrap_or_else(|| self.say(Word::Title)))
            .add(part("ul", "ot-kh-bits").set("role", "list").all(own.into_iter().map(|at| self.hint(at))))
            .all(kids.into_iter().map(Kid::Own))
            .all(trigger.map(Kid::Own))
    }

    fn guide<N>(&self) -> Option<Part<N>> {
        let kit = self.kit;
        if !kit.p.has("guide") || self.mood.trail.is_empty() || self.mood.quiz.is_some() || self.open {
            return None;
        }
        let next = kit.next_keys(self.mood, self.kept);
        let first = kit.next_keys(self.mood, self.kept).first().map(|(at, _)| KeyCombo::read(self.kept.keys(&kit.rows[*at])).ways[0][..self.mood.trail.len()].to_vec())?;
        let held = KeyCombo { ways: vec![first] }.text();
        let list = next.iter().take(12).map(|(at, way)| {
            let keys = KeyCombo { ways: vec![way.clone()] }.text();
            part("li", "").add(self.caps(&keys, false)).add(text("sr-only", self.spoken(&keys))).add(text("", kit.rows[*at].text.clone()))
        });
        Some(part("div", "ot-kh-guide").key("guide").set("role", "status").add(part("span", "ot-kh-guide-head").add(self.caps(&held, false)).add(text("sr-only", self.spoken(&held))).add(text("ot-kh-mid", self.say(Word::Then)))).add(part("ul", "").set("role", "list").all(list)).add(part("i", "ot-kh-time").key(format!("time {}", self.mood.fired)).set("aria-hidden", "true")))
    }

    fn bubbles<N>(&self) -> Option<Part<N>> {
        let shown = self.kit.p.has("hints") && self.mood.peek;
        shown.then(|| {
            part("div", "ot-kh-bubbles").set("aria-hidden", "true").all(self.kit.rows.iter().filter(|row| !row.at.is_empty() && !row.off).map(|row| part("span", "ot-kh-bubble").key(row.at.clone()).set("data-at", row.at.clone()).add(self.caps(self.kept.keys(row), false))))
        })
    }

    fn eyes<N>(&self) -> Vec<Part<N>> {
        if !self.mood.awake {
            return Vec::new();
        }
        let eye = |name: String, deed: Deed| part("i", "ot-kh-eye").key(name.clone()).set("data-eye", name).set("aria-hidden", "true").on("animationstart", act(deed));
        let mut all: Vec<Part<N>> = Vec::new();
        for on in [true, false] {
            let end = if on { "1" } else { "0" };
            all.push(eye(format!("type{end}"), Deed::Typing(on)));
            all.push(eye(format!("code{end}"), Deed::Secret(on)));
            all.push(eye(format!("veil{end}"), Deed::Veiled(on)));
            all.push(eye(format!("busy{end}"), Deed::Busy(on)));
            all.push(eye(format!("push{end}"), Deed::Control(on)));
            all.extend(self.scopes().into_iter().map(|name| eye(format!("in-{name}{end}"), Deed::Near(name.to_string(), on))));
        }
        for (stamp, _) in &self.mood.asks {
            all.push(eye(String::from("free"), Deed::Clear(*stamp)).key(format!("free {stamp}")));
            all.push(eye(String::from("shut"), Deed::Forget(*stamp)).key(format!("shut {stamp}")));
        }
        all
    }

    fn scopes(&self) -> Vec<&str> {
        let mut all: Vec<&str> = self.kit.rows.iter().map(|row| row.scope.as_str()).filter(|scope| !scope.is_empty()).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    fn css(&self) -> String {
        let kit = self.kit;
        let mut css = super::super::cheat_css::sheet(kit);
        let scopes = self.scopes();
        if kit.shape == Shape::Bar {
            for name in &scopes {
                css.push_str(&format!(".ot-kh-bit[data-scope=\"{name}\"]{{display:none}}html:has(#{name}:focus-within) .ot-kh-bit[data-scope=\"{name}\"]{{display:flex}}\n"));
            }
        }
        if kit.rich {
            for name in &scopes {
                css.push_str(&format!("html:not(:has(#{name}:focus-within)) .ot-kh-eye[data-eye=\"in-{name}1\"],html:has(#{name}:focus-within) .ot-kh-eye[data-eye=\"in-{name}0\"]{{animation:none!important}}\n"));
            }
        }
        if kit.p.has("hints") {
            for name in kit.rows.iter().map(|row| row.at.as_str()).filter(|name| !name.is_empty()) {
                css.push_str(&format!("html:has(.ot-kh-bubbles) #{name}{{anchor-name:--ot-kh-at-{name}}}.ot-kh-bubble[data-at=\"{name}\"]{{position-anchor:--ot-kh-at-{name}}}\n"));
            }
        }
        if let Some(color) = kit.p.look.color {
            let name = hue(color);
            css.push_str(&format!(".ot-kh[data-hue=\"{name}\"]{{--kh-h:{}}}\n", if name == "ink" { "var(--kh-m)" } else { hex(name) }));
        }
        if kit.rich && !self.mood.trail.is_empty() {
            css.push_str(&format!(".ot-kh[data-wait=\"{0}\"]{{--kh-wait:{0}ms}}\n", kit.wait()));
        }
        css
    }

    fn root<N>(&self) -> Part<N> {
        let kit = self.kit;
        let p = &kit.p;
        let system = match kit.system(self.mood) {
            KeySystem::Apple => Some("a"),
            KeySystem::Other => Some("b"),
            KeySystem::Unknown => None,
        };
        let skin = SKINS.into_iter().find(|name| p.has(name));
        let mut root = part("div", cx(&["ot-kh", VARS]))
            .set("data-shape", kit.shape.name())
            .set("data-size", if p.look.sized { p.look.size.name() } else if kit.shape == Shape::Dialog { "lg" } else { "md" })
            .put("data-os", system.map(String::from))
            .put("data-skin", skin.map(String::from))
            .put("data-hue", p.look.color.map(|color| hue(color).to_string()))
            .put("lang", (kit.voice.code() != "en").then(|| kit.voice.code().to_string()))
            .when(kit.voice.code() == "ar", "dir", "rtl")
            .when(kit.rich && p.searches(), "data-find", "")
            .when(!self.mood.trail.is_empty(), "data-wait", &kit.wait().to_string());
        for word in ["dense", "divided", "bare", "blur", "center", "top", "left", "float"] {
            root = root.when(p.has(word), match word {
                "dense" => "data-dense",
                "divided" => "data-divided",
                "bare" => "data-bare",
                "blur" => "data-blur",
                "center" => "data-center",
                "top" => "data-top",
                "left" => "data-left",
                _ => "data-float",
            }, "");
        }
        root
    }
}

fn sentinel<N>(deed: Deed) -> Part<N> {
    part("span", "sr-only").set("tabindex", "0").on("focus", act(deed))
}

pub fn draw<N>(kit: &Kit, mood: &Mood, kept: &Kept, open: bool, seats: Seats<N>) -> Part<N> {
    let page = Page { kit, mood, kept, open };
    let mut root = page.root();
    let boxed = |class: &str| crate::tw(&kit.p.look.finish(&cx(&["ot-kh-box", class])), kit.p.panel_class.as_deref());
    let peek = mood.peek && kit.p.has("hold");
    match kit.shape {
        Shape::Inline => {
            let mut sheet = part("div", boxed("")).put("id", kit.p.look.id.clone()).set("role", "group").set("aria-labelledby", format!("{}-title", kit.uid)).all(page.inside(seats.kids));
            sheet.main = true;
            root = root.all(seats.trigger.map(Kid::Own)).add(sheet);
        }
        Shape::Bar => {
            let mut strip = page.bar(seats.trigger, seats.kids);
            strip.attrs.retain(|(name, _)| *name != "class");
            strip = strip.set("class", crate::tw(&kit.p.look.finish("ot-kh-strip"), kit.p.panel_class.as_deref())).put("id", kit.p.look.id.clone());
            strip.main = true;
            root = root.add(strip);
        }
        _ => {
            let shown = open || peek;
            let spot = seats.trigger.map(|trigger| if kit.shape == Shape::Popover { Kid::Part(part("span", "ot-kh-spot").add(Kid::Own(trigger))) } else { Kid::Own(trigger) });
            let mut sheet = part("div", boxed(""))
                .set("role", "dialog")
                .when(!peek || open, "aria-modal", "true")
                .set("aria-labelledby", format!("{}-title", kit.uid))
                .put("aria-describedby", kit.p.text.as_ref().map(|_| format!("{}-about", kit.uid)))
                .when(peek && !open, "data-peek", "");
            if shown || mood.once || !kit.rich {
                sheet = sheet.all(page.inside(seats.kids));
            } else {
                sheet = sheet.add(part("span", "sr-only").set("id", format!("{}-title", kit.uid)).say(page.say(Word::Title))).all(kit.p.text.as_ref().map(|text| part("span", "sr-only").set("id", format!("{}-about", kit.uid)).say(text.clone())));
            }
            sheet.main = true;
            let mut veil = part("div", "ot-kh-veil").set("id", page.id());
            if kit.rich {
                veil = veil.when(shown, "data-open", "").when(peek && !open, "data-peek", "").when(!open, "inert", "").add(part("div", "ot-kh-shade").set("aria-hidden", "true").on("click", act(Deed::Close("outside"))));
                veil = veil.add(sentinel(Deed::Last)).add(sheet).add(part("span", "sr-only").set("id", format!("{}-end", kit.uid)).set("tabindex", "-1")).add(sentinel(Deed::First));
            } else {
                let shade = part("button", "ot-kh-shade").set("type", "button").set("tabindex", "-1").set("aria-hidden", "true").set("popovertarget", page.id()).set("popovertargetaction", "hide");
                veil = veil.set("popover", "auto").add(shade).add(sheet);
            }
            root = root.all(spot).add(veil);
        }
    }
    if kit.rich {
        root = root.all(page.guide()).all(page.bubbles()).all(kit.hold_key().map(|_| part("span", "ot-kh-catch").set("id", format!("{}-hold", kit.uid)).set("tabindex", "-1").set("aria-hidden", "true").on("keyup", act(Deed::Up)).on("focusout", act(Deed::Gone)))).all(page.eyes()).add(text("sr-only", mood.said.clone()).set("role", "status"));
    }
    root.add(part("style", "").add(Kid::Text(page.css())))
}
