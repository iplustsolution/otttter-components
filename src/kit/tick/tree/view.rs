use std::collections::HashMap;

use super::plan::dawn;
use super::sign;
use super::twig::{Kind, Leaf, TreeData};
use super::{Extra, Tree};
use crate::kit::area::safe;
use crate::kit::form::found;
use crate::kit::many_css::{hex, hue};
use crate::kit::picker::Date;
use crate::kit::tick::{part, tree_css, Kid, Part};
use crate::kit::when::tongue;
use crate::kit::{hash, initials, short_hash};
use crate::{icons, Color, Variant, Visual};

const STATES: [(char, &str, &str); 8] = [
    ('C', "clash", "In conflict"),
    ('D', "gone", "Deleted"),
    ('M', "edit", "Changed"),
    ('A', "new", "Added"),
    ('U', "new", "New"),
    ('?', "new", "New"),
    ('R', "move", "Renamed"),
    ('I', "skip", "Ignored"),
];
const BRANCHES: [&str; 6] = ["sky", "violet", "emerald", "amber", "rose", "cyan"];

fn state(mark: char) -> (&'static str, &'static str) {
    STATES.iter().find(|(known, ..)| *known == mark).map_or(("edit", "Changed"), |(_, name, say)| (name, say))
}

pub fn bytes(size: f64) -> String {
    let names = ["B", "KB", "MB", "GB", "TB"];
    let mut size = size;
    let mut at = 0;
    while size >= 999.5 && at + 1 < names.len() {
        size /= 1000.0;
        at += 1;
    }
    if at == 0 || size >= 99.5 {
        format!("{size:.0} {}", names[at])
    } else {
        format!("{} {}", format!("{size:.1}").trim_end_matches(".0"), names[at])
    }
}

pub(super) fn icon<N>(visual: impl Into<Visual>) -> Part<N> {
    part("span", "ot-tv-i").set("aria-hidden", "true").add(Kid::from(visual.into()))
}

pub(super) fn drawn<N>(name: &str, folder: bool, tint: Option<&str>) -> Part<N> {
    let made = part("span", "ot-tv-ic").set("aria-hidden", "true");
    if folder {
        return made.add(Kid::Draw(sign::folder(name, tint.map(hex))));
    }
    let (svg, letters) = sign::file(name);
    made.add(Kid::Draw(svg)).all(letters.map(|letters| part("span", "ot-tv-tile").set("data-n", letters.len().to_string()).say(letters)))
}

pub(super) fn text<N>(class: &str, words: impl Into<String>) -> Part<N> {
    part("span", class).say(words)
}

pub fn hits<N>(name: &str, words: &[String]) -> Vec<Kid<N>> {
    let mut out = Vec::new();
    let mut rest = name;
    while let Some((from, to)) = words.iter().filter_map(|word| found(rest, word)).min_by_key(|(from, to)| (*from, usize::MAX - *to)) {
        if from > 0 {
            out.push(Kid::Text(rest[..from].into()));
        }
        out.push(part("mark", "ot-tv-hit").say(&rest[from..to]).into());
        rest = &rest[to..];
    }
    if !rest.is_empty() || out.is_empty() {
        out.push(Kid::Text(rest.into()));
    }
    out
}

pub fn face<N>(name: &str, image: Option<&str>) -> Part<N> {
    let round = part("span", "ot-tv-face").set("data-hue", hue(Color::from_text(name))).set("aria-hidden", "true").say(initials(name));
    match image.and_then(safe) {
        Some(src) => round.add(part("img", "").set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async").set("draggable", "false")),
        None => round,
    }
}

pub struct Eye<'a> {
    pub p: &'a Tree<()>,
    pub data: &'a TreeData,
    pub words: Vec<String>,
    lay: &'static str,
    site: &'a str,
    weight: Vec<Option<f64>>,
    stain: Vec<Option<char>>,
    lines: Vec<Option<(u32, u32)>>,
}

