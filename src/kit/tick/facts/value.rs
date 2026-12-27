use super::item::{hex, number, on, FactTerm, Sense};
use super::live::Deed;
use super::twin;
use crate::kit::badge::words::state;
use crate::kit::chart::esc;
use crate::kit::face::flag_of;
use crate::kit::many_css::hue;
use crate::kit::picker::Date;
use crate::kit::stat::figure::{self, Format, Kind};
use crate::kit::tick::{button, part, sign, Act, Kid, Part};
use crate::kit::when::{Tongue, Word};
use crate::kit::Avatar;
use crate::{icons, Color, Look, Size, Visual};

const TICK: &str = "<svg class=\"ot-dl-draw\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3.4 8.500l3 3 6.200-6.800\"/></svg>";
const STAR: &str = "M8 1.400l2 4.200 4.600.600-3.400 3.200.900 4.600L8 11.700 3.900 14l.900-4.600L1.400 6.200 6 5.600z";

pub(super) struct Eye<'a> {
    pub tongue: &'static Tongue,
    pub today: Option<Date>,
    pub currency: Option<&'a str>,
    pub locale: Option<&'a str>,
    pub none: &'a str,
    pub roll: bool,
    pub flat: bool,
    pub lay: &'static str,
    pub find: &'a str,
}

pub(super) fn tick<N>() -> Kid<N> {
    Kid::Draw(TICK.into())
}

pub(super) fn mark<N>(icon: impl Into<Visual>) -> Part<N> {
    sign("ot-dl-i", icon)
}

pub(super) fn text<N>(class: &str, text: impl Into<String>) -> Part<N> {
    part("span", class).say(text)
}

pub(super) fn copier<N>(key: &str, name: &str, text: &str, done: bool, site: Option<&str>) -> Part<N> {
    let face = |class: &str, says: String, key: &str| {
        button(class, Act::Facts(Deed::Copy(key.into(), text.into()))).set("aria-label", says).add(mark(icons::copy())).add(part("span", "ot-dl-ok").set("aria-hidden", "true").add(tick()))
    };
    let says = format!("Copy {name}");
    let Some(site) = site else { return face("ot-dl-tool ot-dl-copy", says, name).set("data-done", done.to_string()) };
    let (press, told) = twin(site, key);
    part("span", "ot-dl-twin")
        .add(face("ot-dl-tool ot-dl-copy", says, key).set("id", press))
        .add(face("ot-dl-tool ot-dl-copy ot-dl-told", format!("Copied {name}"), key).set("id", told).set("tabindex", "-1"))
}

pub fn ago(days: i64) -> String {
    let far = days.unsigned_abs();
    let (count, unit) = match far {
        0..=6 => (far, "day"),
        7..=29 => (far / 7, "week"),
        30..=364 => (far / 30, "month"),
        _ => (far / 365, "year"),
    };
    let unit = if count == 1 { unit.to_string() } else { format!("{unit}s") };
    if days > 0 { format!("in {count} {unit}") } else { format!("{count} {unit} ago") }
}

pub(super) fn soft<N>(text: &str) -> Vec<Kid<N>> {
    let mut out: Vec<Kid<N>> = Vec::new();
    let mut from = 0;
    let mut start = 0;
    while start < text.len() {
        let end = text[start..].find(char::is_whitespace).map_or(text.len(), |at| start + at);
        let word = &text[start..end];
        if word.chars().count() > 12 {
            for (at, letter) in word.char_indices() {
                let cut = start + at + letter.len_utf8();
                let next = text[cut..end].chars().next();
                if next.is_some_and(|next| next.is_alphanumeric() && (letter == '@' || letter == '/' || letter == '_' || (letter == '.' && next.is_alphabetic()))) {
                    out.push(Kid::Text(text[from..cut].into()));
                    out.push(part("wbr", "").into());
                    from = cut;
                }
            }
        }
        start = end + text[end..].chars().next().map_or(1, char::len_utf8);
    }
    out.push(Kid::Text(text[from..].into()));
    out
}

pub(super) fn lit<N>(text: &str, find: &str) -> Vec<Kid<N>> {
    let find = find.trim().to_lowercase();
    let low = text.to_lowercase();
    if find.is_empty() || low.len() != text.len() {
        return soft(text);
    }
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = low[from..].find(&find).map(|at| at + from) {
        let end = at + find.len();
        if !text.is_char_boundary(at) || !text.is_char_boundary(end) {
            break;
        }
        if at > from {
            out.extend(soft(&text[from..at]));
        }
        out.push(part("mark", "ot-dl-hit").say(&text[at..end]).into());
        from = end;
    }
    if from < text.len() {
        out.extend(soft(&text[from..]));
    }
    out
}

