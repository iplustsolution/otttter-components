use super::live::{address, Deed, Kind, Kit, Mood};
use super::row::{Hold, PopPage, PopRow, PopStep};
use super::words::{Speech, Word};
use super::{part, Kid, Part};
use crate::kit::link::encode;
use crate::kit::many_css::hue;
use crate::kit::picks;
use crate::kit::tick::Act;
use crate::kit::initials;
use crate::{icons, Color, Visual};

const TICK: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9.5\" stroke-opacity=\".28\"/><path d=\"M7.8 12.4l2.9 2.9 5.7-6.2\"/></svg>";
const CROSS: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"9.5\" stroke-opacity=\".28\"/><path d=\"M12 7.400v5.600M12 16.400v.1\"/></svg>";
const STAR: &str = "<svg viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M12 2.8c.5 0 .9.3 1.100.700l2.200 4.700 5.100.700c1 .1 1.400 1.300.7 2l-3.700 3.600.9 5.100c.2 1-.9 1.700-1.700 1.300L12 18.500l-4.600 2.400c-.9.4-1.900-.3-1.700-1.300l.9-5.100-3.700-3.600c-.7-.7-.3-1.900.7-2l5.100-.7 2.200-4.700c.2-.4.6-.7 1.100-.7z\"/></svg>";
const KEYS: [(&str, char, &str); 20] = [
    ("C", 'c', "soft"), ("(", '(', "soft"), (")", ')', "soft"), ("\u{f7}", '/', "sign"),
    ("7", '7', ""), ("8", '8', ""), ("9", '9', ""), ("\u{d7}", '*', "sign"),
    ("4", '4', ""), ("5", '5', ""), ("6", '6', ""), ("\u{2212}", '-', "sign"),
    ("1", '1', ""), ("2", '2', ""), ("3", '3', ""), ("+", '+', "sign"),
    ("0", '0', ""), (".", '.', ""), ("\u{232b}", '<', ""), ("=", '=', "main"),
];

pub struct View<'a> {
    pub kit: &'a Kit,
    pub mood: &'a Mood,
    pub say: &'a Speech,
    pub native: bool,
    pub wants: Vec<&'static str>,
    pub hues: Vec<&'static str>,
}

pub fn act(deed: Deed) -> Act {
    Act::Pop(deed)
}

pub fn draw<N>(svg: impl Into<Visual>) -> Kid<N> {
    Kid::from(svg.into())
}

fn sign<N>(class: &str, svg: impl Into<Visual>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(draw(svg))
}

pub fn press<N>(class: &str, deed: Deed) -> Part<N> {
    part("button", class).set("type", "button").on("click", act(deed))
}

fn picture<N>(class: &str, src: &str) -> Option<Part<N>> {
    let src = address(src)?;
    Some(part("span", class).set("aria-hidden", "true").add(part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("draggable", "false")))
}

