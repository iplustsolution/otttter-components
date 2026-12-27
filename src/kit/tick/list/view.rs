use super::item::{flat, ListRow, RowAct, TACK};
use super::live::{act, full, Choice, Deed, Ghost, Lane, Live, Side, STEP};
use super::{sheet, Extra, Listing};
use crate::kit::badge::words::state;
use crate::kit::many_css::{hue, ring};
use crate::kit::stat::figure::Format;
use crate::kit::tick::{button, part, sign, Kid, Part};
use crate::kit::{cx, short_hash, Avatar};
use crate::{icons, Color, Look, Num, Radius, Size, Visual};

const TICK: &str = "<svg class=\"ot-ls-draw\" viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.3\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3.500 8.400l3 3 6-6.600\"/></svg>";
const STAR: &str = "M8 1.400l2 4.200 4.600.600-3.400 3.200.900 4.600L8 11.700 3.900 14l.900-4.600L1.400 6.200 6 5.600z";
const DRAWN: [(&str, &str, bool); 9] = [
    ("dash", "M3.500 8h9", false),
    ("arrow", "M3 8h9.500M8.600 4l4 4-4 4", false),
    ("chevron", "M6 3.500L10.500 8 6 12.500", false),
    ("cross", "M4.300 4.300l7.400 7.400M11.700 4.300l-7.400 7.400", false),
    ("plus", "M8 3.500v9M3.500 8h9", false),
    ("star", STAR, true),
    ("diamond", "M8 2.500L13.500 8 8 13.500 2.500 8z", true),
    ("square", "M4.500 4h7q.500 0 .500.500v7q0 .500-.500.500h-7q-.500 0-.500-.500v-7q0-.500.500-.500z", true),
    ("spark", "M8 1.500q.700 5.800 6.500 6.500-5.800.700-6.500 6.500Q7.300 8.700 1.500 8 7.300 7.300 8 1.500z", true),
];
const NUMBERS: [&str; 10] = ["1", "01", "a", "A", "i", "I", "1.1", "circled", "gradient", "outlined"];

struct View<'a> {
    p: &'a Listing<()>,
    live: Option<&'a Live<'a>>,
    lay: &'static str,
    find: &'a str,
    mark: String,
    picked: Vec<String>,
    lanes: &'a [Lane],
}

pub(super) fn text<N>(class: &str, text: impl Into<String>) -> Part<N> {
    part("span", class).say(text)
}

fn mark<N>(icon: impl Into<Visual>) -> Part<N> {
    sign("ot-ls-i", icon)
}

fn tool<N>(icon: icons::Icon, name: String, deed: Deed) -> Part<N> {
    button("ot-ls-tool", act(deed)).set("aria-label", name.clone()).set("title", name).add(mark(icon))
}

fn collect<N>(root: &Part<N>, found: &mut Vec<String>) {
    for (name, value) in &root.attrs {
        match *name {
            "class" => found.extend(value.split_whitespace().filter(|word| word.starts_with("ot-ls")).map(String::from)),
            "data-lay" | "data-paint" | "data-skin" | "data-hue" | "data-by" | "data-cols" | "data-tall" | "data-in" | "data-out" | "data-glide" | "data-dim" | "data-stagger" | "data-mark" | "data-medal" => {
                found.push(format!("{}-{value}", name.trim_start_matches("data-")));
            }
            "data-tone" => found.push(format!("hue-{value}")),
            _ => {}
        }
    }
    for kid in &root.kids {
        match kid {
            Kid::Part(inner) => collect(inner, found),
            Kid::Draw(svg) if svg.contains("ot-ls-draw") => found.push("ot-ls-draw".into()),
            _ => {}
        }
    }
}

pub(super) fn dress<N>(root: Part<N>) -> Part<N> {
    let mut found = Vec::new();
    collect(&root, &mut found);
    found.sort_unstable();
    found.dedup();
    let css = sheet(&found);
    root.add(part("style", "").key("sheet").say(css))
}

pub fn numeral(style: &str, at: usize) -> String {
    let lower = || {
        let (mut left, mut out) = (at, String::new());
        while left > 0 {
            left -= 1;
            out.insert(0, char::from(b'a' + (left % 26) as u8));
            left /= 26;
        }
        out
    };
    let roman = || {
        let mut left = at;
        let mut out = String::new();
        for (value, sign) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
            while left >= value {
                out.push_str(sign);
                left -= value;
            }
        }
        out
    };
    match style {
        "01" => format!("{at:02}"),
        "a" => lower(),
        "A" => lower().to_uppercase(),
        "i" => roman(),
        "I" => roman().to_uppercase(),
        _ => at.to_string(),
    }
}

fn lit<N>(words: &str, find: &str) -> Vec<Kid<N>> {
    let find = find.trim().to_lowercase();
    let low = words.to_lowercase();
    if find.is_empty() || low.len() != words.len() {
        return vec![Kid::Text(words.into())];
    }
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = low[from..].find(&find).map(|at| at + from) {
        let end = at + find.len();
        if !words.is_char_boundary(at) || !words.is_char_boundary(end) {
            break;
        }
        if at > from {
            out.push(Kid::Text(words[from..at].into()));
        }
        out.push(part("mark", "ot-ls-hit").say(&words[at..end]).into());
        from = end;
    }
    if from < words.len() {
        out.push(Kid::Text(words[from..].into()));
    }
    out
}

fn bar<N>(share: f64) -> Part<N> {
    let wide = share.clamp(0.0, 100.0);
    part("span", "ot-ls-bar")
        .set("role", "progressbar")
        .set("aria-valuenow", format!("{wide:.0}"))
        .set("aria-valuemin", "0")
        .set("aria-valuemax", "100")
        .set("aria-label", "Progress")
        .add(Kid::Draw(format!("<svg width=\"100%\" height=\"100%\" aria-hidden=\"true\"><rect width=\"{wide:.1}%\" height=\"100%\" rx=\"4\" fill=\"currentColor\"/></svg>")))
}

fn stars<N>(score: f64) -> Part<N> {
    let wide = score / 5.0 * 80.0;
    let row: String = (0..5).map(|at| format!("<path transform=\"translate({} 0)\" d=\"{STAR}\"/>", at * 16)).collect();
    let svg = format!("<svg viewBox=\"0 0 80 16\" fill=\"currentColor\" aria-hidden=\"true\"><g opacity=\".18\">{row}</g><svg x=\"0\" y=\"0\" width=\"{wide:.1}\" height=\"16\" viewBox=\"0 0 {wide:.1} 16\" preserveAspectRatio=\"xMinYMid slice\"><g fill=\"#f59e0b\">{row}</g></svg></svg>");
    part("span", "ot-ls-stars").set("role", "img").set("aria-label", format!("{score} of 5 stars")).add(Kid::Draw(svg))
}

fn chip<N>(words: &str, color: Option<Color>, find: &str) -> Part<N> {
    part("span", "ot-ls-chip").put("data-hue", color.map(|color| hue(color).into())).all(lit(words, find))
}

fn status<N>(words: &str) -> Part<N> {
    let kind = state(words);
    let icon = kind.icon.map(|icon| sign("ot-ls-i", icon)).unwrap_or_else(|| part("i", "ot-ls-spot").set("aria-hidden", "true"));
    part("span", "ot-ls-chip ot-ls-status").set("data-hue", hue(kind.color.unwrap_or_default())).add(icon).say(kind.text)
}