impl<'a> Eye<'a> {
    pub fn new(p: &'a Tree<()>, data: &'a TreeData, words: Vec<String>, site: &'a str) -> Eye<'a> {
        let leaves = data.leaves();
        let mut stain: Vec<Option<char>> = leaves.iter().map(|leaf| leaf.twig.git).collect();
        let mut lines: Vec<Option<(u32, u32)>> = leaves.iter().map(|leaf| leaf.twig.lines).collect();
        for at in (0..leaves.len()).rev() {
            let Some(up) = data.up(at) else { continue };
            if let Some(mark) = stain[at].filter(|mark| *mark != 'I') {
                let rank = |mark: Option<char>| mark.map_or(9, |mark| ['C', 'M', 'D', 'R', 'A', 'U', '?'].iter().position(|one| *one == mark).unwrap_or(1));
                if leaves[up].twig.git.is_none() && rank(Some(mark)) < rank(stain[up]) {
                    stain[up] = Some(mark);
                }
            }
            if let (Some((plus, minus)), None) = (lines[at], leaves[up].twig.lines) {
                let sum = lines[up].unwrap_or_default();
                lines[up] = Some((sum.0 + plus, sum.1 + minus));
            }
        }
        let weight = if p.has("sizes") { data.weight() } else { leaves.iter().map(|leaf| leaf.twig.size).collect() };
        Eye { p, data, words, lay: p.lay(), site, weight, stain, lines }
    }

    fn leaf(&self, at: usize) -> &'a Leaf {
        &self.data.leaves()[at]
    }

