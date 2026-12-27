use super::{drawn, health, known, rank, Day, Dot, Now, Part, Say, Service, Services, KEEP, LIT};
use crate::kit::display::{label_paint, surface};
use crate::kit::picker::Date;
use crate::kit::tick::dot_css::OUTER;
use crate::kit::tick::{part, Kid};
use crate::kit::when::{tongue, Tongue};
use crate::kit::{cx, number, Pairs, MUTED};
use crate::{icons, Color, Num, Size, Variant};

const PILLS: [&str; 5] = ["h-6 gap-1.5 px-2.5 text-[0.6875rem]", "h-7 gap-1.5 px-3 text-xs", "h-8 gap-2 px-3.5 text-[0.8125rem]", "h-9 gap-2 px-4 text-sm", "h-11 gap-2.5 px-5 text-base"];
const FEW: usize = 45;

struct Track<'a> {
    days: &'a [Day],
    events: &'a Pairs,
    average: Option<f64>,
    today: Option<Date>,
    tongue: &'static Tongue,
    words: Say<'a>,
}

fn share(value: f64) -> String {
    let floor = (value * 100.0).floor() / 100.0;
    format!("{}%", number(floor))
}

impl Track<'_> {
    fn event(&self, ago: usize) -> Vec<&str> {
        let day = self.today.map(|today| today.add_days(-(ago as i64)));
        self.events
            .iter()
            .filter(|(when, _)| when.trim().parse::<usize>().ok() == Some(ago) || (day.is_some() && Date::parse(when) == day))
            .map(|(_, text)| text.as_str())
            .collect()
    }

    fn when(&self, ago: usize) -> String {
        match self.today {
            Some(today) => self.tongue.write(today.add_days(-(ago as i64)), self.tongue.nice),
            None if ago == 0 => self.words.word("today", "Today"),
            None if ago == 1 => self.words.word("yesterday", "Yesterday"),
            None => self.words.fill("days ago", "{} days ago", ago),
        }
    }

    fn tip(&self, day: &Day, ago: usize) -> String {
        let state = match (day.up, day.key) {
            (_, "unknown") => self.words.word("empty", "No data"),
            (Some(up), _) => self.words.fill("up", "{} up", share(up)),
            (None, key) => self.words.state(key).say,
        };
        let mut lines = vec![self.when(ago), state];
        lines.extend(day.note.clone());
        lines.extend(self.event(ago).into_iter().map(String::from));
        lines.join("\n")
    }

    fn draw<N>(&self) -> [Part<N>; 2] {
        let count = self.days.len();
        let average = self.average.map(|average| self.words.fill("uptime", "{} uptime", share(average)));
        let rough: Vec<String> = self.days.iter().enumerate().filter(|(_, day)| !matches!(day.key, "ok" | "unknown")).map(|(at, day)| self.tip(day, count - 1 - at).replace('\n', ", ")).collect();
        let mut say = self.words.fill("last days", "Last {} days", count);
        for more in average.iter().chain(&rough) {
            say = format!("{say}. {more}");
        }
        let bars = self.days.iter().enumerate().map(|(at, day)| part("i", "").when(day.key != "ok", "data-s", day.key).set("data-tip", self.tip(day, count - 1 - at)));
        let strip = part("div", "ot-dt-days").set("role", "img").set("aria-label", say).all(bars);
        let ago = |days: usize| self.words.fill("days ago", "{} days ago", days);
        let from = match count > FEW {
            true => vec![part("span", "ot-dt-many").say(ago(count)), part("span", "ot-dt-few").say(ago(FEW))],
            false => vec![part("span", "").say(ago(count))],
        };
        let rule = || part("i", "").set("aria-hidden", "true");
        let foot = part("div", "ot-dt-foot").all(from).add(rule()).all(average.into_iter().flat_map(|text| [part("b", "").say(text), rule()])).add(part("span", "").say(self.words.word("today", "Today")));
        [strip, foot]
    }
}

fn hue(color: Color) -> &'static str {
    match color {
        Color::Amber | Color::Warning => "text-amber-500",
        Color::Yellow => "text-yellow-500",
        Color::Orange => "text-orange-500",
        _ => color.tone().text,
    }
}

