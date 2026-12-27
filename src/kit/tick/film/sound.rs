use super::caption;
use super::clip::{clock, wave, Line};
use super::live::{times, Again, Deed, Kit, Mood, Phase};
use super::view::{act, button, glyph, matched, sign, tool};
use crate::kit::cx;
use crate::kit::tick::{film_css, part, Kid, Part, Slots};

const NOTE: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M9 18V5l11-2v13\"/><circle cx=\"6.2\" cy=\"18\" r=\"2.8\"/><circle cx=\"17.2\" cy=\"16\" r=\"2.8\"/></svg>";
const ROOM: usize = 240;

fn bars<N>(class: &str) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(part("i", "")).add(part("i", "")).add(part("i", ""))
}

impl Kit {
    fn cover<N>(&self, mood: &Mood, class: &str) -> Part<N> {
        let item = self.item(mood);
        let picture = match &item.image {
            Some(src) => part("img", "").set("src", src.clone()).set("alt", ""),
            None => part("span", "ot-vp-drawn").add(Kid::Draw(NOTE.into())),
        };
        part("div", cx(&["ot-vp-cover", class])).key(format!("cover{}", mood.at)).set("aria-hidden", "true").add(picture)
    }

    fn titled<N>(&self, mood: &Mood, class: &str) -> Part<N> {
        let item = self.item(mood);
        let by: Vec<&str> = [item.artist.as_deref(), item.album.as_deref()].into_iter().flatten().collect();
        let head = self.p.badge.clone().map(|text| part("span", "ot-vp-eyebrow").say(text));
        part("div", cx(&["ot-vp-titles", class]))
            .key(format!("titles{}", mood.at))
            .all(head)
            .add(part("b", "").say(item.name()))
            .all((!by.is_empty()).then(|| part("span", "").say(by.join(" · "))))
            .all(item.text.clone().filter(|_| matches!(self.p.sound(), Some("podcast"))).map(|text| part("p", "").say(text)))
    }

    fn waves<N>(&self, mood: &Mood) -> Part<N> {
        let item = self.item(mood);
        let count = if self.p.has("voice") { 44 } else { 72 };
        let heights = if item.wave.is_empty() { wave(&item.src.concat(), count) } else { item.wave.0.clone() };
        let top = heights.iter().copied().fold(0.0, f64::max).max(1e-9);
        let step = 100.0 / heights.len() as f64;
        let mut shape = String::new();
        for (at, height) in heights.iter().enumerate() {
            let tall = (height / top * 100.0).clamp(7.0, 100.0);
            shape.push_str(&format!("<rect x=\"{:.2}%\" y=\"{:.1}%\" width=\"{:.2}%\" height=\"{tall:.1}%\" rx=\"1.5\"/>", at as f64 * step + step * 0.2, (100.0 - tall) / 2.0, step * 0.6));
        }
        let drawn = |class: &str| part("span", class.to_string()).add(Kid::Draw(format!("<svg width=\"100%\" height=\"100%\" fill=\"currentColor\" aria-hidden=\"true\">{shape}</svg>")));
        part("div", "ot-vp-waves").add(drawn("ot-vp-wave")).add(part("div", "ot-vp-clip").add(drawn("ot-vp-wave")))
    }

    fn modes<N>(&self, mood: &Mood, shuffles: bool) -> Part<N> {
        if shuffles {
            return tool("shuffle", "Shuffle", Deed::Shuffle).set("aria-pressed", (!mood.order.is_empty()).to_string());
        }
        let label = match mood.again {
            Again::No => "Repeat off",
            Again::One => "Repeating this one",
            Again::All => "Repeating all",
        };
        tool(if mood.again == Again::One { "one" } else { "repeat" }, label, Deed::Repeat).set("aria-pressed", (mood.again != Again::No).to_string())
    }

    fn pace<N>(&self, mood: &Mood) -> Part<N> {
        button("ot-vp-tool ot-vp-pill", format!("Speed {}, change", times(mood.rate())), Deed::Faster).say(times(mood.rate()))
    }

    fn side_tools<N>(&self, mood: &Mood) -> Vec<Part<N>> {
        let now = self.side(mood);
        self.sides(mood)
            .into_iter()
            .map(|side| {
                let label = named(side);
                tool(side, label, Deed::Side(side)).set("aria-pressed", (now == side).to_string())
            })
            .collect()
    }

