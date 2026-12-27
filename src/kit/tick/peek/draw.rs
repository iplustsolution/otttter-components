use super::card::{goes, short, Kind, Peek};
use super::scene;
use super::words::say;
use crate::kit::card::art;
use crate::kit::color::math::{parse, Rgba};
use crate::kit::ink;
use crate::kit::many_css::hue;
use crate::kit::tick::{part, sign, Act, Kid, Part};
use crate::kit::when::{read, tongue};
use crate::look::initials;
use crate::{icons, Color, Visual};

pub fn tint(seed: &str) -> &'static str {
    hue(Color::from_text(seed))
}

fn bit<N>(class: &str, text: impl Into<String>) -> Part<N> {
    part("span", class).say(text)
}

fn icon<N>(visual: impl Into<Visual>) -> Part<N> {
    sign("ot-hc-i", visual)
}

fn drawn<N>(class: &str, svg: String) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::Draw(svg))
}

fn face<N>(class: &str, name: &str, src: Option<&String>) -> Part<N> {
    lettered(class, name, initials(name), src)
}

fn lettered<N>(class: &str, name: &str, letters: String, src: Option<&String>) -> Part<N> {
    let face = part("span", format!("ot-hc-face {class}")).set("data-hue", tint(name)).set("aria-hidden", "true").say(letters);
    match src {
        Some(src) => face.add(part("img", "").set("src", src.clone()).set("alt", "").set("loading", "lazy").set("decoding", "async")),
        None => face,
    }
}

pub struct Draw<'a> {
    pub one: &'a Peek,
    pub lang: Option<&'a str>,
    pub hears: bool,
}

