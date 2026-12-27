use super::super::{button, part, Act, Kid, Part};
use super::board::{self, device, pad_key, wanted, KeyLook, FINGERS};
use super::live::{speed, KeyTone};
use super::names::{drawn, legend, word, KeyCombo, KeySystem, Legend};
use super::sheet::KeyRow;
use super::{bits_of, dress, Bit, Cap, Deed, Kit, Mode, Mood};
use crate::kit::many_css::hue;
use crate::kit::{cx, FOCUS_RING};
use crate::{icons, Color};

type Mark<'a> = &'a dyn Fn(&Cap, &str) -> bool;

fn act(deed: Deed) -> Act {
    Act::Keys(deed)
}

fn words<N>(class: &str, text: impl Into<String>) -> Part<N> {
    part("span", class).say(text)
}

fn drawing<N>(class: &str, svg: impl Into<String>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::Draw(svg.into()))
}

fn face<N>(legend: &Legend) -> Part<N> {
    match legend {
        Legend::Icon(name) => part("span", "ot-kc-i").add(Kid::Draw(drawn(name))),
        Legend::Text(text) => words("ot-kc-v", text),
    }
}

fn faces<N>(kit: &Kit, code: &str, system: KeySystem) -> Vec<Part<N>> {
    let wording = kit.p.wording();
    if system != KeySystem::Unknown {
        return vec![face(&legend(code, system, wording))];
    }
    let (apple, other) = (legend(code, KeySystem::Apple, wording), legend(code, KeySystem::Other, wording));
    if apple == other {
        return vec![face(&apple)];
    }
    vec![part("span", "ot-kc-both").set("data-os", "a").add(face(&apple)), part("span", "ot-kc-both").set("data-os", "b").add(face(&other))]
}

fn width(code: &str) -> Option<&'static str> {
    Some(match code {
        "space" => "500",
        "enter" | "shift" => "225",
        "backspace" => "200",
        "capslock" => "175",
        "tab" => "150",
        "ctrl" | "alt" | "meta" | "mod" | "fn" => "125",
        _ => return None,
    })
}

fn cap_class(kit: &Kit) -> String {
    match kit.p.skin() {
        Some(_) => crate::tw("ot-kc-k ot-kc-x", kit.p.key_class.as_deref()),
        None => cx(&["ot-kc-k", &kit.p.key_classes()]),
    }
}

fn caps<N>(kit: &Kit, mood: &Mood, bits: Vec<Bit>, own: Vec<N>, marks: Mark) -> Vec<Part<N>> {
    let p = &kit.p;
    let system = kit.system(mood);
    let class = cap_class(kit);
    let mut own = own.into_iter();
    let mut seen = 0;
    let tints: Vec<(String, Vec<String>)> = p.colors.iter().flat_map(|colors| &colors.0).map(|(_, hue, keys)| (hue.clone(), wanted(std::slice::from_ref(keys)))).collect();
    let alone = bits.iter().filter(|bit| matches!(bit, Bit::Cap(_))).count() == 1;
    let mut all = Vec::new();
    for bit in bits {
        let cap = match bit {
            Bit::Cap(cap) => cap,
            Bit::Plus => {
                if p.has("plus") {
                    all.push(words("ot-kc-s", "+"));
                }
                continue;
            }
            Bit::Then => {
                all.push(words("ot-kc-s", p.then.clone().unwrap_or_else(|| "then".into())));
                continue;
            }
            Bit::Or => {
                all.push(words("ot-kc-s", p.or.clone().unwrap_or_else(|| "or".into())));
                continue;
            }
        };
        let small = |raw: &str| raw.len() == 1 && raw.chars().all(|letter| letter.is_ascii_lowercase());
        let raw = cap.raw.as_ref().filter(|raw| *raw != "mod" && !(p.has("symbols") || p.has("words") || (p.listens() && small(raw))));
        let mut inner: Part<N> = part("span", "ot-kc-t");
        if let Some(top) = p.top.as_ref().filter(|_| alone) {
            inner = inner.add(words("ot-kc-top", top.clone()));
        }
        if let Some(icon) = p.icon.as_ref().filter(|_| seen == 0) {
            inner = inner.add(part("span", "ot-kc-i").add(Kid::from(icon.clone())));
        }
        inner = match (cap.own, raw) {
            (true, _) => inner.all(own.next().map(Kid::Own)),
            (_, Some(raw)) => inner.add(words("ot-kc-v", raw.clone())),
            _ => inner.all(faces(kit, &cap.code, system)),
        };
        let wide = p.width.map(|width| ((width.get().clamp(1.0, 12.0) * 100.0) as u32).to_string()).or_else(|| if p.has("wide") { width(&cap.code).map(Into::into) } else { None });
        let tint = tints.iter().find(|(_, keys)| keys.contains(&cap.code)).map(|(name, _)| hue(Color::from(name.as_str())).to_string());
        let key = part("kbd", class.clone())
            .set("data-n", seen.min(7).to_string())
            .when(marks(&cap, "on"), "data-on", "")
            .when(marks(&cap, "done"), "data-done", "")
            .when(marks(&cap, "blank"), "data-blank", "")
            .when(p.has("bump"), "data-bump", "")
            .put("data-w", wide)
            .put("data-hue", tint)
            .add(inner);
        all.push(key);
        seen += 1;
    }
    all
}

