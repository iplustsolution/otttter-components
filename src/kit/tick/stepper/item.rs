use crate::{Color, Maybe, Num, Strs, Visual};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepState {
    #[default]
    Next,
    Done,
    Now,
    Wrong,
    Careful,
    Skipped,
    Busy,
}

impl StepState {
    pub fn named(name: &str) -> Option<StepState> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "next" | "upcoming" | "waiting" | "pending" | "todo" => StepState::Next,
            "done" | "complete" | "completed" | "finished" | "success" | "passed" => StepState::Done,
            "now" | "current" | "active" => StepState::Now,
            "error" | "failed" | "wrong" | "danger" => StepState::Wrong,
            "warning" | "warn" | "careful" => StepState::Careful,
            "skipped" | "skip" => StepState::Skipped,
            "loading" | "busy" | "running" => StepState::Busy,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            StepState::Next => "next",
            StepState::Done => "done",
            StepState::Now => "now",
            StepState::Wrong => "error",
            StepState::Careful => "warning",
            StepState::Skipped => "skipped",
            StepState::Busy => "loading",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepItem {
    pub title: String,
    pub text: Option<String>,
    pub time: Option<String>,
    pub badge: Option<String>,
    pub icon: Option<Visual>,
    pub color: Option<Color>,
    pub href: Option<String>,
    pub state: Option<StepState>,
    pub why: Option<String>,
    pub next: Option<String>,
    pub progress: Option<f64>,
    pub minutes: Option<f64>,
    pub steps: Vec<StepItem>,
    pub steps_at: Option<usize>,
    pub ready: Option<bool>,
    pub optional: bool,
    pub disabled: bool,
}

pub fn stepitem(title: impl Into<String>) -> StepItem {
    StepItem { title: title.into(), ..StepItem::default() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepFull<N> {
    pub item: StepItem,
    pub body: Vec<N>,
}

fn finite(number: Num) -> Option<f64> {
    Some(number.get()).filter(|number| number.is_finite())
}

fn troubled(item: &mut StepItem, why: Option<String>, state: StepState) {
    if why.is_some() {
        item.why = why;
        item.state = Some(state);
    }
}

macro_rules! setters {
    ($($name:ident($($arg:ident: $ty:ty)?) |$item:ident| $body:expr;)*) => {
        impl StepItem {
            $(pub fn $name(mut self $(, $arg: $ty)?) -> Self {
                let $item = &mut self;
                $body;
                self
            })*

            pub fn body<N>(self, body: N) -> StepFull<N> {
                StepFull { item: self, body: vec![body] }
            }
        }

        impl<N> StepFull<N> {
            $(pub fn $name(mut self $(, $arg: $ty)?) -> Self {
                self.item = self.item.$name($($arg)?);
                self
            })*

            pub fn body(mut self, body: N) -> Self {
                self.body.push(body);
                self
            }
        }
    };
}

setters! {
    text(text: impl Maybe) |item| item.text = text.maybe();
    time(time: impl Maybe) |item| item.time = time.maybe();
    badge(badge: impl Maybe) |item| item.badge = badge.maybe();
    href(href: impl Maybe) |item| item.href = href.maybe();
    next(next: impl Maybe) |item| item.next = next.maybe();
    icon(icon: impl Into<Visual>) |item| item.icon = Some(icon.into());
    color(color: impl Into<Color>) |item| item.color = Some(color.into());
    state(state: impl Maybe) |item| item.state = state.maybe().and_then(|state| StepState::named(&state));
    done() |item| item.state = Some(StepState::Done);
    now() |item| item.state = Some(StepState::Now);
    skipped() |item| item.state = Some(StepState::Skipped);
    loading() |item| item.state = Some(StepState::Busy);
    error(why: impl Maybe) |item| troubled(item, why.maybe(), StepState::Wrong);
    warning(why: impl Maybe) |item| troubled(item, why.maybe(), StepState::Careful);
    progress(progress: impl Into<Num>) |item| item.progress = finite(progress.into()).map(|progress| progress.clamp(0.0, 100.0));
    minutes(minutes: impl Into<Num>) |item| item.minutes = finite(minutes.into()).filter(|minutes| *minutes > 0.0);
    steps(steps: impl Into<StepItems<()>>) |item| item.steps = steps.into().0.into_iter().map(|step| step.item).collect();
    steps_at(at: usize) |item| item.steps_at = Some(at);
    ready(ready: bool) |item| item.ready = Some(ready);
    optional() |item| item.optional = true;
    disabled(disabled: bool) |item| item.disabled = disabled;
}

impl StepItem {
    fn from_cells(cells: Vec<String>) -> StepItem {
        let mut cells = cells.into_iter();
        stepitem(cells.next().unwrap_or_default()).text(cells.next()).time(cells.next())
    }
}

impl<N> From<StepItem> for StepFull<N> {
    fn from(item: StepItem) -> StepFull<N> {
        StepFull { item, body: Vec::new() }
    }
}

macro_rules! readable {
    ($([$($g:tt)*] $ty:ty, $from:pat => $make:expr;)*) => {$(
        impl<$($g)*> From<$ty> for StepItem {
            fn from($from: $ty) -> StepItem {
                $make
            }
        }
        impl<N, $($g)*> From<$ty> for StepFull<N> {
            fn from(all: $ty) -> StepFull<N> {
                StepFull::from(StepItem::from(all))
            }
        }
    )*};
}

readable! {
    [] &str, title => stepitem(title);
    [] String, title => stepitem(title);
    [] &String, title => stepitem(title.as_str());
    [] &&str, title => stepitem(*title);
    [] i32, title => stepitem(title.to_string());
    [] usize, title => stepitem(title.to_string());
    [] Strs, cells => StepItem::from_cells(cells.0);
    [S: ToString] Vec<S>, cells => StepItem::from_cells(Strs::from(cells).0);
    [S: ToString, const M: usize] [S; M], cells => StepItem::from_cells(Strs::from(cells).0);
    [A: Into<String>, B: Maybe] (A, B), (title, text) => stepitem(title).text(text);
    [A: Into<String>, B: Maybe, C: Maybe] (A, B, C), (title, text, time) => stepitem(title).text(text).time(time);
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepItems<N>(pub Vec<StepFull<N>>);

impl<N> Default for StepItems<N> {
    fn default() -> Self {
        StepItems(Vec::new())
    }
}

impl<N, P: Into<StepFull<N>>> From<Vec<P>> for StepItems<N> {
    fn from(all: Vec<P>) -> StepItems<N> {
        StepItems(all.into_iter().map(Into::into).collect())
    }
}

impl<N, P: Into<StepFull<N>>, const M: usize> From<[P; M]> for StepItems<N> {
    fn from(all: [P; M]) -> StepItems<N> {
        StepItems(all.into_iter().map(Into::into).collect())
    }
}

impl<N, P: Into<StepFull<N>> + Clone> From<&[P]> for StepItems<N> {
    fn from(all: &[P]) -> StepItems<N> {
        StepItems(all.iter().cloned().map(Into::into).collect())
    }
}

impl<N, P: Into<StepFull<N>> + Clone> From<&Vec<P>> for StepItems<N> {
    fn from(all: &Vec<P>) -> StepItems<N> {
        StepItems::from(all.as_slice())
    }
}

impl<N, P: Into<StepFull<N>> + Clone, const M: usize> From<&[P; M]> for StepItems<N> {
    fn from(all: &[P; M]) -> StepItems<N> {
        StepItems::from(all.as_slice())
    }
}

impl<N> From<Strs> for StepItems<N> {
    fn from(all: Strs) -> StepItems<N> {
        StepItems::from(all.0)
    }
}

impl<N> From<&str> for StepItems<N> {
    fn from(one: &str) -> StepItems<N> {
        StepItems::from([one])
    }
}

impl<N> From<String> for StepItems<N> {
    fn from(one: String) -> StepItems<N> {
        StepItems::from([one])
    }
}
