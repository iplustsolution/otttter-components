use crate::kit::sect::Run;
use crate::{Color, Num, Strs, Visual};

#[derive(Clone, Debug, PartialEq)]
pub enum Hold {
    Switch(bool),
    Slide(f64, f64, f64),
    Count(f64, f64, f64),
}

#[derive(Clone, Default)]
pub struct PopRow {
    pub id: Option<String>,
    pub title: String,
    pub text: Option<String>,
    pub icon: Option<Visual>,
    pub color: Option<Color>,
    pub value: Option<String>,
    pub badge: Option<String>,
    pub keys: Option<String>,
    pub image: Option<String>,
    pub person: Option<String>,
    pub href: Option<String>,
    pub off: Option<String>,
    pub hold: Option<Hold>,
    pub danger: bool,
    pub heading: bool,
    pub strong: bool,
    pub stays: bool,
    pub page: Option<String>,
    pub run: Option<Run>,
}

#[derive(Clone, Default)]
pub struct PopPage {
    pub id: String,
    pub title: String,
    pub text: Option<String>,
    pub rows: Vec<PopRow>,
}

pub fn poppage(id: impl ToString, title: impl ToString) -> PopPage {
    PopPage { id: id.to_string(), title: title.to_string(), ..PopPage::default() }
}

impl PopPage {
    pub fn text(mut self, text: impl ToString) -> Self {
        self.text = Some(text.to_string());
        self
    }

    pub fn rows(mut self, rows: impl Into<PopRows>) -> Self {
        self.rows = rows.into().0;
        self
    }
}

#[derive(Clone, Default)]
pub struct PopPages(pub Vec<PopPage>);

impl<const N: usize> From<[PopPage; N]> for PopPages {
    fn from(pages: [PopPage; N]) -> PopPages {
        PopPages(pages.into())
    }
}

impl From<Vec<PopPage>> for PopPages {
    fn from(pages: Vec<PopPage>) -> PopPages {
        PopPages(pages)
    }
}

pub fn poprow(title: impl ToString) -> PopRow {
    PopRow { title: title.to_string(), ..PopRow::default() }
}

impl PopRow {
    pub fn id(mut self, id: impl ToString) -> Self {
        self.id = Some(id.to_string());
        self
    }

