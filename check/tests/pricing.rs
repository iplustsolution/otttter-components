#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;

use otttter::prelude::*;
use otttter_components::kit::pricing::cash::{ladder, spot, stops, Cash, Period, Rate, Tender};
use otttter_components::kit::pricing::deal::{best, dealer, Bill, Coupons, Deal, Extras, IncludedList, Mark, Plans, Questions, Till, Wish};
use otttter_components::kit::pricing::rich::Kit;
use otttter_components::kit::pricing::Deed;
use otttter_components::kit::tick::{Act, Deeds, Engine, Mind, Press};
use otttter_components::kit::{PlanSet, Pricing};
use otttter_components::{addon, ask, btn, coupon, icons, included, planned, plans, pricing, spec, usage, Num, Plan, Sets};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

thread_local!(static HEARD: RefCell<Vec<Deal>> = const { RefCell::new(Vec::new()) });

fn hear(deal: Deal) {
    HEARD.with(|all| all.borrow_mut().push(deal));
}

fn heard() -> Vec<Deal> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        assert!(!css.contains("SPRING"));
    }
    page
}

fn text(page: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    let bare = page.split("<style>").map(|part| part.split_once("</style>").map_or(part, |(_, rest)| rest)).collect::<String>();
    for letter in bare.chars() {
        match letter {
            '<' => {
                inside = true;
                out.push('|');
            }
            '>' => inside = false,
            _ if !inside => out.push(letter),
            _ => {}
        }
    }
    out.split('|').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("|")
}

fn till(coins: Vec<Tender>, periods: Vec<Period>) -> Till {
    Till { periods, coins, neat: None, tax: 0.0 }
}

fn bill(one: &Plan, period: (&str, u32, f64), seats: f64) -> Option<Bill> {
    let shop = till(vec![Tender::from("USD")], vec![Period::from(period)]);
    shop.bill(one, &shop.periods[0], &shop.coins[0], seats)
}

fn total(one: &Plan, period: (&str, u32, f64), seats: f64) -> f64 {
    bill(one, period, seats).map_or(f64::NAN, |bill| bill.total.get())
}

const MONTH: (&str, u32, f64) = ("Monthly", 1, 0.0);
const YEAR: (&str, u32, f64) = ("Yearly", 12, 0.0);

#[test]
fn money_is_exact() {
    assert_eq!(Cash::of(0.1).plus(Cash::of(0.2)), Cash::of(0.3));
    assert_eq!(Cash::of(19.99).times(3.0).get(), 59.97);
    assert_eq!(Cash::of(1.005).near(2).get(), 1.01);
    assert_eq!(Cash::of(2.675).near(2).get(), 2.68);
    assert_eq!(Cash::of(-2.675).near(2).get(), -2.68);
    assert_eq!(Cash::of(115.0).over(12.0).near(2).get(), 9.58);
    assert_eq!(Cash::of(10.0).over(3.0).near(2).times(3.0).get(), 9.99);
    assert_eq!(Cash::of(0.0004).times(1_234_567.0).near(2).get(), 493.83);
    assert_eq!(Cash::of(99.95).percent(15.0).near(2).get(), 14.99);
    assert_eq!(Cash::of(1_234.5).near(0).get(), 1235.0);
    assert_eq!(Cash::of(83.4).step(Cash::of(5.0)).get(), 85.0);
    assert_eq!(Cash::of(f64::NAN).get(), 0.0);
    assert_eq!(Cash::of(f64::INFINITY).get(), 0.0);
    assert_eq!(Cash::of(5.0).over(0.0).get(), 0.0);
    assert!((Cash::of(9.0e14).times(1.0e9).get() - 1.0e15).abs() < 1.0);
    let all: Cash = (0..1000).map(|_| Cash::of(0.01)).sum();
    assert_eq!(all.get(), 10.0);
    assert_eq!([Cash::of(29.0).share(Cash::of(144.0)), Cash::of(1.0).share(Cash::NONE), Cash::of(199.99).share(Cash::of(200.0))], [20, 0, 99]);
    assert_eq!([Cash::of(24.0).exactly(Cash::of(12.0)), Cash::of(29.0).exactly(Cash::of(12.0)), Cash::NONE.exactly(Cash::of(12.0))], [Some(2), None, None]);
}

