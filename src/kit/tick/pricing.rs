pub mod cash;
pub mod deal;
pub mod rich;
pub mod set;
pub mod table;

use self::cash::Cash;
use self::deal::{count, Included, IncludedList, Limits, Mark};
use super::card::art;
use super::pricing_css as css;
use super::sect::Run;
use super::stat::figure::{cells, letters, Format};
use super::{part, sign, Act, Kid, Part};
use crate::kit::display::{calm, muted, panel_round, surface};
use crate::kit::text::level_of;
use crate::kit::{cx, Tone, FOCUS_RING};
use crate::{icons, Color, Look, Num, Radius, Strs, Variant, Visual};

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Pick,
    Choose(usize),
    Plan(usize),
    Order,
    Period(usize),
    Seat,
    SeatStep(i8),
    SeatType,
    SeatKeep,
    SeatKey,
    Coin(usize),
    CoinKey(usize),
    Usage(usize),
    Addon(usize),
    Code,
    CodeKey,
    Apply,
    Drop,
    Answer(usize, usize),
    Again,
}

macro_rules! pricing_parts {
    (slots { $($slot:ident),* $(,)? } old { $($old:ident),* $(,)? } new { $($field:ident),* $(,)? }) => {
        impl<N> Pricing<N> {
            fn extra(&self) -> bool {
                $(self.$field.is_some())||* || self.cta2.is_some() || self.look.words.iter().any(|word| *word != "popular") || self.features.as_ref().is_some_and(|all| !all.0.iter().all(Included::plain))
            }

            pub fn copy<M>(&self) -> Pricing<M> {
                Pricing { look: self.look.clone(), kids: Vec::new(), $($old: self.$old.clone(),)* $($field: self.$field.clone(),)* $($slot: None,)* }
            }
        }
    };
}

props! {
    Pricing [
        "popular", "from", "free", "lifetime", "current", "disabled", "sold_out", "loading", "wide", "compact", "row", "split", "minimal", "ticket", "receipt",
        "beam", "ribbon", "edge", "tinted", "still", "count_up", "center", "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper",
    ] {
        level: Num, name: String, price: String, per: String, text: String, features: IncludedList, cta: N, href: String, action: String, badge: String, price_class: String, features_class: String,
        cta2: N, action2: String, href2: String, amount: Num, monthly: Num, yearly: Num, period: String, was: Num, currency: String, decimals: Num, locale: String,
        save: String, billed: String, custom: String, seats: Num, seat_text: String, tax: String, trial: Num, limits: Limits, more: Num, features_text: String, reason: String,
        popular: String, ends: String, left: i64, guarantee: String, rating: Num, reviews: String, pays: Strs, icon: Visual, art: String, note: String,
        select: String, picked: bool, onpick: Run, loading: bool, action_class: String,
    }
}

pricing_parts! {
    slots { cta, cta2 }
    old { level, name, price, per, text, features, href, action, badge, price_class, features_class }
    new {
        action2, href2, amount, monthly, yearly, period, was, currency, decimals, locale, save, billed, custom, seats, seat_text, tax, trial, limits, more, features_text, reason,
        popular, ends, left, guarantee, rating, reviews, pays, icon, art, note, select, picked, onpick, loading, action_class,
    }
}

impl Clone for Pricing<()> {
    fn clone(&self) -> Self {
        self.copy()
    }
}

impl std::fmt::Debug for Pricing<()> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Pricing").field(&self.name).finish()
    }
}

pub const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];
const LAYS: [&str; 7] = ["wide", "compact", "row", "split", "minimal", "ticket", "receipt"];
const MIXES: &str = "[--pr-m:#1c1917] [--pr-p:#fff] [--pr-mix:#1c1917] dark:[--pr-m:#fafaf9] dark:[--pr-p:#1c1917] dark:[--pr-mix:#fff]";
const FILLED: &str = "[--pr-m:#fff] [--pr-p:#1c1917] [--pr-mix:#fff]";
const PADS: [&str; 5] = ["p-4", "p-5", "p-6 sm:p-8", "p-8 sm:p-10", "p-10 sm:p-12"];
const TIGHT: [&str; 5] = ["p-3", "p-3.5", "p-4", "p-5", "p-6"];
const ON_FILL: &str = "bg-white text-stone-900 shadow-sm hover:bg-white/90 active:bg-white/80";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seat {
    pub at: Option<usize>,
    pub joined: bool,
    pub rows: usize,
    pub quiet: bool,
}

