use crate::{Color, Maybe, Num, Rows, Strs, Visual};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Done,
    Now,
    Next,
    Failed,
    Skipped,
}

impl Phase {
    pub fn named(text: &str) -> Option<Phase> {
        Some(match text.trim().to_lowercase().replace(['-', '_'], " ").as_str() {
            "done" | "complete" | "completed" | "finished" | "shipped" | "delivered" | "success" | "passed" | "merged" => Phase::Done,
            "now" | "current" | "active" | "running" | "doing" | "live" | "building" | "in progress" => Phase::Now,
            "next" | "todo" | "to do" | "planned" | "waiting" | "upcoming" | "pending" | "queued" | "soon" => Phase::Next,
            "failed" | "error" | "blocked" | "rejected" | "late" => Phase::Failed,
            "skipped" | "cancelled" | "canceled" | "paused" | "dropped" => Phase::Skipped,
            _ => return None,
        })
    }

    pub fn key(self) -> &'static str {
        match self {
            Phase::Done => "done",
            Phase::Now => "now",
            Phase::Next => "next",
            Phase::Failed => "failed",
            Phase::Skipped => "skipped",
        }
    }

    pub fn says(self) -> &'static str {
        match self {
            Phase::Done => "Done",
            Phase::Now => "In progress",
            Phase::Next => "To come",
            Phase::Failed => "Failed",
            Phase::Skipped => "Skipped",
        }
    }

    pub fn reached(self) -> bool {
        self != Phase::Next
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Remark {
    pub who: String,
    pub text: String,
    pub time: Option<String>,
    pub src: Option<String>,
}

impl<A: Into<String>, B: Into<String>> From<(A, B)> for Remark {
    fn from((who, text): (A, B)) -> Remark {
        Remark { who: who.into(), text: text.into(), time: None, src: None }
    }
}

impl<A: Into<String>, B: Into<String>, C: Maybe> From<(A, B, C)> for Remark {
    fn from((who, text, time): (A, B, C)) -> Remark {
        Remark { who: who.into(), text: text.into(), time: time.maybe(), src: None }
    }
}

impl<A: Into<String>, B: Into<String>, C: Maybe, D: Maybe> From<(A, B, C, D)> for Remark {
    fn from((who, text, time, src): (A, B, C, D)) -> Remark {
        Remark { who: who.into(), text: text.into(), time: time.maybe(), src: src.maybe() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Attachment {
    pub name: String,
    pub note: Option<String>,
    pub href: Option<String>,
}

impl From<&str> for Attachment {
    fn from(name: &str) -> Attachment {
        Attachment { name: name.into(), note: None, href: None }
    }
}

impl From<String> for Attachment {
    fn from(name: String) -> Attachment {
        Attachment { name, note: None, href: None }
    }
}

impl<A: Into<String>, B: Maybe> From<(A, B)> for Attachment {
    fn from((name, note): (A, B)) -> Attachment {
        Attachment { name: name.into(), note: note.maybe(), href: None }
    }
}

impl<A: Into<String>, B: Maybe, C: Maybe> From<(A, B, C)> for Attachment {
    fn from((name, note, href): (A, B, C)) -> Attachment {
        Attachment { name: name.into(), note: note.maybe(), href: href.maybe() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Milestone {
    pub title: String,
    pub key: Option<String>,
    pub time: Option<String>,
    pub text: Option<String>,
    pub on: Option<String>,
    pub until: Option<String>,
    pub icon: Option<Visual>,
    pub by: Option<String>,
    pub avatar: Option<String>,
    pub color: Option<Color>,
    pub phase: Option<Phase>,
    pub badge: Option<String>,
    pub tags: Vec<String>,
    pub images: Vec<String>,
    pub alt: Option<String>,
    pub href: Option<String>,
    pub link: Option<String>,
    pub place: Option<String>,
    pub code: Option<String>,
    pub diff: Vec<String>,
    pub amount: Option<String>,
    pub duration: Option<String>,
    pub group: Option<String>,
    pub kind: Option<String>,
    pub details: Option<String>,
    pub more: Option<String>,
    pub gap: Option<String>,
    pub progress: Option<f64>,
    pub comments: Vec<Remark>,
    pub files: Vec<Attachment>,
    pub steps: Vec<Milestone>,
    pub notes: Vec<(&'static str, Vec<String>)>,
    pub version: Option<String>,
    pub branch: Option<String>,
    pub merge: Option<String>,
    pub fork: Option<String>,
    pub mine: bool,
}

pub fn milestone(title: impl Into<String>) -> Milestone {
    Milestone { title: title.into(), ..Milestone::default() }
}

macro_rules! texts {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, text: impl Maybe) -> Self {
            self.$name = text.maybe();
            self
        }
    )*};
}

macro_rules! lists {
    ($($name:ident)*) => {$(
        pub fn $name(mut self, all: impl Into<Strs>) -> Self {
            self.$name = all.into().0;
            self
        }
    )*};
}

macro_rules! phases {
    ($($name:ident $phase:ident)*) => {$(
        pub fn $name(mut self) -> Self {
            self.phase = Some(Phase::$phase);
            self
        }
    )*};
}

macro_rules! notes {
    ($($name:ident $word:literal)*) => {$(
        pub fn $name(mut self, all: impl Into<Strs>) -> Self {
            self.notes.push(($word, all.into().0));
            self
        }
    )*};
}

impl Milestone {
    texts!(key time text on until by avatar badge alt href link place code amount duration group kind details more gap version branch merge fork);
    lists!(tags images diff);
    phases!(done Done now Now next Next failed Failed skipped Skipped);
    notes!(added "Added" changed "Changed" fixed "Fixed" removed "Removed" security "Security" deprecated "Deprecated");

    pub fn icon(mut self, icon: impl Into<Visual>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn status(mut self, status: impl Maybe) -> Self {
        self.phase = status.maybe().and_then(|status| Phase::named(&status));
        self
    }

    pub fn image(mut self, image: impl Maybe) -> Self {
        self.images.extend(image.maybe());
        self
    }

    pub fn progress(mut self, progress: impl Into<Num>) -> Self {
        self.progress = Some(progress.into().get()).filter(|progress| progress.is_finite()).map(|progress| progress.clamp(0.0, 100.0));
        self
    }

    pub fn comment(mut self, comment: impl Into<Remark>) -> Self {
        self.comments.push(comment.into());
        self
    }

    pub fn file(mut self, file: impl Into<Attachment>) -> Self {
        self.files.push(file.into());
        self
    }

    pub fn step(mut self, step: impl Into<Milestone>) -> Self {
        self.steps.push(step.into());
        self
    }

    pub fn steps<P: Into<Milestone>>(mut self, steps: impl IntoIterator<Item = P>) -> Self {
        self.steps.extend(steps.into_iter().map(Into::into));
        self
    }

    pub fn mine(mut self) -> Self {
        self.mine = true;
        self
    }

    pub fn with<N>(self, own: N) -> Filled<N> {
        Filled { item: self, kids: vec![own] }
    }

    pub fn plain(&self) -> bool {
        let shown = Milestone { title: self.title.clone(), time: self.time.clone(), text: self.text.clone(), color: self.color, ..Milestone::default() };
        *self == shown
    }

    pub fn from_cells(cells: Vec<String>) -> Milestone {
        let mut cells = cells.into_iter().map(|cell| Some(cell).filter(|cell| !cell.trim().is_empty()));
        let mut cell = || cells.next().flatten();
        Milestone { title: cell().unwrap_or_default(), time: cell(), text: cell(), color: cell().map(Color::from), ..Milestone::default() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Filled<N> {
    pub item: Milestone,
    pub kids: Vec<N>,
}

impl<N> Filled<N> {
    pub fn with(mut self, own: N) -> Self {
        self.kids.push(own);
        self
    }
}

impl<N> From<Milestone> for Filled<N> {
    fn from(item: Milestone) -> Filled<N> {
        Filled { item, kids: Vec::new() }
    }
}

macro_rules! readable {
    ($([$($g:tt)*] $ty:ty, $from:pat => $make:expr;)*) => {$(
        impl<$($g)*> From<$ty> for Milestone {
            fn from($from: $ty) -> Milestone {
                $make
            }
        }
        impl<N, $($g)*> From<$ty> for Filled<N> {
            fn from(all: $ty) -> Filled<N> {
                Filled::from(Milestone::from(all))
            }
        }
    )*};
}

readable! {
    [] &str, title => milestone(title);
    [] String, title => milestone(title);
    [] Strs, cells => Milestone::from_cells(cells.0);
    [S: ToString] Vec<S>, cells => Milestone::from_cells(Strs::from(cells).0);
    [S: ToString] &Vec<S>, cells => Milestone::from_cells(Strs::from(cells).0);
    [S: ToString] &[S], cells => Milestone::from_cells(Strs::from(cells).0);
    [S: ToString, const M: usize] [S; M], cells => Milestone::from_cells(Strs::from(cells).0);
    [S: ToString, const M: usize] &[S; M], cells => Milestone::from_cells(Strs::from(cells).0);
    [A: Into<String>, B: Maybe] (A, B), (title, time) => milestone(title).time(time);
    [A: Into<String>, B: Maybe, C: Maybe] (A, B, C), (title, time, text) => milestone(title).time(time).text(text);
    [A: Into<String>, B: Maybe, C: Maybe, D: Into<Color>] (A, B, C, D), (title, time, text, color) => milestone(title).time(time).text(text).color(color);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lines<N>(pub Vec<Filled<N>>);

impl<N> Default for Lines<N> {
    fn default() -> Self {
        Lines(Vec::new())
    }
}

impl<N, P: Into<Filled<N>>> From<Vec<P>> for Lines<N> {
    fn from(all: Vec<P>) -> Lines<N> {
        Lines(all.into_iter().map(Into::into).collect())
    }
}

impl<N, P: Into<Filled<N>>, const M: usize> From<[P; M]> for Lines<N> {
    fn from(all: [P; M]) -> Lines<N> {
        Lines(all.into_iter().map(Into::into).collect())
    }
}

impl<N, P: Into<Filled<N>> + Clone> From<&[P]> for Lines<N> {
    fn from(all: &[P]) -> Lines<N> {
        Lines(all.iter().cloned().map(Into::into).collect())
    }
}

impl<N, P: Into<Filled<N>> + Clone> From<&Vec<P>> for Lines<N> {
    fn from(all: &Vec<P>) -> Lines<N> {
        Lines::from(all.as_slice())
    }
}

impl<N> From<Rows> for Lines<N> {
    fn from(rows: Rows) -> Lines<N> {
        Lines::from(rows.0)
    }
}