fn say_part<N>(now: &Now, night: bool) -> Part<N> {
    let tone = now.color.tone();
    let shape = known(now.key).path;
    part("span", "ot-dt-say").add(drawn(shape, tone.svg_fill)).add(part("span", if night { "" } else { tone.text }).say(now.say.clone()))
}

impl<N> Dot<N> {
    fn night(&self) -> bool {
        self.coat() == Some("terminal")
    }

    fn track<'a>(&'a self, days: &'a [Day], events: &'a Pairs, average: Option<f64>) -> Track<'a> {
        Track { days, events, average, today: self.today.as_deref().and_then(Date::parse), tongue: tongue(self.lang.as_deref()), words: self.words() }
    }

    pub(super) fn history(&mut self) -> Part<N> {
        let (uptime, events) = (self.uptime.take().unwrap_or_default(), self.events.take().unwrap_or_default());
        let average = self.average.map(Num::get).or_else(|| uptime.average());
        let track = self.track(&uptime.0, &events, average).draw();
        let state = self.status.as_ref().map(|text| self.words().state(text));
        let kids = std::mem::take(&mut self.kids);
        let label = self.label.take();
        let head = (label.is_some() || state.is_some() || !kids.is_empty()).then(|| {
            let name = part("span", "").add(part("span", crate::tw("truncate", self.label_class.as_deref())).all(label.map(Kid::Text)).all(kids.into_iter().map(Kid::Own)));
            part("div", "ot-dt-top").add(name).all(state.as_ref().map(|now| say_part(now, false)))
        });
        part("div", self.look.finish(&cx(&["ot-dt-track", OUTER]))).put("id", self.look.id.take()).all(head).all(track)
    }

    fn service(&self, one: &Service) -> Part<N> {
        let state = self.words().state(&one.status);
        let name = match &one.href {
            Some(href) => part("a", "").set("href", href.clone()).say(one.name.clone()),
            None => part("span", "").say(one.name.clone()),
        };
        let name = part("div", "ot-dt-name").add(name).all(one.text.clone().map(|text| part("small", "").say(text)));
        let wait = one.latency.map(|ms| part("span", "ot-dt-ms").say(format!("{}{}", number(ms), self.suffix.as_deref().unwrap_or(" ms"))));
        let line = part("div", "ot-dt-line").add(name).all(wait).add(say_part(&state, self.night()));
        let track = (!one.uptime.0.is_empty()).then(|| {
            let average = one.average.or_else(|| one.uptime.average());
            part("div", "ot-dt-track").all(self.track(&one.uptime.0, &one.events, average).draw())
        });
        part("li", "").add(part("div", "ot-dt-row").add(line).all(track))
    }

    fn group(&self, name: &str, all: &[&Service]) -> Part<N> {
        let words = self.words();
        let worst = all.iter().max_by_key(|one| rank(&one.status)).map_or("ok", |one| health(&one.status));
        let fine = all.iter().filter(|one| health(&one.status) == "ok").count();
        let text = words.word("normal", "{} of {all} normal").replace("{all}", &all.len().to_string()).replace("{}", &fine.to_string());
        let head = part("summary", "")
            .add(Kid::Draw(icons::chevron_down().to_string()))
            .add(part("b", "").say(name))
            .add(part("small", "").say(text))
            .add(say_part(&words.state(worst), self.night()));
        let list = part("ul", "").all(all.iter().map(|one| self.service(one)));
        part("li", "").add(part("details", "ot-dt-fold").when(worst != "ok" || self.has("open"), "open", "").add(head).add(list))
    }

    pub(super) fn page(&mut self) -> Part<N> {
        let coat = self.coat();
        let services = self.services.clone().unwrap_or_default().0;
        let (now, usual) = self.words().headline(&services);
        let title = self.title.take().unwrap_or(usual);
        let tone = self.look.color.unwrap_or(now.color).tone();
        let own = self.look.color.map(|_| tone.text).unwrap_or_default();
        let below: Vec<Part<N>> = [self.text.take(), self.updated.take()].into_iter().flatten().map(|text| part("p", "").say(text)).collect();
        let shape = known(now.key).path;
        let hero = part("div", cx(&["ot-dt-hero", own])).set("data-s", health(now.key)).add(drawn(shape, tone.svg_fill)).add(part("div", "").add(part("b", "").say(title.clone())).all(below));
        let mut seen: Vec<Option<&str>> = Vec::new();
        for one in &services {
            if !seen.contains(&one.group.as_deref()) {
                seen.push(one.group.as_deref());
            }
        }
        let mut list = part("ul", cx(&["ot-dt-list", if coat.is_some() { hue(self.look.color.unwrap_or(now.color)) } else { "" }])).set("role", "list");
        for group in seen {
            let inside: Vec<&Service> = services.iter().filter(|one| one.group.as_deref() == group).collect();
            list = match group {
                Some(name) => list.add(self.group(name, &inside)),
                None => list.all(inside.into_iter().map(|one| self.service(one))),
            };
        }
        let keys = self.has("legend").then(|| part("div", "ot-dt-keys").all(["ok", "slow", "down", "repair", "unknown"].map(|key| {
            let one = self.words().state(key);
            part("span", "").add(drawn(known(key).path, one.color.tone().svg_fill)).say(one.say)
        })));
        let label = self.label.take().unwrap_or(title);
        part("section", self.look.finish(&cx(&["ot-dt-page", if coat.is_some() { "ot-dt-coat" } else { "" }, OUTER])))
            .put("data-coat", coat.map(String::from))
            .put("id", self.look.id.take())
            .set("aria-label", label)
            .add(hero)
            .all((!services.is_empty()).then_some(list))
            .all(keys)
            .all(std::mem::take(&mut self.kids).into_iter().map(Kid::Own))
    }

    fn headed(&mut self) -> Option<String> {
        let services = self.services.as_ref().map(|all| self.words().headline(&all.0).1);
        self.title.take().or(services).or_else(|| self.gauge().map(|(_, say)| say)).or_else(|| self.state().map(|now| now.say))
    }

    pub(super) fn surface(&mut self) -> Part<N> {
        let usual = self.headed();
        let (color, variant) = (self.color(), self.look.variant);
        let mut look = self.look.clone();
        look.color = Some(color);
        let coat = self.coat();
        let worn = coat.map(|_| cx(&["ot-dt-coat", OUTER, hue(color)]));
        let dim = if coat.is_some() { "text-[color:var(--dt-dim)]" } else { MUTED };
        let filled = coat.is_none() && matches!(variant, Some(Variant::Solid | Variant::Gradient | Variant::Raised | Variant::Glow | Variant::Shadow));
        let (value, since) = (self.value(), self.passed());
        let gauge = self.gauge().is_some();
        self.look.variant = None;
        if !self.has("pill") {
            self.look.words.push("shape");
        }
        let bright = filled && !self.has("card");
        if bright {
            self.look.words.push(LIT);
        }
        if self.has("card") && !self.look.sized {
            self.look.size = if gauge && self.level.is_none() { Size::Lg } else { Size::Xl };
        }
        let (mark, _) = self.mark(false, false);
        let mark = mark.set("aria-hidden", "true");
        let given = self.label.is_some() || !self.kids.is_empty();
        let said = self.state().map(|now| now.say).filter(|say| given && self.label.as_ref() != Some(say) && !gauge && self.services.is_none());
        let text = self.text.take();
        let soft = if bright { "opacity-80" } else { dim };
        let note = |text: String| part("span", cx(&[KEEP, "whitespace-nowrap font-normal tabular-nums", soft])).say(text);
        if self.has("card") {
            let label = self.label.take().or(usual);
            let kids = std::mem::take(&mut self.kids);
            let tone = color.tone();
            let tile = part("span", cx(&["grid size-11 shrink-0 place-items-center rounded-xl", tone.fill_soft])).add(mark);
            let second = text.or(said);
            let words = part("span", "grid min-w-0 flex-1 gap-0.5")
                .all(label.map(|label| part("span", crate::tw("truncate font-semibold", self.label_class.as_deref())).say(label)))
                .all(second.map(|text| part("span", crate::tw(&cx(&["justify-self-start text-[0.8125rem] leading-snug", KEEP, dim]),self.text_class.as_deref())).say(text)));
            look.color = self.look.color;
            let class = cx(&["flex w-full min-w-0 items-center gap-3.5 rounded-2xl p-4 text-start text-sm", &worn.unwrap_or_else(|| surface(&look).0)]);
            return self.frame(class, "div").put("data-coat", coat.map(String::from)).add(tile).add(words).all(value.into_iter().chain(since).map(|text| note(text).set("data-part", "value"))).all(kids.into_iter().map(Kid::Own));
        }
        look.variant = Some(variant.unwrap_or(Variant::Soft));
        let worn = worn.unwrap_or_else(|| label_paint(&look, look.variant_or(Variant::Soft)));
        let class = if self.has("banner") {
            cx(&["flex w-full min-w-0 flex-wrap items-center gap-x-3 gap-y-1 rounded-xl px-4 py-3 text-start text-sm font-semibold", if bright { "forced-color-adjust-none" } else { "" }, &worn])
        } else {
            cx(&["inline-flex max-w-full shrink-0 items-center whitespace-nowrap rounded-full font-semibold leading-normal align-middle", if bright { "forced-color-adjust-none" } else { "" }, self.look.pick(PILLS), &worn])
        };
        let banner = self.has("banner");
        let kids = if banner { std::mem::take(&mut self.kids) } else { Vec::new() };
        let label = self.label_part(usual);
        let root = self.frame(class, if banner { "div" } else { "span" }).put("data-coat", coat.map(String::from)).add(mark).all(label).all(said.map(super::quiet));
        let root = match (banner, text) {
            (true, Some(text)) => root.add(part("span", crate::tw(&cx(&["min-w-0 flex-1 basis-48 font-normal", soft]), self.text_class.as_deref())).say(text)),
            (_, text) => root.all(text.map(note)),
        };
        let end = value.into_iter().chain(since).map(|text| if banner { part("span", cx(&[KEEP, "ms-auto whitespace-nowrap text-[0.8125rem] font-normal tabular-nums", soft])).say(text) } else { note(text) });
        root.all(end).all(kids.into_iter().map(Kid::Own))
    }

    pub(super) fn island(&mut self) -> Part<N> {
        let usual = self.headed();
        let (value, since, coat) = (self.value(), self.passed(), self.coat());
        let hue = coat.map(|_| hue(self.color())).unwrap_or_default();
        let (mark, _) = self.mark(false, false);
        let label = self.label.take().or(usual).unwrap_or_default();
        let services: Services = self.services.clone().unwrap_or_default();
        let words = self.words();
        let rows = services.0.iter().map(|one| {
            let now = words.state(&one.status);
            part("span", "ot-dt-isle-row").add(part("span", "").say(one.name.clone())).add(part("span", "").add(drawn(known(now.key).path, now.color.tone().svg_fill)).say(one.text.clone().unwrap_or(now.say)))
        });
        let mut inside = part("div", "ot-dt-isle-in").all(rows);
        inside = inside.all(self.text.take().map(|text| part("span", "").say(text))).all(std::mem::take(&mut self.kids).into_iter().map(Kid::Own));
        let head = part("span", "ot-dt-isle-head")
            .add(mark.set("aria-hidden", "true"))
            .add(part("span", crate::tw("truncate", self.label_class.as_deref())).say(label.clone()))
            .all(value.into_iter().chain(since).map(|text| part("small", "").say(text)));
        let body = part("div", cx(&["ot-dt-isle-body", hue])).add(part("div", crate::tw("", self.panel_class.as_deref())).add(inside));
        let class = if coat.is_some() { cx(&["ot-dt-isle ot-dt-coat", OUTER]) } else { "ot-dt-isle".into() };
        part("div", self.look.finish(&class))
            .put("data-coat", coat.map(String::from))
            .put("id", self.look.id.take())
            .set("role", "group")
            .set("aria-label", label)
            .set("tabindex", "0")
            .when(self.has("open"), "data-open", "true")
            .add(head)
            .add(body)
    }
}