    pub fn text(mut self, text: impl ToString) -> Self {
        self.text = Some(text.to_string());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn value(mut self, value: impl ToString) -> Self {
        self.value = Some(value.to_string());
        self
    }

    pub fn badge(mut self, badge: impl ToString) -> Self {
        self.badge = Some(badge.to_string());
        self
    }

    pub fn keys(mut self, keys: impl ToString) -> Self {
        self.keys = Some(keys.to_string());
        self
    }

    pub fn image(mut self, image: impl ToString) -> Self {
        self.image = Some(image.to_string());
        self
    }

    pub fn person(mut self, name: impl ToString) -> Self {
        self.person = Some(name.to_string());
        self
    }

    pub fn href(mut self, href: impl ToString) -> Self {
        self.href = Some(href.to_string());
        self
    }

    pub fn off(mut self, why: impl ToString) -> Self {
        self.off = Some(why.to_string());
        self
    }

    pub fn switch(mut self, on: bool) -> Self {
        self.hold = Some(Hold::Switch(on));
        self
    }

    pub fn slide(mut self, now: impl Into<Num>, min: impl Into<Num>, max: impl Into<Num>) -> Self {
        let (min, max) = ordered(min.into().get(), max.into().get());
        self.hold = Some(Hold::Slide(within(now.into().get(), min, max), min, max));
        self
    }

    pub fn count(mut self, now: impl Into<Num>, min: impl Into<Num>, max: impl Into<Num>) -> Self {
        let (min, max) = ordered(min.into().get(), max.into().get());
        self.hold = Some(Hold::Count(within(now.into().get(), min, max), min, max));
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn heading(mut self) -> Self {
        self.heading = true;
        self
    }

    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    pub fn stays(mut self) -> Self {
        self.stays = true;
        self
    }

    pub fn page(mut self, id: impl ToString) -> Self {
        self.page = Some(id.to_string());
        self
    }

    pub fn act(mut self, run: impl Fn() + 'static) -> Self {
        self.run = Some(std::rc::Rc::new(run));
        self
    }

    pub fn name(&self) -> String {
        self.id.clone().unwrap_or_else(|| self.title.clone())
    }
}

fn ordered(one: f64, two: f64) -> (f64, f64) {
    let (one, two) = (if one.is_finite() { one } else { 0.0 }, if two.is_finite() { two } else { 100.0 });
    (one.min(two), one.max(two))
}

pub fn within(now: f64, min: f64, max: f64) -> f64 {
    if now.is_finite() {
        now.max(min).min(max)
    } else {
        min
    }
}

impl From<&str> for PopRow {
    fn from(title: &str) -> PopRow {
        poprow(title)
    }
}

impl From<String> for PopRow {
    fn from(title: String) -> PopRow {
        poprow(title)
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for PopRow {
    fn from((title, value): (A, B)) -> PopRow {
        poprow(title).value(value)
    }
}

#[derive(Clone, Default)]
pub struct PopRows(pub Vec<PopRow>);

impl<R: Into<PopRow>, const N: usize> From<[R; N]> for PopRows {
    fn from(rows: [R; N]) -> PopRows {
        PopRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<PopRow>> From<Vec<R>> for PopRows {
    fn from(rows: Vec<R>) -> PopRows {
        PopRows(rows.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopStep {
    pub target: String,
    pub title: String,
    pub text: Option<String>,
    pub icon: Option<Visual>,
    pub image: Option<String>,
    pub next: Option<String>,
    pub side: Option<&'static str>,
}

pub fn popstep(target: impl ToString, title: impl ToString) -> PopStep {
    PopStep { target: target.to_string(), title: title.to_string(), ..PopStep::default() }
}

impl PopStep {
    pub fn text(mut self, text: impl ToString) -> Self {
        self.text = Some(text.to_string());
        self
    }

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn image(mut self, image: impl ToString) -> Self {
        self.image = Some(image.to_string());
        self
    }

    pub fn next(mut self, words: impl ToString) -> Self {
        self.next = Some(words.to_string());
        self
    }

    pub fn side(mut self, side: &str) -> Self {
        self.side = ["top", "bottom", "left", "right"].into_iter().find(|known| *known == side.trim());
        self
    }

    pub fn aim(&self) -> Option<&str> {
        let target = self.target.trim().trim_start_matches('#');
        (!target.is_empty() && target.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))).then_some(target)
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for PopStep {
    fn from((target, title): (A, B)) -> PopStep {
        popstep(target, title)
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for PopStep {
    fn from((target, title, text): (A, B, C)) -> PopStep {
        popstep(target, title).text(text)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopSteps(pub Vec<PopStep>);

impl<S: Into<PopStep>, const N: usize> From<[S; N]> for PopSteps {
    fn from(steps: [S; N]) -> PopSteps {
        PopSteps(steps.into_iter().map(Into::into).collect())
    }
}

impl<S: Into<PopStep>> From<Vec<S>> for PopSteps {
    fn from(steps: Vec<S>) -> PopSteps {
        PopSteps(steps.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopSlots(pub Vec<(String, Vec<String>)>);

impl<A: ToString, T: Into<Strs>, const N: usize> From<[(A, T); N]> for PopSlots {
    fn from(days: [(A, T); N]) -> PopSlots {
        PopSlots(days.into_iter().map(|(day, times)| (day.to_string(), times.into().0)).collect())
    }
}

impl<A: ToString, T: Into<Strs>> From<Vec<(A, T)>> for PopSlots {
    fn from(days: Vec<(A, T)>) -> PopSlots {
        PopSlots(days.into_iter().map(|(day, times)| (day.to_string(), times.into().0)).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopNote {
    pub score: usize,
    pub text: String,
}
