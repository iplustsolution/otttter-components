use crate::kit::cx;
use crate::kit::form::{found, list_look, Choice, ListLook, POP_MOTION, POP_UNDER};
use crate::{Look, Visual};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picks(pub Vec<Choice>);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Menu {
    pub on: bool,
    pub typed: String,
    pub shut: bool,
}

pub trait Picked {
    fn picked(self) -> Choice;
}

fn plain(text: String) -> Choice {
    Choice { value: text.clone(), text, hint: None, icon: None, group: None }
}

macro_rules! plain_picks {
    ($($ty:ty),*) => {$(
        impl Picked for $ty {
            fn picked(self) -> Choice {
                plain(self.to_string())
            }
        }
    )*};
}
plain_picks!(&str, String, &String, char, i32, i64, u32, u64, usize, f64);

impl Picked for Choice {
    fn picked(self) -> Choice {
        self
    }
}

impl<T: Into<String>, H: Into<String>> Picked for (T, H) {
    fn picked(self) -> Choice {
        Choice { hint: Some(self.1.into()).filter(|hint| !hint.is_empty()), ..plain(self.0.into()) }
    }
}

impl<I: Into<Visual>, T: Into<String>, H: Into<String>> Picked for (I, T, H) {
    fn picked(self) -> Choice {
        Choice { icon: Some(self.0.into()), ..(self.1, self.2).picked() }
    }
}

impl<I: Into<Visual>, T: Into<String>, H: Into<String>, G: Into<String>> Picked for (I, T, H, G) {
    fn picked(self) -> Choice {
        Choice { group: Some(self.3.into()), ..(self.0, self.1, self.2).picked() }
    }
}

impl<P: Picked, const N: usize> From<[P; N]> for Picks {
    fn from(items: [P; N]) -> Picks {
        Picks(items.into_iter().map(Picked::picked).collect())
    }
}

impl<P: Picked> From<Vec<P>> for Picks {
    fn from(items: Vec<P>) -> Picks {
        Picks(items.into_iter().map(Picked::picked).collect())
    }
}

impl<P: Picked + Clone> From<&[P]> for Picks {
    fn from(items: &[P]) -> Picks {
        Picks(items.iter().cloned().map(Picked::picked).collect())
    }
}

impl<P: Picked + Clone, const N: usize> From<&[P; N]> for Picks {
    fn from(items: &[P; N]) -> Picks {
        items.as_slice().into()
    }
}

impl<P: Picked + Clone> From<&Vec<P>> for Picks {
    fn from(items: &Vec<P>) -> Picks {
        items.as_slice().into()
    }
}

impl From<&str> for Picks {
    fn from(item: &str) -> Picks {
        [item].into()
    }
}

impl From<String> for Picks {
    fn from(item: String) -> Picks {
        [item].into()
    }
}

pub fn sift(items: Vec<Choice>, typed: &str) -> Vec<Choice> {
    let typed = typed.trim().trim_start_matches('+');
    if typed.is_empty() {
        return items;
    }
    let near = |item: &Choice| {
        let starts = |text: &str| found(text, typed).map(|(at, _)| usize::from(at > 0));
        let hint = item.hint.as_deref().map(|hint| hint.trim_start_matches('+'));
        [starts(&item.text), hint.and_then(starts), starts(&item.value)].into_iter().flatten().min()
    };
    let mut kept: Vec<(usize, Choice)> = items.into_iter().filter_map(|item| near(&item).map(|rank| (rank, item))).collect();
    kept.sort_by_key(|(rank, _)| *rank);
    kept.into_iter().map(|(_, item)| Choice { group: None, ..item }).collect()
}

const CELL: &str = "grid size-9 cursor-pointer select-none place-items-center rounded-lg text-xl outline-none transition duration-150 hover:scale-110 hover:bg-stone-900/[0.06] focus:scale-110 focus:bg-stone-900/10 aria-selected:bg-stone-900/10 dark:hover:bg-white/10 dark:focus:bg-white/15 dark:aria-selected:bg-white/15 [&_svg]:!size-6 motion-reduce:hover:scale-100 motion-reduce:focus:scale-100";

pub fn menu_look(look: &Look, grid: bool) -> ListLook {
    let base = list_look(look, &cx(&["ot-menu", POP_UNDER, POP_MOTION]), None, None);
    if !grid {
        return base;
    }
    ListLook { option: CELL.into(), check: "hidden".into(), icon: "grid place-items-center", hint: "sr-only", group: "flex w-full flex-wrap gap-0.5 [&>:first-child]:w-full", ..base }
}

pub struct Country {
    pub code: &'static str,
    pub name: &'static str,
    pub dial: &'static str,
    pub shape: &'static str,
}