    pub fn tint(&self, leaf: &Leaf) -> Option<&'static str> {
        leaf.twig.color.or_else(|| self.p.look.color.filter(|color| *color != Color::Default)).map(hue)
    }

    pub fn sign<N>(&self, at: usize) -> Option<Part<N>> {
        let leaf = self.leaf(at);
        let twig = &leaf.twig;
        if let Some(own) = &twig.icon {
            return Some(part("span", "ot-tv-ic").set("aria-hidden", "true").put("data-hue", twig.color.map(|color| hue(color).into())).add(Kid::from(own.clone())));
        }
        if twig.person {
            return Some(face(&twig.name, twig.image.as_deref()));
        }
        if self.p.has("bare") || !["files", "lines", "diff", "cards"].contains(&self.lay) || twig.has("heading") {
            return None;
        }
        Some(drawn(&twig.name, leaf.folder, self.tint(leaf)))
    }

    pub fn twist<N>(&self) -> Part<N> {
        let how = self.p.arrow.as_deref().unwrap_or("chevron");
        let made = part("span", "ot-tv-tw").set("aria-hidden", "true").set("data-arrow", how);
        match how {
            "plus" => made.add(Kid::Draw(sign::drawing("<path d=\"M4 8h8\"/><path class=\"ot-tv-up\" d=\"M8 4v8\"/>"))),
            "triangle" => made.add(Kid::Draw("<svg viewBox=\"0 0 16 16\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M6 4.6c0-.5.6-.8 1-.5l4 3.400c.3.300.3.700 0 1l-4 3.400c-.4.300-1 0-1-.5z\"/></svg>".into())),
            "dot" => made.add(Kid::Draw("<svg viewBox=\"0 0 16 16\" fill=\"currentColor\" aria-hidden=\"true\"><circle cx=\"8\" cy=\"8\" r=\"2.400\"/></svg>".into())),
            "none" => made,
            _ => made.add(Kid::Draw(sign::drawing("<path d=\"M6.300 4.300L10 8l-3.700 3.700\"/>"))),
        }
    }

    pub fn name<N>(&self, at: usize) -> Vec<Part<N>> {
        let twig = &self.leaf(at).twig;
        if let Some((kind, value)) = &twig.value {
            let mut out = Vec::new();
            if !twig.name.is_empty() {
                out.push(part("span", "ot-tv-key").all(hits(&twig.name, &self.words)));
                out.push(text("ot-tv-dim", ":"));
            }
            out.push(match kind {
                Kind::Object => text("ot-tv-count", format!("{{{value}}}")),
                Kind::Array => text("ot-tv-count", format!("[{value}]")),
                Kind::Text => part("span", "ot-tv-v ot-tv-nm").set("data-kind", "text").say(format!("\u{201c}{value}\u{201d}")),
                Kind::Number => part("span", "ot-tv-v").set("data-kind", "number").say(value.clone()),
                Kind::Yes => part("span", "ot-tv-v").set("data-kind", "yes").say(value.clone()),
                Kind::Null => part("span", "ot-tv-v").set("data-kind", "null").say("null"),
            });
            return out;
        }
        let mut out = vec![part("span", "ot-tv-nm").put("title", twig.tip.clone()).all(hits(&twig.name, &self.words))];
        if let Some(other) = &twig.partner {
            out.push(text("ot-tv-dim", "&"));
            out.push(face(other, None));
            out.push(text("ot-tv-nm", other.clone()));
        }
        out
    }

    pub fn tail<N>(&self, at: usize) -> Vec<Part<N>> {
        let leaf = self.leaf(at);
        let twig = &leaf.twig;
        let mut out: Vec<Part<N>> = Vec::new();
        if twig.has("fresh") {
            out.push(part("span", "ot-tv-new").say("New"));
        }
        out.extend(twig.tags.iter().map(|tag| part("span", "ot-tv-tag").set("data-hue", BRANCHES[hash(tag) as usize % BRANCHES.len()]).say(tag.clone())));
        out.extend(twig.note.iter().map(|note| text("ot-tv-note", note.clone())));
        if let Some((plus, minus)) = self.lines[at].filter(|(plus, minus)| plus + minus > 0) {
            let share = (f64::from(plus) / f64::from(plus + minus) * 5.0).round() as usize;
            let share = if plus > 0 && minus > 0 { share.clamp(1, 4) } else { share };
            let bars: String = (0..5).map(|bar| format!("<rect x=\"{}\" width=\"5\" height=\"6\" rx=\"1.2\" class=\"{}\"/>", bar * 7, if bar < share { "ot-tv-plus" } else { "ot-tv-minus" })).collect();
            out.push(
                part("span", "ot-tv-lines")
                    .add(part("span", "ot-tv-plus").say(format!("+{plus}")))
                    .add(part("span", "ot-tv-minus").say(format!("\u{2212}{minus}")))
                    .add(part("span", "ot-tv-bars").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 33 6\" aria-hidden=\"true\">{bars}</svg>")))),
            );
        }
        let count = twig.count.clone().or_else(|| (leaf.folder && self.p.has("counts")).then(|| self.data.kids(Some(at)).len().to_string()));
        out.extend(count.map(|count| text("ot-tv-count", count)));
        out.extend(twig.badge.iter().map(|badge| part("span", "ot-tv-badge").put("data-hue", twig.color.map(|color| hue(color).into())).say(badge.clone())));
        out.extend(self.weight[at].map(|size| text("ot-tv-size", bytes(size))));
        out.extend(twig.date.iter().map(|date| {
            let short = Date::parse(date).map_or_else(|| date.clone(), |date| tongue(None).write(date, "d mmm"));
            text("ot-tv-date", short)
        }));
        if twig.has("locked") {
            out.push(icon(icons::lock()));
            out.push(text("sr-only", "Locked"));
        }
        if let Some(mark) = self.stain[at] {
            let (name, say) = state(mark);
            let own = twig.git.is_some();
            let shown = if own { text("ot-tv-git", mark.to_string()) } else { part("span", "ot-tv-git ot-tv-dot") };
            out.push(shown.set("data-git", name).set("aria-hidden", "true"));
            out.push(text("sr-only", if own { say.to_string() } else { "Changes inside".into() }));
        }
        out
    }

    pub fn dress<N>(&self, row: Part<N>, at: usize) -> Part<N> {
        let twig = &self.leaf(at).twig;
        let git = twig.git.map(|mark| state(mark).0.to_string());
        row.when(self.leaf(at).folder, "data-folder", "")
            .when(twig.has("muted"), "data-muted", "")
            .when(twig.has("strong") || twig.has("heading"), "data-strong", "")
            .when(twig.has("heading"), "data-heading", "")
            .when(twig.has("marked"), "data-marked", "")
            .when(twig.has("disabled"), "data-off", "")
            .put("data-git", git)
    }

    fn current(&self, at: usize) -> bool {
        let leaf = self.leaf(at);
        leaf.twig.has("now") || self.p.current.as_deref().is_some_and(|now| now == &*leaf.id || leaf.twig.href.as_deref() == Some(now))
    }

    fn holds_current(&self, at: usize) -> bool {
        (at + 1..self.data.end(at)).any(|inner| self.current(inner))
    }

    fn row<N>(&self, at: usize, tag: &'static str, lead: Option<Part<N>>) -> Part<N> {
        let leaf = self.leaf(at);
        let number = ["steps", "outline"].contains(&self.lay).then(|| {
            let mark = part("span", "ot-tv-num").set("aria-hidden", "true");
            if self.lay == "steps" && leaf.twig.has("done") { mark.set("data-done", "").add(Kid::Draw(sign::drawing("<path d=\"M4 8.600l2.700 2.700L12 5.600\"/>"))) } else { mark }
        });
        let tail = self.tail(at);
        let row = part(tag, crate::tw("ot-tv-row", self.p.item_class.as_deref()));
        let row = if tag == "a" { row.put("href", leaf.twig.href.as_deref().and_then(safe)) } else { row };
        self.dress(row, at)
            .when(self.current(at), "data-now", "")
            .when(self.current(at) && tag == "a", "aria-current", "page")
            .all(lead)
            .all(number)
            .all(self.sign(at))
            .all(self.name(at))
            .all(leaf.twig.has("done").then(|| text("sr-only", "Done")))
            .all((!tail.is_empty()).then(|| part("span", "ot-tv-end").all(tail)))
            .all(leaf.twig.text.iter().map(|more| text("ot-tv-more", more.clone())))
    }

    fn trunk(&self, at: usize) -> String {
        let last = |at: usize| self.data.end(at) == self.data.up(at).map_or(self.data.len(), |up| self.data.end(up));
        let above = self.data.above(at);
        let mut out: String = above.iter().skip(1).map(|up| if last(*up) { "\u{a0}\u{a0}\u{a0}\u{a0}" } else { "\u{2502}\u{a0}\u{a0}\u{a0}" }).collect();
        if !above.is_empty() {
            out.push_str(if last(at) { "\u{2514}\u{2500}\u{2500}\u{a0}" } else { "\u{251c}\u{2500}\u{2500}\u{a0}" });
        }
        out
    }

    fn grown<N>(&self, under: Option<usize>, open: &dyn Fn(usize) -> bool, puts: &mut HashMap<String, N>) -> Vec<Part<N>> {
        let accordion = self.p.has("accordion").then(|| format!("tv-{}", short_hash(&format!("{}{under:?}", self.site))));
        self.data
            .kids(under)
            .into_iter()
            .map(|at| {
                let leaf = self.leaf(at);
                let put = puts.remove(&*leaf.id).map(|node| part("span", "ot-tv-put").add(Kid::Own(node)));
                let trunk = (self.lay == "lines").then(|| text("ot-tv-trunk", self.trunk(at)).set("aria-hidden", "true"));
                let item = part("li", "ot-tv-li").when(put.is_some(), "data-put", "").when(self.lay == "steps" && leaf.twig.has("done"), "data-done", "");
                let link = leaf.twig.href.as_deref().and_then(safe).is_some();
                let kids = self.grown(Some(at), open, puts);
                if kids.is_empty() {
                    let blank = part("span", "ot-tv-tw").set("aria-hidden", "true");
                    return item.add(self.row(at, if link { "a" } else { "div" }, trunk.or(Some(blank)))).all(put);
                }
                let list = part("ul", "ot-tv-kids").all(kids);
                let details = part("details", "ot-tv-fold").when(open(at), "open", "").put("name", accordion.clone());
                if link {
                    let summary = part("summary", "ot-tv-side").set("aria-label", format!("Pages in {}", leaf.twig.name)).add(self.twist());
                    return item.set("data-split", "").add(self.row(at, "a", trunk)).add(details.add(summary).add(list)).all(put);
                }
                let twist = if self.lay == "lines" { trunk } else { Some(self.twist()) };
                item.add(details.add(self.row(at, "summary", twist)).add(list)).all(put)
            })
            .collect()
    }

    fn boxed<N>(&self, under: Option<usize>, open: &dyn Fn(usize) -> bool, puts: &mut HashMap<String, N>) -> Vec<Part<N>> {
        let roots = self.data.kids(under);
        let rooted = roots.len() == 1 && under.is_none();
        let first_level = if self.data.kids(None).len() == 1 { 1 } else { 0 };
        roots
            .into_iter()
            .enumerate()
            .map(|(turn, at)| {
                let leaf = self.leaf(at);
                let link = leaf.twig.href.as_deref().and_then(safe).is_some();
                let put = puts.remove(&*leaf.id).map(|node| part("span", "ot-tv-put").add(Kid::Own(node)));
                let made = self.row(at, if link { "a" } else { "div" }, None).when(rooted, "data-root", "").all(put.filter(|_| !link));
                let kids = self.boxed(Some(at), open, puts);
                let branch = (leaf.deep == first_level).then(|| leaf.twig.color.map_or(BRANCHES[turn % BRANCHES.len()], hue));
                let item = part("li", "ot-tv-li").put("data-hue", branch.filter(|_| self.lay == "mind" || leaf.twig.color.is_some()).map(String::from));
                if kids.is_empty() {
                    return item.add(made);
                }
                let count = self.data.end(at) - at - 1;
                let toggle = part("input", "ot-tv-less").set("type", "checkbox").when(open(at), "checked", "").set("aria-label", format!("Show what is under {}", leaf.twig.name)).set("data-count", count.to_string());
                let heart = self.lay == "mind" && rooted;
                let mut right = kids;
                let left = right.split_off(if heart && !self.p.has("vertical") { right.len().div_ceil(2) } else { right.len() });
                item.when(heart, "data-heart", "")
                    .add(made)
                    .add(toggle)
                    .all((!left.is_empty()).then(|| part("ul", "ot-tv-kids").set("data-left", "").all(left)))
                    .add(part("ul", "ot-tv-kids").all(right))
            })
            .collect()
    }
}

