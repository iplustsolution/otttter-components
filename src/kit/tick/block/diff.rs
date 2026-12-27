const MOST: usize = 700;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Same,
    Out,
    In,
}

pub type Row = (Side, usize, usize);
pub type Span = (usize, usize);

pub fn pairs<T: PartialEq>(old: &[T], new: &[T]) -> Vec<Span> {
    let head = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let tail = old[head..].iter().rev().zip(new[head..].iter().rev()).take_while(|(a, b)| a == b).count();
    let (a, b) = (&old[head..old.len() - tail], &new[head..new.len() - tail]);
    let mut out: Vec<Span> = (0..head).map(|at| (at, at)).collect();
    out.extend(middle(a, b).into_iter().map(|(x, y)| (x + head, y + head)));
    out.extend((0..tail).rev().map(|at| (old.len() - 1 - at, new.len() - 1 - at)));
    out
}

fn middle<T: PartialEq>(a: &[T], b: &[T]) -> Vec<Span> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let most = (a.len() + b.len()).min(MOST);
    let mut far = vec![0usize; 2 * most + 3];
    let mut steps: Vec<Vec<usize>> = Vec::new();
    for deep in 0..=most {
        steps.push(far[most - deep..=most + deep + 2].to_vec());
        for slot in (0..=deep).map(|at| most + 1 + 2 * at - deep) {
            let down = slot == most + 1 - deep || (slot != most + 1 + deep && far[slot - 1] < far[slot + 1]);
            let mut x = if down { far[slot + 1] } else { far[slot - 1] + 1 };
            let mut y = (x + most + 1).wrapping_sub(slot);
            while x < a.len() && y < b.len() && a[x] == b[y] {
                x += 1;
                y += 1;
            }
            far[slot] = x;
            if x == a.len() && y == b.len() {
                return back(a.len(), b.len(), &steps);
            }
        }
    }
    Vec::new()
}

fn back(mut x: usize, mut y: usize, steps: &[Vec<usize>]) -> Vec<Span> {
    let mut out = Vec::new();
    for (deep, far) in steps.iter().enumerate().rev() {
        let slot = x + deep + 1 - y;
        let down = slot == 1 || (slot != 2 * deep + 1 && far[slot - 1] < far[slot + 1]);
        let start = if deep == 0 { 0 } else if down { far[slot + 1] } else { far[slot - 1] + 1 };
        while x > start && y > 0 {
            x -= 1;
            y -= 1;
            out.push((x, y));
        }
        if deep == 0 {
            break;
        }
        if down {
            y -= 1;
        } else {
            x -= 1;
        }
    }
    out.reverse();
    out
}

pub fn rows(before: &[&str], after: &[&str]) -> Vec<Row> {
    let mut out = Vec::with_capacity(before.len().max(after.len()));
    let (mut a, mut b) = (0, 0);
    for (x, y) in pairs(before, after).into_iter().chain([(before.len(), after.len())]) {
        out.extend((a..x).map(|at| (Side::Out, at, b)));
        out.extend((b..y).map(|at| (Side::In, x, at)));
        if x < before.len() && y < after.len() {
            out.push((Side::Same, x, y));
        }
        (a, b) = (x + 1, y + 1);
    }
    out
}

pub fn words(text: &str) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut last = 0u8;
    for (at, letter) in text.char_indices() {
        let kind = if letter.is_alphanumeric() || letter == '_' { 1 } else if letter.is_whitespace() { 2 } else { 3 };
        let end = at + letter.len_utf8();
        match out.last_mut() {
            Some(span) if kind == last && kind != 3 => span.1 = end,
            _ => out.push((at, end)),
        }
        last = kind;
    }
    out
}

pub fn changed(old: &str, new: &str) -> Option<(Vec<Span>, Vec<Span>)> {
    let (a, b) = (words(old), words(new));
    let texts = |all: &[Span], text: &str| all.iter().map(|(from, to)| text[*from..*to].to_string()).collect::<Vec<String>>();
    let same = pairs(&texts(&a, old), &texts(&b, new));
    let kept: usize = same.iter().map(|(at, _)| old[a[*at].0..a[*at].1].trim().len()).sum();
    if kept * 5 < old.trim().len().max(new.trim().len()) * 2 {
        return None;
    }
    let rest = |all: &[Span], text: &str, held: Vec<usize>| {
        let mut out: Vec<Span> = Vec::new();
        for (from, to) in all.iter().enumerate().filter(|(at, _)| held.binary_search(at).is_err()).map(|(_, span)| span) {
            match out.last_mut() {
                Some(last) if text[last.1..*from].trim().is_empty() => last.1 = *to,
                _ => out.push((*from, *to)),
            }
        }
        out
    };
    Some((rest(&a, old, same.iter().map(|(x, _)| *x).collect()), rest(&b, new, same.iter().map(|(_, y)| *y).collect())))
}