const ANY: &str = "999 999 999 999";

const COUNTRIES: [(&str, &str, &str, &str); 96] = [
    ("US", "United States", "1", "(999) 999-9999"), ("CA", "Canada", "1", "(999) 999-9999"), ("GB", "United Kingdom", "44", "9999 999999"), ("IN", "India", "91", "99999 99999"),
    ("AF", "Afghanistan", "93", "99 999 9999"), ("AL", "Albania", "355", "99 999 9999"), ("DZ", "Algeria", "213", "999 99 99 99"), ("AR", "Argentina", "54", "9 99 9999 9999"),
    ("AM", "Armenia", "374", "99 999999"), ("AU", "Australia", "61", "999 999 999"), ("AT", "Austria", "43", "999 9999999"), ("AZ", "Azerbaijan", "994", "99 999 99 99"),
    ("BH", "Bahrain", "973", "9999 9999"), ("BD", "Bangladesh", "880", "9999 999999"), ("BY", "Belarus", "375", "99 999 99 99"), ("BE", "Belgium", "32", "999 99 99 99"),
    ("BO", "Bolivia", "591", "9 999 9999"), ("BA", "Bosnia and Herzegovina", "387", "99 999 999"), ("BR", "Brazil", "55", "(99) 99999-9999"), ("BG", "Bulgaria", "359", "99 999 9999"),
    ("KH", "Cambodia", "855", "99 999 999"), ("CM", "Cameroon", "237", "9 99 99 99 99"), ("CL", "Chile", "56", "9 9999 9999"), ("CN", "China", "86", "999 9999 9999"),
    ("CO", "Colombia", "57", "999 999 9999"), ("CR", "Costa Rica", "506", "9999 9999"), ("HR", "Croatia", "385", "99 999 9999"), ("CY", "Cyprus", "357", "99 999999"),
    ("CZ", "Czechia", "420", "999 999 999"), ("DK", "Denmark", "45", "99 99 99 99"), ("DO", "Dominican Republic", "1", "(999) 999-9999"), ("EC", "Ecuador", "593", "99 999 9999"),
    ("EG", "Egypt", "20", "999 999 9999"), ("SV", "El Salvador", "503", "9999 9999"), ("EE", "Estonia", "372", "9999 9999"), ("ET", "Ethiopia", "251", "99 999 9999"),
    ("FI", "Finland", "358", "99 999 9999"), ("FR", "France", "33", "9 99 99 99 99"), ("GE", "Georgia", "995", "999 99 99 99"), ("DE", "Germany", "49", "9999 99999999"),
    ("GH", "Ghana", "233", "99 999 9999"), ("GR", "Greece", "30", "999 999 9999"), ("GT", "Guatemala", "502", "9999 9999"), ("HK", "Hong Kong", "852", "9999 9999"),
    ("HU", "Hungary", "36", "99 999 9999"), ("IS", "Iceland", "354", "999 9999"), ("ID", "Indonesia", "62", "999 9999 99999"), ("IQ", "Iraq", "964", "999 999 9999"),
    ("IE", "Ireland", "353", "99 999 9999"), ("IL", "Israel", "972", "99 999 9999"), ("IT", "Italy", "39", "999 999 9999"), ("CI", "Ivory Coast", "225", "99 99 99 99 99"),
    ("JP", "Japan", "81", "99 9999 9999"), ("JO", "Jordan", "962", "9 9999 9999"), ("KZ", "Kazakhstan", "7", "999 999 99 99"), ("KE", "Kenya", "254", "999 999999"),
    ("KW", "Kuwait", "965", "9999 9999"), ("LV", "Latvia", "371", "99 999 999"), ("LB", "Lebanon", "961", "99 999 999"), ("LT", "Lithuania", "370", "999 99999"),
    ("LU", "Luxembourg", "352", "999 999 999"), ("MY", "Malaysia", "60", "99 9999 9999"), ("MT", "Malta", "356", "9999 9999"), ("MX", "Mexico", "52", "99 9999 9999"),
    ("MA", "Morocco", "212", "999 999999"), ("NP", "Nepal", "977", "999 9999999"), ("NL", "Netherlands", "31", "9 99999999"), ("NZ", "New Zealand", "64", "99 999 99999"),
    ("NG", "Nigeria", "234", "999 999 9999"), ("NO", "Norway", "47", "999 99 999"), ("OM", "Oman", "968", "9999 9999"), ("PK", "Pakistan", "92", "999 9999999"),
    ("PE", "Peru", "51", "999 999 999"), ("PH", "Philippines", "63", "999 999 9999"), ("PL", "Poland", "48", "999 999 999"), ("PT", "Portugal", "351", "999 999 999"),
    ("QA", "Qatar", "974", "9999 9999"), ("RO", "Romania", "40", "999 999 999"), ("RU", "Russia", "7", "999 999-99-99"), ("SA", "Saudi Arabia", "966", "99 999 9999"),
    ("RS", "Serbia", "381", "99 9999999"), ("SG", "Singapore", "65", "9999 9999"), ("SK", "Slovakia", "421", "999 999 999"), ("ZA", "South Africa", "27", "99 999 9999"),
    ("KR", "South Korea", "82", "99 9999 9999"), ("ES", "Spain", "34", "999 99 99 99"), ("LK", "Sri Lanka", "94", "99 999 9999"), ("SE", "Sweden", "46", "99 999 99 99"),
    ("CH", "Switzerland", "41", "99 999 99 99"), ("TW", "Taiwan", "886", "999 999 999"), ("TH", "Thailand", "66", "99 999 9999"), ("TR", "Turkey", "90", "999 999 99 99"),
    ("UA", "Ukraine", "380", "99 999 9999"), ("AE", "United Arab Emirates", "971", "99 999 9999"), ("UY", "Uruguay", "598", "9 999 9999"), ("VN", "Vietnam", "84", "99 999 99 99"),
];

