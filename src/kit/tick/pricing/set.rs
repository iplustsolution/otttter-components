use super::cash::{Period, Tender};
use super::deal::{count, seat_stops, snap, Addons, Bill, Coupon, Coupons, Deal, Deals, Extras, IncludedList, Mark, Periods, Plan, Plans, Questions, Spec, Specs, Tenders, Till, Usages, Wish};
use super::{css, hue, table, Calls, Pricing, Seat, MIXES, SKINS};
use crate::kit::entry::Tell;
use crate::kit::tick::sect::runner;
use crate::kit::tick::{part, Kid, Part};
use crate::kit::cx;
use crate::{Color, Num};

props! {
    PlanSet [
        "switch", "seats", "stepper", "compare", "differences", "joined", "swipe", "beam", "totals", "pick", "estimate", "rise", "still", "center",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper",
    ] {
        plans: Plans, label: String, columns: Num, value: String, period: String, periods: Periods, currency: String, currencies: Tenders, neat: Num, locale: String,
        seats: Num, seat_min: Num, seat_max: Num, seat_step: Num, seat_text: String, usage: Usages, addons: Addons, coupons: Coupons, applied: Coupon, coupon_error: String, oncoupon: Tell,
        tax: Num, tax_text: String, recommend: Questions, compare: Specs, compare_text: String, save_text: String, action: String, href: String, order: String, order_href: String, estimate_text: String,
        note: String, name: String, offset: Num, item_class: String, remember: String, onchoose: Deals, onchange: Deals, onorder: Deals,
    }
}

const THUMB: &str = "[--pr-thumb:#fff] dark:[--pr-thumb:#292524] text-stone-900 dark:text-stone-100";

#[derive(Clone, Debug, Default)]
pub struct View {
    pub period: usize,
    pub coin: usize,
    pub seats: f64,
    pub picked: Option<usize>,
    pub best: Option<usize>,
    pub handled: bool,
}

pub struct Shop {
    pub plans: Vec<Plan>,
    pub till: Till,
}

impl Shop {
    pub fn period(&self, view: &View) -> &Period {
        &self.till.periods[view.period.min(self.till.periods.len() - 1)]
    }

    pub fn coin(&self, view: &View) -> &Tender {
        &self.till.coins[view.coin.min(self.till.coins.len() - 1)]
    }
}

impl<N> PlanSet<N> {
    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn shop(&self) -> Shop {
        let mut periods = self.periods.clone().map(|all| all.0).unwrap_or_default();
        if periods.is_empty() {
            periods = if self.has("switch") { Period::usual() } else { vec![Period::from(self.period.as_deref().unwrap_or("Monthly"))] };
        }
        let mut coins = self.currencies.clone().map(|all| all.0).unwrap_or_default();
        if coins.is_empty() {
            coins = vec![Tender::from(self.currency.as_deref().unwrap_or("USD"))];
        }
        for coin in &mut coins {
            coin.locale = coin.locale.clone().or_else(|| self.locale.clone());
        }
        let tax = self.tax.map_or(0.0, |tax| tax.get().clamp(0.0, 100.0));
        Shop { plans: self.plans.clone().map(|all| all.0).unwrap_or_default(), till: Till { periods, coins, neat: self.neat.map(Num::get), tax } }
    }

    pub fn seated(&self) -> bool {
        self.has("seats") || self.has("stepper") || self.seats.is_some()
    }

    pub fn stops(&self, plans: &[Plan]) -> Vec<f64> {
        seat_stops(plans, self.seat_min.map_or(1.0, |seats| seats.get().max(1.0)), self.seat_max.map(Num::get), self.seat_step.map_or(1.0, |step| step.get().max(1.0)))
    }

    pub fn estimates(&self) -> bool {
        self.has("estimate") || self.usage.is_some() || self.addons.is_some() || self.coupons.is_some() || self.oncoupon.is_some() || self.applied.is_some()
    }