    fn controls<N>(&self, mood: &Mood, kind: &str) -> Part<N> {
        let play = || self.shift(mood, "ot-vp-go");
        let spread = |parts: Vec<Part<N>>| part("div", "ot-vp-tools").all(parts);
        let steps = |mid: Part<N>| if self.many() { vec![self.step(mood, false), mid, self.step(mood, true)] } else { vec![mid] };
        let mut body = part("div", format!("ot-vp-controls ot-vp-{kind}"));
        match kind {
            "voice" => body.add(play()).add(part("div", "ot-vp-grow").add(self.line(mood, Some(self.waves(mood)))).add(self.times(mood))).add(self.pace(mood)),
            "compact" => body.add(play()).add(part("div", "ot-vp-grow").add(self.titled(mood, "")).add(self.line(mood, None))).add(self.times(mood)),
            "mini" => {
                let left = part("div", "ot-vp-side ot-vp-who").add(self.cover(mood, "ot-vp-chip")).add(self.titled(mood, "")).all(self.p.has("like").then(|| self.heart(mood)));
                let mid = part("div", "ot-vp-side ot-vp-mid").all(steps(play()));
                let mut right = part("div", "ot-vp-side ot-vp-end").add(self.times(mood)).all(self.side_tools(mood)).add(self.volume(mood));
                right = right.add(self.gear(mood));
                body.add(self.line(mood, None)).add(part("div", "ot-vp-minirow").add(left).add(mid).add(right))
            }
            "podcast" => {
                let mid = part("div", "ot-vp-side ot-vp-mid").add(self.hop(false)).add(play()).add(self.hop(true));
                let end = part("div", "ot-vp-side").all(self.side_tools(mood)).add(tool("sleep", "Sleep timer", Deed::Panel("sleep")).set("aria-pressed", mood.nap.is_some().to_string())).add(self.gear(mood));
                body.add(self.line(mood, None)).add(self.ends(mood)).add(spread(vec![part("div", "ot-vp-side").add(self.pace(mood)).add(self.volume(mood)), mid, end]))
            }
            "music" => {
                let mid = part("div", "ot-vp-tools ot-vp-main").add(self.modes(mood, true)).add(self.step(mood, false)).add(play()).add(self.step(mood, true)).add(self.modes(mood, false));
                let foot = part("div", "ot-vp-tools").add(self.volume(mood)).add(part("div", "ot-vp-side").all(self.side_tools(mood)).add(self.gear(mood)));
                body.add(self.line(mood, None)).add(self.ends(mood)).add(mid).add(foot)
            }
            _ => {
                let left = part("div", "ot-vp-side").all(steps(play())).add(self.times(mood));
                let right = part("div", "ot-vp-side").all(self.p.has("like").then(|| self.heart(mood))).all(self.side_tools(mood)).add(self.volume(mood)).add(self.gear(mood));
                body = body.add(if self.p.wave.is_some() { self.line(mood, Some(self.waves(mood))) } else { self.line(mood, None) });
                body.add(spread(vec![left, right]))
            }
        }
    }

    fn ends<N>(&self, mood: &Mood) -> Part<N> {
        let mark = mood.chapter.and_then(|at| self.item(mood).chapters.0.get(at)).map(|mark| part("span", "ot-vp-nowin").key(mark.text.clone()).say(mark.text.clone()));
        part("div", "ot-vp-ends").add(self.times(mood)).all(mark)
    }