impl View<'_> {
    pub fn want(&mut self, name: &'static str) {
        if !self.wants.contains(&name) {
            self.wants.push(name);
        }
    }

    pub fn hue(&mut self, color: Color) -> &'static str {
        let name = hue(color);
        if !self.hues.contains(&name) {
            self.hues.push(name);
        }
        name
    }

    pub fn shuts<N>(&self, button: Part<N>, on: bool) -> Part<N> {
        if self.native && on {
            button.set("popovertarget", self.kit.id.clone()).set("popovertargetaction", "hide")
        } else {
            button
        }
    }

    pub fn tile<N>(&mut self, icon: Visual, color: Option<Color>) -> Part<N> {
        self.want("tile");
        let name = color.map(|color| self.hue(color));
        sign("ot-po-tile", icon).put("data-hue", name.map(Into::into))
    }

    fn field<N>(&mut self, label: &str, placeholder: Option<String>) -> Part<N> {
        self.want("field");
        let wrong = self.mood.wrong > 0;
        part("input", "ot-po-in")
            .set("id", format!("{}-field", self.kit.id))
            .set("type", "text")
            .set("aria-label", label)
            .set("autocomplete", "off")
            .set("form", "")
            .put("placeholder", placeholder)
            .set("value", self.kit.text(self.mood))
            .when(wrong, "aria-invalid", "true")
            .when(wrong, "aria-describedby", &format!("{}-wrong", self.kit.id))
            .on("input", act(Deed::Type))
            .on("keydown", act(Deed::Enter))
    }

    fn wrong<N>(&self, word: Word) -> Option<Part<N>> {
        (self.mood.wrong > 0).then(|| part("p", "ot-po-wrong").set("id", format!("{}-wrong", self.kit.id)).set("role", "alert").key(format!("wrong-{}", self.mood.wrong)).say(self.say.say(word)))
    }

    fn pair<N>(&self, main: Part<N>) -> Part<N> {
        part("div", "ot-po-pair").add(self.shuts(press("ot-po-btn", Deed::Quit("no")), true).say(self.say.say(Word::Cancel))).add(main)
    }

    pub fn state<N>(&mut self, kind: &'static str, text: &str, retry: bool) -> Part<N> {
        self.want("state");
        let bad = kind == "bad";
        let mark = part("span", "ot-po-mark").set("aria-hidden", "true").add(Kid::Draw(if bad { CROSS } else { TICK }.into()));
        let again = retry.then(|| {
            self.want("btn");
            press("ot-po-btn", Deed::Retry).say(self.say.say(Word::Retry))
        });
        part("div", "ot-po-state").set("data-tone", kind).set("role", if bad { "alert" } else { "status" }).add(mark).add(part("p", "").say(text)).all(again)
    }

    pub fn bones<N>(&mut self) -> Part<N> {
        self.want("bones");
        let line = |size: &str| part("i", "").set("data-w", size);
        part("div", "ot-po-bones").set("role", "status").set("aria-label", self.say.say(Word::Loading)).add(line("short")).add(line("full")).add(line("most")).add(line("block"))
    }

    pub fn share<N>(&mut self, link: &str, targets: &[String], title: &str) -> Part<N> {
        self.want("share");
        self.want("btn");
        self.want("field");
        let link = address(link).unwrap_or_default();
        let copied = self.mood.copied;
        let label = match copied {
            Some(true) => Word::Copied,
            Some(false) => Word::Refused,
            None => Word::Copy,
        };
        let copy = press("ot-po-btn", Deed::Copy(link.clone()))
            .set("data-main", "")
            .set("autofocus", "")
            .when(copied == Some(true), "data-good", "")
            .add(sign("ot-po-flip", if copied == Some(true) { icons::check() } else { icons::copy() }).key(format!("{copied:?}")))
            .add(part("span", "").set("aria-live", "polite").say(self.say.say(label)));
        let plain = link.split_once("://").map_or(link.as_str(), |(_, rest)| rest).to_string();
        let address = part("input", "ot-po-in").set("type", "text").set("readonly", "").set("form", "").set("aria-label", self.say.say(Word::Link)).set("value", plain);
        let (url, words) = (encode(&link), encode(title));
        let all: Vec<Part<N>> = targets
            .iter()
            .filter_map(|name| {
                let (label, icon, to): (&str, Visual, String) = match name.trim().to_lowercase().as_str() {
                    "email" | "mail" => ("Email", icons::mail().into(), format!("mailto:?subject={words}&body={url}")),
                    "x" | "twitter" => ("X", icons::x_logo().into(), format!("https://x.com/intent/post?url={url}&text={words}")),
                    "whatsapp" => ("WhatsApp", icons::whatsapp().into(), format!("https://wa.me/?text={words}%20{url}")),
                    "telegram" => ("Telegram", icons::telegram().into(), format!("https://t.me/share/url?url={url}&text={words}")),
                    "facebook" => ("Facebook", icons::facebook().into(), format!("https://www.facebook.com/sharer/sharer.php?u={url}")),
                    "reddit" => ("Reddit", icons::reddit().into(), format!("https://www.reddit.com/submit?url={url}&title={words}")),
                    "bluesky" => ("Bluesky", icons::bluesky().into(), format!("https://bsky.app/intent/compose?text={words}%20{url}")),
                    _ => return None,
                };
                let body = part("a", "ot-po-to").set("href", to).set("target", "_blank").set("rel", "noopener noreferrer").on("click", act(Deed::Tell(name.trim().to_string())));
                Some(body.add(sign("", icon)).add(part("span", "").say(label)))
            })
            .collect();
        let grid = (!all.is_empty()).then(|| part("div", "ot-po-tos").all(all));
        part("div", "ot-po-kind").add(part("div", "ot-po-line").add(address).add(copy)).all(grid)
    }

    pub fn feedback<N>(&mut self, placeholder: Option<String>) -> Part<N> {
        self.want("feedback");
        self.want("btn");
        self.want("field");
        if self.mood.sent {
            let words = self.say.say(Word::Thanks);
            return self.state("good", &words, false).key("thanks");
        }
        let score = self.mood.score;
        let stars = (1..=5).map(|at| {
            press("ot-po-star", Deed::Star(at))
                .set("aria-label", self.say.count(Word::Stars, at, 5))
                .set("aria-pressed", (at == score).to_string())
                .when(at <= score, "data-on", "")
                .when(at == 1, "autofocus", "")
                .add(Kid::Draw(STAR.into()))
        });
        let ready = score > 0 || !self.kit.text(self.mood).trim().is_empty();
        let words = part("textarea", "ot-po-in ot-po-area")
            .set("id", format!("{}-field", self.kit.id))
            .set("rows", "3")
            .set("form", "")
            .set("aria-label", self.say.say(Word::Tell))
            .set("placeholder", placeholder.unwrap_or_else(|| self.say.say(Word::Tell)))
            .on("input", act(Deed::Type))
            .on("keydown", act(Deed::Enter));
        let send = press("ot-po-btn", Deed::Send).set("data-main", "").when(!ready, "aria-disabled", "true").say(self.say.say(Word::Send));
        let more = part("div", "ot-po-more").when(ready, "data-on", "").when(!ready, "inert", "").add(part("div", "").add(words).add(send));
        part("div", "ot-po-kind").key("ask").add(part("div", "ot-po-stars").set("role", "group").set("aria-label", self.say.say(Word::Stars).replace("{n}", "1\u{2013}5")).all(stars)).add(more)
    }

    pub fn rename<N>(&mut self, placeholder: Option<String>) -> Part<N> {
        self.want("btn");
        let link = self.kit.kind == Kind::Link;
        let good = self.kit.saveable(self.mood);
        let name = self.say.say(if link { Word::Link } else { Word::Save });
        let field = self.field(&name, placeholder.or_else(|| link.then(|| "https://".to_string()))).set("autofocus", "");
        let save = self.shuts(press("ot-po-btn", Deed::Save), good).set("data-main", "").say(self.say.say(Word::Save));
        let wrong = self.wrong(if link { Word::Unsafe } else { Word::Empty });
        let body = part("div", "ot-po-kind").add(field).all(wrong);
        if !link {
            return body.add(self.pair(save));
        }
        self.want("link");
        let given = address(&self.kit.given);
        let open = given.clone().map(|to| part("a", "ot-po-ib").set("href", to).set("target", "_blank").set("rel", "noopener noreferrer").set("aria-label", self.say.say(Word::Open)).add(draw(icons::external_link())));
        let drop = given.is_some().then(|| self.shuts(press("ot-po-ib", Deed::Drop), true).set("data-bad", "").set("aria-label", self.say.say(Word::Remove)).add(draw(icons::link_off())));
        body.add(part("div", "ot-po-pair").add(part("span", "ot-po-tools").all(open).all(drop)).add(save))
    }

    pub fn calc<N>(&mut self) -> Part<N> {
        self.want("calc");
        let text = self.kit.text(self.mood);
        let shown = |text: &str| text.replace('*', "\u{d7}").replace('/', "\u{f7}").replace('-', "\u{2212}");
        let sum = picks::sum(&text).filter(|_| picks::is_sum(&text)).map(|value| format!("= {}", shown(&super::live::write(value))));
        let field = part("input", "ot-po-sum")
            .set("id", format!("{}-field", self.kit.id))
            .set("type", "text")
            .set("inputmode", "none")
            .set("form", "")
            .set("autofocus", "")
            .set("autocomplete", "off")
            .set("placeholder", "0")
            .set("aria-label", self.say.say(Word::Result))
            .set("value", text)
            .on("input", act(Deed::Type))
            .on("keydown", act(Deed::Enter));
        let keys = KEYS.iter().map(|(label, sign, look)| {
            let name = match sign {
                'c' => Some(Word::Clear),
                '<' => Some(Word::Remove),
                _ => None,
            };
            press("ot-po-key", Deed::Press(*sign)).put("data-look", (!look.is_empty()).then(|| (*look).to_string())).put("aria-label", name.map(|word| self.say.say(word))).say(*label)
        });
        part("div", "ot-po-kind").add(part("div", "ot-po-screen").add(field).add(part("output", "").set("aria-live", "polite").say(sum.unwrap_or_else(|| "\u{a0}".into())))).add(part("div", "ot-po-pad").all(keys))
    }

    pub fn picks<N>(&mut self, look: &'static str) -> Part<N> {
        self.want("picks");
        let chosen = self.kit.picked(self.mood);
        let colors = look == "colors";
        let first = chosen.first().and_then(|name| self.kit.options.iter().position(|one| one == name)).unwrap_or(0);
        let all: Vec<Part<N>> = self
            .kit
            .options
            .iter()
            .enumerate()
            .filter_map(|(at, name)| {
                let on = chosen.contains(name);
                let button = self.shuts(press("ot-po-one", Deed::Pick(name.clone())), true).set("aria-pressed", on.to_string()).set("aria-label", name.clone()).when(at == first, "autofocus", "");
                Some(if colors {
                    let code = if name.starts_with('#') { name.clone() } else { crate::kit::many_css::hex(hue(Color::from(name.as_str()))).to_string() };
                    button.add(draw(picks::swatch(&code)?))
                } else {
                    button.say(name.clone())
                })
            })
            .collect();
        part("div", "ot-po-picks").set("data-look", look).set("role", "group").set("aria-label", self.say.say(Word::Search)).all(all)
    }

    pub fn emojis<N>(&mut self) -> Part<N> {
        self.want("picks");
        let typed = self.kit.text(self.mood);
        let found = picks::sift(picks::emoji(), &typed);
        let mut groups: Vec<(String, Vec<Part<N>>)> = Vec::new();
        for one in found {
            let group = one.group.clone().unwrap_or_default();
            let made = self.shuts(press("ot-po-one", Deed::Pick(one.value.clone())), true).set("aria-label", one.hint.clone().unwrap_or_default()).say(one.text);
            match groups.last_mut().filter(|(name, _)| *name == group) {
                Some((_, all)) => all.push(made),
                None => groups.push((group, vec![made])),
            }
        }
        let name = self.say.say(Word::Search);
        let field = self.field(&name, Some(name.clone())).set("autofocus", "");
        let none = groups.is_empty().then(|| part("p", "ot-po-none").say(self.say.say(Word::Nothing)));
        let all = groups.into_iter().map(|(name, all)| part("section", "").key(name.clone()).set("aria-label", name.clone()).add(part("p", "ot-po-group").say(name)).add(part("div", "ot-po-picks").set("data-look", "emojis").all(all)));
        part("div", "ot-po-kind").add(field).add(part("div", "ot-po-scroll").key(typed).all(all)).all(none)
    }

    pub fn filter<N>(&mut self) -> Part<N> {
        self.want("filter");
        self.want("btn");
        let typed = self.kit.text(self.mood).trim().to_lowercase();
        let chosen = self.kit.picked(self.mood);
        let long = self.kit.options.len() > 7;
        let name = self.say.say(Word::Search);
        let field = long.then(|| self.field(&name, Some(name.clone())).set("autofocus", ""));
        let all: Vec<Part<N>> = self
            .kit
            .options
            .iter()
            .filter(|one| one.to_lowercase().contains(&typed))
            .map(|one| {
                let on = chosen.contains(one);
                part("button", "ot-po-tick").key(one.clone()).set("type", "button").set("role", "checkbox").set("aria-checked", on.to_string()).on("click", act(Deed::Tick(one.clone()))).add(sign("ot-po-box", icons::check())).add(part("span", "").say(one.clone()))
            })
            .collect();
        let none = all.is_empty().then(|| part("p", "ot-po-none").say(self.say.say(Word::Nothing)));
        let count = part("span", "ot-po-tally").set("aria-live", "polite").say(self.say.count(Word::Chosen, chosen.len(), 0));
        let reset = press("ot-po-btn", Deed::Reset).set("data-quiet", "").when(chosen.is_empty(), "disabled", "").say(self.say.say(Word::Reset));
        let apply = self.shuts(press("ot-po-btn", Deed::Apply), true).set("data-main", "").say(self.say.say(Word::Apply));
        part("div", "ot-po-kind").all(field).add(part("div", "ot-po-scroll").set("role", "group").set("aria-label", name).all(all).all(none)).add(part("div", "ot-po-pair").set("data-wide", "").add(count).add(part("span", "").add(reset).add(apply)))
    }

    pub fn columns<N>(&mut self) -> Part<N> {
        self.want("columns");
        self.want("switch");
        self.want("btn");
        let (order, chosen) = (self.kit.order(self.mood), self.kit.picked(self.mood));
        let last = order.len().saturating_sub(1);
        let id = &self.kit.id;
        let all: Vec<Part<N>> = order
            .iter()
            .enumerate()
            .map(|(at, one)| {
                let on = chosen.contains(one);
                let only = on && chosen.len() == 1;
                let step = |name: &str, way: i32, word: Word, icon: Visual, off: bool| {
                    press("ot-po-ib", Deed::Shift(at, way)).set("id", format!("{id}-{name}-{at}")).set("aria-label", format!("{}: {one}", self.say.say(word))).when(off, "aria-disabled", "true").add(draw(icon))
                };
                part("div", "ot-po-col")
                    .key(one.clone())
                    .when(!on, "data-off", "")
                    .add(part("span", "ot-po-name").say(one.clone()))
                    .add(step("up", -1, Word::Up, icons::chevron_up().into(), at == 0))
                    .add(step("down", 1, Word::Down, icons::chevron_down().into(), at == last))
                    .add(part("button", "ot-po-switch").set("type", "button").set("role", "switch").set("aria-checked", on.to_string()).set("aria-label", one.clone()).when(only, "disabled", "").on("click", act(Deed::Tick(one.clone()))).add(part("i", "")))
            })
            .collect();
        let tally = part("span", "ot-po-tally").say(self.say.count(Word::Step, chosen.len(), order.len()));
        part("div", "ot-po-kind").add(part("div", "ot-po-scroll").all(all)).add(part("div", "ot-po-pair").set("data-wide", "").add(tally).add(press("ot-po-btn", Deed::Reset).set("data-quiet", "").say(self.say.say(Word::Reset))))
    }

    pub fn slots<N>(&mut self) -> Part<N> {
        self.want("slots");
        let day = self.mood.day.min(self.kit.days.len().saturating_sub(1));
        let chosen = self.kit.picked(self.mood);
        let days = self.kit.days.iter().enumerate().map(|(at, (name, times))| {
            let (word, number) = name.split_once(' ').unwrap_or((name, ""));
            press("ot-po-day", Deed::Day(at)).set("aria-pressed", (at == day).to_string()).when(times.is_empty(), "disabled", "").add(part("span", "").say(word)).add(part("b", "").say(number)).add(part("i", "").set("aria-hidden", "true").set("data-n", times.len().min(3).to_string()))
        });
        let times: Vec<Part<N>> = self.kit.days.get(day).map(|(name, times)| (name.clone(), times.clone())).into_iter().flat_map(|(name, times)| times.into_iter().map(move |time| (format!("{name} {time}"), time))).map(|(whole, time)| {
            let on = chosen.contains(&whole);
            self.shuts(press("ot-po-time", Deed::Pick(whole.clone())), true).set("aria-pressed", on.to_string()).set("aria-label", whole).say(time)
        }).collect();
        let none = times.is_empty().then(|| part("p", "ot-po-none").say(self.say.say(Word::Nothing)));
        part("div", "ot-po-kind").add(part("div", "ot-po-days").set("role", "group").set("aria-label", self.say.say(Word::Open)).all(days)).add(part("div", "ot-po-times").key(format!("day-{day}")).all(times)).all(none)
    }

    pub fn turned<N>(&mut self, page: &PopPage) -> Part<N> {
        self.want("head");
        self.want("pages");
        let id = &self.kit.id;
        let back = press("ot-po-ib ot-po-back", Deed::Page(None)).set("id", format!("{id}-back")).set("aria-label", self.say.say(Word::Back)).add(draw(icons::chevron_left()));
        let words = part("div", "ot-po-words").add(part("p", "ot-po-title").set("id", format!("{id}-title")).say(page.title.clone())).all(page.text.clone().map(|text| part("p", "ot-po-text").say(text)));
        part("div", "ot-po-h").set("data-rich", "").key(format!("head-{}", page.id)).add(back).add(words)
    }

    pub fn leaf<N>(&mut self, name: &str, rows: &[PopRow]) -> Part<N> {
        self.want("pages");
        let moved = self.mood.back || self.mood.page.is_some();
        let rows = self.rows(rows);
        rows.key(format!("leaf-{name}")).when(moved, "data-go", if self.mood.back { "back" } else { "on" })
    }

    pub fn rows<N>(&mut self, rows: &[PopRow]) -> Part<N> {
        self.want("rows");
        part("div", "ot-po-rows").all(rows.iter().map(|row| self.row(row)).collect::<Vec<_>>())
    }

    fn row<N>(&mut self, row: &PopRow) -> Part<N> {
        if row.heading {
            return part("p", "ot-po-group").say(row.title.clone());
        }
        let name = row.name();
        let held = self.kit.held(self.mood, &name).or_else(|| row.hold.clone());
        let tint = row.color.map(|color| self.hue(color));
        let lead = if let Some(src) = &row.image {
            self.want("faces");
            picture("ot-po-pic", src)
        } else if let Some(person) = &row.person {
            self.want("faces");
            let tone = self.hue(Color::from_text(person));
            Some(part("span", "ot-po-face").set("aria-hidden", "true").set("data-hue", tone).say(initials(person)))
        } else {
            row.icon.clone().map(|icon| match row.color {
                Some(color) => self.tile(icon, Some(color)),
                None => sign("ot-po-ico", icon),
            })
        };
        let words = part("span", "ot-po-words").add(part("span", "ot-po-name").say(row.title.clone())).all(row.off.clone().or_else(|| row.text.clone()).map(|text| part("span", "ot-po-sub").say(text)));
        let mut tail: Vec<Part<N>> = Vec::new();
        if let Some(badge) = &row.badge {
            tail.push(part("span", "ot-po-flag").put("data-hue", tint.map(Into::into)).say(badge.clone()));
        }
        if let Some(value) = &row.value {
            tail.push(part("span", "ot-po-value").say(value.clone()));
        }
        if let Some(keys) = &row.keys {
            tail.push(part("kbd", "ot-po-kbd").say(keys.clone()));
        }
        let base = |tag: &'static str| part(tag, "ot-po-row").when(row.danger, "data-bad", "").when(row.strong, "data-strong", "").when(row.off.is_some(), "data-off", "");
        let link = row.href.as_deref().and_then(address).filter(|_| row.off.is_none());
        let shell = match (&held, link) {
            (Some(Hold::Switch(on)), _) => {
                self.want("switch");
                tail.push(part("span", "ot-po-switch").set("aria-hidden", "true").add(part("i", "")));
                base("button").set("type", "button").set("role", "switch").set("aria-checked", on.to_string()).when(row.off.is_some(), "disabled", "").on("click", act(Deed::Row(name)))
            }
            (Some(Hold::Slide(now, min, max)), _) => {
                self.want("slide");
                let share = if max > min { (now - min) / (max - min) * 100.0 } else { 0.0 };
                let bar = format!("<svg viewBox=\"0 0 100 1\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"{:.2}\" height=\"1\"/></svg>", share.clamp(0.0, 100.0));
                let input = part("input", "").set("type", "range").set("form", "").set("min", super::live::write(*min)).set("max", super::live::write(*max)).set("step", if max - min > 10.0 { "1" } else { "any" }).set("value", super::live::write(*now)).set("aria-label", row.title.clone()).when(row.off.is_some(), "disabled", "").on("input", act(Deed::Slide(name)));
                let top = part("span", "ot-po-top").add(part("span", "ot-po-name").say(row.title.clone())).add(part("span", "ot-po-value").say(row.value.clone().unwrap_or_else(|| super::live::write(now.round()))));
                return base("div").set("data-tall", "").all(lead).add(part("span", "ot-po-words").add(top).add(part("span", "ot-po-slide").add(Kid::Draw(bar)).add(input)));
            }
            (Some(Hold::Count(now, min, max)), _) => {
                self.want("count");
                let step = |way: i32, word: Word, icon: Visual, off: bool| press("ot-po-ib", Deed::Count(name.clone(), way)).set("aria-label", format!("{}: {}", self.say.say(word), row.title)).when(off, "aria-disabled", "true").add(draw(icon));
                let count = part("span", "ot-po-count").add(step(-1, Word::Less, icons::minus().into(), now <= min)).add(part("output", "").set("aria-live", "polite").say(super::live::write(*now))).add(step(1, Word::More, icons::plus().into(), now >= max));
                return base("div").all(lead).add(words).all(tail).add(count);
            }
            (None, _) if row.page.is_some() => {
                let to = row.page.clone().unwrap_or_default();
                tail.push(sign("ot-po-on-to", icons::chevron_right()));
                base("button").set("type", "button").set("id", format!("{}-to-{to}", self.kit.id)).when(row.off.is_some(), "disabled", "").on("click", act(Deed::Page(Some(to))))
            }
            (None, Some(href)) => base("a").set("href", href),
            (None, None) if row.run.is_some() || (self.kit.onrow.is_some() && !row.strong) => {
                let button = base("button").set("type", "button").when(row.off.is_some(), "disabled", "").on("click", act(Deed::Row(name)));
                self.shuts(button, !row.stays)
            }
            (None, None) => base("div"),
        };
        shell.all(lead).add(words).all(tail)
    }

    pub fn tour<N>(&mut self, steps: &[PopStep]) -> Vec<Part<N>> {
        self.want("tour");
        self.want("btn");
        let at = self.kit.step(self.mood);
        let Some(step) = steps.get(at) else { return Vec::new() };
        let last = at + 1 >= steps.len();
        let id = self.kit.id.clone();
        let picture = step.image.as_deref().and_then(|src| picture("ot-po-shot", src));
        let tile = step.icon.clone().map(|icon| self.tile(icon, None));
        let words = part("div", "ot-po-tell")
            .key(format!("step-{at}"))
            .when(self.mood.back, "data-back", "")
            .set("aria-live", "polite")
            .all(picture)
            .all(tile)
            .add(part("p", "ot-po-title").set("id", format!("{id}-title")).say(step.title.clone()))
            .all(step.text.clone().map(|text| part("p", "ot-po-text").say(text)));
        let dots = steps.iter().enumerate().map(|(one, step)| press("ot-po-dot", Deed::Goto(one)).set("aria-label", format!("{} {}", self.say.count(Word::Step, one + 1, steps.len()), step.title)).when(one == at, "aria-current", "step").when(one < at, "data-past", ""));
        let back = (at > 0).then(|| press("ot-po-btn", Deed::Turn(-1)).set("data-quiet", "").say(self.say.say(Word::Back)));
        let next = self.shuts(press("ot-po-btn", Deed::Turn(1)), last).set("id", format!("{id}-go")).set("data-main", "").set("autofocus", "").say(step.next.clone().unwrap_or_else(|| self.say.say(if last { Word::Done } else { Word::Next })));
        let skip = (!last).then(|| self.shuts(press("ot-po-skip", Deed::Quit("skipped")), true).say(self.say.say(Word::Skip)));
        let count = part("span", "ot-po-tally").say(self.say.count(Word::Step, at + 1, steps.len()));
        vec![
            part("div", "ot-po-meta").add(count).all(skip),
            words,
            part("div", "ot-po-pair").set("data-wide", "").add(part("span", "ot-po-dots").all(dots)).add(part("span", "").all(back).add(next)),
        ]
    }
}
