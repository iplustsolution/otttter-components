use super::live::{Deed, Live, What};
use super::{faced, look_of, span, User, FACE_WORDS, SKINS};
use crate::kit::chart;
use crate::kit::folk::sentence;
use crate::kit::folk::Bit;
use crate::kit::tick::face::{flag_of, Scale};
use crate::kit::tick::{button, part, plural, sign, Act, Kid, Part};
use crate::kit::{cx, number, Avatar};
use crate::{icons, Color, Look, Variant, Visual};

const SEAL: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path fill=\"currentColor\" d=\"M3.850 8.620a4 4 0 0 1 4.780-4.770 4 4 0 0 1 6.740 0 4 4 0 0 1 4.780 4.780 4 4 0 0 1 0 6.740 4 4 0 0 1-4.770 4.780 4 4 0 0 1-6.750 0 4 4 0 0 1-4.780-4.770 4 4 0 0 1 0-6.760z\"/><path fill=\"none\" stroke=\"#fff\" stroke-width=\"2.200\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"M16 9.300l-5.400 5.400L8 12.200\"/></svg>";
const TICK: &str = "<svg class=\"ot-us-draw\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.200\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3.400 8.500l3 3 6.200-6.800\"/></svg>";
const LINKEDIN: &str = "<svg viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M4.980 3.500a2.250 2.250 0 1 1 0 4.500 2.250 2.250 0 0 1 0-4.500zM3 9.500h4V21H3zM9.500 9.500h3.800v1.600c.600-1 1.900-1.900 3.800-1.900 3.800 0 4.400 2.500 4.400 5.600V21h-4v-5.500c0-1.400 0-3.100-1.900-3.100s-2.100 1.500-2.100 3V21h-4z\"/></svg>";
const DAYS: [(&str, &str); 7] = [("M", "Monday"), ("T", "Tuesday"), ("W", "Wednesday"), ("T", "Thursday"), ("F", "Friday"), ("S", "Saturday"), ("S", "Sunday")];

pub(super) struct Stage<'a> {
    pub who: &'a User<()>,
    pub live: Option<&'a Live<'a>>,
    pub as_name: &'static str,
}

pub(super) fn mark<N>(icon: icons::Icon) -> Part<N> {
    sign("ot-us-i", icon)
}

fn link_name(key: &str) -> (Kid<()>, String) {
    let word = key.trim().to_lowercase();
    let (icon, name) = match word.as_str() {
        "github" => (icons::github(), "GitHub"),
        "gitlab" => (icons::gitlab(), "GitLab"),
        "x" | "twitter" => (icons::x_logo(), "X"),
        "instagram" => (icons::instagram(), "Instagram"),
        "facebook" => (icons::facebook(), "Facebook"),
        "youtube" => (icons::youtube(), "YouTube"),
        "dribbble" => (icons::dribbble(), "Dribbble"),
        "behance" => (icons::behance(), "Behance"),
        "mastodon" => (icons::mastodon(), "Mastodon"),
        "bluesky" => (icons::bluesky(), "Bluesky"),
        "threads" => (icons::threads(), "Threads"),
        "tiktok" => (icons::tiktok(), "TikTok"),
        "discord" => (icons::discord(), "Discord"),
        "telegram" => (icons::telegram(), "Telegram"),
        "whatsapp" => (icons::whatsapp(), "WhatsApp"),
        "twitch" => (icons::twitch(), "Twitch"),
        "medium" => (icons::medium(), "Medium"),
        "substack" => (icons::substack(), "Substack"),
        "stackoverflow" | "stack overflow" => (icons::stack_overflow(), "Stack Overflow"),
        "reddit" => (icons::reddit(), "Reddit"),
        "spotify" => (icons::spotify(), "Spotify"),
        "email" | "mail" => (icons::mail(), "Email"),
        "phone" | "call" => (icons::phone(), "Phone"),
        "message" | "chat" => (icons::message_circle(), "Message"),
        "calendar" | "book" | "meet" => (icons::calendar_days(), "Calendar"),
        "linkedin" => return (Kid::Draw(LINKEDIN.into()), "LinkedIn".into()),
        "website" | "web" | "site" => (icons::globe(), "Website"),
        _ => return (Kid::from(Visual::from(icons::globe())), key.trim().into()),
    };
    (Kid::from(Visual::from(icon)), name.into())
}