    pub fn first(&self) -> Wish {
        let shop = self.shop();
        let usual = |plan: &&Plan| plan.is("popular") || plan.card.popular.is_some();
        let plan = self.value.clone().unwrap_or_else(|| {
            let start = || shop.plans.iter().find(usual).or_else(|| shop.plans.iter().find(|plan| plan.month.is_some_and(|month| month > 0.0))).or_else(|| shop.plans.first());
            if self.estimates() { start().map(Plan::name).unwrap_or_default() } else { String::new() }
        });
        let stops = self.stops(&shop.plans);
        Wish {
            plan,
            period: self.period.clone().filter(|name| shop.till.periods.iter().any(|period| period.name == *name)).unwrap_or_else(|| shop.till.periods[0].name.clone()),
            seats: if self.seated() { self.seats.map_or_else(|| snap(&stops, stops[0].max(1.0)), |seats| seats.get().max(1.0).round()) } else { 1.0 },
            currency: self.currency.clone().map(|code| code.trim().to_uppercase()).filter(|code| shop.till.coins.iter().any(|coin| coin.code == *code)).unwrap_or_else(|| shop.till.coins[0].code.clone()),
            addons: self.addons.iter().flat_map(|all| all.0.iter()).filter(|one| one.on).map(|one| one.name.clone()).collect(),
            usage: self.usage.iter().flat_map(|all| all.0.iter()).map(|one| one.first()).collect(),
            code: String::new(),
        }
    }

    pub fn wake(&mut self, clock: impl Fn() -> (f64, String, String)) {
        for plan in self.plans.iter_mut().flat_map(|all| all.0.iter_mut()) {
            plan.card.wake(&clock);
        }
    }

    pub fn shell(&self, class: &str) -> Part<N> {
        let mut look = self.look.clone();
        look.variant = None;
        let mut root = hue(part("div", look.finish(&cx(&["ot-pr-set relative w-full min-w-0", MIXES, THUMB, class]))), &look).put("id", look.id.clone()).when(self.has("rise"), "data-rise", "");
        root.main = true;
        root
    }

    fn told(&self, plan: &Plan, bill: &Bill, months: f64, places: usize, write: &dyn Fn(f64) -> String) -> String {
        let one = |price: super::Cash| write(price.over(months).near(places).get());
        match (bill.unit, plan.extra) {
            (Some(unit), _) if bill.slices.len() < 2 => format!("{} a seat", one(unit)),
            (Some(unit), _) => format!("{} a seat on average", one(unit)),
            (_, Some(_)) if bill.over.zero() => format!("{} seats included", count(plan.with)),
            (_, Some(extra)) => format!("{} seats included, then {} each", count(plan.with), write(extra)),
            _ if plan.most == Some(1.0) => "For one person".into(),
            _ => "One price for the whole team".into(),
        }
    }

