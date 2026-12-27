use super::live::{matched, same, Deed, Form, Gate, Kit, Mood, Phase};
use super::words::{Level, Word};
use super::{Ready, SKINS};
use crate::kit::many_css::hue;
use crate::kit::overlay::button_look;
use crate::kit::tick::sure_css as css;
use crate::kit::tick::{part, Act, Kid, Part};
use crate::kit::{cx, initials};
use crate::{icons, Color, Look, Strs, Variant, Visual};

const TICK: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path class=\"ot-cf-draw\" d=\"M5 12.6l4.6 4.6L19.2 7.4\"/></svg>";
const RING: &str = "<svg class=\"ot-cf-ring\" viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.6\" stroke-linecap=\"round\" aria-hidden=\"true\"><circle cx=\"10\" cy=\"10\" r=\"7.6\" opacity=\".25\"/><circle class=\"ot-cf-arc\" cx=\"10\" cy=\"10\" r=\"7.6\" transform=\"rotate(-90 10 10)\"/></svg>";
const SPIN: &str = "<svg class=\"ot-cf-spin\" viewBox=\"0 0 20 20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.6\" stroke-linecap=\"round\" aria-hidden=\"true\"><circle cx=\"10\" cy=\"10\" r=\"7.6\" opacity=\".25\"/><path d=\"M10 2.4a7.6 7.6 0 0 1 7.6 7.6\"/></svg>";
const LETTERS: usize = 48;
const FACES: usize = 5;

fn act(deed: Deed) -> Act {
    Act::Sure(deed)
}

fn draw<N>(svg: impl ToString) -> Kid<N> {
    Kid::Draw(svg.to_string())
}

fn mark<N>(class: &str, svg: impl ToString) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(draw(svg))
}

fn size_of(file: &str) -> (&str, Option<&str>) {
    file.split_once('|').map_or((file, None), |(name, size)| (name.trim(), Some(size.trim())))
}

fn ending(name: &str) -> String {
    let end = name.rsplit_once('.').map(|(_, end)| end).unwrap_or_default();
    if (1..=4).contains(&end.chars().count()) && end.chars().all(char::is_alphanumeric) {
        end.to_lowercase()
    } else {
        String::new()
    }
}

struct Way<'a> {
    kit: &'a Kit,
    mood: &'a Mood,
    rich: bool,
    modal: bool,
}

impl Way<'_> {
    fn id(&self, name: &str) -> String {
        format!("{}-{name}", self.kit.id)
    }

    fn shuts<N>(&self, made: Part<N>, why: &'static str) -> Part<N> {
        if self.rich {
            made.on("click", act(Deed::No(why)))
        } else if self.kit.form == Form::Card {
            made
        } else {
            let made = if self.modal { made.set("command", "close").set("commandfor", self.kit.id.clone()) } else { made };
            made.set("popovertarget", self.kit.id.clone()).set("popovertargetaction", "hide")
        }
    }

    fn say(&self, word: Word) -> String {
        self.kit.voice.say(word)
    }

    fn asking(&self) -> bool {
        matches!(self.mood.phase, Phase::Ask | Phase::Failed)
    }
}

impl<N> Ready<N> {
    fn plain_look(&self) -> Look {
        Look { size: self.look.size, sized: self.look.sized, radius: self.look.radius, words: vec!["wrap", "tall"], ..Look::default() }
    }

    fn yes_class(&self) -> String {
        if self.look.has("system") {
            return crate::tw("ot-cf-plain ot-cf-yes", self.yes_class.as_deref());
        }
        let look = Look { variant: self.look.variant.or(self.save.as_ref().map(|_| Variant::Soft)), ..self.plain_look() };
        let theirs = self.yes_class.as_deref().unwrap_or_default();
        button_look(&look, Some(self.look.color_or(Color::Danger)), Variant::Solid, Some(&cx(&["ot-cf-yes", theirs])))
    }

    fn no_class(&self) -> String {
        if self.look.has("system") {
            return crate::tw("ot-cf-plain ot-cf-no", self.no_class.as_deref());
        }
        let theirs = self.no_class.as_deref().unwrap_or_default();
        let shade = match self.night() {
            Some(true) => css::NIGHT_NO,
            Some(false) => css::DAY_NO,
            None => "",
        };
        button_look(&self.plain_look(), Some(Color::Default), Variant::Outline, Some(&crate::tw(&cx(&["ot-cf-no", shade]), Some(theirs))))
    }

    fn save_class(&self) -> String {
        if self.look.has("system") {
            return "ot-cf-plain ot-cf-save".into();
        }
        button_look(&self.plain_look(), Some(Color::Primary), Variant::Solid, Some("ot-cf-save"))
    }

    fn night(&self) -> Option<bool> {
        if self.look.has("neon") || self.look.has("terminal") {
            Some(true)
        } else {
            self.look.has("paper").then_some(false)
        }
    }

