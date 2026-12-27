use std::cell::OnceCell;
use std::rc::Rc;

use super::cash::{spot, Cash, Rate};
use super::deal::{best, count, Coupon, Deal, Deals, Plan, Question, Usage, Wish};
use super::set::{PlanSet, Shop, View};
use super::Deed;
use crate::kit::form::{POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::tick::stat::figure::{cells, read, Format};
use crate::kit::tick::{button, part, sign, Act, Deeds, Engine, Kid, Mind, Part, Press, Slots};
use crate::kit::cx;
use crate::{icons, Color, Look, Variant};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub answers: Vec<Option<usize>>,
    pub draft: Option<String>,
    pub code: String,
    pub refused: Option<String>,
    pub shakes: u32,
    pub said: String,
}

type Read<T> = Box<dyn Fn() -> T>;
type Write<T> = Box<dyn Fn(T)>;

pub struct Tie<T>(OnceCell<(Read<T>, Write<T>)>);

impl<T> Default for Tie<T> {
    fn default() -> Self {
        Tie(OnceCell::new())
    }
}

impl<T: PartialEq> Tie<T> {
    pub fn tie(&self, read: impl Fn() -> T + 'static, write: impl Fn(T) + 'static) {
        self.0.get_or_init(|| (Box::new(read), Box::new(write)));
    }

    fn pull(&self, into: &mut T) {
        if let Some((read, _)) = self.0.get() {
            *into = read();
        }
    }

    fn push(&self, new: &T)
    where
        T: Clone,
    {
        if let Some((read, write)) = self.0.get() {
            if read() != *new {
                write(new.clone());
            }
        }
    }
}

#[derive(Default)]
pub struct Ties {
    pub plan: Tie<String>,
    pub period: Tie<String>,
    pub seats: Tie<f64>,
    pub currency: Tie<String>,
    pub addons: Tie<Vec<String>>,
}

pub type Wired = (Box<dyn Fn() -> Wish>, Box<dyn Fn(Wish)>);

impl Ties {
    pub fn wire(self, read: impl Fn() -> Wish + 'static, write: impl Fn(Wish) + 'static) -> Wired {
        let (one, two) = (Rc::new(self), Rc::new(read));
        let (ties, own) = (Rc::clone(&one), Rc::clone(&two));
        let pull = move || {
            let mut wish = own();
            ties.plan.pull(&mut wish.plan);
            ties.period.pull(&mut wish.period);
            ties.seats.pull(&mut wish.seats);
            ties.currency.pull(&mut wish.currency);
            ties.addons.pull(&mut wish.addons);
            wish
        };
        let push = move |wish: Wish| {
            one.plan.push(&wish.plan);
            one.period.push(&wish.period);
            one.seats.push(&wish.seats);
            one.currency.push(&wish.currency);
            one.addons.push(&wish.addons);
            if two() != wish {
                write(wish);
            }
        };
        (Box::new(pull), Box::new(push))
    }
}

pub struct Kit {
    p: PlanSet<()>,
    uid: String,
    shop: Shop,
    stops: Vec<f64>,
}

struct Seg<'a> {
    name: &'a str,
    label: &'a str,
    at: usize,
}

impl Kit {
    pub fn new<N>(p: PlanSet<N>, uid: &str) -> (Kit, Slots<N>) {
        let PlanSet {
            look, kids, plans, label, columns, value, period, periods, currency, currencies, neat, locale, seats, seat_min, seat_max, seat_step, seat_text, usage, addons, coupons, applied, coupon_error,
            oncoupon, tax, tax_text, recommend, compare, compare_text, save_text, action, href, order, order_href, estimate_text, note, name, offset, item_class, remember, onchoose, onchange, onorder,
        } = p;
        let p = PlanSet {
            look, kids: Vec::new(), plans, label, columns, value, period, periods, currency, currencies, neat, locale, seats, seat_min, seat_max, seat_step, seat_text, usage, addons, coupons, applied, coupon_error,
            oncoupon, tax, tax_text, recommend, compare, compare_text, save_text, action, href, order, order_href, estimate_text, note, name, offset, item_class, remember, onchoose, onchange, onorder,
        };
        let shop = p.shop();
        let stops = p.stops(&shop.plans);
        (Kit { p, uid: uid.into(), shop, stops }, Slots { kids, reveal: None, panels: Vec::new() })
    }

    fn questions(&self) -> &[Question] {
        self.p.recommend.as_ref().map_or(&[], |all| &all.0)
    }

    fn usages(&self) -> &[Usage] {
        self.p.usage.as_ref().map_or(&[], |all| &all.0)
    }

    fn plan(&self, wish: &Wish) -> Option<&Plan> {
        self.shop.plans.iter().find(|plan| plan.name() == wish.plan)
    }

    fn settled(&self, wish: &Wish) -> Wish {
        let plan = if wish.plan.is_empty() && self.p.estimates() { self.p.first().plan } else { wish.plan.clone() };
        Wish { plan, ..wish.clone() }
    }

    fn range(&self) -> (f64, f64) {
        (self.stops.first().copied().unwrap_or(1.0), self.stops.last().copied().unwrap_or(1.0))
    }

