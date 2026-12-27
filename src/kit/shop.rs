use crate::kit::data::{far, CARD_FAR, OPTION_FAR};
use crate::kit::choice::{PRESS, STROKE};
use crate::kit::tick::group::CheckGroup;
use crate::kit::{cx, BORDER, FOCUS_RING, MUTED};
use crate::{Color, Look, Num, Radius, Size, Strs, Variant};

const INK: &str = "text-stone-950 dark:text-white";
const PANEL: &str = "rounded-2xl border border-stone-900/10 bg-white shadow-sm dark:border-white/10 dark:bg-stone-900";

#[doc(hidden)]
pub fn shop_money(value: f64, currency: &str, places: Option<usize>, after: bool) -> String {
    let value = if value.is_finite() { value } else { 0.0 };
    let places = places.unwrap_or(if (value * 100.0).round() % 100.0 == 0.0 { 0 } else { 2 }).min(4);
    let text = format!("{:.*}", places, value.abs());
    let (whole, cents) = text.split_once('.').map_or((text.as_str(), None), |(whole, cents)| (whole, Some(cents)));
    let whole = crate::kit::grouped(whole.parse::<f64>().unwrap_or(0.0));
    let amount = match cents {
        Some(cents) => format!("{whole}.{cents}"),
        None => whole,
    };
    let sign = if value < 0.0 && text.chars().any(|c| c.is_ascii_digit() && c != '0') { "\u{2212}" } else { "" };
    if after {
        format!("{sign}{amount}\u{a0}{currency}")
    } else {
        format!("{sign}{currency}{amount}")
    }
}

#[doc(hidden)]
pub fn shop_places(decimals: Option<Num>) -> Option<usize> {
    decimals.map(|n| n.get().round().clamp(0.0, 4.0) as usize)
}

#[doc(hidden)]
pub fn shop_saved(now: f64, was: Option<Num>) -> Option<u32> {
    let was = was?.get();
    (was > now && was > 0.0).then(|| ((was - now) / was * 100.0).round() as u32).filter(|off| *off > 0)
}

#[doc(hidden)]
pub fn shop_color(color: &str) -> String {
    color.chars().filter(|c| c.is_ascii_alphanumeric() || "#(),.% -".contains(*c)).take(48).collect()
}

#[doc(hidden)]
pub fn shop_dot(color: &str) -> String {
    format!(r#"<svg viewBox="0 0 2 2" aria-hidden="true" class="block size-full"><circle cx="1" cy="1" r="1" fill="{}"/></svg>"#, shop_color(color))
}

#[doc(hidden)]
pub const SHOP_CROSS: &str = r#"<svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true" class="pointer-events-none absolute inset-0 size-full stroke-stone-900/20 dark:stroke-white/25"><line x1="0" y1="100" x2="100" y2="0" vector-effect="non-scaling-stroke" stroke-width="1"/></svg>"#;

#[doc(hidden)]
pub fn shop_brand(name: &str) -> Option<String> {
    let key = name.to_lowercase();
    let icon = match key.trim() {
        "google" => otttter_icon::google(),
        "github" => otttter_icon::github(),
        "gitlab" => otttter_icon::gitlab(),
        "apple" => otttter_icon::apple(),
        "facebook" | "meta" => otttter_icon::facebook(),
        "x" | "twitter" => otttter_icon::x_logo(),
        "discord" => otttter_icon::discord(),
        "twitch" => otttter_icon::twitch(),
        "reddit" => otttter_icon::reddit(),
        "spotify" => otttter_icon::spotify(),
        "gmail" | "email" => otttter_icon::gmail(),
        _ => return None,
    };
    Some(icon.to_string())
}

const MASTERCARD: &str = r##"<svg viewBox="0 0 32 20" aria-hidden="true" class="h-3.5 w-auto"><circle cx="11" cy="10" r="8" fill="#EB001B"/><circle cx="21" cy="10" r="8" fill="#F79E1B"/><path d="M16 3.8a8 8 0 0 1 0 12.4a8 8 0 0 1 0-12.4z" fill="#FF5F00"/></svg>"##;

#[doc(hidden)]
pub fn shop_kind(name: &str) -> &'static str {
    let key = name.to_lowercase();
    if key.contains("card") || key.contains("credit") || key.contains("debit") {
        "card"
    } else if key.contains("paypal") {
        "paypal"
    } else if key.contains("apple") {
        "apple"
    } else if key.contains("google") {
        "google"
    } else if key.contains("klarna") {
        "klarna"
    } else {
        "icon"
    }
}

#[doc(hidden)]
pub fn shop_icon(name: &str) -> String {
    let key = name.to_lowercase();
    let icon = if key.contains("bank") || key.contains("transfer") {
        otttter_icon::landmark()
    } else if key.contains("cash") || key.contains("delivery") {
        otttter_icon::banknote()
    } else if key.contains("crypto") || key.contains("bitcoin") {
        otttter_icon::bitcoin()
    } else if key.contains("gift") {
        otttter_icon::gift()
    } else {
        otttter_icon::wallet()
    };
    icon.to_string()
}

#[doc(hidden)]
pub const SHOP_MASTERCARD: &str = MASTERCARD;

#[doc(hidden)]
#[macro_export]
macro_rules! __shop_marks {
    ($name:expr) => {{
        let __mark = "inline-flex h-6 shrink-0 items-center justify-center gap-0.5 rounded-md border border-stone-900/10 bg-white px-1.5 text-[0.7rem] leading-none shadow-xs dark:border-white/15 [&_svg]:size-3.5";
        let __nodes: ::std::vec::Vec<Node> = match $crate::kit::shop::shop_kind($name) {
            "card" => ::std::vec![
                span![class: __mark, span![class: "font-black italic tracking-tight text-[#1a1f71]", "VISA"]],
                span![class: __mark, span![class: "inline-flex [&_svg]:h-3.5 [&_svg]:w-auto", markup($crate::kit::shop::SHOP_MASTERCARD)]],
                span![class: __mark, span![class: "font-bold tracking-tight text-[#2e77bb]", "AMEX"]],
            ],
            "paypal" => ::std::vec![span![class: __mark, span![class: "text-[0.8rem] font-extrabold italic tracking-tight",
                span![class: "text-[#003087]", "Pay"], span![class: "text-[#009cde]", "Pal"]]]],
            "apple" => ::std::vec![span![class: __mark, span![class: "inline-flex items-center gap-0.5 text-[0.8rem] font-semibold text-black",
                markup($crate::icons::apple().color("#000").to_string()), "Pay"]]],
            "google" => ::std::vec![span![class: __mark, span![class: "inline-flex items-center gap-1 text-[0.8rem] font-semibold text-[#3c4043]",
                markup($crate::icons::google().to_string()), "Pay"]]],
            "klarna" => ::std::vec![span![class: "inline-flex h-6 shrink-0 items-center rounded-md bg-[#ffb3c7] px-2 text-[0.75rem] font-extrabold text-black", "Klarna."]],
            _ => ::std::vec![span![class: "inline-flex [&_svg]:size-5", markup($crate::kit::shop::shop_icon($name))]],
        };
        __nodes
    }};
}

fn lit(look: &Look) -> &'static crate::Tone {
    look.tone_or(Color::Primary)
}

fn radio_dot(look: &Look) -> String {
    cx(&[
        "pointer-events-none grid size-5 shrink-0 place-items-center rounded-full border-2 border-stone-300 bg-white transition dark:border-stone-600 dark:bg-stone-900",
        "after:size-2 after:scale-0 after:rounded-full after:bg-white after:transition group-has-[:checked]/opt:after:scale-100",
        radio_fill(look.color),
    ])
}

fn radio_fill(color: Option<Color>) -> &'static str {
    match color.unwrap_or(Color::Primary) {
        Color::Default | Color::Stone | Color::Neutral | Color::Zinc | Color::Gray | Color::Slate => {
            "group-has-[:checked]/opt:border-stone-900 group-has-[:checked]/opt:bg-stone-900 dark:group-has-[:checked]/opt:border-white dark:group-has-[:checked]/opt:bg-white dark:after:bg-stone-900"
        }
        Color::Secondary | Color::Violet | Color::Purple => "group-has-[:checked]/opt:border-violet-600 group-has-[:checked]/opt:bg-violet-600",
        Color::Success | Color::Emerald | Color::Green | Color::Teal => "group-has-[:checked]/opt:border-emerald-600 group-has-[:checked]/opt:bg-emerald-600",
        Color::Danger | Color::Red | Color::Rose | Color::Pink => "group-has-[:checked]/opt:border-rose-600 group-has-[:checked]/opt:bg-rose-600",
        Color::Info | Color::Sky | Color::Blue | Color::Cyan => "group-has-[:checked]/opt:border-sky-600 group-has-[:checked]/opt:bg-sky-600",
        Color::Indigo | Color::Fuchsia => "group-has-[:checked]/opt:border-indigo-600 group-has-[:checked]/opt:bg-indigo-600",
        _ => "group-has-[:checked]/opt:border-orange-600 group-has-[:checked]/opt:bg-orange-600",
    }
}