#[test]
fn volume_and_graduated_tiers_differ_as_they_should() {
    let tiers = ladder(&Sets::from([(11, 8), (1, 10), (51, 6)].map(|(from, price)| [from, price])), true);
    let (volume, graduated) = (Rate::Volume(tiers.clone()), Rate::Graduated(tiers));
    let cost = |rate: &Rate, seats: f64| rate.cost(Cash::NONE, seats).get();
    assert_eq!([0.0, 1.0, 10.0, 11.0, 50.0, 51.0, 100.0].map(|seats| cost(&volume, seats)), [0.0, 10.0, 100.0, 88.0, 400.0, 306.0, 600.0]);
    assert_eq!([0.0, 1.0, 10.0, 11.0, 50.0, 51.0, 100.0].map(|seats| cost(&graduated, seats)), [0.0, 10.0, 100.0, 108.0, 420.0, 426.0, 720.0]);
    let parts: Vec<(f64, f64, f64)> = graduated.slices(Cash::NONE, 60.0).into_iter().map(|slice| (slice.units, slice.unit.get(), slice.sum.get())).collect();
    assert_eq!(parts, [(10.0, 10.0, 100.0), (40.0, 8.0, 320.0), (10.0, 6.0, 60.0)]);
    assert_eq!(cost(&Rate::Volume(Vec::new()), 9.0), 0.0);
    assert_eq!(cost(&Rate::Graduated(ladder(&Sets::from([[5.0, 3.0]]), true)), 2.0), 6.0);
    assert_eq!(cost(&graduated, f64::NAN), 0.0);
    assert_eq!(cost(&graduated, -4.0), 0.0);
}

#[test]
fn periods_and_savings() {
    let pro = planned("Pro").amount(12).yearly(115);
    let year = bill(&pro, YEAR, 1.0).unwrap();
    assert_eq!((year.total.get(), year.was.get(), year.saved().get()), (115.0, 144.0, 29.0));
    assert_eq!(total(&pro, MONTH, 1.0), 12.0);
    assert_eq!(total(&planned("Pro").amount(12), ("Yearly", 12, 20.0), 1.0), 115.2);
    assert_eq!(total(&planned("Team").amount(9.99).per_seat(), ("Yearly", 12, 20.0), 100.0), 9590.0);
    assert_eq!(total(&planned("Quarter").amount(10).at("Quarterly", 27), ("Quarterly", 3, 0.0), 1.0), 27.0);
    assert!(bill(&planned("Pro").amount(12), ("Lifetime", 0, 0.0), 1.0).is_none());
    assert_eq!(total(&planned("Pro").at("Lifetime", 299), ("Lifetime", 0, 0.0), 1.0), 299.0);
    assert!(bill(&planned("Yearly only").yearly(100), MONTH, 1.0).is_none());
    assert_eq!(total(&planned("Yearly only").yearly(100), YEAR, 1.0), 100.0);
    assert!(bill(&planned("Big").custom("Let's talk"), MONTH, 1.0).is_none());
    assert_eq!(bill(&planned("Dearer").amount(10).yearly(130), YEAR, 1.0).unwrap().saved().get(), 0.0);
    assert_eq!(total(&planned("Free").amount(0), YEAR, 500.0), 0.0);
}

#[test]
fn seats_beyond_the_ones_included() {
    let team = planned("Team").amount(40).with_seats(5).extra_seat(7.5);
    assert_eq!([1.0, 5.0, 6.0, 12.0].map(|seats| total(&team, MONTH, seats)), [40.0, 40.0, 47.5, 92.5]);
    assert_eq!(total(&team, ("Yearly", 12, 10.0), 6.0), 513.0);
    assert_eq!(planned("Pro").seats(2, 10).fits(12.0).as_deref(), Some("Up to 10 seats"));
    assert_eq!(planned("Pro").seats(2, 10).fits(1.0).as_deref(), Some("From 2 seats"));
    assert_eq!(planned("Pro").seats(1, 1).fits(2.0).as_deref(), Some("For one person"));
    assert_eq!(planned("Pro").seats(2, 10).fits(10.0), None);
}

