use std::cmp::Ordering;

use crate::kit::tick::scenery::item::SceneItem;

const CLOSE: f64 = 0.62;
const MOST: usize = 3;
const LONGEST: usize = 64;

fn plain(address: &str) -> String {
    let after = address.trim().split_once("://").map_or(address.trim(), |(_, rest)| rest.find('/').map_or("", |at| &rest[at..]));
    let path = after.split(['?', '#']).next().unwrap_or_default();
    let mut bytes = Vec::new();
    let mut rest = path.as_bytes();
    while let Some((first, more)) = rest.split_first() {
        let code = (*first == b'%').then(|| more.get(..2)).flatten().and_then(|pair| std::str::from_utf8(pair).ok()).and_then(|pair| u8::from_str_radix(pair, 16).ok());
        bytes.push(code.unwrap_or(*first));
        rest = if code.is_some() { &more[2..] } else { more };
    }
    let text = String::from_utf8_lossy(&bytes).to_lowercase().replace(['_', ' ', '+'], "-");
    let text = text.trim_matches('/');
    [".html", ".htm", ".php", ".aspx"].iter().find_map(|end| text.strip_suffix(end)).unwrap_or(text).to_string()
}

fn steps(one: &[char], two: &[char]) -> usize {
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=two.len()).collect();
    for (row, letter) in one.iter().enumerate() {
        let mut now = vec![row + 1];
        for (at, other) in two.iter().enumerate() {
            let mut best = (last[at] + usize::from(letter != other)).min(last[at + 1] + 1).min(now[at] + 1);
            if row > 0 && at > 0 && *letter == two[at - 1] && one[row - 1] == *other {
                best = best.min(before[at - 1] + 1);
            }
            now.push(best);
        }
        before = std::mem::replace(&mut last, now);
    }
    last[two.len()]
}

pub fn alike(one: &str, two: &str) -> f64 {
    let [one, two] = [one, two].map(|text| text.chars().take(LONGEST).collect::<Vec<_>>());
    let most = one.len().max(two.len());
    if most == 0 {
        return 1.0;
    }
    1.0 - steps(&one, &two) as f64 / most as f64
}

fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

pub fn score(from: &str, page: &str) -> f64 {
    let (from, page) = (plain(from), plain(page));
    if from.is_empty() || page.is_empty() {
        return 0.0;
    }
    let ends = alike(last(&from), last(&page)) * 0.95;
    let inside = from.split('/').any(|piece| piece.len() > 2 && piece == last(&page));
    let starts = last(&from).len() > 2 && last(&page).starts_with(last(&from));
    alike(&from, &page).max(ends).max(if inside { 0.8 } else { 0.0 }).max(if starts { 0.78 } else { 0.0 })
}

pub fn target(page: &SceneItem) -> String {
    page.href.clone().or_else(|| page.text.clone().filter(|text| text.starts_with('/') || text.contains("://"))).unwrap_or_else(|| page.title.clone())
}

pub fn near(from: &str, pages: &[SceneItem]) -> Vec<(String, String)> {
    let mut all: Vec<(f64, usize, &SceneItem)> = pages.iter().enumerate().map(|(at, page)| (score(from, &target(page)), at, page)).filter(|(score, ..)| *score >= CLOSE).collect();
    all.sort_by(|one, two| two.0.partial_cmp(&one.0).unwrap_or(Ordering::Equal).then(one.1.cmp(&two.1)));
    all.into_iter().take(MOST).map(|(.., page)| (page.title.clone(), target(page))).collect()
}