    fn wrap(&self, way: &Way, tag: &'static str, base: &str) -> Part<N> {
        let skins: Vec<&str> = SKINS.into_iter().filter(|skin| self.look.has(skin)).collect();
        let shade = match self.night() {
            Some(true) => css::NIGHT,
            Some(false) => css::DAY,
            None => css::SHADE,
        };
        let class = cx(&["ot-cf", base, shade, &if way.rich { format!("ot-cf-{}", self.uid) } else { String::new() }]);
        let form = match way.kit.form {
            Form::Pop => "pop",
            Form::Bound => "bound",
            Form::Near => "near",
            Form::Inline => "inline",
            Form::Card => "card",
            Form::Undo => "undo",
        };
        part(tag, self.look.finish(&class))
            .set("data-hue", hue(self.look.color_or(Color::Danger)))
            .set("data-level", way.kit.level.name())
            .set("data-size", self.look.pick(["xs", "sm", "md", "lg", "xl"]))
            .set("data-form", form)
            .put("lang", self.lang.clone())
            .when(way.kit.voice.code() == "ar", "dir", "rtl")
            .put("data-round", self.look.radius.map(|radius| radius.pick(["0", "sm", "md", "lg", "xl", "full"]).to_string()))
            .put("data-skin", (!skins.is_empty()).then(|| skins.join(" ")))
            .when(self.look.has("blur"), "data-blur", "true")
            .when(self.look.has("center"), "data-center", "true")
            .when(self.look.has("top"), "data-top", "true")
            .when(self.look.has("end"), "data-end", "true")
            .when(self.look.has("system"), "data-system", "true")
            .when(self.look.has("still"), "data-still", "true")
            .when(way.mood.phase == Phase::Busy, "data-phase", "busy")
            .when(way.mood.phase == Phase::Done, "data-phase", "done")
            .when(way.mood.phase == Phase::Failed, "data-phase", "failed")
            .when(way.mood.holding, "data-holding", "true")
            .when(way.rich && way.kit.gated() && way.kit.gate(way.mood).is_none(), "data-ready", "true")
    }

    fn style(&self, way: &Way, wants: &[&str]) -> Part<N> {
        let kit = way.kit;
        let mut own = css::paint(hue(self.look.color_or(Color::Danger)));
        if way.rich {
            let hold = kit.hold.map(|all| format!("--cf-hold:{all}ms;")).unwrap_or_default();
            let wait = if kit.wait > 0 { format!("--cf-wait:{}s;", kit.wait) } else { String::new() };
            let ends = kit.expires.or(kit.undo).map(|all| format!("--cf-ends:{all}s;")).unwrap_or_default();
            let at = if kit.slide { format!("--cf-at:{:.0};", way.mood.slide) } else { String::new() };
            own.push_str(&format!(".ot-cf.ot-cf-{}{{{hold}{wait}{ends}{at}}}", self.uid));
        }
        let mut wants: Vec<&str> = wants.to_vec();
        wants.push(self.look.pick(["size-xs", "size-sm", "size-md", "size-lg", "size-xl"]));
        wants.extend(self.look.radius.map(|radius| radius.pick(["round-0", "round-sm", "round-md", "round-lg", "round-xl", "round-full"])));
        wants.extend(["blur", "still"].into_iter().filter(|word| self.look.has(word)));
        wants.extend(SKINS.into_iter().filter(|skin| self.look.has(skin)));
        if self.look.has("system") {
            wants.push("system");
        }
        part("style", "").add(Kid::Text(css::sheet(&wants, &own)))
    }

    fn sign(&self, way: &Way) -> Option<Part<N>> {
        if self.look.has("system") && !self.own_icon {
            return None;
        }
        let class = crate::tw("ot-cf-sign", self.icon_class.as_deref());
        let sign = part("span", class).set("aria-hidden", "true").add(part("i", "ot-cf-halo"));
        if way.mood.phase == Phase::Done {
            return Some(sign.add(part("span", "ot-cf-now").key("done").add(draw(TICK))));
        }
        let icon = self.icon.clone()?;
        let sign = if way.mood.phase == Phase::Busy { sign.add(mark("ot-cf-orbit", SPIN)) } else { sign };
        Some(sign.add(part("span", "ot-cf-now").key("ask").add(Kid::from(icon))))
    }