fn eyes<N>(kit: &Kit) -> Vec<Part<N>> {
    if !kit.p.listens() {
        return Vec::new();
    }
    let eye = |name: &str, deed: Deed| part("i", "ot-kc-eye").set("data-eye", name).set("aria-hidden", "true").on("animationstart", act(deed));
    vec![eye("a", Deed::Typing(true)), eye("b", Deed::Typing(false)), eye("c", Deed::Secret(true)), eye("d", Deed::Secret(false)), eye("e", Deed::Out)]
}

fn aware<N>(root: Part<N>, kit: &Kit) -> Part<N> {
    if !kit.p.listens() {
        return root;
    }
    root.on("focusin", act(Deed::In)).on("focusout", act(Deed::Out)).on("keyup", act(Deed::Up)).all(eyes(kit))
}

fn status<N>(mood: &Mood) -> Part<N> {
    words("sr-only", mood.said.clone()).set("role", "status")
}

fn head<N>(kit: &Kit, more: Option<Part<N>>) -> Option<Part<N>> {
    const LEVELS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
    let p = &kit.p;
    if p.title.is_none() && p.text.is_none() && more.is_none() {
        return None;
    }
    let level = p.level.map_or(3, |level| level.get().clamp(1.0, 6.0) as usize);
    let text = part("div", "ot-kc-words")
        .all(p.title.clone().map(|title| part(LEVELS[level - 1], "ot-kc-title").say(title)))
        .all(p.text.clone().map(|text| part("p", "ot-kc-text").say(text)));
    let shown = p.title.is_some() || p.text.is_some();
    Some(part("div", "ot-kc-head").all(shown.then_some(text)).all(more))
}

pub fn draw<N>(kit: &Kit, mood: &Mood, value: &str, own: Vec<N>, rich: bool) -> Part<N> {
    match kit.mode {
        Mode::Caps => single(kit, mood, value, own, rich),
        Mode::Sheet => sheet(kit, mood, rich),
        Mode::Board => keyboard(kit, mood),
        Mode::Record => recorder(kit, mood, value),
        Mode::Quiz => quiz(kit, mood),
    }
}

