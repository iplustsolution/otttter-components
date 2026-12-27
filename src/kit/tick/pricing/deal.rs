use std::rc::Rc;

use super::cash::{ladder, spot, stops, Cash, Period, Rate, Slice, Tender};
use super::Pricing;
use crate::kit::stat::figure::Format;
use crate::{Color, Maybe, Num, Sets, Strs, Visual};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    #[default]
    Yes,
    No,
    Soon,
    Head,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Included {
    pub text: String,
    pub mark: Mark,
    pub tip: Option<String>,
    pub badge: Option<String>,
    pub strong: bool,
}

pub fn included(text: impl Into<String>) -> Included {
    let text = text.into();
    let (mark, text) = match (text.strip_prefix('~'), text.strip_prefix("# ")) {
        (Some(rest), _) => (Mark::No, rest.trim().to_string()),
        (_, Some(rest)) => (Mark::Head, rest.trim().to_string()),
        _ => (Mark::Yes, text),
    };
    Included { text, mark, ..Included::default() }
}

impl Included {
    pub fn off(mut self) -> Included {
        self.mark = Mark::No;
        self
    }

    pub fn soon(mut self) -> Included {
        self.mark = Mark::Soon;
        self
    }

    pub fn heading(mut self) -> Included {
        self.mark = Mark::Head;
        self
    }

    pub fn fresh(self) -> Included {
        self.badge("New")
    }

    pub fn badge(mut self, text: impl Maybe) -> Included {
        self.badge = text.maybe();
        self
    }

    pub fn tip(mut self, text: impl Maybe) -> Included {
        self.tip = text.maybe();
        self
    }

    pub fn strong(mut self) -> Included {
        self.strong = true;
        self
    }

    pub fn plain(&self) -> bool {
        matches!(self.mark, Mark::Yes | Mark::No) && self.tip.is_none() && self.badge.is_none() && !self.strong
    }
}

impl From<&str> for Included {
    fn from(text: &str) -> Included {
        included(text)
    }
}

impl From<String> for Included {
    fn from(text: String) -> Included {
        included(text)
    }
}

impl From<&String> for Included {
    fn from(text: &String) -> Included {
        included(text)
    }
}

impl From<&&str> for Included {
    fn from(text: &&str) -> Included {
        included(*text)
    }
}

impl From<&Included> for Included {
    fn from(one: &Included) -> Included {
        one.clone()
    }
}

macro_rules! lists {
    ($($List:ident of $One:ident;)*) => {$(
        #[derive(Clone, Debug, Default)]
        pub struct $List(pub Vec<$One>);

        impl<T: Into<$One>, const N: usize> From<[T; N]> for $List {
            fn from(items: [T; N]) -> $List {
                $List(items.into_iter().map(Into::into).collect())
            }
        }

        impl<T: Into<$One>> From<Vec<T>> for $List {
            fn from(items: Vec<T>) -> $List {
                $List(items.into_iter().map(Into::into).collect())
            }
        }

        impl<'a, T> From<&'a Vec<T>> for $List
        where
            &'a T: Into<$One>,
        {
            fn from(items: &'a Vec<T>) -> $List {
                $List(items.iter().map(Into::into).collect())
            }
        }

        impl<'a, T> From<&'a [T]> for $List
        where
            &'a T: Into<$One>,
        {
            fn from(items: &'a [T]) -> $List {
                $List(items.iter().map(Into::into).collect())
            }
        }

        impl<'a, T, const N: usize> From<&'a [T; N]> for $List
        where
            &'a T: Into<$One>,
        {
            fn from(items: &'a [T; N]) -> $List {
                $List(items.iter().map(Into::into).collect())
            }
        }
    )*};
}

lists! {
    IncludedList of Included;
    Limits of Limit;
    Plans of Plan;
    Periods of Period;
    Tenders of Tender;
    Usages of Usage;
    Addons of Addon;
    Coupons of Coupon;
    Specs of Spec;
    Questions of Question;
}