    fn head(&self, way: &Way) -> Part<N> {
        let done = way.mood.phase == Phase::Done;
        let title = if done { Some(self.done.clone().filter(|text| !text.is_empty()).unwrap_or_else(|| way.say(Word::Done))) } else { self.title.clone() };
        let mut words = part("div", "ot-cf-words");
        if let Some(title) = title {
            let title_part = part("span", "ot-cf-swap").key(if done { "done" } else { "ask" }).say(title);
            words = words.add(part("h2", crate::tw("ot-cf-title", self.title_class.as_deref())).set("id", way.id("title")).add(title_part));
        }
        if let Some(text) = &self.text {
            let text = part("p", crate::tw("ot-cf-text", self.text_class.as_deref())).set("id", way.id("text")).say(text.clone());
            words = words.add(part("div", "ot-cf-fold").add(part("div", "ot-cf-flat").add(text)));
        }
        let mut head = part("header", crate::tw("ot-cf-head", self.header_class.as_deref()));
        if let Some(sign) = self.sign(way) {
            head = head.add(sign);
        }
        head = head.add(words);
        let shut = !self.look.has("no_close") && !self.look.has("system") && !matches!(way.kit.form, Form::Card) && way.asking();
        if shut {
            let x = part("button", "ot-cf-x").set("type", "button").set("aria-label", way.say(Word::Close)).add(draw(icons::x()));
            head = head.add(way.shuts(x, "closed"));
        }
        head
    }

    fn rows(&self, way: &Way, word: Word, class: &str, items: &Option<Strs>, icon: String) -> Option<Part<N>> {
        let items = items.as_ref().filter(|items| !items.is_empty())?;
        let list = part("ul", "ot-cf-rows").all(items.iter().map(|item| part("li", "").add(mark("ot-cf-dot", &icon)).add(part("span", "").say(item.clone()))));
        Some(part("section", cx(&["ot-cf-block", class])).add(part("h3", "ot-cf-label").say(way.say(word))).add(list))
    }

    fn people(&self, way: &Way) -> Option<Part<N>> {
        let people = self.people.as_ref().filter(|people| !people.is_empty())?;
        let all = people.len() + self.more.map_or(0, |more| more.get().max(0.0) as usize);
        let faces = people.iter().take(FACES).map(|name| {
            let tint = crate::kit::hash(name) % 6;
            part("i", "ot-cf-face").set("data-tint", tint.to_string()).say(initials(name))
        });
        let shown = people.len().min(2);
        let mut names = people.iter().take(shown).cloned().collect::<Vec<String>>().join(", ");
        if all > shown {
            names = format!("{names} {}", way.kit.voice.count(Word::More, (all - shown) as u32));
        }
        Some(part("div", "ot-cf-people").add(part("span", "ot-cf-faces").set("aria-hidden", "true").all(faces)).add(part("span", "ot-cf-names").say(names)))
    }

    fn files(&self, way: &Way) -> Option<Part<N>> {
        let files = self.files.as_ref().filter(|files| !files.is_empty())?;
        let rows = files.iter().take(6).map(|file| {
            let (name, size) = size_of(file);
            let end = ending(name);
            let icon = if end.is_empty() { mark("ot-cf-file", icons::file()) } else { part("span", "ot-cf-file").set("aria-hidden", "true").set("data-tint", (crate::kit::hash(&end) % 6).to_string()).say(end) };
            let row = part("li", "").add(icon).add(part("span", "ot-cf-name").say(name));
            match size {
                Some(size) => row.add(part("small", "").say(size)),
                None => row,
            }
        });
        let mut list = part("ul", "ot-cf-files").all(rows);
        let rest = files.len().saturating_sub(6) + if self.people.is_some() { 0 } else { self.more.map_or(0, |more| more.get().max(0.0) as usize) };
        if rest > 0 {
            list = list.add(part("li", "ot-cf-rest").say(way.kit.voice.count(Word::More, rest as u32)));
        }
        Some(list)
    }

    fn changes(&self, way: &Way) -> Option<Part<N>> {
        let changes = self.changes.as_ref().filter(|changes| !changes.0.is_empty())?;
        let rows = changes.0.iter().map(|(name, was, now)| {
            let was = part("del", "").add(part("span", "sr-only").say(format!("{}: ", way.say(Word::Before)))).say(was.clone());
            let now = part("ins", "").add(part("span", "sr-only").say(format!("{}: ", way.say(Word::After)))).say(now.clone());
            part("div", "").add(part("dt", "").say(name.clone())).add(part("dd", "").add(was).add(mark("ot-cf-to", icons::arrow_right())).add(now))
        });
        Some(part("dl", "ot-cf-changes").all(rows))
    }

    fn cost(&self, way: &Way) -> Option<Part<N>> {
        let cost = self.cost.clone()?;
        let mut label = part("span", "ot-cf-for").add(part("b", "").say(way.say(Word::Total)));
        if let Some(text) = &self.cost_text {
            label = label.add(part("small", "").say(text.clone()));
        }
        Some(part("p", "ot-cf-cost").add(label).add(part("strong", "").say(cost)))
    }