fn owned<N>(kid: Kid<()>) -> Kid<N> {
    match kid {
        Kid::Draw(svg) => Kid::Draw(svg),
        Kid::Text(text) => Kid::Text(text),
        Kid::Own(()) | Kid::Part(_) => Kid::Text(String::new()),
    }
}

fn fact_icon(key: &str) -> icons::Icon {
    match key.trim().to_lowercase().as_str() {
        "team" | "department" | "group" => icons::users(),
        "manager" | "reports to" | "lead" => icons::user_check(),
        "email" => icons::mail(),
        "phone" => icons::phone(),
        "location" | "office" | "city" | "address" => icons::map_pin(),
        "joined" | "start" | "since" | "started" => icons::calendar_days(),
        "time" | "local time" | "hours" => icons::clock(),
        "role" | "title" | "job" => icons::briefcase(),
        "company" | "employer" => icons::building(),
        "school" | "education" | "studied" => icons::graduation_cap(),
        "birthday" => icons::cake(),
        "language" | "languages" => icons::languages(),
        "website" | "site" => icons::globe(),
        "plan" => icons::award(),
        _ => icons::hash(),
    }
}

pub(super) fn rolled<N>(text: &str) -> Vec<Kid<N>> {
    if !text.chars().any(|letter| letter.is_ascii_digit()) {
        return vec![Kid::Text(text.into())];
    }
    let cells = text.chars().rev().map(|letter| match letter.to_digit(10) {
        Some(digit) => part("i", "ot-us-d").set("data-n", digit.to_string()),
        None => part("i", "").say(if letter == ' ' { "\u{a0}".to_string() } else { letter.to_string() }),
    });
    vec![part("span", "ot-us-n").set("aria-hidden", "true").all(cells).into(), span("sr-only", text).into()]
}