    fn view(&self, mood: &Mood, wish: &Wish) -> View {
        let (till, plans) = (&self.shop.till, &self.shop.plans);
        View {
            period: till.periods.iter().position(|period| period.name == wish.period).unwrap_or(0),
            coin: till.coins.iter().position(|coin| coin.code.eq_ignore_ascii_case(&wish.currency)).unwrap_or(0),
            seats: if self.p.seated() { wish.seats.max(1.0) } else { 1.0 },
            picked: plans.iter().position(|plan| plan.name() == wish.plan),
            best: best(plans, self.questions(), &mood.answers).map(|(at, _)| at),
            handled: self.p.onchoose.is_some() || self.p.picks(),
        }
    }

    fn coupon(&self, wish: &Wish) -> Option<Coupon> {
        self.p.applied.clone().or_else(|| self.p.coupons.as_ref().and_then(|all| all.0.iter().find(|one| !wish.code.is_empty() && one.code == wish.code)).cloned())
    }

    pub fn deal(&self, mood: &Mood, wish: &Wish) -> Deal {
        let view = self.view(mood, wish);
        self.p.deal(&self.shop, &Wish { seats: view.seats, ..wish.clone() }, &view, self.coupon(wish).as_ref())
    }

    fn tell(&self, deeds: &mut Deeds<Wish>, call: &Option<Deals>, mood: &Mood, wish: &Wish) {
        if let Some(call) = call.clone() {
            let deal = self.deal(mood, wish);
            deeds.calls.push(Box::new(move || call(deal)));
        }
    }

    fn seat(&self, mood: &mut Mood, new: &mut Wish, seats: f64) {
        let (least, most) = self.range();
        new.seats = seats.round().clamp(least, most);
        mood.draft = None;
    }

    fn apply(&self, mood: &mut Mood, deeds: &mut Deeds<Wish>, new: &mut Wish) {
        let code = mood.code.trim().to_uppercase();
        let known = self.p.coupons.as_ref().and_then(|all| all.0.iter().find(|one| one.code == code));
        let refuse = |mood: &mut Mood, why: String| {
            mood.shakes = mood.shakes % 2 + 1;
            mood.said = why.clone();
            mood.refused = Some(why);
        };
        match known {
            _ if code.is_empty() => refuse(mood, "Type a code first".into()),
            Some(one) if !one.covers(self.plan(new)) => refuse(mood, format!("This code is only for {}", one.only.join(" and "))),
            Some(one) => {
                new.code = one.code.clone();
                mood.said = format!("{code} applied");
                mood.refused = None;
                mood.code.clear();
                deeds.focus = Some(format!("{}-drop", self.uid));
            }
            None if self.p.oncoupon.is_none() => refuse(mood, "This code does not work".into()),
            None => mood.refused = None,
        }
        if let Some(call) = self.p.oncoupon.clone().filter(|_| !code.is_empty()) {
            deeds.calls.push(Box::new(move || call(code)));
        }
    }

    fn seg<N>(&self, seg: &Seg, items: Vec<(String, Option<String>)>, act: impl Fn(usize) -> Deed) -> Part<N> {
        part("div", "ot-pr-seg").set("role", "radiogroup").set("aria-label", seg.label).set("data-n", items.len().clamp(1, 9).to_string()).set("data-at", seg.at.min(8).to_string()).all(items.into_iter().enumerate().map(|(at, (text, gift))| {
            let input = part("input", "")
                .set("type", "radio")
                .set("form", "")
                .set("name", format!("{}-{}", self.uid, seg.name))
                .set("value", text.clone())
                .when(at == seg.at, "checked", "")
                .on("change", Act::Price(act(at)));
            part("label", "").add(input).add(part("span", "").say(text)).all(gift.map(|gift| part("span", "ot-pr-gift").say(gift)))
        }))
    }

    fn bar<N>(&self, view: &View) -> Option<Part<N>> {
        let till = &self.shop.till;
        let coin = self.shop.coin(view);
        let periods = (till.periods.len() > 1).then(|| {
            let items = till.periods.iter().map(|period| {
                let gift = if period.months == 1 { None } else { till.boon(&self.shop.plans, period, coin, view.seats) };
                let own = self.p.save_text.clone().filter(|_| gift.is_some() && period.months == 12);
                (period.name.clone(), own.or(gift).filter(|text| !text.is_empty()))
            });
            self.seg(&Seg { name: "period", label: "Billing period", at: view.period }, items.collect(), Deed::Period)
        });
        let money = match till.coins.len() {
            0 | 1 => None,
            2 | 3 => Some(self.seg(&Seg { name: "currency", label: "Currency", at: view.coin }, till.coins.iter().map(|coin| (coin.code.clone(), None)).collect(), Deed::Coin)),
            _ => {
                let pop = format!("{}-coins", self.uid);
                let face = part("button", "ot-pr-coin")
                    .set("type", "button")
                    .set("popovertarget", pop.clone())
                    .set("aria-haspopup", "true")
                    .set("aria-label", format!("Currency: {}", coin.code))
                    .add(part("span", "ot-pr-sign").set("aria-hidden", "true").say(coin.sign()))
                    .say(coin.code.clone())
                    .add(sign("inline-flex", icons::chevron_down()));
                let list = till.coins.iter().enumerate().map(|(at, coin)| {
                    let on = at == view.coin;
                    button("", Act::Price(Deed::Coin(at)))
                        .set("id", format!("{pop}-{at}"))
                        .set("aria-pressed", on.to_string())
                        .when(on, "autofocus", "")
                        .set("popovertarget", pop.clone())
                        .set("popovertargetaction", "hide")
                        .on("keydown", Act::Price(Deed::CoinKey(at)))
                        .add(part("span", "ot-pr-sign").set("aria-hidden", "true").say(coin.sign()))
                        .add(part("span", "").say(coin.code.clone()))
                        .all(on.then(|| Kid::from(crate::Visual::from(icons::check()))))
                });
                let panel = part("div", cx(&["ot-pr-coins", POP_CARD, POP_MOTION, POP_SURFACE])).set("id", pop.clone()).set("popover", "auto").set("role", "group").set("aria-label", "Pick a currency").all(list);
                Some(part("div", "[anchor-name:--ot] [anchor-scope:--ot]").add(face).add(panel))
            }
        };
        (periods.is_some() || money.is_some()).then(|| part("div", "ot-pr-bar").all(periods).all(money))
    }

