use crate::kit::sect::Bell;

const HUSH: u32 = 2_000;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(Option<String>),
    Tick(usize),
    Vote(bool),
    Copy(&'static str),
    Copied(&'static str, bool),
    Hush(u32),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub live: bool,
    pub ticks: Option<Vec<usize>>,
    pub vote: Option<bool>,
    pub said: Option<(&'static str, bool, u32)>,
    pub stamps: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Copy(&'static str, String),
    Keep(String, String),
}

#[derive(Default)]
pub struct Done {
    pub asks: Vec<Ask>,
    pub later: Option<(u32, Deed)>,
}

#[derive(Clone, Default)]
pub struct Kit {
    pub remember: Option<String>,
    pub ticked: Vec<usize>,
    pub code: Option<String>,
    pub anchor: Option<String>,
    pub oncheck: Option<Bell<(usize, bool)>>,
    pub onvote: Option<Bell<bool>>,
}

pub fn address(page: &str, id: &str) -> String {
    format!("{}#{id}", page.split('#').next().unwrap_or_default())
}

pub fn save(ticks: &[usize], vote: Option<bool>) -> String {
    let ticks: Vec<String> = ticks.iter().map(ToString::to_string).collect();
    let vote = match vote {
        Some(true) => "yes",
        Some(false) => "no",
        None => "",
    };
    format!("{}|{vote}", ticks.join(","))
}

pub fn load(text: &str) -> (Vec<usize>, Option<bool>) {
    let (ticks, vote) = text.split_once('|').unwrap_or((text, ""));
    let vote = match vote {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    };
    (ticks.split(',').filter_map(|at| at.parse().ok()).collect(), vote)
}

impl Kit {
    pub fn ticks<'a>(&'a self, mood: &'a Mood) -> &'a [usize] {
        mood.ticks.as_deref().unwrap_or(&self.ticked)
    }

    pub fn act(&self, mood: &mut Mood, deed: &Deed, checked: bool) -> Done {
        let mut done = Done::default();
        match deed {
            Deed::Wake(saved) => {
                mood.live = true;
                if let Some(saved) = saved {
                    let (ticks, vote) = load(saved);
                    mood.ticks = Some(ticks);
                    mood.vote = vote;
                }
            }
            Deed::Tick(at) => {
                let mut ticks = self.ticks(mood).to_vec();
                ticks.retain(|known| known != at);
                if checked {
                    ticks.push(*at);
                    ticks.sort_unstable();
                }
                mood.ticks = Some(ticks);
                self.oncheck.iter().for_each(|tell| tell((*at, checked)));
                self.keep(mood, &mut done);
            }
            Deed::Vote(good) => {
                mood.vote = Some(*good);
                self.onvote.iter().for_each(|tell| tell(*good));
                self.keep(mood, &mut done);
            }
            Deed::Copy(name) => {
                let text = if *name == "code" { &self.code } else { &self.anchor };
                done.asks.extend(text.iter().map(|text| Ask::Copy(name, text.clone())));
            }
            Deed::Copied(name, good) => {
                mood.stamps = mood.stamps.wrapping_add(1);
                mood.said = Some((name, *good, mood.stamps));
                done.later = Some((HUSH, Deed::Hush(mood.stamps)));
            }
            Deed::Hush(stamp) if mood.said.is_some_and(|(.., last)| last == *stamp) => mood.said = None,
            Deed::Hush(_) => {}
        }
        done
    }

    fn keep(&self, mood: &Mood, done: &mut Done) {
        done.asks.extend(self.remember.iter().map(|name| Ask::Keep(name.clone(), save(self.ticks(mood), mood.vote))));
    }
}