impl From<Strs> for IncludedList {
    fn from(all: Strs) -> IncludedList {
        IncludedList(all.iter().map(Included::from).collect())
    }
}

impl From<&str> for IncludedList {
    fn from(one: &str) -> IncludedList {
        IncludedList(vec![Included::from(one)])
    }
}

impl From<String> for IncludedList {
    fn from(one: String) -> IncludedList {
        IncludedList(vec![Included::from(one)])
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Limit {
    pub name: String,
    pub shown: Option<String>,
    pub used: f64,
    pub most: f64,
}

impl From<(&str, &str)> for Limit {
    fn from((name, shown): (&str, &str)) -> Limit {
        Limit { name: name.into(), shown: Some(shown.into()), ..Limit::default() }
    }
}

impl From<(&str, String)> for Limit {
    fn from((name, shown): (&str, String)) -> Limit {
        Limit { name: name.into(), shown: Some(shown), ..Limit::default() }
    }
}

impl<U: Into<Num>, M: Into<Num>> From<(&str, U, M)> for Limit {
    fn from((name, used, most): (&str, U, M)) -> Limit {
        Limit { name: name.into(), shown: None, used: used.into().get(), most: most.into().get() }
    }
}

impl From<&Limit> for Limit {
    fn from(one: &Limit) -> Limit {
        one.clone()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub card: Box<Pricing<()>>,
    pub key: Option<String>,
    pub month: Option<f64>,
    pub year: Option<f64>,
    pub at: Vec<(String, f64)>,
    pub coins: Vec<(String, Option<f64>, Option<f64>)>,
    pub rate: Rate,
    pub with: f64,
    pub extra: Option<f64>,
    pub least: Option<f64>,
    pub most: Option<f64>,
    pub allows: Vec<(String, f64)>,
}

pub fn planned(name: impl Into<String>) -> Plan {
    Plan { card: Box::new(Pricing { name: Some(name.into()), ..Pricing::default() }), ..Plan::default() }
}

macro_rules! said {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl Maybe) -> Plan {
            self.card.$name = text.maybe();
            self
        }
    )*};
}

macro_rules! marked {
    ($($name:ident)*) => {$(
        pub fn $name(mut self) -> Plan {
            self.card.look.words.push(stringify!($name));
            self
        }
    )*};
}

impl Plan {
    said!(text badge action href note reason guarantee custom art action2 href2 features_text seat_text tax ends);
    marked!(popular current disabled sold_out loading beam ribbon edge tinted from free);

    pub fn key(mut self, key: impl Into<String>) -> Plan {
        self.key = Some(key.into());
        self
    }

    pub fn name(&self) -> String {
        self.key.clone().unwrap_or_else(|| self.title())
    }

    pub fn title(&self) -> String {
        self.card.name.clone().unwrap_or_default()
    }

    pub fn amount(mut self, month: impl Into<Num>) -> Plan {
        self.month = Some(month.into().get()).filter(|value| value.is_finite());
        self
    }

    pub fn yearly(mut self, year: impl Into<Num>) -> Plan {
        self.year = Some(year.into().get()).filter(|value| value.is_finite());
        self
    }

    pub fn at(mut self, period: impl Into<String>, price: impl Into<Num>) -> Plan {
        self.at.push((period.into(), price.into().get()));
        self
    }

    fn coin(&mut self, code: &str) -> &mut (String, Option<f64>, Option<f64>) {
        let code = code.trim().to_uppercase();
        let at = self.coins.iter().position(|(known, ..)| *known == code).unwrap_or_else(|| {
            self.coins.push((code, None, None));
            self.coins.len() - 1
        });
        &mut self.coins[at]
    }

    pub fn price_in(mut self, code: &str, month: impl Into<Num>) -> Plan {
        self.coin(code).1 = Some(month.into().get());
        self
    }