    fn fill(&self, at: usize, stops: usize) -> String {
        let share = if stops < 2 { 0.0 } else { at as f64 / (stops - 1) as f64 };
        format!("calc({:.2}% + {:.3}rem)", share * 100.0, 0.75 - 1.5 * share)
    }

    fn slider<N>(&self, id: &str, label: &str, stops: &[f64], value: f64, said: String, act: Deed) -> Part<N> {
        part("input", "ot-pr-slide")
            .set("type", "range")
            .set("form", "")
            .set("id", format!("{}-{id}", self.uid))
            .set("data-slide", id)
            .set("aria-label", label)
            .set("aria-valuetext", said)
            .set("min", "0")
            .set("max", stops.len().saturating_sub(1).to_string())
            .set("step", "1")
            .set("value", spot(stops, value).to_string())
            .on("input", Act::Price(act))
    }

    fn seats<N>(&self, mood: &Mood, view: &View) -> Option<Part<N>> {
        if !self.p.seated() {
            return None;
        }
        let label = self.p.seat_text.clone().unwrap_or_else(|| "Team size".into());
        let (least, most) = self.range();
        let seats = view.seats;
        let step = |by: i8, stuck: bool, name: &str, icon: icons::Icon| {
            button("", Act::Price(Deed::SeatStep(by))).set("aria-label", name).set("aria-disabled", stuck.to_string()).add(Kid::from(crate::Visual::from(icon)))
        };
        let typed = part("input", "")
            .set("type", "text")
            .set("inputmode", "numeric")
            .set("autocomplete", "off")
            .set("form", "")
            .set("id", format!("{}-seats", self.uid))
            .set("aria-label", label.clone())
            .set("value", mood.draft.clone().unwrap_or_else(|| Format { kind: crate::kit::tick::stat::figure::Kind::Plain, ..Format::default() }.write(seats)))
            .on("input", Act::Price(Deed::SeatType))
            .on("change", Act::Price(Deed::SeatKeep))
            .on("keydown", Act::Price(Deed::SeatKey));
        let spin = part("div", "ot-pr-spin").add(step(-1, seats <= least, "One seat less", icons::minus())).add(typed).add(step(1, seats >= most, "One seat more", icons::plus()));
        let words = if seats == 1.0 { "1 person".to_string() } else { format!("{} people", count(seats)) };
        let slide = (!self.p.has("stepper")).then(|| self.slider("team", &label, &self.stops, seats, words, Deed::Seat));
        let coin = self.shop.coin(view);
        let format = coin.format(None);
        let tiers = self.shop.plans.iter().find_map(|plan| match &plan.rate {
            Rate::Volume(tiers) | Rate::Graduated(tiers) if tiers.len() > 1 => Some((plan, tiers)),
            _ => None,
        });
        let tiers = tiers.map(|(plan, tiers)| {
            let now = plan.rate.tier(seats);
            let all = matches!(plan.rate, Rate::Volume(_));
            part("ul", "ot-pr-tiers").set("role", "list").set("aria-label", format!("{} price for each seat", plan.title())).all(tiers.iter().enumerate().map(|(at, (after, unit))| {
                let from = after + 1.0;
                let span = tiers.get(at + 1).map_or_else(|| format!("{}+", count(from)), |(next, _)| if *next == from { count(from) } else { format!("{}\u{2013}{}", count(from), count(*next)) });
                let on = if all { now == Some(at) } else { now.is_some_and(|now| at <= now) };
                part("li", "").when(on, "data-on", "").add(part("span", "").say(span)).add(part("span", "").say(format!("{} each", format.write(self.shop.till.trade(*unit, coin).get()))))
            }))
        });
        Some(part("div", "ot-pr-seats").add(part("div", "ot-pr-over").add(part("span", "").set("aria-hidden", "true").say(label)).add(spin)).all(slide).all(tiers))
    }