fn bar<N>(share: f64, tone: &str) -> Part<N> {
    let share = share.clamp(0.0, 1.0) * 100.0;
    part("span", "ot-dl-bar").set("data-tone", tone).set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 100 4\" preserveAspectRatio=\"none\"><rect width=\"{share:.2}\" height=\"4\"/></svg>")))
}

pub(super) fn star<N>(share: f64) -> Part<N> {
    let near = (share.clamp(0.0, 1.0) * 4.0).round() * 4.0;
    part("span", "ot-dl-star").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 16 16\"><path d=\"{STAR}\"/></svg><svg viewBox=\"0 0 {near} 16\" width=\"{}em\" class=\"ot-dl-lit\"><path d=\"{STAR}\"/></svg>", near / 16.0 * 1.15)))
}

pub(super) fn chip<N>(sort: &str, name: &str, own: Option<Color>) -> Part<N> {
    let known = state(name);
    let color = own.or(known.color).unwrap_or_default();
    let head: Part<N> = match known.icon.filter(|_| sort == "status") {
        Some(icon) => mark(icon),
        None => part("i", "ot-dl-dot").set("aria-hidden", "true"),
    };
    part("span", "ot-dl-chip").set("data-sort", sort).set("data-hue", hue(color)).add(head).say(if sort == "status" { known.text } else { name.to_string() })
}

pub(super) fn swatch<N>(color: &str) -> Part<N> {
    part("span", "ot-dl-swatch").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 10 10\"><rect width=\"10\" height=\"10\" fill=\"{}\"/></svg>", esc(color))))
}

pub(super) fn verdict<N>(good: bool) -> Vec<Kid<N>> {
    let face: Part<N> = part("span", "ot-dl-yes").set("data-good", good.to_string()).set("aria-hidden", "true").add(if good { tick() } else { Kid::Draw(icons::x().to_string()) });
    vec![face.into(), text("sr-only", if good { "Yes" } else { "No" }).into()]
}

fn web(text: &str) -> String {
    if text.contains("://") || text.starts_with('/') || text.starts_with('#') || text.starts_with("mailto:") { text.into() } else { format!("https://{text}") }
}

fn bald(text: &str) -> &str {
    text.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").trim_end_matches('/')
}

