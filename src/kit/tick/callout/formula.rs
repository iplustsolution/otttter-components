use std::iter::Peekable;
use std::str::Chars;

use crate::kit::tick::{part, Kid, Part};

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Letter(String),
    Plain(String),
    Up(Vec<Piece>),
    Low(Vec<Piece>),
    Over(Vec<Piece>, Vec<Piece>),
    Root(Vec<Piece>),
    Group(Vec<Piece>),
    Fence(Vec<Piece>),
}

const NAMES: [(&str, &str); 30] = [
    ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("eta", "η"), ("theta", "θ"), ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"),
    ("pi", "π"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"), ("phi", "φ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("Delta", "Δ"), ("Gamma", "Γ"),
    ("Sigma", "Σ"), ("Omega", "Ω"), ("Phi", "Φ"), ("Pi", "Π"), ("sum", "∑"), ("prod", "∏"), ("int", "∫"), ("inf", "∞"), ("deg", "°"), ("times", "×"),
];
const WORDS: [&str; 14] = ["sin", "cos", "tan", "log", "ln", "exp", "max", "min", "lim", "mod", "if", "and", "or", "det"];
const SIGNS: [(&str, &str); 10] = [(">=", "≥"), ("<=", "≤"), ("!=", "≠"), ("~=", "≈"), ("->", "→"), ("+-", "±"), ("*", "·"), ("-", "−"), (">", ">"), ("<", "<")];

type Read<'a> = Peekable<Chars<'a>>;

pub fn read(text: &str) -> Vec<Piece> {
    row(&mut text.chars().peekable(), 0, None)
}

fn takes(from: &mut Read<'_>, fits: impl Fn(char) -> bool) -> String {
    let mut out = String::new();
    while let Some(letter) = from.next_if(|letter| fits(*letter)) {
        out.push(letter);
    }
    out
}

fn row(from: &mut Read<'_>, deep: usize, end: Option<char>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    while let Some(&letter) = from.peek() {
        if end == Some(letter) {
            from.next();
            break;
        }
        if letter == '}' {
            if end.is_some() {
                break;
            }
            from.next();
            continue;
        }
        if letter == '/' {
            from.next();
            if from.next_if_eq(&'/').is_none() {
                out.push(Piece::Plain("/".into()));
                continue;
            }
            let top = last(&mut out);
            takes(from, char::is_whitespace);
            let low = cluster(from, deep);
            out.push(Piece::Over(top, low));
            continue;
        }
        out.extend(atom(from, deep));
    }
    out
}

fn last(out: &mut Vec<Piece>) -> Vec<Piece> {
    while matches!(out.last(), Some(Piece::Plain(text)) if text.trim().is_empty()) {
        out.pop();
    }
    let ends = out.iter().rev().take_while(|piece| matches!(piece, Piece::Up(_) | Piece::Low(_))).count();
    let mut from = out.len().saturating_sub(ends + 1);
    let called = from > 0 && matches!(out.get(from), Some(Piece::Fence(_))) && matches!(&out[from - 1], Piece::Letter(_)) || from > 0 && matches!(&out[from - 1], Piece::Plain(word) if WORDS.contains(&word.as_str()));
    if called {
        from -= 1;
    }
    bare(out.split_off(from))
}

fn bare(mut pieces: Vec<Piece>) -> Vec<Piece> {
    match pieces.pop() {
        Some(Piece::Group(inner) | Piece::Fence(inner)) if pieces.is_empty() => inner,
        Some(only) => {
            pieces.push(only);
            pieces
        }
        None => pieces,
    }
}

fn cluster(from: &mut Read<'_>, deep: usize) -> Vec<Piece> {
    let mut out = Vec::from_iter(atom(from, deep));
    while matches!(from.peek(), Some('^' | '_')) {
        out.extend(atom(from, deep));
    }
    bare(out)
}

fn atom(from: &mut Read<'_>, deep: usize) -> Option<Piece> {
    let letter = *from.peek()?;
    if deep > 12 {
        return Some(Piece::Plain(from.by_ref().collect()));
    }
    if letter == '{' {
        from.next();
        return Some(Piece::Group(row(from, deep + 1, Some('}'))));
    }
    if letter == '(' {
        from.next();
        return Some(Piece::Fence(row(from, deep + 1, Some(')'))));
    }
    if letter == '^' || letter == '_' {
        from.next();
        let inner = bare(Vec::from_iter(atom(from, deep + 1)));
        return Some(if letter == '^' { Piece::Up(inner) } else { Piece::Low(inner) });
    }
    if letter.is_alphabetic() {
        let word = takes(from, char::is_alphabetic);
        if word == "sqrt" && from.peek() == Some(&'{') {
            return atom(from, deep).map(|inner| Piece::Root(bare(vec![inner])));
        }
        if let Some((_, sign)) = NAMES.iter().find(|(name, _)| *name == word) {
            return Some(Piece::Plain((*sign).into()));
        }
        return Some(if WORDS.contains(&word.as_str()) { Piece::Plain(word) } else { Piece::Letter(word) });
    }
    if letter.is_ascii_digit() {
        return Some(Piece::Plain(takes(from, |letter| letter.is_ascii_digit() || letter == '.' || letter == ',')));
    }
    if letter.is_whitespace() {
        takes(from, char::is_whitespace);
        return Some(Piece::Plain(" ".into()));
    }
    from.next();
    let pair: String = [Some(letter), from.peek().copied()].into_iter().flatten().collect();
    if let Some((_, sign)) = SIGNS.iter().find(|(sign, _)| sign.len() == 2 && *sign == pair) {
        from.next();
        return Some(Piece::Plain((*sign).into()));
    }
    let single = letter.to_string();
    Some(Piece::Plain(SIGNS.iter().find(|(sign, _)| *sign == single).map_or(single.clone(), |(_, sign)| (*sign).into())))
}

pub fn draw<N>(pieces: Vec<Piece>) -> Vec<Kid<N>> {
    pieces
        .into_iter()
        .map(|piece| match piece {
            Piece::Letter(text) => part("i", "").say(text).into(),
            Piece::Plain(text) => Kid::Text(text),
            Piece::Up(inner) => part("sup", "").all(draw(inner)).into(),
            Piece::Low(inner) => part("sub", "").all(draw(inner)).into(),
            Piece::Over(top, low) => part("span", "ot-as-over").add(line(top)).add(line(low)).into(),
            Piece::Root(inner) => part("span", "ot-as-root").add(line(inner)).into(),
            Piece::Group(inner) => line(inner).into(),
            Piece::Fence(inner) => {
                let tall = inner.iter().any(|piece| matches!(piece, Piece::Over(..)));
                let inner = line(inner);
                if tall { part("span", "ot-as-tall").add(inner).into() } else { part("span", "").say("(").add(inner).say(")").into() }
            }
        })
        .collect()
}

fn line<N>(pieces: Vec<Piece>) -> Part<N> {
    part("span", "").all(draw(pieces))
}
