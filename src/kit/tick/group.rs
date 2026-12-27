use std::collections::HashSet;
use std::rc::Rc;

use super::{button, message, part, plural, question_box, sign, undo_button, whole, Act, Deeds, Engine, Face, Kid, Mind, Part, Press, Slots};
use crate::kit::choose::{matching, paint, One};
use crate::kit::entry::Tell;
use crate::kit::form::{Selectbox, Visuals};
use crate::kit::many::{pieces, Listed};
use crate::kit::many_css::hue;
use crate::kit::picks::Picks;
use crate::kit::search::{closest, parts};
use crate::kit::shop::shop_money;
use crate::kit::tick::css::Wants;
use crate::kit::tick::solo::{ends, Solo};
use crate::{icons, Color, Num, Nums, Strs, Visual};

props! {
    CheckGroup [
        "horizontal", "cards", "tiles", "chips", "rows", "swatches", "tree", "end", "hide_box", "hide_label", "full", "disabled", "required", "optional", "readonly", "lock", "loading",
        "all", "invert", "clear", "counter", "progress", "undo", "find", "heads", "fold", "folded", "other", "strike", "sink", "paint", "haptic", "sound",
        "burst", "ripple", "halo", "fill",
        "glow", "neon", "aurora", "holo", "clay", "raised", "cyber", "crystal", "terminal", "sketch",
    ] {
        label: String,
        options: Strs,
        hints: Strs,
        value: Strs,
        hint: String,
        error: String,
        empty: String,
        page_size: Num,
        name: String,
        label_class: String,
        item_class: String,
        list_class: String,
        box_class: String,
        kind: String,
        loading: bool,
        values: Strs,
        icons: Visuals,
        groups: Strs,
        items: Picks,
        images: Strs,
        badges: Strs,
        details: Strs,
        dots: Strs,
        tones: Strs,
        also: Strs,
        off: Strs,
        off_why: Strs,
        only: Strs,
        fixed: Strs,
        alone: Strs,
        min: Num,
        max: Num,
        columns: Num,
        tall: String,
        show: Num,
        all: String,
        across: Strs,
        presets: Picks,
        prices: Nums,
        unit: String,
        total: String,
        other: String,
        find_text: String,
        keys: Strs,
        remember: String,
        good: String,
        warn: String,
        missing: String,
        lock: String,
        failed: String,
        mark: String,
        motion: String,
        icon: Visual,
        change: Listed,
        made: Tell,
        retry: Tell,
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        CheckGroup { look: $from.look, kids: Vec::new(), $($field: $from.$field,)* }
    };
}

pub struct Kit {
    p: CheckGroup<()>,
    id: String,
    uid: String,
    ones: Vec<Rc<One>>,
    leaves: Vec<String>,
    solo: Option<Solo>,
}

type Match = (Rc<One>, Vec<usize>);

struct Stage<'a> {
    kit: &'a Kit,
    mind: &'a Mind,
    now: &'a [String],
    picks: HashSet<&'a str>,
    face: Face<'a>,
    bad: bool,
    need: Option<String>,
}

fn named(list: Option<&Strs>, one: &One) -> bool {
    list.is_some_and(|list| list.iter().any(|name| *name == one.value || *name == one.text))
}

fn at(list: &Option<Strs>, place: usize) -> Option<&str> {
    list.as_ref().and_then(|list| list.get(place)).filter(|text| !text.is_empty())
}

fn block_key(name: &str) -> String {
    format!("g:{name}")
}

fn branch_key(path: &[String]) -> String {
    format!("b:{}", path.join("/"))
}

impl Kit {
    pub fn new<N>(mut p: CheckGroup<N>, uid: &str) -> (Kit, Slots<N>) {
        p.look.color = p.look.color.or(Some(Color::Primary));
        Kit::build(p, uid, None)
    }

    pub fn solo<N>(p: CheckGroup<N>, uid: &str, solo: Solo) -> (Kit, Slots<N>) {
        Kit::build(p, uid, Some(solo))
    }

    fn build<N>(mut p: CheckGroup<N>, uid: &str, solo: Option<Solo>) -> (Kit, Slots<N>) {
        let slots = Slots { kids: std::mem::take(&mut p.kids), reveal: None, panels: Vec::new() };
        let mut p: CheckGroup<()> = bare!(p: label options hints value hint error empty page_size name label_class item_class list_class box_class kind loading values icons groups items images badges details dots tones also off off_why only fixed alone min max columns tall show all across presets prices unit total other find_text keys remember good warn missing lock failed mark motion icon change made retry);
        let mut list = Selectbox::<()> {
            options: p.options.clone(),
            hints: p.hints.clone(),
            values: p.values.clone(),
            icons: p.icons.take(),
            groups: p.groups.clone(),
            items: p.items.take(),
            images: p.images.clone(),
            badges: p.badges.clone(),
            details: p.details.clone(),
            dots: p.dots.clone(),
            also: p.also.clone(),
            off: p.off.clone(),
            off_why: p.off_why.clone(),
            only: p.only.clone(),
            kind: p.kind.clone(),
            ..Selectbox::default()
        };
        if p.look.has("tree") {
            list.look.words.push("tree");
        }
        let ones = list.all();
        let leaves = match &p.across {
            Some(across) => ones.iter().flat_map(|row| across.iter().map(move |column| format!("{}/{column}", row.value))).collect(),
            None => ones.iter().map(|one| one.value.clone()).collect(),
        };
        (Kit { id: p.look.id_with(if solo.is_some() { "radios" } else { "checkgroup" }, uid), uid: uid.into(), p, ones, leaves, solo }, slots)
    }

    fn spot(&self, value: &str) -> Option<usize> {
        self.leaves.iter().position(|leaf| leaf == value)
    }

    fn pick(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<String>>, now: &[String], one: &str, sure: bool) {
        let same = now.iter().any(|have| have == one);
        let done = self.solo.as_ref().is_some_and(|solo| solo.done(!now.is_empty()));
        if same && !self.has("clear") || done || !self.moves(one) {
            return;
        }
        if !sure && !same && self.solo.as_ref().is_some_and(|solo| solo.asks(self.known(one))) {
            mind.asks = true;
            mind.said = one.into();
            mind.haunt(one);
            now.iter().for_each(|have| mind.haunt(have));
            deeds.later.push((20, Act::Settle));
            deeds.focus = Some(format!("{}-yes", self.id));
            return;
        }
        mind.asks = false;
        mind.way = self.spot(one) > now.first().and_then(|have| self.spot(have));
        mind.beat = !mind.beat;
        let picks = if same { Vec::new() } else { vec![one.to_string()] };
        self.commit(mind, deeds, now, picks, None, one);
    }

    pub fn start<N>(p: &mut CheckGroup<N>) -> Vec<String> {
        p.value.take().map(|value| value.0).unwrap_or_default()
    }

    fn has(&self, word: &str) -> bool {
        self.p.look.has(word)
    }

    fn off(&self) -> bool {
        self.has("disabled")
    }

