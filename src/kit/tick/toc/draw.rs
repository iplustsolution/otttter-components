use super::plan::{closed, found, parents, shown, Line, Mood};
use super::words::{say, Word};
use super::Toc;
use crate::kit::cx;
use crate::kit::data::{far, OPTION_FAR};
use crate::kit::tick::pace::draw::Rules;
use crate::kit::tick::pace::paint::Dye;
use crate::kit::tick::pace_css::MIXES;
use crate::kit::tick::reader::measure::plain;
use crate::kit::tick::reader::words::{around, say as read, Word as Reading};
use crate::kit::tick::{part, sign, toc_css as css, Act, Kid, Part};
use crate::{icons, Color, Num, Variant, Visual};

const SKINS: [&str; 4] = ["neon", "aurora", "clay", "crystal"];
const STICKY: &str = "lg:sticky lg:top-20 lg:max-h-[calc(100dvh-6rem)]";

struct Scene {
    lines: Vec<Line>,
    rows: Vec<usize>,
    shut: Vec<String>,
    mood: Mood,
    now: Option<usize>,
    eye: bool,
}

impl Scene {
    fn reach(&self, at: usize) -> usize {
        if closed(&self.lines[at], &self.shut) && self.mood.find.trim().is_empty() { self.lines[at].last } else { at }
    }
}

fn tool<N>(class: &str, name: String, act: String, icon: impl Into<Visual>) -> Part<N> {
    part("button", class).set("type", "button").set("aria-label", name).on("click", Act::Down(act)).add(Kid::from(icon.into()))
}

fn between(now: &str, from: usize, to: usize) -> String {
    format!("clamp(0,min({now} - {from} + 1,{to} - {now} + 1),1)")
}