fn country_of(&(code, name, dial, shape): &(&'static str, &'static str, &'static str, &'static str)) -> Country {
    Country { code, name, dial, shape }
}

pub fn country(code: &str) -> Country {
    COUNTRIES.iter().find(|(known, ..)| known.eq_ignore_ascii_case(code)).map_or(Country { code: "", name: "", dial: "", shape: ANY }, country_of)
}

pub fn abroad(typed: &str, home: &str) -> Option<(Country, String)> {
    let digits: String = typed.trim_start().strip_prefix('+')?.chars().filter(char::is_ascii_digit).collect();
    let here = country(home);
    let there = Some(here).filter(|here| !here.dial.is_empty() && digits.starts_with(here.dial));
    let there = there.or_else(|| COUNTRIES.iter().find(|(_, _, dial, _)| digits.starts_with(dial)).map(country_of))?;
    let rest = digits[there.dial.len()..].to_string();
    Some((there, rest))
}

pub fn flag(code: &str) -> String {
    code.bytes().filter_map(|letter| char::from_u32(0x1F1E6 + u32::from(letter.to_ascii_uppercase().wrapping_sub(b'A')))).collect()
}

pub fn countries() -> Vec<Choice> {
    COUNTRIES.iter().map(|(code, name, dial, _)| Choice { value: (*code).into(), text: (*name).into(), hint: Some(format!("+{dial}")), icon: Some(flag(code).into()), group: None }).collect()
}

const EMOJI: [(&str, &str); 6] = [
    ("Smileys", "😀 grin happy|😂 laugh tears joy|🙂 smile|😉 wink|😍 love eyes|🥰 love hearts|😘 kiss|😎 cool sunglasses|🤩 star eyes wow|🥳 party|🤔 think|😅 sweat relief|😭 cry|😢 sad|😡 angry|😱 scream shock|😴 sleep|🤯 mind blown|🥺 please|🙄 eye roll|🤗 hug|🤫 quiet|😇 angel|🤖 robot|👻 ghost"),
    ("Hands and hearts", "👍 thumbs up yes|👎 thumbs down no|👏 clap|🙌 hooray hands|🙏 thanks please pray|👋 wave hello|🤝 handshake deal|💪 strong muscle|👌 okay|✌️ peace|🤞 luck fingers crossed|👀 eyes look|❤️ red heart love|🧡 orange heart|💛 yellow heart|💚 green heart|💙 blue heart|💜 purple heart|💔 broken heart|💯 hundred perfect"),
    ("Nature", "🔥 fire hot|✨ sparkles|⭐ star|🌈 rainbow|☀️ sun|🌙 moon night|⚡ lightning fast|❄️ snow cold|🌊 wave sea|🌱 plant grow|🌸 flower blossom|🌍 earth world|🐶 dog|🐱 cat|🦊 fox|🦀 crab rust|🦄 unicorn|🐝 bee"),
    ("Food", "☕ coffee|🍵 tea|🍕 pizza|🍔 burger|🍟 fries|🍣 sushi|🍩 donut|🍪 cookie|🎂 cake birthday|🍎 apple|🍌 banana|🥑 avocado|🍓 strawberry|🍺 beer|🍷 wine|🥂 cheers"),
    ("Things", "🚀 rocket launch ship|🎉 celebrate party|🎁 gift|🎯 target goal|🏆 trophy win|🥇 medal first|💡 idea light|💻 laptop computer|📱 phone|📷 camera|🎧 music headphones|🎸 guitar|⚽ football|🏀 basketball|✈️ plane travel|🚗 car|🏠 home house|💰 money|📈 chart up|📅 calendar date|📌 pin|🔒 lock|🔑 key|🛠️ tools"),
    ("Signs", "✅ done check|❌ no cross|⚠️ warning|❓ question|❗ important|➕ plus add|♻️ recycle|🔔 bell alert|💬 speech chat|🆕 new|🔝 top|⏳ waiting time"),
];