pub fn head<N>(p: &Tree<()>, tools: Vec<Part<N>>, own: Option<N>) -> Option<Part<N>> {
    if p.title.is_none() && tools.is_empty() && own.is_none() {
        return None;
    }
    let end = (!tools.is_empty() || own.is_some()).then(|| part("span", "ot-tv-tools").all(own.map(Kid::Own)).all(tools));
    Some(part("div", "ot-tv-head").add(text("ot-tv-title", p.title.clone().unwrap_or_default())).all(end))
}

pub fn bones<N>() -> Part<N> {
    let rows = [(0, 44), (1, 62), (1, 38), (2, 54), (2, 70), (1, 48), (0, 58), (0, 34)];
    let bars: String = rows
        .iter()
        .enumerate()
        .map(|(at, (deep, wide))| format!("<g opacity=\"{:.2}\"><rect x=\"{}\" y=\"{}\" width=\"14\" height=\"14\" rx=\"4\"/><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"8\" rx=\"4\"/></g>", 1.0 - at as f64 * 0.09, deep * 18 + 4, at * 28 + 7, deep * 18 + 26, at * 28 + 10, wide * 2))
        .collect();
    part("div", "ot-tv-bones").set("role", "status").add(text("sr-only", "Loading")).add(part("span", "").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 260 228\" fill=\"currentColor\" aria-hidden=\"true\">{bars}</svg>"))))
}