    pub fn card<M>(&self, shop: &Shop, at: usize, view: &View) -> Pricing<M> {
        let plan = &shop.plans[at];
        let (period, coin) = (shop.period(view), shop.coin(view));
        let format = coin.format(None);
        let write = |value: f64| format.write(value);
        let mut card: Pricing<M> = plan.card.copy();
        card.look.size = self.look.size;
        card.look.variant = card.look.variant.or(self.look.variant);
        card.look.radius = card.look.radius.or(self.look.radius);
        card.look.color = card.look.color.or(self.look.color);
        card.look.class = self.item_class.clone();
        for word in ["still", "center"] {
            if self.has(word) {
                card.look.words.push(word);
            }
        }
        if card.popular() && self.has("beam") {
            card.look.words.push("beam");
        }
        if let Some(skin) = SKINS.into_iter().find(|skin| self.look.words.contains(skin)) {
            card.look.words.push(skin);
        }
        card.currency = Some(coin.code.clone());
        card.locale = coin.locale.clone();
        let bill = shop.till.bill(plan, period, coin, view.seats);
        let (months, places) = (f64::from(period.months.max(1)), coin.places());
        let many = shop.till.periods.len() > 1;
        let totals = self.has("totals");
        match &bill {
            Some(bill) => {
                let by = if totals { 1.0 } else { months };
                let saved = bill.saved();
                card.amount = Some(Num(bill.total.over(by).near(places).get()));
                card.was = (!saved.zero()).then(|| Num(bill.was.over(by).near(places).get()));
                card.per = card.per.or_else(|| Some(if totals || period.months == 0 { period.per() } else { "/month".into() }));
                card.save = Some(if saved.zero() { String::new() } else { format!("Save {}", write(saved.get())) });
                card.billed = (many || period.months != 1).then(|| match period.months {
                    _ if bill.total.zero() => "Nothing to pay".into(),
                    0 => "One payment".into(),
                    1 => "Billed monthly".to_string(),
                    _ if totals => format!("{} a month", write(bill.total.over(months).near(places).get())),
                    _ => format!("{} {}", write(bill.total.get()), period.word()),
                });
                if self.seated() {
                    card.seat_text = Some(card.seat_text.unwrap_or_else(|| self.told(plan, bill, if totals { 1.0 } else { months }, places, &write)));
                }
            }
            None if plan.talks() => {
                card.per = None;
                if self.seated() {
                    card.seat_text = card.seat_text.or_else(|| Some("For big teams".into()));
                }
            }
            None => {
                card.price = Some("\u{2014}".into());
                card.per = None;
                card.billed = Some(format!("No {} price", period.name.to_lowercase()));
                card.look.words.push("disabled");
                card.action = Some("Not available".into());
            }
        }
        if let Some(why) = plan.fits(view.seats).filter(|_| self.seated()) {
            card.look.words.push("disabled");
            card.look.words.push("out");
            card.action = Some(why);
        }
        if view.best == Some(at) {
            card.badge = Some("Best for you".into());
            card.look.words.push("tinted");
        }
        let current = shop.plans.iter().position(|plan| plan.is("current"));
        card.picked = view.picked.filter(|_| self.picks()).map(|picked| picked == at).or_else(|| self.picks().then_some(false));
        let title = plan.title();
        card.href = card.href.or_else(|| self.href.clone().filter(|_| !self.picks() && self.onchoose.is_none()));
        card.action = card.action.or_else(|| self.action.clone().filter(|_| !plan.talks())).or_else(|| {
            if plan.is("current") || plan.is("sold_out") || self.picks() {
                return None;
            }
            Some(match current {
                _ if plan.talks() => "Contact sales".into(),
                Some(current) if at > current => format!("Upgrade to {title}"),
                Some(_) => format!("Switch to {title}"),
                _ if plan.card.trial.is_some() => "Start free trial".into(),
                _ if bill.as_ref().is_some_and(|bill| bill.total.zero()) => "Start for free".into(),
                _ => format!("Get {title}"),
            })
        });
        card
    }

    pub fn picks(&self) -> bool {
        self.has("pick") || self.estimates()
    }

    fn across(&self) -> Option<usize> {
        self.columns.map(|columns| columns.get().clamp(1.0, 6.0) as usize)
    }

    pub fn grid<M>(&self, shop: &Shop, view: &View) -> (Part<M>, usize) {
        let joined = self.has("joined");
        let cards: Vec<Pricing<M>> = (0..shop.plans.len()).map(|at| self.card(shop, at, view)).collect();
        let long = cards.iter().map(Pricing::long).max().unwrap_or(4);
        let rows = cards.iter().map(Pricing::rows).max().unwrap_or(1).max(1);
        let list = cards.into_iter().enumerate().map(|(at, card)| {
            let out = card.look.has("out");
            card.body(Seat { at: Some(at), joined, rows, quiet: !view.handled }, long).when(out, "data-out", "")
        });
        let name = self.label.clone().unwrap_or_else(|| "Plans".into());
        (part("ul", "ot-pr-grid").set("role", "list").set("aria-label", name).set("data-form", css::form(shop.plans.len(), rows, self.across())).when(joined, "data-joined", "").when(self.has("swipe"), "data-swipe", "").when(self.has("swipe"), "tabindex", "0").all(list), rows)
    }

    fn rows_of(&self, plans: &[Plan]) -> Vec<Spec> {
        if let Some(all) = self.compare.clone().filter(|all| !all.0.is_empty()) {
            return all.0;
        }
        let empty = IncludedList::default();
        let lists: Vec<&IncludedList> = plans.iter().map(|plan| plan.card.features.as_ref().unwrap_or(&empty)).collect();
        let mut rows: Vec<Spec> = Vec::new();
        for item in lists.iter().flat_map(|all| all.0.iter()) {
            if rows.iter().any(|row| row.name == item.text) {
                continue;
            }
            let cells = lists.iter().map(|all| match all.0.iter().find(|one| one.text == item.text).map(|one| one.mark) {
                Some(Mark::Yes) => "yes".to_string(),
                Some(Mark::Soon) => "soon".to_string(),
                _ => "no".to_string(),
            });
            rows.push(Spec { name: item.text.clone(), cells: if item.mark == Mark::Head { Vec::new() } else { cells.collect() }, tip: item.tip.clone(), badge: item.badge.clone() });
        }
        rows
    }