fn single<N>(kit: &Kit, mood: &Mood, value: &str, own: Vec<N>, rich: bool) -> Part<N> {
    let p = &kit.p;
    let system = kit.system(mood);
    let shown = kit.texts.is_empty() && !value.is_empty();
    let combo = if shown { KeyCombo::read(value) } else { kit.combo.clone() };
    let bits = if shown { bits_of(&combo) } else { p.bits(&kit.texts) };
    let mixed = !own.is_empty();
    let runs = p.onpress.is_some() && !p.has("practice");
    let live = p.listens();
    let marks = |cap: &Cap, what: &str| {
        let done = kit.done(mood, cap.way);
        match what {
            "on" => live && (mood.is_down(&cap.code) && (cap.step == done || cap.step + 1 == done) || mood.hold.is_some() || (runs && mood.flash == Some(true))),
            "done" => cap.step < done || mood.flash == Some(true),
            _ => false,
        }
    };
    let named = p.label.is_some() || p.hint.is_some() || p.tip.is_some() || rich;
    let tag = if runs { "button" } else if named { "span" } else { "kbd" };
    let set = part("span", "ot-kc-set").when(!mixed, "aria-hidden", "true").all(caps(kit, mood, bits, own, &marks));
    let label = p.label.clone().map(|label| {
        part("span", crate::tw("ot-kc-label", p.label_class.as_deref())).say(label).all(p.hint.clone().map(|hint| words("ot-kc-hint", hint)))
    });
    let spoken = (!mixed).then(|| words("sr-only", combo.spoken(system)));
    let mut root = p.root(tag, &cx(&["inline-flex items-center align-middle font-sans", if runs { FOCUS_RING } else { "" }]));
    let right = matches!(p.side.as_deref(), Some("right" | "end" | "after"));
    let (before, after) = if right { (None, label) } else { (label, None) };
    root = root.all(before).all(spoken).add(set).all(after);
    if let Some(tip) = &p.tip {
        root = root.add(words("ot-kc-tip", tip.clone()));
    }
    if runs {
        root = root.set("type", "button").put("aria-keyshortcuts", combo.aria()).when(p.off(), "disabled", "");
        root = match kit.holds() {
            Some(wait) => root
                .set("data-hold", wait.to_string())
                .when(mood.hold.is_some(), "data-holding", "")
                .on("pointerdown", act(Deed::Grab))
                .on("pointerup", act(Deed::Drop))
                .on("pointerleave", act(Deed::Drop))
                .on("pointercancel", act(Deed::Drop))
                .on("keydown", act(Deed::Down))
                .add(part("span", "ot-kc-ring").set("aria-hidden", "true")),
            None => root.on("click", act(Deed::Click)),
        };
    }
    root = root.put("data-flash", mood.flash.map(|good| if good { "good" } else { "bad" }.to_string()));
    if !mood.trail.is_empty() {
        root = root.set("data-wait", kit.patience().to_string()).add(part("span", "ot-kc-time").key(format!("time {}", mood.fired)).set("aria-hidden", "true"));
    }
    if p.has("practice") {
        root = root.add(verdict(kit, mood)).add(status(mood));
    }
    let more = kit.holds().map(|wait| format!(".ot-kc[data-hold=\"{wait}\"]{{--kc-hold:{wait}ms}}")).unwrap_or_default();
    let more = more + &if mood.trail.is_empty() { String::new() } else { format!(".ot-kc[data-wait=\"{0}\"]{{--kc-wait:{0}ms}}", kit.patience()) };
    dress(aware(root, kit), &more)
}

fn shorthand(keys: &str, system: KeySystem) -> String {
    KeyCombo::read(keys).ways.concat().concat().iter().map(|key| word(key, system)).collect::<Vec<_>>().join(" ")
}

fn verdict<N>(kit: &Kit, mood: &Mood) -> Part<N> {
    let system = kit.system(mood);
    let (tone, icon, text) = match mood.flash {
        Some(true) => ("good", Some(icons::check()), "Right".to_string()),
        Some(false) => ("bad", Some(icons::x()), format!("Not {}", shorthand(&mood.pressed, system))),
        None if mood.right > 0 => ("count", Some(icons::check()), format!("{} right", mood.right)),
        None => ("idle", None, "Press it".to_string()),
    };
    part("span", "ot-kc-tell").set("aria-hidden", "true").set("data-tone", tone).key(format!("{tone} {text}")).all(icon.map(|icon| drawing("ot-kc-i", icon.to_string()))).say(text)
}