fn option_card(look: &Look) -> String {
    let tone = lit(look);
    cx(&[
        "group/opt relative flex cursor-pointer select-none gap-3 rounded-xl border bg-white p-4 text-left shadow-xs transition hover:border-stone-900/25 dark:bg-stone-900/60 dark:hover:border-white/25",
        "has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-50 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2",
        BORDER,
        tone.checked_line,
        &tone.focus.replace("focus-visible:", "has-[:focus-visible]:"),
    ])
}

const AMOUNT: [&str; 5] = ["text-sm", "text-lg", "text-2xl", "text-3xl", "text-5xl"];
const STRUCK: [&str; 5] = ["text-xs", "text-sm", "text-base", "text-lg", "text-2xl"];
const PERIOD: [&str; 5] = ["text-xs", "text-xs", "text-sm", "text-base", "text-lg"];
const SAVE_BADGE: [&str; 5] = ["px-1.5 text-[0.65rem]", "px-1.5 text-[0.7rem]", "px-2 py-0.5 text-xs", "px-2.5 py-0.5 text-sm", "px-3 py-1 text-base"];

props! {
    Price ["plain", "after"] {
        value: Num,
        was: Num,
        currency: String,
        decimals: Num,
        period: String,
        badge: String,
        free: String,
        amount_class: String,
        was_class: String,
        period_class: String,
        badge_class: String,
    }
}

impl<N> Price<N> {
    pub fn amount(&self) -> f64 {
        self.value.map_or(0.0, Num::get)
    }
    pub fn sign(&self) -> String {
        self.currency.clone().unwrap_or_else(|| "$".into())
    }
    pub fn show(&self, value: f64) -> String {
        shop_money(value, &self.sign(), shop_places(self.decimals), self.look.has("after"))
    }
    pub fn now_text(&self) -> String {
        let amount = self.amount();
        match &self.free {
            Some(free) if amount == 0.0 => free.clone(),
            _ => self.show(amount),
        }
    }
    pub fn was_text(&self) -> Option<String> {
        self.was.filter(|was| was.get() > self.amount()).map(|was| self.show(was.get()))
    }
    pub fn badge_text(&self) -> Option<String> {
        if self.look.has("plain") {
            return None;
        }
        self.badge.clone().or_else(|| shop_saved(self.amount(), self.was).map(|off| format!("\u{2212}{off}%")))
    }
    pub fn root_class(&self) -> String {
        self.look.finish("inline-flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-1")
    }
    pub fn amount_classes(&self) -> String {
        let ink = match self.look.color {
            None | Some(Color::Default) => INK,
            Some(color) => color.tone().ink,
        };
        crate::tw(&cx(&["font-semibold tracking-tight tabular-nums", ink, self.look.pick(AMOUNT)]), self.amount_class.as_deref())
    }
    pub fn was_classes(&self) -> String {
        crate::tw(&cx(&["tabular-nums line-through decoration-stone-400/80", MUTED, self.look.pick(STRUCK)]), self.was_class.as_deref())
    }
    pub fn period_classes(&self) -> String {
        crate::tw(&cx(&["font-medium", MUTED, self.look.pick(PERIOD)]), self.period_class.as_deref())
    }
    pub fn badge_classes(&self) -> String {
        crate::tw(
            &cx(&["self-center rounded-full bg-rose-500/12 font-semibold tabular-nums text-rose-700 dark:bg-rose-400/15 dark:text-rose-300", self.look.pick(SAVE_BADGE)]),
            self.badge_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! price {
    (@view $p:ident [$($a:tt)*] [$($b:tt)*] [$($o:tt)*]) => {{
        let __was = $p.was_text();
        let __now = $p.now_text();
        let __period = $p.period.take();
        let __read = ::std::format!("{}{}{}", __now, __period.clone().unwrap_or_default(),
            __was.as_ref().map(|was| ::std::format!(", was {was}")).unwrap_or_default());
        span![class: $p.root_class(), id: $p.look.id.take(), $($a)*
            span![class: "sr-only", __read],
            span![class: $p.amount_classes(), aria-hidden: "true", __now],
            __period.map(|period| span![class: $p.period_classes(), aria-hidden: "true", period]),
            __was.map(|was| s![class: $p.was_classes(), aria-hidden: "true", was]),
            $p.badge_text().map(|badge| span![class: $p.badge_classes(), badge]),
        ]
    }};
    ($v:literal $(, $($t:tt)*)?) => { $crate::__go!(@start price Price; value: $v $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start price Price; $($t)*) };
}

props! {
    Product ["list", "soldout", "liked", "noheart", "nocart"] {
        level: Num,
        name: String,
        href: String,
        image: String,
        images: Strs,
        alt: String,
        badge: String,
        text: String,
        price: Num,
        was: Num,
        currency: String,
        decimals: Num,
        rating: Num,
        reviews: Num,
        cart: String,
        liked: bool,
        image_class: String,
        body_class: String,
        name_class: String,
        button_class: String,
        badge_class: String,
    }
}

impl<N> Product<N> {
    pub fn list(&self) -> bool {
        self.look.has("list")
    }
    pub fn sold(&self) -> bool {
        self.look.has("soldout")
    }
    pub fn pictures(&mut self) -> Vec<String> {
        let mut all: Vec<String> = self.image.take().into_iter().collect();
        all.extend(self.images.take().unwrap_or_default().0);
        all
    }
    pub fn money(&self, value: f64) -> String {
        shop_money(value, self.currency.as_deref().unwrap_or("$"), shop_places(self.decimals), false)
    }
    pub fn badge_text(&self) -> Option<String> {
        if self.sold() {
            return Some("Sold out".into());
        }
        self.badge.clone().or_else(|| shop_saved(self.price.map_or(0.0, Num::get), self.was).map(|off| format!("\u{2212}{off}%")))
    }
    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&[
            "group/product relative flex min-w-0 overflow-hidden text-left transition duration-200 hover:shadow-md",
            PANEL,
            if self.list() { "flex-row gap-4 p-3 sm:gap-5 sm:p-4" } else { "w-full flex-col" },
        ]))
    }
    pub fn media_class(&self) -> String {
        crate::tw(
            &cx(&[
                "relative isolate shrink-0 overflow-hidden bg-stone-100 dark:bg-stone-800",
                if self.list() { "aspect-square w-24 self-start rounded-xl sm:w-40" } else { "aspect-[4/5] w-full" },
                if self.sold() { "[&_img]:opacity-60 [&_img]:grayscale" } else { "" },
            ]),
            self.image_class.as_deref(),
        )
    }
    pub fn body_classes(&self) -> String {
        crate::tw(if self.list() { "flex min-w-0 flex-1 flex-col gap-2" } else { "flex flex-1 flex-col gap-2 p-4" }, self.body_class.as_deref())
    }
    pub fn name_classes(&self) -> String {
        crate::tw(&cx(&["line-clamp-2 text-sm font-semibold leading-snug sm:text-base", INK]), self.name_class.as_deref())
    }
    pub fn badge_classes(&self, text: &str) -> String {
        let hot = text.contains('%') || text.starts_with('-') || text.starts_with('\u{2212}');
        crate::tw(
            &cx(&[
                "absolute left-2.5 top-2.5 z-10 rounded-full px-2 py-0.5 text-[0.7rem] font-semibold shadow-sm",
                if hot { "bg-rose-600 text-white" } else if self.sold() { "bg-stone-900/80 text-white" } else { "bg-white text-stone-900 dark:bg-stone-950 dark:text-white" },
            ]),
            self.badge_class.as_deref(),
        )
    }
    pub fn heart_class(&self) -> &'static str {
        "absolute right-2.5 top-2.5 z-10 grid size-9 cursor-pointer place-items-center rounded-full bg-white/90 text-stone-600 shadow-sm backdrop-blur transition hover:scale-105 hover:text-rose-500 active:scale-90 has-[:checked]:text-rose-500 has-[:checked]:[&_svg]:fill-current has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-rose-500 dark:bg-stone-900/85 dark:text-stone-300 [&_svg]:size-[1.15rem]"
    }
    pub fn button_classes(&self) -> String {
        let mut look = Look { color: Some(self.look.color.unwrap_or(Color::Default)), variant: self.look.variant, radius: self.look.radius, ..Look::default() };
        look.size = if self.look.sized { self.look.size } else { Size::Sm };
        let base = crate::kit::button::classes(&look, false, false);
        crate::tw(&cx(&[&base, "mt-auto", if self.list() { "w-full sm:w-auto sm:self-start" } else { "w-full" }]), self.button_class.as_deref())
    }
    pub fn first_class(&self) -> &'static str {
        "absolute inset-0 size-full object-cover transition duration-500 group-hover/product:scale-[1.03]"
    }
    pub fn second_class(&self) -> &'static str {
        "absolute inset-0 size-full object-cover opacity-0 transition duration-500 group-hover/product:opacity-100"
    }
}