impl Draw<'_> {
    fn say(&self, key: &str) -> &'static str {
        say(self.lang, key)
    }

    fn some(text: &Option<String>) -> Option<&str> {
        text.as_deref().map(str::trim).filter(|text| !text.is_empty())
    }

    fn name<N>(&self) -> Part<N> {
        let words = match self.one.href.as_deref().and_then(goes) {
            Some(href) => part("a", "ot-hc-to ot-hc-cut").set("href", href).say(self.one.title.clone()),
            None => bit("ot-hc-cut", self.one.title.clone()),
        };
        let name = part("span", "ot-hc-name").add(words);
        if self.one.verified {
            name.add(sign("ot-hc-seal", icons::badge_check())).add(bit("sr-only", self.say("known")))
        } else {
            name
        }
    }

    fn text<N>(&self) -> Option<Part<N>> {
        Self::some(&self.one.text).map(|text| bit("ot-hc-text", text))
    }

    fn act<N>(&self, icon: Option<(Visual, Visual)>, off: &'static str, on: &'static str, leave: Option<&'static str>) -> Option<Part<N>> {
        let (first, second) = self.one.act.as_ref()?;
        let pick = |own: &String, key| if own.is_empty() { self.say(key).to_string() } else { own.clone() };
        let (first, second) = (pick(first, off), pick(second, on));
        let (before, after) = match icon {
            Some((before, after)) => (Some(before), after),
            None => (None, Visual::from(icons::check())),
        };
        let input = part("input", "ot-hc-tick").set("type", "checkbox").set("aria-label", format!("{first} {}", self.one.title)).when(self.one.acted, "checked", "");
        let input = if self.hears { input.on("change", Act::Flip) } else { input };
        let mut done = part("span", "ot-hc-on").add(sign("ot-hc-i", after)).add(bit("ot-hc-stay", second));
        if let Some(leave) = leave {
            done = done.set("data-leave", "").add(bit("ot-hc-leave", self.say(leave)));
        }
        Some(part("label", "ot-hc-act").add(input).add(part("span", "ot-hc-off").all(before.map(|visual| sign("ot-hc-i", visual))).say(first)).add(done))
    }

    fn mini<N>(&self, visual: impl Into<Visual>, text: impl Into<String>) -> Part<N> {
        part("span", "ot-hc-m").add(icon(visual)).add(bit("ot-hc-cut", text))
    }

    fn meta<N>(&self, all: Vec<Option<Part<N>>>) -> Option<Part<N>> {
        let all: Vec<Part<N>> = all.into_iter().flatten().collect();
        (!all.is_empty()).then(|| part("span", "ot-hc-meta").all(all))
    }

    fn tags<N>(&self) -> Option<Part<N>> {
        (!self.one.tags.is_empty()).then(|| part("span", "ot-hc-tags").all(self.one.tags.iter().take(5).map(|tag| bit("ot-hc-tag", tag).set("data-hue", tint(tag)))))
    }

    fn grid<N>(&self) -> Option<Part<N>> {
        (!self.one.facts.0.is_empty()).then(|| part("span", "ot-hc-facts").all(self.one.facts.0.iter().take(8).map(|(name, value)| part("span", "ot-hc-fact").add(bit("ot-hc-dim", name)).add(bit("ot-hc-cut ot-hc-ink", value)))))
    }

    fn rows<N>(&self) -> Option<Part<N>> {
        (!self.one.items.0.is_empty()).then(|| part("span", "ot-hc-rows").all(self.one.items.0.iter().take(8).map(|(name, value)| part("span", "ot-hc-line").add(bit("ot-hc-cut", name)).add(bit("ot-hc-ink ot-hc-num", value)))))
    }

    fn crowd<N>(&self, text: Option<String>) -> Option<Part<N>> {
        let people = &self.one.people.0;
        if people.is_empty() && text.is_none() {
            return None;
        }
        let row = part("span", "ot-hc-crowd").all((!people.is_empty()).then(|| part("span", "ot-hc-pile").all(people.iter().take(4).map(|one| lettered("ot-hc-tiny", &one.name, initials(&one.name).chars().take(1).collect(), one.src.as_ref())))));
        let said = text.unwrap_or_else(|| {
            let first = people[0].name.clone();
            let more = self.one.more_people.unwrap_or(0.0).clamp(0.0, 1e9) as usize + people.len() - 1;
            if more == 0 { first } else { format!("{first} {}", self.say("and_more").replace("{n}", &short(more as f64))) }
        });
        Some(row.add(bit("ot-hc-cut", said)))
    }

    fn foot<N>(&self, own: Option<Part<N>>) -> Option<Part<N>> {
        let link = self.one.link.as_ref().and_then(|(text, href)| goes(href).map(|href| part("a", "ot-hc-link").set("href", href).say(text.clone()).add(icon(icons::arrow_right()))));
        if own.is_none() && link.is_none() {
            return None;
        }
        Some(part("span", "ot-hc-foot").all(own).all(link))
    }

    fn picture<N>(&self, class: &str) -> Option<Part<N>> {
        let src = Self::some(&self.one.picture)?;
        Some(part("span", format!("ot-hc-pic {class}")).set("data-hue", self.hue()).add(part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async")))
    }

    fn hue(&self) -> &'static str {
        self.one.color.map_or_else(|| if self.one.kind == Kind::Product { "stone" } else { tint(&self.one.title) }, hue)
    }

    fn change<N>(&self) -> Option<Part<N>> {
        let change = self.one.change?;
        let (way, visual) = if change > 0.0 { ("up", icons::trending_up()) } else if change < 0.0 { ("down", icons::trending_down()) } else { ("flat", icons::arrow_right()) };
        Some(part("span", "ot-hc-change").set("data-way", way).add(icon(visual)).say(format!("{}{}%", if change > 0.0 { "+" } else if change < 0.0 { "\u{2212}" } else { "" }, crate::value::number(change.abs()))))
    }

    fn chart<N>(&self, hue: &str) -> Option<Part<N>> {
        let points = &self.one.points.0;
        let (area, _) = scene::spark(points, true)?;
        let (line, (x, y)) = scene::spark(points, false)?;
        Some(
            part("span", "ot-hc-chart")
                .set("data-hue", hue)
                .set("aria-hidden", "true")
                .add(Kid::Draw(format!("<svg class=\"ot-hc-area\" viewBox=\"0 0 288 64\" aria-hidden=\"true\"><path d=\"{area}\"/></svg>")))
                .add(Kid::Draw(format!("<svg class=\"ot-hc-spark\" viewBox=\"-4 -4 296 72\" aria-hidden=\"true\"><path d=\"{line}\"/><circle class=\"ot-hc-ping\" cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"3.5\"/><circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"3.5\"/></svg>"))),
        )
    }

    fn stars<N>(&self) -> Option<Part<N>> {
        let rating = self.one.rating?.clamp(0.0, 5.0);
        let row: String = (0..5).map(|at| format!("<path transform=\"translate({} 0)\" d=\"M8 1.6l1.95 4.05 4.45.6-3.25 3.1.8 4.4L8 11.6l-3.95 2.15.8-4.4L1.6 6.25l4.45-.6z\"/>", at * 16)).collect();
        let svg = format!("<svg viewBox=\"0 0 80 16\" width=\"80\" height=\"16\" aria-hidden=\"true\"><g opacity=\".22\">{row}</g><svg width=\"{:.1}\" height=\"16\" class=\"ot-hc-gold\" aria-hidden=\"true\">{row}</svg></svg>", rating * 16.0);
        let words = part("span", "ot-hc-num ot-hc-ink").say(format!("{rating:.1}")).all(self.one.reviews.map(|count| bit("ot-hc-dim", format!(" ({} {})", short(count), self.say("reviews")))));
        Some(part("span", "ot-hc-rate").add(drawn("ot-hc-stars", svg)).add(words))
    }

    pub fn whole<N>(&self) -> Part<N> {
        let one = self.one;
        let root = part("span", "ot-hc-in").set("data-kind", format!("{:?}", one.kind).to_lowercase());
        match one.kind {
            Kind::Plain => root.add(self.name()).all(self.text()).all(self.grid()).all(self.foot(None)),
            Kind::Person => self.person(root),
            Kind::Company => self.company(root),
            Kind::Repo => self.repo(root),
            Kind::Issue => self.issue(root),
            Kind::Link => self.page(root),
            Kind::Product => self.product(root),
            Kind::Place => self.place(root),
            Kind::Event => self.event(root),
            Kind::File => self.file(root),
            Kind::Term => self.term(root),
            Kind::Convert => self.convert(root),
            Kind::Stock => self.stock(root),
            Kind::Weather => self.weather(root),
            Kind::Metric => self.metric(root),
            Kind::Commit => self.commit(root),
            Kind::Song => self.song(root),
            Kind::Day => self.day(root),
            Kind::Swatch => self.swatch(root),
            Kind::Code => self.code(root),
            Kind::Note => self.note(root),
        }
    }

    fn state<N>(&self) -> Option<Part<N>> {
        let state = Self::some(&self.one.status)?;
        let known = ["online", "away", "busy", "offline"].into_iter().find(|known| *known == state.to_lowercase());
        let text = Self::some(&self.one.status_text).map(str::to_string).unwrap_or_else(|| known.map_or_else(|| state.to_string(), |known| self.say(known).to_string()));
        Some(part("span", "ot-hc-m").add(part("span", "ot-hc-dot").set("data-state", known.unwrap_or("away")).set("aria-hidden", "true")).add(bit("ot-hc-cut", text)))
    }

    fn person<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let cover = Self::some(&one.cover).map(|cover| {
            let band = part("span", "ot-hc-band").set("data-hue", self.hue()).set("aria-hidden", "true");
            if art::ARTS.contains(&cover) {
                band.add(Kid::Draw(art::art(cover, &one.title, Some(self.hue()))))
            } else {
                band.add(part("img", "").set("src", cover).set("alt", "").set("loading", "lazy").set("decoding", "async"))
            }
        });
        let known = Self::some(&one.status).map(str::to_lowercase).filter(|state| ["online", "away", "busy", "offline"].contains(&state.as_str()));
        let face = part("span", "ot-hc-who").add(face("ot-hc-big", &one.title, one.picture.as_ref())).all(known.map(|state| part("span", "ot-hc-dot").set("data-state", state).set("aria-hidden", "true")));
        let handle = Self::some(&one.handle).map(|handle| if handle.starts_with('@') { handle.to_string() } else { format!("@{handle}") });
        let under: Vec<String> = handle.into_iter().chain(one.pronouns.clone()).collect();
        let job = match (Self::some(&one.role), Self::some(&one.company)) {
            (Some(role), Some(company)) => Some(format!("{role}, {company}")),
            (Some(only), None) | (None, Some(only)) => Some(only.to_string()),
            _ => None,
        };
        let names = part("span", "ot-hc-names").add(self.name()).all((!under.is_empty()).then(|| bit("ot-hc-dim ot-hc-cut", under.join(" \u{b7} "))));
        let count = |value: Option<f64>, key: &str| value.map(|value| part("span", "ot-hc-count").add(bit("ot-hc-ink ot-hc-num", short(value))).add(bit("ot-hc-dim", self.say(key))));
        let counts: Vec<Part<N>> = [count(one.followers, "followers"), count(one.following, "following").map(|part| part.set("data-low", ""))].into_iter().flatten().collect();
        let follow = self.act(None, "follow", "following", Some("unfollow"));
        let covered = cover.is_some();
        root.all(cover)
            .when(covered, "data-cover", "")
            .add(part("span", "ot-hc-top").add(face).all(follow))
            .add(names)
            .all(job.map(|job| bit("ot-hc-job", job)))
            .all(self.text())
            .all(self.meta(vec![
                self.state(),
                Self::some(&one.location).map(|place| self.mini(icons::map_pin(), place)),
                Self::some(&one.local_time).map(|time| self.mini(icons::clock(), time)),
            ]))
            .all(self.tags())
            .all(self.grid())
            .all((!counts.is_empty()).then(|| part("span", "ot-hc-counts").all(counts)))
            .all((!one.people.0.is_empty()).then(|| self.crowd(None)).flatten())
            .all(self.foot(None))
    }

    fn tile<N>(&self, class: &str) -> Part<N> {
        let tile = part("span", format!("ot-hc-tile {class}")).set("data-hue", self.hue()).set("aria-hidden", "true");
        match &self.one.logo {
            Some(logo) => tile.add(Kid::from(logo.clone())),
            None => tile.say(self.one.title.trim_start_matches(|c: char| !c.is_alphanumeric()).chars().next().map(|letter| letter.to_uppercase().to_string()).unwrap_or_default()),
        }
    }

    fn company<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        root.add(
            part("span", "ot-hc-row")
                .add(self.tile(""))
                .add(part("span", "ot-hc-names ot-hc-grow").add(self.name()).all(Self::some(&one.site).map(|site| bit("ot-hc-dim ot-hc-cut", site))))
                .all(self.act(None, "follow", "following", Some("unfollow"))),
        )
        .all(self.text())
        .all(self.grid())
        .all(self.tags())
        .all(self.crowd(None).filter(|_| !one.people.0.is_empty()))
        .all(self.foot(None))
    }

    fn repo<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let name = match one.title.split_once('/') {
            Some((owner, name)) => part("span", "ot-hc-name").add(bit("ot-hc-cut", "").say(format!("{owner} / ")).add(match one.href.as_deref().and_then(goes) {
                Some(href) => part("a", "ot-hc-to ot-hc-strong").set("href", href).say(name),
                None => bit("ot-hc-strong", name),
            })),
            None => self.name(),
        };
        let levels: Vec<(&String, f64)> = one.languages.0.iter().map(|(name, share)| (name, *share)).filter(|(_, share)| share.is_finite() && *share > 0.0).take(12).collect();
        let all = levels.iter().map(|(_, share)| share.min(1e12)).sum::<f64>().max(1e-9);
        let bar = (!levels.is_empty()).then(|| {
            let mut at = 0.0;
            let mut svg = String::from("<svg viewBox=\"0 0 288 6\" preserveAspectRatio=\"none\" aria-hidden=\"true\">");
            for (name, share) in &levels {
                let wide = share.min(1e12) / all * 288.0;
                svg.push_str(&format!("<rect x=\"{at:.1}\" width=\"{:.1}\" height=\"6\" fill=\"{}\"/>", (wide - 2.0).max(1.0), scene::language(name)));
                at += wide;
            }
            svg.push_str("</svg>");
            part("span", "ot-hc-langs").add(drawn("ot-hc-bar", svg)).add(part("span", "ot-hc-meta").all(levels.iter().take(3).map(|(name, share)| {
                let dot = format!("<svg viewBox=\"0 0 8 8\" aria-hidden=\"true\"><circle cx=\"4\" cy=\"4\" r=\"4\" fill=\"{}\"/></svg>", scene::language(name));
                part("span", "ot-hc-m").add(drawn("ot-hc-spot", dot)).add(bit("ot-hc-ink", name.as_str())).say(format!("{}%", crate::value::number((share.min(1e12) / all * 1000.0).round() / 10.0)))
            })))
        });
        let icon_of = if one.private { icons::lock() } else { icons::book_open() };
        root.add(
            part("span", "ot-hc-row")
                .add(self.tile("ot-hc-low"))
                .add(part("span", "ot-hc-names ot-hc-grow").add(name).add(part("span", "ot-hc-m").add(icon(icon_of)).add(bit("ot-hc-cut", [Some(self.say(if one.private { "private" } else { "public" })), Self::some(&one.updated)].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ")))))
                .all(self.act(Some((icons::star().into(), icons::star().into())), "star", "starred", None).map(|act| act.set("data-star", ""))),
        )
        .all(self.text())
        .all(self.tags())
        .all(bar)
        .all(self.meta(vec![
            one.stars.map(|count| self.mini(icons::star(), short(count))),
            one.forks.map(|count| self.mini(icons::git_fork(), short(count))),
            one.issues.map(|count| self.mini(icons::circle_dot(), short(count))),
            Self::some(&one.license).map(|name| self.mini(icons::scale(), name)),
        ]))
        .all(self.foot(None))
    }

    fn delta<N>(&self) -> Option<Part<N>> {
        let (plus, minus) = (self.one.added?.max(0.0), self.one.removed.unwrap_or(0.0).max(0.0));
        let green = if plus + minus > 0.0 { (plus / (plus + minus) * 5.0).round() as usize } else { 0 };
        let squares = part("span", "ot-hc-five").set("aria-hidden", "true").all((0..5).map(|at| part("i", "").set("data-way", if plus + minus == 0.0 { "flat" } else if at < green { "up" } else { "down" })));
        Some(part("span", "ot-hc-delta").add(bit("ot-hc-plus", format!("+{}", short(plus)))).add(bit("ot-hc-minus", format!("\u{2212}{}", short(minus)))).add(squares))
    }

    fn issue<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let state = Self::some(&one.state).unwrap_or("open").to_lowercase();
        let pull = one.added.is_some() || one.branch.is_some() || state == "merged";
        let (shade, sign_of) = match state.as_str() {
            "merged" => ("violet", icons::git_merge()),
            "closed" if pull => ("red", icons::git_pull_request_closed()),
            "closed" => ("violet", icons::circle_check()),
            "draft" => ("stone", icons::git_pull_request_draft()),
            _ if pull => ("emerald", icons::git_pull_request()),
            _ => ("emerald", icons::circle_dot()),
        };
        let word = if ["open", "closed", "merged", "draft"].contains(&state.as_str()) { self.say(&state).to_string() } else { one.state.clone().unwrap_or_default() };
        let place = [Self::some(&one.repo).map(str::to_string), Self::some(&one.number).map(|number| format!("#{}", number.trim_start_matches('#')))].into_iter().flatten().collect::<Vec<_>>().join(" ");
        let title = match one.href.as_deref().and_then(goes) {
            Some(href) => part("span", "ot-hc-head").add(part("a", "ot-hc-to").set("href", href).say(one.title.clone())),
            None => bit("ot-hc-head", one.title.clone()),
        };
        root.add(
            part("span", "ot-hc-row ot-hc-wide")
                .add(part("span", "ot-hc-pill").set("data-hue", shade).add(icon(sign_of)).say(word))
                .add(bit("ot-hc-dim ot-hc-cut ot-hc-num", place)),
        )
        .add(title)
        .all(self.text().map(|text| text.set("data-lines", "2")))
        .all(self.tags())
        .all(self.meta(vec![
            Self::some(&one.author).map(|name| part("span", "ot-hc-m").add(face("ot-hc-tiny", name, one.author_picture.as_ref())).add(bit("ot-hc-cut", name))),
            Self::some(&one.date).map(|when| self.mini(icons::clock(), when)),
            one.comments.map(|count| self.mini(icons::message_square(), short(count)).add(bit("sr-only", self.say("comments")))),
        ]))
        .all((one.checks.is_some() || one.added.is_some()).then(|| {
            let checks = one.checks.map(|all| self.mini(icons::circle_check(), format!("{}/{} {}", short(one.passed.unwrap_or(all)), short(all), self.say("passed"))).set("data-good", (one.passed.unwrap_or(all) >= all).to_string()));
            part("span", "ot-hc-row ot-hc-wide ot-hc-split").add(checks.unwrap_or_else(|| part("span", ""))).all(self.delta())
        }))
        .all(self.foot(None))
    }

    fn page<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let picture = self.picture("ot-hc-wide-pic").or_else(|| Self::some(&one.cover).filter(|name| art::ARTS.contains(name)).map(|name| part("span", "ot-hc-pic ot-hc-wide-pic").set("aria-hidden", "true").set("data-hue", self.hue()).add(Kid::Draw(art::art(name, &one.title, Some(self.hue()))))));
        let site = Self::some(&one.site).map(str::to_string).or_else(|| one.href.as_deref().map(|href| href.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").split('/').next().unwrap_or_default().to_string())).filter(|site| !site.is_empty());
        let site = site.map(|site| {
            let tile = part("span", "ot-hc-tile ot-hc-mini").set("data-hue", tint(&site)).set("aria-hidden", "true");
            let tile = match &one.logo {
                Some(logo) => tile.add(Kid::from(logo.clone())),
                None => tile.say(site.chars().next().map(|letter| letter.to_uppercase().to_string()).unwrap_or_default()),
            };
            part("span", "ot-hc-m").add(tile).add(bit("ot-hc-cut", site))
        });
        let title = match one.href.as_deref().and_then(goes) {
            Some(href) => part("span", "ot-hc-head").add(part("a", "ot-hc-to").set("href", href).say(one.title.clone())),
            None => bit("ot-hc-head", one.title.clone()),
        };
        root.all(picture)
            .all(self.meta(vec![site, one.minutes.map(|minutes| self.mini(icons::clock(), self.say("min").replace("{n}", &short(minutes))))]))
            .add(title)
            .all(self.text().map(|text| text.set("data-lines", "3")))
            .all(self.meta(vec![Self::some(&one.author).map(|name| part("span", "ot-hc-m").add(face("ot-hc-tiny", name, one.author_picture.as_ref())).add(bit("ot-hc-cut", name))), Self::some(&one.date).map(|date| self.mini(icons::calendar(), date))]))
            .all(self.foot(self.act(Some((icons::bookmark().into(), icons::bookmark_check().into())), "save", "saved", None)))
    }

    fn product<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let price = Self::some(&one.price).map(|price| part("span", "ot-hc-price").add(bit("ot-hc-ink ot-hc-num", price)).all(Self::some(&one.was).map(|was| part("s", "ot-hc-dim ot-hc-num").say(was))).all(Self::some(&one.badge).map(|badge| bit("ot-hc-pill", badge).set("data-hue", "red"))));
        let colors: Vec<Rgba> = one.colors.iter().filter_map(|color| parse(color)).take(6).collect();
        let dots = (!colors.is_empty()).then(|| {
            let circles: String = colors.iter().enumerate().map(|(at, color)| format!("<circle class=\"ot-hc-ringed\" cx=\"{}\" cy=\"8\" r=\"7\" fill=\"{}\"/>", 8 + at * 20, color.solid().hex())).collect();
            drawn("ot-hc-colors", format!("<svg viewBox=\"0 0 {} 16\" width=\"{}\" height=\"16\" aria-hidden=\"true\">{circles}</svg>", colors.len() * 20 - 4, colors.len() * 20 - 4))
        });
        let stock = Self::some(&one.stock).map(|stock| {
            let gone = ["0", "sold out", "none"].contains(&stock.to_lowercase().as_str());
            let words = if gone { self.say("sold_out").to_string() } else { stock.to_string() };
            part("span", "ot-hc-m").add(part("span", "ot-hc-dot").set("data-state", if gone { "busy" } else { "online" }).set("aria-hidden", "true")).say(words)
        });
        root.all(self.picture("ot-hc-shop"))
            .add(part("span", "ot-hc-row ot-hc-wide").add(self.name()).all(dots))
            .all(self.text().map(|text| text.set("data-lines", "2")))
            .all(self.stars())
            .add(part("span", "ot-hc-row ot-hc-wide").all(price).all(stock))
            .all(self.foot(self.act(Some((icons::heart().into(), icons::heart().into())), "save", "saved", None).map(|act| act.set("data-love", ""))))
    }

    fn place<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let map = part("span", "ot-hc-pic ot-hc-map").set("aria-hidden", "true").add(Kid::Draw(scene::map(&one.title))).add(part("span", "ot-hc-pin-spot").set("data-hue", self.one.color.map_or("red", hue)).add(Kid::Draw(
            "<svg viewBox=\"0 0 28 36\" aria-hidden=\"true\"><path d=\"M14 35C6 25 2 19.500 2 13.500a12 12 0 0 1 24 0C26 19.500 22 25 14 35z\"/><circle cx=\"14\" cy=\"13.500\" r=\"4.500\"/></svg>".into(),
        )));
        let under = [Self::some(&one.role), Self::some(&one.distance)].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ");
        let directions = one.link.is_none().then(|| one.href.as_deref().and_then(goes)).flatten().map(|href| part("a", "ot-hc-link").set("href", href).say(self.say("directions")).add(icon(icons::navigation())));
        let name = part("span", "ot-hc-names").add(part("span", "ot-hc-name").add(bit("ot-hc-cut", one.title.clone()))).all((!under.is_empty()).then(|| bit("ot-hc-dim ot-hc-cut", under)));
        root.add(map).add(name).all(self.stars()).all(self.text()).all(self.meta(vec![Self::some(&one.location).map(|spot| self.mini(icons::map_pin(), spot)), Self::some(&one.hours).map(|hours| self.mini(icons::clock(), hours))])).all(match directions {
            Some(directions) => Some(part("span", "ot-hc-foot").all(self.act(Some((icons::bookmark().into(), icons::bookmark_check().into())), "save", "saved", None)).add(directions)),
            None => self.foot(self.act(Some((icons::bookmark().into(), icons::bookmark_check().into())), "save", "saved", None)),
        })
    }

    fn leaf<N>(&self, text: &str) -> Option<Part<N>> {
        let tongue = tongue(self.lang);
        let date = read(text, None, tongue)?;
        Some(part("span", "ot-hc-leaf").set("aria-hidden", "true").add(bit("ot-hc-month", tongue.short_month(date.month).trim_end_matches('.'))).add(bit("ot-hc-date", date.day.to_string())))
    }

    fn long(&self, text: &str) -> String {
        let tongue = tongue(self.lang);
        read(text, None, tongue).map_or_else(|| text.to_string(), |date| tongue.long(date))
    }

    fn event<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let when = [Self::some(&one.date).map(|date| self.long(date)), Self::some(&one.time).map(str::to_string)].into_iter().flatten().collect::<Vec<_>>();
        root.add(part("span", "ot-hc-row").all(Self::some(&one.date).and_then(|date| self.leaf(date))).add(part("span", "ot-hc-names ot-hc-grow").add(self.name()).all(when.first().map(|when| bit("ot-hc-dim", when.clone())))))
            .all(self.text())
            .all(self.meta(vec![when.get(1).map(|time| self.mini(icons::clock(), time.clone())), Self::some(&one.location).map(|place| self.mini(icons::map_pin(), place))]).map(|meta| meta.set("data-tall", "")))
            .all(self.crowd(None).filter(|_| !one.people.0.is_empty()))
            .all(self.foot(self.act(None, "join", "going", None)))
    }

    fn file<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let ending = one.title.rsplit_once('.').map(|(_, ending)| ending.chars().take(4).collect::<String>().to_uppercase()).unwrap_or_default();
        let preview = match self.picture("ot-hc-wide-pic") {
            Some(picture) => picture,
            None => part("span", "ot-hc-pic ot-hc-desk").set("data-hue", scene::ink_of(&one.title)).set("aria-hidden", "true").add(part("span", "ot-hc-paper").add(Kid::Draw(scene::sheet(&one.title))).all((!ending.is_empty()).then(|| bit("ot-hc-ending", ending)))),
        };
        let size = [Self::some(&one.size), Self::some(&one.updated)].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ");
        root.add(preview)
            .add(part("span", "ot-hc-names").add(self.name()).all((!size.is_empty()).then(|| bit("ot-hc-dim", size))))
            .all(self.text())
            .all(self.meta(vec![Self::some(&one.owner).map(|name| part("span", "ot-hc-m").add(face("ot-hc-tiny", name, one.author_picture.as_ref())).add(bit("ot-hc-cut", name))), one.private.then(|| self.mini(icons::lock(), self.say("private")))]))
            .all(self.grid())
            .all(self.foot(None))
    }

    fn source<N>(&self) -> Option<Part<N>> {
        let source = Self::some(&self.one.source)?;
        Some(match goes(source).filter(|href| href.starts_with("http") || href.starts_with('/') || href.starts_with('#')) {
            Some(href) => part("a", "ot-hc-link ot-hc-source").set("href", href).add(bit("ot-hc-cut", source.trim_start_matches("https://").trim_start_matches("http://"))).add(icon(icons::arrow_up_right())),
            None => self.mini(icons::book_open(), source),
        })
    }

    fn term<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let under: Vec<Part<N>> = [Self::some(&one.phonetic).map(|sound| bit("ot-hc-sound", sound)), Self::some(&one.speech).map(|speech| bit("ot-hc-speech", speech))].into_iter().flatten().collect();
        let senses = (!one.items.0.is_empty()).then(|| {
            part("span", "ot-hc-senses").all(one.items.0.iter().take(4).enumerate().map(|(at, (sense, example))| {
                part("span", "ot-hc-sense").add(bit("ot-hc-dim ot-hc-num", (at + 1).to_string())).add(part("span", "").add(bit("ot-hc-ink", sense)).all((!example.is_empty()).then(|| bit("ot-hc-example", example))))
            }))
        });
        let also = (!one.tags.is_empty()).then(|| part("span", "ot-hc-tags").add(bit("ot-hc-dim", self.say("also"))).all(one.tags.iter().take(4).map(|tag| bit("ot-hc-tag", tag))));
        root.add(part("span", "ot-hc-names").add(bit("ot-hc-entry", one.title.clone())).all((!under.is_empty()).then(|| part("span", "ot-hc-meta").all(under))))
            .all(self.text())
            .all(senses)
            .all(Self::some(&one.example).map(|example| bit("ot-hc-quote", example)))
            .all(also)
            .all(self.source())
            .all(self.foot(None))
    }

    fn convert<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let rows = one.items.0.iter().take(8).enumerate().map(|(at, (value, unit))| part("span", if at == 0 { "ot-hc-sum ot-hc-main-sum" } else { "ot-hc-sum" }).add(bit("ot-hc-ink ot-hc-num", value)).add(bit("ot-hc-dim", unit)));
        root.add(part("span", "ot-hc-row ot-hc-wide").add(bit("ot-hc-dim ot-hc-num", format!("{} =", one.title))).all(self.change()))
            .add(part("span", "ot-hc-sums").all(rows))
            .all(self.chart(self.hue()))
            .all(self.text())
            .all(self.meta(vec![Self::some(&one.updated).map(|when| self.mini(icons::clock(), when)), Self::some(&one.source).map(|source| self.mini(icons::info(), source))]))
            .all(self.foot(None))
    }

    fn stock<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let shade = if one.change.unwrap_or(0.0) < 0.0 { "red" } else { "emerald" };
        root.add(
            part("span", "ot-hc-row")
                .add(self.tile("ot-hc-low"))
                .add(part("span", "ot-hc-names ot-hc-grow").add(self.name()).all(Self::some(&one.company).map(|name| bit("ot-hc-dim ot-hc-cut", name))))
                .all(self.act(None, "follow", "following", None)),
        )
        .add(part("span", "ot-hc-row ot-hc-wide").all(Self::some(&one.price).map(|price| bit("ot-hc-figure", price))).all(self.change()))
        .all(self.chart(shade))
        .all(self.grid())
        .all(self.meta(vec![Self::some(&one.updated).map(|when| self.mini(icons::clock(), when))]))
        .all(self.foot(None))
    }

    fn weather<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let sky = scene::sky(Self::some(&one.state).unwrap_or_default());
        let range = [Self::some(&one.high).map(|high| format!("\u{2191} {high}")), Self::some(&one.low).map(|low| format!("\u{2193} {low}"))].into_iter().flatten().collect::<Vec<_>>().join("  ");
        let top = part("span", "ot-hc-sky")
            .set("data-sky", sky)
            .add(part("span", "ot-hc-names ot-hc-grow").add(bit("ot-hc-cut ot-hc-spot-name", one.title.clone())).all(Self::some(&one.time).map(|time| bit("ot-hc-soft", time))).add(bit("ot-hc-degrees", one.price.clone().unwrap_or_default())))
            .add(part("span", "ot-hc-sun").add(drawn("", scene::weather(sky))).all(Self::some(&one.state).map(|state| bit("", state))).all((!range.is_empty()).then(|| bit("ot-hc-soft ot-hc-num", range))));
        let hours = (!one.items.0.is_empty()).then(|| part("span", "ot-hc-hours").all(one.items.0.iter().take(6).map(|(hour, value)| part("span", "ot-hc-hour").add(bit("ot-hc-dim", hour)).add(bit("ot-hc-ink ot-hc-num", value)))));
        root.add(top).all(hours).all(self.text()).all(self.grid()).all(self.foot(None))
    }

    fn metric<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let progress = one.progress.map(|progress| {
            let done = progress.clamp(0.0, 100.0);
            part("span", "ot-hc-goal")
                .add(part("span", "ot-hc-row ot-hc-wide").add(bit("ot-hc-dim", self.say("target"))).add(bit("ot-hc-ink ot-hc-num", one.target.map_or_else(|| format!("{}%", crate::value::number(done)), |target| format!("{}% \u{b7} {}", crate::value::number(done), short(target))))))
                .add(drawn("ot-hc-track", format!("<svg viewBox=\"0 0 100 6\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"{done:.1}\" height=\"6\"/></svg>")).set("data-hue", self.hue()))
        });
        root.add(bit("ot-hc-dim", one.title.clone()))
            .add(part("span", "ot-hc-row ot-hc-wide").add(bit("ot-hc-figure", one.price.clone().unwrap_or_default())).all(self.change()))
            .all(self.chart(self.hue()))
            .all(progress)
            .all(self.rows())
            .all(self.text())
            .all(self.foot(None))
    }

    fn commit<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let title = match one.href.as_deref().and_then(goes) {
            Some(href) => part("span", "ot-hc-head").add(part("a", "ot-hc-to").set("href", href).say(one.title.clone())),
            None => bit("ot-hc-head", one.title.clone()),
        };
        root.add(
            part("span", "ot-hc-row ot-hc-wide")
                .all(Self::some(&one.hash).map(|hash| part("span", "ot-hc-mono").add(icon(icons::git_commit_horizontal())).add(bit("ot-hc-pick", hash.chars().take(7).collect::<String>()))))
                .all(one.verified.then(|| part("span", "ot-hc-pill").set("data-hue", "emerald").add(icon(icons::shield_check())).say(self.say("known")))),
        )
        .add(title)
        .all(self.text().map(|text| text.set("data-lines", "3")))
        .all(self.meta(vec![
            Self::some(&one.author).map(|name| part("span", "ot-hc-m").add(face("ot-hc-tiny", name, one.author_picture.as_ref())).add(bit("ot-hc-cut ot-hc-ink", name))),
            Self::some(&one.date).map(|when| self.mini(icons::clock(), when)),
            Self::some(&one.branch).map(|branch| self.mini(icons::git_branch(), branch)),
        ]))
        .all((one.files.is_some() || one.added.is_some()).then(|| part("span", "ot-hc-row ot-hc-wide ot-hc-split").add(bit("ot-hc-dim", one.files.map(|files| format!("{} {}", short(files), self.say("files"))).unwrap_or_default())).all(self.delta())))
        .all(self.foot(None))
    }

    fn song<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let cover = part("span", "ot-hc-disc").set("aria-hidden", "true").when(one.playing, "data-playing", "").add(part("i", "ot-hc-vinyl")).add(match self.picture("ot-hc-sleeve") {
            Some(picture) => picture,
            None => part("span", "ot-hc-pic ot-hc-sleeve").set("data-hue", self.hue()).add(Kid::Draw(art::art(Self::some(&one.cover).filter(|name| art::ARTS.contains(name)).unwrap_or("mesh"), &one.title, Some(self.hue())))),
        });
        let bars = one.playing.then(|| part("span", "ot-hc-bars").set("data-hue", self.hue()).set("aria-hidden", "true").all((0..4).map(|_| part("i", ""))));
        let time = one.progress.map(|progress| part("span", "ot-hc-play").set("data-hue", self.hue()).add(drawn("ot-hc-track", format!("<svg viewBox=\"0 0 100 6\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"{:.1}\" height=\"6\"/></svg>", progress.clamp(0.0, 100.0)))).add(part("span", "ot-hc-row ot-hc-wide ot-hc-dim ot-hc-num").add(bit("", one.time.clone().unwrap_or_default())).add(bit("", one.length.clone().unwrap_or_default()))));
        let still = one.progress.is_none().then(|| Self::some(&one.length).map(|length| self.mini(icons::clock(), length))).flatten();
        root.add(
            part("span", "ot-hc-row")
                .add(cover)
                .add(part("span", "ot-hc-names ot-hc-grow").add(part("span", "ot-hc-row ot-hc-tight").add(self.name()).all(bars)).all(Self::some(&one.artist).map(|artist| bit("ot-hc-cut ot-hc-ink", artist))).all(Self::some(&one.album).map(|album| bit("ot-hc-dim ot-hc-cut", album)))),
        )
        .all(time)
        .all(self.text())
        .all(self.meta(vec![still]))
        .all(self.foot(self.act(Some((icons::heart().into(), icons::heart().into())), "save", "saved", None).map(|act| act.set("data-love", ""))))
    }

    fn day<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let tongue = tongue(self.lang);
        let date = read(&one.title, None, tongue);
        let (big, week, month) = match date {
            Some(date) => (date.day.to_string(), tongue.day((date.days() + 3).rem_euclid(7) as u32).to_string(), format!("{} {}", tongue.month(date.month), date.year)),
            None => (String::new(), one.title.clone(), String::new()),
        };
        let head = part("span", "ot-hc-row").all((!big.is_empty()).then(|| bit("ot-hc-bigday", big))).add(part("span", "ot-hc-names ot-hc-grow").add(part("span", "ot-hc-name").add(bit("ot-hc-cut", week))).all((!month.is_empty()).then(|| bit("ot-hc-dim", month)))).all(Self::some(&one.badge).map(|badge| bit("ot-hc-pill", badge).set("data-hue", self.hue())));
        let plan = if one.items.0.is_empty() {
            part("span", "ot-hc-calm").add(icon(icons::sun())).say(self.say("nothing"))
        } else {
            part("span", "ot-hc-plan").all(one.items.0.iter().take(6).map(|(time, what)| part("span", "ot-hc-slot").set("data-hue", tint(what)).add(bit("ot-hc-dim ot-hc-num", time)).add(bit("ot-hc-cut ot-hc-ink", what))))
        };
        root.add(head).all(self.text()).add(plan).all(self.foot(None))
    }

    fn swatch<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let color = parse(&one.title).unwrap_or_else(|| Rgba::new(0.47, 0.443, 0.424)).solid();
        let (white, black) = (Rgba::new(1.0, 1.0, 1.0), Rgba::new(0.11, 0.098, 0.09));
        let on = if color.contrast(white) >= color.contrast(black) { "light" } else { "dark" };
        let hex = color.hex();
        let mark = |with: Rgba| {
            let value = color.contrast(with);
            let grade = if value >= 7.0 { "AAA" } else if value >= 4.5 { "AA" } else if value >= 3.0 { "AA 18+" } else { "\u{2715}" };
            format!("{value:.1}  {grade}")
        };
        let name = Self::some(&one.role).map_or_else(|| color.name(), str::to_string);
        let big = format!("<svg viewBox=\"0 0 288 104\" preserveAspectRatio=\"xMidYMid slice\" aria-hidden=\"true\"><rect width=\"288\" height=\"104\" fill=\"{hex}\"/></svg>");
        let ramp: String = [0.82, 0.62, 0.4, 0.2].iter().map(|share| color.mix(white, *share)).chain([color]).chain([0.2, 0.4, 0.6, 0.78].iter().map(|share| color.mix(black, *share))).enumerate().map(|(at, shade)| format!("<rect x=\"{}\" width=\"32\" height=\"18\" fill=\"{}\"/>", at * 32, shade.hex())).collect();
        let row = |name: &str, value: String| part("span", "ot-hc-line").add(bit("ot-hc-dim", name)).add(bit("ot-hc-ink ot-hc-pick ot-hc-mono-text", value));
        root.add(drawn("ot-hc-pic ot-hc-chip", big).set("data-on", on).add(part("span", "ot-hc-sample").add(bit("ot-hc-aa", "Aa")).say(hex.clone())))
            .add(part("span", "ot-hc-name").add(bit("ot-hc-cut", name)))
            .add(drawn("ot-hc-ramp", format!("<svg viewBox=\"0 0 288 18\" preserveAspectRatio=\"none\" aria-hidden=\"true\">{ramp}</svg>")))
            .add(part("span", "ot-hc-rows").add(row("HEX", hex)).add(row("RGB", color.write("rgb"))).add(row("OKLCH", color.write("oklch"))))
            .add(part("span", "ot-hc-pair").add(part("span", "ot-hc-fact").add(bit("ot-hc-dim", "Aa / #fff")).add(bit("ot-hc-ink ot-hc-num", mark(white)))).add(part("span", "ot-hc-fact").add(bit("ot-hc-dim", "Aa / #1c1917")).add(bit("ot-hc-ink ot-hc-num", mark(black)))))
            .all(self.text())
            .all(self.foot(None))
    }

    fn code<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        let kind = Self::some(&one.role).unwrap_or("fn");
        let shade = match kind {
            "fn" | "function" | "method" => "violet",
            "struct" | "class" | "type" => "amber",
            "trait" | "interface" => "sky",
            "enum" => "emerald",
            "macro" => "rose",
            _ => "stone",
        };
        let signature = Self::some(&one.signature).map(|code| {
            let mut block = part("code", "ot-hc-code");
            for (at, line) in ink::read(code, Self::some(&one.language).unwrap_or("rust")).into_iter().enumerate() {
                if at > 0 {
                    block = block.say("\n");
                }
                for (ink, text) in line {
                    block = if ink.class().is_empty() { block.say(text) } else { block.add(bit(ink.class(), text)) };
                }
            }
            block
        });
        root.add(part("span", "ot-hc-row ot-hc-tight").add(bit("ot-hc-pill", kind).set("data-hue", shade)).add(self.name()).all(Self::some(&one.badge).map(|badge| bit("ot-hc-pill", badge).set("data-hue", "amber"))))
            .all(signature)
            .all(self.text())
            .all(self.rows())
            .all(self.meta(vec![Self::some(&one.location).map(|path| self.mini(icons::file_code(), path))]))
            .all(self.foot(None))
    }

    fn note<N>(&self, root: Part<N>) -> Part<N> {
        let one = self.one;
        root.add(part("span", "ot-hc-row ot-hc-up").add(bit("ot-hc-tile ot-hc-mini", one.title.clone()).set("data-hue", self.one.color.map_or("stone", hue))).add(part("span", "ot-hc-names ot-hc-grow").all(self.text().map(|text| text.set("data-lines", "8"))).all(self.source())))
            .all(self.foot(None))
    }

    pub fn bones<N>(&self) -> Part<N> {
        let bone = |class: &str| part("i", format!("ot-hc-bone {class}"));
        let lines = || part("span", "ot-hc-names").add(bone("ot-hc-b3")).add(bone("ot-hc-b1")).add(bone("ot-hc-b2"));
        let root = part("span", "ot-hc-in").set("role", "status").set("data-kind", format!("{:?}", self.one.kind).to_lowercase()).add(bit("sr-only", self.say("loading")));
        match self.one.kind {
            Kind::Person => root.add(part("span", "ot-hc-top").add(bone("ot-hc-big")).add(bone("ot-hc-b4"))).add(part("span", "ot-hc-names").add(bone("ot-hc-b2")).add(bone("ot-hc-b5"))).add(lines()).add(bone("ot-hc-b2")),
            Kind::Company | Kind::Repo | Kind::Song | Kind::Event | Kind::Stock => root.add(part("span", "ot-hc-row").add(bone("ot-hc-tile")).add(part("span", "ot-hc-names ot-hc-grow").add(bone("ot-hc-b2")).add(bone("ot-hc-b1")))).add(lines()),
            Kind::Link | Kind::Product | Kind::Place | Kind::File | Kind::Swatch | Kind::Weather => root.add(bone("ot-hc-pic ot-hc-wide-pic")).add(lines()),
            _ => root.add(bone("ot-hc-b1")).add(lines()),
        }
    }
}