fn sheet<N>(kit: &Kit, mood: &Mood, rich: bool) -> Part<N> {
    let p = &kit.p;
    let empty = super::KeyRows::default();
    let rows = p.rows.as_ref().unwrap_or(&empty);
    let groups = rows.groups(&mood.query);
    let searches = rich && (p.has("search") || p.search.is_some());
    let search = searches.then(|| {
        let name = p.search.clone().unwrap_or_else(|| "Search shortcuts".into());
        part("span", "ot-kc-find")
            .add(drawing("ot-kc-i", icons::search().to_string()))
            .add(part("input", "ot-kc-input").set("type", "search").set("form", "").set("autocomplete", "off").set("aria-label", name.clone()).set("placeholder", name).on("input", act(Deed::Search)))
    });
    let many = groups.len() > 1 || groups.iter().any(|(name, _)| !name.is_empty());
    let mut root = p.root("div", "ot-kc-sheet").put("data-cols", p.columns.map(|columns| (columns.get().clamp(1.0, 4.0) as u32).to_string()));
    for word in ["dots", "divided", "striped", "dense", "bare"] {
        root = root.when(p.has(word), match word {
            "dots" => "data-dots",
            "divided" => "data-divided",
            "striped" => "data-striped",
            "dense" => "data-dense",
            _ => "data-bare",
        }, "");
    }
    root = root.all(head(kit, search));
    if groups.is_empty() {
        let text = if mood.query.trim().is_empty() { p.empty.clone().unwrap_or_else(|| "No shortcuts yet".into()) } else { format!("Nothing found for “{}”", mood.query.trim()) };
        root = root.add(part("p", "ot-kc-none").set("role", "status").say(text));
    } else {
        root = root.add(part("div", "ot-kc-groups").all(groups.into_iter().map(|(name, list)| {
            part("div", "ot-kc-group")
                .key(name)
                .all(Some(name).filter(|name| many && !name.is_empty()).map(|name| part("p", "ot-kc-name").say(name)))
                .add(part("ul", "ot-kc-list").set("role", "list").all(list.into_iter().map(|(at, row)| line(kit, mood, at, row, rich))))
        })));
    }
    if rich {
        root = root.add(status(mood));
    }
    dress(aware(root, kit), "")
}

fn line<N>(kit: &Kit, mood: &Mood, at: usize, row: &KeyRow, rich: bool) -> Part<N> {
    let combo = KeyCombo::read(&row.keys);
    let system = kit.system(mood);
    let live = kit.p.has("live");
    let marks = |cap: &Cap, what: &str| {
        let steps = &combo.ways[cap.way];
        let fits = steps.len() > mood.trail.len() && steps.iter().zip(&mood.trail).all(|(keys, hit)| hit.is(keys, system));
        let done = if fits { mood.trail.len() } else { 0 };
        match what {
            "on" => live && (mood.lit == Some(at) || (mood.is_down(&cap.code) && (cap.step == done || cap.step + 1 == done))),
            "done" => cap.step < done,
            _ => false,
        }
    };
    let text = part("span", "ot-kc-what")
        .add(part("span", "").say(row.text.clone()).all(row.badge.clone().map(|badge| words("ot-kc-badge", badge))))
        .all(row.hint.clone().map(|hint| words("ot-kc-hint", hint)));
    let set = part("span", "ot-kc-set").set("aria-hidden", "true").all(caps(kit, mood, bits_of(&combo), Vec::new(), &marks));
    let none = combo.is_empty();
    let inner: Vec<Part<N>> = row
        .icon
        .clone()
        .map(|icon| part("span", "ot-kc-tile").set("aria-hidden", "true").add(Kid::from(icon)))
        .into_iter()
        .chain([text, part("span", "ot-kc-dots").set("aria-hidden", "true"), words("sr-only", if none { "Not set".into() } else { combo.spoken(system) }), if none { words("ot-kc-unset", "—").set("aria-hidden", "true") } else { set }])
        .collect();
    let body = if row.run.is_some() && rich {
        button("ot-kc-line ot-kc-go", act(Deed::Choose(at))).put("aria-keyshortcuts", combo.aria()).when(row.off, "disabled", "").all(inner)
    } else {
        part("div", "ot-kc-line").all(inner)
    };
    part("li", "ot-kc-item").key(format!("{at}")).when(mood.lit == Some(at), "data-lit", "").when(row.off, "data-off", "").add(body)
}

fn chips<N>(kit: &Kit) -> Option<Part<N>> {
    let p = &kit.p;
    let own = p.colors.iter().flat_map(|colors| &colors.0).filter(|(name, ..)| !name.is_empty()).map(|(name, hue, _)| (name.clone(), hue.clone()));
    let fingers = FINGERS.iter().filter(|_| p.has("fingers") && p.colors.is_none()).map(|(name, hue, _)| (name.to_string(), hue.to_string()));
    let all: Vec<Part<N>> = own.chain(fingers).map(|(name, tint)| part("li", "ot-kc-chip").set("data-hue", hue(Color::from(tint.as_str()))).say(name)).collect();
    (!all.is_empty()).then(|| part("ul", "ot-kc-chips").set("role", "list").all(all))
}

