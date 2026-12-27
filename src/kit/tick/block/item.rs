use crate::Num;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeLines(pub Vec<(usize, usize)>);

impl CodeLines {
    pub fn has(&self, line: usize) -> bool {
        self.0.iter().any(|(from, to)| (*from..=*to).contains(&line))
    }
}

impl From<&str> for CodeLines {
    fn from(text: &str) -> CodeLines {
        let number = |part: &str| part.trim().trim_start_matches(['L', 'l']).parse::<usize>().ok();
        let read = |part: &str| match part.split_once('-') {
            Some((from, to)) => Some((number(from)?, number(to)?)),
            None => number(part).map(|at| (at, at)),
        };
        CodeLines(text.split([',', ';', ' ']).filter_map(read).map(|(a, b)| (a.min(b), a.max(b))).collect())
    }
}

impl From<String> for CodeLines {
    fn from(text: String) -> CodeLines {
        CodeLines::from(text.as_str())
    }
}

impl From<&String> for CodeLines {
    fn from(text: &String) -> CodeLines {
        CodeLines::from(text.as_str())
    }
}

macro_rules! spans {
    ($($ty:ty),*) => {$(
        impl From<$ty> for CodeLines {
            fn from(line: $ty) -> CodeLines {
                let line = usize::try_from(line).unwrap_or(0);
                CodeLines(vec![(line, line)])
            }
        }
        impl From<std::ops::RangeInclusive<$ty>> for CodeLines {
            fn from(lines: std::ops::RangeInclusive<$ty>) -> CodeLines {
                CodeLines(vec![(usize::try_from(*lines.start()).unwrap_or(0), usize::try_from(*lines.end()).unwrap_or(0))])
            }
        }
    )*};
}
spans!(usize, u32, u64, i32, i64);

impl<T: Into<CodeLines>, const N: usize> From<[T; N]> for CodeLines {
    fn from(all: [T; N]) -> CodeLines {
        CodeLines(all.into_iter().flat_map(|one| one.into().0).collect())
    }
}

impl<T: Into<CodeLines>> From<Vec<T>> for CodeLines {
    fn from(all: Vec<T>) -> CodeLines {
        CodeLines(all.into_iter().flat_map(|one| one.into().0).collect())
    }
}

impl<T: Into<CodeLines>> From<Option<T>> for CodeLines {
    fn from(one: Option<T>) -> CodeLines {
        one.map(Into::into).unwrap_or_default()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeNotes(pub Vec<(String, String, String)>);

pub trait Noted {
    fn noted(self) -> (String, String, String);
}

impl<A: ToString, B: ToString> Noted for (A, B) {
    fn noted(self) -> (String, String, String) {
        (self.0.to_string(), self.1.to_string(), String::new())
    }
}

impl<A: ToString, B: ToString, C: ToString> Noted for (A, B, C) {
    fn noted(self) -> (String, String, String) {
        (self.0.to_string(), self.1.to_string(), self.2.to_string())
    }
}

pub fn noted(all: Vec<(String, String, String)>) -> CodeNotes {
    CodeNotes(all)
}

impl<A: ToString, B: ToString> From<(A, B)> for CodeNotes {
    fn from(one: (A, B)) -> CodeNotes {
        CodeNotes(vec![one.noted()])
    }
}

impl<T: Noted, const N: usize> From<[T; N]> for CodeNotes {
    fn from(all: [T; N]) -> CodeNotes {
        CodeNotes(all.into_iter().map(Noted::noted).collect())
    }
}

impl<T: Noted> From<Vec<T>> for CodeNotes {
    fn from(all: Vec<T>) -> CodeNotes {
        CodeNotes(all.into_iter().map(Noted::noted).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeFile {
    pub name: String,
    pub text: String,
    pub code: String,
    pub before: Option<String>,
    pub lang: Option<String>,
    pub start: usize,
    pub tones: Vec<(&'static str, CodeLines)>,
    pub focus: CodeLines,
}

pub fn codefile(name: impl ToString, code: impl ToString) -> CodeFile {
    CodeFile { name: name.to_string(), code: tidy(&code.to_string()), start: 1, ..CodeFile::default() }
}

pub fn tidy(code: &str) -> String {
    let code = if code.contains('\r') { code.replace("\r\n", "\n").replace('\r', "\n") } else { code.to_string() };
    code.trim_end_matches('\n').to_string()
}

impl CodeFile {
    pub fn lang(mut self, lang: impl ToString) -> Self {
        self.lang = Some(lang.to_string());
        self
    }

    pub fn text(mut self, text: impl ToString) -> Self {
        self.text = text.to_string();
        self
    }

    pub fn before(mut self, code: impl ToString) -> Self {
        self.before = Some(tidy(&code.to_string()));
        self
    }

    pub fn start(mut self, line: impl Into<Num>) -> Self {
        self.start = line.into().get().max(0.0) as usize;
        self
    }

    pub fn focus(mut self, lines: impl Into<CodeLines>) -> Self {
        self.focus = lines.into();
        self
    }

    pub fn mark(self, lines: impl Into<CodeLines>) -> Self {
        self.tone("mark", lines)
    }

    pub fn added(self, lines: impl Into<CodeLines>) -> Self {
        self.tone("add", lines)
    }

    pub fn removed(self, lines: impl Into<CodeLines>) -> Self {
        self.tone("remove", lines)
    }

    pub fn error(self, lines: impl Into<CodeLines>) -> Self {
        self.tone("error", lines)
    }

    pub fn warn(self, lines: impl Into<CodeLines>) -> Self {
        self.tone("warn", lines)
    }

    pub fn info(self, lines: impl Into<CodeLines>) -> Self {
        self.tone("info", lines)
    }

    fn tone(mut self, name: &'static str, lines: impl Into<CodeLines>) -> Self {
        self.tones.push((name, lines.into()));
        self
    }

    pub fn tone_at(&self, line: usize) -> Option<&'static str> {
        self.tones.iter().find(|(_, lines)| lines.has(line)).map(|(name, _)| *name)
    }

    pub fn known(&self) -> Option<&'static crate::kit::ink::Lang> {
        match &self.lang {
            Some(lang) => crate::kit::ink::find(lang),
            None => crate::kit::ink::guess(&self.name).or_else(|| crate::kit::ink::find(&self.name)),
        }
    }

    pub fn read(&self) -> &'static str {
        self.known().map_or("", |lang| lang.name)
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for CodeFile {
    fn from((name, code): (A, B)) -> CodeFile {
        codefile(name, code)
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for CodeFile {
    fn from((name, text, code): (A, B, C)) -> CodeFile {
        codefile(name, code).text(text)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeFiles(pub Vec<CodeFile>);

impl<T: Into<CodeFile>> From<Vec<T>> for CodeFiles {
    fn from(all: Vec<T>) -> CodeFiles {
        CodeFiles(all.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<CodeFile>, const N: usize> From<[T; N]> for CodeFiles {
    fn from(all: [T; N]) -> CodeFiles {
        CodeFiles(all.into_iter().map(Into::into).collect())
    }
}