impl Stage<'_> {
    pub fn has(&self, word: &str) -> bool {
        self.who.has(word)
    }

    pub fn framed(&self) -> bool {
        !matches!(self.as_name, "row" | "compact" | "reverse" | "stacked" | "mini" | "lead" | "author" | "contact")
    }

    pub fn name(&self) -> String {
        self.live.map_or_else(|| self.who.who(), |live| live.name())
    }

    pub fn line(&self) -> Option<String> {
        let own = self.live.map_or_else(|| self.who.text.clone(), |live| live.text());
        own.filter(|text| !text.trim().is_empty()).or_else(|| {
            let role = self.who.role.clone().filter(|_| self.who.role_menu.is_none());
            match (role, self.who.company.clone()) {
                (Some(role), Some(company)) => Some(format!("{role} at {company}")),
                (role, company) => role.or(company),
            }
        })
    }

    pub fn face<N>(&self, px: Option<f64>) -> Part<N> {
        let who = self.who;
        let mut look = look_of(&who.look, &FACE_WORDS);
        if self.framed() {
            let fixed = self.as_name == "banner" || ["neon", "terminal", "metal", "paper"].into_iter().any(|skin| who.has(skin));
            (look.variant, look.radius) = (fixed.then_some(Variant::Solid), None);
        } else {
            look.words.extend(who.look.words.iter().copied().filter(|word| SKINS.contains(word) && *word != "paper"));
        }
        let mut face: Avatar<N> = Avatar { look, ..faced(&who.base) };
        face.name = Some(who.name.clone().or_else(|| who.handle.clone()).unwrap_or_default());
        if let Some(account) = self.live.and_then(Live::account) {
            face.name = Some(account.name.clone());
            face.src = account.src.clone();
            face.art = account.art.clone().or(face.art);
        }
        if self.as_name == "lead" {
            face.rank = None;
        }
        (face.href, face.text, face.bio, face.verified, face.loading, face.disabled, face.edit) = (None, None, None, None, None, None, None);
        if face.px.is_none() && !who.has("xxl") {
            if let Some(px) = px {
                face.px = px.scale(&mut face.look);
            }
        }
        let made = face.view();
        Part { main: false, ..made }
    }

    pub fn seal<N>(&self) -> Option<Part<N>> {
        let who = self.who;
        let tint = who.verified.map_or_else(|| who.has("verified").then_some("text-sky-500"), |seal| seal.0)?;
        Some(part("span", cx(&["inline-flex shrink-0 [&_svg]:size-[1.1em]", tint])).set("role", "img").set("aria-label", "Verified").add(Kid::Draw(SEAL.into())))
    }

    pub fn chips<N>(&self) -> Vec<Part<N>> {
        let who = self.who;
        const CHIP: &str = "shrink-0 rounded-full px-[.5em] text-[.72em] font-medium leading-[1.55] tracking-normal";
        let calm = cx(&[CHIP, "bg-current/8"]);
        let mut out = Vec::new();
        out.extend(who.pronouns.as_ref().map(|text| span("shrink-0 text-[.8em] font-normal tracking-normal opacity-70", text.clone())));
        out.extend(who.has("you").then(|| span(&calm, "You")));
        out.extend(who.has("new").then(|| span(&cx(&[CHIP, "bg-emerald-600/12 text-emerald-800 dark:text-emerald-300"]), "New")));
        out.extend((who.has("invited") && !self.live.is_some_and(Live::invites)).then(|| span(&cx(&[CHIP, "bg-amber-500/15 text-amber-800 dark:text-amber-300"]), "Invited")));
        out.extend(who.has("deactivated").then(|| span(&calm, "Deactivated")));
        out
    }

    pub fn title<N>(&self) -> Part<N> {
        let who = self.who;
        let tag = match who.heading.map(|level| level.get() as i64) {
            Some(1) => "h1",
            Some(2) => "h2",
            Some(3) => "h3",
            Some(4) => "h4",
            Some(5) => "h5",
            Some(6) => "h6",
            _ => "p",
        };
        let name = self.name();
        let text: Kid<N> = match &who.href {
            Some(href) if !who.off() => part("a", "ot-us-to").set("href", href.clone()).say(name).into(),
            _ => span("ot-us-text", name).into(),
        };
        part(tag, crate::tw("ot-us-name", who.name_class.as_deref())).add(text).all(self.seal()).all(self.chips())
    }

    pub fn sub<N>(&self) -> Option<Part<N>> {
        let who = self.who;
        let handle = who.at();
        let seen = who.last_seen.clone();
        if handle.is_none() && seen.is_none() {
            return None;
        }
        let copy = handle.clone().and_then(|handle| self.copier("handle", "handle", &handle));
        let gap = handle.is_some() && seen.is_some();
        Some(
            part("p", "ot-us-sub")
                .all(handle.map(|text| span("ot-us-text", text)))
                .all(copy)
                .all(gap.then(|| span("", "·").set("aria-hidden", "true")))
                .all(seen.map(|text| span("", text))),
        )
    }

    pub fn role<N>(&self) -> Option<Part<N>> {
        Some(part("p", crate::tw("ot-us-role", self.who.text_class.as_deref())).say(self.line()?))
    }

    pub fn bio<N>(&self) -> Option<Part<N>> {
        let bio = self.who.bio.clone().filter(|bio| !bio.trim().is_empty())?;
        let long = bio.chars().count() > 150;
        let text = part("p", "ot-us-bio-text").say(bio);
        if !long {
            return Some(part("div", "ot-us-bio").add(text));
        }
        let toggle = part("label", "ot-us-more").add(part("input", "sr-only").set("type", "checkbox").set("aria-label", format!("Show all about {}", self.name()))).add(span("", "More").set("data-for", "off")).add(span("", "Less").set("data-for", "on"));
        Some(part("div", "ot-us-bio").set("data-long", "true").add(text).add(toggle))
    }

    pub fn meta<N>(&self) -> Option<Part<N>> {
        let who = self.who;
        let mut rows: Vec<Part<N>> = Vec::new();
        let mut add = |icon: Part<N>, text: Kid<N>| rows.push(part("li", "").add(icon).add(text));
        let say = |text: String| span("", text).into();
        if who.location.is_some() || who.country.is_some() {
            let flag = who.country.as_deref().map(|code| if code.trim().len() == 2 { flag_of(code) } else { nation(code) }).filter(|flag| !flag.is_empty());
            let text = who.location.clone().or_else(|| who.country.clone()).unwrap_or_default();
            add(flag.map_or_else(|| mark(icons::map_pin()), |flag| span("ot-us-i", flag).set("aria-hidden", "true")), say(text));
        }
        if let Some(time) = &who.local_time {
            let zone = who.timezone.as_ref().map(|zone| format!(" {zone}")).unwrap_or_default();
            add(mark(icons::clock()), say(format!("{time}{zone}")));
        } else if let Some(zone) = &who.timezone {
            add(mark(icons::clock()), say(zone.clone()));
        }
        let host = |link: &str| link.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").trim_end_matches('/').to_string();
        for (value, icon, before) in [(&who.website, icons::link as fn() -> icons::Icon, ""), (&who.email, icons::mail, "mailto:"), (&who.phone, icons::phone, "tel:")] {
            if let Some(value) = value.as_deref().filter(|_| !matches!(self.as_name, "contact" | "business")) {
                let shown = if before.is_empty() { host(value) } else { value.to_string() };
                add(mark(icon()), part("a", "ot-us-link").set("href", format!("{before}{}", dialed(value, before))).say(shown).into());
            }
        }
        if let Some(joined) = &who.joined {
            add(mark(icons::calendar_days()), say(format!("Joined {joined}")));
        }
        if let Some(since) = who.since.as_ref().filter(|_| !matches!(self.as_name, "id" | "member")) {
            add(mark(icons::calendar_days()), say(format!("Since {since}")));
        }
        if let Some(languages) = who.languages.as_ref().filter(|all| !all.is_empty()) {
            add(mark(icons::languages()), say(languages.0.join(", ")));
        }
        (!rows.is_empty()).then(|| part("ul", "ot-us-meta").all(rows))
    }

    pub fn facts<N>(&self) -> Option<Part<N>> {
        let facts = self.who.facts.as_ref().filter(|facts| !facts.0.is_empty())?;
        Some(part("dl", "ot-us-facts").all(facts.0.iter().map(|(key, text)| {
            part("div", "").add(part("dt", "").add(mark(fact_icon(key))).say(key.clone())).add(part("dd", "").say(text.clone()))
        })))
    }

    pub fn stats<N>(&self) -> Option<Part<N>> {
        let who = self.who;
        let mut rows: Vec<(String, String)> = who.stats.as_ref().map(|stats| stats.0.clone()).unwrap_or_default();
        if let Some(count) = who.followers {
            let own = f64::from(u8::from(self.live.is_some_and(|live| live.on(What::Follow))));
            rows.insert(0, ("Followers".into(), chart::compact(count.get() + own, "", "")));
        }
        (!rows.is_empty()).then(|| {
            part("dl", "ot-us-stats").all(rows.into_iter().map(|(key, text)| part("div", "").add(part("dt", "").say(key)).add(part("dd", "").all(rolled(&text)))))
        })
    }

    pub fn tags<N>(&self) -> Option<Part<N>> {
        let tags = self.who.tags.as_ref().filter(|tags| !tags.is_empty())?;
        Some(part("ul", "ot-us-tags").set("aria-label", "Tags").all(tags.iter().map(|tag| part("li", "").say(tag.clone()))))
    }

    pub fn badges<N>(&self) -> Option<Part<N>> {
        let badges = self.who.badges.as_ref().filter(|badges| !badges.is_empty())?;
        Some(part("ul", "ot-us-tags").set("data-award", "true").set("aria-label", "Awards").all(badges.iter().map(|badge| {
            let own = badge.chars().next().is_some_and(|first| !first.is_ascii());
            part("li", "").all((!own).then(|| mark(icons::award()))).say(badge.clone())
        })))
    }

    pub fn skills<N>(&self) -> Option<Part<N>> {
        let skills = self.who.skills.as_ref().filter(|skills| !skills.0.is_empty())?;
        Some(part("ul", "ot-us-skills").set("aria-label", "Skills").all(skills.0.iter().map(|(name, share)| {
            let share = (share * 100.0).round();
            part("li", "").add(span("", name.clone())).add(span("ot-us-dim", format!("{}%", number(share)))).add(Kid::Draw(bar(share)))
        })))
    }

    pub fn links<N>(&self) -> Option<Part<N>> {
        let links = self.who.links.as_ref().filter(|links| !links.0.is_empty())?;
        let name = self.name();
        Some(part("ul", "ot-us-links").set("aria-label", format!("{name} online")).all(links.0.iter().map(|(key, href)| {
            let (icon, title) = link_name(key);
            let out = href.starts_with("http");
            part("li", "").add(
                part("a", "ot-us-round").set("href", href.clone()).set("aria-label", format!("{name} on {title}")).set("title", title).when(out, "rel", "me noopener").add(owned(icon)),
            )
        })))
    }

    pub fn mutual<N>(&self) -> Option<Part<N>> {
        let people = &self.who.mutual.as_ref().filter(|people| !people.0.is_empty())?.0;
        let total = self.who.mutual_total.map_or(people.len(), |total| total.get().max(0.0) as usize).max(people.len());
        let names: Vec<String> = people.iter().map(|one| one.name.clone()).collect();
        let faces = people.iter().take(3).map(|one| {
            let mut face: Avatar<N> = Avatar { look: Look { color: one.color, ..Look::default() }, name: Some(one.name.clone()), src: one.src.clone(), art: one.art.clone(), px: Some(24.0), ..Avatar::default() };
            let face = face.view();
            part("span", "").add(Part { main: false, ..face })
        });
        let line = sentence(&names, total, 2, &|word| word.into()).into_iter().fold(part("span", "").say("Followed by "), |line, bit| match bit {
            Bit::Text(text) => line.say(text),
            Bit::Name(name) | Bit::More(name) => line.add(part("b", "").say(name)),
        });
        Some(part("div", "ot-us-mutual").add(part("span", "ot-us-pile").set("aria-hidden", "true").all(faces)).add(line))
    }

    pub fn fit<N>(&self) -> Option<Part<N>> {
        let share = self.who.fit?.get().clamp(0.0, 100.0).round();
        let art = format!("<svg viewBox=\"0 0 36 36\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"3\" aria-hidden=\"true\"><circle cx=\"18\" cy=\"18\" r=\"15.500\" opacity=\".18\"/><circle cx=\"18\" cy=\"18\" r=\"15.500\" stroke-dasharray=\"{:.1} 100\" stroke-linecap=\"round\" transform=\"rotate(-90 18 18)\"/></svg>", share * 0.974);
        Some(part("span", "ot-us-fit").set("role", "img").set("aria-label", format!("{}% match", number(share))).add(Kid::Draw(art)).add(part("b", "").set("aria-hidden", "true").say(number(share))))
    }

    pub fn deal<N>(&self) -> Option<Part<N>> {
        let who = self.who;
        let rating = who.rating.map(|rating| {
            let count = who.reviews.map(|count| format!(" ({})", chart::compact(count.get(), "", "")));
            let star = "<svg viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M12 2.500l2.900 6 6.600.900-4.800 4.600 1.200 6.500L12 17.400l-5.900 3.100 1.200-6.500L2.500 9.400l6.600-.900z\"/></svg>";
            part("span", "ot-us-star").add(Kid::Draw(star.into())).add(span("sr-only", "Rated ")).add(part("b", "").say(format!("{:.1}", rating.get()))).all(count.map(|count| span("ot-us-dim", count).add(span("sr-only", " reviews"))))
        });
        let price = who.price.as_ref().map(|price| {
            let (much, per) = price.split_once('/').map_or((price.as_str(), None), |(much, per)| (much.trim(), Some(per.trim())));
            part("span", "ot-us-price").add(part("b", "").say(much)).all(per.map(|per| span("ot-us-dim", format!(" / {per}"))))
        });
        let open = who.open.clone().or_else(|| who.has("open").then(|| "Open to work".into())).map(|text| part("span", "ot-us-open").say(text));
        (rating.is_some() || price.is_some() || open.is_some()).then(|| part("div", "ot-us-deal").all(rating).all(price).all(open))
    }

    pub fn week<N>(&self) -> Option<Part<N>> {
        let days = self.who.availability.as_ref().filter(|days| !days.is_empty())?;
        let free: Vec<&str> = DAYS.iter().zip(days.iter()).filter(|(_, share)| **share > 0.0).map(|((_, day), _)| *day).collect();
        let said = if free.is_empty() { "Not available this week".to_string() } else { format!("Available on {}", free.join(", ")) };
        Some(part("div", "ot-us-week").set("role", "img").set("aria-label", said).all(DAYS.iter().zip(days.iter()).map(|((letter, _), share)| {
            let level = (share.clamp(0.0, 1.0) * 4.0).ceil() as usize;
            part("span", "").set("data-l", level.to_string()).say(*letter)
        })))
    }

    pub fn activity<N>(&self) -> Option<Part<N>> {
        let days = self.who.activity.as_ref().filter(|days| !days.is_empty())?;
        let most = days.iter().copied().fold(0.0, f64::max).max(1e-9);
        let total: f64 = days.iter().sum();
        let said = format!("{} in the last {}", plural(total.round() as usize, "contribution", "contributions"), plural(days.len(), "day", "days"));
        Some(part("div", "ot-us-heat").set("role", "img").set("aria-label", said).all(days.iter().map(|day| part("i", "").set("data-l", ((day.max(0.0) / most) * 4.0).ceil().to_string()))))
    }

    pub fn now<N>(&self) -> Option<Part<N>> {
        let who = self.who;
        let now = who.now.clone()?;
        let sound = who.has("playing") || now.to_lowercase().starts_with("listening");
        let icon: Part<N> = match &who.now_icon {
            Some(icon) => sign("ot-us-i", icon.clone()),
            None if sound => part("span", "ot-us-eq").set("aria-hidden", "true").when(who.has("playing"), "data-play", "true").all((0..4).map(|_| part("i", ""))),
            None if now.to_lowercase().contains("meeting") || now.to_lowercase().contains("call") => mark(icons::video()),
            None => part("span", "ot-us-pip").set("aria-hidden", "true"),
        };
        Some(part("p", "ot-us-now").add(icon).add(span("ot-us-text", now)))
    }

    pub fn contact<N>(&self) -> Option<Part<N>> {
        let who = self.who;
        let rows = [
            ("phone", "Phone", &who.phone, icons::phone as fn() -> icons::Icon, "tel:"),
            ("email", "Email", &who.email, icons::mail, "mailto:"),
            ("website", "Website", &who.website, icons::globe, ""),
            ("address", "Address", &who.address, icons::map_pin, "https://maps.google.com/?q="),
        ];
        let rows: Vec<Part<N>> = rows
            .into_iter()
            .filter_map(|(key, title, value, icon, before)| {
                let value = value.clone().filter(|value| !value.trim().is_empty())?;
                let shown = if key == "website" { value.trim_start_matches("https://").trim_end_matches('/').to_string() } else { value.clone() };
                let link = part("a", "ot-us-link").set("href", format!("{before}{}", dialed(&value, before))).add(span("sr-only", format!("{title}: "))).say(shown);
                Some(part("li", "").add(mark(icon())).add(link).all(self.copier(key, &title.to_lowercase(), &value)))
            })
            .collect();
        (!rows.is_empty()).then(|| part("ul", "ot-us-reach").all(rows))
    }

    pub fn message<N>(&self) -> Option<Part<N>> {
        let href = self.who.message.clone()?;
        if self.live.is_some() {
            return Some(part("a", "ot-us-round").set("href", href).set("data-line", "true").set("title", "Message").set("aria-label", format!("Message {}", self.name())).add(Kid::from(Visual::from(icons::message_circle()))));
        }
        Some(part("a", "ot-us-btn").set("href", href).set("data-kind", "line").set("aria-label", format!("Message {}", self.name())).add(mark(icons::message_circle())).add(span("", "Message")))
    }

    fn copier<N>(&self, key: &str, what: &str, text: &str) -> Option<Part<N>> {
        let live = self.live.filter(|_| self.has("copy"))?;
        let done = live.copied(key);
        Some(
            button("ot-us-tiny", Act::User(Deed::Copy(key.into(), text.into())))
                .set("aria-label", if done { "Copied".into() } else { format!("Copy {what}") })
                .when(done, "data-done", "true")
                .add(if done { Kid::Draw(TICK.into()) } else { Kid::from(Visual::from(icons::copy())) }),
        )
    }

    pub fn details<N>(&self) -> Vec<Part<N>> {
        [
            self.bio(),
            self.now(),
            self.deal(),
            self.meta(),
            self.facts(),
            self.tags(),
            self.badges(),
            self.skills(),
            self.week(),
            self.activity(),
            self.stats(),
            self.mutual(),
            self.links(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

fn nation(name: &str) -> String {
    crate::kit::picks::countries().into_iter().find(|one| one.text.eq_ignore_ascii_case(name.trim())).and_then(|one| one.icon).map_or_else(String::new, |icon| match icon {
        Visual::Text(flag) => flag,
        Visual::Svg(_) => String::new(),
    })
}

fn dialed(value: &str, before: &str) -> String {
    match before {
        "tel:" => value.chars().filter(|letter| letter.is_ascii_digit() || *letter == '+').collect(),
        "" if !value.contains("://") && !value.starts_with(['/', '#']) => format!("https://{value}"),
        "" | "mailto:" => value.into(),
        _ => value.split_whitespace().collect::<Vec<_>>().join("+").replace('&', "%26").replace('#', "%23"),
    }
}

pub(super) fn bar(share: f64) -> String {
    format!("<svg class=\"ot-us-bar\" viewBox=\"0 0 100 4\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"100\" height=\"4\" rx=\"2\"/><rect width=\"{}\" height=\"4\" rx=\"2\"/></svg>", number(share))
}

pub(super) fn tick<N>() -> Kid<N> {
    Kid::Draw(TICK.into())
}

pub(super) fn tone(who: &User<()>) -> Color {
    who.look.color.unwrap_or_else(|| Color::from_text(&who.who()))
}