#[test]
fn what_the_yearly_switch_promises_is_true() {
    let coins = vec![Tender::from("USD")];
    let shop = till(coins.clone(), Period::usual());
    let promise = |plans: &[Plan]| shop.boon(plans, &shop.periods[1], &coins[0], 1.0);
    assert_eq!(promise(&[planned("A").amount(10).yearly(100), planned("B").amount(25).yearly(250)]).as_deref(), Some("2 months free"));
    assert_eq!(promise(&[planned("A").amount(10).yearly(110)]).as_deref(), Some("1 month free"));
    assert_eq!(promise(&[planned("Free").amount(0), planned("A").amount(12).yearly(115), planned("B").amount(49).yearly(470)]).as_deref(), Some("Save 20%"));
    assert_eq!(promise(&[planned("A").amount(12).yearly(115), planned("B").amount(50).yearly(300)]).as_deref(), Some("Save up to 50%"));
    assert_eq!(promise(&[planned("A").amount(10).yearly(119.99)]), None);
    assert_eq!(promise(&[planned("A").amount(10)]), None);
    assert_eq!(promise(&[]), None);
}

#[test]
fn currencies_convert_and_round_by_their_own_rules() {
    let coins = vec![Tender::from("USD"), Tender::from(("EUR", 0.92, "de")), Tender::from(("JPY", 149.5)), Tender::from(("KWD", 0.307)), Tender::from(("INR", 83.2))];
    let mut shop = till(coins.clone(), Period::usual());
    let pay = |shop: &Till, one: &Plan, coin: usize, period: usize| shop.bill(one, &shop.periods[period], &coins[coin], 1.0).unwrap().total.get();
    let pro = planned("Pro").amount(12).yearly(115);
    assert_eq!((0..5).map(|coin| pay(&shop, &pro, coin, 0)).collect::<Vec<_>>(), [12.0, 11.04, 1794.0, 3.684, 998.4]);
    assert_eq!((0..5).map(|coin| pay(&shop, &pro, coin, 1)).collect::<Vec<_>>(), [115.0, 105.8, 17193.0, 35.305, 9568.0]);
    shop.neat = Some(1.0);
    assert_eq!([1, 2].map(|coin| pay(&shop, &pro, coin, 0)), [11.0, 1794.0]);
    assert_eq!(shop.trade(Cash::of(0.0004), &coins[1]).get(), 0.000368);
    assert_eq!(shop.trade(Cash::of(0.2), &coins[1]).get(), 1.0);
    assert_eq!(shop.trade(Cash::NONE, &coins[1]).get(), 0.0);
    let own = planned("Pro").amount(12).yearly(115).price_in("eur", 10).yearly_in("EUR", 99);
    assert_eq!([pay(&shop, &own, 1, 0), pay(&shop, &own, 1, 1)], [10.0, 99.0]);
    assert_eq!(pay(&shop, &planned("Pro").amount(12).yearly(115).price_in("EUR", 10), 1, 1), 95.83);
    let shown = |coin: usize, value: f64| coins[coin].format(None).write(value).replace(['\u{a0}', '\u{202f}'], " ");
    assert_eq!([shown(0, 1234.5), shown(1, 1234.5), shown(2, 1794.0), shown(3, 3.684), shown(4, 123_456.0)], ["$1,234.50", "1.234,50 €", "¥1,794", "KWD 3.684", "₹1,23,456"]);
    assert_eq!(Tender::from(("ABC", f64::NAN)).rate, 1.0);
}