fn heading(level: Option<Num>, deeper: u8) -> &'static str {
    ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from((crate::kit::text::level_of(level, 3) + deeper).min(6)) - 1]
}

fn kinds(rows: &[ListRow]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    let tagged = rows.iter().all(|row| row.kind.is_none());
    for row in rows {
        for kind in row.kind.iter().chain(row.tags.iter().filter(|_| tagged)) {
            match out.iter_mut().find(|(known, _)| known == kind) {
                Some((_, count)) => *count += 1,
                None => out.push((kind.clone(), 1)),
            }
        }
    }
    out
}

pub(super) fn draw<N>(p: &Listing<()>, rows: &[ListRow], live: Option<&Live>, mut extra: Extra<N>) -> Part<N> {
    let lanes = match live {
        Some(live) => live.kit.board(live.mood, rows),
        None => p.lanes(rows.to_vec(), false),
    };
    if live.is_none() {
        if let Some(track) = &p.track {
            let order: Vec<String> = lanes.iter().flat_map(|lane| &lane.rows).map(|row| row.id.clone()).collect();
            track.borrow_mut().step(&order, false);
        }
    }
    let lay = p.lay();
    let usual = match lay {
        "pros" => "check",
        "cons" => "cross",
        "ranking" => "rank",
        "steps" => "1",
        "definition" | "horizontal" => "dot",
        "features" => "check",
        "list" | "lined" | "masonry" if rows.iter().all(|row| row.icon.is_none() && row.face.is_none() && row.image.is_none()) => "dot",
        _ => "",
    };
    let named = if p.has("numbered") { "1" } else if p.has("check") { "check" } else { usual };
    let found = live.map_or("", |live| live.mood.find.trim());
    let picked = live.map(|live| live.kit.picked(live.mood)).unwrap_or_default();
    let ticks = live.is_some_and(|live| live.kit.ticks());
    let view = View { p, live, lay, find: found, mark: p.mark.clone().unwrap_or_else(|| if ticks { String::new() } else { named.into() }), picked, lanes: &lanes };
    let look = &p.look;
    let (paint, skin) = (p.paint(), p.skin());
    let grab = live.and_then(|live| live.mood.grab.as_ref());
    let id = look.id.clone().or_else(|| live.map(|live| live.kit.id.clone())).or_else(|| (lay == "contacts").then(|| format!("list-{}", short_hash(&rows.iter().map(|row| row.title.as_str()).collect::<String>()))));
    let own = live.map(|live| format!("ot-ls-{}", live.kit.uid)).unwrap_or_default();
    let mut root = part("div", look.finish(&cx(&["ot-ls w-full min-w-0", &own, &p.vars()])))
        .put("id", id.clone())
        .set("data-lay", lay)
        .set("data-size", look.size.name())
        .set("data-hue", hue(look.color.unwrap_or_default()))
        .put("data-round", look.radius.map(|radius: Radius| radius.name().into()))
        .put("data-paint", paint.map(Into::into))
        .put("data-skin", skin.map(Into::into))
        .put("data-cols", p.cols.map(|cols| format!("{}", cols.get().clamp(1.0, 8.0) as u32)))
        .put("data-tall", p.tall.map(|tall| format!("{}", tall.get().clamp(6.0, 90.0) as u32)))
        .when(paint.is_some() || skin.is_some(), "data-framed", "")
        .when(p.has("divided"), "data-divided", "")
        .when(p.has("rail"), "data-rail", "")
        .when(p.has("dense"), "data-dense", "")
        .when(p.has("glide"), "data-glide", "")
        .when(p.has("dim"), "data-dim", "")
        .when(p.has("stagger"), "data-stagger", "")
        .when(p.has("striped"), "data-striped", "")
        .when(p.has("reverse"), "data-reverse", "")
        .when(grab.is_some(), "data-grab", "")
        .when(live.is_some_and(|live| live.mood.still), "data-still", "")
        .when(live.is_some_and(|live| live.mood.hold.is_some()), "data-holds", "")
        .when(!view.picked.is_empty(), "data-picks", "")
        .when(p.wait(), "aria-busy", "true");
    if grab.is_some() {
        root = root.on("pointermove", act(Deed::Track)).on("pointerup", act(Deed::Drop)).on("pointercancel", act(Deed::Quit));
        root = root.add(part("div", "ot-ls-catch").key("catch").set("aria-hidden", "true"));
        let last = lanes.len().saturating_sub(1);
        let zone = |side: &str, lane: usize, at: usize| part("div", "ot-ls-zone").key(format!("zone{side}")).set("data-side", side).set("aria-hidden", "true").on("pointerover", act(Deed::Over(lane, at)));
        if lay != "board" {
            root = root.add(zone("top", 0, 0)).add(zone("end", last, lanes.last().map_or(0, |lane| lane.rows.len())));
        }
    }
    if live.is_some_and(|live| live.mood.menu.is_some()) {
        root = root.add(part("div", "ot-ls-catch").key("shut").set("data-front", "").set("aria-hidden", "true").on("click", act(Deed::Shut)).on("contextmenu", act(Deed::Shut)));
    }
    let mut body = part("div", "ot-ls-body").key("body");
    let actions = extra.actions.take();
    let start = extra.start.take();
    body = body.all(view.head(rows, actions, start)).all(view.bars(rows)).all(view.waiting(rows));
    if let Some(why) = p.error.as_ref().filter(|why| !why.trim().is_empty()) {
        let retry = p.onretry.is_some().then(|| button("ot-ls-btn", act(Deed::Retry)).add(mark(icons::refresh_cw())).say("Try again"));
        body = body.add(part("div", "ot-ls-error").key("error").set("role", "alert").add(mark(icons::circle_exclamation_point())).add(text("", why.clone())).all(retry));
    } else if p.wait() {
        body = body.add(view.bones(rows));
    } else {
        body = body.all(view.lists(&mut extra, id.as_deref().unwrap_or_default())).all(view.adder()).all(view.more(rows));
    }
    if let Some(footer) = extra.footer.take() {
        body = body.add(part("div", "ot-ls-foot").key("foot").add(Kid::Own(footer)));
    }
    root = root.add(body).all(extra.foot.into_iter().map(Kid::Own));
    if let Some(live) = live {
        root = root.all(view.bulk(live)).all(view.regret(live)).all(view.party(live)).all(view.sent(live, rows));
        root = root.add(part("span", "sr-only").key("said").set("role", "status").say(live.said)).add(part("style", "").key("now").say(view.now(live)));
    }
    root.main = true;
    root
}