pub fn info<N>(about: &str, tip: &str) -> Part<N> {
    part("button", "ot-pr-info").set("type", "button").set("aria-label", format!("About {about}: {tip}")).add(Kid::from(Visual::from(icons::info()))).add(part("span", "ot-pr-tip").set("aria-hidden", "true").say(tip))
}

pub fn tick<N>(mark: Mark) -> Part<N> {
    let shape = match mark {
        Mark::No => "<path d=\"M5 8h6\"/>",
        Mark::Soon => "<path d=\"M8 5v3.2l2 1.3\"/>",
        _ => "<path d=\"M5 8.4l2.1 2.1L11 6.2\"/>",
    };
    part("span", "ot-pr-mark").set("aria-hidden", "true").set("data-mark", match mark {
        Mark::No => "no",
        Mark::Soon => "soon",
        _ => "yes",
    }).add(Kid::Draw(format!("<svg viewBox=\"0 0 16 16\" aria-hidden=\"true\">{shape}</svg>")))
}

pub fn hue<N>(root: Part<N>, look: &Look) -> Part<N> {
    root.set("data-pr", css::named(look.color_or(Color::Primary)))
}

fn lasting(left: i64) -> String {
    let (days, hours, minutes) = (left / 86_400, left / 3600, left / 60);
    let said = |number: i64, one: &str| format!("Ends in {number} {one}{}", if number == 1 { "" } else { "s" });
    match (days, hours) {
        (2.., _) => said(days, "day"),
        (_, 1..) => said(hours, "hour"),
        _ => said(minutes.max(1), "minute"),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub text: Option<String>,
    pub amount: Option<f64>,
    pub per: Option<String>,
    pub was: Option<f64>,
    pub save: Option<String>,
    pub billed: Option<String>,
}

impl<N> Pricing<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn popular(&self) -> bool {
        self.has("popular") || self.popular.is_some()
    }

    fn form(&self, word: &str) -> bool {
        self.has(word) || self.popular.as_deref().is_some_and(|forms| forms.split_whitespace().any(|form| form == word))
    }

    fn tone(&self) -> &'static Tone {
        self.look.tone_or(Color::Primary)
    }

    fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn lay(&self) -> &'static str {
        LAYS.into_iter().find(|lay| self.has(lay)).unwrap_or("card")
    }

    pub fn filled(&self) -> bool {
        self.has("terminal") || self.skin().is_none() && surface(&self.look).1
    }

    fn off(&self) -> bool {
        self.has("disabled") || self.has("sold_out") || self.has("current")
    }

    fn waits(&self) -> bool {
        self.has("loading") || self.loading == Some(true)
    }

    fn plain_class(&self) -> String {
        let (look, tone) = (&self.look, self.tone());
        look.finish(&cx(&[
            "relative flex h-full w-full min-w-0 flex-col transition duration-300",
            panel_round(look.radius_or(Radius::Xl)),
            &surface(look).0,
            look.pick(PADS),
            if self.popular() { "ring-2 shadow-2xl lg:-translate-y-2" } else { "" },
            if self.popular() { tone.ring } else { "" },
            if self.popular() { tone.shadow } else { "" },
        ]))
    }

    fn pill(&self) -> Option<Part<N>> {
        let words = self.badge.clone().or_else(|| self.popular().then(|| "Most popular".to_string()))?;
        let paint = if self.filled() { "bg-white text-stone-900".to_string() } else { calm(self.tone().solid) };
        let class = cx(&["absolute -top-3 left-1/2 z-10 inline-flex -translate-x-1/2 items-center gap-1 whitespace-nowrap rounded-full px-3 py-1 text-xs font-semibold shadow-md [&_svg]:size-3.5", &paint, self.tone().shadow]);
        Some(part("span", class).add(Kid::from(Visual::from(icons::sparkles()))).say(words))
    }

    fn title(&self, class: &str) -> Option<Part<N>> {
        let tag = ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(level_of(self.level, 3)) - 1];
        self.name.clone().map(|name| part(tag, class).say(name))
    }

    fn price_classes(&self, usual: &str) -> String {
        crate::tw(&cx(&[usual, if self.filled() || self.skin().is_some() { "" } else { "text-stone-950 dark:text-white" }]), self.price_class.as_deref())
    }

    fn act_class(&self, wraps: &str) -> String {
        let popular = self.popular();
        let tinted = popular || self.look.color.is_some() || !self.extra();
        let (color, variant) = (self.look.color_or(Color::Primary), if popular { Variant::Solid } else { Variant::Outline });
        let size = if matches!(self.lay(), "compact" | "row") { crate::Size::Sm } else { crate::Size::Md };
        let own = cx(&[wraps, if self.filled() { ON_FILL } else { "" }, self.action_class.as_deref().unwrap_or_default()]);
        crate::kit::button::classes(&Look { color: Some(if tinted { color } else { Color::Default }), variant: Some(variant), size, words: vec!["full"], class: Some(own), ..Look::default() }, false, false)
    }

    fn simple(mut self) -> Part<N> {
        let filled = self.filled();
        let cta = match (self.cta.take(), self.href.take()) {
            (Some(cta), _) => Some(part("div", "mt-6 grid").add(Kid::Own(cta))),
            (None, Some(href)) => Some(part("div", "mt-6 grid").add(part("a", self.act_class("")).set("href", href).say(self.action.clone().unwrap_or_else(|| "Get started".into())))),
            _ => None,
        };
        let features = self.features.take().map(|all| {
            let check = if filled { "opacity-90" } else { self.tone().text };
            let class = crate::tw(&cx(&["mt-8 grid gap-3 text-sm leading-6", if filled { "" } else { "text-stone-700 dark:text-stone-300" }]), self.features_class.as_deref());
            part("ul", class).set("role", "list").all(all.0.into_iter().map(|item| match item.mark {
                Mark::No => part("li", "flex gap-3 opacity-60")
                    .add(sign("mt-0.5 inline-flex shrink-0 [&_svg]:size-5", icons::x()))
                    .add(part("span", "line-through decoration-current/40").add(part("span", "sr-only").say("Not included: ")).say(item.text)),
                _ => part("li", "flex gap-3").add(sign(&cx(&["mt-0.5 inline-flex shrink-0 [&_svg]:size-5", check]), icons::check())).add(part("span", "min-w-0").say(item.text)),
            }))
        });
        let name = cx(&["text-base font-semibold leading-7", if filled { "" } else if self.popular() { self.tone().ink } else { "text-stone-950 dark:text-white" }]);
        let price = self.price.take().map(|price| {
            part("p", "mt-6 flex flex-wrap items-baseline gap-x-1")
                .add(part("span", self.price_classes("text-4xl font-semibold tabular-nums tracking-[-0.04em] sm:text-5xl")).say(price))
                .all(self.per.take().map(|per| part("span", cx(&["text-sm font-medium", muted(filled)])).say(per)))
        });
        let mut root = part("div", self.plain_class())
            .put("id", self.look.id.clone())
            .all(self.popular().then(|| self.pill()).flatten())
            .all(self.title(&name))
            .all(self.text.take().map(|text| part("p", cx(&["mt-2 text-sm leading-6", muted(filled)])).say(text)))
            .all(price)
            .all(cta)
            .all(features)
            .all(std::mem::take(&mut self.kids).into_iter().map(Kid::Own));
        root.main = true;
        root
    }

    pub fn format(&self) -> Format {
        let mut format = Format::new(None, Some(self.currency.as_deref().unwrap_or("USD")), self.locale.as_deref());
        format.decimals = self.decimals.map(|places| places.get().clamp(0.0, 9.0) as usize);
        format
    }

    pub fn shown(&self) -> Shown {
        let format = self.format();
        let places = format.coin.as_ref().map_or(2, |(_, places)| *places);
        let mut now = Shown { per: self.per.clone(), was: self.was.map(Num::get), save: self.save.clone(), billed: self.billed.clone(), ..Shown::default() };
        if let Some(text) = self.price.clone().or_else(|| self.custom.clone()) {
            now.text = Some(text);
            return now;
        }
        if self.has("free") {
            now.text = Some("Free".into());
            return now;
        }
        let yearly = self.period.as_deref().map(str::to_lowercase).is_some_and(|name| name.starts_with("year") || name.starts_with("annual"));
        let seats = self.seats.map_or(1.0, |seats| seats.get().max(0.0));
        let month = self.monthly.or(self.amount).map(|price| Cash::of(price.get()).times(seats));
        let year = self.yearly.map(|price| Cash::of(price.get()).times(seats)).filter(|_| yearly || month.is_none());
        now.amount = match (year, month) {
            (Some(year), Some(month)) => {
                let before = month.times(12.0);
                let saved = before.less(year).floor();
                now.per = now.per.or_else(|| Some("/month".into()));
                now.billed = now.billed.or_else(|| Some(format!("{} billed yearly", format.write(year.get()))));
                if !saved.zero() {
                    now.was = now.was.or(Some(month.get()));
                    now.save = now.save.or_else(|| Some(format!("Save {}", format.write(saved.get()))));
                }
                Some(year.over(12.0).near(places).get())
            }
            (Some(year), None) => {
                now.per = now.per.or_else(|| Some("/year".into()));
                Some(year.get())
            }
            (None, Some(month)) => {
                now.per = now.per.or_else(|| self.monthly.is_some().then(|| "/month".into()));
                Some(month.get())
            }
            _ => None,
        };
        if let (Some(amount), Some(was), None) = (now.amount, now.was, &now.save) {
            let share = Cash::of(was).less(Cash::of(amount)).share(Cash::of(was));
            now.save = (share > 0).then(|| format!("Save {share}%"));
        }
        if self.has("lifetime") {
            now.per = now.per.or_else(|| Some("once".into()));
            now.billed = now.billed.or_else(|| Some("One payment".into()));
        }
        if let (Some(unit), Some(seats), None) = (self.monthly.or(self.amount), self.seats, &now.billed) {
            now.billed = Some(format!("{} a seat, {} {}", format.write(unit.get()), count(seats.get()), if seats.get() == 1.0 { "seat" } else { "seats" }));
        }
        now
    }

    pub fn long(&self) -> usize {
        let (now, format) = (self.shown(), self.format());
        let main = now.text.as_deref().map_or_else(|| now.amount.map_or(0, |amount| letters(&format.write(amount))), letters);
        main + now.was.map_or(0, |was| letters(&format.write(was)) / 2) + now.per.as_deref().map_or(0, |per| (letters(per) + 2) / 4) + usize::from(self.has("from"))
    }

    fn cost(&self, long: usize) -> Part<N> {
        let (now, format) = (self.shown(), self.format());
        let class = self.price_classes("ot-pr-price font-semibold tabular-nums tracking-[-0.045em]");
        let price = match (&now.text, now.amount) {
            (Some(text), _) => Some(part("span", class).set("data-text", "").say(text.clone())),
            (_, Some(amount)) => {
                let text = format.write(amount);
                let seen = if self.has("still") { part("span", "").set("aria-hidden", "true").say(text.clone()) } else { cells(&text, self.has("count_up")) };
                Some(part("span", class).add(seen).add(part("span", "sr-only").say(text)))
            }
            _ => None,
        };
        let was = now.was.filter(|was| now.amount.map_or(true, |amount| *was > amount)).map(|was| part("del", "ot-pr-was").key("was").add(part("span", "sr-only").say("Before: ")).say(format.write(was)));
        let line = part("p", "ot-pr-line")
            .all(self.has("from").then(|| part("span", "ot-pr-from").say("From")))
            .all(price)
            .all(was)
            .all(now.per.filter(|per| !per.is_empty()).map(|per| part("span", "ot-pr-per").say(per)));
        let left = self.left.filter(|left| *left > 0).map(|left| part("span", "ot-pr-ends").add(Kid::from(Visual::from(icons::clock()))).say(lasting(left)));
        let save = now.save.filter(|text| !text.is_empty()).map(|text| part("span", "ot-pr-save").key(text.clone()).say(text));
        let billed = now.billed.filter(|text| !text.is_empty()).map(|text| part("span", "ot-pr-billed").say(text));
        let tax = self.tax.clone().map(|text| part("span", "ot-pr-billed").say(text));
        let each = self.seat_text.clone().map(|text| part("p", "ot-pr-each").add(part("span", "ot-pr-billed").say(text)));
        let below = billed.is_some() || save.is_some() || left.is_some() || tax.is_some();
        part("div", "ot-pr-cost").set("data-long", long.clamp(4, 30).to_string()).add(line).all(below.then(|| part("p", "ot-pr-below").all(billed).all(save).all(tax).all(left))).all(each)
    }

    pub fn rows(&self) -> usize {
        let all = self.features.as_ref().map_or(0, |all| all.0.len());
        self.more.map_or(all, |more| all.min(more.get().max(1.0) as usize))
    }

    fn acts(&mut self, seat: Seat) -> Option<Part<N>> {
        let picks = self.onpick.is_some() || seat.at.is_some() && !seat.quiet && self.href.is_none();
        let words = self.action.clone().unwrap_or_else(|| {
            let usual = match (self.has("current"), self.has("sold_out"), self.picked) {
                (true, ..) => "Current plan",
                (_, true, _) => "Sold out",
                (.., Some(true)) => "Selected",
                (.., Some(false)) => "Choose plan",
                _ if self.trial.is_some() => "Start free trial",
                _ => "Get started",
            };
            usual.into()
        });
        let class = self.act_class(if matches!(self.lay(), "compact" | "row") { "h-auto min-h-8 whitespace-normal py-1" } else { "h-auto min-h-10 whitespace-normal py-1.5" });
        let on= self.picked == Some(true);
        let main = match self.cta.take() {
            Some(cta) => Some(part("div", "grid").add(Kid::Own(cta))),
            None if self.off() => Some(part("button", cx(&[&class, "ot-pr-go"])).set("type", "button").set("disabled", "").all(self.has("current").then(|| sign("", icons::check()))).say(words)),
            None => match self.href.take() {
                Some(href) => Some(part("a", cx(&[&class, "ot-pr-go"])).set("href", href).say(words)),
                None if picks => Some(
                    part("button", cx(&[&class, "ot-pr-go"]))
                        .set("type", "button")
                        .put("aria-pressed", self.picked.map(|on| on.to_string()))
                        .put("aria-label", self.name.clone().map(|name| format!("{words}: {name}")))
                        .on("click", Act::Price(seat.at.map_or(Deed::Pick, Deed::Choose)))
                        .all(on.then(|| sign("ot-pr-in", icons::check())))
                        .say(words),
                ),
                None => None,
            },
        };
        let second = self.cta2.take().map(|cta| part("div", "grid").add(Kid::Own(cta))).or_else(|| {
            self.action2.take().map(|words| {
                let class = cx(&["ot-pr-second", FOCUS_RING, self.tone().focus]);
                match self.href2.take() {
                    Some(href) => part("a", class).set("href", href).say(words),
                    None => part("span", "ot-pr-under").say(words),
                }
            })
        });
        let days = self.trial.map(Num::get).filter(|days| *days > 0.0).map(|days| format!("Free for {} {}", count(days), if days == 1.0 { "day" } else { "days" }));
        let under = match (days, self.note.take()) {
            (Some(days), Some(note)) => Some(format!("{days}. {note}")),
            (days, note) => days.or(note),
        };
        let any = main.is_some() || second.is_some() || under.is_some();
        (any || seat.at.is_some()).then(|| part("div", "ot-pr-act").all(main).all(second).all(under.map(|text| part("p", "ot-pr-under").say(text))))
    }

    fn item(&self, item: Included) -> Part<N> {
        if item.mark == Mark::Head {
            return part("li", "ot-pr-head").say(item.text);
        }
        let before = match item.mark {
            Mark::No => Some("Not included: "),
            Mark::Soon => Some("Coming soon: "),
            _ => None,
        };
        let words = part("span", "ot-pr-word").all(before.map(|text| part("span", "sr-only").say(text))).say(item.text.clone());
        part("li", "ot-pr-item")
            .when(item.mark == Mark::No, "data-off", "")
            .when(item.strong, "data-strong", "")
            .add(tick(item.mark))
            .add(words.all(item.badge.or_else(|| (item.mark == Mark::Soon).then(|| "Soon".into())).map(|text| part("span", "ot-pr-chip").say(text))).all(item.tip.map(|tip| info(&item.text, &tip))))
    }

    fn list(&mut self) -> Vec<Part<N>> {
        let all = self.features.take().unwrap_or_default().0;
        let shown = self.more.map_or(all.len(), |more| more.get().max(1.0) as usize).min(all.len());
        let rest = all.iter().skip(shown).filter(|item| item.mark != Mark::Head).count();
        let shown = if rest == 0 { all.len() } else { shown };
        let mut rows = all.into_iter();
        let class = || crate::tw("ot-pr-list", self.features_class.as_deref());
        let first: Vec<Part<N>> = rows.by_ref().take(shown).map(|item| self.item(item)).collect();
        let more: Vec<Part<N>> = rows.map(|item| self.item(item)).collect();
        let mut out = vec![part("p", "ot-pr-lead").all(self.features_text.clone().map(Kid::Text))];
        if !first.is_empty() {
            out.push(part("ul", class()).set("role", "list").all(first));
        }
        if !more.is_empty() {
            out.push(
                part("details", "ot-pr-more")
                    .add(part("summary", "").add(part("span", "ot-pr-open").say(format!("Show {rest} more"))).add(part("span", "ot-pr-shut").say("Show less")).add(Kid::from(Visual::from(icons::chevron_down()))))
                    .add(part("ul", class()).set("role", "list").all(more)),
            );
        }
        out
    }

    fn limited(&mut self) -> Option<Part<N>> {
        let all = self.limits.take().filter(|all| !all.0.is_empty())?;
        Some(part("dl", "ot-pr-limits").all(all.0.into_iter().map(|limit| {
            let share = if limit.most > 0.0 { (limit.used / limit.most * 100.0).clamp(0.0, 100.0) } else { 0.0 };
            let metered = limit.shown.is_none();
            let shown = limit.shown.unwrap_or_else(|| format!("{} of {}", count(limit.used), count(limit.most)));
            let bar = metered.then(|| Kid::Draw(format!("<svg class=\"ot-pr-meter{}\" viewBox=\"0 0 100 4\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"100\" height=\"4\"/><rect width=\"{share:.1}\" height=\"4\"/></svg>", if share >= 90.0 { " ot-pr-full" } else { "" })));
            part("div", "").add(part("dt", "").say(limit.name)).add(part("dd", "").say(shown).all(bar))
        })))
    }

    fn end(&mut self) -> Option<Part<N>> {
        let rating = self.rating.map(|rating| {
            part("p", "ot-pr-rate")
                .add(sign("ot-pr-star", icons::star()))
                .add(part("b", "").say(Format { decimals: Some(1), ..Format::default() }.write(rating.get().clamp(0.0, 5.0))))
                .add(part("span", "sr-only").say(" out of 5 stars, "))
                .all(self.reviews.take().map(Kid::Text))
        });
        let guarantee = self.guarantee.take().map(|text| part("p", "ot-pr-safe").add(sign("", icons::shield_check())).say(text));
        let pays = self.pays.take().map(|all| part("ul", "ot-pr-pays").set("role", "list").set("aria-label", "Ways to pay").all(all.0.into_iter().map(|name| part("li", "").say(name))));
        let kids: Vec<Kid<N>> = std::mem::take(&mut self.kids).into_iter().map(Kid::Own).collect();
        let any = rating.is_some() || guarantee.is_some() || pays.is_some() || !kids.is_empty();
        any.then(|| part("div", "ot-pr-end").all(rating).all(guarantee).all(pays).all(kids))
    }

    fn class(&self, seat: Seat) -> String {
        let look = &self.look;
        let lay = self.lay();
        let free = seat.joined || lay == "minimal";
        let panel = if self.skin().is_some() || free { String::new() } else { surface(look).0 };
        let pad = if matches!(lay, "compact" | "row") { look.pick(TIGHT) } else { look.pick(PADS) };
        let own = self.has("sketch") || self.has("paper") || lay == "receipt";
        let glow = self.popular() && (self.form("glow") || seat.at.is_some() && !seat.joined);
        look.finish(&cx(&[
            "ot-pr group/pricing relative min-w-0 w-full transition duration-300",
            if seat.at.is_some() { "" } else { "h-full" },
            if self.filled() { FILLED } else { MIXES },
            if free { "rounded-none" } else if own && look.radius.is_none() { "" } else { panel_round(look.radius_or(Radius::Xl)) },
            if self.skin().is_some() || !free { "" } else { "text-stone-900 dark:text-stone-100" },
            &panel,
            if lay == "minimal" || seat.at.is_some() { "" } else { pad },
            if self.popular() && seat.at.is_none() && self.popular.is_none() { "ring-2 shadow-2xl" } else { "" },
            if self.popular() && seat.at.is_none() && self.popular.is_none() { self.tone().ring } else { "" },
            if self.popular() && seat.at.is_none() && self.popular.is_none() || glow { self.tone().shadow } else { "" },
        ]))
    }

    pub fn body(mut self, seat: Seat, long: usize) -> Part<N> {
        let lay = self.lay();
        let popular = self.popular();
        let beam = self.form("beam");
        let edge = self.form("edge") || popular && seat.at.is_none() && self.popular.is_none() && !self.form("ribbon") && !matches!(lay, "row" | "compact" | "minimal");
        let chip = self.badge.clone().or_else(|| popular.then(|| "Most popular".to_string()));
        let band = self.form("ribbon");
        let badge = chip.filter(|_| !edge && !band).map(|text| part("span", "ot-pr-badge").say(text));
        let art = self.art.take().map(|kind| part("div", "ot-pr-art").set("aria-hidden", "true").add(Kid::Draw(art::art(&kind, self.name.as_deref().unwrap_or("plan"), self.look.color.map(css::named)))));
        let icon = self.icon.take().map(|icon| sign("ot-pr-icon", icon));
        let name = self.title("ot-pr-name");
        let head = part("div", "ot-pr-top").all(art).all(icon).add(part("div", "ot-pr-row").all(name).all(badge)).all(self.text.take().map(|text| part("p", "ot-pr-text").say(text)));
        let cost = self.cost(long);
        let limits = self.limited();
        let reason = self.reason.take().map(|text| part("p", "ot-pr-why").add(sign("", icons::sparkles())).add(part("span", "").say(text)));
        let waits = self.waits();
        let acts = self.acts(seat);
        let mut list = self.list();
        let items = list.iter().any(|one| one.tag == "ul" || one.tag == "details") || self.features_text.is_some();
        let end = self.end();
        let set = seat.at.is_some();
        let mut root = hue(part(if set { "li" } else { "div" }, self.class(seat)), &self.look)
            .put("id", self.look.id.clone())
            .set("data-lay", lay)
            .set("data-size", self.look.size.name())
            .put("data-skin", self.skin().map(String::from))
            .when(self.filled(), "data-filled", "")
            .when(popular, "data-popular", "")
            .when(self.form("tinted"), "data-tinted", "")
            .when(self.form("raised"), "data-raised", "")
            .when(self.form("glow") || popular && set && !seat.joined, "data-glow", "")
            .when(self.has("center"), "data-center", "")
            .when(self.has("disabled") || self.has("sold_out"), "data-off", "")
            .when(self.picked == Some(true), "data-picked", "")
            .when(waits, "data-wait", "")
            .when(waits, "aria-busy", "true")
            .all(beam.then(|| part("span", "ot-pr-beam").set("aria-hidden", "true").add(part("b", "").add(part("i", ""))).add(part("i", ""))))
            .all(band.then(|| part("span", "ot-pr-band").add(part("span", "").say(self.badge.clone().unwrap_or_else(|| "Popular".into())))))
            .all(edge.then(|| self.pill()).flatten());
        if set {
            root = root.add(head).add(cost).all(acts).add(part("div", "ot-pr-mid").all(limits).all(reason));
            let lead = list.remove(0);
            root = root.add(lead);
            let tail = list.iter().position(|one| one.tag == "details").map(|at| list.remove(at));
            root = root.add(list.pop().unwrap_or_else(|| part("div", "ot-pr-list")));
            root = root.add(part("div", "ot-pr-tail").all(tail).all(end));
        } else {
            let lead = list.remove(0);
            let rest = part("div", "ot-pr-rest").all(limits).all(reason).all(self.features_text.is_some().then_some(lead)).all(list);
            let whole = [Some(head), Some(cost), acts, (items || !rest.kids.is_empty()).then_some(rest), end].into_iter().flatten();
            root = if matches!(lay, "wide" | "split" | "row" | "ticket") { root.add(part("div", "ot-pr-lay").all(whole)) } else { root.all(whole) };
        }
        root.main = !set;
        root
    }

    pub fn draw(self) -> Part<N> {
        if !self.extra() {
            return self.simple();
        }
        let long = self.long();
        let skin = self.skin();
        let rolls = !self.has("still") && self.shown().amount.is_some();
        let (color, lay) = (self.look.color_or(Color::Primary), self.lay());
        let root = self.body(Seat::default(), long);
        let sheet = css::one(&root, color, skin, lay, rolls);
        root.add(part("style", "").say(sheet))
    }

    pub fn wake(&mut self, clock: impl Fn() -> (f64, String, String)) {
        if let Some(ends) = &self.ends {
            let (now, day, time) = clock();
            self.left = Some(super::badge::count::until(ends, now, &day, &time));
        }
    }

    pub fn calls(&mut self) -> Calls {
        Calls { pick: self.onpick.clone(), choose: Vec::new() }
    }
}