impl Eye<'_> {
    pub fn format(&self, term: &FactTerm) -> Format {
        match term.sense {
            Sense::Money => {
                let code = term.unit.as_deref().or(self.currency).unwrap_or("USD");
                let mut format = Format::new(Some("money"), Some(code), self.locale);
                format.decimals = format.coin.as_ref().map(|(_, cents)| *cents);
                format
            }
            Sense::Percent => Format::new(Some("percent"), None, self.locale),
            Sense::Number => {
                let mut format = Format::new(term.unit.as_deref(), None, self.locale);
                if let Some(unit) = term.unit.as_ref().filter(|_| format.kind == Kind::Number) {
                    format.suffix = format!(" {unit}");
                }
                format
            }
            _ => Format::new(None, None, self.locale),
        }
    }

    pub fn written(&self, term: &FactTerm, value: &str) -> String {
        match term.sense {
            Sense::Money | Sense::Percent | Sense::Number => number(value).map_or_else(|| value.to_string(), |amount| self.format(term).write(amount)),
            Sense::Meter => {
                let unit = term.unit.as_ref().map(|unit| format!(" {unit}")).unwrap_or_default();
                let format = self.format(term);
                match (number(value), term.most) {
                    (Some(now), Some(most)) => format!("{} of {}{unit}", format.write(now), format.write(most)),
                    _ => format!("{value}{unit}"),
                }
            }
            Sense::Rating => number(value).map_or_else(|| value.to_string(), |score| self.format(term).write(score)),
            Sense::Date => Date::parse(value).map_or_else(|| value.to_string(), |date| self.tongue.write(date, self.tongue.nice)),
            Sense::Toggle => on(value).map_or_else(|| value.to_string(), |on| if on { "Yes".into() } else { "No".into() }),
            Sense::Status => state(value).text,
            _ => value.to_string(),
        }
    }

    pub fn plain(&self, term: &FactTerm, value: &str) -> String {
        match term.sense {
            Sense::Money | Sense::Number | Sense::Percent | Sense::Meter | Sense::Date | Sense::Toggle | Sense::Status => self.written(term, value),
            _ => value.into(),
        }
    }

    pub fn hits(&self, term: &FactTerm, value: &str, needle: &str) -> bool {
        needle.is_empty() || term.name.to_lowercase().contains(needle) || self.plain(term, value).to_lowercase().contains(needle)
    }

    fn relative(&self, date: Date) -> Option<String> {
        let days = date.days() - self.today?.days();
        Some(match days {
            0 => self.tongue.word(Word::Today).into(),
            1 => self.tongue.word(Word::Tomorrow).into(),
            -1 => self.tongue.word(Word::Yesterday).into(),
            _ => ago(days),
        })
    }

    fn figure<N>(&self, shown: &str) -> Part<N> {
        if self.roll && shown.chars().any(|letter| letter.is_ascii_digit()) {
            return part("span", "ot-dl-num ot-dl-roll").add(figure::cells(shown, false)).add(text("sr-only", shown));
        }
        text("ot-dl-num", shown)
    }

    fn anchor<N>(&self, href: String, shown: &str, away: bool) -> Part<N> {
        if self.flat {
            return part("span", "ot-dl-t").all(lit(shown, self.find));
        }
        let link = part("a", "ot-dl-link").set("href", href).all(lit(shown, self.find));
        if away {
            return link.set("target", "_blank").set("rel", "noopener noreferrer").add(mark(icons::arrow_up_right()));
        }
        link
    }

    fn moved<N>(&self, term: &FactTerm, value: &str, before: &str) -> Vec<Kid<N>> {
        let mut out: Vec<Kid<N>> = Vec::new();
        if value != before {
            let old = if before.trim().is_empty() { self.none.to_string() } else { self.written(term, before) };
            out.push(part("del", "ot-dl-del").say(old).into());
            out.push(mark(icons::arrow_right()).into());
        }
        out
    }

    fn change<N>(&self, term: &FactTerm, value: &str, before: &str) -> Option<Part<N>> {
        let change = self.format(term).change(number(value)?, number(before)?, false).filter(|change| change.way != 0)?;
        let good = (change.way > 0) != term.has("falls");
        let icon = if change.way > 0 { icons::arrow_up() } else { icons::arrow_down() };
        Some(part("span", "ot-dl-delta").set("data-good", good.to_string()).add(mark(icon)).add(text("", change.text)))
    }

    pub fn draw<N>(&self, term: &FactTerm, value: &str) -> Vec<Kid<N>> {
        let nothing = value.trim().is_empty();
        let brief = matches!(self.lay, "summary" | "hero" | "cards" | "grid") && matches!(term.sense, Sense::Money | Sense::Number | Sense::Percent);
        let mut out = term.was.as_deref().filter(|_| !brief).map(|before| self.moved(term, value, before)).unwrap_or_default();
        if nothing {
            out.push(text("ot-dl-none", self.none).into());
            return out;
        }
        out.extend(self.body(term, value));
        if matches!(term.sense, Sense::Money | Sense::Number | Sense::Percent) {
            out.extend(term.was.as_deref().and_then(|before| self.change(term, value, before)).map(Kid::from));
        }
        out
    }

    fn body<N>(&self, term: &FactTerm, value: &str) -> Vec<Kid<N>> {
        let shown = self.written(term, value);
        let one = |piece: Part<N>| vec![piece.into()];
        match term.sense {
            Sense::Money | Sense::Number => one(self.figure(&shown)),
            Sense::Percent => match number(value) {
                Some(share) if self.lay == "cards" || self.lay == "grid" => vec![self.figure(&shown).into(), bar(share / 100.0, "calm").set("data-wide", "").into()],
                Some(share) if !matches!(self.lay, "hero" | "summary" | "receipt" | "leaders") => vec![bar(share / 100.0, "calm").into(), self.figure(&shown).into()],
                _ => one(self.figure(&shown)),
            },
            Sense::Meter => match (number(value), term.most) {
                (Some(now), Some(most)) if most > 0.0 => {
                    let share = now / most;
                    let tone = if share >= 0.95 { "bad" } else if share >= 0.8 { "warn" } else { "calm" };
                    let told = if share >= 0.95 { Some("almost full") } else { None };
                    let mut out: Vec<Kid<N>> = vec![self.figure(&shown).into(), bar(share, tone).set("data-wide", "").into()];
                    out.extend(told.map(|told| text("sr-only", told).into()));
                    out
                }
                _ => one(self.figure(&shown)),
            },
            Sense::Rating => match number(value) {
                Some(score) => {
                    let most = term.most.unwrap_or(5.0).clamp(1.0, 10.0) as usize;
                    vec![part("span", "ot-dl-stars").all((0..most).map(|at| star(score - at as f64))).into(), self.figure(&shown).into(), text("sr-only", format!("of {most} stars")).into()]
                }
                None => one(self.figure(&shown)),
            },
            Sense::Date => match Date::parse(value) {
                Some(date) => {
                    let mut out: Vec<Kid<N>> = one(part("time", "ot-dl-num").set("datetime", date.to_string()).say(shown));
                    out.extend(term.has("ago").then(|| self.relative(date)).flatten().map(|near| text("ot-dl-note", near).into()));
                    out
                }
                None => one(self.figure(&shown)),
            },
            Sense::Status => one(chip("status", value, term.color)),
            Sense::Tags => one(part("span", "ot-dl-tags").all(value.split(',').map(str::trim).filter(|tag| !tag.is_empty()).map(|tag| chip("tag", tag, term.color.or_else(|| Some(Color::from_text(tag))))))),
            Sense::Person => {
                let mut face: Avatar<N> = Avatar { look: Look { size: Size::Xs, ..Look::default() }, name: Some(value.into()), src: term.src.clone(), ..Avatar::default() };
                let words = match &term.href {
                    Some(href) => self.anchor(href.clone(), value, false),
                    None => part("span", "ot-dl-t").all(lit(value, self.find)),
                };
                one(part("span", "ot-dl-who").add(part("span", "ot-dl-face").set("aria-hidden", "true").add(face.view())).add(words))
            }
            Sense::Link => {
                let href = term.href.clone().unwrap_or_else(|| web(value));
                let away = href.contains("://");
                one(self.anchor(href, bald(value), away))
            }
            Sense::Email => one(self.anchor(format!("mailto:{value}"), value, false)),
            Sense::Phone => one(self.anchor(format!("tel:{}", value.chars().filter(|letter| letter.is_ascii_digit() || *letter == '+').collect::<String>()), value, false)),
            Sense::Place => {
                let words = part("span", "ot-dl-lines").say(value);
                let href = term.href.clone().filter(|_| !self.flat);
                let map = href.map(|href| part("a", "ot-dl-link").set("href", href).set("target", "_blank").set("rel", "noopener noreferrer").add(mark(icons::map_pin())).say("Map"));
                let mut out = one(words);
                out.extend(map.map(Kid::from));
                out
            }
            Sense::Secret => {
                let last: String = if value.chars().count() > 12 { value.chars().skip(value.chars().count() - 4).collect() } else { String::new() };
                let dots = part("span", "ot-dl-dots").add(part("span", "").set("aria-hidden", "true").say(format!("\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}{last}"))).add(text("sr-only", "Hidden"));
                let mut out: Vec<Kid<N>> = vec![dots.into(), text("ot-dl-mono ot-dl-shown", value).into()];
                if !self.flat {
                    let eye = part("label", "ot-dl-tool ot-dl-eye").add(part("input", "").set("type", "checkbox").set("aria-label", format!("Show {}", term.name))).add(mark(icons::eye())).add(mark(icons::eye_off()));
                    out.push(eye.into());
                }
                out
            }
            Sense::Swatch => {
                let color = if hex(value) || value.chars().all(|letter| letter.is_ascii_alphanumeric() || "(),.%/ #-".contains(letter)) { value } else { "none" };
                vec![swatch(color).into(), text("ot-dl-mono", value).into()]
            }
            Sense::Flag => {
                let (code, name) = value.split_once(' ').map_or((value, value), |(code, name)| if code.len() == 2 { (code, name) } else { (value, value) });
                let flag = flag_of(code);
                if flag == code { one(part("span", "ot-dl-t").say(value)) } else { vec![part("span", "ot-dl-flag").set("aria-hidden", "true").say(flag).into(), part("span", "ot-dl-t").all(lit(name, self.find)).into()] }
            }
            Sense::File => {
                let words = match &term.href {
                    Some(href) if !self.flat => part("a", "ot-dl-link").set("href", href.clone()).set("download", "").all(lit(value, self.find)),
                    _ => part("span", "ot-dl-t").all(lit(value, self.find)),
                };
                vec![part("span", "ot-dl-file").set("aria-hidden", "true").say(value.rsplit_once('.').map_or("file", |(_, end)| end).chars().take(4).collect::<String>().to_uppercase()).into(), words.into()]
            }
            Sense::Code => one(part("code", "ot-dl-code").all(lit(value, self.find))),
            Sense::Toggle => match on(value) {
                Some(good) => {
                    let mut out = verdict(good);
                    out.truncate(1);
                    out.push(text("ot-dl-t", shown).into());
                    out
                }
                None => one(part("span", "ot-dl-t").all(lit(value, self.find))),
            },
            Sense::Text => match &term.href {
                Some(href) => one(self.anchor(href.clone(), value, href.contains("://"))),
                None if term.color.is_some() && !term.choices.is_empty() => one(chip("tag", value, term.color)),
                None => {
                    let unit = term.unit.as_ref().map(|unit| text("ot-dl-note", unit.clone()).into());
                    let mut out = one(part("span", if term.has("long") { "ot-dl-t ot-dl-lines" } else { "ot-dl-t" }).all(lit(value, self.find)));
                    out.extend(unit);
                    out
                }
            },
        }
    }
}