impl View<'_> {
    fn head<N>(&self, rows: &[ListRow], actions: Option<N>, start: Option<N>) -> Option<Part<N>> {
        let p = self.p;
        let title = p.title.as_ref().map(|title| part(heading(p.level, 0), "ot-ls-title").say(title.clone()));
        let words = p.text.as_ref().map(|words| part("p", "ot-ls-sub").say(words.clone()));
        let icon = p.icon.clone().filter(|_| title.is_some()).map(|icon| part("span", "ot-ls-tile").set("aria-hidden", "true").add(Kid::from(icon)));
        let mut end: Vec<Kid<N>> = Vec::new();
        if let Some(live) = self.live {
            if live.kit.ticks() && !p.wait() {
                let all = flat(rows);
                let done = all.iter().filter(|row| row.has("done")).count();
                let tally = part("span", "ot-ls-tally").when(done == all.len() && done > 0, "data-full", "").add(part("span", "ot-ls-ring").set("aria-hidden", "true").add(Kid::Draw(ring(done, all.len()))));
                end.push(tally.add(text("", format!("{done} of {}", all.len()))).into());
            }
            let orders = live.kit.orders();
            if !orders.is_empty() {
                let now = if live.mood.sort.is_empty() { "Sort".to_string() } else { live.mood.sort.clone() };
                let open = live.mood.menu.as_deref() == Some("");
                let press = button("ot-ls-btn", act(Deed::Menu(String::new())))
                    .set("id", format!("{}-sort", live.kit.id))
                    .set("aria-haspopup", "menu")
                    .set("aria-expanded", open.to_string())
                    .set("aria-label", format!("Sort by, now {}", if live.mood.sort.is_empty() { "own order" } else { &live.mood.sort }))
                    .add(mark(if live.mood.sort.is_empty() { icons::arrow_up_down() } else if live.mood.down { icons::arrow_down() } else { icons::arrow_up() }))
                    .say(now);
                let choices: Vec<Choice> = std::iter::once(String::new()).chain(orders).map(Choice::Sort).collect();
                end.push(part("span", "ot-ls-hold").add(press).all(open.then(|| self.menu(live, "", &choices))).into());
            }
        }
        if self.lay == "stack" && rows.len() > 1 {
            let input = part("input", "ot-ls-fan").set("type", "checkbox").set("aria-label", "Show all");
            let label = part("span", "ot-ls-fanned").set("aria-hidden", "true").add(text("", format!("Show {}", rows.len()))).add(text("", "Show less"));
            end.push(part("label", "ot-ls-btn").add(input).add(label).add(mark(icons::chevron_down())).into());
        }
        end.extend(actions.map(Kid::Own));
        if title.is_none() && words.is_none() && end.is_empty() && start.is_none() {
            return None;
        }
        let said = (title.is_some() || words.is_some()).then(|| part("div", "ot-ls-says").all(title).all(words));
        Some(part("div", "ot-ls-top").key("top").all(start.map(Kid::Own)).all(icon).all(said).all((!end.is_empty()).then(|| part("div", "ot-ls-side").all(end))))
    }

    fn bars<N>(&self, rows: &[ListRow]) -> Option<Part<N>> {
        let live = self.live?;
        let mut out: Vec<Part<N>> = Vec::new();
        if self.p.has("search") || self.p.onsearch.is_some() {
            let input = part("input", "ot-ls-field").set("id", format!("{}-find", live.kit.id)).set("type", "search").set("form", "").set("autocomplete", "off").set("placeholder", "Search").set("aria-label", "Search this list").set("value", live.mood.find.clone());
            let wipe = (!live.mood.find.is_empty()).then(|| tool(icons::x(), "Clear search".into(), Deed::Wipe));
            out.push(part("div", "ot-ls-finder").key("finder").add(mark(icons::search())).add(input.on("input", act(Deed::Find)).on("keydown", act(Deed::FindKey))).all(wipe));
        }
        if self.p.has("filter") {
            let one = |name: &str, says: &str, count: usize| {
                let on = live.mood.only == name;
                button("ot-ls-only", act(Deed::Only(name.into()))).key(format!("only {name}")).set("aria-pressed", on.to_string()).say(says).add(part("small", "").say(count.to_string()))
            };
            let unread = rows.iter().filter(|row| row.has("unread")).count();
            let mut chips = part("div", "ot-ls-onlys").key("onlys").set("role", "group").set("aria-label", "Show only").add(one("", "All", rows.len()));
            if unread > 0 || live.mood.only == "Unread" {
                chips = chips.add(one("Unread", "Unread", unread));
            }
            out.push(chips.all(kinds(rows).into_iter().map(|(kind, count)| one(&kind, &kind, count))));
        }
        (!out.is_empty()).then(|| part("div", "ot-ls-bars").key("bars").all(out))
    }

    fn waiting<N>(&self, rows: &[ListRow]) -> Option<Part<N>> {
        let live = self.live?;
        let count = live.kit.waiting(live.mood, rows);
        (count > 0).then(|| part("div", "ot-ls-new").key("new").set("role", "status").add(button("ot-ls-btn", act(Deed::See)).set("data-kind", "main").add(mark(icons::arrow_up())).say(format!("{count} new"))))
    }

    fn bones<N>(&self, rows: &[ListRow]) -> Part<N> {
        let count = if rows.is_empty() { 4 } else { rows.len().min(8) };
        let faced = matches!(self.lay, "inbox" | "chat" | "contacts" | "music" | "feed" | "files" | "stack" | "settings") || rows.iter().any(|row| row.icon.is_some() || row.face.is_some() || row.image.is_some());
        let row = |at: usize| {
            let lead = faced.then(|| part("span", "ot-ls-bone").set("data-n", "face"));
            let words = part("div", "ot-ls-words").add(part("span", "ot-ls-bone").set("data-n", (at % 3).to_string())).add(part("span", "ot-ls-bone").set("data-n", "thin"));
            part("li", "ot-ls-row").add(part("div", "ot-ls-face").all(lead).add(words))
        };
        part("div", "ot-ls-lane").key("bones").add(part("ul", "ot-ls-list").set("role", "list").set("aria-label", "Loading").all((0..count).map(row)))
    }

    fn lists<N>(&self, extra: &mut Extra<N>, id: &str) -> Vec<Part<N>> {
        let p = self.p;
        let kids = std::mem::take(&mut extra.kids);
        let total: usize = self.lanes.iter().map(|lane| lane.rows.len()).sum();
        let ghosts: &[Ghost] = self.live.map_or(&[], |live| &live.mood.ghosts);
        if total == 0 && kids.is_empty() && ghosts.is_empty() && self.lay != "board" {
            let narrowed = self.live.is_some_and(|live| !live.mood.find.trim().is_empty() || !live.mood.only.is_empty());
            let clear = narrowed.then(|| button("ot-ls-btn", act(Deed::Wipe)).say("Show everything"));
            let why = if narrowed { Some("Nothing matches".to_string()) } else { p.empty.clone() };
            return why.map(|why| part("div", "ot-ls-empty").key("empty").add(mark(if narrowed { icons::search() } else { icons::inbox() })).add(part("p", "").say(why)).all(clear)).into_iter().collect();
        }
        let ordered = NUMBERS.contains(&self.mark.as_str()) || self.mark == "rank";
        let tag = if ordered { "ol" } else { "ul" };
        let most = self.live.map_or(usize::MAX, |live| live.kit.most(live.mood));
        let folded = self.live.is_none().then_some(p.more).flatten().map_or(usize::MAX, |more| more.get().max(1.0) as usize);
        let mut seen = 0;
        let mut kids = Some(kids);
        let last = self.lanes.len().saturating_sub(1);
        let mut out = Vec::new();
        let none = [Lane { name: None, rows: Vec::new() }];
        let lanes = if self.lanes.is_empty() { &none[..] } else { self.lanes };
        for (lane, one) in lanes.iter().enumerate() {
            let label = one.name.clone().or_else(|| p.label.clone()).or_else(|| p.title.clone());
            let mut list = part(tag, "ot-ls-list").set("role", "list").put("aria-label", label);
            let mut fades = ghosts.iter().filter(|ghost| ghost.lane == lane).peekable();
            let many = one.rows.len();
            for (at, row) in one.rows.iter().enumerate() {
                while let Some(ghost) = fades.next_if(|ghost| ghost.at <= at) {
                    list = list.add(self.ghost(ghost, extra));
                }
                if seen < most {
                    list = list.add(self.row(row, (lane, at), &[], seen >= folded, extra));
                }
                seen += 1;
            }
            list = list.all(fades.map(|ghost| self.ghost(ghost, extra)).collect::<Vec<_>>());
            if lane == last {
                list = list.all(kids.take().unwrap_or_default().into_iter().enumerate().map(|(at, kid)| {
                    let face = part("div", "ot-ls-face").all(self.marker(&ListRow::default(), many + at, &[])).add(part("div", "ot-ls-words").add(Kid::Own(kid)));
                    part("li", crate::tw("ot-ls-row", p.item_class.as_deref())).add(face)
                }));
            }
            if self.lay == "marquee" {
                let twin = part(tag, "ot-ls-list").key("twin").set("aria-hidden", "true").set("inert", "").all(one.rows.iter().enumerate().map(|(at, row)| self.row(row, (lane, at), &[], false, &mut Extra { kids: Vec::new(), actions: None, footer: None, start: None, puts: Vec::new(), names: Vec::new(), foot: Vec::new() })).collect::<Vec<_>>());
                out.push(part("div", "ot-ls-lane").key(format!("lane{lane}")).add(part("div", "ot-ls-belt").add(list).add(twin)));
                continue;
            }
            let grabbed = self.live.is_some_and(|live| live.mood.grab.is_some());
            let note = one.name.as_ref().and_then(|name| p.notes.iter().flat_map(|notes| &notes.0).find(|(known, note)| known == name && !note.is_empty())).map(|(_, note)| part("p", "ot-ls-notes").say(note.clone()));
            let spot = format!("{id}-{}", short_hash(one.name.as_deref().unwrap_or_default()));
            let section = match &one.name {
                None => part("div", "ot-ls-lane").add(list),
                Some(name) if p.has("fold") => {
                    let head = part("summary", "ot-ls-group").add(text("", name.clone())).add(text("ot-ls-small", many.to_string())).add(mark(icons::chevron_down()));
                    part("details", "ot-ls-lane").set("open", "").add(head).add(list).all(note)
                }
                Some(name) => {
                    let count = matches!(self.lay, "board").then(|| text("ot-ls-small", many.to_string()));
                    let head = part(heading(p.level, u8::from(p.title.is_some())), "ot-ls-group").put("id", (self.lay == "contacts").then_some(spot)).add(text("", name.clone())).all(count);
                    let head = if grabbed { head.on("pointerover", act(Deed::Over(lane, 0))) } else { head };
                    part("div", "ot-ls-lane").add(head).add(list).all(note)
                }
            };
            let tail = grabbed && self.lay == "board";
            let section = if tail { section.on("pointerover", act(Deed::Over(lane, many))) } else { section };
            let aimed = self.live.and_then(|live| live.mood.grab.as_ref()).and_then(|grab| grab.to).is_some_and(|(aim, _)| aim == lane);
            out.push(section.key(format!("lane {}", one.name.as_deref().unwrap_or_default())).when(aimed && self.lay == "board", "data-aim", ""));
        }
        let rail = (self.lay == "contacts" && self.lanes.len() > 4).then(|| {
            let letters = self.lanes.iter().filter_map(|lane| lane.name.as_ref()).map(|name| {
                let spot = format!("{id}-{}", short_hash(name));
                let letter = if self.live.is_some() && p.tall.is_some() {
                    button("", act(Deed::Letter(spot)))
                } else {
                    part("a", "").set("href", format!("#{spot}"))
                };
                letter.set("aria-label", format!("Go to {name}")).say(name.chars().take(1).collect::<String>())
            });
            part("nav", "ot-ls-letters").key("letters").set("aria-label", "Letters").add(part("div", "").all(letters))
        });
        let mut done = vec![part("div", "ot-ls-lanes").key("lanes").all(rail).all(out)];
        if seen > folded {
            let input = part("input", "ot-ls-all").set("type", "checkbox").set("aria-label", "Show all items");
            let words = part("span", "ot-ls-less").set("aria-hidden", "true").add(text("", format!("Show {} more", seen - folded))).add(text("", "Show less"));
            done.push(part("label", "ot-ls-next").key("all").add(input).add(words).add(mark(icons::chevron_down())));
        }
        done
    }

    fn ghost<N>(&self, ghost: &Ghost, extra: &mut Extra<N>) -> Part<N> {
        let side = match ghost.side {
            Some(Side::Left) => "left",
            Some(Side::Right) => "right",
            None => "fade",
        };
        self.row(&ghost.row, (usize::MAX, 0), &[], false, extra).set("data-out", side).set("inert", "").set("aria-hidden", "true")
    }

    fn marker<N>(&self, row: &ListRow, at: usize, path: &[usize]) -> Option<Part<N>> {
        let class = crate::tw("ot-ls-mark", self.p.mark_class.as_deref());
        let made = |kind: &str| part("span", class.clone()).set("data-mark", kind).set("aria-hidden", "true");
        let place = at + 1;
        if let Some(icon) = self.p.icon.clone().filter(|_| self.p.title.is_none()) {
            return Some(made("own").add(Kid::from(icon)));
        }
        let name = self.mark.as_str();
        Some(match name {
            "" | "none" => return None,
            "dot" | "ring" => made(name),
            "check" | "tick" => made("check").add(Kid::Draw(TICK.into())),
            "rank" => made("rank").put("data-medal", (place < 4).then(|| place.to_string())).say(place.to_string()),
            _ if self.lay == "steps" && row.has("done") => made("circled").when(true, "data-done", "").add(Kid::Draw(TICK.into())),
            "1.1" => {
                let path: Vec<String> = path.iter().chain([&place]).map(ToString::to_string).collect();
                made("number").say(path.join("."))
            }
            "circled" | "gradient" | "outlined" => made(name).say(place.to_string()),
            _ if NUMBERS.contains(&name) => made(if self.lay == "steps" || self.p.has("numbered") { "circled" } else { "number" }).say(numeral(name, place) + if self.lay == "steps" || self.p.has("numbered") || name == "01" { "" } else { "." }),
            _ => match DRAWN.iter().find(|(known, ..)| *known == name) {
                Some((_, path, solid)) => made(if name == "cross" { "cross" } else { "drawn" }).add(Kid::Draw(format!(
                    "<svg viewBox=\"0 0 16 16\" {} aria-hidden=\"true\"><path d=\"{path}\"/></svg>",
                    if *solid { "fill=\"currentColor\"" } else { "fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.1\" stroke-linecap=\"round\" stroke-linejoin=\"round\"" }
                ))),
                None => made("own").say(name),
            },
        })
    }

    fn lead<N>(&self, row: &ListRow) -> Option<Part<N>> {
        let playing = row.has("playing").then(|| part("span", "ot-ls-eq").set("role", "img").set("aria-label", "Playing").all((0..3).map(|_| part("i", ""))));
        if let Some(src) = &row.image {
            let back = sign("ot-ls-i", if self.lay == "music" { icons::disc_3() } else { icons::image() });
            return Some(part("span", "ot-ls-pic").add(back).add(part("img", "").set("src", src.clone()).set("alt", "").set("loading", "lazy").set("draggable", "false")).all(playing));
        }
        if let Some(src) = &row.face {
            let size = if matches!(self.lay, "inbox" | "chat" | "feed" | "contacts" | "stack" | "cards" | "ranking") { Size::Md } else { Size::Sm };
            let mut face: Avatar<N> = Avatar { look: Look { size, ..Look::default() }, name: Some(row.title.clone()), src: (!src.is_empty()).then(|| src.clone()), ..Avatar::default() };
            let live = row.has("online").then(|| part("i", "ot-ls-online").set("role", "img").set("aria-label", "Online"));
            return Some(part("span", "ot-ls-who").add(part("span", "").set("aria-hidden", "true").add(face.view())).all(live));
        }
        if let Some(icon) = row.icon.clone() {
            return Some(part("span", "ot-ls-icon").put("data-hue", row.color.map(|color| hue(color).into())).set("aria-hidden", "true").add(Kid::from(icon)));
        }
        if self.lay == "files" {
            let (icon, color) = filed(&row.title, !row.inside.is_empty());
            return Some(part("span", "ot-ls-icon").set("data-hue", hue(row.color.unwrap_or(color))).set("aria-hidden", "true").add(Kid::from(Visual::from(icon))));
        }
        playing
    }

    fn name<N>(&self, row: &ListRow) -> Part<N> {
        let words = part("span", "ot-ls-ink").all(lit(&row.title, self.find));
        let Some(live) = self.live else {
            return match &row.href {
                Some(href) => self.linked(row, href).add(words),
                None => part("span", "ot-ls-name").add(words),
            };
        };
        let (kit, spot) = (live.kit, live.kit.spot(&row.id));
        if let Some((_, draft)) = live.mood.edit.as_ref().filter(|(id, _)| *id == row.id) {
            return part("input", "ot-ls-in").key(format!("{}-in", row.id)).set("id", format!("{spot}-in")).set("type", "text").set("form", "").set("autocomplete", "off").set("aria-label", format!("New text for {}", row.title)).set("value", draft.clone())
                .on("input", act(Deed::Type)).on("keydown", act(Deed::TypeKey(row.id.clone()))).on("focusout", act(Deed::Leave(row.id.clone())));
        }
        let key = act(Deed::Key(row.id.clone()));
        if let Some(href) = &row.href {
            return self.linked(row, href).set("id", spot).on("click", act(Deed::Press(row.id.clone()))).on("keydown", key).add(words);
        }
        if kit.p.onopen.is_some() {
            return button("ot-ls-name ot-ls-go", act(Deed::Press(row.id.clone()))).set("id", spot).on("keydown", key).add(words);
        }
        if kit.edits() && !row.has("locked") {
            let press = button("ot-ls-name ot-ls-press", act(Deed::Open(row.id.clone()))).set("title", "Click to change");
            return if kit.ticks() || kit.picks() { press.set("aria-label", format!("Change {}", row.title)).on("keydown", key).add(words) } else { press.set("id", spot).on("keydown", key).add(words) };
        }
        part("span", "ot-ls-name").add(words)
    }

    fn linked<N>(&self, row: &ListRow, href: &str) -> Part<N> {
        let out = href.starts_with("http");
        let here = self.p.current.as_deref().is_some_and(|now| now == row.id || now == row.title || now == href);
        part("a", "ot-ls-name ot-ls-go").set("href", href).when(here, "aria-current", if self.lay == "toc" { "location" } else { "page" }).when(out, "target", "_blank").when(out, "rel", "noopener noreferrer")
    }

    fn control<N>(&self, row: &ListRow) -> Vec<Part<N>> {
        let Some(live) = self.live else {
            return if self.lay == "checklist" { vec![part("span", "ot-ls-box").when(row.has("done"), "data-on", "").set("aria-hidden", "true").add(Kid::Draw(TICK.into()))] } else { Vec::new() };
        };
        let (kit, spot) = (live.kit, live.kit.spot(&row.id));
        let mut out = Vec::new();
        let opens = kit.opens(row);
        let key = || act(Deed::Key(row.id.clone()));
        let free = !(opens || kit.edits());
        if kit.ticks() {
            let on = row.has("done");
            let some = !on && row.inside.iter().any(|inner| inner.has("done"));
            let box_id = if opens { format!("{spot}-tick") } else { spot.clone() };
            out.push(button("ot-ls-box", act(Deed::Tick(row.id.clone()))).set("id", box_id).set("role", "checkbox").set("aria-checked", if some { "mixed".to_string() } else { on.to_string() }).set("aria-label", row.title.clone()).when(on, "data-on", "").when(some, "data-some", "").when(free, "data-wide", "").when(row.has("locked"), "aria-disabled", "true").on("keydown", key()).add(Kid::Draw(TICK.into())));
        }
        if kit.picks() {
            let on = self.picked.contains(&row.id);
            let own = !opens && !kit.ticks();
            let press = button(if kit.many() { "ot-ls-pick" } else { "ot-ls-pick ot-ls-one" }, act(Deed::Pick(row.id.clone()))).set("id", if own { spot } else { format!("{spot}-pick") }).set("aria-label", format!("Choose {}", row.title)).when(on, "data-on", "").when(free && own, "data-wide", "").on("keydown", key()).add(Kid::Draw(TICK.into()));
            out.push(if kit.many() { press.set("role", "checkbox").set("aria-checked", on.to_string()) } else { press.set("aria-pressed", on.to_string()) });
        }
        out
    }

    fn end<N>(&self, row: &ListRow) -> Option<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        if let Some(was) = row.was {
            let now = self.lanes.iter().find_map(|lane| lane.rows.iter().position(|one| one.id == row.id)).map_or(was, |at| at as u32 + 1);
            let (way, says) = match was.cmp(&now) {
                std::cmp::Ordering::Greater => ("up", format!("Up {}", was - now)),
                std::cmp::Ordering::Less => ("down", format!("Down {}", now - was)),
                std::cmp::Ordering::Equal => ("same", "No change".into()),
            };
            let by = if way == "same" { "\u{2013}".to_string() } else { was.abs_diff(now).to_string() };
            out.push(part("span", "ot-ls-way").set("data-way", way).set("role", "img").set("aria-label", says).say(by));
        }
        out.extend(row.rating.map(stars));
        if let Some((amount, code)) = &row.amount {
            let code = Some(code.trim()).filter(|code| !code.is_empty());
            let mut format = Format::new(code.map(|_| "money"), code, self.p.locale.as_deref());
            if let Some((_, cents)) = &format.coin {
                format.decimals = Some(*cents);
            }
            out.push(text("ot-ls-amount", format.write(*amount)));
        }
        out.extend(row.value.clone().map(|value| part("span", "ot-ls-value").all(lit(&value, self.find))));
        if !matches!(self.lay, "inbox" | "feed" | "chat" | "stack") {
            out.extend(row.time.clone().map(|time| text("ot-ls-time", time)));
        }
        out.extend(row.count.filter(|count| *count > 0).map(|count| {
            let told = if row.has("unread") { format!("{count} unread") } else { count.to_string() };
            part("span", "ot-ls-count").when(row.has("unread"), "data-unread", "").add(part("span", "").set("aria-hidden", "true").say(if count > 999 { "999+".to_string() } else { count.to_string() })).add(text("sr-only", told))
        }));
        if row.has("locked") {
            out.push(part("span", "ot-ls-lock").set("role", "img").set("aria-label", "Locked").add(mark(icons::lock())));
        }
        if let Some(on) = row.switch {
            out.push(match self.live {
                Some(live) => button("ot-ls-switch", act(Deed::Switch(row.id.clone()))).set("id", format!("{}-switch", live.kit.spot(&row.id))).set("role", "switch").set("aria-checked", on.to_string()).set("aria-label", row.title.clone()).when(row.has("locked"), "aria-disabled", "true").when(!live.kit.has_main(row), "data-wide", "").add(part("span", "").set("aria-hidden", "true")),
                None => part("span", "ot-ls-switch").when(on, "data-on", "").set("role", "img").set("aria-label", if on { "On" } else { "Off" }).add(part("span", "")),
            });
        }
        (!out.is_empty()).then(|| part("div", "ot-ls-end").all(out))
    }

    fn tools<N>(&self, row: &ListRow) -> Option<Part<N>> {
        let live = self.live?;
        let (kit, mood) = (live.kit, live.mood);
        let spot = kit.spot(&row.id);
        let choices = kit.choices(mood, row);
        let mut out: Vec<Part<N>> = Vec::new();
        if !row.has("locked") {
            let quick = kit.swipes(row, Side::Left).into_iter().chain(kit.swipes(row, Side::Right)).filter(|act| act.name != "Delete");
            for one in quick {
                let on = one.flips.as_deref().map(|word| row.has(word));
                let icon = one.icon.clone().unwrap_or_else(|| icons::circle().into());
                out.push(button("ot-ls-tool", act(Deed::Do(row.id.clone(), one.name.clone()))).set("aria-label", format!("{} {}", one.name, row.title)).set("title", one.name.clone()).put("aria-pressed", on.map(|on| on.to_string())).set("data-quick", "").add(sign("ot-ls-i", icon)));
            }
            if kit.deletes() {
                out.push(tool(icons::trash(), format!("Delete {}", row.title), Deed::Remove(row.id.clone())).set("data-kind", "bad").when(!choices.is_empty() || kit.slides(row), "data-quick", "").when(choices.is_empty(), "id", &format!("{spot}-tool")));
            }
        }
        if !choices.is_empty() {
            let open = mood.menu.as_ref() == Some(&row.id);
            let more = tool(icons::ellipsis(), format!("More for {}", row.title), Deed::Menu(row.id.clone())).set("id", format!("{spot}-tool")).set("aria-haspopup", "menu").set("aria-expanded", open.to_string());
            out.push(part("span", "ot-ls-hold").when(open, "data-open", "").add(more).all(open.then(|| self.menu(live, &row.id, &choices))));
        }
        (!out.is_empty()).then(|| part("div", "ot-ls-tools").all(out))
    }

    fn menu<N>(&self, live: &Live, id: &str, choices: &[Choice]) -> Part<N> {
        let count = choices.len();
        let row = self.lanes.iter().flat_map(|lane| flat(&lane.rows)).find(|row| row.id == id);
        let items = choices.iter().enumerate().map(|(at, one)| {
            let (says, icon, deed, bad) = match one {
                Choice::Own(own) => (own.name.clone(), own.icon.clone(), Deed::Do(id.into(), own.name.clone()), own.color == Some(Color::Red)),
                Choice::Edit => ("Change".into(), Some(icons::pencil().into()), Deed::Edit(id.into()), false),
                Choice::Up => ("Move up".into(), Some(icons::arrow_up().into()), Deed::Move(id.into(), true), false),
                Choice::Down => ("Move down".into(), Some(icons::arrow_down().into()), Deed::Move(id.into(), false), false),
                Choice::Delete => ("Delete".into(), Some(icons::trash().into()), Deed::Remove(id.into()), true),
                Choice::Sort(by) => (if by.is_empty() { "Own order".into() } else { by.clone() }, None, Deed::Sort(by.clone()), false),
            };
            let now = matches!(one, Choice::Sort(by) if *by == live.mood.sort);
            let on = matches!(one, Choice::Own(own) if own.flips.as_deref().is_some_and(|word| row.is_some_and(|row| row.has(word))));
            button("ot-ls-item", act(deed)).key(format!("item{at}")).set("id", format!("{}-menu-{at}", live.kit.id)).set("role", "menuitem").set("value", at.to_string()).set("tabindex", "-1").when(bad, "data-kind", "bad")
                .on("keydown", act(Deed::MenuKey(id.into(), count))).all(icon.map(|icon| sign("ot-ls-i", icon))).add(text("", says)).all((now || on).then(|| Kid::Draw(TICK.into())))
        });
        part("div", "ot-ls-menu").set("role", "menu").set("aria-label", row.map_or_else(|| "Sort by".to_string(), |row| row.title.clone())).all(items)
    }

    fn under<N>(&self, live: &Live, row: &ListRow, side: Side) -> Option<Part<N>> {
        let acts = live.kit.swipes(row, side);
        if acts.is_empty() {
            return None;
        }
        let pull = if live.mood.hold.as_ref().is_some_and(|(id, ..)| *id == row.id) { live.mood.pull } else { 0.0 };
        let far = pull.abs() > acts.len() as f64 * STEP + 96.0;
        let first = full(side, &acts).map(|one| one.name.clone());
        let item = |one: &RowAct| {
            let deed = if one.name == "Delete" { Deed::Remove(row.id.clone()) } else { Deed::Do(row.id.clone(), one.name.clone()) };
            let flipped = one.flips.as_deref().is_some_and(|word| row.has(word));
            button("ot-ls-act", act(deed)).set("tabindex", "-1").set("data-hue", hue(one.color.unwrap_or(Color::Slate))).when(far && first.as_ref() == Some(&one.name), "data-far", "").all(one.icon.clone().map(|icon| sign("ot-ls-i", icon))).add(text("", if flipped { turned(&one.name) } else { one.name.clone() }))
        };
        Some(part("div", "ot-ls-under").set("data-side", if side == Side::Left { "left" } else { "right" }).when(far, "data-far", "").set("aria-hidden", "true").all(acts.iter().map(item)))
    }

    fn row<N>(&self, row: &ListRow, spot: (usize, usize), path: &[usize], late: bool, extra: &mut Extra<N>) -> Part<N> {
        let p = self.p;
        let (lane, at) = spot;
        let top = path.is_empty() && lane != usize::MAX;
        let slot = extra.names.iter().position(|name| *name == row.id || *name == row.title).and_then(|at| extra.puts.get_mut(at)).and_then(Option::take);
        let inner: Vec<Part<N>> = {
            let mut deeper = path.to_vec();
            deeper.push(at + 1);
            row.inside.iter().enumerate().map(|(at, inner)| self.row(inner, (lane, at), &deeper, false, extra)).collect()
        };
        let nested = !inner.is_empty();
        let open = !p.has("fold") || self.live.map_or(row.has("open"), |live| super::live::open(row, &live.mood.folds));
        let light_fold = nested && p.has("fold") && self.live.is_none();
        let controls = self.control(row);
        let mut line = part("div", "ot-ls-line").add(self.name(row));
        line = line.all(row.badge.clone().map(|badge| chip("", row.color, "").set("data-badge", "").say(badge)));
        if row.has("pinned") {
            line = line.add(part("span", "ot-ls-pin").set("role", "img").set("aria-label", "Pinned").add(mark(Visual::Svg(TACK.into()))));
        }
        if row.has("muted") && matches!(self.lay, "chat" | "inbox") {
            line = line.add(part("span", "ot-ls-pin").set("role", "img").set("aria-label", "Muted").add(mark(icons::bell_off())));
        }
        if matches!(self.lay, "inbox" | "feed" | "chat" | "stack") {
            line = line.all(row.time.clone().map(|time| text("ot-ls-time", time)));
        }
        let mut words = part("div", "ot-ls-words").add(line);
        words = words.all(row.text.as_ref().map(|says| part("div", "ot-ls-text").all(lit(says, self.find)))).all(row.note.as_ref().map(|says| part("div", "ot-ls-note").all(lit(says, self.find))));
        let told = row.status.as_deref().filter(|_| p.group_by.as_deref() != Some("status"));
        if told.is_some() || !row.tags.is_empty() {
            words = words.add(part("div", "ot-ls-tags").all(told.map(status)).all(row.tags.iter().map(|tag| chip(tag, Some(Color::from_text(tag)), self.find))));
        }
        words = words.all(row.progress.map(bar)).all(slot.map(|node| part("div", "ot-ls-slot").add(Kid::Own(node))));
        let mut face = part("div", "ot-ls-face");
        if let Some(live) = self.live.filter(|live| top && live.kit.sorts(live.mood) && !row.has("fixed")) {
            let held = live.mood.grab.as_ref().is_some_and(|grab| grab.id == row.id);
            let grip = part("button", "ot-ls-grip").key(if held { "held" } else { "grip" }).set("type", "button").set("id", format!("{}-grip", live.kit.spot(&row.id))).set("aria-label", format!("Move {}, use the arrow keys", row.title))
                .on("pointerdown", act(Deed::Grab(row.id.clone()))).on("keydown", act(Deed::Shift(row.id.clone()))).add(mark(icons::grip_vertical()));
            face = face.add(grip);
        }
        let marked = self.marker(row, at, path);
        face = face.all(marked).all(controls).all(self.lead(row)).add(words).all(self.end(row)).all(self.tools(row));
        if nested && p.has("fold") {
            face = face.add(match self.live {
                Some(_) => tool(icons::chevron_right(), if open { format!("Close {}", row.title) } else { format!("Open {}", row.title) }, Deed::Fold(row.id.clone())).set("aria-expanded", open.to_string()).set("data-chev", ""),
                None => part("span", "ot-ls-chev").set("data-chev", "").set("aria-hidden", "true").add(mark(icons::chevron_right())),
            });
        } else if row.has("opens") || (matches!(self.lay, "settings" | "menu") && row.href.is_some() && self.lay == "settings") {
            face = face.add(part("span", "ot-ls-chev").set("aria-hidden", "true").add(mark(icons::chevron_right())));
        }
        let ordered = NUMBERS.contains(&self.mark.as_str());
        let below = nested.then(|| part(if ordered { "ol" } else { "ul" }, "ot-ls-list ot-ls-sub-list").key("inside").set("role", "list").when(!open && self.live.is_some(), "hidden", "").all(inner));
        let picked = self.picked.contains(&row.id);
        let far = path.is_empty() && self.lanes.iter().map(|lane| lane.rows.len()).sum::<usize>() > 200 && self.live.map_or(true, |live| live.mood.grab.is_none());
        let mut made = part("li", crate::tw("ot-ls-row", p.item_class.as_deref()))
            .key(row.id.clone())
            .when(late, "data-late", "")
            .when(far, "data-far", "")
            .when(row.has("done"), "data-done", "")
            .when(row.has("unread"), "data-unread", "")
            .when(row.has("muted"), "data-muted", "")
            .when(row.has("strong"), "data-strong", "")
            .when(row.has("wide"), "data-span", "")
            .when(row.has("playing"), "data-playing", "")
            .when(picked, "data-picked", "")
            .put("data-tone", row.color.filter(|_| matches!(self.lay, "stack" | "cards" | "board" | "bento")).map(|color| hue(color).into()));
        if top {
            if let Some(track) = &p.track {
                let flow = track.borrow();
                let wave = if flow.wave % 2 == 0 { "a" } else { "b" };
                if let Some((_, by)) = flow.moves.iter().find(|(id, _)| *id == row.id) {
                    made = made.set("data-by", by.to_string()).set("data-wave", wave);
                }
                if flow.fresh.contains(&row.id) {
                    made = made.set("data-in", wave);
                }
            }
        }
        if let Some(live) = self.live {
            made = self.handles(live, made, row, spot, top);
            if top && live.kit.slides(row) {
                made = made.all(self.under(live, row, Side::Left)).all(self.under(live, row, Side::Right));
            }
        }
        if light_fold {
            return made.add(part("details", "ot-ls-fold").when(row.has("open"), "open", "").add(part("summary", "").add(face)).all(below));
        }
        made.add(face).all(below)
    }

    fn handles<N>(&self, live: &Live, mut made: Part<N>, row: &ListRow, spot: (usize, usize), top: bool) -> Part<N> {
        let mood = live.mood;
        if !live.kit.choices(mood, row).is_empty() {
            made = made.on("contextmenu", act(Deed::Menu(row.id.clone())));
        }
        if !top {
            return made;
        }
        if live.kit.slides(row) && mood.grab.is_none() && mood.edit.is_none() {
            let held = mood.hold.as_ref().is_some_and(|(id, ..)| *id == row.id);
            let swung = mood.swung.as_ref().filter(|(id, _)| *id == row.id).map(|(_, side)| if *side == Side::Left { "left" } else { "right" });
            made = made.set("data-swipes", "").on("pointerdown", act(Deed::Hold(row.id.clone()))).put("data-swung", swung.map(Into::into));
            if held {
                made = made.set("data-press", "").on("pointermove", act(Deed::Pull(row.id.clone()))).on("pointerup", act(Deed::Let(row.id.clone()))).on("pointercancel", act(Deed::Quit));
                if mood.pull != 0.0 {
                    made = made.set("data-pull", if mood.pull > 0.0 { "left" } else { "right" });
                }
            }
        }
        if mood.land.as_ref().is_some_and(|(id, ..)| *id == row.id) {
            made = made.set("data-land", "");
        }
        if let Some(grab) = &mood.grab {
            made = made.on("pointerover", act(Deed::Over(spot.0, spot.1)));
            if grab.id == row.id {
                made = made.set("data-held", "").add(part("i", "ot-ls-edge").key("edge").set("aria-hidden", "true").on("pointerover", act(Deed::Edge)).on("pointermove", act(Deed::Edge)));
            } else if let Some(by) = shift(self.lanes, &grab.id, grab.to, spot) {
                made = made.set("data-shift", by.to_string());
            }
        }
        made
    }

    fn now(&self, live: &Live) -> String {
        let me = format!(".ot-ls-{}", live.kit.uid);
        let mood = live.mood;
        let mut css = String::new();
        if mood.pull != 0.0 {
            css.push_str(&format!("{me} [data-pull]{{--ls-pull:{}px}}", mood.pull));
        }
        if let Some((_, (aside, by), steps, _)) = &mood.land {
            css.push_str(&format!("{me} [data-land]{{--ls-aside:{aside}px;--ls-land:calc({by}px - {steps}*(100% + var(--ls-gap)))}}"));
        }
        if let Some((id, side)) = &mood.swung {
            let count = self.lanes.iter().flat_map(|lane| &lane.rows).find(|row| row.id == *id).map_or(0, |row| live.kit.swipes(row, *side).len());
            css.push_str(&format!("{me} [data-swung]{{--ls-pull:{}px}}", count as f64 * STEP * if *side == Side::Left { 1.0 } else { -1.0 }));
        }
        if let Some(grab) = &mood.grab {
            css.push_str(&format!("{me}{{--ls-drag:{}px;--ls-aside:{}px", grab.by, grab.aside));
            if let Some(tall) = grab.tall {
                css.push_str(&format!(";--ls-tall:{tall:.1}px"));
            }
            css.push('}');
        }
        css
    }

    fn adder<N>(&self) -> Option<Part<N>> {
        let live = self.live.filter(|live| live.kit.adds())?;
        let says = self.p.add.clone().unwrap_or_else(|| "Add an item".into());
        let input = part("input", "ot-ls-field").set("id", format!("{}-add", live.kit.id)).set("type", "text").set("form", "").set("autocomplete", "off").set("placeholder", says.clone()).set("aria-label", says).set("value", live.mood.draft.clone());
        let ready = !live.mood.draft.trim().is_empty();
        let press = ready.then(|| button("ot-ls-btn", act(Deed::Add)).set("data-kind", "main").say("Add"));
        Some(part("div", "ot-ls-adder").key("adder").add(mark(icons::plus())).add(input.on("input", act(Deed::Draft)).on("keydown", act(Deed::DraftKey))).all(press))
    }

    fn more<N>(&self, rows: &[ListRow]) -> Option<Part<N>> {
        let hidden = self.live.map_or(0, |live| self.lanes.iter().map(|lane| lane.rows.len()).sum::<usize>().saturating_sub(live.kit.most(live.mood)));
        if hidden == 0 && self.p.onmore.is_none() {
            return None;
        }
        if self.p.has("endless") {
            let sight = part("span", "ot-ls-sight").key(format!("sight{}-{hidden}", rows.len())).set("aria-hidden", "true").on("animationstart", act(Deed::Near));
            return Some(part("div", "ot-ls-wait").key("wait").add(sight).add(part("span", "ot-ls-spin").set("aria-hidden", "true")).add(button("ot-ls-btn", act(Deed::More)).set("data-kind", "text").say("Load more")));
        }
        let step = self.p.more.or(self.p.page_size).map_or(hidden, |more| (more.get().max(1.0) as usize).min(hidden));
        let says = if hidden == 0 { "Load more".to_string() } else if step < hidden { format!("Show {step} more of {hidden}") } else { format!("Show {hidden} more") };
        Some(button("ot-ls-next", act(Deed::More)).key("more").add(text("", says)).add(mark(icons::chevron_down())))
    }

    fn bulk<N>(&self, live: &Live) -> Option<Part<N>> {
        let count = self.picked.len();
        if count == 0 || !live.kit.many() {
            return None;
        }
        let acts = live.kit.bulk().into_iter().map(|one| button("ot-ls-btn", act(Deed::Bulk(one.name.clone()))).all(one.icon.map(|icon| sign("ot-ls-i", icon))).add(text("", one.name)));
        let gone = live.kit.deletes().then(|| button("ot-ls-btn", act(Deed::BulkRemove)).set("data-kind", "bad").add(mark(icons::trash())).add(text("", "Delete")));
        let all = button("ot-ls-btn", act(Deed::All)).set("data-kind", "text").say("All");
        let none = tool(icons::x(), "Choose none".into(), Deed::Nothing);
        Some(part("div", "ot-ls-bulk").key("bulk").set("role", "group").set("aria-label", "Do with the chosen").add(text("ot-ls-tell", format!("{count} chosen"))).add(all).all(acts.collect::<Vec<_>>()).all(gone).add(none))
    }

    fn regret<N>(&self, live: &Live) -> Option<Part<N>> {
        let undo = live.mood.undo.as_ref()?;
        let left = "<svg viewBox=\"0 0 20 20\" aria-hidden=\"true\"><circle cx=\"10\" cy=\"10\" r=\"7.500\"/></svg>";
        let press = button("ot-ls-btn", act(Deed::Undo)).set("id", format!("{}-undo", live.kit.id)).set("data-kind", "text").add(Kid::Draw(left.into())).say("Undo");
        Some(part("div", "ot-ls-undo").key(format!("undo{}", undo.mark)).add(text("ot-ls-tell", undo.text.clone())).add(press))
    }

    fn party<N>(&self, live: &Live) -> Option<Part<N>> {
        live.mood.party.map(|mark| part("div", "ot-ls-party").key(format!("party{mark}")).set("aria-hidden", "true").all((0..18).map(|_| part("i", ""))))
    }

    fn sent<N>(&self, live: &Live, rows: &[ListRow]) -> Vec<Part<N>> {
        let Some(name) = &self.p.name else { return Vec::new() };
        let sent: Vec<String> = if live.kit.picks() {
            self.picked.clone()
        } else if live.kit.ticks() {
            flat(rows).into_iter().filter(|row| row.has("done")).map(|row| row.id.clone()).collect()
        } else {
            rows.iter().map(|row| row.id.clone()).collect()
        };
        sent.into_iter().map(|value| part("input", "").key(format!("sent {value}")).set("type", "hidden").set("name", name.clone()).set("value", value)).collect()
    }
}