    pub(super) fn sound<N>(&self, mood: &Mood, slots: Slots<N>) -> Part<N> {
        let known = self.p.sound().unwrap_or("audio");
        let kind = match known {
            "dock" => "mini",
            "vinyl" => "music",
            other => other,
        };
        let audio = self.film(mood, "audio", self.p.media_classes(true)).key("film");
        let controls = self.controls(mood, kind).when(!mood.live, "inert", "");
        let slot = part("div", "ot-vp-both").add(controls).add(part("div", "ot-vp-native").add(audio));
        let failed = (mood.phase == Phase::Failed).then(|| {
            let retry = part("button", "ot-vp-link").set("type", "button").on("click", act(Deed::Retry)).say("Try again");
            part("div", "ot-vp-lost").key("failed").set("role", "alert").add(sign("", "info")).add(part("span", "").say("This sound cannot be played.")).add(retry)
        });
        let kids: Vec<Kid<N>> = slots.kids.into_iter().chain(slots.reveal).map(Kid::Own).collect();
        let side = Some(self.side(mood)).filter(|side| !side.is_empty()).map(|side| self.beside_panel(mood, side));
        let glass = matches!(known, "music" | "vinyl").then(|| self.item(mood).image.clone()).flatten().map(|src| part("div", "ot-vp-mistbox").key("mist").set("aria-hidden", "true").add(part("img", "ot-vp-mist").key(format!("mist{}", mood.at)).set("src", src).set("alt", "")));
        let mut card = part("div", cx(&["ot-vp-card", &self.p.card_classes()])).set("data-kind", known).set("tabindex", "-1").on("keydown", act(Deed::Key)).on("keyup", act(Deed::KeyUp)).when(mood.keys, "data-keys", "").when(mood.panel.is_some(), "data-panel", "").all(glass);
        let inner = part("div", "ot-vp-inner");
        card = card.add(match kind {
            _ if self.guest => inner.add(slot),
            "mini" | "compact" => inner.add(slot),
            "voice" => inner.all(self.item(mood).image.is_some().then(|| self.cover(mood, "ot-vp-round"))).add(slot),
            "music" => {
                let art = if known == "vinyl" {
                    part("div", "ot-vp-deck").set("aria-hidden", "true").add(part("div", "ot-vp-disc").add(self.cover(mood, "ot-vp-label"))).add(part("i", "ot-vp-arm"))
                } else {
                    self.cover(mood, "ot-vp-art")
                };
                let head = part("div", "ot-vp-tools").add(self.titled(mood, "ot-vp-big-title")).all(self.p.has("like").then(|| self.heart(mood)));
                inner.add(art).add(part("div", "ot-vp-grow").add(head).add(slot))
            }
            "podcast" => inner.add(part("div", "ot-vp-episode").add(self.cover(mood, "ot-vp-square")).add(self.titled(mood, "ot-vp-big-title")).all(self.p.has("like").then(|| self.heart(mood)))).add(slot),
            _ => inner.add(self.cover(mood, "ot-vp-square")).add(part("div", "ot-vp-grow").add(self.titled(mood, "")).add(slot)),
        });
        card = card.all(failed).all((!kids.is_empty()).then(|| part("div", "ot-vp-kids").all(kids))).all(side).all(self.panel(mood));
        let mut blocks = vec![(0, film_css::BASE), (1, film_css::SOUND)];
        if !matches!(known, "voice" | "compact" | "audio") {
            blocks.push((3, film_css::CARDS));
        }
        if mood.live {
            blocks.push((4, film_css::PANEL));
        }
        if !self.side(mood).is_empty() {
            blocks.push((2, film_css::SIDE));
        }
        if self.p.style() != "bar" {
            blocks.push((6, film_css::TINTS));
        }
        self.root(mood, "ot-vp-sound").set("data-sound", known).all(self.sheet(mood, &blocks)).add(card).add(part("p", "ot-vp-said").set("role", "status").say(mood.said.clone())).all(caption(self.p.caption.clone()))
    }

    fn queue<N>(&self, mood: &Mood) -> Part<N> {
        let order = if mood.order.is_empty() { (0..self.items.len()).collect() } else { mood.order.clone() };
        part("ol", "ot-vp-list").all(order.into_iter().enumerate().map(|(spot, at)| {
            let item = &self.items[at];
            let here = at == mood.at;
            let mark = part("span", "ot-vp-thumb").set("aria-hidden", "true").all(item.image.clone().map(|src| part("img", "").set("src", src).set("alt", "").set("loading", "lazy"))).add(if here { bars("ot-vp-eq") } else { part("span", "ot-vp-number").say((spot + 1).to_string()) });
            let words = part("span", "ot-vp-name").add(part("b", "").say(item.name())).all(item.artist.clone().map(|by| part("small", "").say(by)));
            let length = if here { self.len(mood) } else { item.length };
            let row = part("button", "ot-vp-item")
                .set("type", "button")
                .when(here, "aria-current", "true")
                .when(item.image.is_some(), "data-pic", "")
                .on("click", act(Deed::Pick(at)))
                .add(mark)
                .add(words)
                .all((length > 0.0).then(|| part("span", "ot-vp-value").say(clock(length, false))));
            part("li", "").key(format!("item{at}")).add(row)
        }))
    }