    pub fn yearly_in(mut self, code: &str, year: impl Into<Num>) -> Plan {
        self.coin(code).2 = Some(year.into().get());
        self
    }

    pub fn per_seat(mut self) -> Plan {
        self.rate = Rate::Each;
        self
    }

    pub fn volume(mut self, tiers: impl Into<Sets>) -> Plan {
        self.rate = Rate::Volume(ladder(&tiers.into(), true));
        self
    }

    pub fn graduated(mut self, tiers: impl Into<Sets>) -> Plan {
        self.rate = Rate::Graduated(ladder(&tiers.into(), true));
        self
    }

    pub fn with_seats(mut self, seats: impl Into<Num>) -> Plan {
        self.with = seats.into().get().max(0.0);
        self
    }

    pub fn extra_seat(mut self, price: impl Into<Num>) -> Plan {
        self.extra = Some(price.into().get());
        self
    }

    pub fn seats(mut self, least: impl Into<Num>, most: impl Into<Num>) -> Plan {
        let (least, most) = (least.into().get(), most.into().get());
        self.least = Some(least).filter(|seats| *seats > 1.0);
        self.most = Some(most).filter(|seats| *seats > 0.0 && seats.is_finite());
        self
    }

    pub fn allow(mut self, usage: impl Into<String>, amount: impl Into<Num>) -> Plan {
        self.allows.push((usage.into(), amount.into().get().max(0.0)));
        self
    }

    pub fn trial(mut self, days: impl Into<Num>) -> Plan {
        self.card.trial = Some(days.into());
        self
    }