    fn risk(&self, way: &Way) -> Option<Part<N>> {
        let risk = self.risk?.get().clamp(0.0, 100.0);
        let (word, tone) = match risk {
            risk if risk < 34.0 => (Word::Low, "low"),
            risk if risk < 67.0 => (Word::Middle, "middle"),
            _ => (Word::High, "high"),
        };
        let lit = ((risk / 20.0).ceil() as usize).clamp(1, 5);
        let bars = (0..5).map(|at| part("i", "").when(at < lit, "data-on", "true"));
        let meter = part("span", "ot-cf-bars")
            .set("role", "meter")
            .set("aria-label", way.say(Word::Risk))
            .set("aria-valuemin", "0")
            .set("aria-valuemax", "100")
            .set("aria-valuenow", format!("{risk:.0}"))
            .set("aria-valuetext", way.say(word))
            .all(bars);
        Some(part("div", "ot-cf-risk").set("data-tone", tone).add(part("span", "").say(way.say(Word::Risk))).add(meter).add(part("b", "").set("aria-hidden", "true").say(way.say(word))))
    }

    fn ticks(&self, way: &Way) -> Option<Part<N>> {
        let ticks = self.ticks.as_ref().filter(|ticks| !ticks.is_empty())?;
        let rows = ticks.iter().enumerate().map(|(at, text)| {
            let on = way.mood.ticked.contains(&at);
            let input = part("input", "ot-cf-check")
                .set("id", way.id(&format!("tick-{at}")))
                .set("type", "checkbox")
                .set("form", "")
                .set("aria-required", "true")
                .when(on, "checked", "")
                .when(!way.asking(), "disabled", "")
                .on("change", act(Deed::Tick(at)));
            part("label", "ot-cf-tick").set("for", way.id(&format!("tick-{at}"))).add(part("span", "ot-cf-box").add(input).add(draw(TICK))).add(part("span", "").say(text.clone()))
        });
        Some(part("div", "ot-cf-ticks").key(format!("ticks {}", way.mood.turn)).all(rows))
    }

    fn phrase(&self, way: &Way) -> Option<Part<N>> {
        let kit = way.kit;
        let phrase = kit.phrase.as_ref()?;
        let typed = way.mood.typed.trim();
        let good = matched(phrase, typed, kit.loose);
        let long = typed.chars().count();
        let line = way.say(Word::Type);
        let (before, after) = line.split_once("{word}").unwrap_or((&line, ""));
        let letters: Vec<Part<N>> = if phrase.chars().count() > LETTERS {
            vec![part("i", "").say(phrase.clone())]
        } else {
            phrase
                .chars()
                .enumerate()
                .map(|(at, letter)| {
                    let wrong = at >= good && at < long && !typed.chars().nth(at).is_some_and(|other| same(letter, other, kit.loose));
                    part("i", "").when(at < good, "data-on", "true").when(wrong, "data-off", "true").say(letter.to_string())
                })
                .collect()
        };
        let word = part("span", "ot-cf-word").set("aria-hidden", "true").when(kit.paste, "data-free", "true").all(letters);
        let label = part("label", "ot-cf-ask").set("for", way.id("phrase")).say(before).add(word).add(part("span", "sr-only").say(phrase.clone())).say(after);
        let right = kit.right(way.mood);
        let wrong = long > good;
        let input = part("input", "ot-cf-field")
            .set("id", way.id("phrase"))
            .set("type", "text")
            .set("form", "")
            .set("autocomplete", "off")
            .set("autocapitalize", "off")
            .set("autocorrect", "off")
            .set("spellcheck", "false")
            .set("aria-describedby", way.id("why"))
            .when(kit.first == way.id("phrase"), "autofocus", "")
            .when(wrong, "aria-invalid", "true")
            .when(!way.asking(), "disabled", "")
            .key(format!("phrase {} {}", way.mood.turn, way.mood.refill))
            .on("input", act(Deed::Type))
            .on("paste", act(Deed::Paste))
            .on("drop", act(Deed::Paste))
            .on("keydown", act(Deed::Enter));
        let line = part("span", "ot-cf-line").when(right, "data-good", "true").when(wrong, "data-bad", "true").add(input).add(mark("ot-cf-ok", TICK));
        Some(part("div", "ot-cf-gate").add(label).add(line))
    }