    fn busy(&self) -> bool {
        self.p.loading.unwrap_or_else(|| self.has("loading"))
    }

    fn frozen(&self) -> bool {
        self.off() || self.has("readonly") || self.has("lock") || self.p.lock.is_some()
    }

    fn table(&self) -> bool {
        self.p.across.is_some()
    }

    fn finds(&self) -> bool {
        (self.has("find") || self.p.find_text.is_some()) && !self.table()
    }

    fn grows(&self) -> bool {
        self.has("other") || self.p.other.is_some()
    }

    fn folds(&self) -> bool {
        self.has("fold") || self.has("folded")
    }

    fn nested(&self) -> bool {
        self.has("tree") || self.ones.iter().any(|one| one.group.is_some())
    }

    fn layout(&self) -> &'static str {
        let usual = if self.p.kind.as_deref() == Some("color") { "swatches" } else { "list" };
        ["cards", "tiles", "chips", "rows", "swatches", "horizontal", "segments", "scale", "track", "bar"].into_iter().find(|word| self.has(word)).unwrap_or(usual)
    }

    fn known(&self, value: &str) -> Option<&Rc<One>> {
        let row = if self.table() { value.rsplit_once('/').map_or(value, |(row, _)| row) } else { value };
        self.ones.iter().find(|one| one.value == row)
    }

    fn fixed(&self, value: &str) -> bool {
        self.p.fixed.as_ref().is_some_and(|fixed| fixed.iter().any(|name| name == value)) || self.known(value).is_some_and(|one| named(self.p.fixed.as_ref(), one))
    }

    fn dead(&self, value: &str) -> bool {
        self.p.off.as_ref().is_some_and(|off| off.iter().any(|name| name == value)) || self.known(value).is_some_and(|one| one.off)
    }

    fn moves(&self, value: &str) -> bool {
        !self.fixed(value) && !self.dead(value)
    }

    fn lone(&self, value: &str) -> bool {
        self.known(value).is_some_and(|one| named(self.p.alone.as_ref(), one))
    }

    fn own(&self, mind: &Mind, value: &[String]) -> Vec<String> {
        if !self.grows() {
            return Vec::new();
        }
        let mut own = mind.made.clone();
        for one in value.iter().filter(|one| !self.leaves.contains(one)) {
            if !own.contains(one) {
                own.push(one.clone());
            }
        }
        own
    }

    fn order(&self, mind: &Mind, value: &[String]) -> Vec<String> {
        self.leaves.iter().cloned().chain(self.own(mind, value)).collect()
    }

    fn settled(&self, mind: &Mind, value: &[String]) -> Vec<String> {
        self.order(mind, value).into_iter().filter(|one| value.contains(one) || self.fixed(one)).collect()
    }

    fn turn(&self, picks: &mut Vec<String>, targets: &[String], on: bool) -> Option<String> {
        if self.solo.is_some() {
            *picks = targets.last().filter(|_| on).cloned().into_iter().collect();
            return None;
        }
        let (least, most) = (whole(self.p.min).unwrap_or(0), whole(self.p.max));
        for target in targets.iter().filter(|target| self.moves(target)) {
            if picks.contains(target) == on {
                continue;
            }
            if !on {
                if least > 0 && picks.len() == least {
                    return Some(format!("Keep at least {}", plural(least, "choice", "choices")));
                }
                picks.retain(|one| one != target);
                continue;
            }
            if self.lone(target) {
                picks.retain(|one| self.fixed(one));
            } else {
                picks.retain(|one| !self.lone(one));
            }
            if most.is_some_and(|most| picks.len() >= most) {
                return most.map(|most| format!("You can choose up to {most}"));
            }
            picks.push(target.clone());
        }
        None
    }

    fn commit(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<String>>, old: &[String], picks: Vec<String>, why: Option<String>, key: &str) {
        let next: Vec<String> = self.order(mind, &picks).into_iter().filter(|one| picks.contains(one)).collect();
        if next != old {
            mind.note = None;
            let stamp = mind.renew();
            deeds.tone = Some(if next.len() > old.len() { 740.0 } else { 520.0 });
            if self.has("undo") {
                mind.undo = Some((String::new(), old.to_vec()));
                deeds.later.push((6000, Act::Hush(stamp)));
            }
            if let Some(tell) = self.p.change.clone() {
                let told = next.clone();
                deeds.call(move || tell(told));
            }
        }
        deeds.value = Some(next);
        if why.is_some() {
            mind.refuse(key, why);
            deeds.tone = Some(220.0);
        }
    }

    fn many(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<String>>, old: &[String], targets: &[String], key: &str, press: &Press) {
        let mut picks = old.to_vec();
        let calm: Vec<String> = targets.iter().filter(|one| !self.lone(one)).cloned().collect();
        let why = self.turn(&mut picks, &calm, press.checked);
        let full = self.state(&picks, targets).0;
        self.commit(mind, deeds, old, picks, why, key);
        self.square(mind, deeds, key, full, press);
    }

    fn square(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<String>>, key: &str, on: bool, press: &Press) {
        if on != press.checked {
            mind.haunt(key);
            deeds.later.push((if mind.shaken == key { 170 } else { 20 }, Act::Settle));
        }
    }

    fn state(&self, picks: &[String], targets: &[String]) -> (bool, bool) {
        let have: HashSet<&str> = picks.iter().map(String::as_str).collect();
        let open: Vec<&String> = targets.iter().filter(|one| !self.lone(one) && (!self.dead(one) || have.contains(one.as_str()))).collect();
        let on = open.iter().filter(|one| have.contains(one.as_str())).count();
        (on > 0 && on == open.len(), on > 0 && on < open.len())
    }

    fn found(&self, mind: &Mind) -> Vec<Match> {
        matching(&self.ones, if self.finds() { &mind.typed } else { "" })
    }

    fn shown(&self) -> Option<usize> {
        whole(self.p.show.or(self.p.page_size)).filter(|most| *most > 0 && !self.nested() && !self.table())
    }

    fn list(&self, mind: &Mind, now: &[String]) -> (Vec<Match>, usize) {
        let mut found = self.found(mind);
        if mind.typed.trim().is_empty() || !self.finds() {
            let own = self.own(mind, now);
            found.extend(own.into_iter().map(|text| (Rc::new(One { value: text.clone(), text, ..One::default() }), Vec::new())));
        }
        let (done, mut open): (Vec<_>, Vec<_>) = found.into_iter().partition(|(one, _)| self.has("sink") && now.contains(&one.value));
        let left = self.shown().map_or(0, |most| open.len().saturating_sub(most));
        if !mind.more {
            open.truncate(open.len() - left);
        }
        open.extend(done);
        (open, left)
    }

    fn seen(&self, mind: &Mind, now: &[String]) -> Vec<String> {
        if self.table() {
            return self.leaves.clone();
        }
        self.list(mind, now).0.iter().map(|(one, _)| one.value.clone()).collect()
    }

    fn inside(&self, seen: &[String], keep: impl Fn(&One) -> bool) -> Vec<String> {
        seen.iter().filter(|value| self.known(value).is_some_and(|one| keep(one))).cloned().collect()
    }

    fn column(&self, place: usize) -> Vec<String> {
        let wide = self.p.across.as_ref().map_or(1, Strs::len).max(1);
        self.leaves.iter().skip(place).step_by(wide).cloned().collect()
    }

    fn folds_named(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for one in &self.ones {
            if self.has("tree") {
                out.extend((1..one.path.len()).map(|deep| branch_key(&one.path[..deep])));
            } else if let Some(group) = &one.group {
                out.push(block_key(group));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    fn shut(&self, mind: &Mind, key: &str) -> bool {
        mind.typed.trim().is_empty() && mind.shut.as_ref().map_or_else(|| self.has("folded"), |shut| shut.iter().any(|name| name == key))
    }

    fn input_id(&self, value: &str) -> String {
        match self.leaves.iter().position(|leaf| leaf == value) {
            Some(place) => format!("{}-{place}", self.id),
            None => format!("{}-own-{}", self.id, crate::kit::short_hash(value)),
        }
    }

    fn step(&self, mind: &Mind, now: &[String], from: &str, key: &str) -> Option<String> {
        let seen: Vec<String> = self.seen(mind, now);
        let here = seen.iter().position(|one| one == from)? as isize;
        let wide = self.p.across.as_ref().map_or(1, Strs::len) as isize;
        let by = match key {
            "ArrowRight" => 1,
            "ArrowLeft" => -1,
            "ArrowDown" => wide,
            "ArrowUp" => -wide,
            _ => return None,
        };
        let mut next = here + by;
        while (0..seen.len() as isize).contains(&next) {
            let value = &seen[next as usize];
            if self.moves(value) {
                return Some(self.input_id(value));
            }
            next += by;
        }
        None
    }

    fn line(&self, seen: &[String], from: &str, to: &str) -> Vec<String> {
        let place = |value: &str| seen.iter().position(|one| one == value);
        let wide = self.p.across.as_ref().map_or(1, Strs::len).max(1);
        let single = self.p.columns.is_none() && self.p.groups.is_none() && !self.has("sink") && !self.has("tree") && matches!(self.layout(), "list" | "rows");
        if let (true, Some(a), Some(b)) = (self.table() || single, place(from), place(to)) {
            let step = if a / wide == b / wide { 1 } else { wide };
            if a % wide == b % wide || step == 1 {
                let between = seen[a.min(b)..=a.max(b)].iter().step_by(step);
                return between.filter(|one| *one == from || *one == to || !self.lone(one)).cloned().collect();
            }
        }
        vec![from.to_string(), to.to_string()]
    }

    fn preset(&self, place: usize) -> Vec<String> {
        let Some(preset) = self.p.presets.as_ref().and_then(|all| all.0.get(place)) else {
            return Vec::new();
        };
        let wanted = pieces(preset.hint.as_deref().unwrap_or(&preset.value));
        if wanted.iter().any(|name| name == "*") {
            return self.leaves.iter().filter(|one| self.moves(one) && !self.lone(one)).cloned().collect();
        }
        self.leaves.iter().filter(|value| wanted.iter().any(|name| name == *value || !self.table() && self.known(value).is_some_and(|one| one.text == *name))).cloned().collect()
    }

    fn price(&self, value: &str) -> Option<f64> {
        let place = self.leaves.iter().position(|leaf| leaf == value)?;
        self.p.prices.as_ref()?.iter().nth(place).copied()
    }

    fn money(&self, value: f64) -> String {
        let unit = self.p.unit.as_deref().unwrap_or("$");
        shop_money(value, unit.trim_start(), None, unit.starts_with(' '))
    }

    fn said(&self, mind: &Mind, now: &[String]) -> Option<(&'static str, String)> {
        let p = &self.p;
        let least = whole(p.min).unwrap_or(0);
        let missing = || {
            if !mind.touched {
                return None;
            }
            if self.has("required") && now.is_empty() {
                let usual = if self.solo.is_some() { "Choose one" } else { "Choose at least one" };
                return Some(p.missing.clone().unwrap_or_else(|| usual.into()));
            }
            (now.len() < least && (self.has("required") || !now.is_empty())).then(|| p.missing.clone().unwrap_or_else(|| format!("Choose at least {least}")))
        };
        p.error
            .clone()
            .or_else(missing)
            .map(|text| ("bad", text))
            .or_else(|| mind.note.clone().map(|text| ("note", text)))
            .or_else(|| {
                let text = |right: &str| self.ones.iter().find(|one| one.value == right).map_or_else(|| right.to_string(), |one| one.text.clone());
                self.solo.as_ref()?.told(now.first().and_then(|one| self.known(one)), p.good.as_ref(), text)
            })
            .or_else(|| p.good.clone().filter(|_| !now.is_empty()).map(|text| ("good", text)))
            .or_else(|| p.warn.clone().map(|text| ("warn", text)))
            .or_else(|| p.lock.clone().map(|text| ("lock", text)))
            .or_else(|| p.hint.clone().map(|text| ("hint", text)))
    }

    fn make(&self, mind: &mut Mind, deeds: &mut Deeds<Vec<String>>, now: &[String]) {
        let mut picks = now.to_vec();
        let mut why = None;
        let mut last = String::new();
        for text in pieces(&mind.writing) {
            let same = self.ones.iter().filter(|_| !self.table()).find(|one| one.text.eq_ignore_ascii_case(&text)).map(|one| one.value.clone());
            let same = same.or_else(|| self.own(mind, now).into_iter().find(|one| one.eq_ignore_ascii_case(&text)));
            let value = same.unwrap_or_else(|| {
                mind.made.push(text.clone());
                if let Some(tell) = self.p.made.clone() {
                    let told = text.clone();
                    deeds.call(move || tell(told));
                }
                text
            });
            let todo = self.has("strike") || self.has("sink");
            why = why.or(self.turn(&mut picks, std::slice::from_ref(&value), !todo));
            last = value;
        }
        if !last.is_empty() {
            mind.writing.clear();
            mind.more = true;
            self.commit(mind, deeds, now, picks, why, &last);
        }
        deeds.focus = Some(format!("{}-write", self.id));
    }
}

impl<'a> Stage<'a> {
    fn on(&self, value: &str) -> bool {
        self.picks.contains(value)
    }

    fn shake<N>(&self, part: Part<N>, key: &str) -> Part<N> {
        part.when(self.mind.shakes > 0 && self.mind.shaken == key, "data-shake", if self.mind.shakes % 2 == 0 { "even" } else { "odd" })
    }

    fn row_as(&self) -> &'static str {
        match self.kit.layout() {
            "cards" => "card",
            "tiles" => "tile",
            "chips" => "chip",
            "rows" => "row",
            "swatches" => "swatch",
            "segments" => "segment",
            "scale" => "step",
            "track" => "stop",
            "bar" => "bit",
            _ => "plain",
        }
    }

    fn head<N>(&self, key: &str, targets: &[String], act: Act, words: Part<N>, bare: bool) -> Part<N> {
        let kit = self.kit;
        let (full, some) = kit.state(self.now, targets);
        let shown = full != self.mind.ghost(key);
        let off = kit.off() || !targets.iter().any(|one| kit.moves(one));
        let input = self
            .face
            .input::<N>(&format!("{}-{}", kit.id, crate::kit::short_hash(key)), shown, some && !shown)
            .when(off, "disabled", "")
            .set("form", "")
            .on("click", act);
        let row_as = if bare || kit.layout() != "rows" { "plain" } else { "row" };
        self.shake(part("label", "ot-ck-item").set("data-as", row_as).when(off, "data-off", "true"), key).add(self.face.boxed(input)).add(words)
    }

    fn mark_text<N>(&self, text: &str, spots: &[usize]) -> Part<N> {
        let said = part("span", "ot-ck-said");
        if spots.is_empty() {
            return said.say(text);
        }
        said.all(parts(text, spots).into_iter().map(|(lit, text)| if lit { Kid::Part(part("mark", "ot-ck-lit").say(text)) } else { Kid::Text(text) }))
    }

    fn item<N>(&self, one: &One, text: &str, spots: &[usize]) -> Part<N> {
        let (kit, p) = (self.kit, &self.kit.p);
        let value = &one.value;
        let place = kit.leaves.iter().position(|leaf| leaf == value);
        let fixed = kit.fixed(value);
        let off = kit.off() || kit.dead(value);
        let row_as = self.row_as();
        let bar = kit.solo.as_ref().and_then(|solo| solo.bar.as_ref());
        let chosen = self.now.first().and_then(|now| kit.spot(now));
        let share = kit.solo.as_ref().and_then(|solo| solo.share(place?, chosen));
        let mut row = self.cell_row(value, row_as);
        if let Some(solo) = &kit.solo {
            let best = solo.best(one);
            row = row
                .when(best.is_some(), "data-best", "true")
                .put("data-verdict", solo.verdict(one, self.on(value), !self.now.is_empty()).map(Into::into))
                .put("data-vote", place.filter(|_| share.is_some()).map(|place| place.to_string()))
                .when(row_as == "stop" && place < chosen, "data-past", "true")
                .all(best.map(|best| part("span", "ot-rd-best").say(best)));
        }
        let swatch = row_as == "swatch";
        let dot = one.dot.as_deref().or(swatch.then_some(one.value.as_str())).and_then(paint);
        row = match (&one.image, one.icon.clone().filter(|_| !swatch).or(dot)) {
            (Some(image), _) => row.add(part("img", "ot-ck-face").set("src", image.clone()).set("alt", "").set("loading", "lazy")),
            (None, Some(icon)) => row.add(sign("ot-ck-face", icon)),
            _ => row,
        };
        let mut name = part("span", "ot-ck-name").add(self.mark_text(text, spots));
        if let Some(badge) = &one.badge {
            name = name.add(part("span", "ot-ck-badge").say(badge.clone()));
        }
        let why = one.why.clone().filter(|_| off);
        let title = match bar {
            Some(_) => Some(why.clone().unwrap_or_else(|| one.text.clone())),
            None => swatch.then(|| one.text.clone()),
        };
        let hint = why.filter(|_| bar.is_none()).or_else(|| one.hint.clone());
        let words = part("span", if swatch { "sr-only" } else { "ot-ck-words" }).add(name).all(hint.map(|hint| part("span", "ot-ck-hint").say(hint)));
        row = row.add(words);
        let detail = share.map(|share| format!("{share}%")).or_else(|| one.detail.clone()).or_else(|| kit.price(value).map(|price| kit.money(price)));
        row = row.all(detail.map(|detail| part("span", "ot-ck-detail").say(detail)));
        if fixed && !swatch {
            row = row.add(sign("ot-ck-lock", icons::lock()));
        }
        if let Some(bar) = bar {
            let on = self.on(value);
            row = row.when(on, "data-on", "true").all(bar.timer(on && !kit.frozen()));
        }
        row.put("data-hue", place.and_then(|place| at(&p.tones, place)).and_then(Color::parse).map(|color| hue(color).into())).put("title", title).key(value.clone())
    }

    fn cell_row<N>(&self, value: &str, row_as: &'static str) -> Part<N> {
        let (kit, p) = (self.kit, &self.kit.p);
        let fixed = kit.fixed(value);
        let over = kit.solo.as_ref().is_some_and(|solo| solo.done(!self.now.is_empty())) && !self.on(value);
        let off = kit.off() || kit.dead(value) || over;
        let shown = self.on(value) != self.mind.ghost(value);
        let input = Part {
            main: true,
            ..self
                .face
                .input(&kit.input_id(value), shown, false)
                .set("name", p.name.clone().unwrap_or_else(|| kit.id.clone()))
                .set("value", value)
                .when(off || fixed, "disabled", "")
                .when(self.need.as_deref() == Some(value), "required", "")
                .when(kit.frozen() && !kit.off(), "aria-readonly", "true")
                .when(self.bad, "aria-invalid", "true")
                .put("aria-describedby", self.bad.then(|| format!("{}-hint", kit.id)))
                .on("click", Act::Tick(value.into()))
        };
        let input = if kit.solo.is_some() { input } else { input.on("keydown", Act::Arrow(value.into())) };
        let row = part("label", crate::tw("ot-ck-item", p.item_class.as_deref()))
            .set("data-as", row_as)
            .when(off, "data-off", "true")
            .when(fixed, "data-fixed", "true")
            .when(kit.has("end") || row_as == "card", "data-end", "true")
            .when(kit.has("hide_box"), "data-boxless", "true")
            .when(kit.has("strike"), "data-strike", "true");
        let row = if (kit.has("paint") || kit.has("drag")) && !kit.frozen() && !kit.busy() {
            row.on("pointerdown", Act::Down(value.into())).on("pointerenter", Act::Over(value.into()))
        } else {
            row
        };
        self.shake(row, value).add(self.face.boxed(input))
    }

    fn fold<N>(&self, key: &str, name: &str) -> Option<Part<N>> {
        self.kit.folds().then(|| {
            button("ot-ck-fold", Act::Fold(key.into()))
                .set("aria-expanded", if self.kit.shut(self.mind, key) { "false" } else { "true" })
                .set("aria-label", format!("Show or hide {name}"))
                .add(Kid::Draw(icons::chevron_down().to_string()))
        })
    }

    fn kids<N>(&self, key: &str, inner: Part<N>) -> Part<N> {
        part("div", "ot-ck-kids").when(self.kit.folds() && self.kit.shut(self.mind, key), "data-shut", "true").add(part("div", "").add(inner))
    }

    fn listed<N>(&self, more: &str) -> Part<N> {
        let columns = whole(self.kit.p.columns).map(|most| most.clamp(1, 6).to_string());
        let list = part("div", crate::tw(more, self.kit.p.list_class.as_deref())).set("data-list", self.kit.layout());
        list.put("data-cols", columns)
    }

    fn title<N>(&self, name: &str, targets: &[String]) -> Part<N> {
        let have = targets.iter().filter(|one| self.on(one)).count();
        part("span", "ot-ck-words").add(part("span", "ot-ck-name").say(name).add(part("span", "ot-ck-quiet").say(format!("{have}/{}", targets.len()))))
    }

    fn blocks<N>(&self, found: &[(Rc<One>, Vec<usize>)]) -> Vec<Part<N>> {
        let mut names: Vec<Option<&String>> = Vec::new();
        for (one, _) in found {
            if !names.contains(&one.group.as_ref()) {
                names.push(one.group.as_ref());
            }
        }
        let mut out = Vec::new();
        for name in names {
            let mine: Vec<&(Rc<One>, Vec<usize>)> = found.iter().filter(|(one, _)| one.group.as_ref() == name).collect();
            let rows = mine.iter().map(|(one, spots)| self.item(one, &one.text, spots));
            let Some(name) = name else {
                out.extend(rows);
                continue;
            };
            let key = block_key(name);
            let targets: Vec<String> = mine.iter().map(|(one, _)| one.value.clone()).collect();
            let top = if self.kit.has("heads") {
                part("div", "ot-ck-top").add(self.head(&key, &targets, Act::Group(name.clone()), self.title(name, &targets), true))
            } else {
                part("div", "ot-ck-top").add(part("span", "").say(name.clone()))
            };
            let block = part("div", "ot-ck-block").set("role", "group").set("aria-label", name.clone()).key(key.clone());
            out.push(block.add(top.all(self.fold(&key, name))).add(self.kids(&key, self.listed("ot-ck-list").all(rows))));
        }
        out
    }

    fn branches<N>(&self, found: &[(Rc<One>, Vec<usize>)], path: &[String]) -> Vec<Part<N>> {
        let mut out = Vec::new();
        let mut done: Vec<&String> = Vec::new();
        for (one, _) in found.iter().filter(|(one, _)| one.path.len() > path.len() && one.path.starts_with(path)) {
            let name = &one.path[path.len()];
            if one.path.len() == path.len() + 1 {
                out.push(self.item(one, name, &[]));
                continue;
            }
            if done.contains(&name) {
                continue;
            }
            done.push(name);
            let mut deeper = path.to_vec();
            deeper.push(name.clone());
            let key = branch_key(&deeper);
            let targets: Vec<String> = found.iter().filter(|(one, _)| one.path.len() > deeper.len() && one.path.starts_with(&deeper)).map(|(one, _)| one.value.clone()).collect();
            let head = match self.kit.solo {
                Some(_) => part("span", "ot-ck-name ot-ck-stem").say(name.clone()),
                None => self.head(&key, &targets, Act::Branch(deeper.join("/")), self.title(name, &targets), true),
            };
            let top = part("div", "ot-ck-top").add(head).all(self.fold(&key, name));
            let list = part("div", "ot-ck-list").set("data-list", "list").all(self.branches(found, &deeper));
            out.push(part("div", "ot-ck-branch").set("role", "group").set("aria-label", name.clone()).key(key.clone()).add(top).add(self.kids(&key, list)));
        }
        out
    }

    fn grid<N>(&self, across: &Strs) -> Part<N> {
        let kit = self.kit;
        let plain = |name: &str| part("span", "ot-ck-words").add(part("span", "ot-ck-name").say(name));
        let corner = if kit.has("all") || kit.p.all.is_some() {
            part("th", "").set("scope", "col").add(self.head("all", &kit.leaves, Act::All, plain(kit.p.all.as_deref().unwrap_or("Everything")), true))
        } else {
            part("td", "")
        };
        let heads = across.iter().enumerate().map(|(place, name)| {
            let act = Act::Column(place);
            part("th", "").set("scope", "col").add(self.head(&format!("c:{place}"), &kit.column(place), act, plain(name), true))
        });
        let rows = kit.ones.iter().map(|one| {
            let targets = kit.inside(&kit.leaves, |have| have.value == one.value);
            let words = plain(&one.text).all(one.hint.clone().map(|hint| part("span", "ot-ck-hint").say(hint)));
            let head = part("th", "").set("scope", "row").add(self.head(&branch_key(std::slice::from_ref(&one.value)), &targets, Act::Branch(one.value.clone()), words, true));
            let cells = across.iter().map(|column| {
                let row = self.cell_row(&format!("{}/{column}", one.value), "plain").add(part("span", "sr-only").say(format!("{}: {column}", one.text)));
                part("td", "").add(row)
            });
            part("tr", "").key(one.value.clone()).add(head).all(cells)
        });
        let table = part("table", "ot-ck-grid").add(part("thead", "").add(part("tr", "").add(corner).all(heads))).add(part("tbody", "").all(rows));
        part("div", crate::tw("ot-ck-scroll", kit.p.list_class.as_deref())).add(table)
    }

    fn top<N>(&self, kids: Vec<N>) -> Option<Part<N>> {
        let (kit, p) = (self.kit, &self.kit.p);
        let mut tools: Vec<Part<N>> = Vec::new();
        if self.mind.undo.is_some() {
            tools.push(undo_button().key("undo"));
        }
        for (word, text, act) in [("invert", "Invert", Act::Invert), ("clear", "Clear", Act::Clear)] {
            if kit.has(word) {
                let idle = kit.frozen() || kit.busy() || word == "clear" && !self.now.iter().any(|one| kit.moves(one));
                tools.push(button("ot-ck-tool", act).when(idle, "disabled", "").key(word).say(text));
            }
        }
        let counts = kit.has("counter");
        if p.label.is_none() && kids.is_empty() && tools.is_empty() && !counts {
            return None;
        }
        let mut head = part("div", "ot-ck-head");
        if p.label.is_some() || !kids.is_empty() {
            let mut title = part("span", crate::tw(if kit.has("hide_label") { "sr-only" } else { "ot-ck-title" }, p.label_class.as_deref())).set("id", format!("{}-label", kit.id));
            title = title.all(p.label.clone().map(Kid::Text)).all(kids.into_iter().map(Kid::Own));
            if kit.has("required") {
                title = title.add(part("span", "ot-ck-star").set("aria-hidden", "true").say("*"));
            }
            if kit.has("optional") {
                title = title.add(part("span", "ot-ck-quiet").say("Optional"));
            }
            head = head.add(title);
        }
        if counts {
            let most = whole(p.max);
            let of = most.unwrap_or_else(|| kit.order(self.mind, self.now).len());
            let text = format!("{} of {of}", self.now.len());
            head = head.add(part("span", "ot-ck-tally").set("role", "status").when(most == Some(self.now.len()), "data-full", "true").add(part("span", "").key(text.clone()).say(text)));
        }
        Some(if tools.is_empty() { head } else { head.add(part("div", "ot-ck-tools").all(tools)) })
    }

    fn nothing<N>(&self) -> Part<N> {
        let typed = self.mind.typed.trim();
        let none = part("div", "ot-ck-none").key("none").set("role", "status");
        if typed.is_empty() {
            return none.say(self.kit.p.empty.clone().unwrap_or_else(|| "Nothing to choose from yet".into()));
        }
        let near = closest(typed, self.kit.ones.iter().map(|one| one.text.as_str()));
        none.say(format!("Nothing matches \u{201c}{typed}\u{201d}")).all(near.map(|near| button("ot-ck-tool", Act::Say(near.clone())).say(format!("Try {near}"))))
    }

    fn body<N>(&self) -> (Part<N>, usize) {
        let (kit, p) = (self.kit, &self.kit.p);
        if kit.busy() {
            return (self.listed("ot-ck-list").set("aria-busy", "true").all((0..4).map(|_| part("div", "ot-ck-bone").set("aria-hidden", "true"))), 0);
        }
        if let Some(failed) = p.failed.as_ref().filter(|text| !text.is_empty()) {
            let line = part("div", "ot-ck-none").set("role", "alert").say(failed.clone());
            let again = p.retry.as_ref().map(|_| button("ot-ck-tool", Act::Retry).add(Kid::Draw(icons::refresh_cw().to_string())).say("Try again"));
            return (self.listed("ot-ck-list").add(line.all(again)), 0);
        }
        if let Some(across) = &p.across {
            return (self.grid(across), 0);
        }
        let (found, left) = kit.list(self.mind, self.now);
        let mut list = self.listed("ot-ck-list").when(kit.has("tree"), "data-tree", "true").when(kit.has("heads"), "data-heads", "true").when(p.tall.is_some(), "data-tall", "true");
        let whole_row = kit.has("all") || p.all.is_some();
        if whole_row && found.len() > 1 {
            let targets = kit.all_targets(self.mind, self.now);
            let words = part("span", "ot-ck-words").add(part("span", "ot-ck-name").say(p.all.clone().unwrap_or_else(|| "Select all".into())));
            list = list.add(part("div", "ot-ck-whole").key("all").add(self.head("all", &targets, Act::All, words, false)));
        }
        if found.is_empty() {
            return (list.add(self.nothing()), 0);
        }
        let rows = if kit.has("tree") {
            self.branches(&found, &[])
        } else if kit.nested() {
            self.blocks(&found)
        } else {
            found.iter().map(|(one, spots)| self.item(one, &one.text, spots)).collect()
        };
        (list.all(rows), left)
    }

    fn find<N>(&self) -> Part<N> {
        let text = self.kit.p.find_text.clone().unwrap_or_else(|| "Find an option".into());
        let input = part("input", "ot-ck-field")
            .set("id", format!("{}-find", self.kit.id))
            .set("type", "text")
            .set("form", "")
            .set("autocomplete", "off")
            .set("placeholder", text.clone())
            .set("aria-label", text)
            .set("value", self.mind.typed.clone())
            .on("input", Act::Typed);
        let wipe = (!self.mind.typed.is_empty()).then(|| button("ot-ck-tool", Act::Wipe).set("aria-label", "Clear the search").add(Kid::Draw(icons::x().to_string())));
        part("div", "ot-ck-find").add(Kid::Draw(icons::search().to_string())).add(input).all(wipe)
    }

    fn write<N>(&self) -> Part<N> {
        let text = self.kit.p.other.clone().unwrap_or_else(|| "Add your own".into());
        let input = part("input", "ot-ck-field")
            .set("id", format!("{}-write", self.kit.id))
            .set("type", "text")
            .set("form", "")
            .set("autocomplete", "off")
            .set("placeholder", text.clone())
            .set("aria-label", text)
            .set("value", self.mind.writing.clone())
            .when(self.kit.frozen(), "disabled", "")
            .on("input", Act::Write)
            .on("keydown", Act::WriteKey);
        let ready = !self.mind.writing.trim().is_empty();
        part("div", "ot-ck-find").add(Kid::Draw(icons::plus().to_string())).add(input).add(button("ot-ck-tool", Act::Make).when(!ready, "disabled", "").say("Add"))
    }

    fn presets<N>(&self, presets: &Picks) -> Part<N> {
        let chips = presets.0.iter().enumerate().map(|(place, preset)| {
            let mut want = self.kit.preset(place);
            want.extend(self.kit.leaves.iter().filter(|one| self.kit.fixed(one)).cloned());
            let same = !want.is_empty() && want.iter().collect::<HashSet<_>>() == self.now.iter().collect::<HashSet<_>>();
            let icon = preset.icon.clone().map(Kid::from);
            button("ot-ck-preset", Act::Preset(place)).set("aria-pressed", if same { "true" } else { "false" }).when(self.kit.frozen(), "disabled", "").all(icon).say(preset.text.clone())
        });
        part("div", "ot-ck-presets").set("role", "group").set("aria-label", "Ready-made sets").all(chips)
    }
}

impl Kit {
    fn all_targets(&self, mind: &Mind, now: &[String]) -> Vec<String> {
        if self.table() {
            return self.leaves.clone();
        }
        let open = Mind { more: true, ..mind.clone() };
        self.seen(&open, now)
    }

    fn drawn(&self, mind: &Mind, now: &[String]) -> HashSet<String> {
        let broken = self.p.failed.as_ref().is_some_and(|text| !text.is_empty());
        if self.busy() || broken {
            return HashSet::new();
        }
        self.seen(mind, now).into_iter().filter(|one| self.moves(one)).collect()
    }
}

impl Engine for Kit {
    type Value = Vec<String>;

    fn act(&self, mind: &mut Mind, value: &Vec<String>, act: &Act, press: &Press) -> Deeds<Vec<String>> {
        let mut deeds = Deeds::default();
        let now = self.settled(mind, value);
        let head = match act {
            Act::All => Some(("all".to_string(), self.all_targets(mind, &now))),
            Act::Group(name) => Some((block_key(name), self.inside(&self.seen(mind, &now), |one| one.group.as_ref() == Some(name)))),
            Act::Branch(path) if self.table() => Some((format!("b:{path}"), self.inside(&self.leaves, |one| one.value == *path))),
            Act::Branch(path) => {
                let path: Vec<String> = path.split('/').map(str::to_string).collect();
                Some((branch_key(&path), self.inside(&self.seen(mind, &now), |one| one.path.len() > path.len() && one.path.starts_with(&path))))
            }
            Act::Column(place) => Some((format!("c:{place}"), self.column(*place))),
            _ => None,
        };
        let changes = head.is_some() || matches!(act, Act::Tick(_) | Act::Place(_) | Act::Clear | Act::Invert | Act::Preset(_) | Act::Make | Act::Undo);
        if changes {
            mind.live = true;
            mind.touched = true;
            if self.frozen() || self.busy() {
                let key = match (act, &head) {
                    (Act::Tick(value), _) => value.clone(),
                    (_, Some((key, _))) => key.clone(),
                    _ => return deeds,
                };
                if self.off() {
                    return deeds;
                }
                if self.solo.is_some() && now.contains(&key) {
                    return deeds;
                }
                mind.haunt(&key);
                if self.solo.is_some() {
                    now.iter().for_each(|one| mind.haunt(one));
                }
                mind.refuse(&key, Some(self.p.lock.clone().unwrap_or_else(|| "This cannot be changed".into())));
                deeds.tone = Some(220.0);
                deeds.later.push((170, Act::Settle));
                return deeds;
            }
        }
        if let Some((key, targets)) = head {
            self.many(mind, &mut deeds, &now, &targets, &key, press);
            return deeds;
        }
        match act {
            Act::Tick(one) if self.solo.is_some() => self.pick(mind, &mut deeds, &now, one, false),
            Act::Place(place) if self.solo.is_some() => {
                if let Some(one) = self.leaves.get(*place).filter(|one| !now.contains(one)) {
                    self.pick(mind, &mut deeds, &now, one, false);
                }
            }
            Act::Next if !self.frozen() && !self.busy() => {
                let from = now.first().and_then(|one| self.spot(one)).map_or(0, |at| at + 1);
                let around = self.leaves.iter().cycle().skip(from).take(self.leaves.len());
                if let Some(one) = around.into_iter().find(|one| self.moves(one) && !now.contains(one)) {
                    mind.live = true;
                    self.pick(mind, &mut deeds, &now, one, false);
                    deeds.tone = None;
                }
            }
            Act::Yes => {
                let one = std::mem::take(&mut mind.said);
                self.pick(mind, &mut deeds, &now, &one, true);
                deeds.focus = Some(self.input_id(&one));
            }
            Act::No => {
                mind.asks = false;
                let one = std::mem::take(&mut mind.said);
                deeds.focus = Some(self.input_id(now.first().unwrap_or(&one)));
            }
            Act::Tick(one) => {
                if std::mem::take(&mut mind.painted) {
                    self.square(mind, &mut deeds, one, now.contains(one), press);
                    return deeds;
                }
                let seen = self.seen(mind, &now);
                let place = |value: &String| seen.iter().position(|have| have == value);
                let targets = match mind.from.as_ref().filter(|_| press.shift).and_then(place).zip(place(one)) {
                    Some((from, to)) if from <= to => seen[from..=to].to_vec(),
                    Some((from, to)) => seen[to..=from].iter().rev().cloned().collect(),
                    None => vec![one.clone()],
                };
                let mut picks = now.clone();
                let why = self.turn(&mut picks, &targets, press.checked);
                let on = picks.contains(one);
                self.commit(mind, &mut deeds, &now, picks, why, one);
                self.square(mind, &mut deeds, one, on, press);
                mind.from = Some(one.clone());
                if self.has("sink") && on == press.checked {
                    deeds.focus = Some(self.input_id(one));
                }
            }
            Act::Place(place) => {
                if let Some(one) = self.leaves.get(*place) {
                    let mut picks = now.clone();
                    let why = self.turn(&mut picks, std::slice::from_ref(one), !now.contains(one));
                    self.commit(mind, &mut deeds, &now, picks, why, one);
                }
            }
            Act::Clear => {
                let mut picks = now.clone();
                let why = self.turn(&mut picks, &now, false);
                self.commit(mind, &mut deeds, &now, picks, why, "");
            }
            Act::Invert => {
                let all: Vec<String> = self.all_targets(mind, &now).into_iter().filter(|one| self.moves(one) && !self.lone(one)).collect();
                let (gone, come): (Vec<String>, Vec<String>) = all.into_iter().partition(|one| now.contains(one));
                let mut picks: Vec<String> = now.iter().filter(|one| !gone.contains(one)).cloned().collect();
                let why = self.turn(&mut picks, &come, true);
                let least = whole(self.p.min).unwrap_or(0);
                if picks.len() < least {
                    self.commit(mind, &mut deeds, &now, now.clone(), Some(format!("Keep at least {}", plural(least, "choice", "choices"))), "");
                } else {
                    self.commit(mind, &mut deeds, &now, picks, why, "");
                }
            }
            Act::Preset(place) => {
                let mut picks: Vec<String> = now.iter().filter(|one| !self.moves(one)).cloned().collect();
                let why = self.turn(&mut picks, &self.preset(*place), true);
                self.commit(mind, &mut deeds, &now, picks, why, "");
            }
            Act::Undo => {
                if let Some((_, was)) = mind.undo.take() {
                    self.commit(mind, &mut deeds, &now, was, None, "");
                    mind.undo = None;
                }
            }
            Act::Down(one) => {
                mind.painted = false;
                mind.brush = (press.button == 0 && !self.frozen() && !self.busy() && self.moves(one)).then(|| (one.clone(), !now.contains(one)));
            }
            Act::Over(one) => match mind.brush.clone() {
                Some(_) if press.buttons & 1 == 0 => mind.brush = None,
                Some(_) if self.solo.is_some() => {
                    if !now.contains(one) {
                        mind.live = true;
                        mind.touched = true;
                        self.pick(mind, &mut deeds, &now, one, false);
                    }
                }
                Some((from, on)) if from != *one || mind.painted => {
                    mind.live = true;
                    mind.painted = true;
                    let mut picks = now.clone();
                    let why = self.turn(&mut picks, &self.line(&self.seen(mind, &now), &from, one), on);
                    mind.brush = Some((one.clone(), on));
                    self.commit(mind, &mut deeds, &now, picks, why, one);
                }
                _ => {}
            },
            Act::Settle => mind.ghosts.clear(),
            Act::Hush(stamp) if *stamp == mind.stamp => mind.undo = None,
            Act::Fold(key) => {
                mind.live = true;
                let mut shut = mind.shut.take().unwrap_or_else(|| if self.has("folded") { self.folds_named() } else { Vec::new() });
                if shut.contains(key) {
                    shut.retain(|name| name != key);
                } else {
                    shut.push(key.clone());
                }
                mind.shut = Some(shut);
            }
            Act::More => {
                mind.live = true;
                mind.more = !mind.more;
            }
            Act::Typed => {
                mind.live = true;
                mind.typed = press.value.clone();
            }
            Act::Say(text) => {
                mind.typed = text.clone();
                deeds.focus = Some(format!("{}-find", self.id));
            }
            Act::Wipe => {
                mind.typed.clear();
                deeds.focus = Some(format!("{}-find", self.id));
            }
            Act::Write => mind.writing = press.value.clone(),
            Act::WriteKey if press.key == "Enter" && !self.frozen() && !self.busy() => {
                mind.live = true;
                self.make(mind, &mut deeds, &now);
            }
            Act::Make => self.make(mind, &mut deeds, &now),
            Act::Arrow(from) => deeds.focus = self.step(mind, &now, from, &press.key),
            Act::Retry => {
                if let Some(retry) = self.p.retry.clone() {
                    deeds.call(move || retry(String::new()));
                }
            }
            _ => {}
        }
        deeds
    }

    fn draw<N>(&self, mind: &Mind, value: &Vec<String>, slots: Slots<N>) -> Part<N> {
        let p = &self.p;
        let now = self.settled(mind, value);
        let said = self.said(mind, &now);
        let drawn = self.drawn(mind, &now);
        let least = whole(p.min).unwrap_or(0).max(1);
        let lacks = self.has("required") && !self.frozen() && now.len() < least;
        let need = self.order(mind, &now).into_iter().find(|one| lacks && drawn.contains(one) && !now.contains(one));
        let stage = Stage {
            kit: self,
            mind,
            now: &now,
            picks: now.iter().map(String::as_str).collect(),
            face: Face { look: &p.look, mark: p.mark.as_deref(), motion: p.motion.as_deref(), own: p.icon.as_ref(), off: None, box_class: p.box_class.as_deref(), radio: self.solo.is_some() },
            bad: said.as_ref().is_some_and(|(tone, _)| *tone == "bad") && (self.solo.is_none() || now.is_empty() || p.error.is_some()),
            need,
        };
        let bar = self.solo.as_ref().and_then(|solo| solo.bar.as_ref());
        let mut root = stage.face.root(&self.uid, "ot-ck-set", mind);
        if let Some(bar) = bar {
            let tone = now.first().and_then(|one| self.spot(one)).and_then(|place| at(&p.tones, place)).and_then(Color::parse);
            if let Some((_, shown)) = root.attrs.iter_mut().find(|(name, _)| *name == "data-hue") {
                tone.into_iter().for_each(|tone| *shown = hue(tone).into());
            }
            if p.look.radius.is_none() {
                root.attrs.retain(|(name, _)| *name != "data-round");
            }
            root = bar.dress(root, mind, |word| self.has(word));
        }
        root = root
            .set("id", self.id.clone())
            .set("role", if self.solo.is_some() { "radiogroup" } else { "group" })
            .when(self.solo.is_some() && self.has("required"), "aria-required", "true")
            .put("data-theme-switch", self.solo.as_ref().and_then(|solo| solo.mark.clone()))
            .put("aria-labelledby", (p.label.is_some() || !slots.kids.is_empty()).then(|| format!("{}-label", self.id)))
            .put("aria-describedby", said.as_ref().map(|_| format!("{}-hint", self.id)))
            .all(stage.top(slots.kids));
        root = root.all(p.presets.as_ref().map(|presets| stage.presets(presets)));
        if self.finds() {
            root = root.add(stage.find());
        }
        if self.has("progress") {
            let of = whole(p.max).unwrap_or_else(|| self.order(mind, &now).len()).max(1);
            root = root.add(part("progress", "ot-ck-bar").set("max", of.to_string()).set("value", now.len().min(of).to_string()).set("aria-label", "How many are ticked"));
        }
        let (body, left) = stage.body();
        root = root.add(body);
        let chosen = now.first().and_then(|one| self.spot(one));
        if let Some(solo) = &self.solo {
            root = root.all(ends(&solo.ends));
            if let Some(question) = solo.confirm.as_ref().filter(|_| mind.asks) {
                root = root.add(question_box(&self.id, question, solo.yes.as_ref(), solo.no.as_ref()));
            }
        }
        let reveals = !slots.panels.is_empty();
        for (place, panel) in slots.panels.into_iter().enumerate() {
            root = root.add(part("div", "ot-ck-more ot-rd-panel").when(chosen == Some(place), "data-open", "true").add(part("div", "").add(Kid::Own(panel))));
        }
        if left > 0 {
            let text = if mind.more { "Show fewer".into() } else { format!("Show {left} more") };
            root = root.add(part("div", "").add(button("ot-ck-tool", Act::More).set("aria-expanded", if mind.more { "true" } else { "false" }).say(text)));
        }
        if self.grows() && !self.table() {
            root = root.add(stage.write());
        }
        if let Some(total) = &p.total {
            let sum = self.money(now.iter().filter_map(|one| self.price(one)).sum());
            root = root.add(part("div", "ot-ck-total").set("role", "status").add(part("span", "").say(total.clone())).add(part("b", "").add(part("span", "").key(sum.clone()).say(sum))));
        }
        if !self.off() {
            let name = p.name.clone().unwrap_or_else(|| self.id.clone());
            root = root.all(now.iter().filter(|one| !drawn.contains(*one)).map(|one| part("input", "").key(format!("sent {one}")).set("type", "hidden").set("name", name.clone()).set("value", one.clone())));
        }
        if let Some((tone, text)) = &said {
            let mut line = message(&self.id, tone, text);
            if let Some(own) = self.solo.as_ref().and_then(|solo| solo.hint_class.as_deref()).filter(|_| *tone == "hint") {
                line.attrs[0].1 = crate::tw(&line.attrs[0].1, Some(own));
            }
            root = root.add(line);
        }
        let tones = p.tones.iter().flat_map(Strs::iter).filter_map(|name| Color::parse(name)).map(hue);
        let layout = self.layout();
        let tall: String = p.tall.iter().flat_map(|tall| tall.chars()).filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '%')).collect();
        let more = if tall.is_empty() { String::new() } else { format!(".ot-ck-{}{{--ck-tall:{tall}}}", self.uid) };
        let mut wants = Wants::new(&p.look, p.motion.as_ref());
        wants.hues.extend(tones);
        wants.layouts = self.has("hide_box") || !matches!(layout, "list" | "horizontal");
        wants.group = true;
        wants.nest = self.nested();
        wants.table = self.table();
        if let Some(solo) = &self.solo {
            wants.extras = reveals || solo.confirm.is_some();
            wants.shape = solo.css(&self.uid, layout, self.has("glide"), self.leaves.len(), chosen);
        }
        root.add(super::samples()).add(stage.face.style(&wants, &more))
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        let keys = self.p.keys.iter().flat_map(Strs::iter).enumerate();
        keys.filter(|(_, combo)| !combo.is_empty()).map(|(place, combo)| (combo.clone(), Act::Place(place))).collect()
    }

    fn remember(&self) -> Option<String> {
        self.p.remember.clone().filter(|name| !name.is_empty())
    }

    fn save(&self, mind: &Mind, value: &Vec<String>) -> String {
        let open = mind.made.iter().filter(|one| !value.contains(one)).map(|one| format!("\t{one}"));
        value.iter().cloned().chain(open).collect::<Vec<_>>().join("\n")
    }

    fn load(&self, mind: &mut Mind, text: &str) -> Vec<String> {
        let (open, ticked): (Vec<_>, Vec<_>) = text.lines().filter(|line| !line.is_empty()).partition(|line| line.starts_with('\t'));
        for one in open.into_iter().map(str::trim_start).filter(|_| self.grows()) {
            if !self.leaves.iter().chain(&mind.made).any(|have| have == one) {
                mind.made.push(one.to_string());
            }
        }
        ticked.into_iter().map(str::to_string).collect()
    }

    fn feels(&self) -> (bool, bool) {
        (self.has("haptic"), self.has("sound"))
    }
}