fn scale<N>(heat: &[(String, f64)]) -> Part<N> {
    let most = heat.iter().map(|(_, value)| *value).fold(0.0, f64::max);
    let steps = (0..=10).map(|step| part("i", "").set("data-heat", step.to_string()));
    part("div", "ot-kc-scale").set("aria-hidden", "true").say("0").add(part("span", "ot-kc-ramp").all(steps)).say(crate::kit::grouped(most))
}

fn keyboard<N>(kit: &Kit, mood: &Mood) -> Part<N> {
    let p = &kit.p;
    let lit = wanted(p.lit.as_ref().map_or(&[], |lit| &lit.0));
    let system = if kit.plan.as_ref().is_some_and(|plan| plan.apple) { KeySystem::Apple } else { KeySystem::Other };
    let shapes = matches!(p.layout.as_deref(), Some("shapes" | "playstation" | "ps"));
    let named = p.board.as_deref().unwrap_or_default();
    let down: Vec<String> = mood.down.iter().map(|(key, _)| key.clone()).collect();
    let raw: Vec<String> = p.lit.iter().flat_map(|lit| &lit.0).flat_map(|text| text.split_whitespace()).map(Into::into).collect();
    let mut root = p.root("div", "ot-kc-board");
    if let Some((title, svg)) = device(named, p.layout.as_deref().unwrap_or_default(), &raw, &down) {
        let notes = p.notes.iter().flat_map(|notes| &notes.0);
        let mouse = named == "mouse";
        let list: Vec<Part<N>> = notes
            .map(|(key, text)| {
                let code = if mouse { super::names::code(key) } else { pad_key(key, shapes) };
                part("li", "ot-kc-what2").add(part("span", "ot-kc-mini").set("aria-hidden", "true").add(face(&legend(&code, system, kit.p.wording())))).add(words("sr-only", word(&code, system))).add(words("", text.clone()))
            })
            .collect();
        root = root
            .all(head(kit, None))
            .add(part("div", "ot-kc-device").set("role", "img").set("aria-label", p.label.clone().unwrap_or(title)).add(Kid::Draw(svg)))
            .all((!list.is_empty()).then(|| part("ul", "ot-kc-notes").set("role", "list").all(list)));
        return dress(aware(root, kit), "");
    }
    let Some(plan) = &kit.plan else {
        return dress(root.add(part("p", "ot-kc-none").say(format!("There is no keyboard named “{named}”"))), "");
    };
    let next: Vec<char> = kit.target().map(|text| text.chars().collect()).unwrap_or_default();
    let at = mood.typed.chars().count();
    let bad = mood.typed.chars().last().filter(|last| next.get(at.wrapping_sub(1)) != Some(last)).map(|last| plan.keys(last)).unwrap_or_default();
    let glows = if mood.ended > 0.0 { Vec::new() } else { next.get(at).map(|letter| plan.keys(*letter)).unwrap_or_default() };
    let heat: Vec<(String, f64)> = p.heat.iter().flat_map(|heat| &heat.0).map(|(key, value)| (super::names::code(key), value.trim().parse().unwrap_or(0.0))).collect();
    let own = p.colors.iter().flat_map(|colors| &colors.0).cloned();
    let fingers = FINGERS.iter().filter(|_| p.has("fingers") && p.colors.is_none()).map(|(name, hue, keys)| (name.to_string(), hue.to_string(), keys.to_string()));
    let tints: Vec<(String, String, Vec<String>)> = own.chain(fingers).map(|(name, tint, keys)| (name, hue(Color::from(tint.as_str())).to_string(), wanted(&[keys]))).collect();
    let notes: Vec<(String, String)> = p.notes.iter().flat_map(|notes| &notes.0).map(|(key, text)| (super::names::code(key), text.clone())).collect();
    let look = KeyLook { lit: &lit, down: &down, next: &glows, wrong: &bad, heat: &heat, tints: &tints, notes: &notes, presses: p.onkey.is_some() && kit.target().is_none(), off: p.off(), words: !notes.is_empty() };
    let mut told = plan.title.clone();
    if !lit.is_empty() {
        let names: Vec<String> = lit.iter().map(|key| word(key, system)).collect();
        told.push_str(&format!(". Highlighted: {}", names.join(", ")));
    }
    let told = p.label.clone().unwrap_or(told);
    let plate = board::draw(plan, &look);
    let live = p.has("live") && kit.target().is_none() && !look.presses;
    let stage: Part<N> = part("div", "ot-kc-stage").set("data-units", plan.units.to_string());
    let stage = if look.presses {
        stage.set("role", "group").set("aria-label", told).add(plate)
    } else if live {
        let field = part("input", "ot-kc-pit").set("type", "text").set("form", "").set("inputmode", "none").set("autocomplete", "off").set("spellcheck", "false").set("maxlength", "1").set("aria-label", format!("{told}. Type to see your keys go down"));
        stage.add(plate.set("aria-hidden", "true")).add(field)
    } else if kit.target().is_some() {
        stage.add(plate.set("aria-hidden", "true"))
    } else {
        stage.set("role", "img").set("aria-label", told).add(plate)
    };
    root = root
        .when(!lit.is_empty(), "data-some", "")
        .when(!heat.is_empty(), "data-hot", "")
        .when(!glows.is_empty() || mood.ended > 0.0, "data-train", "")
        .all(head(kit, None))
        .all(kit.target().map(|text| trainer(kit, mood, text)))
        .add(stage)
        .all(chips(kit))
        .all((!heat.is_empty()).then(|| scale(&heat)));
    if kit.target().is_some() {
        root = root.add(status(mood));
    }
    dress(aware(root, kit), &format!(".ot-kc-stage[data-units=\"{0}\"]{{--kc-units:{1}}}", plan.units, f64::from(plan.units) / 100.0))
}