    fn quiz<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let questions = self.questions();
        if questions.is_empty() {
            return None;
        }
        let asks = questions.iter().enumerate().map(|(one, question)| {
            part("fieldset", "").add(part("legend", "").say(question.text.clone())).all(question.answers.iter().enumerate().map(|(at, (text, _))| {
                let input = part("input", "")
                    .set("type", "radio")
                    .set("form", "")
                    .set("name", format!("{}-ask{one}", self.uid))
                    .set("value", text.clone())
                    .when(mood.answers.get(one) == Some(&Some(at)), "checked", "")
                    .on("change", Act::Price(Deed::Answer(one, at)));
                part("label", "ot-pr-pick").add(input).add(part("span", "").say(text.clone()))
            }))
        });
        let found = best(&self.shop.plans, questions, &mood.answers).map(|(at, why)| {
            part("div", "ot-pr-found").add(part("span", "").add(part("b", "").say(format!("{} fits you best", self.shop.plans[at].title()))).say(format!(" because you said \u{201c}{why}\u{201d}."))).add(button("", Act::Price(Deed::Again)).say("Start over"))
        });
        Some(
            part("details", "ot-pr-quiz ot-pr-card")
                .add(part("summary", "").add(sign("inline-flex", icons::sparkles())).add(part("span", "").say("Not sure? Let us help you choose")).add(sign("inline-flex", icons::chevron_down())))
                .add(part("div", "ot-pr-asks").all(asks).all(found)),
        )
    }

    fn dials<N>(&self, mood: &Mood, wish: &Wish, view: &View) -> Option<Part<N>> {
        let plan = self.plan(wish);
        let coin = self.shop.coin(view);
        let format = coin.format(None);
        let usages: Vec<Part<N>> = self.usages().iter().enumerate().map(|(at, one)| {
            let used = wish.usage.get(at).copied().unwrap_or_else(|| one.first());
            let free = one.allowed(plan);
            let unit = one.unit.clone().map_or(String::new(), |unit| format!(" {unit}"));
            let amount = format!("{}{unit}", count(used));
            let price = |price: Cash| format.write(self.shop.till.trade(price, coin).get());
            let per = if one.each == 1.0 { if one.unit.is_some() { format!("a {}", one.unit.clone().unwrap_or_default().trim_end_matches('s')) } else { "each".into() } } else { format!("per {}", count(one.each)) };
            let now = match &one.rate {
                Rate::Volume(tiers) | Rate::Graduated(tiers) => one.rate.tier(one.paid(used, free)).and_then(|at| tiers.get(at)).map_or(Cash::NONE, |tier| tier.1),
                _ => Cash::of(one.price),
            };
            let hint = part("p", "ot-pr-hint").add(part("span", "").say(one.text.clone().unwrap_or_else(|| if free > 0.0 { format!("{}{unit} included", count(free)) } else { "Pay for what you use".into() }))).add(part("span", "").say(format!("{} {per}", price(now))));
            part("div", "ot-pr-dial")
                .add(part("div", "ot-pr-over").add(part("span", "").set("aria-hidden", "true").say(one.name.clone())).add(part("output", "").set("for", format!("{}-use{at}", self.uid)).say(amount.clone())))
                .add(self.slider(&format!("use{at}"), &one.name, &one.stops(), used, amount, Deed::Usage(at)))
                .add(hint)
        }).collect();
        let adds: Vec<Part<N>> = self.p.addons.iter().flat_map(|all| all.0.iter()).enumerate().map(|(at, one)| {
            let within = one.has(plan);
            let on = within || wish.addons.contains(&one.name);
            let price = match one.percent {
                _ if within => "Included".to_string(),
                Some(percent) => format!("+{}%", count(percent)),
                None => format!("+{}{}", format.write(self.shop.till.trade(Cash::of(one.price), coin).get()), if one.seat { " a seat" } else { "" }),
            };
            part("label", "ot-pr-add")
                .when(within, "data-in", "")
                .all(one.icon.clone().map(|icon| sign("ot-pr-sign", icon)))
                .add(part("span", "").say(one.name.clone()).all(one.text.clone().map(|text| part("small", "").say(text))))
                .add(part("b", "").say(price))
                .add(part("input", "").set("type", "checkbox").set("role", "switch").set("form", "").set("aria-label", one.name.clone()).when(on, "checked", "").when(within, "disabled", "").on("change", Act::Price(Deed::Addon(at))))
        }).collect();
        let code = (self.p.coupons.is_some() || self.p.oncoupon.is_some() || self.p.applied.is_some()).then(|| self.code(mood, wish, view));
        if usages.is_empty() && adds.is_empty() && code.is_none() {
            return None;
        }
        Some(
            part("div", "ot-pr-dials ot-pr-card")
                .all((!usages.is_empty()).then(|| part("div", "ot-pr-usages").all(usages)))
                .all((!adds.is_empty()).then(|| part("div", "ot-pr-adds").set("role", "group").set("aria-label", "Extras").add(part("p", "ot-pr-title").say("Extras")).all(adds)))
                .all(code),
        )
    }

    fn code<N>(&self, mood: &Mood, wish: &Wish, view: &View) -> Part<N> {
        if let Some(one) = self.coupon(wish) {
            let format = self.shop.coin(view).format(None);
            let gives = one.text.clone().unwrap_or_else(|| {
                let local = self.shop.till.trade(Cash::of(one.amount), self.shop.coin(view));
                if one.amount > 0.0 { format!("{} off a month", format.write(local.get())) } else { format!("{}% off", count(one.percent)) }
            });
            let covers = one.covers(self.plan(wish));
            let row = part("div", "").add(part("span", "").add(Kid::from(crate::Visual::from(icons::check()))).say(one.code.clone())).add(button("", Act::Price(Deed::Drop)).set("id", format!("{}-drop", self.uid)).set("aria-label", format!("Remove {}", one.code)).say("Remove"));
            let said = part("p", "").set("data-tone", if covers { "good" } else { "bad" }).say(if covers { gives } else { format!("Only for {}", one.only.join(" and ")) });
            return part("div", "ot-pr-code").set("data-on", "").key("applied").add(row).add(said);
        }
        let id = format!("{}-code", self.uid);
        let wrong = self.p.coupon_error.clone().or_else(|| mood.refused.clone());
        let input = part("input", "")
            .set("type", "text")
            .set("form", "")
            .set("id", id.clone())
            .set("autocomplete", "off")
            .set("spellcheck", "false")
            .set("placeholder", "Enter a code")
            .set("aria-invalid", wrong.is_some().to_string())
            .put("aria-describedby", wrong.is_some().then(|| format!("{id}-error")))
            .set("value", mood.code.clone())
            .on("input", Act::Price(Deed::Code))
            .on("keydown", Act::Price(Deed::CodeKey));
        part("div", "ot-pr-code")
            .key("typing")
            .when(mood.shakes > 0, "data-shake", &mood.shakes.to_string())
            .add(part("label", "ot-pr-title").set("for", id.clone()).say("Coupon"))
            .add(part("div", "").add(input).add(button("", Act::Price(Deed::Apply)).say("Apply")))
            .all(wrong.map(|text| part("p", "").set("id", format!("{id}-error")).set("data-tone", "bad").say(text)))
    }

    fn receipt<N>(&self, wish: &Wish, view: &View, deal: &Deal) -> Part<N> {
        let format = self.shop.coin(view).format(None);
        let write = |value: f64| format.write(value);
        let period = self.shop.period(view);
        let plans = &self.shop.plans;
        let tabs = (2..=4).contains(&plans.len()).then(|| self.seg(&Seg { name: "plan", label: "Plan", at: view.picked.unwrap_or(0) }, plans.iter().map(|plan| (plan.title(), None)).collect(), Deed::Plan));
        let line = |name: String, note: String, sum: f64, cut: bool| {
            part("div", "")
                .key(name.clone())
                .when(cut, "data-cut", "")
                .add(part("dt", "").all((!cut).then(|| part("i", "").set("aria-hidden", "true"))).add(part("span", "").say(name)).all((!note.is_empty()).then(|| part("small", "").say(note))))
                .add(part("dd", "").say(write(if cut { -sum } else { sum })))
        };
        let lines = deal.lines.iter().map(|one| line(one.name.clone(), one.note.clone(), one.sum, false));
        let cut = (deal.discount > 0.0).then(|| line(format!("Coupon {}", deal.coupon), String::new(), deal.discount, true));
        let tax = (deal.tax > 0.0).then(|| {
            let name = self.p.tax_text.clone().unwrap_or_else(|| "Tax".into());
            part("div", "").key("tax").add(part("dt", "").add(part("span", "").say(name)).add(part("small", "").say(format!("{}%", count(self.shop.till.tax))))).add(part("dd", "").say(write(deal.tax)))
        });
        let parts = part("div", "ot-pr-parts").set("aria-hidden", "true").all(deal.lines.iter().map(|_| part("i", "")));
        let total = if deal.custom {
            part("b", "").say(deal.text.clone())
        } else {
            part("b", "").add(cells(&deal.text, false)).add(part("span", "sr-only").say(deal.text.clone()))
        };
        let below = match (deal.custom, period.months) {
            (true, _) => "We work out a price with you.".to_string(),
            (_, 0) => "One payment.".to_string(),
            (_, 1) if deal.saved > 0.0 => format!("You save {} a month.", write(deal.saved)),
            (_, 1) => "Billed every month.".to_string(),
            _ if deal.saved > 0.0 => format!("{} a month. You save {}.", write(deal.monthly), write(deal.saved)),
            _ => format!("That is {} a month.", write(deal.monthly)),
        };
        let class = crate::kit::button::classes(&Look { color: Some(self.p.look.color_or(Color::Primary)), variant: Some(Variant::Solid), words: vec!["full"], ..Look::default() }, false, false);
        let words = self.p.order.clone().unwrap_or_else(|| if deal.custom { "Contact sales".into() } else { "Continue".into() });
        let out = self.plan(wish).and_then(|plan| plan.fits(view.seats)).filter(|_| self.p.seated());
        let order = match (&self.p.order_href, &self.p.onorder) {
            (_, Some(_)) => Some(button(&class, Act::Price(Deed::Order)).when(out.is_some(), "disabled", "").say(out.unwrap_or(words))),
            (Some(href), _) => Some(part("a", class).set("href", href.clone()).say(words)),
            _ => None,
        };
        part("section", "ot-pr-bill ot-pr-card")
            .set("aria-label", "Your estimate")
            .add(part("p", "ot-pr-title").say(self.p.estimate_text.clone().unwrap_or_else(|| "Your estimate".into())))
            .all(tabs)
            .add(part("dl", "ot-pr-lines").all(lines).all(cut).all(tax))
            .all((!deal.custom && deal.lines.len() > 1).then_some(parts))
            .add(part("div", "ot-pr-sum").add(part("span", "").say(format!("Total {}", period.word()))).add(total).add(part("p", "").say(below)))
            .all(order)
    }

    fn hidden<N>(&self, deal: &Deal) -> Vec<Part<N>> {
        let Some(name) = &self.p.name else { return Vec::new() };
        let one = |name: String, value: String| part("input", "").set("type", "hidden").set("name", name).set("value", value);
        let mut all = vec![one(name.clone(), deal.plan.clone()), one(format!("{name}-period"), deal.period.clone()), one(format!("{name}-currency"), deal.currency.clone())];
        if self.p.seated() {
            all.push(one(format!("{name}-seats"), Cash::of(deal.seats).get().to_string()));
        }
        all.extend(deal.addons.iter().map(|addon| one(format!("{name}-addon"), addon.clone())));
        all.extend(deal.usage.iter().map(|(usage, amount)| one(format!("{name}-usage"), format!("{usage}={amount}"))));
        if !deal.coupon.is_empty() {
            all.push(one(format!("{name}-coupon"), deal.coupon.clone()));
        }
        all
    }

    fn moving(&self, wish: &Wish, view: &View, deal: &Deal) -> String {
        let own = format!(".ot-pr-{}", self.uid);
        let mut css = String::new();
        if self.p.seated() && !self.p.has("stepper") {
            css.push_str(&format!("{own} [data-slide=team]{{--pr-fill:{}}}", self.fill(spot(&self.stops, view.seats), self.stops.len())));
        }
        for (at, one) in self.usages().iter().enumerate() {
            let stops = one.stops();
            let used = wish.usage.get(at).copied().unwrap_or_else(|| one.first());
            css.push_str(&format!("{own} [data-slide=use{at}]{{--pr-fill:{}}}", self.fill(spot(&stops, used), stops.len())));
        }
        if deal.lines.len() > 1 {
            let all: f64 = deal.lines.iter().map(|line| line.sum).sum();
            for (at, line) in deal.lines.iter().enumerate() {
                css.push_str(&format!("{own} .ot-pr-parts>i:nth-child({}){{--pr-w:{:.3}}}", at + 1, if all > 0.0 { line.sum / all * 100.0 } else { 0.0 }));
            }
        }
        css
    }
}