#[test]
fn usage_has_free_parts_packs_and_tiers() {
    let same = |price: Cash| price;
    let calls = usage("API calls").price(0.4).each(1000).free(10_000);
    assert_eq!([0.0, 10_000.0, 10_001.0, 1_010_000.0].map(|used| calls.cost(used, 10_000.0, same).near(4).get()), [0.0, 0.0, 0.0004, 400.0]);
    let packed = usage("Emails").price(5).each(1000).packs();
    assert_eq!([0.0, 1.0, 1000.0, 1001.0].map(|used| packed.cost(used, 0.0, same).get()), [0.0, 5.0, 5.0, 10.0]);
    let steps = usage("Storage").graduated([[0.0, 0.1], [100.0, 0.05]]);
    assert_eq!([50.0, 100.0, 300.0].map(|used| steps.cost(used, 0.0, same).get()), [5.0, 10.0, 20.0]);
    let volume = usage("Storage").volume([[0.0, 0.1], [100.0, 0.05]]);
    assert_eq!([100.0, 101.0].map(|used| volume.cost(used, 0.0, same).get()), [10.0, 5.05]);
    assert_eq!([calls.told(10_000.0, 10_000.0), calls.told(12_000.0, 10_000.0), packed.told(1001.0, 0.0), usage("Disk").unit("GB").told(320.0, 0.0), packed.told(0.0, 0.0)], ["Included", "2,000 over 10,000", "Billed as 2,000", "320 GB", "0"]);
    let part = usage("Hours").price(1.5);
    assert_eq!(part.cost(2.5, 0.0, same).get(), 3.75);
    assert_eq!(calls.allowed(Some(&planned("Pro").allow("API calls", 50_000))), 50_000.0);
    assert_eq!(calls.allowed(Some(&planned("Pro").allow("Other", 1))), 10_000.0);
}