pub fn emoji() -> Vec<Choice> {
    let each = |group: &'static str, all: &'static str| {
        all.split('|').filter_map(|one| one.split_once(' ')).map(move |(sign, name)| Choice { value: sign.into(), text: sign.into(), hint: Some(name.into()), icon: None, group: Some(group.into()) })
    };
    EMOJI.iter().flat_map(|(group, all)| each(group, all)).collect()
}

const PALETTE: [(&str, &str); 24] = [
    ("Red", "#ef4444"), ("Orange", "#f97316"), ("Amber", "#f59e0b"), ("Yellow", "#eab308"), ("Lime", "#84cc16"), ("Green", "#22c55e"), ("Emerald", "#10b981"), ("Teal", "#14b8a6"),
    ("Cyan", "#06b6d4"), ("Sky", "#0ea5e9"), ("Blue", "#3b82f6"), ("Indigo", "#6366f1"), ("Violet", "#8b5cf6"), ("Purple", "#a855f7"), ("Fuchsia", "#d946ef"), ("Pink", "#ec4899"),
    ("Rose", "#f43f5e"), ("Brown", "#92400e"), ("Navy", "#1e3a8a"), ("Forest", "#14532d"), ("Black", "#0c0a09"), ("Gray", "#78716c"), ("Silver", "#d6d3d1"), ("White", "#ffffff"),
];

pub fn swatch(color: &str) -> Option<Visual> {
    let code = color.strip_prefix('#').filter(|code| matches!(code.len(), 3 | 6 | 8) && code.chars().all(|c| c.is_ascii_hexdigit()))?;
    Some(Visual::Svg(format!("<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"10.5\" fill=\"#{code}\" stroke=\"currentColor\" stroke-opacity=\".25\"/></svg>")))
}

pub fn palette() -> Vec<Choice> {
    PALETTE.iter().map(|(name, code)| Choice { value: (*code).into(), text: String::new(), hint: Some((*name).into()), icon: swatch(code), group: None }).collect()
}

struct Sum<'a> {
    left: std::iter::Peekable<std::str::Chars<'a>>,
    deep: usize,
}

impl Sum<'_> {
    fn all(&mut self) -> Option<f64> {
        let mut total = self.product()?;
        while let Some(sign) = self.left.next_if(|c| matches!(c, '+' | '-')) {
            let next = self.product()?;
            total += if sign == '+' { next } else { -next };
        }
        Some(total)
    }

    fn product(&mut self) -> Option<f64> {
        let mut total = self.one()?;
        while let Some(sign) = self.left.next_if(|c| matches!(c, '*' | '/')) {
            let next = self.one()?;
            total = if sign == '*' { total * next } else { total / next };
        }
        Some(total)
    }

    fn one(&mut self) -> Option<f64> {
        self.deep += 1;
        if self.deep > 60 {
            return None;
        }
        let value = if self.left.next_if_eq(&'-').is_some() {
            -self.one()?
        } else if self.left.next_if_eq(&'(').is_some() {
            let inside = self.all()?;
            self.left.next_if_eq(&')')?;
            inside
        } else {
            let mut text = String::new();
            while let Some(c) = self.left.next_if(|c| c.is_ascii_digit() || *c == '.') {
                text.push(c);
            }
            text.parse().ok()?
        };
        Some(if self.left.next_if_eq(&'%').is_some() { value / 100.0 } else { value })
    }
}

pub fn tidy(typed: &str) -> String {
    let swap = |c| match c {
        '×' | 'x' | 'X' => '*',
        '÷' => '/',
        '−' => '-',
        c => c,
    };
    typed.chars().map(swap).filter(|c| c.is_ascii_digit() || ".+-*/()%".contains(*c)).collect()
}

pub fn is_sum(typed: &str) -> bool {
    tidy(typed).trim_start_matches('-').contains(['+', '-', '*', '/', '(', '%'])
}

pub fn sum(typed: &str) -> Option<f64> {
    let clean = tidy(typed);
    let mut sum = Sum { left: clean.chars().peekable(), deep: 0 };
    let value = sum.all()?;
    (sum.left.next().is_none() && value.is_finite()).then_some(value)
}