#[macro_export]
macro_rules! product {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __liked = $b;
        $crate::__product!($p [$($a)*] [checked: __liked.get(), onclick: move |__e: Event| __liked.set(__e.checked),])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __on = $p.liked == ::core::option::Option::Some(true) || $p.look.has("liked");
        $crate::__product!($p [$($a)*] [checked: __on,])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start product Product; name: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start product Product; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __product {
    ($p:ident [$($a:tt)*] [$($h:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("product", &__uid);
        let __name = $p.name.take().unwrap_or_default();
        let __alt = $p.alt.take().unwrap_or_else(|| __name.clone());
        let __pics = $p.pictures();
        let __badge = $p.badge_text();
        let __sold = $p.sold();
        let __now = $p.price.map(|price| $p.money(price.get()));
        let __was = $p.was.filter(|was| was.get() > $p.price.map_or(0.0, $crate::Num::get)).map(|was| $p.money(was.get()));
        let __title = ::std::format!("{__id}-name");
        let __first = __pics.first().cloned().map(|src| img![class: $p.first_class(), src: src, alt: __alt.clone(), "loading": "lazy", "decoding": "async"]);
        let __second = __pics.get(1).cloned().map(|src| img![class: $p.second_class(), src: src, alt: "", aria-hidden: "true", "loading": "lazy", "decoding": "async"]);
        let __heart = (!$p.look.has("noheart")).then(|| label![class: $p.heart_class(), "title": "Wishlist",
            input![class: "sr-only", "type": "checkbox", aria-label: ::std::format!("Add {} to wishlist", __name), $($h)*],
            markup($crate::icons::heart().to_string()),
        ]);
        let __name_node: Node = match $p.href.take() {
            ::core::option::Option::Some(href) => a![href: href, class: "rounded-sm hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current", __name.clone()],
            ::core::option::Option::None => Node::from(__name.clone()),
        };
        let __rating = $p.rating.take().map(|rating| {
            let __count = $p.reviews.take().map(|n| ::std::format!("({})", $crate::kit::grouped(n.get())));
            div![class: "flex flex-wrap items-center gap-1.5",
                $crate::stars!(value: rating.get(), readonly, xs, label: "Rated"),
                __count.map(|count| span![class: "text-xs tabular-nums text-stone-500 dark:text-stone-400",
                    span![class: "sr-only", "Reviews: "], count]),
            ]
        });
        let __button = (!$p.look.has("nocart")).then(|| button![class: $p.button_classes(), "type": "button", disabled: __sold,
            aria-describedby: __title.clone(), $($a)*
            markup($crate::icons::shopping_bag().to_string()),
            span![if __sold { "Sold out".to_string() } else { $p.cart.take().unwrap_or_else(|| "Add to cart".to_string()) }],
        ]);
        article![class: $p.root_class(), id: __id.clone(), aria-labelledby: __title.clone(),
            div![class: $p.media_class(),
                __first, __second,
                __badge.clone().map(|text| span![class: $p.badge_classes(&text), text]),
                __heart,
            ],
            div![class: $p.body_classes(),
                div![class: "grid min-w-0 gap-0.5",
                    $crate::__titled!($p 3; class: $p.name_classes(), id: __title.clone(), __name_node),
                    $p.text.take().map(|text| p![class: "truncate text-sm text-stone-500 dark:text-stone-400", text]),
                ],
                __rating,
                __now.map(|now| p![class: "flex flex-wrap items-baseline gap-x-2",
                    span![class: "sr-only", "Price: "],
                    span![class: "text-base font-semibold tabular-nums text-stone-950 dark:text-white", now],
                    __was.map(|was| s![class: "text-sm tabular-nums text-stone-500 dark:text-stone-400",
                        span![class: "sr-only", "was "], was]),
                ]),
                __button,
            ],
        ]
    }};
}

props! {
    CartItem ["noremove", "fixed"] {
        level: Num,
        name: String,
        href: String,
        image: String,
        alt: String,
        options: Strs,
        text: String,
        price: Num,
        was: Num,
        currency: String,
        decimals: Num,
        value: Num,
        min: Num,
        max: Num,
        remove: String,
        image_class: String,
        name_class: String,
        price_class: String,
    }
}

impl<N> CartItem<N> {
    pub fn money(&self, value: f64) -> String {
        shop_money(value, self.currency.as_deref().unwrap_or("$"), shop_places(self.decimals).or(Some(2)), false)
    }
    pub fn low(&self) -> f64 {
        self.min.map_or(1.0, Num::get)
    }
    pub fn root_class(&self) -> String {
        self.look.finish("flex w-full min-w-0 gap-3 py-4 text-left sm:gap-5")
    }
    pub fn image_classes(&self) -> String {
        crate::tw("size-20 shrink-0 rounded-xl border border-stone-900/10 bg-stone-100 object-cover sm:size-24 dark:border-white/10 dark:bg-stone-800", self.image_class.as_deref())
    }
    pub fn name_classes(&self) -> String {
        crate::tw(&cx(&["text-sm font-semibold leading-snug sm:text-base", INK]), self.name_class.as_deref())
    }
    pub fn price_classes(&self) -> String {
        crate::tw(&cx(&["shrink-0 text-sm font-semibold tabular-nums sm:text-base", INK]), self.price_class.as_deref())
    }
}

#[macro_export]
macro_rules! cartitem {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __qty = $b;
        $crate::__cartitem!($p __qty [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __qty = state($p.value.map_or($p.low(), $crate::Num::get));
        $crate::__cartitem!($p __qty [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start cartitem CartItem; name: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start cartitem CartItem; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cartitem {
    ($p:ident $qty:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("cartitem", &__uid);
        let __name = $p.name.take().unwrap_or_default();
        let __count: f64 = $crate::kit::form::Step::to_f64($qty.get());
        let __each = $p.price.map_or(0.0, $crate::Num::get);
        let __line = $p.money(__each * __count);
        let __each_text = (__count != 1.0).then(|| ::std::format!("{} each", $p.money(__each)));
        let __was = $p.was.filter(|was| was.get() > __each).map(|was| $p.money(was.get() * __count));
        let __low = $p.low();
        let __high = $p.max.map_or(f64::MAX, $crate::Num::get);
        let __options = $p.options.take().unwrap_or_default();
        let __title = ::std::format!("{__id}-name");
        let __stepper: Node = if $p.look.has("fixed") {
            span![class: "text-sm text-stone-600 dark:text-stone-300", ::std::format!("Qty {}", $crate::kit::number(__count))]
        } else {
            $crate::stepper!(label: ::std::format!("Quantity of {}", __name), label_class: "sr-only", bind: $qty, min: __low, max: __high,
                size: if $p.look.sized { $p.look.size } else { $crate::Size::Sm }, color: $p.look.color.unwrap_or($crate::Color::Primary), class: "w-28")
        };
        let __name_node: Node = match $p.href.take() {
            ::core::option::Option::Some(href) => a![href: href, class: "hover:underline", __name.clone()],
            ::core::option::Option::None => Node::from(__name.clone()),
        };
        let __remove = (!$p.look.has("noremove")).then(|| button![
            class: "inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-lg px-2 text-sm font-medium text-stone-500 transition hover:bg-red-500/10 hover:text-red-600 focus-visible:outline-2 focus-visible:outline-red-500 dark:text-stone-400 dark:hover:text-red-400 [&_svg]:size-4",
            "type": "button", aria-label: ::std::format!("Remove {} from cart", __name), $($a)*
            markup($crate::icons::trash().to_string()),
            span![class: "max-sm:sr-only", $p.remove.take().unwrap_or_else(|| "Remove".to_string())],
        ]);
        div![class: $p.root_class(), id: __id.clone(), role: "group", aria-labelledby: __title.clone(),
            $p.image.take().map(|src| img![class: $p.image_classes(), src: src, alt: $p.alt.take().unwrap_or_else(|| __name.clone()), "loading": "lazy"]),
            div![class: "flex min-w-0 flex-1 flex-col gap-3",
                div![class: "flex min-w-0 items-start justify-between gap-3",
                    div![class: "grid min-w-0 gap-1",
                        $crate::__titled!($p 3; class: $p.name_classes(), id: __title.clone(), __name_node),
                        (!__options.is_empty()).then(|| p![class: "flex flex-wrap items-center gap-x-2 text-sm text-stone-500 dark:text-stone-400 [&>span+span]:border-l [&>span+span]:border-stone-900/15 [&>span+span]:pl-2 dark:[&>span+span]:border-white/15",
                            __options.iter().map(|o| span![o.clone()]).collect::<::std::vec::Vec<Node>>()]),
                        $p.text.take().map(|text| p![class: "inline-flex items-center gap-1 text-xs text-emerald-700 dark:text-emerald-400 [&_svg]:size-3.5",
                            markup($crate::icons::check().to_string()), text]),
                    ],
                    div![class: "grid shrink-0 justify-items-end gap-0.5 text-right",
                        p![class: $p.price_classes(), aria-live: "polite", span![class: "sr-only", "Line total: "], __line],
                        __was.map(|was| s![class: "text-xs tabular-nums text-stone-500 dark:text-stone-400", was]),
                        __each_text.map(|each| p![class: "text-xs tabular-nums text-stone-500 dark:text-stone-400", each]),
                    ],
                ],
                div![class: "mt-auto flex flex-wrap items-center justify-between gap-2", __stepper, __remove],
            ],
        ]
    }};
}

props! {
    Checkout ["nopromo", "plain"] {
        level: Num,
        title: String,
        subtotal: Num,
        shipping: Num,
        tax: Num,
        discount: Num,
        coupon: String,
        total: Num,
        lines: crate::Rows,
        currency: String,
        decimals: Num,
        button: String,
        href: String,
        action: N,
        note: String,
        placeholder: String,
        hint: String,
        error: String,
        total_class: String,
        button_class: String,
    }
}

impl<N> Checkout<N> {
    pub fn money(&self, value: f64) -> String {
        shop_money(value, self.currency.as_deref().unwrap_or("$"), shop_places(self.decimals).or(Some(2)), false)
    }
    pub fn sum(&self) -> f64 {
        let get = |n: Option<Num>| n.map_or(0.0, Num::get);
        self.total.map_or_else(|| get(self.subtotal) + get(self.shipping) + get(self.tax) - get(self.discount).abs(), Num::get)
    }
    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&["grid w-full min-w-0 gap-5 text-left", if self.look.has("plain") { "" } else { "rounded-2xl border border-stone-900/10 bg-stone-50 p-5 sm:p-6 dark:border-white/10 dark:bg-white/[0.03]" }]))
    }
    pub fn total_classes(&self) -> String {
        crate::tw(&cx(&["flex items-baseline justify-between gap-4 border-t border-stone-900/10 pt-4 text-base font-semibold dark:border-white/10", INK]), self.total_class.as_deref())
    }
    pub fn button_classes(&self) -> String {
        let look = Look { color: Some(self.look.color.unwrap_or(Color::Primary)), variant: self.look.variant, radius: self.look.radius, size: if self.look.sized { self.look.size } else { Size::Lg }, ..Look::default() };
        crate::tw(&cx(&[&crate::kit::button::classes(&look, false, false), "w-full"]), self.button_class.as_deref())
    }
    pub fn apply_class(&self) -> String {
        let look = Look { color: Some(Color::Default), variant: Some(Variant::Soft), size: Size::Md, radius: self.look.radius, ..Look::default() };
        crate::kit::button::classes(&look, false, false)
    }
    pub fn input_class(&self) -> String {
        cx(&[
            "h-10 w-full min-w-0 flex-1 rounded-lg border border-stone-900/15 bg-white px-3 text-sm text-stone-900 outline-none transition placeholder:text-stone-500 hover:border-stone-900/25 dark:border-white/15 dark:bg-stone-950 dark:text-white dark:placeholder:text-stone-400",
            "aria-invalid:border-red-500",
            lit(&self.look).focus_within.replace("focus-within:", "focus:").as_str(),
        ])
    }
}

#[macro_export]
macro_rules! checkout {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __code = $b;
        $crate::__checkout!($p [$($a)*] [value: __code.get(), oninput: move |__e: Event| __code.set(__e.value),])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {
        $crate::__checkout!($p [$($a)*] [])
    };
    ($($t:tt)*) => { $crate::__go!(@start checkout Checkout; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __checkout {
    ($p:ident [$($a:tt)*] [$($i:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("checkout", &__uid);
        let __row = "flex items-baseline justify-between gap-4 text-sm";
        let __muted = "text-stone-600 dark:text-stone-400";
        let __value = "font-medium tabular-nums text-stone-950 dark:text-white";
        let mut __rows: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        if let ::core::option::Option::Some(sub) = $p.subtotal {
            __rows.push(div![class: __row, dt![class: __muted, "Subtotal"], dd![class: __value, $p.money(sub.get())]]);
        }
        if let ::core::option::Option::Some(ship) = $p.shipping {
            let __free = ship.get() == 0.0;
            __rows.push(div![class: __row, dt![class: __muted, "Shipping"],
                dd![class: if __free { "font-medium text-emerald-700 dark:text-emerald-400" } else { __value }, if __free { "Free".to_string() } else { $p.money(ship.get()) }]]);
        }
        if let ::core::option::Option::Some(tax) = $p.tax {
            __rows.push(div![class: __row, dt![class: __muted, "Tax"], dd![class: __value, $p.money(tax.get())]]);
        }
        if let ::core::option::Option::Some(off) = $p.discount.filter(|off| off.get() != 0.0) {
            __rows.push(div![class: __row,
                dt![class: "flex flex-wrap items-center gap-2 text-stone-600 dark:text-stone-400", "Discount",
                    $p.coupon.take().filter(|code| !code.is_empty()).map(|code| span![class: "rounded-md bg-emerald-500/12 px-1.5 py-0.5 font-mono text-xs font-semibold text-emerald-700 dark:bg-emerald-400/15 dark:text-emerald-300", code])],
                dd![class: "font-medium tabular-nums text-emerald-700 dark:text-emerald-400", $p.money(-off.get().abs())]]);
        }
        for __line in $p.lines.take().unwrap_or_default().iter() {
            __rows.push(div![class: __row, dt![class: __muted, __line.first().cloned().unwrap_or_default()], dd![class: __value, __line.get(1).cloned().unwrap_or_default()]]);
        }
        let __promo_id = ::std::format!("{__id}-promo");
        let __msg_id = ::std::format!("{__id}-promo-msg");
        let __error = $p.error.take();
        let __hint = $p.hint.take().filter(|hint| !hint.is_empty());
        let __promo = (!$p.look.has("nopromo")).then(|| form![class: "grid gap-1.5", $($a)*
            label![class: "text-sm font-medium text-stone-800 dark:text-stone-200", "for": __promo_id.clone(), "Promo code"],
            div![class: "flex gap-2",
                input![class: $p.input_class(), id: __promo_id.clone(), name: "promo", "type": "text", "autocomplete": "off",
                    "autocapitalize": "characters", placeholder: $p.placeholder.take().unwrap_or_else(|| "Enter code".to_string()),
                    aria-invalid: __error.is_some().then_some("true"),
                    aria-describedby: (__error.is_some() || __hint.is_some()).then(|| __msg_id.clone()), $($i)*],
                button![class: $p.apply_class(), "type": "submit", "Apply"],
            ],
            match (__error, __hint) {
                (::core::option::Option::Some(error), _) => ::core::option::Option::Some(p![class: "text-xs font-medium text-red-600 dark:text-red-400", id: __msg_id.clone(), role: "alert", error]),
                (::core::option::Option::None, ::core::option::Option::Some(hint)) => ::core::option::Option::Some(p![class: "inline-flex items-center gap-1 text-xs font-medium text-emerald-700 dark:text-emerald-400 [&_svg]:size-3.5", id: __msg_id.clone(), role: "status", markup($crate::icons::circle_check().to_string()), hint]),
                _ => ::core::option::Option::None,
            },
        ]);
        let __label = $p.button.take().unwrap_or_else(|| "Checkout".to_string());
        let __action: Node = match ($p.action.take(), $p.href.take()) {
            (::core::option::Option::Some(node), _) => node,
            (::core::option::Option::None, ::core::option::Option::Some(href)) => a![class: $p.button_classes(), href: href, __label, markup($crate::icons::arrow_right().to_string())],
            (::core::option::Option::None, ::core::option::Option::None) => button![class: $p.button_classes(), "type": "button", __label, markup($crate::icons::arrow_right().to_string())],
        };
        let __kids = ::std::mem::take(&mut $p.kids);
        let __title_id = ::std::format!("{__id}-title");
        section![class: $p.root_class(), id: __id.clone(), aria-labelledby: __title_id.clone(),
            $crate::__titled!($p 2; class: "text-lg font-semibold tracking-tight text-stone-950 dark:text-white", id: __title_id.clone(), $p.title.take().unwrap_or_else(|| "Order summary".to_string())),
            (!__kids.is_empty()).then(|| div![class: "grid divide-y divide-stone-900/10 dark:divide-white/10", __kids]),
            dl![class: "grid gap-3",
                __rows,
                div![class: $p.total_classes(), dt!["Total"], dd![class: "text-lg tabular-nums", aria-live: "polite", $p.money($p.sum())]],
            ],
            __promo,
            __action,
            $p.note.take().map(|note| p![class: "flex items-center justify-center gap-1.5 text-center text-xs text-stone-500 dark:text-stone-400 [&_svg]:size-3.5",
                markup($crate::icons::shield().to_string()), note]),
        ]
    }};
}

const CHIP: [&str; 5] = ["h-8 min-w-8 px-2 text-xs", "h-9 min-w-9 px-2.5 text-xs", "h-11 min-w-11 px-3 text-sm", "h-12 min-w-12 px-4 text-base", "h-14 min-w-14 px-5 text-lg"];
const DOT: [&str; 5] = ["size-6", "size-7", "size-8", "size-10", "size-12"];

props! {
    VariantPick ["disabled"] {
        label: String,
        options: Strs,
        colors: Strs,
        out: Strs,
        value: String,
        name: String,
        aside: N,
        label_class: String,
        item_class: String,
        list_class: String,
    }
}

impl<N> VariantPick<N> {
    pub fn dots(&self) -> bool {
        self.colors.as_ref().is_some_and(|c| !c.is_empty())
    }
    pub fn root_class(&self) -> String {
        self.look.finish("grid min-w-0 gap-3 border-0 p-0")
    }
    pub fn label_classes(&self) -> String {
        crate::tw("text-sm font-medium text-stone-900 dark:text-white", self.label_class.as_deref())
    }
    pub fn list_classes(&self) -> String {
        crate::tw(if self.dots() { "flex flex-wrap items-center gap-3" } else { "flex flex-wrap gap-2" }, self.list_class.as_deref())
    }
    pub fn item_classes(&self) -> String {
        let focus = "has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-2 has-[:focus-visible]:outline-stone-900 dark:has-[:focus-visible]:outline-white";
        let base = if self.dots() {
            cx(&[
                "relative grid cursor-pointer place-items-center rounded-full p-0.5 ring-2 ring-transparent ring-offset-2 ring-offset-white transition hover:ring-stone-900/20 dark:ring-offset-stone-950 dark:hover:ring-white/30 has-[:checked]:ring-stone-900 dark:has-[:checked]:ring-white has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-40",
                focus,
                self.look.pick(DOT),
            ])
        } else {
            let tone = self.look.color.map(|c| c.tone());
            cx(&[
                "relative inline-flex cursor-pointer select-none items-center justify-center overflow-hidden rounded-lg border border-stone-900/15 bg-white font-medium text-stone-900 shadow-xs transition hover:bg-stone-50 dark:border-white/15 dark:bg-stone-900 dark:text-white dark:hover:bg-stone-800",
                "has-[:disabled]:cursor-not-allowed has-[:disabled]:bg-stone-50 has-[:disabled]:text-stone-400 has-[:disabled]:shadow-none dark:has-[:disabled]:bg-stone-900/40 dark:has-[:disabled]:text-stone-600",
                match tone {
                    Some(tone) => tone.checked_solid,
                    None => "has-[:checked]:border-stone-900 has-[:checked]:bg-stone-900 has-[:checked]:text-white dark:has-[:checked]:border-white dark:has-[:checked]:bg-white dark:has-[:checked]:text-stone-900",
                },
                if self.look.color.is_some() { "has-[:checked]:border-transparent" } else { "" },
                focus,
                self.look.pick(CHIP),
                self.look.radius.map_or("", Radius::class),
            ])
        };
        crate::tw(&base, self.item_class.as_deref())
    }
}

#[macro_export]
macro_rules! variant {
    (@view $p:ident [$($a:tt)*] [$($b:expr)?] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("variant", &__uid);
        let __group = $p.name.take().unwrap_or_else(|| __id.clone());
        let __picked = $crate::kit::choice::picked($p.value.take(), [$($b.get())?]);
        let (__item, __list) = ($p.item_classes(), $p.list_classes());
        let __colors = $p.colors.take().unwrap_or_default();
        let __out = $p.out.take().unwrap_or_default();
        let __dots = !__colors.is_empty();
        let __off = $p.look.has("disabled");
        let __label = $p.label.take();
        let __label_id = ::std::format!("{__id}-label");
        let __items: ::std::vec::Vec<Node> = $p.options.take().unwrap_or_default().iter().enumerate().map(|(__at, __o)| {
            let __gone = __out.iter().any(|x| x == __o);
            let __v = __o.clone();
            let __face: Node = if __dots {
                span![class: "block size-full overflow-hidden rounded-full border border-black/10 dark:border-white/15",
                    markup($crate::kit::shop::shop_dot(__colors.get(__at).unwrap_or("#d6d3d1")))]
            } else {
                span![__o.clone()]
            };
            label![class: __item.clone(), "title": if __gone { ::std::format!("{__o} (sold out)") } else { __o.clone() },
                input![class: "sr-only", "type": "radio", id: ::std::format!("{__id}-{__at}"), name: __group.clone(), value: __v.clone(),
                    checked: __picked.as_deref() == ::core::option::Option::Some(__o.as_str()), disabled: __gone || __off,
                    aria-label: if __dots || __gone { ::core::option::Option::Some(if __gone { ::std::format!("{__o}, sold out") } else { __o.clone() }) } else { ::core::option::Option::None },
                    $(onclick: move || $b.set(__v.clone()),)?
                    $($a)*
                ],
                __face,
                (__gone && !__dots).then(|| markup($crate::kit::shop::SHOP_CROSS)),
            ]
        }).collect();
        let __shown = __picked.clone().filter(|_| __dots);
        fieldset![class: $p.root_class(), id: __id.clone(), role: "radiogroup", aria-labelledby: __label.as_ref().map(|_| __label_id.clone()),
            (__label.is_some() || $p.aside.is_some()).then(|| div![class: "flex items-center justify-between gap-3 text-sm",
                __label.map(|text| p![class: $p.label_classes(), id: __label_id.clone(), text,
                    __shown.map(|picked| span![class: "ml-1.5 font-normal text-stone-500 dark:text-stone-400", picked])]),
                $p.aside.take().map(|aside| div![class: "font-medium text-orange-700 hover:text-orange-600 dark:text-orange-300 [&_a]:underline-offset-4 [&_a:hover]:underline", aside]),
            ]),
            div![class: __list, __items],
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start variant VariantPick; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start variant VariantPick; $($t)*) };
}

props! {
    ProductShots ["side", "noarrows"] {
        images: Strs,
        alts: Strs,
        value: Num,
        main_class: String,
        thumb_class: String,
    }
}

impl<N> ProductShots<N> {
    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&["grid w-full min-w-0 gap-3 sm:gap-4", if self.look.has("side") { "sm:grid-cols-[4.5rem_minmax(0,1fr)] md:grid-cols-[5.5rem_minmax(0,1fr)]" } else { "" }]))
    }
    pub fn main_classes(&self) -> String {
        crate::tw("group/shots relative aspect-square w-full overflow-hidden rounded-2xl bg-stone-100 dark:bg-stone-800", self.main_class.as_deref())
    }
    pub fn list_class(&self) -> &'static str {
        if self.look.has("side") {
            "flex gap-3 overflow-x-auto p-1 sm:order-first sm:flex-col sm:overflow-visible sm:p-0"
        } else {
            "flex gap-3 overflow-x-auto p-1"
        }
    }
    pub fn thumb_classes(&self) -> String {
        crate::tw(
            "relative block aspect-square w-16 shrink-0 cursor-pointer overflow-hidden rounded-xl bg-stone-100 ring-1 ring-stone-900/10 transition hover:opacity-90 sm:w-20 dark:bg-stone-800 dark:ring-white/10 has-[:checked]:ring-2 has-[:checked]:ring-stone-900 has-[:checked]:ring-offset-2 has-[:checked]:ring-offset-white dark:has-[:checked]:ring-white dark:has-[:checked]:ring-offset-stone-950 has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-offset-4 has-[:focus-visible]:outline-orange-600",
            self.thumb_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! productshots {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __at: State<usize> = $b;
        $crate::__productshots!($p __at [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __at: State<usize> = state($p.value.map_or(0, |n| n.get().max(0.0) as usize));
        $crate::__productshots!($p __at [$($a)*])
    }};
    ($($t:tt)*) => { $crate::__go!(@start productshots ProductShots; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __productshots {
    ($p:ident $at:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("shots", &__uid);
        let __images = $p.images.take().unwrap_or_default();
        let __alts = $p.alts.take().unwrap_or_default();
        let __count = __images.len();
        let __now = if __count == 0 { 0 } else { $at.get().min(__count - 1) };
        let __alt = |i: usize| __alts.get(i).map(::std::string::ToString::to_string).unwrap_or_else(|| ::std::format!("Picture {} of {}", i + 1, __count));
        let __big: ::std::vec::Vec<Node> = __images.iter().enumerate().map(|(i, src)| img![
            class: "absolute inset-0 size-full object-cover opacity-0 transition-opacity duration-300 data-[on=true]:opacity-100",
            src: src.clone(), alt: __alt(i), data-on: (i == __now).to_string(), aria-hidden: (i != __now).then_some("true"),
            "loading": if i == 0 { "eager" } else { "lazy" },
        ]).collect();
        let __arrow = "absolute top-1/2 z-10 grid size-10 -translate-y-1/2 cursor-pointer place-items-center rounded-full bg-white/90 text-stone-900 shadow-md backdrop-blur transition hover:bg-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 sm:opacity-0 sm:group-hover/shots:opacity-100 sm:focus-visible:opacity-100 dark:bg-stone-900/85 dark:text-white [&_svg]:size-5";
        let __arrows = (__count > 1 && !$p.look.has("noarrows")).then(|| ::std::vec![
            button![class: ::std::format!("{__arrow} left-3"), "type": "button", aria-label: "Previous picture", aria-controls: ::std::format!("{__id}-main"),
                onclick: move |_| $at.set((__now + __count - 1) % __count), markup($crate::icons::chevron_left().to_string())],
            button![class: ::std::format!("{__arrow} right-3"), "type": "button", aria-label: "Next picture", aria-controls: ::std::format!("{__id}-main"),
                onclick: move |_| $at.set((__now + 1) % __count), markup($crate::icons::chevron_right().to_string())],
            span![class: "absolute bottom-3 right-3 z-10 rounded-full bg-black/55 px-2 py-0.5 text-xs font-medium tabular-nums text-white backdrop-blur", aria-hidden: "true",
                ::std::format!("{} / {}", __now + 1, __count)],
        ]);
        let __thumb = $p.thumb_classes();
        let __thumbs: ::std::vec::Vec<Node> = __images.iter().enumerate().map(|(i, src)| label![class: __thumb.clone(),
            input![class: "sr-only", "type": "radio", name: ::std::format!("{__id}-pick"), value: i.to_string(), checked: i == __now,
                aria-label: ::std::format!("Show {}", __alt(i)), onclick: move || $at.set(i)],
            img![class: "size-full object-cover", src: src.clone(), alt: "", "loading": "lazy"],
        ]).collect();
        div![class: $p.root_class(), id: __id.clone(), $($a)*
            div![class: $p.main_classes(), id: ::std::format!("{__id}-main"), aria-live: "polite", __big, __arrows],
            (__count > 1).then(|| div![class: $p.list_class(), role: "radiogroup", aria-label: "Product pictures", __thumbs]),
        ]
    }};
}

props! {
    Review ["verified", "card", "nohelp"] {
        level: Num,
        title: String,
        text: String,
        author: String,
        date: String,
        rating: Num,
        avatar: String,
        helpful: Num,
        meta: String,
        title_class: String,
        text_class: String,
    }
}

impl<N> Review<N> {
    pub fn root_class(&self) -> String {
        self.look.finish(&cx(&["grid min-w-0 gap-3 text-left", if self.look.has("card") { "rounded-2xl border border-stone-900/10 bg-white p-5 shadow-sm dark:border-white/10 dark:bg-stone-900" } else { "py-6" }]))
    }
    pub fn title_classes(&self) -> String {
        crate::tw(&cx(&["text-base font-semibold", INK]), self.title_class.as_deref())
    }
    pub fn text_classes(&self) -> String {
        crate::tw("text-sm leading-6 text-stone-700 dark:text-stone-300", self.text_class.as_deref())
    }
    pub fn vote_class(&self) -> &'static str {
        "inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-full border border-stone-900/15 px-3 text-xs font-medium text-stone-700 transition hover:bg-stone-900/5 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-orange-600 aria-pressed:border-stone-900 aria-pressed:bg-stone-900 aria-pressed:text-white dark:border-white/15 dark:text-stone-300 dark:hover:bg-white/10 dark:aria-pressed:border-white dark:aria-pressed:bg-white dark:aria-pressed:text-stone-900 [&_svg]:size-3.5"
    }
}

#[macro_export]
macro_rules! review {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __vote: State<::std::string::String> = $b;
        $crate::__review!($p __vote [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __vote: State<::std::string::String> = state(::std::string::String::new());
        $crate::__review!($p __vote [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start review Review; title: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start review Review; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __review {
    ($p:ident $vote:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("review", &__uid);
        let __author = $p.author.take().unwrap_or_else(|| "Anonymous".to_string());
        let __face: Node = match $p.avatar.take() {
            ::core::option::Option::Some(src) => img![class: "size-10 shrink-0 rounded-full object-cover", src: src, alt: "", "loading": "lazy"],
            ::core::option::Option::None => span![class: "grid size-10 shrink-0 place-items-center rounded-full bg-orange-500/15 text-sm font-semibold text-orange-800 dark:bg-orange-400/15 dark:text-orange-200", aria-hidden: "true",
                $crate::kit::initials(&__author)],
        };
        let __mine = $vote.get();
        let __base = $p.helpful.map_or(0.0, $crate::Num::get);
        let __count = __base + if __mine == "up" { 1.0 } else { 0.0 };
        let __votes = (!$p.look.has("nohelp")).then(|| div![class: "flex flex-wrap items-center gap-2 pt-1",
            span![class: "text-xs text-stone-500 dark:text-stone-400", "Was this helpful?"],
            button![class: $p.vote_class(), "type": "button", aria-pressed: (__mine == "up").to_string(),
                onclick: move |_| $vote.set(if $vote.get() == "up" { ::std::string::String::new() } else { "up".to_string() }),
                markup($crate::icons::thumbs_up().to_string()), "Yes",
                (__count > 0.0).then(|| span![class: "tabular-nums opacity-70", ::std::format!("({})", $crate::kit::grouped(__count))])],
            button![class: $p.vote_class(), "type": "button", aria-pressed: (__mine == "down").to_string(),
                onclick: move |_| $vote.set(if $vote.get() == "down" { ::std::string::String::new() } else { "down".to_string() }),
                markup($crate::icons::thumbs_down().to_string()), "No"],
            (!__mine.is_empty()).then(|| span![class: "text-xs text-emerald-700 dark:text-emerald-400", role: "status", "Thanks for your feedback"]),
        ]);
        let __title = $p.title.take();
        let __title_id = ::std::format!("{__id}-title");
        article![class: $p.root_class(), id: __id.clone(), aria-labelledby: __title.as_ref().map(|_| __title_id.clone()), $($a)*
            div![class: "flex items-center gap-3",
                __face,
                div![class: "grid min-w-0 flex-1 gap-0.5",
                    div![class: "flex flex-wrap items-center gap-x-2 gap-y-1",
                        span![class: "truncate text-sm font-semibold text-stone-950 dark:text-white", __author],
                        $p.look.has("verified").then(|| span![class: "inline-flex items-center gap-1 text-xs font-medium text-emerald-700 dark:text-emerald-400 [&_svg]:size-3.5",
                            markup($crate::icons::badge_check().to_string()), "Verified buyer"]),
                    ],
                    $p.date.take().map(|date| span![class: "text-xs text-stone-500 dark:text-stone-400", date]),
                ],
            ],
            $p.rating.take().map(|rating| $crate::stars!(value: rating.get(), readonly, sm, label: "Rated")),
            __title.map(|title| $crate::__titled!($p 3; class: $p.title_classes(), id: __title_id.clone(), title)),
            $p.text.take().map(|text| p![class: $p.text_classes(), text]),
            $p.meta.take().map(|meta| p![class: "text-xs text-stone-500 dark:text-stone-400", meta]),
            ::std::mem::take(&mut $p.kids),
            __votes,
        ]
    }};
}

props! {
    Reviews [] {
        level: Num,
        value: Num,
        counts: crate::Nums,
        total: Num,
        title: String,
        bar_class: String,
    }
}

impl<N> Reviews<N> {
    pub fn counts(&self) -> Vec<f64> {
        let mut all: Vec<f64> = self.counts.as_ref().map(|c| c.0.clone()).unwrap_or_default();
        all.resize(5, 0.0);
        all.truncate(5);
        all
    }
    pub fn all(&self) -> f64 {
        self.total.map_or_else(|| self.counts().iter().sum(), Num::get)
    }
    pub fn average(&self) -> f64 {
        if let Some(value) = self.value {
            return value.get();
        }
        let counts = self.counts();
        let sum: f64 = counts.iter().sum();
        if sum <= 0.0 {
            return 0.0;
        }
        counts.iter().enumerate().map(|(i, n)| (5 - i) as f64 * n).sum::<f64>() / sum
    }
    pub fn root_class(&self) -> String {
        self.look.finish("grid w-full min-w-0 max-w-md gap-5 text-left")
    }
    pub fn bar_classes(&self) -> String {
        crate::tw(
            "block h-2 w-full min-w-0 flex-1 appearance-none overflow-hidden rounded-full border-0 bg-stone-900/10 dark:bg-white/10 [&::-webkit-progress-bar]:bg-transparent [&::-webkit-progress-value]:rounded-full [&::-webkit-progress-value]:bg-amber-400 [&::-webkit-progress-value]:transition-[width] [&::-moz-progress-bar]:rounded-full [&::-moz-progress-bar]:bg-amber-400",
            self.bar_class.as_deref(),
        )
    }
}

#[macro_export]
macro_rules! reviews {
    (@view $p:ident [$($a:tt)*] [$($b:expr)?] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("reviews", &__uid);
        let __avg = $p.average();
        let __all = $p.all();
        let __bar = $p.bar_classes();
        #[allow(unused_variables)]
        let __only: u8 = 0 $(+ ($crate::kit::form::Step::to_f64($b.get()).round().clamp(0.0, 5.0) as u8))?;
        let __rows: ::std::vec::Vec<Node> = $p.counts().iter().enumerate().map(|(__i, __n)| {
            let __star: u8 = 5 - __i as u8;
            let __pct = if __all > 0.0 { (__n / __all * 100.0).round() } else { 0.0 };
            let __inner = ::std::vec![
                span![class: "inline-flex w-7 shrink-0 items-center gap-0.5 text-sm font-medium tabular-nums text-stone-700 dark:text-stone-300 [&_svg]:size-3.5 [&_svg]:fill-amber-400 [&_svg]:text-amber-400",
                    __star.to_string(), markup($crate::icons::star().to_string())],
                progress![class: __bar.clone(), value: $crate::kit::number(*__n), "max": $crate::kit::number(__all.max(1.0)), aria-hidden: "true"],
                span![class: "w-10 shrink-0 text-right text-sm tabular-nums text-stone-500 dark:text-stone-400", ::std::format!("{}%", __pct)],
            ];
            let __read = ::std::format!("{} stars: {} reviews, {}%", __star, $crate::kit::grouped(*__n), __pct);
            let __row: Node = $crate::__shop_either!(
                [$($b)?]
                [button![class: "flex w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-1 transition hover:bg-stone-900/5 focus-visible:outline-2 focus-visible:outline-orange-600 aria-pressed:bg-amber-400/15 dark:hover:bg-white/5",
                    "type": "button", aria-pressed: (__only == __star).to_string(), aria-label: ::std::format!("{__read}. Show only these"),
                    $(onclick: move |_| $b.set($crate::kit::form::Step::from_f64(if __only == __star { 0.0 } else { __star as f64 })),)?
                    __inner]]
                [div![class: "flex items-center gap-3 px-2 py-1", role: "img", aria-label: __read, __inner]]
            );
            li![__row]
        }).collect();
        let __kids = ::std::mem::take(&mut $p.kids);
        let __title_id = ::std::format!("{__id}-title");
        section![class: $p.root_class(), id: __id.clone(), aria-labelledby: __title_id.clone(), $($a)*
            div![class: "grid gap-2",
                $crate::__titled!($p 2; class: "text-lg font-semibold tracking-tight text-stone-950 dark:text-white", id: __title_id.clone(), $p.title.take().unwrap_or_else(|| "Customer reviews".to_string())),
                div![class: "flex flex-wrap items-center gap-x-3 gap-y-1",
                    span![class: "text-4xl font-semibold tracking-tight tabular-nums text-stone-950 dark:text-white", ::std::format!("{:.1}", __avg)],
                    div![class: "grid gap-0.5",
                        $crate::stars!(value: __avg, readonly, sm, label: "Average rating"),
                        span![class: "text-sm text-stone-500 dark:text-stone-400", ::std::format!("Based on {} reviews", $crate::kit::grouped(__all))],
                    ],
                ],
            ],
            ul![class: "grid gap-1", __rows],
            (!__kids.is_empty()).then(|| div![class: "grid gap-3", __kids]),
        ]
    }};
    ($v:literal $(, $($t:tt)*)?) => { $crate::__go!(@start reviews Reviews; value: $v $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start reviews Reviews; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __shop_either {
    ([] [$($yes:tt)*] [$($no:tt)*]) => { $($no)* };
    ([$($x:tt)+] [$($yes:tt)*] [$($no:tt)*]) => { $($yes)* };
}

props! {
    Shipping ["disabled", "required", "list"] {
        label: String,
        error: String,
        options: Strs,
        etas: Strs,
        prices: Strs,
        value: String,
        name: String,
        hint: String,
        label_class: String,
        item_class: String,
        list_class: String,
    }
}

impl<N> Shipping<N> {
    pub fn root_class(&self) -> String {
        self.look.finish("grid w-full min-w-0 gap-3 border-0 p-0")
    }
    pub fn label_classes(&self) -> String {
        crate::tw("text-base font-semibold text-stone-950 dark:text-white", self.label_class.as_deref())
    }
    pub fn list_classes(&self) -> String {
        crate::tw(if self.look.has("list") { "grid gap-3" } else { "grid gap-3 sm:grid-cols-2" }, self.list_class.as_deref())
    }
    pub fn item_classes(&self) -> String {
        crate::tw(&option_card(&self.look), self.item_class.as_deref())
    }
    pub fn dot_class(&self) -> String {
        radio_dot(&self.look)
    }
}

#[macro_export]
macro_rules! shipping {
    (@view $p:ident [$($a:tt)*] [$($b:expr)?] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("shipping", &__uid);
        let __group = $p.name.take().unwrap_or_else(|| __id.clone());
        let __picked = $crate::kit::choice::picked($p.value.take(), [$($b.get())?]);
        let __etas = $p.etas.take().unwrap_or_default();
        let __prices = $p.prices.take().unwrap_or_default();
        let (__item, __dot) = ($p.item_classes(), $p.dot_class());
        let (__off, __required) = ($p.look.has("disabled"), $p.look.has("required"));
        let __items: ::std::vec::Vec<Node> = $p.options.take().unwrap_or_default().iter().enumerate().map(|(__at, __o)| {
            let __v = __o.clone();
            let __eta_id = ::std::format!("{__id}-{__at}-eta");
            label![class: __item.clone(),
                input![class: "sr-only", "type": "radio", name: __group.clone(), value: __v.clone(),
                    checked: __picked.as_deref() == ::core::option::Option::Some(__o.as_str()), disabled: __off, required: __required,
                    aria-describedby: __eta_id.clone(),
                    $(onclick: move || $b.set(__v.clone()),)?
                    $($a)*
                ],
                span![class: "flex min-w-0 flex-1 flex-col gap-1",
                    span![class: "text-sm font-semibold text-stone-950 dark:text-white", __o.clone()],
                    span![class: "text-sm text-stone-500 dark:text-stone-400", id: __eta_id,
                        __etas.get(__at).map(::std::string::ToString::to_string).unwrap_or_default()],
                    __prices.get(__at).map(|price| span![class: "mt-auto pt-2 text-sm font-semibold tabular-nums text-stone-950 dark:text-white", price.to_string()]),
                ],
                span![class: __dot.clone(), aria-hidden: "true"],
            ]
        }).collect();
        let __label_id = ::std::format!("{__id}-label");
        let __hint_id = $crate::kit::form::hint_id(&__id, &$p.hint, &$p.error);
        fieldset![class: $p.root_class(), id: __id.clone(), role: "radiogroup", aria-labelledby: __label_id.clone(), aria-describedby: __hint_id.clone(), aria-invalid: $p.error.is_some().then_some("true"),
            p![class: $p.label_classes(), id: __label_id.clone(), $p.label.take().unwrap_or_else(|| "Delivery method".to_string())],
            div![class: $p.list_classes(), __items],
            $crate::__message!($p, __hint_id, "text-sm text-stone-500 dark:text-stone-400"),
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start shipping Shipping; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start shipping Shipping; $($t)*) };
}

props! {
    Payment ["disabled", "required", "grid"] {
        label: String,
        error: String,
        options: Strs,
        hints: Strs,
        value: String,
        name: String,
        hint: String,
        label_class: String,
        item_class: String,
        list_class: String,
    }
}

impl<N> Payment<N> {
    pub fn root_class(&self) -> String {
        self.look.finish("grid w-full min-w-0 gap-3 border-0 p-0")
    }
    pub fn label_classes(&self) -> String {
        crate::tw("text-base font-semibold text-stone-950 dark:text-white", self.label_class.as_deref())
    }
    pub fn list_classes(&self) -> String {
        crate::tw(if self.look.has("grid") { "grid gap-3 sm:grid-cols-2" } else { "grid gap-3" }, self.list_class.as_deref())
    }
    pub fn item_classes(&self) -> String {
        crate::tw(&cx(&[&option_card(&self.look), "items-center"]), self.item_class.as_deref())
    }
    pub fn dot_class(&self) -> String {
        radio_dot(&self.look)
    }
    pub fn choices(&mut self) -> Strs {
        self.options.take().unwrap_or_else(|| Strs::from(["Card", "PayPal", "Apple Pay", "Google Pay"]))
    }
}

#[macro_export]
macro_rules! payment {
    (@view $p:ident [$($a:tt)*] [$($b:expr)?] [$($o:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("payment", &__uid);
        let __group = $p.name.take().unwrap_or_else(|| __id.clone());
        let __picked = $crate::kit::choice::picked($p.value.take(), [$($b.get())?]);
        let __hints = $p.hints.take().unwrap_or_default();
        let (__item, __dot) = ($p.item_classes(), $p.dot_class());
        let (__off, __required) = ($p.look.has("disabled"), $p.look.has("required"));
        let __items: ::std::vec::Vec<Node> = $p.choices().iter().enumerate().map(|(__at, __o)| {
            let __v = __o.clone();
            let __sub = __hints.get(__at).filter(|hint| !hint.is_empty()).map(|hint| span![class: "text-xs text-stone-500 dark:text-stone-400", hint.to_string()]);
            label![class: __item.clone(),
                input![class: "sr-only", "type": "radio", name: __group.clone(), value: __v.clone(),
                    checked: __picked.as_deref() == ::core::option::Option::Some(__o.as_str()), disabled: __off, required: __required,
                    $(onclick: move || $b.set(__v.clone()),)?
                    $($a)*
                ],
                span![class: __dot.clone(), aria-hidden: "true"],
                span![class: "grid min-w-0 flex-1 gap-0.5",
                    span![class: "text-sm font-semibold text-stone-950 dark:text-white", __o.clone()],
                    __sub,
                ],
                span![class: "flex shrink-0 flex-wrap items-center justify-end gap-1 text-stone-500 dark:text-stone-400", aria-hidden: "true",
                    $crate::__shop_marks!(__o)],
            ]
        }).collect();
        let __label_id = ::std::format!("{__id}-label");
        let __kids = ::std::mem::take(&mut $p.kids);
        let __hint_id = $crate::kit::form::hint_id(&__id, &$p.hint, &$p.error);
        fieldset![class: $p.root_class(), id: __id.clone(), role: "radiogroup", aria-labelledby: __label_id.clone(), aria-describedby: __hint_id.clone(), aria-invalid: $p.error.is_some().then_some("true"),
            p![class: $p.label_classes(), id: __label_id.clone(), $p.label.take().unwrap_or_else(|| "Payment method".to_string())],
            div![class: $p.list_classes(), __items],
            $crate::__message!($p, __hint_id, "text-sm text-stone-500 dark:text-stone-400"),
            (!__kids.is_empty()).then(|| div![class: "grid gap-3", __kids]),
        ]
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start payment Payment; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start payment Payment; $($t)*) };
}

pub fn retick(ticked: &[String], value: &str, on: bool) -> Vec<String> {
    let kept = ticked.iter().filter(|ticked| *ticked != value).cloned();
    kept.chain(on.then(|| value.to_string())).collect()
}

impl<N> CheckGroup<N> {
    fn far_class(&self) -> &'static str {
        if self.look.has("horizontal") && !self.look.has("cards") {
            return "";
        }
        far(self.page_size, self.options.as_ref().map_or(0, Strs::len), if self.look.has("cards") { CARD_FAR } else { OPTION_FAR })
    }
    pub fn root_class(&self) -> String {
        self.look.finish("m-0 grid min-w-0 gap-3 border-0 p-0 text-left")
    }
    pub fn label_classes(&self) -> String {
        crate::tw("text-sm font-semibold text-stone-950 dark:text-white", self.label_class.as_deref())
    }
    pub fn list_classes(&self) -> String {
        let list = if self.look.has("cards") {
            "grid gap-3 sm:grid-cols-2"
        } else if self.look.has("horizontal") {
            "flex flex-wrap gap-x-6 gap-y-3"
        } else {
            "grid gap-3"
        };
        crate::tw(list, self.list_class.as_deref())
    }
    pub fn item_classes(&self) -> String {
        let base = if self.look.has("cards") {
            cx(&[&option_card(&self.look), "items-start"])
        } else {
            "group/opt relative flex cursor-pointer select-none items-start gap-3 has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-50".to_string()
        };
        crate::tw(&cx(&[&base, self.far_class()]), self.item_class.as_deref())
    }
    pub fn box_class(&self) -> String {
        let tone = lit(&self.look);
        cx(&[
            "peer col-start-1 row-start-1 size-[1.125rem] shrink-0 cursor-pointer appearance-none rounded-[0.3rem] border-2 border-stone-300 bg-white shadow-xs transition hover:border-stone-400 disabled:cursor-not-allowed dark:border-stone-600 dark:bg-stone-900",
            FOCUS_RING,
            tone.focus,
            tone.box_checked,
            PRESS,
        ])
    }
    pub fn mark_class(&self) -> String {
        cx(&["pointer-events-none col-start-1 row-start-1 grid scale-50 place-items-center text-white opacity-0 transition peer-checked:scale-100 peer-checked:opacity-100 [&_svg]:size-3", STROKE])
    }
    pub fn order(&self) -> bool {
        self.look.has("cards")
    }
}

#[macro_export]
macro_rules! checkgroup {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__weigh_tick!($o __checkgroup_light __checkgroup_rich $p $b $a) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start checkgroup CheckGroup; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start checkgroup CheckGroup; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __checkgroup_light {
    ($p:ident [$($b:expr)?] [$($a:tt)*]) => {{
        let __uid = uid();
        let __id = $p.look.id_with("checkgroup", &__uid);
        let __group = $p.name.take().unwrap_or_else(|| __id.clone());
        let __given: ::std::vec::Vec<::std::string::String> = $p.value.take().map(|v| v.0).unwrap_or_default();
        #[allow(unused_mut, unused_assignments)]
        let mut __ticked = __given;
        let __paged = $crate::kit::data::asked($p.page_size).map(|__size| (__size, state(1usize), state(__ticked.clone())));
        if let ::core::option::Option::Some((_, _, __own)) = __paged {
            __ticked = __own.get();
        }
        $( __ticked = $b.get(); )?
        let (__item, __box, __drawn, __cards, __off) = ($p.item_classes(), $p.box_class(), $p.mark_class(), $p.order(), $p.look.has("disabled"));
        let __options = $p.options.take().unwrap_or_default();
        let __hints = $p.hints.take().unwrap_or_default();
        let __hint_id = $crate::kit::form::hint_id(&__id, &$p.hint, &$p.error);
        let __invalid = $p.error.is_some();
        let __sheet = $crate::kit::data::Sheet::new(__options.len(), __paged.map(|__paged| __paged.0), __paged.map_or(1, |__paged| __paged.1.get()));
        let __all = ::std::rc::Rc::new(__options.0.clone());
        let __ticked: ::std::collections::HashSet<::std::string::String> = __ticked.into_iter().collect();
        let __away = |__places: ::core::ops::Range<usize>| -> ::std::vec::Vec<Node> {
            __options.0[__places].iter().filter(|__o| __ticked.contains(*__o)).map(|__o| input!["type": "hidden", name: __group.clone(), value: __o.clone(), disabled: __off]).collect()
        };
        let (__before, __after) = (__away(0..__sheet.from), __away(__sheet.to..__options.len()));
        let __items: ::std::vec::Vec<Node> = __options.iter().enumerate().take(__sheet.to).skip(__sheet.from).map(|(__at, __o)| {
            #[allow(unused_variables)]
            let (__v, __all) = (__o.clone(), ::std::rc::Rc::clone(&__all));
            let __sub = __hints.get(__at).filter(|hint| !hint.is_empty()).map(|hint| span![class: "text-sm text-stone-500 dark:text-stone-400", hint.to_string()]);
            let __tick = input![class: __box.clone(), "type": "checkbox", name: __group.clone(), value: __v.clone(),
                checked: __ticked.contains(__o), disabled: __off, aria-invalid: __invalid.then_some("true"), aria-describedby: __hint_id.clone().filter(|_| __invalid),
                $(onclick: move |__e: Event| {
                    let __now = $b.get();
                    let __next: ::std::vec::Vec<::std::string::String> = __all.iter()
                        .filter(|o| if **o == __v { __e.checked } else { __now.contains(o) })
                        .cloned().collect();
                    $b.set(__next);
                },)?
                $($a)*
            ];
            let __tick = match __paged {
                ::core::option::Option::Some((_, _, __own)) => $crate::__join!(__tick; onchange: move |__e: Event| __own.update(|__now| *__now = $crate::kit::shop::retick(__now, &__e.value, __e.checked))),
                ::core::option::Option::None => __tick,
            };
            label![class: __item.clone(),
                span![class: if __cards { "order-last ml-auto grid shrink-0 place-items-center pt-0.5" } else { "grid shrink-0 place-items-center pt-0.5" },
                    __tick,
                    span![class: __drawn.clone(), aria-hidden: "true",
                        markup($crate::icons::check().stroke_width(3.5).to_string())],
                ],
                span![class: "grid min-w-0 gap-0.5",
                    span![class: "text-sm font-medium leading-tight text-stone-900 dark:text-stone-100", __o.clone()],
                    __sub,
                ],
            ]
        }).collect();
        let __label_id = ::std::format!("{__id}-label");
        let __label = $p.label.take();
        fieldset![class: $p.root_class(), id: __id.clone(), aria-labelledby: __label.as_ref().map(|_| __label_id.clone()), aria-describedby: __hint_id.clone(),
            __label.map(|text| p![class: $p.label_classes(), id: __label_id.clone(), text]),
            __before,
            div![class: $p.list_classes(), __items],
            __after,
            $p.empty.take().filter(|_| __options.is_empty()).map(|__text| p![class: "text-sm text-stone-500 dark:text-stone-400", __text]),
            __paged.map(|(_, __now, _)| ::std::vec![
                $crate::__foot!($p __sheet __now, "", __id.clone(), "Options", "Option pages"),
                $crate::__foot_sample!($p __sheet),
            ]),
            $crate::__message!($p, __hint_id, "text-sm text-stone-500 dark:text-stone-400"),
        ]
    }};
}