pub fn trouble<N>(why: &str) -> Part<N> {
    part("p", "ot-tv-bad").set("role", "alert").add(icon(icons::circle_exclamation_point())).add(text("", why))
}

pub fn root<N>(p: &Tree<()>, base: &str) -> Part<N> {
    let look = &p.look;
    let round = look.radius.map(|radius| radius.name().to_string());
    let mut root = part("div", look.finish(&crate::kit::cx(&["ot-tv", tree_css::VARS, base])))
        .put("id", look.id.clone())
        .set("data-lay", p.lay())
        .set("data-size", look.size.name())
        .set("data-hue", look.color.map_or("ink", hue))
        .put("data-skin", p.skin().map(Into::into))
        .put("data-paint", p.paint().map(Into::into))
        .put("data-round", round)
        .when((!base.is_empty() && !matches!(look.variant, Some(Variant::Ghost))) || p.paint().is_some() || p.skin().is_some() || p.title.is_some(), "data-framed", "")
        .set("data-guides", if p.has("plain") { "none" } else { p.guides.as_deref().unwrap_or("line") });
    for (word, name) in [("compact", "data-compact"), ("quiet", "data-quiet"), ("striped", "data-striped"), ("vertical", "data-vertical"), ("sticky", "data-sticky")] {
        root = root.when(p.has(word), name, "");
    }
    root.main = true;
    root
}