    fn script<N>(&self, mood: &Mood) -> Part<N> {
        let lines = self.talk(mood).unwrap_or(&[]);
        let find = mood.find.trim().to_lowercase();
        let found: Vec<(usize, &Line)> = lines.iter().enumerate().filter(|(_, line)| find.is_empty() || line.text.to_lowercase().contains(&find)).collect();
        let from = if found.len() > ROOM && find.is_empty() { mood.line.unwrap_or(0).saturating_sub(ROOM / 3).min(found.len() - ROOM) } else { 0 };
        let count = found.len();
        let field = part("input", "ot-vp-find").set("type", "search").set("form", "").set("placeholder", "Search in the text").set("aria-label", "Search in the text").set("value", mood.find.clone()).on("input", act(Deed::Find)).on("keydown", act(Deed::Own));
        let bar = part("div", "ot-vp-findbar").add(sign("", "find")).add(field).all((!find.is_empty()).then(|| part("span", "ot-vp-value").set("role", "status").say(if count == 1 { "1 place".into() } else { format!("{count} places") })));
        let rows = found.into_iter().skip(from).take(ROOM).map(|(at, line)| {
            let row = part("button", "ot-vp-say")
                .set("id", self.id(&format!("say{at}")))
                .set("type", "button")
                .when(mood.line == Some(at), "aria-current", "true")
                .on("click", act(Deed::Goto(line.from)))
                .add(part("span", "ot-vp-value").say(clock(line.from, false)))
                .add(part("span", "").all(line.who.clone().map(|who| part("b", "").say(who))).all(matched(&line.text.replace('\n', " "), &mood.find)));
            part("li", "").key(format!("say{at}")).add(row)
        });
        let list = part("ol", "ot-vp-list ot-vp-script").set("tabindex", "-1").on("wheel", act(Deed::Follow(false))).on("touchmove", act(Deed::Follow(false))).all(rows);
        let empty = (count == 0).then(|| {
            part("p", "ot-vp-none").set("role", "status").say(match (find.is_empty(), self.talk(mood).is_some()) {
                (false, _) => "Nothing found.",
                (true, true) => "The text could not be loaded.",
                (true, false) => "The text is on its way.",
            })
        });
        let follow = (!mood.follow && mood.line.is_some() && find.is_empty()).then(|| part("button", "ot-vp-follow").set("type", "button").on("click", act(Deed::Follow(true))).say("Follow along"));
        part("div", "ot-vp-pages").add(bar).add(list).all(empty).all(follow)
    }

    fn songs<N>(&self, mood: &Mood) -> Part<N> {
        let lines = self.words(mood).unwrap_or(&[]);
        part("ol", "ot-vp-list ot-vp-lyrics").set("tabindex", "-1").all(lines.iter().take(ROOM * 2).enumerate().map(|(at, line)| {
            let state = match mood.sung {
                Some(now) if now == at => "now",
                Some(now) if at < now => "past",
                _ => "soon",
            };
            let row = part("button", "ot-vp-sing").set("id", self.id(&format!("sing{at}"))).set("type", "button").set("data-state", state).when(state == "now", "aria-current", "true").on("click", act(Deed::Goto(line.from))).say(line.text.clone());
            part("li", "").add(row)
        }))
    }

    fn parts<N>(&self, mood: &Mood) -> Part<N> {
        let item = self.item(mood);
        let len = self.len(mood);
        part("ol", "ot-vp-list").all(item.chapters.0.iter().enumerate().map(|(at, mark)| {
            let here = mood.chapter == Some(at);
            let until = item.chapters.0.get(at + 1).map_or(len, |next| next.at);
            let row = part("button", "ot-vp-item")
                .set("type", "button")
                .when(here, "aria-current", "true")
                .on("click", act(Deed::Goto(mark.at)))
                .add(part("span", "ot-vp-thumb").set("aria-hidden", "true").add(if here { bars("ot-vp-eq") } else { part("span", "ot-vp-number").say((at + 1).to_string()) }))
                .add(part("span", "ot-vp-name").add(part("b", "").say(mark.text.clone())).all((until > mark.at).then(|| part("small", "").say(format!("{} long", clock(until - mark.at, false))))))
                .add(part("span", "ot-vp-value").say(clock(mark.at, false)));
            part("li", "").add(row)
        }))
    }

    pub(super) fn beside_panel<N>(&self, mood: &Mood, side: &'static str) -> Part<N> {
        let sides = self.sides(mood);
        let head = if sides.len() > 1 && !self.sounds() {
            part("div", "ot-vp-switch").set("role", "group").set("aria-label", "Show").all(sides.into_iter().map(|name| part("button", "").set("type", "button").set("aria-pressed", (name == side).to_string()).on("click", act(Deed::Side(name))).add(Kid::Draw(glyph(name))).say(named(name))))
        } else {
            let count = if side == "queue" { self.items.len().to_string() } else { String::new() };
            part("div", "ot-vp-sidehead").add(part("b", "").say(named(side))).all((!count.is_empty()).then(|| part("span", "ot-vp-value").say(count)))
        };
        let body = match side {
            "queue" => self.queue(mood),
            "transcript" => self.script(mood),
            "lyrics" => self.songs(mood),
            _ => self.parts(mood),
        };
        part("div", "ot-vp-aside").key("aside").set("role", "region").set("aria-label", named(side)).add(part("div", "ot-vp-asidein").add(head).add(body.key(side)))
    }
}

fn named(side: &str) -> &'static str {
    match side {
        "queue" => "Playlist",
        "transcript" => "Transcript",
        "lyrics" => "Lyrics",
        _ => "Chapters",
    }
}
