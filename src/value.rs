use std::fmt;

use otttter_icon::Icon;

#[derive(Clone, Debug, PartialEq)]
pub enum Visual {
    Svg(String),
    Text(String),
}

impl Visual {
    pub fn is_svg(&self) -> bool {
        matches!(self, Visual::Svg(_))
    }
}

impl From<Icon> for Visual {
    fn from(icon: Icon) -> Visual {
        Visual::Svg(icon.to_string())
    }
}

impl From<&Icon> for Visual {
    fn from(icon: &Icon) -> Visual {
        Visual::Svg(icon.to_string())
    }
}

impl From<&str> for Visual {
    fn from(text: &str) -> Visual {
        Visual::from(text.to_string())
    }
}

impl From<String> for Visual {
    fn from(text: String) -> Visual {
        if text.trim_start().starts_with("<svg") {
            Visual::Svg(text)
        } else {
            Visual::Text(text)
        }
    }
}

impl From<char> for Visual {
    fn from(c: char) -> Visual {
        Visual::Text(c.to_string())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Strs(pub Vec<String>);

impl Strs {
    pub fn iter(&self) -> std::slice::Iter<'_, String> {
        self.0.iter()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn get(&self, at: usize) -> Option<&str> {
        self.0.get(at).map(String::as_str)
    }
}

impl<S: ToString, const N: usize> From<[S; N]> for Strs {
    fn from(items: [S; N]) -> Strs {
        Strs(items.iter().map(ToString::to_string).collect())
    }
}

impl<S: ToString, const N: usize> From<&[S; N]> for Strs {
    fn from(items: &[S; N]) -> Strs {
        Strs(items.iter().map(ToString::to_string).collect())
    }
}

impl<S: ToString> From<Vec<S>> for Strs {
    fn from(items: Vec<S>) -> Strs {
        Strs(items.iter().map(ToString::to_string).collect())
    }
}

impl<S: ToString> From<&[S]> for Strs {
    fn from(items: &[S]) -> Strs {
        Strs(items.iter().map(ToString::to_string).collect())
    }
}

impl<S: ToString> From<&Vec<S>> for Strs {
    fn from(items: &Vec<S>) -> Strs {
        Strs(items.iter().map(ToString::to_string).collect())
    }
}

impl From<&str> for Strs {
    fn from(item: &str) -> Strs {
        Strs(vec![item.to_string()])
    }
}

impl From<String> for Strs {
    fn from(item: String) -> Strs {
        Strs(vec![item])
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rows(pub Vec<Vec<String>>);

impl Rows {
    pub fn iter(&self) -> std::slice::Iter<'_, Vec<String>> {
        self.0.iter()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<R: Into<Strs>, const N: usize> From<[R; N]> for Rows {
    fn from(rows: [R; N]) -> Rows {
        Rows(rows.into_iter().map(|row| row.into().0).collect())
    }
}

impl<R: Into<Strs>> From<Vec<R>> for Rows {
    fn from(rows: Vec<R>) -> Rows {
        Rows(rows.into_iter().map(|row| row.into().0).collect())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Num(pub f64);

impl Num {
    pub fn get(self) -> f64 {
        self.0
    }
}

macro_rules! numbers {
    ($($ty:ty),*) => {$(
        impl From<$ty> for Num {
            fn from(value: $ty) -> Num {
                Num(value as f64)
            }
        }
    )*};
}
numbers!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);

impl<T: Into<Num>> From<Option<T>> for Num {
    fn from(value: Option<T>) -> Num {
        value.map_or(Num(f64::NAN), Into::into)
    }
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", number(self.0))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nums(pub Vec<f64>);

impl Nums {
    pub fn iter(&self) -> std::slice::Iter<'_, f64> {
        self.0.iter()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<T: Into<Num>, const N: usize> From<[T; N]> for Nums {
    fn from(values: [T; N]) -> Nums {
        Nums(values.into_iter().map(|value| value.into().0).collect())
    }
}

impl<T: Into<Num>> From<Vec<T>> for Nums {
    fn from(values: Vec<T>) -> Nums {
        Nums(values.into_iter().map(|value| value.into().0).collect())
    }
}

impl<T: Into<Num> + Copy> From<&[T]> for Nums {
    fn from(values: &[T]) -> Nums {
        Nums(values.iter().map(|value| (*value).into().0).collect())
    }
}

impl<T: Into<Num> + Copy> From<&Vec<T>> for Nums {
    fn from(values: &Vec<T>) -> Nums {
        Nums(values.iter().map(|value| (*value).into().0).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sets(pub Vec<Vec<f64>>);

impl Sets {
    pub fn iter(&self) -> std::slice::Iter<'_, Vec<f64>> {
        self.0.iter()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<R: Into<Nums>, const N: usize> From<[R; N]> for Sets {
    fn from(rows: [R; N]) -> Sets {
        Sets(rows.into_iter().map(|row| row.into().0).collect())
    }
}

impl<R: Into<Nums>> From<Vec<R>> for Sets {
    fn from(rows: Vec<R>) -> Sets {
        Sets(rows.into_iter().map(|row| row.into().0).collect())
    }
}

impl<R: Into<Nums> + Clone> From<&Vec<R>> for Sets {
    fn from(rows: &Vec<R>) -> Sets {
        Sets(rows.iter().cloned().map(|row| row.into().0).collect())
    }
}

pub fn number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub fn grouped(value: f64) -> String {
    let whole = value.round() as i64;
    let digits = whole.unsigned_abs().to_string();
    let mut out = String::new();
    for (at, c) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if whole < 0 {
        format!("-{out}")
    } else {
        out
    }
}

pub trait Maybe {
    fn maybe(self) -> Option<String>;
}

impl Maybe for &str {
    fn maybe(self) -> Option<String> {
        (!self.is_empty()).then(|| self.to_string())
    }
}

impl Maybe for String {
    fn maybe(self) -> Option<String> {
        (!self.is_empty()).then_some(self)
    }
}

impl Maybe for &String {
    fn maybe(self) -> Option<String> {
        self.as_str().maybe()
    }
}

impl<T: Maybe> Maybe for Option<T> {
    fn maybe(self) -> Option<String> {
        self.and_then(Maybe::maybe)
    }
}