fn trainer<N>(kit: &Kit, mood: &Mood, text: &str) -> Part<N> {
    let wanted: Vec<char> = text.chars().collect();
    let typed: Vec<char> = mood.typed.chars().collect();
    let mut runs: Vec<(&str, String)> = Vec::new();
    for (at, letter) in wanted.iter().enumerate() {
        let state = match typed.get(at) {
            Some(own) if own == letter => "done",
            Some(_) => "miss",
            None if at == typed.len() => "now",
            None => "",
        };
        match runs.last_mut() {
            Some((known, run)) if *known == state => run.push(*letter),
            _ => runs.push((state, letter.to_string())),
        }
    }
    let line = part("p", "ot-kc-copy").set("aria-hidden", "true").all(runs.into_iter().map(|(state, run)| part("span", "").when(!state.is_empty(), "data-as", state).say(run)));
    let id = format!("{}-type-{}", kit.uid, mood.round);
    let field = part("input", "ot-kc-pit")
        .key(id.clone())
        .set("id", id)
        .set("type", "text")
        .set("form", "")
        .set("autocomplete", "off")
        .set("autocapitalize", "off")
        .set("autocorrect", "off")
        .set("spellcheck", "false")
        .set("aria-label", format!("Type this: {text}"))
        .on("input", act(Deed::Typed));
    let over = mood.ended > 0.0;
    let now = mood.down.len() as f64;
    let speed = if over { speed(wanted.len(), mood.ended - mood.began) } else { 0 };
    let stat = |name: &str, value: String| part("span", "ot-kc-stat").add(part("b", "").say(value)).say(name);
    let share = if wanted.is_empty() { 0 } else { typed.len() * 100 / wanted.len() };
    let foot = part("div", "ot-kc-stats")
        .add(if over { stat("words a minute", speed.to_string()) } else { stat("done", format!("{share}%")) })
        .add(stat("right", format!("{}%", kit.exact(mood))))
        .add(button("ot-kc-tool", act(Deed::Again)).add(drawing("ot-kc-i", icons::rotate_ccw().to_string())).say(if over { "Try again" } else { "Start over" }));
    part("div", "ot-kc-train").when(over, "data-over", "").when(now > 0.0, "data-busy", "").add(part("div", "ot-kc-sheetline").add(line).add(field)).add(foot)
}