pub fn light<N>(p: &Tree<()>, extra: Extra<N>, site: &str) -> Part<N> {
    let made = root(p, "");
    let head = head(p, Vec::new(), extra.tools);
    let footer = extra.footer.map(|node| part("div", "ot-tv-foot").add(Kid::Own(node)));
    if p.wait() {
        return tree_css::dress(made.set("aria-busy", "true").all(head).add(bones()).all(footer));
    }
    let given = p.error.clone().map_or_else(|| p.given(), Err);
    let data = match given {
        Ok(data) => p.marked(data),
        Err(why) => return tree_css::dress(made.all(head).add(trouble(&why)).all(footer)),
    };
    let site = format!("{site}{}{}{}", p.label.as_deref().unwrap_or_default(), p.title.as_deref().unwrap_or_default(), data.len());
    let eye = Eye::new(p, &data, Vec::new(), &site);
    let start = dawn(&data, p.has("closed"), p.depth.map(|depth| depth.get().max(0.0) as usize));
    let large = data.len() > 500 && !p.has("closed") && p.depth.is_none();
    let open = |at: usize| large || start.contains(&data.leaves()[at].id) || (p.current.is_some() && eye.holds_current(at));
    let mut puts: HashMap<String, N> = extra.puts.into_iter().collect();
    let boxes = ["org", "mind", "family"].contains(&p.lay());
    let rows = if boxes { eye.boxed(None, &open, &mut puts) } else { eye.grown(None, &open, &mut puts) };
    let none = p.empty.clone().filter(|_| rows.is_empty() && extra.kids.is_empty()).map(|text| part("p", "ot-tv-none").say(text));
    let name = p.label.clone().or_else(|| p.title.clone());
    let list = none.is_none().then(|| part("ul", "ot-tv-list").all(rows).all(extra.kids.into_iter().map(Kid::Own)));
    let list = list.map(|list| match (p.lay(), boxes) {
        ("menu", _) => part("nav", "").set("aria-label", name.clone().unwrap_or_else(|| "Pages".into())).add(list),
        (_, true) => part("div", "ot-tv-pan").set("role", "group").set("tabindex", "0").set("aria-label", name.clone().unwrap_or_else(|| "Chart".into())).add(list),
        _ => list.put("aria-label", name.clone()),
    });
    tree_css::dress(made.all(head).all(none).all(list).all(footer))
}