impl<N> Toc<N> {
    fn say(&self, word: Word) -> &'static str {
        say(self.lang.as_deref(), word)
    }

    fn read(&self, word: Reading) -> &'static str {
        read(self.lang.as_deref(), word)
    }

    fn form(&self) -> &'static str {
        ["pills", "dots", "minimap"].into_iter().find(|form| self.has(form)).unwrap_or("line")
    }

    fn place(&self) -> Option<&'static str> {
        let phone = self.phone.as_deref().map(|phone| phone.trim().to_lowercase());
        match phone.as_deref() {
            Some("bar") => Some("bar"),
            Some("" | "none" | "off") => None,
            Some(_) => Some("button"),
            None => self.has("compact").then_some("button"),
        }
        .filter(|_| self.form() != "minimap")
    }

    fn name(&self) -> String {
        let given = |text: &Option<String>| text.clone().filter(|text| !text.trim().is_empty());
        given(&self.label).or_else(|| given(&self.title)).unwrap_or_else(|| self.say(Word::Title).into())
    }

    fn link(&self, scene: &Scene, at: usize) -> Part<N> {
        let line = &scene.lines[at];
        let class = crate::tw("ot-tc-a", self.link_class.as_deref());
        let hears = self.bound.is_some() || self.onpick.is_some() || self.scroller.is_some() || self.place().is_some();
        let made = match &line.href {
            None => part("span", class).set("data-tc-no", ""),
            Some(_) if self.scroller.is_some() && !line.id.is_empty() => part("button", class).set("type", "button"),
            Some(href) => part("a", class).set("href", href.clone()).when(href.starts_with("http"), "rel", "noopener noreferrer"),
        };
        let made = if hears && line.href.is_some() { made.on("click", Act::Down(format!("pick:{at}"))) } else { made };
        let here = scene.now.is_some_and(|now| (at..=scene.reach(at)).contains(&now));
        let text = &line.item.text;
        let words = part("span", "ot-tc-text");
        let words = match found(text, &scene.mood.find) {
            Some((from, to)) => words.say(&text[..from]).add(part("mark", "").say(&text[from..to])).say(&text[to..]),
            None => words.say(text.clone()),
        };
        made.when(here, "aria-current", "location")
            .all(self.has("numbered").then(|| part("span", "ot-tc-num").say(line.number.clone())))
            .all(line.item.icon.clone().map(|icon| sign("ot-tc-icon", icon)))
            .add(words)
            .all(line.item.badge.clone().map(|badge| part("span", "ot-tc-badge").say(badge)))
            .all(line.item.minutes.map(|minutes| part("span", "ot-tc-mins").say(format!("{} min", plain(minutes.max(1.0).round())))))
    }

    fn row(&self, scene: &Scene, at: usize, before: u8, rules: &mut Rules) -> Part<N> {
        let line = &scene.lines[at];
        let to = scene.reach(at);
        let count = scene.lines.len();
        let still = scene.now.filter(|_| !scene.eye);
        let finding = !scene.mood.find.trim().is_empty();
        let tucked = line.above.filter(|_| self.has("collapse") && !finding);
        let mut shown = true;
        if scene.eye {
            let mut own = format!("--tc-t:clamp(0,var(--rb-now) - {to},1);--tc-b:clamp(0,{at} - var(--rb-now),1);");
            if line.opens(at) {
                own.push_str(&format!("--tc-in:{};", between("var(--rb-now)", at, line.last)));
            }
            if let Some(above) = tucked {
                own.push_str(&format!("--tc-show:{};", between("var(--rb-now)", above, scene.lines[above].last)));
            }
            if self.has("trail") || self.has("dots") {
                own.push_str(&format!("--tc-f:clamp(0,(var(--rb-p) - var(--rb-q{at}))/max(.00001,var(--rb-q{}) - var(--rb-q{at})),1);", to + 1));
            }
            rules.on(&format!(".ot-tc-li[data-tc-at=\"{at}\"]"), own);
        } else if let (Some(above), Some(now)) = (tucked, still) {
            shown = (above..=scene.lines[above].last).contains(&now);
        }
        let folds = (self.has("folds") || self.has("folded")) && line.opens(at) && !finding;
        let fold = folds.then(|| {
            let shut = closed(line, &scene.shut);
            tool("ot-tc-tool ot-tc-fold", self.say(Word::Parts).replace("{x}", &line.item.text), format!("fold:{at}"), icons::chevron_right()).set("aria-expanded", if shut { "false" } else { "true" })
        });
        let share = (self.has("share") && line.href.is_some()).then(|| {
            let done = scene.mood.copied == Some(at);
            tool("ot-tc-tool ot-tc-share", self.say(Word::Copy).replace("{x}", &line.item.text), format!("copy:{at}"), if done { icons::check() } else { icons::link() }).when(done, "data-tc-done", "")
        });
        let rail = (!self.railed()).then(|| part("span", "ot-tc-rail").set("aria-hidden", "true").add(part("span", "ot-tc-path").add(part("b", ""))));
        let cut = self.slice.is_some();
        part("li", cx(&["ot-tc-li", far(self.page_size, count, OPTION_FAR)]))
            .key(format!("{at} {}", line.href.as_deref().unwrap_or_default()))
            .set("data-tc-at", at.to_string())
            .when(line.level > 1, "data-tc-l", &line.level.to_string())
            .when(before > 1, "data-tc-k", &before.to_string())
            .when(tucked.is_some(), "data-tc-tuck", "")
            .when(!shown, "data-tc-off", "")
            .when(still.is_some_and(|now| (at..=to).contains(&now)), "data-tc-on", "")
            .when(still.is_some_and(|now| now > to), "data-tc-past", "")
            .when(still.is_some_and(|now| line.opens(at) && (at..=line.last).contains(&now)), "data-tc-in", "")
            .when(cut, "aria-setsize", &count.to_string())
            .when(cut, "aria-posinset", &(at + 1).to_string())
            .add(self.link(scene, at))
            .all(rail)
            .all(share)
            .all(fold)
    }

    fn railed(&self) -> bool {
        self.link_class.as_deref().is_some_and(|class| class.split_whitespace().any(|word| word == "border-l" || word.starts_with("border-l-")))
    }

    fn meters(&self, time: Option<f64>) -> Vec<Part<N>> {
        let percent = self.has("percent").then(|| part("span", "ot-tc-meter").set("aria-hidden", "true").add(part("span", "ot-tc-pc")).say("%"));
        let left = time.map(|_| {
            let (before, after) = around(self.read(Reading::Left));
            part("span", "ot-tc-meter ot-tc-left").set("aria-hidden", "true").say(before).add(part("span", "ot-tc-min")).say(after)
        });
        percent.into_iter().chain(left).collect()
    }

    fn head(&self, scene: &Scene, time: Option<f64>) -> Option<Part<N>> {
        let title = self.title.clone().unwrap_or_else(|| self.say(Word::Title).into());
        let title = (!title.is_empty()).then(|| part("p", crate::tw("ot-tc-title", self.title_class.as_deref())).say(title));
        let meters = self.meters(time);
        let folds = (self.has("folds") || self.has("folded")) && !parents(&scene.lines).is_empty();
        let all = folds.then(|| {
            let shut = !scene.shut.is_empty();
            let (word, icon) = if shut { (Word::AllOpen, icons::chevrons_up_down()) } else { (Word::AllShut, icons::chevrons_down_up()) };
            tool("ot-tc-tool", self.say(word).into(), "all".into(), icon)
        });
        (title.is_some() || !meters.is_empty() || all.is_some()).then(|| part("div", "ot-tc-head").all(title).all(meters).all(all))
    }

    fn finder(&self, scene: &Scene, uid: &str) -> Part<N> {
        let find = &scene.mood.find;
        let name = self.say(Word::Find);
        let input = part("input", "ot-tc-in")
            .set("id", format!("{uid}-find"))
            .set("type", "text")
            .set("form", "")
            .set("autocomplete", "off")
            .set("spellcheck", "false")
            .set("placeholder", name)
            .set("aria-label", name)
            .set("value", find.clone())
            .on("input", Act::Down("find".into()))
            .on("keydown", Act::Down("enter".into()));
        let wipe = (!find.is_empty()).then(|| tool("ot-tc-tool", self.read(Reading::Close).into(), "wipe".into(), icons::x()).key("wipe"));
        part("div", "ot-tc-find").add(sign("ot-tc-icon", icons::search())).add(input).all(wipe)
    }

    fn pill(&self, scene: &Scene, uid: &str) -> Part<N> {
        let now = scene.now.unwrap_or(0);
        let text = scene.lines.get(now).map(|line| line.item.text.clone()).unwrap_or_default();
        let circle = || part("circle", "").set("cx", "12").set("cy", "12").set("r", "9").set("pathLength", "1");
        let ring = part("svg", "ot-tc-ring").set("viewBox", "0 0 24 24").set("aria-hidden", "true").add(circle()).add(circle());
        let words = part("span", "ot-tc-reel").add(part("span", "").key(now.to_string()).say(text));
        part("button", "ot-tc-pill")
            .set("id", format!("{uid}-pill"))
            .set("type", "button")
            .set("aria-expanded", if scene.mood.open { "true" } else { "false" })
            .set("aria-controls", format!("{uid}-card"))
            .on("click", Act::Down("open".into()))
            .add(ring)
            .add(part("span", "ot-tc-sr").say(format!("{}: ", self.name())))
            .add(words)
            .add(sign("ot-tc-chev", icons::chevron_down()))
    }

    fn feet(&mut self, scene: &Scene) -> Vec<Part<N>> {
        let mut all = Vec::new();
        let was = self.heard.as_ref().filter(|heard| !heard.bye).and_then(|heard| heard.offers());
        if let Some(was) = was {
            let text = self.read(Reading::Resume).replace("{n}", &plain((was * 100.0).floor()));
            let go = part("button", "ot-tc-more").set("type", "button").on("click", Act::Down("resume".into())).add(sign("ot-tc-icon", icons::bookmark())).say(text);
            let no = tool("ot-tc-tool", self.read(Reading::Close).into(), "bye".into(), icons::x());
            all.push(part("div", "ot-tc-was").key("was").add(go).add(no));
        }
        if self.has("top") {
            all.push(part("a", "ot-tc-more").key("top").set("href", "#top").add(sign("ot-tc-icon", icons::arrow_up())).say(self.read(Reading::Top)));
        }
        if self.has("share") {
            let said = if scene.mood.copied.is_some() { self.say(Word::Copied) } else { "" };
            all.push(part("span", "ot-tc-sr").key("said").set("role", "status").say(said));
        }
        let kids = std::mem::take(&mut self.kids);
        if !kids.is_empty() {
            all.push(part("div", "ot-tc-foot").key("foot").all(kids.into_iter().map(Kid::Own)));
        }
        all
    }

    fn paint(&self, rules: &mut Rules, scene: &Scene, time: Option<f64>) {
        let usual = match SKINS.iter().find(|skin| self.has(skin)) {
            Some(&("neon" | "aurora")) => Color::Violet,
            Some(&"crystal") => Color::Sky,
            _ => Color::Default,
        };
        let dye = Dye::of(self.look.color_or(usual));
        let base = dye.base();
        rules.own("--tc-c", base.css());
        rules.own("--tc-deep", dye.deep().css());
        rules.own("--tc-lit", base.on().css());
        if let Some(offset) = self.offset.map(Num::get).filter(|offset| offset.is_finite()) {
            rules.own("--tc-off", format!("{}px", plain(offset)));
        }
        if let Some(time) = time {
            rules.own("--tc-all", plain(time));
        }
        if scene.eye {
            rules.own("--tc-p", "var(--rb-p)");
        } else if let Some(now) = scene.now {
            rules.own("--tc-p", plain((now as f64 / scene.lines.len().saturating_sub(1).max(1) as f64).min(1.0)));
        }
    }

    pub fn draw(mut self) -> Vec<Part<N>> {
        let lines = self.lines();
        let eye = self.measures(&lines);
        let mood = self.mood.clone().unwrap_or_default();
        let heard = self.heard.as_ref().filter(|heard| heard.live && eye).map(|heard| heard.now);
        let now = if eye { heard } else { self.current() }.filter(|now| *now < lines.len());
        let shut = mood.shut.clone().unwrap_or_else(|| if self.has("folded") { parents(&lines) } else { Vec::new() });
        let mut rows = shown(&lines, &shut, &mood.find);
        if let Some((from, to)) = self.slice {
            rows.retain(|at| (from..to).contains(at));
        }
        let time = self.time(&lines);
        let scene = Scene { lines, rows, shut, mood, now, eye };
        let uid = self.uid.clone().unwrap_or_default();
        let (form, place) = (self.form(), self.place().filter(|_| self.uid.is_some()));
        let mut rules = Rules::default();
        self.paint(&mut rules, &scene, time);

        let mut before = scene.rows.first().map_or(1, |at| scene.lines[*at].level);
        let mut list = part("ul", crate::tw("ot-tc-list", self.list_class.as_deref()));
        for at in &scene.rows {
            list = list.add(self.row(&scene, *at, before, &mut rules));
            before = scene.lines[*at].level;
        }
        let map = form == "minimap";
        let empty = !scene.mood.find.trim().is_empty() && scene.rows.is_empty();
        let nothing = (self.has("search") && !map).then(|| part("p", "ot-tc-none").set("role", "status").say(if empty { self.say(Word::Nothing) } else { "" }));
        let mut card = part("div", crate::tw("ot-tc-card", self.card_class.as_deref())).when(place.is_some(), "id", &format!("{uid}-card"));
        if !map {
            card = card.all(self.head(&scene, time));
            if self.has("progress") {
                card = card.add(part("div", "ot-tc-bar").set("aria-hidden", "true").add(part("i", "")));
            }
            if self.has("search") && self.uid.is_some() {
                card = card.add(self.finder(&scene, &uid));
            }
        }
        card = card.add(part("div", "ot-tc-scroll").add(list)).all(nothing);
        if !map {
            card = card.all(self.feet(&scene));
        }

        let name = self.name();
        let look = &self.look;
        let raised = matches!(look.variant, Some(Variant::Raised | Variant::Shadow));
        let paint = match look.variant {
            Some(Variant::Solid) => Some("solid"),
            Some(Variant::Soft) => Some("soft"),
            Some(Variant::Outline) => Some("outline"),
            Some(Variant::Dashed) => Some("dashed"),
            Some(Variant::Glass) => Some("glass"),
            Some(Variant::Gradient) => Some("gradient"),
            Some(Variant::Glow) => Some("glow"),
            Some(Variant::Raised | Variant::Shadow) => Some("raised"),
            _ => None,
        };
        let skin = SKINS.iter().find(|skin| self.has(skin)).copied();
        let framed = raised || skin.is_some() || matches!(paint, Some("soft" | "outline" | "dashed" | "glass" | "glow"));
        let round = look.radius.map(|radius| radius.pick(["none", "sm", "md", "lg", "xl", "full"]));
        let sticks = !self.has("inline") && !self.has("compact");
        let native = !eye && scene.now.is_none();

        let mut root = if eye {
            let mut reader = self.eye(&scene.lines);
            reader.heard = self.heard.clone();
            let mut root = reader.drawn();
            root.kids.retain(|kid| match kid {
                Kid::Part(kid) => !kid.attrs.iter().any(|(name, value)| *name == "class" && ["ot-rb-body", "ot-rb-resume"].contains(&value.as_str())),
                _ => true,
            });
            root.attrs.retain(|(name, _)| !matches!(*name, "class" | "aria-hidden" | "aria-label" | "id"));
            root.tag = "nav";
            root
        } else {
            part("nav", "")
        };
        let blocks = [
            (native, "native"),
            (form == "pills", "pills"),
            (form == "dots", "dots"),
            (map, "minimap"),
            (self.has("trail") || form == "dots", "trail"),
            (self.has("collapse"), "collapse"),
            (self.has("numbered"), "numbered"),
            (self.has("progress"), "progress"),
            (self.has("percent") || time.is_some(), "meters"),
            (self.has("search"), "search"),
            (self.has("share") || self.has("folds") || self.has("folded") || self.has("search") || self.remember.is_some(), "tools"),
            (self.has("top") || self.remember.is_some(), "more"),
            (scene.lines.iter().any(|line| line.item.icon.is_some() || line.item.badge.is_some() || line.item.minutes.is_some()), "extras"),
            (framed || paint.is_some(), "paint"),
            (skin.is_some(), "skins"),
        ];
        let mut sheet = css::sheet(blocks.iter().filter(|(on, _)| *on).map(|(_, name)| *name));
        if place.is_some() {
            sheet.push_str(&css::phone(self.has("compact")));
        }
        if eye {
            let known = root.attrs.iter().find(|(name, _)| *name == "data-rb-k").map(|(_, key)| key.clone()).unwrap_or_default();
            if self.heard.as_ref().map_or(true, |heard| heard.place.is_none()) {
                sheet.push_str(&css::blind(&known, scene.lines.len()));
            }
        }
        let (key, own) = rules.sheet("ot-tc");
        let class = cx(&["ot-tc", if eye { "ot-rb" } else { "" }, MIXES, if sticks { STICKY } else { "" }]);
        root.attrs.insert(0, ("class", look.finish(&class)));
        root = root
            .put("id", look.id.clone())
            .set("aria-label", name)
            .set("data-tc-k", key)
            .set("data-tc-form", form)
            .when(native, "data-tc-native", "")
            .when(eye, "data-tc-eye", "")
            .when(self.has("trail") || form == "dots", "data-tc-trail", "")
            .when(self.has("collapse") || !matches!(form, "line"), "data-tc-flat", "")
            .when(self.has("left"), "data-tc-left", "")
            .when(!self.has("inline"), "data-tc-scrolls", "")
            .when(self.has("inline"), "data-tc-still", "")
            .when(framed, "data-tc-frame", "")
            .put("data-tc-paint", paint.map(Into::into))
            .put("data-tc-skin", skin.map(Into::into))
            .put("data-tc-size", look.sized.then(|| look.size.name().to_string()))
            .put("data-tc-round", round.map(Into::into))
            .put("data-tc-phone", place.map(Into::into))
            .when(place.is_some() && scene.mood.open, "data-tc-open", "");
        if self.uid.is_some() {
            root = root.on("keydown", Act::Down("key".into()));
        }
        root.kids.insert(0, part("style", "").add(Kid::Text(sheet + &own)).into());
        root = root
            .all(place.map(|_| self.pill(&scene, &uid)))
            .all(place.filter(|_| scene.mood.open).map(|_| part("div", "ot-tc-veil").key("veil").set("aria-hidden", "true").on("click", Act::Down("shut".into()))))
            .add(card);
        root.main = true;
        vec![root]
    }
}