#[derive(Clone, Default)]
pub struct Calls {
    pub pick: Option<Run>,
    pub choose: Vec<Run>,
}

impl Calls {
    pub fn run(&self, act: &Act) {
        let call = match act {
            Act::Price(Deed::Pick) => self.pick.as_ref(),
            Act::Price(Deed::Choose(at)) => self.choose.get(*at),
            _ => None,
        };
        if let Some(call) = call {
            call();
        }
    }
}

#[macro_export]
macro_rules! pricing {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__pricing!(@wire $o $p $a $b) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start pricing Pricing; name: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start pricing Pricing; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pricing {
    (@wire [] $p:ident $a:tt $b:tt) => {{
        let __calls = $p.calls();
        $crate::__price_node!($p.draw(), __calls, $a)
    }};
    (@wire [ends $($r:tt)*] $p:ident $($n:tt)*) => {{
        $crate::__price_clock!($p);
        $crate::__pricing!(@wire [$($r)*] $p $($n)*)
    }};
    (@wire [select $($r:tt)*] $p:ident $a:tt [$b:expr]) => {{
        let __bound: State<::std::string::String> = $b;
        let __mine = $p.select.clone().unwrap_or_default();
        let __told = $p.onpick.take();
        $p.picked = ::core::option::Option::Some(__bound.get() == __mine);
        $p.onpick = ::core::option::Option::Some($crate::kit::sect::runner(move || {
            __bound.set(__mine.clone());
            if let ::core::option::Option::Some(__told) = &__told {
                __told();
            }
        }));
        $crate::__pricing!(@wire [$($r)*] $p $a [])
    }};
    (@wire [$k:tt $($r:tt)*] $($n:tt)*) => { $crate::__pricing!(@wire [$($r)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __price_clock {
    ($p:ident) => {
        $p.wake(|| {
            let (__now, __zone) = (now(), ::core::option::Option::Some("sv-SE"));
            (__now, format::date(__now, format::Style::Short, __zone).to_string(), format::time(__now, format::Style::Medium, __zone).to_string())
        });
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __price_node {
    ($part:expr, $calls:expr, [$($a:tt)*]) => {{
        fn __node(part: $crate::kit::tick::Part<Node>, calls: &$crate::kit::pricing::Calls, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let __mine = calls.clone();
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |_: ::otttter::Event| __mine.run(&__act))) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, calls, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if let ::core::option::Option::Some(__mine) = __mine {
                __made = $crate::__pk_merge!(__made, __mine);
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __node($part, &$calls, &mut __own)
    }};
}