#[test]
fn sliders_stop_at_friendly_numbers() {
    for (low, high, step) in [(1.0, 50.0, 1.0), (1.0, 1000.0, 1.0), (0.0, 5_000_000.0, 1000.0), (0.0, 1.0e9, 1.0), (5.0, 5.0, 1.0), (0.0, 1.0, 0.1), (3.0, 1.0, 1.0), (0.0, f64::NAN, 0.0)] {
        let all = stops(low, high, step);
        assert!(all.windows(2).all(|pair| pair[0] < pair[1]), "{all:?}");
        assert!(all.len() < 401);
        assert_eq!(all[0], low);
        if high > low {
            assert_eq!(*all.last().unwrap(), high);
        }
    }
    assert_eq!(stops(0.0, 0.3, 0.1), [0.0, 0.1, 0.2, 0.3]);
    let wide = stops(1.0, 1000.0, 1.0);
    assert_eq!(&wide[..6], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert!([10.0, 20.0, 50.0, 100.0, 500.0].iter().all(|seats| wide.contains(seats)), "{wide:?}");
    assert_eq!([spot(&[1.0, 5.0, 10.0], 6.0), spot(&[], 3.0)], [1, 0]);
}

#[test]
fn the_whole_estimate_adds_up() {
    let shop = Till { tax: 20.0, ..till(vec![Tender::from("USD"), Tender::from(("EUR", 0.92))], vec![Period::from("Monthly"), Period::from(("Yearly", 12, 20))]) };
    let team = planned("Team").amount(9.99).per_seat();
    let usages = [usage("Storage").price(0.1).free(100)];
    let addons = [addon("Support").price(29), addon("Logs").price(1.5).per_seat(), addon("Care").percent(10), addon("SSO").price(50).included("Team")];
    let wish = Wish { plan: "Team".into(), seats: 7.0, addons: ["Support", "Logs", "Care", "SSO"].map(String::from).to_vec(), usage: vec![250.0], ..Wish::default() };
    let ten = coupon("ten").percent(10);
    let quote = |period: usize, coin: usize, code: Option<&otttter_components::Coupon>| shop.quote(Some(&team), &shop.periods[period], &shop.coins[coin], &wish, &Extras { usages: &usages, addons: &addons, coupon: code });
    let month = quote(0, 0, None);
    assert_eq!(month.lines.iter().map(|line| line.sum).collect::<Vec<_>>(), [69.93, 15.0, 29.0, 10.5, 8.49]);
    assert_eq!((month.tax, month.total, month.text.as_str()), (26.58, 159.5, "$159.50"));
    let cut = quote(0, 0, Some(&ten));
    assert_eq!((cut.discount, cut.tax, cut.total, cut.coupon.as_str()), (13.29, 23.93, 143.56, "TEN"));
    let year = quote(1, 0, None);
    assert_eq!(year.lines.iter().map(|line| line.sum).collect::<Vec<_>>(), [671.3, 180.0, 278.4, 100.8, 85.13]);
    assert_eq!(year.saved, 167.86);
    for deal in [month, cut, year, quote(0, 1, Some(&ten)), quote(1, 1, None)] {
        let lines: Cash = deal.lines.iter().map(|line| Cash::of(line.sum)).sum();
        assert_eq!(lines.less(Cash::of(deal.discount)).plus(Cash::of(deal.tax)).get(), deal.total);
    }
    let all = coupon("free").amount(100_000);
    let nothing = quote(0, 0, Some(&all));
    assert_eq!((nothing.total, nothing.discount), (0.0, 132.92));
    let other = coupon("solo").percent(50).only("Solo");
    assert_eq!(quote(0, 0, Some(&other)).discount, 0.0);
    let talk = shop.quote(Some(&planned("Big").custom("Let's talk")), &shop.periods[0], &shop.coins[0], &wish, &Extras::default());
    assert!(talk.custom && talk.lines.is_empty() && talk.total == 0.0 && talk.text == "Let's talk");
    let only = shop.quote(None, &shop.periods[0], &shop.coins[0], &wish, &Extras { usages: &usages, ..Extras::default() });
    assert_eq!((only.total, only.lines.len()), (18.0, 1));
}

#[test]
fn answers_find_the_smallest_plan_that_fits() {
    let plans = [planned("Free"), planned("Pro"), planned("Team").key("team")];
    let asks = Questions::from([ask("People?", [("One", "Free"), ("Some", "Pro")]), ask("Need SSO?", [("No", "Free"), ("Yes", "team")])]).0;
    assert_eq!(best(&plans, &asks, &[]), None);
    assert_eq!(best(&plans, &asks, &[Some(0), None]), Some((0, "One".into())));
    assert_eq!(best(&plans, &asks, &[Some(0), Some(1)]), Some((2, "Yes".into())));
    assert_eq!(best(&plans, &asks, &[Some(1), Some(0)]), Some((1, "Some".into())));
    assert_eq!(best(&plans, &asks, &[Some(9), None]), None);
}

#[test]
fn features_read_from_words() {
    let all = IncludedList::from(["Projects", "~ Audit log", "# Security"]).0;
    assert_eq!(all.iter().map(|one| (one.text.as_str(), one.mark)).collect::<Vec<_>>(), [("Projects", Mark::Yes), ("Audit log", Mark::No), ("Security", Mark::Head)]);
    assert!(all[0].plain() && all[1].plain() && !all[2].plain());
    assert_eq!(IncludedList::from(vec![String::from("One")]).0.len(), 1);
    assert_eq!(Plans::from([("Pro", 12), ("Team", 40)]).0[1].month, Some(40.0));
}

struct Hand {
    kit: Kit,
    mind: Mind,
    wish: Wish,
}

impl Hand {
    fn new(p: PlanSet<()>) -> Hand {
        let wish = p.first();
        Hand { kit: Kit::new(p, "t").0, mind: Mind::default(), wish }
    }

    fn does(&mut self, deed: Deed, value: &str, key: &str) -> Deeds<Wish> {
        let press = Press { value: value.into(), key: key.into(), ..Press::default() };
        let mut deeds = self.kit.act(&mut self.mind, &self.wish, &Act::Price(deed), &press);
        if let Some(wish) = &deeds.value {
            self.wish = wish.clone();
        }
        for call in std::mem::take(&mut deeds.calls) {
            call();
        }
        deeds
    }

    fn total(&self) -> f64 {
        self.kit.deal(&self.mind.price, &self.wish).total
    }
}

fn shop() -> PlanSet<()> {
    let mut p = PlanSet::<()> {
        plans: Some(Plans::from([planned("Solo").amount(9).yearly(90).seats(1, 1), planned("Team").amount(10).per_seat().popular(), planned("Big").custom("Let's talk")])),
        periods: Some([("Monthly", 1), ("Yearly", 12)].into()),
        currencies: Some([("USD", 1.0), ("EUR", 0.5), ("JPY", 150.0), ("GBP", 0.8)].into()),
        seats: Some(Num(4.0)),
        seat_max: Some(Num(200.0)),
        coupons: Some(Coupons::from([coupon("half").percent(50), coupon("solo").percent(10).only("Solo")])),
        addons: Some([addon("Help").price(5)].into()),
        usage: Some([usage("Calls").price(1).max(100)].into()),
        ..PlanSet::default()
    };
    p.onchange = Some(dealer(hear));
    p.onchoose = Some(dealer(hear));
    p
}

#[test]
fn choosing_changes_the_total() {
    let mut hand = Hand::new(shop());
    assert_eq!((hand.wish.plan.as_str(), hand.wish.seats, hand.total()), ("Team", 4.0, 40.0));
    hand.does(Deed::Period(1), "", "");
    assert_eq!(hand.total(), 480.0);
    hand.does(Deed::Period(0), "", "");
    hand.does(Deed::Period(9), "", "");
    hand.does(Deed::Coin(1), "", "");
    assert_eq!((hand.wish.currency.as_str(), hand.total()), ("EUR", 20.0));
    hand.does(Deed::Coin(0), "", "");
    hand.does(Deed::Addon(0), "", "");
    hand.does(Deed::Usage(0), "10", "");
    assert_eq!(hand.total(), 55.0);
    assert_eq!(heard().last().map(|deal| (deal.total, deal.addons.clone())), Some((55.0, vec!["Help".to_string()])));
    hand.does(Deed::Addon(0), "", "");
    hand.does(Deed::Usage(0), "x", "");
    assert_eq!(hand.total(), 50.0);
    heard();
    hand.does(Deed::Choose(0), "", "");
    assert_eq!(heard().len(), 2);
    assert_eq!(hand.wish.plan, "Solo");
    hand.does(Deed::Plan(1), "", "");
    assert_eq!(heard().len(), 1);
    assert_eq!(hand.does(Deed::CoinKey(3), "", "ArrowDown").focus.as_deref(), Some("t-coins-0"));
}

#[test]
fn seats_can_be_typed_stepped_and_dragged() {
    let mut hand = Hand::new(shop());
    hand.does(Deed::SeatStep(1), "", "");
    assert_eq!(hand.wish.seats, 5.0);
    hand.does(Deed::SeatType, "12", "");
    assert_eq!((hand.wish.seats, hand.mind.price.draft.as_deref()), (12.0, Some("12")));
    hand.does(Deed::SeatType, "9999", "");
    assert_eq!(hand.wish.seats, 12.0);
    hand.does(Deed::SeatKey, "", "Enter");
    assert_eq!((hand.wish.seats, hand.mind.price.draft.clone()), (200.0, None));
    hand.does(Deed::SeatStep(1), "", "");
    assert_eq!(hand.wish.seats, 200.0);
    hand.does(Deed::SeatType, "abc", "");
    hand.does(Deed::SeatKeep, "", "");
    assert_eq!((hand.wish.seats, hand.mind.price.draft.clone()), (200.0, None));
    hand.does(Deed::Seat, "0", "");
    assert_eq!(hand.wish.seats, 1.0);
    hand.does(Deed::SeatKey, "", "ArrowDown");
    assert_eq!(hand.wish.seats, 1.0);
    hand.does(Deed::Seat, "99999", "");
    assert_eq!(hand.wish.seats, 1.0);
}

#[test]
fn coupons_are_checked() {
    let mut hand = Hand::new(shop());
    hand.does(Deed::Apply, "", "");
    assert_eq!(hand.mind.price.refused.as_deref(), Some("Type a code first"));
    hand.does(Deed::Code, "nope", "");
    assert_eq!(hand.mind.price.refused, None);
    hand.does(Deed::CodeKey, "", "Enter");
    assert_eq!(hand.mind.price.refused.as_deref(), Some("This code does not work"));
    hand.does(Deed::Code, "solo", "");
    hand.does(Deed::Apply, "", "");
    assert_eq!(hand.mind.price.refused.as_deref(), Some("This code is only for Solo"));
    hand.does(Deed::Code, " half ", "");
    hand.does(Deed::Apply, "", "");
    assert_eq!((hand.wish.code.as_str(), hand.total()), ("HALF", 20.0));
    hand.does(Deed::Drop, "", "");
    assert_eq!(hand.total(), 40.0);
}

#[test]
fn what_was_chosen_comes_back() {
    let mut hand = Hand::new(shop());
    hand.does(Deed::Period(1), "", "");
    hand.does(Deed::SeatStep(1), "", "");
    hand.does(Deed::Addon(0), "", "");
    hand.does(Deed::Usage(0), "7", "");
    let kept = hand.kit.save(&hand.mind, &hand.wish);
    let mut mind = Mind::default();
    assert_eq!(hand.kit.load(&mut mind, &kept), hand.wish);
    let fresh = Hand::new(shop());
    assert_eq!(fresh.kit.load(&mut mind, "Gone\u{1f}Never\u{1f}x\u{1f}ZZZ\u{1f}Old\u{1f}1\u{1e}2"), fresh.wish);
    assert_eq!(fresh.kit.load(&mut mind, ""), fresh.wish);
}

#[test]
fn a_plain_card_stays_light() {
    let html = page(|| pricing!("Pro", price: "$12", per: "/month", features: ["Unlimited projects", "~Audit log"], href: "/buy", class: "p-2"));
    assert!(!html.contains("<style") && !html.contains("ot-pr") && html.len() < 5000, "{}", html.len());
    assert!(html.contains("p-2") && !html.contains("p-6 "));
    assert!(html.contains("Not included: ") && html.contains("Get started"));
    let popular = page(|| pricing!("Team", price: "$49", popular, badge: "Best value"));
    assert!(!popular.contains("<style") && popular.contains("Best value"));
    let own: Pricing<()> = Pricing { monthly: Some(Num(12.0)), yearly: Some(Num(115.0)), period: Some("Yearly".into()), ..Pricing::default() };
    let shown = own.shown();
    assert_eq!((shown.amount, shown.was, shown.save.as_deref(), shown.billed.as_deref()), (Some(9.58), Some(12.0), Some("Save $29"), Some("$115 billed yearly")));
}

#[test]
fn every_kind_of_card_is_sound() {
    let html = page(|| {
        let picked = state(String::from("pro"));
        div![
            pricing!("Pro", amount: 12, was: 15, per: "/month", trial: 14, popular: "beam glow ribbon", icon: icons::star(), art: "mesh", note: "No card needed", rating: 4.8, reviews: "120 reviews", guarantee: "30 days money back", pays: ["Card", "Bank"],
                features: ["# Core", "Projects", "~Audit", included("SSO").tip("One login for all").fresh(), included("Export").soon()], more: 3, features_text: "Everything in Free, plus", limits: [("Seats", "5"), ("Disk", 4, 10)], reason: "Most teams start here", action: "Go", href: "/x", action2: "See all", href2: "/y", p!["More"]),
            pricing!("Full", amount: 9, limits: [("Disk", 10, 10), ("Seats", 12, 10), ("None", 3, 0)]), pricing!("Wide", amount: 9, wide, features: ["A"]), pricing!("Row", amount: 9, row, select: "row", bind: picked), pricing!("Split", amount: 9, split), pricing!("Ticket", amount: 9, ticket, cta: btn!("Buy")),
            pricing!("Receipt", amount: 1234.5, currency: "EUR", locale: "de", receipt), pricing!("Minimal", free, minimal), pricing!("Compact", custom: "Let's talk", compact, onpick: || {}),
            pricing!("Life", amount: 299, lifetime, current), pricing!("Gone", amount: 9, sold_out, neon, blue), pricing!("Wait", amount: 9, loading), pricing!("Ends", amount: 9, ends: "2999-01-01"), pricing!("Fill", amount: 9, gradient, violet, href: "/x"),
        ]
    });
    let said = text(&html);
    for want in ["Free for 14 days. No card needed","Save 20%", "Coming soon: ", "4 of 10", "Current plan", "Sold out", "Show 2 more", "Free", "1.234,50"] {
        assert!(said.contains(want), "{want}: {said}");
    }
}

#[test]
fn sets_line_up_and_compare() {
    let html = page(|| plans!([("Hobby", 0), ("Pro", 12), ("Team", 40)], compare: ["Core", ("Projects", ["3", "yes", "yes"]), ("Help", ["yes", "yes", "yes"]), spec("SSO", ["no", "no", "soon"]).tip("One login")], differences, joined, swipe, offset: 64, onchoose: |_| {}, note: "Prices without tax"));
    assert!(html.contains("grid-row:span 7") && html.contains("data-same"));
    assert!(html.contains("Contact") || html.contains("Choose: Pro"));
    let auto = page(|| plans!([planned("A").amount(1).features(["One", "~Two"]), planned("B").amount(2).features(["One", "Two"])], compare));
    assert!(text(&auto).contains("Only differences"));
    page(|| plans!([]));
    let many: Vec<Plan> = (0..9).map(|at| planned(format!("Plan {at}")).amount(at)).collect();
    assert!(otttter_reactivity::Scope::new().render(move || plans!(many.clone(), columns: 3, compare)).to_string().contains("Plan 8"));
}

#[test]
fn a_rich_set_is_sound() {
    let html = page(|| {
        let (chosen, period, seats, money) = (state(String::new()), state(String::from("Yearly")), state(3), state(String::from("EUR")));
        plans!([planned("Solo").amount(9).yearly(90).seats(1, 1).current(), planned("Team").amount(10).volume([[1, 10], [11, 8]]).popular().allow("Calls", 50), planned("Big").custom("Let's talk")],
            switch, seats, currencies: [("USD", 1.0), ("EUR", 0.92), ("GBP", 0.79), ("JPY", 149.0)], usage: [usage("Calls").price(0.5).unit("calls")], addons: [("Help", 5), ("Logs", 3)], coupons: [("HALF", 50)],
            recommend: [ask("How many?", [("One", "Solo"), ("Many", "Big")])], tax: 20, tax_text: "VAT", name: "plan", remember: "plans", beam, compare, onorder: |_| {},
            bind: chosen, bind_period: period, bind_seats: seats, bind_currency: money)
    });
    let said = text(&html);
    assert_eq!(html.matches("autofocus").count(), 1);
    for want in ["Billing period", "plan-seats", "VAT"] {
        assert!(html.contains(want), "{want}");
    }
    assert!(said.contains("For one person") && said.contains("Your estimate") && said.contains("Total a year"), "{said}");
    page(|| plans!(usage: [usage("Calls").price(0.5)], currency: "USD"));
}

#[test]
fn common_names_stay_free_for_state() {
    use otttter_components::*;
    let html = page(|| {
        let plan = state(String::from("Pro"));
        let (usage, spec, ask) = (state(String::from("Pro")), state(String::from("Pro")), state(String::from("Pro")));
        let (coupon, addon, included) = (state(String::from("Pro")), state(String::from("Pro")), state(String::from("Pro")));
        div![
            btn!("Choose", onclick: move || plan.set("Team".into())),
            btn!("Switch", onclick: move || { if plan.get() == "Pro" { plan.set("Hobby".into()); } }),
            selectbox!("Plan", options: ["Hobby", "Pro"], bind: plan),
            pricing!("Card", price: "$9", select: "Pro", bind: plan),
            plans!([planned("Hobby").amount(0), planned("Pro").amount(9).features([crate::included("Help").tip("By mail")])], pick, bind: plan),
            p!["You picked: ", plan],
            if plan.get() == "Pro" { p!["Good choice"] } else { p![plan] },
            btn!("Use", onclick: move || usage.set("A".into())), selectbox!("Usage", options: ["A", "Pro"], bind: usage), p![usage],
            btn!("Spec", onclick: move || spec.set("A".into())), selectbox!("Spec", options: ["A", "Pro"], bind: spec), p![spec],
            btn!("Ask", onclick: move || ask.set("A".into())), selectbox!("Ask", options: ["A", "Pro"], bind: ask), p![ask],
            btn!("Code", onclick: move || coupon.set("A".into())), selectbox!("Code", options: ["A", "Pro"], bind: coupon), p![coupon],
            btn!("Extra", onclick: move || addon.set("A".into())), selectbox!("Extra", options: ["A", "Pro"], bind: addon), p![addon],
            btn!("Kept", onclick: move || included.set("A".into())), selectbox!("Kept", options: ["A", "Pro"], bind: included), p![included],
        ]
    });
    let said = text(&html);
    assert!(said.contains("You picked: Pro") && said.contains("Good choice") && said.contains("Selected"), "{said}");
}

#[test]
fn hundreds_in_a_loop() {
    let html = otttter_reactivity::Scope::new().render(|| div![(0..200).map(|at| pricing!(format!("Plan {at}"), amount: at)).collect::<Vec<Node>>()]).to_string();
    assert!(html.contains("Plan 199"));
}