    pub fn more(mut self, shown: impl Into<Num>) -> Plan {
        self.card.more = Some(shown.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Plan {
        self.card.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Plan {
        self.card.look.color = Some(color.into());
        self
    }

    pub fn features(mut self, features: impl Into<IncludedList>) -> Plan {
        self.card.features = Some(features.into());
        self
    }

    pub fn limits(mut self, limits: impl Into<Limits>) -> Plan {
        self.card.limits = Some(limits.into());
        self
    }

    pub fn is(&self, word: &str) -> bool {
        self.card.look.has(word)
    }

    pub fn seated(&self) -> bool {
        self.rate != Rate::Flat || self.extra.is_some()
    }

    pub fn talks(&self) -> bool {
        self.card.custom.is_some()
    }

    pub fn fits(&self, seats: f64) -> Option<String> {
        if let Some(most) = self.most.filter(|most| seats > *most) {
            return Some(if most == 1.0 { "For one person".into() } else { format!("Up to {} seats", count(most)) });
        }
        self.least.filter(|least| seats < *least).map(|least| format!("From {} seats", count(least)))
    }
}

pub fn count(value: f64) -> String {
    Format::default().write(value)
}

impl From<&str> for Plan {
    fn from(name: &str) -> Plan {
        planned(name)
    }
}

impl<P: Into<Num>> From<(&str, P)> for Plan {
    fn from((name, price): (&str, P)) -> Plan {
        planned(name).amount(price)
    }
}

impl<P: Into<Num>, F: Into<IncludedList>> From<(&str, P, F)> for Plan {
    fn from((name, price, features): (&str, P, F)) -> Plan {
        planned(name).amount(price).features(features)
    }
}

impl From<&Plan> for Plan {
    fn from(one: &Plan) -> Plan {
        one.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Usage {
    pub name: String,
    pub text: Option<String>,
    pub unit: Option<String>,
    pub price: f64,
    pub each: f64,
    pub free: f64,
    pub rate: Rate,
    pub packs: bool,
    pub start: Option<f64>,
    pub least: f64,
    pub most: Option<f64>,
    pub step: Option<f64>,
}

pub fn usage(name: impl Into<String>) -> Usage {
    Usage { name: name.into(), text: None, unit: None, price: 0.0, each: 1.0, free: 0.0, rate: Rate::Each, packs: false, start: None, least: 0.0, most: None, step: None }
}

macro_rules! numbered {
    ($($name:ident $keep:expr;)*) => {$(
        pub fn $name(mut self, number: impl Into<Num>) -> Usage {
            let number = number.into().get();
            if number.is_finite() {
                $keep(&mut self, number);
            }
            self
        }
    )*};
}

impl Usage {
    numbered! {
        price |one: &mut Usage, number: f64| one.price = number;
        each |one: &mut Usage, number: f64| one.each = if number > 0.0 { number } else { 1.0 };
        free |one: &mut Usage, number: f64| one.free = number.max(0.0);
        start |one: &mut Usage, number: f64| one.start = Some(number.max(0.0));
        min |one: &mut Usage, number: f64| one.least = number.max(0.0);
        max |one: &mut Usage, number: f64| one.most = Some(number.max(0.0));
        step |one: &mut Usage, number: f64| one.step = Some(number).filter(|step| *step > 0.0);
    }

    pub fn text(mut self, text: impl Maybe) -> Usage {
        self.text = text.maybe();
        self
    }

    pub fn unit(mut self, unit: impl Maybe) -> Usage {
        self.unit = unit.maybe();
        self
    }

    pub fn packs(mut self) -> Usage {
        self.packs = true;
        self
    }

    pub fn volume(mut self, tiers: impl Into<Sets>) -> Usage {
        self.rate = Rate::Volume(ladder(&tiers.into(), false));
        self
    }

    pub fn graduated(mut self, tiers: impl Into<Sets>) -> Usage {
        self.rate = Rate::Graduated(ladder(&tiers.into(), false));
        self
    }

    pub fn allowed(&self, plan: Option<&Plan>) -> f64 {
        plan.and_then(|plan| plan.allows.iter().find(|(name, _)| *name == self.name)).map_or(self.free, |(_, amount)| *amount)
    }

    pub fn first(&self) -> f64 {
        self.start.unwrap_or(self.least).max(self.least)
    }

    pub fn stops(&self) -> Vec<f64> {
        let most = self.most.unwrap_or_else(|| (self.free * 20.0).max(self.first() * 4.0).max(100.0));
        stops(self.least, most, self.step.unwrap_or(1.0))
    }

    pub fn paid(&self, used: f64, free: f64) -> f64 {
        let over = Cash::of(used).less(Cash::of(free)).floor();
        if !self.packs || over.zero() {
            return over.get();
        }
        let packs = over.over(self.each).get().ceil();
        Cash::of(self.each).times(packs).get()
    }

    pub fn told(&self, used: f64, free: f64) -> String {
        let paid = self.paid(used, free);
        let amount = format!("{}{}", count(paid), self.unit.as_ref().map_or(String::new(), |unit| format!(" {unit}")));
        match (paid > 0.0, free > 0.0) {
            (false, true) => "Included".into(),
            (true, true) => format!("{amount} over {}", count(free)),
            _ if paid > used => format!("Billed as {amount}"),
            _ => amount,
        }
    }

    pub fn cost(&self, used: f64, free: f64, trade: impl Fn(Cash) -> Cash) -> Cash {
        self.rate.map(&trade).cost(trade(Cash::of(self.price)), self.paid(used, free)).over(self.each)
    }
}

impl From<&str> for Usage {
    fn from(name: &str) -> Usage {
        usage(name)
    }
}

impl<P: Into<Num>> From<(&str, P)> for Usage {
    fn from((name, price): (&str, P)) -> Usage {
        usage(name).price(price)
    }
}

impl From<&Usage> for Usage {
    fn from(one: &Usage) -> Usage {
        one.clone()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Addon {
    pub name: String,
    pub text: Option<String>,
    pub icon: Option<Visual>,
    pub price: f64,
    pub seat: bool,
    pub percent: Option<f64>,
    pub included: Vec<String>,
    pub on: bool,
}

pub fn addon(name: impl Into<String>) -> Addon {
    Addon { name: name.into(), ..Addon::default() }
}

impl Addon {
    pub fn price(mut self, price: impl Into<Num>) -> Addon {
        self.price = price.into().get();
        self
    }

    pub fn per_seat(mut self) -> Addon {
        self.seat = true;
        self
    }

    pub fn percent(mut self, percent: impl Into<Num>) -> Addon {
        self.percent = Some(percent.into().get());
        self
    }

    pub fn text(mut self, text: impl Maybe) -> Addon {
        self.text = text.maybe();
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Addon {
        self.icon = Some(icon.into());
        self
    }

    pub fn included(mut self, plan: impl Into<String>) -> Addon {
        self.included.push(plan.into());
        self
    }

    pub fn on(mut self) -> Addon {
        self.on = true;
        self
    }

    pub fn has(&self, plan: Option<&Plan>) -> bool {
        plan.is_some_and(|plan| self.included.iter().any(|name| *name == plan.name() || *name == plan.title()))
    }
}

impl<P: Into<Num>> From<(&str, P)> for Addon {
    fn from((name, price): (&str, P)) -> Addon {
        addon(name).price(price)
    }
}

impl<P: Into<Num>> From<(&str, P, &str)> for Addon {
    fn from((name, price, text): (&str, P, &str)) -> Addon {
        addon(name).price(price).text(text)
    }
}

impl From<&Addon> for Addon {
    fn from(one: &Addon) -> Addon {
        one.clone()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coupon {
    pub code: String,
    pub percent: f64,
    pub amount: f64,
    pub only: Vec<String>,
    pub text: Option<String>,
}

pub fn coupon(code: impl Into<String>) -> Coupon {
    Coupon { code: code.into().trim().to_uppercase(), ..Coupon::default() }
}

impl Coupon {
    pub fn percent(mut self, percent: impl Into<Num>) -> Coupon {
        self.percent = percent.into().get().clamp(0.0, 100.0);
        self
    }

    pub fn amount(mut self, amount: impl Into<Num>) -> Coupon {
        self.amount = amount.into().get().max(0.0);
        self
    }

    pub fn only(mut self, plan: impl Into<String>) -> Coupon {
        self.only.push(plan.into());
        self
    }

    pub fn text(mut self, text: impl Maybe) -> Coupon {
        self.text = text.maybe();
        self
    }

    pub fn covers(&self, plan: Option<&Plan>) -> bool {
        self.only.is_empty() || plan.is_some_and(|plan| self.only.iter().any(|name| *name == plan.name() || *name == plan.title()))
    }
}

impl<P: Into<Num>> From<(&str, P)> for Coupon {
    fn from((code, percent): (&str, P)) -> Coupon {
        coupon(code).percent(percent)
    }
}

impl From<&Coupon> for Coupon {
    fn from(one: &Coupon) -> Coupon {
        one.clone()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spec {
    pub name: String,
    pub cells: Vec<String>,
    pub tip: Option<String>,
    pub badge: Option<String>,
}

pub fn spec(name: impl Into<String>, cells: impl Into<Strs>) -> Spec {
    Spec { name: name.into(), cells: cells.into().0, ..Spec::default() }
}

impl Spec {
    pub fn tip(mut self, text: impl Maybe) -> Spec {
        self.tip = text.maybe();
        self
    }

    pub fn badge(mut self, text: impl Maybe) -> Spec {
        self.badge = text.maybe();
        self
    }

    pub fn same(&self, plans: usize) -> bool {
        let at = |at: usize| self.cells.get(at).map_or("no", String::as_str).trim().to_lowercase();
        (1..plans).all(|plan| at(plan) == at(0))
    }
}

impl From<&str> for Spec {
    fn from(name: &str) -> Spec {
        Spec { name: name.into(), ..Spec::default() }
    }
}

impl<C: Into<Strs>> From<(&str, C)> for Spec {
    fn from((name, cells): (&str, C)) -> Spec {
        spec(name, cells)
    }
}

impl<C: Into<Strs>> From<(&str, C, &str)> for Spec {
    fn from((name, cells, tip): (&str, C, &str)) -> Spec {
        spec(name, cells).tip(tip)
    }
}

impl From<&Spec> for Spec {
    fn from(one: &Spec) -> Spec {
        one.clone()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Question {
    pub text: String,
    pub answers: Vec<(String, String)>,
}

pub fn ask<A: Into<String>, B: Into<String>, const N: usize>(text: impl Into<String>, answers: [(A, B); N]) -> Question {
    Question { text: text.into(), answers: answers.into_iter().map(|(answer, plan)| (answer.into(), plan.into())).collect() }
}

impl<const N: usize> From<(&str, [(&str, &str); N])> for Question {
    fn from((text, answers): (&str, [(&str, &str); N])) -> Question {
        ask(text, answers)
    }
}

impl From<&Question> for Question {
    fn from(one: &Question) -> Question {
        one.clone()
    }
}

pub fn best(plans: &[Plan], questions: &[Question], answers: &[Option<usize>]) -> Option<(usize, String)> {
    let mut found: Option<(usize, String)> = None;
    for (question, answer) in questions.iter().zip(answers) {
        let Some((said, wants)) = answer.and_then(|at| question.answers.get(at)) else { continue };
        let Some(at) = plans.iter().position(|plan| plan.name() == *wants || plan.title() == *wants) else { continue };
        if found.as_ref().map_or(true, |(best, _)| at > *best) {
            found = Some((at, said.clone()));
        }
    }
    found
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wish {
    pub plan: String,
    pub period: String,
    pub seats: f64,
    pub currency: String,
    pub addons: Vec<String>,
    pub usage: Vec<f64>,
    pub code: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DealLine {
    pub name: String,
    pub note: String,
    pub sum: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deal {
    pub plan: String,
    pub period: String,
    pub months: u32,
    pub seats: f64,
    pub currency: String,
    pub addons: Vec<String>,
    pub usage: Vec<(String, f64)>,
    pub coupon: String,
    pub lines: Vec<DealLine>,
    pub discount: f64,
    pub tax: f64,
    pub total: f64,
    pub monthly: f64,
    pub saved: f64,
    pub custom: bool,
    pub text: String,
}

pub type Deals = Rc<dyn Fn(Deal)>;

pub fn dealer(tell: impl Fn(Deal) + 'static) -> Deals {
    Rc::new(tell)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bill {
    pub total: Cash,
    pub was: Cash,
    pub unit: Option<Cash>,
    pub slices: Vec<Slice>,
    pub seats: f64,
    pub over: Cash,
}

impl Bill {
    pub fn saved(&self) -> Cash {
        self.was.less(self.total).floor()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Extras<'a> {
    pub usages: &'a [Usage],
    pub addons: &'a [Addon],
    pub coupon: Option<&'a Coupon>,
}

#[derive(Clone, Debug)]
pub struct Till {
    pub periods: Vec<Period>,
    pub coins: Vec<Tender>,
    pub neat: Option<f64>,
    pub tax: f64,
}

impl Till {
    pub fn trade(&self, price: Cash, coin: &Tender) -> Cash {
        self.coins.first().map_or(price, |home| coin.trade(price, home, self.neat))
    }

    fn list(&self, plan: &Plan, coin: &Tender) -> Option<Cash> {
        let own = plan.coins.iter().find(|(code, ..)| *code == coin.code).and_then(|(_, month, _)| *month);
        own.map(Cash::of).or_else(|| plan.month.map(|month| self.trade(Cash::of(month), coin)))
    }

    fn told(&self, plan: &Plan, period: &Period, coin: &Tender) -> Option<Cash> {
        let known = plan.coins.iter().find(|(code, ..)| *code == coin.code);
        if let Some(year) = known.and_then(|(_, _, year)| *year).filter(|_| period.months == 12) {
            return Some(Cash::of(year));
        }
        let price = plan.at.iter().find(|(name, _)| *name == period.name).map(|(_, price)| *price).or(plan.year.filter(|_| period.months == 12)).map(Cash::of)?;
        match (known.and_then(|(_, month, _)| *month), plan.month.filter(|month| *month > 0.0)) {
            (Some(there), Some(here)) => Some(price.times(there).over(here).near(coin.places())),
            _ => Some(self.trade(price, coin)),
        }
    }

    fn span(&self, price: Cash, period: &Period, coin: &Tender) -> Cash {
        let whole = price.times(f64::from(period.months));
        whole.less(whole.percent(period.off)).settle(coin.places(), price)
    }

    pub fn bill(&self, plan: &Plan, period: &Period, coin: &Tender, seats: f64) -> Option<Bill> {
        let months = f64::from(period.months);
        let list = self.list(plan, coin);
        let told = self.told(plan, period, coin);
        let laddered = matches!(plan.rate, Rate::Volume(_) | Rate::Graduated(_));
        if plan.talks() || period.months == 0 && (told.is_none() || laddered) {
            return None;
        }
        let (rate, full, unit) = if laddered {
            let local = plan.rate.map(|unit| self.trade(unit, coin));
            (local.map(|unit| self.span(unit, period, coin)), local.map(|unit| unit.times(months)), Cash::NONE)
        } else {
            let unit = told.or_else(|| list.map(|list| self.span(list, period, coin)))?;
            (plan.rate.clone(), plan.rate.clone(), unit)
        };
        let base = rate.cost(unit, seats);
        let before = if laddered { full.cost(Cash::NONE, seats) } else { list.map_or(base, |list| full.cost(list.times(months), seats)) };
        let more = (seats - plan.with).max(0.0);
        let extra = plan.extra.map(|price| self.trade(Cash::of(price), coin)).unwrap_or_default();
        let over = self.span(extra, period, coin).times(more);
        let total = base.plus(over).near(coin.places());
        let was = before.plus(extra.times(months).times(more)).near(coin.places());
        let slices = rate.slices(unit, seats);
        let unit = match plan.rate {
            Rate::Flat => None,
            Rate::Each => Some(unit),
            _ if seats > 0.0 => Some(base.over(seats)),
            _ => rate.slices(unit, 1.0).first().map(|slice| slice.unit),
        };
        Some(Bill { total, was: if period.months == 0 { total } else { was }, unit, slices, seats, over })
    }

    pub fn boon(&self, plans: &[Plan], period: &Period, coin: &Tender, seats: f64) -> Option<String> {
        let bills: Vec<Bill> = plans.iter().filter_map(|plan| self.bill(plan, period, coin, seats.max(1.0))).filter(|bill| !bill.was.zero()).collect();
        let shares: Vec<u32> = bills.iter().map(|bill| bill.saved().share(bill.was)).collect();
        let top = shares.iter().copied().max().filter(|share| *share > 0)?;
        let gifts: Vec<Option<u32>> = bills.iter().map(|bill| bill.saved().exactly(bill.was.over(f64::from(period.months)))).collect();
        if let Some(Some(months)) = gifts.first().filter(|first| gifts.iter().all(|gift| gift == *first)) {
            return Some(format!("{months} month{} free", if *months == 1 { "" } else { "s" }));
        }
        Some(if shares.iter().all(|share| *share == top) { format!("Save {top}%") } else { format!("Save up to {top}%") })
    }

    pub fn quote(&self, plan: Option<&Plan>, period: &Period, coin: &Tender, wish: &Wish, extras: &Extras) -> Deal {
        let Extras { usages, addons, coupon } = *extras;
        let format = coin.format(None);
        let places = coin.places();
        let months = f64::from(period.months.max(1));
        let bill = plan.and_then(|plan| self.bill(plan, period, coin, wish.seats));
        let custom = plan.is_some() && bill.is_none();
        let mut lines: Vec<(String, String, Cash)> = Vec::new();
        if let (Some(plan), Some(bill)) = (plan, &bill) {
            let note = if plan.seated() { format!("{} {}", count(wish.seats), if wish.seats == 1.0 { "seat" } else { "seats" }) } else { String::new() };
            lines.push((plan.title(), note, bill.total));
        }
        let mut used = Vec::new();
        for (at, one) in usages.iter().enumerate() {
            let amount = wish.usage.get(at).copied().unwrap_or_else(|| one.first());
            let free = one.allowed(plan);
            let cost = one.cost(amount, free, |price| self.trade(price, coin)).times(months).near(places);
            used.push((one.name.clone(), amount));
            lines.push((one.name.clone(), one.told(amount, free), cost));
        }
        let planned = lines.iter().map(|(.., sum)| *sum).sum::<Cash>();
        for one in addons.iter().filter(|one| wish.addons.contains(&one.name) && !one.has(plan)) {
            let price = self.trade(Cash::of(one.price), coin);
            let sum = match one.percent {
                Some(percent) => planned.percent(percent),
                None => self.span(price, period, coin).times(if one.seat { wish.seats } else { 1.0 }),
            };
            let note = match (one.percent, one.seat) {
                (Some(percent), _) => format!("{}%", count(percent)),
                (_, true) => format!("{} a seat", format.write(price.get())),
                _ => String::new(),
            };
            lines.push((one.name.clone(), note, sum.near(places)));
        }
        let sum: Cash = lines.iter().map(|(.., sum)| *sum).sum();
        let taken = coupon.filter(|coupon| coupon.covers(plan)).map(|coupon| {
            let cut = sum.percent(coupon.percent).plus(self.trade(Cash::of(coupon.amount), coin).times(if coupon.amount > 0.0 { months } else { 0.0 }));
            cut.near(places).min(sum)
        });
        let discount = taken.unwrap_or_default();
        let after = sum.less(discount);
        let tax = after.percent(self.tax).near(places);
        let total = after.plus(tax);
        Deal {
            plan: plan.map(Plan::name).unwrap_or_default(),
            period: period.name.clone(),
            months: period.months,
            seats: wish.seats,
            currency: coin.code.clone(),
            addons: addons.iter().map(|one| one.name.clone()).filter(|name| wish.addons.contains(name)).collect(),
            usage: used,
            coupon: coupon.filter(|_| taken.is_some()).map(|coupon| coupon.code.clone()).unwrap_or_default(),
            lines: if custom { Vec::new() } else { lines.into_iter().map(|(name, note, sum)| DealLine { name, note, sum: sum.get() }).collect() },
            discount: discount.get(),
            tax: tax.get(),
            total: if custom { 0.0 } else { total.get() },
            monthly: if custom { 0.0 } else { total.over(months).near(places).get() },
            saved: bill.map_or(0.0, |bill| bill.saved().get()),
            custom,
            text: if custom { plan.and_then(|plan| plan.card.custom.clone()).unwrap_or_else(|| "Let's talk".into()) } else { format.write(total.get()) },
        }
    }
}

pub fn seat_stops(plans: &[Plan], least: f64, most: Option<f64>, step: f64) -> Vec<f64> {
    let edge = plans.iter().filter_map(|plan| match &plan.rate {
        Rate::Volume(tiers) | Rate::Graduated(tiers) => tiers.last().map(|(after, _)| after * 2.0),
        _ => plan.least.map(|least| least * 2.0),
    });
    let usual = edge.chain(plans.iter().filter_map(|plan| plan.most)).fold(50.0, f64::max);
    stops(least, most.unwrap_or(usual), step)
}

pub fn snap(all: &[f64], value: f64) -> f64 {
    all.get(spot(all, value)).copied().unwrap_or(value)
}