    fn secret(&self, way: &Way) -> Option<Part<N>> {
        let kit = way.kit;
        if !kit.secret {
            return None;
        }
        let label = self.password.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| way.say(if kit.digits.is_some() { Word::Code } else { Word::Password }));
        let have = way.mood.secret.0.chars().count();
        let input = part("input", if kit.digits.is_some() { "ot-cf-digits" } else { "ot-cf-field" })
            .set("id", way.id("secret"))
            .set("type", if kit.digits.is_some() { "text" } else { "password" })
            .set("form", "")
            .set("autocomplete", if kit.digits.is_some() { "one-time-code" } else { "current-password" })
            .set("spellcheck", "false")
            .set("aria-describedby", way.id("why"))
            .put("inputmode", kit.digits.map(|_| "numeric".into()))
            .put("maxlength", kit.digits.map(|long| (long + 4).to_string()))
            .when(way.mood.odd, "aria-invalid", "true")
            .when(kit.first == way.id("secret"), "autofocus", "")
            .when(!way.asking(), "disabled", "")
            .key(format!("secret {} {}", way.mood.turn, way.mood.refill))
            .on("input", act(Deed::Secret))
            .on("keydown", act(Deed::Enter));
        let label = part("label", "ot-cf-ask").set("for", way.id("secret")).say(label);
        let line = match kit.digits {
            Some(long) => {
                let boxes = (0..long).map(|at| part("i", "").when(at < have, "data-on", "true").when(at == have, "data-at", "true"));
                part("span", "ot-cf-code").when(way.mood.odd, "data-bad", "true").add(part("span", "ot-cf-cells").set("aria-hidden", "true").all(boxes)).add(input)
            }
            None => part("span", "ot-cf-line").add(input).add(mark("ot-cf-key", icons::lock())),
        };
        Some(part("div", "ot-cf-gate").add(label).add(line))
    }

    fn second(&self, way: &Way) -> Option<Part<N>> {
        let kit = way.kit;
        let name = kit.approver.as_ref()?;
        let (state, word) = match (kit.approved, way.mood.requested) {
            (true, _) => ("good", Word::Approved),
            (_, true) => ("asked", Word::Asked),
            _ => ("needs", Word::Needs),
        };
        let face = part("i", "ot-cf-face").set("aria-hidden", "true").set("data-tint", (crate::kit::hash(name) % 6).to_string()).say(initials(name));
        let mut row = part("div", "ot-cf-second").set("data-state", state).add(face).add(part("span", "ot-cf-names").set("role", "status").say(kit.voice.person(word, name)));
        if kit.approved {
            row = row.add(mark("ot-cf-ok", TICK));
        } else if way.mood.requested {
            row = row.add(part("span", "ot-cf-dots").set("aria-hidden", "true").all((0..3).map(|_| part("i", ""))));
        } else if kit.onrequest.is_some() {
            let short = name.split_whitespace().next().unwrap_or(name);
            row = row.add(part("button", "ot-cf-small").set("type", "button").on("click", act(Deed::Request)).say(kit.voice.person(Word::Request, short)));
        }
        Some(row)
    }

    fn body(&mut self, way: &Way) -> Option<Part<N>> {
        let kids = std::mem::take(&mut self.kids);
        let blocks = [
            self.rows(way, Word::Effects, "ot-cf-effects", &self.effects, icons::arrow_right().to_string()),
            self.rows(way, Word::Lost, "ot-cf-lost", &self.lost, icons::minus().to_string()),
            self.rows(way, Word::Kept, "ot-cf-kept", &self.kept, icons::check().to_string()),
            self.files(way),
            self.people(way),
            self.changes(way),
            self.cost(way),
            self.risk(way),
            self.ticks(way),
            self.phrase(way),
            self.secret(way),
            self.second(way),
        ];
        let blocks: Vec<Part<N>> = blocks.into_iter().flatten().collect();
        if kids.is_empty() && blocks.is_empty() {
            return None;
        }
        Some(part("div", crate::tw("ot-cf-body", self.body_class.as_deref())).all(kids.into_iter().map(Kid::Own)).all(blocks))
    }

    fn slider(&self, way: &Way, label: String) -> Part<N> {
        let input = part("input", "ot-cf-range")
            .set("id", way.id("yes"))
            .set("type", "range")
            .set("form", "")
            .set("min", "0")
            .set("max", "100")
            .set("step", "1")
            .set("value", format!("{:.0}", way.mood.raw))
            .set("aria-label", label.clone())
            .set("aria-describedby", way.id("why"))
            .when(!way.asking(), "disabled", "")
            .on("pointerdown", act(Deed::Grab))
            .on("input", act(Deed::Slide))
            .on("change", act(Deed::Drop))
            .on("keydown", act(Deed::SlideKey));
        let input = Part { main: true, ..input };
        let icon = if way.mood.phase == Phase::Busy { SPIN.to_string() } else { icons::chevrons_right().to_string() };
        part("div", "ot-cf-slide")
            .when(way.mood.grab == super::live::Grab::On, "data-grab", "true")
            .when(way.kit.gate(way.mood).is_some(), "data-lock", "true")
            .add(part("span", "ot-cf-trail").set("aria-hidden", "true"))
            .add(part("span", "ot-cf-hint").set("aria-hidden", "true").say(if way.mood.phase == Phase::Busy { way.say(Word::Busy) } else { label }))
            .add(input)
            .add(mark("ot-cf-thumb", icon))
    }

    fn yes(&self, way: &Way) -> Part<N> {
        let (kit, mood) = (way.kit, way.mood);
        let label = match mood.phase {
            Phase::Busy => way.say(Word::Busy),
            Phase::Failed => way.say(Word::Retry),
            _ => self.yes.clone().unwrap_or_default(),
        };
        if kit.slide {
            return self.slider(way, label);
        }
        let gate = if way.rich { kit.gate(mood) } else { None };
        let mut yes = part("button", self.yes_class()).set("id", way.id("yes")).set("type", "button");
        yes.main = true;
        if !way.rich {
            return way.shuts(yes, "yes").add(part("span", "").say(label));
        }
        yes = yes
            .set("aria-describedby", way.id("why"))
            .when(gate.is_some() || mood.phase == Phase::Busy, "aria-disabled", "true")
            .when(kit.first == way.id("yes"), "autofocus", "")
            .on("click", act(Deed::Yes))
            .on("keydown", act(Deed::YesKey))
            .on("keyup", act(Deed::YesUp));
        if kit.hold.is_some() {
            yes = yes
                .set("data-hold", "true")
                .on("pointerdown", act(Deed::Press))
                .on("pointerup", act(Deed::Let))
                .on("pointerleave", act(Deed::Let))
                .on("pointercancel", act(Deed::Let))
                .on("contextmenu", act(Deed::Let))
                .on("blur", act(Deed::Let))
                .add(part("span", "ot-cf-fill").set("aria-hidden", "true"));
        }
        match (mood.phase, gate) {
            (Phase::Busy, _) => yes = yes.add(draw(SPIN)),
            (_, Some(Gate::Wait(left))) => yes = yes.add(part("span", "ot-cf-count").key(format!("wait {}", mood.turn)).set("aria-hidden", "true").add(draw(RING)).add(part("b", "").say(left.to_string()))),
            _ if kit.hold.is_some() => yes = yes.add(draw(RING)),
            _ => {}
        }
        yes.add(part("span", "").say(label))
    }

    fn foot(&mut self, way: &Way) -> Part<N> {
        let (kit, mood) = (way.kit, way.mood);
        let mut foot = part("footer", crate::tw("ot-cf-foot", self.footer_class.as_deref()));
        if way.rich {
            let hint = self.hint.filter(|_| mood.phase == Phase::Ask && mood.why.is_none()).map(|word| way.say(word));
            let calm = hint.is_some();
            let why = mood.why.clone().or(hint).unwrap_or_default();
            foot = foot.add(part("p", "ot-cf-why").when(calm, "data-calm", "true").set("id", way.id("why")).set("role", "status").when(mood.shakes % 2 == 1, "data-shake", "odd").when(mood.shakes > 0 && mood.shakes % 2 == 0, "data-shake", "even").say(why));
            if let Some(failed) = kit.failed.clone().filter(|_| mood.phase == Phase::Failed) {
                foot = foot.add(part("p", "ot-cf-fail").key(format!("failed {}", mood.shakes)).set("role", "alert").add(mark("", icons::triangle_exclamation_point())).add(part("span", "").say(failed)));
            }
        }
        if kit.remember.is_some() && way.asking() {
            let input = part("input", "ot-cf-check").set("type", "checkbox").set("id", way.id("again")).set("form", "").when(mood.again, "checked", "").on("change", act(Deed::Again));
            foot = foot.add(part("label", "ot-cf-again").key(format!("again {}", mood.turn)).set("for", way.id("again")).add(part("span", "ot-cf-box").add(input).add(draw(TICK))).add(part("span", "").say(way.say(Word::Again))));
        }
        if let Some(own) = self.footer.take() {
            foot = foot.add(Kid::Own(own));
        }
        if let Some(no) = self.no.clone().filter(|_| kit.form != Form::Card || self.own_no) {
            let button = part("button", self.no_class())
                .set("id", way.id("no"))
                .set("type", "button")
                .when(kit.first == way.id("no"), "autofocus", "")
                .when(mood.phase == Phase::Busy, "aria-disabled", "true")
                .add(part("span", "").say(no));
            let button = match kit.ends_in(mood).filter(|_| way.asking()) {
                Some(left) => button.add(part("span", "ot-cf-count").key(format!("ends {}", mood.turn)).set("aria-hidden", "true").add(draw(RING)).add(part("b", "").say(left.to_string()))).add(part("span", "sr-only").say(kit.voice.count(Word::Ends, kit.expires.unwrap_or_default()))),
                None => button,
            };
            foot = foot.add(way.shuts(button, "no"));
        }
        foot = foot.add(self.yes(way));
        if let Some(save) = self.save.clone() {
            let button = part("button", self.save_class()).set("id", way.id("save")).set("type", "button").when(mood.phase == Phase::Busy, "aria-disabled", "true").on("click", act(Deed::Save)).add(part("span", "").say(save));
            foot = foot.add(button);
        }
        foot
    }

    fn card(&mut self, way: &Way) -> Part<N> {
        let depth = if way.kit.form == Form::Card { css::CALM } else { css::DEPTH };
        let class = crate::tw(&cx(&["ot-cf-card border", depth]), self.panel_class.as_deref());
        let mut inner = part("div", "ot-cf-flat");
        if let Some(body) = self.body(way) {
            inner = inner.add(body);
        }
        let inner = inner.add(self.foot(way));
        let card = part("div", class)
            .set("id", way.id("card"))
            .set("tabindex", "-1")
            .when(way.mood.nudges % 2 == 1, "data-nudge", "odd")
            .when(way.mood.nudges > 0 && way.mood.nudges % 2 == 0, "data-nudge", "even");
        let card = if way.kit.level == Level::Critical { card.add(part("i", "ot-cf-tape").set("aria-hidden", "true")) } else { card };
        card.add(self.head(way)).add(part("div", "ot-cf-fold ot-cf-rest-of").when(way.mood.phase == Phase::Done, "inert", "").add(inner))
    }

    fn wants(&self, way: &Way) -> Vec<&'static str> {
        let kit = way.kit;
        let mut wants = Vec::new();
        for (on, name) in [
            (self.effects.is_some() || self.lost.is_some() || self.kept.is_some(), "rows"),
            (self.people.is_some() || kit.approver.is_some(), "people"),
            (self.files.is_some(), "files"),
            (self.changes.is_some() || self.cost.is_some() || self.risk.is_some(), "facts"),
            (kit.ticks > 0 || kit.remember.is_some(), "checks"),
            (kit.phrase.is_some() || kit.secret, "fields"),
            (kit.approver.is_some(), "second"),
            (kit.wait > 0 || kit.expires.is_some() || kit.hold.is_some() || kit.undo.is_some(), "clock"),
            (kit.hold.is_some(), "hold"),
            (kit.slide, "slide"),
            (way.rich, "rich"),
            (kit.level == Level::Critical, "critical"),
        ] {
            if on {
                wants.push(name);
            }
        }
        if !wants.is_empty() || !self.kids.is_empty() {
            wants.push("body");
        }
        wants.push(match kit.form {
            Form::Pop => "pop",
            Form::Near => "near",
            Form::Bound => "bound",
            Form::Card => "card",
            Form::Inline | Form::Undo => "line",
        });
        wants
    }

    fn names(&self, way: &Way, made: Part<N>) -> Part<N> {
        let made = match &self.title {
            Some(_) => made.set("aria-labelledby", way.id("title")),
            None => made.set("aria-label", way.say(Word::Sure)),
        };
        made.put("aria-describedby", self.text.as_ref().map(|_| way.id("text")))
    }

    fn line(&mut self, way: &Way) -> Part<N> {
        let (kit, mood) = (way.kit, way.mood);
        let root = self.wrap(way, "span", "ot-cf-inline").when(mood.stamp > 0, "data-live", "true").add(self.style(way, &self.wants(way)));
        if !kit.shown(mood) {
            return match self.trigger.take() {
                Some(trigger) => root.add(part("span", "ot-cf-was").key("was").add(Kid::Own(trigger))),
                None => root,
            };
        }
        let title = self.title.clone().unwrap_or_else(|| way.say(Word::Sure));
        let pill = part("span", crate::tw("ot-cf-pill", self.panel_class.as_deref())).set("id", way.id("card")).set("tabindex", "-1").set("role", "group").set("aria-label", title.clone()).key("pill");
        if kit.form == Form::Undo {
            let text = self.done.clone().filter(|text| !text.is_empty()).unwrap_or(title);
            let left = kit.undo.unwrap_or_default().saturating_sub(mood.seconds);
            let count = part("span", "ot-cf-count").set("aria-hidden", "true").add(draw(RING)).add(part("b", "").say(left.to_string()));
            let undo = part("button", "ot-cf-bit ot-cf-undo").set("id", way.id("undo")).set("type", "button").on("click", act(Deed::Undo)).say(way.say(Word::Undo));
            return root.add(pill.add(count).add(part("span", "ot-cf-asks").set("role", "status").say(text)).add(undo));
        }
        if mood.phase == Phase::Done {
            let text = self.done.clone().filter(|text| !text.is_empty()).unwrap_or_else(|| way.say(Word::Done));
            return root.add(pill.set("data-good", "true").add(mark("ot-cf-ok", TICK)).add(part("span", "ot-cf-asks").set("role", "status").say(text)));
        }
        let busy = mood.phase == Phase::Busy;
        let words = match &kit.failed {
            Some(failed) if mood.phase == Phase::Failed => part("span", "ot-cf-asks").set("role", "alert").set("data-bad", "true").say(failed.clone()),
            _ => part("span", "ot-cf-asks").say(title),
        };
        let no = part("button", "ot-cf-bit ot-cf-no").set("id", way.id("no")).set("type", "button").when(busy, "aria-disabled", "true").on("click", act(Deed::No("no"))).say(self.no.clone().unwrap_or_default());
        let label = match mood.phase {
            Phase::Busy => way.say(Word::Busy),
            Phase::Failed => way.say(Word::Retry),
            _ => self.yes.clone().unwrap_or_default(),
        };
        let mut yes = part("button", "ot-cf-bit ot-cf-yes").set("id", way.id("yes")).set("type", "button").when(busy, "aria-disabled", "true").on("click", act(Deed::Yes)).on("keydown", act(Deed::YesKey)).on("keyup", act(Deed::YesUp));
        yes.main = true;
        if busy {
            yes = yes.add(draw(SPIN));
        }
        let pill = pill.on("keydown", act(Deed::Key)).add(words).add(no).add(yes.say(label));
        root.add(pill)
    }

    pub fn draw(&mut self, kit: &Kit, mood: &Mood, rich: bool, modal: bool) -> Part<N> {
        let way = &Way { kit, mood, rich, modal };
        if matches!(kit.form, Form::Inline | Form::Undo) {
            return self.line(way);
        }
        let style = self.style(way, &self.wants(way));
        if kit.form == Form::Card {
            let root = self.wrap(way, "section", "ot-cf-stage").set("id", kit.id.clone()).add(style);
            let root = self.names(way, root);
            return root.add(self.card(way));
        }
        let still = kit.locked;
        let nearby = kit.form == Form::Near;
        let guard = part("i", "ot-cf-guard").set("aria-hidden", "true");
        let reach = if kit.form != Form::Bound || kit.shown(mood) { "0" } else { "-1" };
        let edge = |first: bool| part("span", "sr-only").set("tabindex", reach).on("focus", act(Deed::Edge(first)));
        if kit.form == Form::Bound {
            let open = kit.shown(mood);
            let out = part("div", "ot-cf-out").set("aria-hidden", "true").on("click", act(if still { Deed::Nudge } else { Deed::No("outside") }));
            let sheet = part("div", "ot-cf-sheet").set("id", kit.id.clone()).set("role", "alertdialog").set("aria-modal", "true").on("keydown", act(Deed::Key));
            let sheet = self.names(way, sheet).when(!open, "inert", "").add(self.card(way)).add(guard);
            return self
                .wrap(way, "div", "ot-cf-layer")
                .set("data-open", if open { "true" } else { "false" })
                .add(style)
                .add(out)
                .add(edge(true))
                .add(sheet)
                .add(edge(false));
        }
        let manual = still || kit.works;
        let kind = if manual != mood.shut { "manual" } else { "auto" };
        let pop = self.wrap(way, "dialog", "ot-cf-pop").set("id", kit.id.clone()).set("popover", kind).set("role", "alertdialog").when(!nearby, "aria-modal", "true");
        let pop = self.names(way, pop);
        if rich {
            let pop = pop.on("toggle", act(Deed::Toggle)).on("keydown", act(Deed::Key)).add(style);
            let pop = if nearby { pop } else { pop.add(part("i", "ot-cf-out").set("aria-hidden", "true").on("click", act(if still { Deed::Nudge } else { Deed::No("outside") }))).add(edge(true)) };
            let pop = pop.add(self.card(way)).add(guard.on("animationstart", act(Deed::Shown)));
            return if nearby { pop } else { pop.add(edge(false)) };
        }
        let pop = pop.when(modal, "closedby", if still { "none" } else { "closerequest" }).add(style);
        let pop = match (nearby, still) {
            (true, _) => pop,
            (_, true) => pop.add(part("i", "ot-cf-out").set("aria-hidden", "true")),
            _ => pop.add(way.shuts(part("button", "ot-cf-out").set("type", "button").set("tabindex", "-1").set("aria-hidden", "true"), "outside")),
        };
        pop.add(self.card(way)).add(guard)
    }
}

pub fn kind_icon(kind: &str) -> Option<Visual> {
    let icon = match kind {
        "delete" | "delete many" => icons::trash(),
        "leave" => icons::file_pen(),
        "sign out" => icons::log_out(),
        "sign out everywhere" => icons::monitor_smartphone(),
        "remove member" => icons::user_minus(),
        "transfer" => icons::crown(),
        "revoke" => icons::key(),
        "reset" => icons::rotate_ccw(),
        "publish" => icons::rocket(),
        "send" => icons::send(),
        "pay" => icons::credit_card(),
        "cancel plan" => icons::calendar_x(),
        "overwrite" => icons::replace(),
        "discard" => icons::eraser(),
        "restart" => icons::power(),
        "permission" => icons::shield(),
        _ => return None,
    };
    Some(icon.into())
}

pub fn level_icon(level: Level) -> Visual {
    match level {
        Level::Info => icons::info().into(),
        Level::Ask => icons::circle_question_mark().into(),
        Level::Warn | Level::Danger => icons::triangle_exclamation_point().into(),
        Level::Critical => icons::octagon_x().into(),
    }
}