fn recorder<N>(kit: &Kit, mood: &Mood, value: &str) -> Part<N> {
    let p = &kit.p;
    let system = kit.system(mood);
    let combo = KeyCombo::read(value);
    let (id, note_id, label_id) = (format!("{}-in", kit.uid), format!("{}-note", kit.uid), format!("{}-label", kit.uid));
    let on = mood.record;
    let label = p.label.clone();
    let told = p.error.clone().map(|text| (KeyTone::Bad, text)).or_else(|| mood.note.clone()).or_else(|| p.hint.clone().map(|text| (KeyTone::Good, text)));
    let shown = if on {
        let mut steps = mood.got.clone();
        if !mood.held.is_empty() {
            steps.push(mood.held.clone());
        }
        KeyCombo { ways: if steps.is_empty() { Vec::new() } else { vec![steps] } }
    } else {
        mood.clash.as_deref().map_or(combo.clone(), KeyCombo::read)
    };
    let held = !mood.held.is_empty();
    let last = shown.ways.first().map_or(0, Vec::len);
    let marks = |cap: &Cap, what: &str| what == "on" && held && on && cap.step + 1 == last;
    let ghost = p.placeholder.clone().unwrap_or_else(|| "Click, then press keys".into());
    let inner = if shown.is_empty() {
        words("ot-kc-ghost", if on { "Press the keys…".to_string() } else { ghost })
    } else {
        part("span", "ot-kc-set").all(caps(kit, mood, bits_of(&shown), Vec::new(), &marks))
    };
    let spoken = if on { String::new() } else { combo.spoken(system) };
    let name = label.clone().unwrap_or_else(|| "Shortcut".into());
    let input = part("input", "ot-kc-pit")
        .set("id", id)
        .set("type", "text")
        .set("form", "")
        .set("inputmode", "none")
        .set("autocomplete", "off")
        .set("spellcheck", "false")
        .set("value", spoken)
        .set("placeholder", "Not set")
        .when(label.is_none(), "aria-label", &name)
        .put("aria-labelledby", label.is_some().then(|| label_id.clone()))
        .put("aria-describedby", told.is_some().then(|| note_id.clone()))
        .when(mood.clash.is_some() || p.error.is_some(), "aria-invalid", "true")
        .when(!on, "readonly", "")
        .when(p.off(), "disabled", "")
        .on("click", act(Deed::Listen))
        .on("keydown", act(Deed::Record))
        .on("keyup", act(Deed::Release))
        .on("blur", act(Deed::Leave));
    let tool = |icon: icons::Icon, name: String, deed: Deed| button("ot-kc-act", act(deed)).set("aria-label", name.clone()).set("title", name).when(p.off(), "disabled", "").add(drawing("ot-kc-i", icon.to_string()));
    let changed = p.reset.as_ref().is_some_and(|reset| KeyCombo::read(reset).text() != combo.text());
    let state = if on { "on" } else if mood.clash.is_some() || p.error.is_some() { "bad" } else if mood.note.is_some() { "warn" } else { "idle" };
    let field = part("div", "ot-kc-field")
        .set("data-state", state)
        .add(input)
        .add(part("span", "ot-kc-show").set("aria-hidden", "true").add(inner))
        .all(on.then(|| part("span", "ot-kc-beat").set("aria-hidden", "true").add(part("i", "")).say("Esc cancels")))
        .all((!on && changed).then(|| tool(icons::rotate_ccw(), format!("Back to {}", p.reset.as_deref().map(|reset| KeyCombo::read(reset).spoken(system)).unwrap_or_default()), Deed::Reset)))
        .all((!on && !combo.is_empty() && mood.clash.is_none()).then(|| tool(icons::x(), format!("Clear {name}"), Deed::Clear)));
    let note = told.map(|(tone, text)| {
        let bad = tone == KeyTone::Bad;
        let mut note = part("div", "ot-kc-word").set("id", note_id).set("data-tone", match tone {
            KeyTone::Good => "hint",
            KeyTone::Warn => "warn",
            KeyTone::Bad => "bad",
        });
        note = note.when(bad, "role", "alert").add(words("", text));
        if mood.clash.is_some() {
            note = note.add(button("ot-kc-tool", act(Deed::Anyway)).say("Use it anyway")).add(button("ot-kc-tool", act(Deed::Cancel)).say("Keep the old one"));
        }
        note
    });
    let root = p
        .root("div", "ot-kc-rec")
        .all(label.map(|label| part("span", crate::tw("ot-kc-label", p.label_class.as_deref())).set("id", label_id).say(label)))
        .add(field)
        .all(note)
        .add(status(mood))
        .all(p.name.clone().map(|name| part("input", "").set("type", "hidden").set("name", name).set("value", value)));
    dress(root, "")
}