    pub fn compared<M>(&self, shop: &Shop, view: &View) -> Option<Part<M>> {
        if self.compare.is_none() && !self.has("compare") {
            return None;
        }
        let heads = (0..shop.plans.len())
            .map(|at| {
                let card: Pricing<M> = self.card(shop, at, view);
                let (now, format) = (card.shown(), card.format());
                let price = now.text.or_else(|| now.amount.map(|amount| format.write(amount))).unwrap_or_default();
                table::Column {
                    name: shop.plans[at].title(),
                    price: format!("{price}{}", now.per.filter(|_| now.amount.is_some()).unwrap_or_default()),
                    best: view.picked.map_or(card.popular(), |picked| picked == at),
                    off: card.look.has("disabled") || card.look.has("sold_out") || card.look.has("current"),
                    href: card.href.clone(),
                    action: match self.picks() {
                        _ if card.look.has("current") => "Current".into(),
                        true if view.picked == Some(at) => "Selected".into(),
                        false if shop.plans[at].talks() => "Contact".into(),
                        _ => "Choose".into(),
                    },
                    at: view.handled.then_some(at),
                }
            })
            .collect();
        let title = self.compare_text.clone().unwrap_or_else(|| "Compare plans".into());
        Some(table::draw(&self.rows_of(&shop.plans), heads, &table::Setting { title, id: self.look.id_or("compare", &shop.plans.iter().map(Plan::title).collect::<String>()), only: self.has("differences"), color: self.look.color_or(Color::Primary) }))
    }

    pub fn sheet<M>(&self, root: &Part<M>, shop: &Shop, rows: usize) -> String {
        let mut colors = vec![self.look.color_or(Color::Primary)];
        colors.extend(shop.plans.iter().filter_map(|plan| plan.card.look.color));
        let mut skins: Vec<&str> = SKINS.into_iter().filter(|skin| self.look.words.contains(skin)).collect();
        skins.extend(SKINS.into_iter().filter(|skin| shop.plans.iter().any(|plan| plan.is(skin))));
        let mut css = css::set(root, &css::Wears { colors: &colors, skins: &skins, plans: shop.plans.len(), rows, columns: self.across() });
        if let Some(offset) = self.offset.map(|offset| offset.get().clamp(0.0, 400.0)) {
            css.push_str(&format!("@layer components{{.ot-pr-set[data-top=\"{offset}\"]{{--pr-top:{offset}px}}}}"));
        }
        css
    }

    pub fn deal(&self, shop: &Shop, wish: &Wish, view: &View, coupon: Option<&Coupon>) -> Deal {
        let none = Usages::default();
        let bare = Addons::default();
        let plan = shop.plans.iter().find(|plan| plan.name() == wish.plan);
        let extras = Extras { usages: &self.usage.as_ref().unwrap_or(&none).0, addons: &self.addons.as_ref().unwrap_or(&bare).0, coupon };
        shop.till.quote(plan, shop.period(view), shop.coin(view), wish, &extras)
    }

    pub fn calls(&mut self) -> Calls {
        let Some(tell) = self.onchoose.clone() else { return Calls::default() };
        let (shop, first) = (self.shop(), self.first());
        let view = View { seats: first.seats, ..View::default() };
        let choose = shop
            .plans
            .iter()
            .map(|plan| {
                let (tell, deal) = (tell.clone(), self.deal(&shop, &Wish { plan: plan.name(), ..first.clone() }, &view, None));
                runner(move || tell(deal.clone()))
            })
            .collect();
        Calls { pick: None, choose }
    }

    pub fn light(mut self) -> Part<N> {
        let kids = std::mem::take(&mut self.kids);
        let shop = self.shop();
        let view = View { seats: self.first().seats, handled: self.onchoose.is_some(), ..View::default() };
        let (grid, rows) = self.grid(&shop, &view);
        let root = self
            .shell("")
            .put("data-top", self.offset.map(|offset| offset.get().clamp(0.0, 400.0).to_string()))
            .add(grid)
            .all(self.note.clone().map(|note| part("p", "ot-pr-close").say(note)))
            .all(self.compared(&shop, &view))
            .all(kids.into_iter().map(Kid::Own));
        let sheet = self.sheet(&root, &shop, rows);
        root.add(part("style", "").say(sheet))
    }
}