pub fn shift(lanes: &[Lane], id: &str, to: Option<(usize, usize)>, spot: (usize, usize)) -> Option<i8> {
    let (lane, at) = super::live::spot_in(lanes, id)?;
    let (aim, place) = to?;
    if aim == lane {
        if spot.0 != lane {
            return None;
        }
        let place = place.min(lanes.get(lane)?.rows.len().saturating_sub(1));
        return if spot.1 > at && spot.1 <= place { Some(-1) } else if spot.1 < at && spot.1 >= place { Some(1) } else { None };
    }
    if spot.0 == lane && spot.1 > at {
        Some(-1)
    } else if spot.0 == aim && spot.1 >= place {
        Some(1)
    } else {
        None
    }
}

pub fn turned(name: &str) -> String {
    match name {
        "Unread" => "Read".into(),
        "Pin" | "Mute" | "Flag" | "Save" => format!("Un{}", name.to_lowercase()),
        _ => format!("Not {}", name.to_lowercase()),
    }
}

fn filed(name: &str, folder: bool) -> (icons::Icon, Color) {
    if folder || !name.contains('.') {
        return (icons::folder(), Color::Blue);
    }
    match name.rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "avif" | "webp" | "svg" | "heic" => (icons::image(), Color::Emerald),
        "mp4" | "mov" | "webm" => (icons::video(), Color::Rose),
        "mp3" | "wav" | "m4a" | "flac" => (icons::file_music(), Color::Fuchsia),
        "zip" | "gz" | "tar" | "rar" => (icons::file_archive(), Color::Amber),
        "rs" | "js" | "ts" | "py" | "html" | "css" | "json" | "toml" => (icons::file_code(), Color::Orange),
        "pdf" => (icons::file_text(), Color::Red),
        "xlsx" | "csv" | "numbers" => (icons::file_text(), Color::Green),
        "doc" | "docx" | "md" | "txt" | "pages" => (icons::file_text(), Color::Sky),
        _ => (icons::file(), Color::Slate),
    }
}