fn quiz<N>(kit: &Kit, mood: &Mood) -> Part<N> {
    let p = &kit.p;
    let system = kit.system(mood);
    let all = kit.questions();
    let dots = part("span", "ot-kc-steps").set("aria-hidden", "true").all((0..all.len()).map(|at| part("i", "").when(at < mood.at, "data-done", "").when(at == mood.at, "data-now", "")));
    let score = words("ot-kc-score", format!("{} right", mood.right));
    let root = p.root("div", "ot-kc-quiz").put("data-flash", mood.flash.map(|good| if good { "good" } else { "bad" }.to_string())).all(head(kit, None)).add(part("div", "ot-kc-bar").add(dots).add(score));
    let body = match all.get(mood.at) {
        Some(_) if mood.round == 0 => {
            let count = if all.len() == 1 { "One shortcut".to_string() } else { format!("{} shortcuts", all.len()) };
            part("div", "ot-kc-card")
                .key("start")
                .add(part("p", "ot-kc-ask").say(count))
                .add(part("p", "ot-kc-text").say("Press the right keys for each one."))
                .add(button("ot-kc-tool", act(Deed::Again)).add(drawing("ot-kc-i", icons::play().to_string())).say("Start"))
        }
        Some((question, keys)) => {
            let combo = KeyCombo::read(keys);
            let right = mood.flash == Some(true);
            let marks = |cap: &Cap, what: &str| {
                let steps = &combo.ways[cap.way];
                let done = if steps.iter().zip(&mood.trail).all(|(keys, hit)| hit.is(keys, system)) { mood.trail.len() } else { 0 };
                let hit = mood.is_down(&cap.code) && cap.step == done;
                match what {
                    "on" => hit || right,
                    "blank" => !(right || mood.shown || hit || cap.step < done),
                    _ => right,
                }
            };
            let first = KeyCombo { ways: combo.ways.iter().take(1).cloned().collect() };
            let tell = if mood.flash == Some(false) { format!("That was {}", shorthand(&mood.pressed, system)) } else if right { "Right".into() } else { "Press the shortcut".into() };
            part("div", "ot-kc-card")
                .key(format!("q{}", mood.at))
                .add(part("p", "ot-kc-ask").say(question.clone()))
                .add(part("div", "ot-kc-set").set("aria-hidden", "true").all(caps(kit, mood, bits_of(&first), Vec::new(), &marks)))
                .add(part("p", "ot-kc-tell").set("data-tone", match mood.flash {
                    Some(true) => "good",
                    Some(false) => "bad",
                    None => "idle",
                }).say(tell))
                .all(mood.shown.then(|| words("sr-only", combo.spoken(system))))
                .add(part("div", "ot-kc-acts").add(button("ot-kc-tool", act(Deed::Hint)).when(mood.shown, "disabled", "").say("Show the keys")).add(button("ot-kc-tool", act(Deed::Skip)).say("Skip")))
        }
        None => {
            let great = !all.is_empty() && mood.right == all.len();
            part("div", "ot-kc-card")
                .key("end")
                .when(great, "data-great", "")
                .add(part("p", "ot-kc-final").say(format!("{} of {}", mood.right, all.len())))
                .add(part("p", "ot-kc-text").say(if great { "All of them at the first try." } else { "Only keys you found at the first try count." }))
                .add(button("ot-kc-tool", act(Deed::Again)).add(drawing("ot-kc-i", icons::rotate_ccw().to_string())).say("Play again"))
        }
    };
    dress(aware(root.add(body).add(status(mood)), kit), "")
}