impl Engine for Kit {
    type Value = Wish;

    fn act(&self, mind: &mut Mind, value: &Wish, act: &Act, press: &Press) -> Deeds<Wish> {
        let mut deeds = Deeds::default();
        let Act::Price(deed) = act else { return deeds };
        let value = &self.settled(value);
        let mood = &mut mind.price;
        let mut new = value.clone();
        let till = &self.shop.till;
        match deed {
            Deed::Period(at) => {
                if let Some(period) = till.periods.get(*at) {
                    new.period = period.name.clone();
                    mood.said = format!("{} prices", period.name);
                }
            }
            Deed::Coin(at) => {
                if let Some(coin) = till.coins.get(*at) {
                    new.currency = coin.code.clone();
                    mood.said = format!("Prices in {}", coin.code);
                }
            }
            Deed::CoinKey(at) => {
                let all = till.coins.len();
                let to = match press.key.as_str() {
                    "ArrowDown" => (at + 1) % all,
                    "ArrowUp" => (at + all - 1) % all,
                    "Home" => 0,
                    "End" => all - 1,
                    _ => return deeds,
                };
                deeds.focus = Some(format!("{}-coins-{to}", self.uid));
            }
            Deed::Seat => {
                if let Some(seats) = press.value.trim().parse::<f64>().ok().and_then(|at| self.stops.get(at.max(0.0) as usize)) {
                    self.seat(mood, &mut new, *seats);
                }
            }
            Deed::SeatStep(by) => {
                let step = self.p.seat_step.map_or(1.0, |step| step.get().max(1.0));
                let seats = self.view(mood, value).seats + f64::from(*by) * step;
                self.seat(mood, &mut new, seats);
                mood.said = format!("{} seats", count(new.seats));
            }
            Deed::SeatType => {
                let (least, most) = self.range();
                if let Some(seats) = read(&press.value).filter(|seats| (least..=most).contains(seats)) {
                    new.seats = seats.round();
                }
                mood.draft = Some(press.value.clone());
            }
            Deed::SeatKey => match press.key.as_str() {
                "ArrowUp" | "ArrowDown" => return self.act(mind, value, &Act::Price(Deed::SeatStep(if press.key == "ArrowUp" { 1 } else { -1 })), press),
                "Enter" => return self.act(mind, value, &Act::Price(Deed::SeatKeep), press),
                "Escape" => mood.draft = None,
                _ => return deeds,
            },
            Deed::SeatKeep => {
                if let Some(seats) = mood.draft.as_deref().and_then(read) {
                    self.seat(mood, &mut new, seats);
                }
                mood.draft = None;
            }
            Deed::Usage(at) => {
                let all = self.usages();
                let stop = all.get(*at).and_then(|one| press.value.trim().parse::<f64>().ok().and_then(|to| one.stops().get(to.max(0.0) as usize).copied()));
                if let Some(stop) = stop {
                    new.usage.resize_with(all.len(), || f64::NAN);
                    for (amount, one) in new.usage.iter_mut().zip(all) {
                        if amount.is_nan() {
                            *amount = one.first();
                        }
                    }
                    new.usage[*at] = stop;
                }
            }
            Deed::Addon(at) => {
                if let Some(one) = self.p.addons.as_ref().and_then(|all| all.0.get(*at)).filter(|one| !one.has(self.plan(value))) {
                    let had = new.addons.contains(&one.name);
                    new.addons.retain(|name| *name != one.name);
                    if !had {
                        new.addons.push(one.name.clone());
                    }
                    mood.said = format!("{} {}", one.name, if had { "removed" } else { "added" });
                }
            }
            Deed::Code => {
                mood.code = press.value.clone();
                mood.refused = None;
            }
            Deed::CodeKey if press.key == "Enter" => self.apply(mood, &mut deeds, &mut new),
            Deed::Apply => self.apply(mood, &mut deeds, &mut new),
            Deed::Drop => {
                new.code.clear();
                mood.said = "Coupon removed".into();
                deeds.focus = Some(format!("{}-code", self.uid));
                if let Some(call) = self.p.oncoupon.clone() {
                    deeds.calls.push(Box::new(move || call(String::new())));
                }
            }
            Deed::Answer(one, at) => {
                mood.answers.resize(self.questions().len(), None);
                if let Some(answer) = mood.answers.get_mut(*one) {
                    *answer = Some(*at);
                }
                if let Some((at, _)) = best(&self.shop.plans, self.questions(), &mood.answers) {
                    mood.said = format!("{} fits you best", self.shop.plans[at].title());
                }
            }
            Deed::Again => mood.answers.clear(),
            Deed::Choose(at) => {
                if let Some(plan) = self.shop.plans.get(*at) {
                    new.plan = plan.name();
                    mood.said = format!("{} chosen", plan.title());
                    self.tell(&mut deeds, &self.p.onchoose, mood, &new);
                }
            }
            Deed::Plan(at) => {
                if let Some(plan) = self.shop.plans.get(*at) {
                    new.plan = plan.name();
                    mood.said = format!("{} chosen", plan.title());
                }
            }
            Deed::Order => self.tell(&mut deeds, &self.p.onorder, mood, value),
            Deed::Pick | Deed::CodeKey => {}
        }
        if new != *value {
            if !matches!(deed, Deed::Usage(_) | Deed::Seat | Deed::SeatType) && self.p.estimates() {
                let deal = self.deal(mood, &new);
                mood.said = format!("{}. Total {} {}", mood.said, deal.text, self.shop.period(&self.view(mood, &new)).word());
            }
            self.tell(&mut deeds, &self.p.onchange, mood, &new);
            deeds.value = Some(new);
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Wish, slots: Slots<N>) -> Part<N> {
        let value = &self.settled(value);
        let mood = &mind.price;
        let view = self.view(mood, value);
        let deal = self.deal(mood, value);
        let (grid, rows) = self.p.grid(&self.shop, &view);
        let estimate = self.p.estimates().then(|| part("div", "ot-pr-est").all(self.dials(mood, value, &view)).add(self.receipt(value, &view, &deal)));
        let shell: PlanSet<N> = PlanSet { look: self.p.look.clone(), ..PlanSet::default() };
        let root = shell
            .shell(&format!("ot-pr-{}", self.uid))
            .put("data-top", self.p.offset.map(|offset| offset.get().clamp(0.0, 400.0).to_string()))
            .all(self.bar(&view))
            .all(self.seats(mood, &view))
            .all(self.quiz(mood))
            .all((!self.shop.plans.is_empty()).then_some(grid))
            .all(self.p.note.clone().map(|note| part("p", "ot-pr-close").say(note)))
            .all(estimate)
            .all(self.p.compared(&self.shop, &view))
            .all(slots.kids.into_iter().map(Kid::Own))
            .all(self.hidden(&deal))
            .add(part("p", "ot-pr-gone").set("role", "status").say(mood.said.clone()));
        let sheet = self.p.sheet(&root, &self.shop, rows);
        root.add(part("style", "").say(sheet)).add(part("style", "").say(self.moving(value, &view, &deal)))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        Vec::new()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone()
    }

    fn save(&self, _: &Mind, wish: &Wish) -> String {
        let usage: Vec<String> = wish.usage.iter().map(f64::to_string).collect();
        [wish.plan.clone(), wish.period.clone(), wish.seats.to_string(), wish.currency.clone(), wish.addons.join("\u{1e}"), usage.join("\u{1e}")].join("\u{1f}")
    }

    fn load(&self, _: &mut Mind, text: &str) -> Wish {
        let mut parts = text.split('\u{1f}');
        let mut next = || parts.next().unwrap_or_default();
        let first = self.p.first();
        let (plan, period, seats, currency, addons, usage) = (next(), next(), next(), next(), next(), next());
        let (least, most) = self.range();
        let known = |name: &str| self.p.addons.as_ref().is_some_and(|all| all.0.iter().any(|one| one.name == name));
        let usage: Vec<f64> = usage.split('\u{1e}').filter_map(|amount| amount.parse().ok()).filter(|amount: &f64| amount.is_finite()).collect();
        Wish {
            plan: if self.shop.plans.iter().any(|one| one.name() == plan) { plan.into() } else { first.plan },
            period: if self.shop.till.periods.iter().any(|one| one.name == period) { period.into() } else { first.period },
            seats: seats.parse::<f64>().ok().filter(|seats| seats.is_finite() && self.p.seated()).map_or(first.seats, |seats| seats.clamp(least, most)),
            currency: if self.shop.till.coins.iter().any(|one| one.code == currency) { currency.into() } else { first.currency },
            addons: addons.split('\u{1e}').filter(|name| known(name)).map(String::from).collect(),
            usage: if usage.len() == first.usage.len() { usage } else { first.usage },
            code: String::new(),
        }
    }

    fn feels(&self) -> (bool, bool) {
        (false, false)
    }
}

#[macro_export]
macro_rules! plans {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__plans!(@weigh $o $p $a $b $o) };
    ([$($v:expr),* $(,)?] $(, $($t:tt)*)?) => { $crate::__go!(@start plans PlanSet; plans: [$($v),*] $(, $($t)*)?) };
    (plans: $($t:tt)*) => { $crate::__go!(@start plans PlanSet; plans: $($t)*) };
    ($k:ident : $($t:tt)*) => { $crate::__go!(@start plans PlanSet; $k: $($t)*) };
    ($k:ident, $($t:tt)*) => { $crate::__go!(@start plans PlanSet; plans: $k, $($t)*) };
    ($v:expr $(, $($t:tt)*)?) => { $crate::__go!(@start plans PlanSet; plans: $v $(, $($t)*)?) };
    () => { $crate::__go!(@start plans PlanSet;) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __plans {
    (@weigh [] $p:ident $a:tt [] $all:tt) => {{
        $crate::__price_clock!($p);
        let __calls = $p.calls();
        $crate::__price_node!($p.light(), __calls, $a)
    }};
    (@weigh [] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [(switch) $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [(seats) $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [(stepper) $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [(pick) $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [(estimate) $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [seats $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [periods $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [currencies $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [usage $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [addons $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [coupons $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [oncoupon $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [recommend $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [remember $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [name $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [onchange $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [onorder $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [{$($k:tt)*} $($r:tt)*] $p:ident $a:tt $b:tt $all:tt) => { $crate::__plans!(@rich $p $a $b $all) };
    (@weigh [$k:tt $($r:tt)*] $($n:tt)*) => { $crate::__plans!(@weigh [$($r)*] $($n)*) };
    (@tie $t:ident $p:ident []) => {};
    (@tie $t:ident $p:ident [{plan $v:expr} $($r:tt)*]) => {
        let __bound: State<::std::string::String> = $v;
        $p.look.set_in("pick", $crate::kit::PlanSet::<()>::WORDS);
        $t.plan.tie(move || __bound.get(), move |__new| __bound.set(__new));
        $crate::__plans!(@tie $t $p [$($r)*]);
    };
    (@tie $t:ident $p:ident [{period $v:expr} $($r:tt)*]) => {
        let __bound: State<::std::string::String> = $v;
        $t.period.tie(move || __bound.get(), move |__new| __bound.set(__new));
        $crate::__plans!(@tie $t $p [$($r)*]);
    };
    (@tie $t:ident $p:ident [{currency $v:expr} $($r:tt)*]) => {
        let __bound: State<::std::string::String> = $v;
        $t.currency.tie(move || __bound.get(), move |__new| __bound.set(__new));
        $crate::__plans!(@tie $t $p [$($r)*]);
    };
    (@tie $t:ident $p:ident [{addons $v:expr} $($r:tt)*]) => {
        let __bound: State<::std::vec::Vec<::std::string::String>> = $v;
        $t.addons.tie(move || __bound.get(), move |__new| __bound.set(__new));
        $crate::__plans!(@tie $t $p [$($r)*]);
    };
    (@tie $t:ident $p:ident [{seats $v:expr} $($r:tt)*]) => {
        let __bound = $v;
        if $p.seats.is_none() {
            $p.seats = ::core::option::Option::Some($crate::Num($crate::kit::slide::read(&__bound.get())));
        }
        $t.seats.tie(move || $crate::kit::slide::read(&__bound.get()), move |__new| if let ::core::option::Option::Some(__new) = $crate::kit::slide::write(__new) { __bound.set(__new) });
        $crate::__plans!(@tie $t $p [$($r)*]);
    };
    (@tie $t:ident $p:ident [$k:tt $($r:tt)*]) => { $crate::__plans!(@tie $t $p [$($r)*]); };
    (@rich $p:ident $a:tt [$b:expr] [$($o:tt)*]) => { $crate::__plans!(@rich $p $a [] [{plan $b} $($o)*]) };
    (@rich $p:ident $a:tt [] $all:tt) => {{
        $crate::__price_clock!($p);
        let __ties = <$crate::kit::pricing::rich::Ties as ::core::default::Default>::default();
        $crate::__plans!(@tie __ties $p $all);
        let __own: State<$crate::kit::pricing::deal::Wish> = state($p.first());
        let (__read, __write) = __ties.wire(move || __own.get(), move |__new| __own.set(__new));
        $crate::__tick_run!($crate::kit::pricing::rich::Kit, $crate::kit::PlanSet<Node>, $p, __read, __write, $a)
    }};
}
