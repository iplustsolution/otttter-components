use std::rc::Rc;

use crate::kit::folk::Texts;
use crate::kit::Testimonial;
use crate::{icons, Color, Look, Maybe, Num, Strs, Visual};

pub type Voted = Rc<dyn Fn(String, bool)>;

pub fn voter(tell: impl Fn(String, bool) + 'static) -> Voted {
    Rc::new(tell)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Praise {
    pub text: String,
    pub key: Option<String>,
    pub name: Option<String>,
    pub role: Option<String>,
    pub company: Option<String>,
    pub src: Option<String>,
    pub face: Option<String>,
    pub handle: Option<String>,
    pub title: Option<String>,
    pub stars: Option<f64>,
    pub marks: Vec<String>,
    pub date: Option<String>,
    pub source: Option<String>,
    pub href: Option<String>,
    pub link: Option<String>,
    pub logo: Option<Visual>,
    pub image: Option<String>,
    pub images: Vec<String>,
    pub product: Option<String>,
    pub product_image: Option<String>,
    pub results: Vec<(String, String)>,
    pub aspects: Vec<(String, String)>,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
    pub tags: Vec<String>,
    pub topics: Vec<String>,
    pub reply: Option<String>,
    pub reply_by: Option<String>,
    pub likes: Option<f64>,
    pub helpful: Option<f64>,
    pub ribbon: Option<String>,
    pub translated: Option<String>,
    pub original: Option<String>,
    pub color: Option<Color>,
    pub span: usize,
    pub rows: usize,
    pub words: Vec<&'static str>,
}

pub fn praise(text: impl Into<String>) -> Praise {
    Praise { text: text.into(), ..Praise::default() }
}

macro_rules! texts {
    ($($name:ident),*) => {
        $(pub fn $name(mut self, text: impl Maybe) -> Self {
            self.$name = text.maybe();
            self
        })*
    };
}

macro_rules! lists {
    ($($name:ident),*) => {
        $(pub fn $name(mut self, all: impl Into<Strs>) -> Self {
            self.$name = all.into().0;
            self
        })*
    };
}

macro_rules! numbers {
    ($($name:ident),*) => {
        $(pub fn $name(mut self, number: impl Into<Num>) -> Self {
            self.$name = Some(number.into().get());
            self
        })*
    };
}

macro_rules! words {
    ($($name:ident),*) => {
        $(pub fn $name(mut self) -> Self {
            self.words.push(stringify!($name));
            self
        })*
    };
}

impl Praise {
    texts!(key, name, role, company, src, face, handle, title, date, source, href, link, image, product, product_image, reply, reply_by, ribbon, translated, original);
    lists!(images, pros, cons, tags);
    numbers!(stars, likes, helpful);
    words!(verified, featured, hero, split, cover, bubble, post, letter, note, film, case, stamp, compact, plain, center, reverse);

    pub fn mark(mut self, words: impl Into<Strs>) -> Self {
        self.marks.extend(words.into().0);
        self
    }

    pub fn topic(mut self, topic: impl Into<Strs>) -> Self {
        self.topics.extend(topic.into().0);
        self
    }

    pub fn result(mut self, number: impl Into<String>, text: impl Into<String>) -> Self {
        self.results.push((number.into(), text.into()));
        self
    }

    pub fn aspect(mut self, name: impl Into<String>, score: impl Into<String>) -> Self {
        self.aspects.push((name.into(), score.into()));
        self
    }

    pub fn logo(mut self, logo: impl Into<Visual>) -> Self {
        self.logo = Some(logo.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn span(mut self, columns: usize) -> Self {
        self.span = columns;
        self
    }

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    pub fn id(&self) -> String {
        self.key.clone().or_else(|| self.name.clone()).unwrap_or_else(|| self.text.clone())
    }

    pub fn who(&self) -> String {
        self.name.clone().or_else(|| self.company.clone()).unwrap_or_else(|| "A customer".into())
    }

    pub fn holds(&self, wanted: &str) -> bool {
        let wanted = wanted.trim().to_lowercase();
        let own = [Some(&self.text), self.title.as_ref(), self.name.as_ref(), self.role.as_ref(), self.company.as_ref(), self.product.as_ref()];
        wanted.split_whitespace().all(|word| own.iter().flatten().any(|text| text.to_lowercase().contains(word)) || self.topics.iter().chain(&self.tags).any(|text| text.to_lowercase().contains(word)))
    }

    pub fn card<N>(self, look: &Look) -> Testimonial<N> {
        let some = |all: Vec<String>| (!all.is_empty()).then_some(Strs(all));
        let pairs = |all: Vec<(String, String)>| (!all.is_empty()).then_some(Texts(all));
        let mut own = look.clone();
        own.color = self.color.or(own.color);
        for word in &self.words {
            if !own.has(word) {
                own.words.insert(0, word);
            }
        }
        Testimonial {
            look: own,
            key: Some(self.id()),
            text: Some(self.text),
            name: self.name,
            role: self.role,
            company: self.company,
            src: self.src,
            face: self.face,
            handle: self.handle,
            title: self.title,
            stars: self.stars.map(Num),
            mark: some(self.marks),
            date: self.date,
            source: self.source,
            href: self.href,
            link: self.link,
            logo: self.logo,
            image: self.image,
            images: some(self.images),
            product: self.product,
            product_image: self.product_image,
            result: pairs(self.results),
            aspects: pairs(self.aspects),
            pros: some(self.pros),
            cons: some(self.cons),
            tags: some(self.tags),
            reply: self.reply,
            reply_by: self.reply_by,
            likes: self.likes.map(Num),
            helpful: self.helpful.map(Num),
            ribbon: self.ribbon,
            translated: self.translated,
            original: self.original,
            bare: Some(true),
            ..Testimonial::default()
        }
    }
}

impl From<&str> for Praise {
    fn from(text: &str) -> Praise {
        praise(text)
    }
}

impl From<String> for Praise {
    fn from(text: String) -> Praise {
        praise(text)
    }
}

impl<A: Into<String>, B: Maybe> From<(A, B)> for Praise {
    fn from((text, name): (A, B)) -> Praise {
        praise(text).name(name)
    }
}

impl<A: Into<String>, B: Maybe, C: Maybe> From<(A, B, C)> for Praise {
    fn from((text, name, role): (A, B, C)) -> Praise {
        praise(text).name(name).role(role)
    }
}

impl<A: Into<String>, B: Maybe, C: Maybe, D: Maybe> From<(A, B, C, D)> for Praise {
    fn from((text, name, role, src): (A, B, C, D)) -> Praise {
        praise(text).name(name).role(role).src(src)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Praises(pub Vec<Praise>);

impl<P: Into<Praise>> From<Vec<P>> for Praises {
    fn from(all: Vec<P>) -> Praises {
        Praises(all.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Praise>, const N: usize> From<[P; N]> for Praises {
    fn from(all: [P; N]) -> Praises {
        Praises(all.into_iter().map(Into::into).collect())
    }
}

impl<P: Into<Praise> + Clone> From<&[P]> for Praises {
    fn from(all: &[P]) -> Praises {
        Praises(all.iter().cloned().map(Into::into).collect())
    }
}

impl<P: Into<Praise> + Clone> From<&Vec<P>> for Praises {
    fn from(all: &Vec<P>) -> Praises {
        Praises::from(all.as_slice())
    }
}

fn same(one: char, two: char) -> bool {
    one == two || one.to_lowercase().eq(two.to_lowercase())
}

pub fn cut(text: &str, marks: &[String], every: bool) -> Vec<(String, bool)> {
    let letters: Vec<char> = text.chars().collect();
    let mut on = vec![0usize; letters.len()];
    for (at, mark) in marks.iter().enumerate() {
        let mark: Vec<char> = mark.trim().chars().collect();
        if mark.is_empty() || mark.len() > letters.len() {
            continue;
        }
        let mut start = 0;
        while start + mark.len() <= letters.len() {
            let end = start + mark.len();
            let fits = on[start..end].iter().all(|taken| *taken == 0) && letters[start..end].iter().zip(&mark).all(|(one, two)| same(*one, *two));
            if !fits {
                start += 1;
                continue;
            }
            on[start..end].iter_mut().for_each(|spot| *spot = start * marks.len() + at + 1);
            if !every {
                break;
            }
            start = end;
        }
    }
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut last = 0;
    for (letter, mark) in letters.into_iter().zip(on) {
        match out.last_mut() {
            Some((piece, _)) if mark == last => piece.push(letter),
            _ => out.push((letter.to_string(), mark > 0)),
        }
        last = mark;
    }
    out
}

pub fn source(name: &str) -> (Option<Visual>, String) {
    let key: String = name.trim().to_lowercase().chars().filter(|letter| letter.is_ascii_alphanumeric()).collect();
    let (icon, label) = match key.as_str() {
        "x" | "twitter" => (icons::x_logo(), "X"),
        "producthunt" => (icons::product_hunt(), "Product Hunt"),
        "github" => (icons::github(), "GitHub"),
        "gitlab" => (icons::gitlab(), "GitLab"),
        "google" | "googlereviews" => (icons::google(), "Google"),
        "googleplay" | "playstore" => (icons::google_play(), "Google Play"),
        "appstore" | "apple" => (icons::apple(), "App Store"),
        "reddit" => (icons::reddit(), "Reddit"),
        "youtube" => (icons::youtube(), "YouTube"),
        "instagram" => (icons::instagram(), "Instagram"),
        "facebook" => (icons::facebook(), "Facebook"),
        "threads" => (icons::threads(), "Threads"),
        "bluesky" => (icons::bluesky(), "Bluesky"),
        "mastodon" => (icons::mastodon(), "Mastodon"),
        "tiktok" => (icons::tiktok(), "TikTok"),
        "discord" => (icons::discord(), "Discord"),
        "yelp" => (icons::yelp(), "Yelp"),
        "tripadvisor" => (icons::tripadvisor(), "Tripadvisor"),
        "email" | "mail" => (icons::mail(), "Email"),
        "chat" => (icons::message_circle(), "Chat"),
        "linkedin" => return (Some(Visual::Text("in".into())), "LinkedIn".into()),
        "g2" => return (None, "G2".into()),
        _ => return (None, name.trim().into()),
    };
    (Some(icon.into()), label.into())
}

pub fn average(all: &[Praise]) -> Option<f64> {
    let scores: Vec<f64> = all.iter().filter_map(|one| one.stars).filter(|score| score.is_finite()).map(|score| score.clamp(0.0, 5.0)).collect();
    (!scores.is_empty()).then(|| scores.iter().sum::<f64>() / scores.len() as f64)
}

pub fn step(score: f64) -> usize {
    if score.is_finite() { score.round().clamp(1.0, 5.0) as usize } else { 1 }
}

pub fn spread(all: &[Praise]) -> [f64; 5] {
    let mut out = [0.0; 5];
    for score in all.iter().filter_map(|one| one.stars) {
        out[5 - step(score)] += 1.0;
    }
    out
}

pub fn age(date: &str) -> Option<i64> {
    let day = date.trim().get(..10).unwrap_or(date.trim());
    let mut parts = day.split('-').map(|part| part.parse::<i64>().ok());
    match (parts.next().flatten(), parts.next().flatten(), parts.next().flatten()) {
        (Some(year), Some(month), Some(day)) => Some(year * 372 + month * 31 + day),
        _ => None,
    }
}

pub fn day(date: &str) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let plain = date.trim();
    let parts: Vec<&str> = plain.get(..10).unwrap_or(plain).split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return plain.into();
    };
    match (month.parse::<usize>().ok().and_then(|month| MONTHS.get(month.wrapping_sub(1))), day.parse::<u32>().ok()) {
        (Some(month), Some(day)) if year.len() == 4 => format!("{month} {day}, {year}"),
        _ => plain.into(),
    }
}
