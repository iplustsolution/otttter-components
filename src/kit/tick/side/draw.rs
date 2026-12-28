use super::item::{SideAct, SideItem, SideKind};
use super::live::{Deed, Mood};
use super::plan::Kit;
use super::words::{backward, SideWord};
use crate::kit::drawer::harmless;
use crate::kit::many_css::hue;
use crate::kit::menu::plan::fold;
use crate::kit::tick::side_css::{sheet, Wants};
use crate::kit::tick::{part, Act, Kid, Part};
use crate::kit::{cx, initials};
use crate::{icons, Visual};

pub struct Seats<N> {
    pub kids: Vec<N>,
    pub head: Option<N>,
    pub foot: Option<N>,
}

struct Pop<'a> {
    tail: &'static str,
    name: &'a str,
    rows: &'a [SideItem],
    chosen: Option<usize>,
    deed: fn(usize) -> Deed,
}

fn sign<N>(class: &'static str, visual: impl Into<Visual>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(Kid::from(visual.into()))
}

fn quiet<N>(text: impl Into<String>) -> Part<N> {
    part("span", "ot-sb-sr").say(text)
}

fn marked(name: &str, asked: &str) -> Option<(usize, usize)> {
    let first = fold(asked).split_whitespace().next()?.to_string();
    let letters: Vec<String> = name.chars().map(|c| fold(&c.to_string())).collect();
    (0..letters.len()).find_map(|from| {
        let mut left = first.as_str();
        for (at, letter) in letters.iter().enumerate().skip(from) {
            left = left.strip_prefix(letter.as_str())?;
            if left.is_empty() {
                return Some((from, at + 1));
            }
        }
        None
    })
}

fn meter<N>(share: f64) -> Part<N> {
    let done = (share * 100.0).round();
    part("span", "ot-sb-meter").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 100 4\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"100\" height=\"4\" opacity=\".16\"/><rect width=\"{done}\" height=\"4\"/></svg>")))
}

impl Kit {
    fn wire<N>(&self, piece: Part<N>, event: &'static str, deed: Deed) -> Part<N> {
        if self.live {
            piece.on(event, Act::Side(deed))
        } else {
            piece
        }
    }

    fn icon<N>(&self, item: &SideItem, top: bool) -> Option<Part<N>> {
        let tint = item.color.map(|color| hue(color).to_string());
        let note = item.badge.is_some() || item.fresh;
        let piece = if let Some(photo) = item.photo.as_deref().and_then(harmless) {
            part("span", "ot-sb-i ot-sb-face").set("aria-hidden", "true").add(part("img", "").set("src", photo).set("alt", "").set("loading", "lazy").set("decoding", "async"))
        } else if item.avatar {
            part("span", "ot-sb-i ot-sb-face").set("aria-hidden", "true").say(initials(&item.label))
        } else if let Some(icon) = item.icon.clone() {
            sign("ot-sb-i", icon)
        } else if let Some(dot) = item.dot {
            return Some(part("span", "ot-sb-i ot-sb-dot").set("aria-hidden", "true").set("data-hue", hue(dot)).when(item.pulse, "data-pulse", "true").add(part("i", "")));
        } else if top && self.p.shrinks() {
            part("span", "ot-sb-i ot-sb-letter").set("aria-hidden", "true").say(initials(&item.label).chars().take(1).collect::<String>())
        } else {
            return None;
        };
        Some(piece.put("data-hue", tint).when(note, "data-note", "true"))
    }

    fn words<N>(&self, mood: &Mood, zone: &str, item: &SideItem, path: Option<String>) -> Part<N> {
        let mut name = part("span", "ot-sb-name");
        match self.asked(mood).filter(|_| zone == "f").and_then(|asked| marked(&item.label, asked)) {
            Some((from, to)) => {
                let cut = |from: usize, to: usize| item.label.chars().skip(from).take(to - from).collect::<String>();
                name = name.say(cut(0, from)).add(part("mark", "").say(cut(from, to))).say(cut(to, item.label.chars().count()));
            }
            None => name = name.say(item.label.clone()),
        }
        let under = path.filter(|path| !path.is_empty()).or_else(|| item.text.clone());
        part("span", "ot-sb-label").add(name).all(under.map(|text| part("span", "ot-sb-text").say(text))).all(item.meter.map(meter))
    }

    fn end<N>(&self, item: &SideItem, chevron: bool) -> Option<Part<N>> {
        let mut end = part("span", "ot-sb-end");
        if let (Some(dot), true) = (item.dot, item.icon.is_some() || item.photo.is_some() || item.avatar) {
            end = end.add(part("span", "ot-sb-dot").set("aria-hidden", "true").set("data-hue", hue(dot)).when(item.pulse, "data-pulse", "true").add(part("i", "")));
        }
        if item.fresh {
            end = end.add(part("span", "ot-sb-new").say(self.say(SideWord::New)));
        }
        if let Some(badge) = &item.badge {
            end = end.add(part("span", "ot-sb-badge").key(badge.clone()).say(badge.clone()));
        }
        if let Some(keys) = &item.keys {
            end = end.add(part("kbd", "ot-sb-kbd").set("aria-hidden", "true").say(keys.clone()));
        }
        if item.locked {
            end = end.add(sign("ot-sb-faint", icons::lock()));
        }
        if item.external {
            end = end.add(sign("ot-sb-faint", icons::external_link())).add(quiet(format!(" ({})", self.say(SideWord::Outside))));
        }
        if chevron {
            end = end.add(sign("ot-sb-turnup", icons::chevron_right()));
        }
        (!end.kids.is_empty()).then_some(end)
    }

    fn row<N>(&self, mood: &Mood, zone: &str, at: usize, on: Option<usize>) -> Part<N> {
        let flat = &self.flat[at];
        let item = &flat.item;
        let href = item.href.as_deref().and_then(harmless).filter(|_| !item.off());
        let branch = !flat.kids.is_empty() && zone != "f" && zone != "p" && zone != "c";
        let folds = branch && item.href.is_none();
        let class = self.p.row_class();
        let refused = item.href.is_some() && href.is_none();
        let row = if folds && self.live {
            let open = self.opened(mood, at);
            let button = part("button", class).set("type", "button").set("aria-expanded", open.to_string()).set("aria-controls", format!("{}-in", self.row_id(zone, at)));
            self.wire(self.wire(button, "click", Deed::Fold(at)), "keydown", Deed::Key(at))
        } else if folds {
            part("summary", class)
        } else if let Some(href) = href {
            let link = part("a", class).set("href", href).when(item.external, "target", "_blank").when(item.external, "rel", "noopener noreferrer").when(on == Some(at), "aria-current", "page");
            self.wire(link, "click", Deed::Pick(at))
        } else if item.off() || refused {
            part("a", class).set("role", "link").set("aria-disabled", "true").set("tabindex", "0").put("title", item.why.clone())
        } else {
            self.wire(part("button", class).set("type", "button").when(on == Some(at), "aria-current", "true"), "click", Deed::Pick(at))
        };
        let path = (zone == "f").then(|| self.path(at));
        let marked = zone == "f" && self.asked(mood).is_some_and(|asked| self.found(asked).get(mood.mark) == Some(&at));
        row.set("id", self.row_id(zone, at)).when(marked, "data-mark", "true").all(self.icon(item, flat.depth == 0)).add(self.words(mood, zone, item, path)).all(self.end(item, folds))
    }

    fn tool<N>(&self, at: usize, which: usize, act: &SideAct) -> Option<Part<N>> {
        let face = sign("", act.icon.clone());
        let class = "ot-sb-tool";
        match act.href.as_deref() {
            Some(href) => Some(part("a", class).set("href", harmless(href)?).set("aria-label", act.name.clone()).set("title", act.name.clone()).add(face)),
            None if self.live => Some(self.wire(part("button", class).set("type", "button").set("aria-label", act.name.clone()).set("title", act.name.clone()).add(face), "click", Deed::Act(at, which))),
            None => None,
        }
    }

    fn tools<N>(&self, mood: &Mood, at: usize) -> Vec<Part<N>> {
        let flat = &self.flat[at];
        let mut all: Vec<Part<N>> = flat.item.acts.iter().enumerate().filter_map(|(which, act)| self.tool(at, which, act)).collect();
        if self.live && self.has("pins") && flat.item.kind == SideKind::Row && !flat.item.off() && (flat.kids.is_empty() || flat.item.href.is_some()) {
            let on = self.pinned(mood).contains(&flat.key);
            let words = self.name(if on { SideWord::Drop } else { SideWord::Keep }, &flat.item.label);
            let star = part("button", "ot-sb-tool ot-sb-star").set("type", "button").set("aria-label", words.clone()).set("title", words).when(on, "data-on", "true").add(sign("", icons::star()));
            all.push(self.wire(star, "click", Deed::Pin(at)));
        }
        all
    }

    fn slip<N>(&self, mood: &Mood, zone: &str, at: usize, on: Option<usize>) -> Part<N> {
        let flat = &self.flat[at];
        let open = !self.live || self.opened(mood, at);
        let list = part("ul", "ot-sb-kids").set("aria-label", flat.item.label.clone()).all(self.lines(mood, zone, &flat.kids, on));
        part("div", "ot-sb-slip")
            .set("id", format!("{}-in", self.row_id(zone, at)))
            .when(open, "data-open", "true")
            .add(part("div", "ot-sb-fold").add(part("p", "ot-sb-fly").set("aria-hidden", "true").say(flat.item.label.clone())).add(list))
    }

    fn lines<N>(&self, mood: &Mood, zone: &str, all: &[usize], on: Option<usize>) -> Vec<Part<N>> {
        all.iter().map(|at| self.line(mood, zone, *at, on)).collect()
    }

    fn line<N>(&self, mood: &Mood, zone: &str, at: usize, on: Option<usize>) -> Part<N> {
        let flat = &self.flat[at];
        let key = format!("{zone}{}", flat.key);
        match flat.item.kind {
            SideKind::Line => return part("li", "ot-sb-hr").set("role", "separator").key(format!("-{zone}{at}")),
            SideKind::Group => return self.group(mood, zone, at, on).key(key),
            SideKind::Row => {}
        }
        let branch = !flat.kids.is_empty() && !["f", "p", "c"].contains(&zone);
        let split = branch && flat.item.href.is_some();
        let tools = self.tools(mood, at);
        let within = branch && self.inside(at, self.here(mood));
        let tip = self.p.shrinks() && !branch && flat.depth == 0 && zone != "f";
        let mut li = part("li", "ot-sb-li")
            .key(key)
            .when(!tools.is_empty(), "data-tools", &tools.len().min(4).to_string())
            .when(split, "data-split", "true")
            .when(branch, "data-branch", "true")
            .when(within, "data-within", "true")
            .when(branch && self.live && self.opened(mood, at), "data-open", "true");
        let more = self.name(SideWord::Inside, &flat.item.label);
        li = match (branch, split, self.live) {
            (false, ..) => li.add(self.row(mood, zone, at, on)),
            (true, false, true) => li.add(self.row(mood, zone, at, on)).add(self.slip(mood, zone, at, on)),
            (true, false, false) => li.add(part("details", "ot-sb-d").when(self.opened(mood, at), "open", "").add(self.row(mood, zone, at, on)).add(self.slip(mood, zone, at, on))),
            (true, true, true) => {
                let chevron = part("button", "ot-sb-tool ot-sb-chev")
                    .set("type", "button")
                    .set("aria-label", more)
                    .set("aria-expanded", self.opened(mood, at).to_string())
                    .set("aria-controls", format!("{}-in", self.row_id(zone, at)))
                    .add(sign("ot-sb-turnup", icons::chevron_right()));
                li.add(self.row(mood, zone, at, on)).add(self.wire(self.wire(chevron, "click", Deed::Fold(at)), "keydown", Deed::Key(at))).add(self.slip(mood, zone, at, on))
            }
            (true, true, false) => {
                let chevron = part("summary", "ot-sb-tool ot-sb-chev").set("aria-label", more).add(sign("ot-sb-turnup", icons::chevron_right()));
                li.add(self.row(mood, zone, at, on)).add(part("details", "ot-sb-d").when(self.opened(mood, at), "open", "").add(chevron).add(self.slip(mood, zone, at, on)))
            }
        };
        if !tools.is_empty() {
            li = li.add(part("span", "ot-sb-tools").all(tools));
        }
        if tip {
            let words = part("span", "ot-sb-tip").set("aria-hidden", "true").say(flat.item.label.clone());
            li = li.add(words.all(flat.item.badge.clone().map(|badge| part("b", "").say(badge))).all(flat.item.keys.clone().map(|keys| part("kbd", "").say(keys))));
        }
        li
    }

    fn group<N>(&self, mood: &Mood, zone: &str, at: usize, on: Option<usize>) -> Part<N> {
        let flat = &self.flat[at];
        let item = &flat.item;
        let id = self.row_id(zone, at);
        let open = self.opened(mood, at);
        let tools = self.tools(mood, at);
        let most = item.limit.unwrap_or(usize::MAX).min(flat.kids.len());
        let (shown, rest) = flat.kids.split_at(most);
        let mut pack = part("div", "ot-sb-fold").add(part("ul", "ot-sb-list").set("aria-label", item.label.clone()).all(self.lines(mood, zone, shown, on)));
        if !rest.is_empty() {
            let words = part("summary", "ot-sb-row ot-sb-moretext").add(part("span", "ot-sb-label").add(part("span", "ot-sb-off").say(self.count(SideWord::More, rest.len()))).add(part("span", "ot-sb-on").say(self.say(SideWord::Less))));
            pack = pack.add(part("details", "ot-sb-d ot-sb-more").add(words).add(part("div", "ot-sb-slim").add(part("ul", "ot-sb-list").set("aria-label", item.label.clone()).all(self.lines(mood, zone, rest, on)))));
        }
        let title = part("span", "ot-sb-name").say(item.label.clone());
        let face = |cap: Part<N>| cap.set("id", id.clone()).all(item.icon.clone().map(|icon| sign("ot-sb-capi", icon))).add(title).all(item.badge.clone().map(|badge| part("span", "ot-sb-badge").say(badge)));
        let turn = || sign("ot-sb-turnup", icons::chevron_right());
        let li = part("li", "ot-sb-g").when(!tools.is_empty(), "data-tools", &tools.len().min(4).to_string()).when(item.folds, "data-folds", "true");
        let li = match (item.folds, self.live) {
            (false, _) => li.add(face(part("p", "ot-sb-cap"))).add(pack),
            (true, true) => {
                let button = face(part("button", "ot-sb-cap").set("type", "button")).add(turn()).set("aria-expanded", open.to_string()).set("aria-controls", format!("{id}-in"));
                li.add(self.wire(self.wire(button, "click", Deed::Fold(at)), "keydown", Deed::Key(at))).add(part("div", "ot-sb-pack").set("id", format!("{id}-in")).when(open, "data-open", "true").add(pack))
            }
            (true, false) => li.add(part("details", "ot-sb-d").when(open, "open", "").add(face(part("summary", "ot-sb-cap")).add(turn())).add(part("div", "ot-sb-slim").add(pack))),
        };
        if tools.is_empty() {
            li
        } else {
            li.add(part("span", "ot-sb-tools").all(tools))
        }
    }

    fn special<N>(&self, mood: &Mood, zone: &str, title: SideWord, rows: &[usize], on: Option<usize>) -> Option<Part<N>> {
        let name = self.say(title);
        let list = part("ul", "ot-sb-list").set("aria-label", name).all(self.lines(mood, zone, rows, on));
        (!rows.is_empty()).then(|| part("li", "ot-sb-g").key(format!("{zone}-group")).add(part("p", "ot-sb-cap").add(part("span", "ot-sb-name").say(name))).add(part("div", "ot-sb-fold").add(list)))
    }

    fn pop<N>(&self, pop: Pop<'_>) -> Part<N> {
        let id = format!("{}-{}", self.id, pop.tail);
        let rows = pop.rows.iter().enumerate().map(|(at, item)| {
            if item.kind == SideKind::Line {
                return part("li", "ot-sb-hr").set("role", "separator");
            }
            if item.kind == SideKind::Group {
                return part("li", "ot-sb-cap").say(item.label.clone());
            }
            let on = pop.chosen == Some(at);
            let row = match item.href.as_deref().and_then(harmless).filter(|_| !item.off()) {
                Some(href) => part("a", "ot-sb-row").set("href", href).when(item.external, "target", "_blank").when(item.external, "rel", "noopener noreferrer"),
                None => part("button", "ot-sb-row").set("type", "button").set("popovertarget", id.clone()).set("popovertargetaction", "hide").when(item.off() || item.href.is_some(), "disabled", ""),
            };
            let tone = item.color.map(|color| hue(color).to_string());
            let check = on.then(|| sign("ot-sb-check", icons::check()));
            let row = row.when(on, "aria-current", "true").put("data-hue", tone).all(self.icon(item, false)).add(self.words(&Mood::default(), "s", item, None)).all(self.end(item, false)).all(check);
            part("li", "ot-sb-li").add(self.wire(row, "click", (pop.deed)(at)))
        });
        let list = part("ul", "ot-sb-list").set("aria-label", pop.name).all(rows);
        let close = part("button", "").set("type", "button").set("id", format!("{id}-x")).set("hidden", "").set("popovertarget", id.clone()).set("popovertargetaction", "hide").say(self.say(SideWord::Clear));
        part("div", "ot-sb-pop").set("id", id).set("popover", "auto").set("data-pop", pop.tail).add(list).add(close)
    }

    fn brand<N>(&self, mood: &Mood) -> Option<Part<N>> {
        let p = &self.p;
        let rows = p.spaces.as_ref().map(|all| all.0.as_slice()).unwrap_or_default();
        let space = self.space(mood).and_then(|at| rows.get(at));
        let name = space.map(|one| one.label.clone()).or_else(|| p.brand.clone())?;
        let text = space.and_then(|one| one.text.clone()).or_else(|| p.brand_text.clone());
        let logo = match (space.and_then(|one| self.icon::<N>(one, false)), &p.logo) {
            (Some(mut face), _) => {
                face.attrs.retain(|(name, _)| *name != "class");
                part("span", "ot-sb-logo").add(face)
            }
            (None, Some(logo)) => sign("ot-sb-logo", logo.clone()),
            (None, None) => part("span", "ot-sb-logo").set("aria-hidden", "true").say(initials(&name)),
        };
        let words = part("span", "ot-sb-label").add(part("span", "ot-sb-name").say(name.clone())).all(text.map(|text| part("span", "ot-sb-text").say(text)));
        let boxed = part("div", "ot-sb-brandbox");
        if rows.is_empty() {
            let home = harmless(p.home.as_deref().unwrap_or("/")).unwrap_or_else(|| "/".into());
            return Some(boxed.add(part("a", "ot-sb-brand").set("href", home).add(logo).add(words)));
        }
        let title = self.say(SideWord::Spaces);
        let button = part("button", "ot-sb-brand").set("type", "button").set("popovertarget", format!("{}-spaces", self.id)).set("title", title).add(logo).add(words).add(quiet(format!(", {title}"))).add(sign("ot-sb-faint", icons::chevrons_up_down()));
        Some(boxed.add(button).add(self.pop(Pop { tail: "spaces", name: title, rows, chosen: self.space(mood), deed: Deed::Space })))
    }

    fn user<N>(&self) -> Option<Part<N>> {
        let p = &self.p;
        let name = p.user.clone()?;
        let face = part("span", "ot-sb-logo ot-sb-round").set("aria-hidden", "true");
        let face = match p.user_photo.as_deref().and_then(harmless) {
            Some(photo) => face.add(part("img", "").set("src", photo).set("alt", "").set("loading", "lazy").set("decoding", "async")),
            None => face.say(initials(&name)),
        };
        let words = part("span", "ot-sb-label").add(part("span", "ot-sb-name").say(name)).all(p.user_text.clone().map(|text| part("span", "ot-sb-text").say(text)));
        let rows = p.user_menu.as_ref().map(|all| all.0.as_slice()).unwrap_or_default();
        let boxed = part("div", "ot-sb-brandbox");
        if !rows.is_empty() {
            let title = self.say(SideWord::Account);
            let button = part("button", "ot-sb-brand").set("type", "button").set("popovertarget", format!("{}-user", self.id)).add(face).add(words).add(quiet(format!(", {title}"))).add(sign("ot-sb-faint", icons::ellipsis()));
            return Some(boxed.add(button).add(self.pop(Pop { tail: "user", name: title, rows, chosen: None, deed: Deed::Mine })));
        }
        Some(boxed.add(match p.user_href.as_deref().and_then(harmless) {
            Some(href) => part("a", "ot-sb-brand").set("href", href).add(face).add(words),
            None => part("div", "ot-sb-brand").add(face).add(words),
        }))
    }

    fn finder<N>(&self, mood: &Mood) -> Part<N> {
        let words = self.p.placeholder.clone().unwrap_or_else(|| self.say(SideWord::Search).to_string());
        let input = part("input", "ot-sb-input")
            .set("id", self.find_id())
            .set("type", "search")
            .set("form", "")
            .set("autocomplete", "off")
            .set("spellcheck", "false")
            .set("enterkeyhint", "go")
            .set("aria-label", words.clone())
            .set("placeholder", words)
            .set("value", mood.typed.clone());
        let input = self.wire(self.wire(self.wire(input, "input", Deed::Typed), "keydown", Deed::FindKey), "focus", Deed::Focused);
        let mut find = part("div", "ot-sb-find").set("role", "search").add(sign("ot-sb-i", icons::search())).add(input);
        if !mood.typed.is_empty() {
            let clear = part("button", "ot-sb-tool").set("type", "button").set("aria-label", self.say(SideWord::Clear)).add(sign("", icons::x()));
            find = find.add(self.wire(clear, "click", Deed::Wipe).key("clear"));
        } else if let Some(keys) = self.p.find_key.as_deref().and_then(|keys| keys.split(',').next()).filter(|keys| !keys.contains('+')) {
            find = find.add(part("kbd", "ot-sb-kbd").key("keys").set("aria-hidden", "true").say(keys.trim().to_uppercase()));
        }
        find
    }

    fn list<N>(&self, mood: &Mood, rows: &[usize], on: Option<usize>) -> Part<N> {
        let mut list = part("ul", crate::tw("ot-sb-list ot-sb-top", self.p.list_class.as_deref()));
        if let Some(asked) = self.asked(mood) {
            let found = self.found(asked);
            if found.is_empty() {
                return list.add(part("li", "ot-sb-none").key("none").say(self.p.empty.clone().unwrap_or_else(|| self.say(SideWord::Nothing).to_string())));
            }
            return list.all(self.lines(mood, "f", &found, on));
        }
        let pins: Vec<usize> = self.pinned(mood).iter().filter_map(|key| self.at(key)).collect();
        list = list.all(self.special(mood, "p", SideWord::Favourites, &pins, on)).all(self.special(mood, "c", SideWord::Recent, &self.recent(mood), on));
        list.all(self.lines(mood, "r", rows, on))
    }

    fn dual<N>(&self, mood: &Mood, on: Option<usize>) -> Part<N> {
        let tab = self.tab(mood);
        let shown = |at: &&usize| self.flat[**at].item.kind != SideKind::Line;
        let (branches, links): (Vec<usize>, Vec<usize>) = self.roots.iter().filter(shown).partition(|at| !self.flat[**at].kids.is_empty());
        let face = |cell: Part<N>, at: usize| {
            let item = &self.flat[at].item;
            cell.all(self.icon(item, true)).add(part("span", "ot-sb-under").say(item.label.clone()))
        };
        let cells = branches.iter().map(|at| {
            let radio = part("input", "ot-sb-radio").set("type", "radio").set("form", "").set("name", format!("{}-tabs", self.id)).set("id", self.row_id("t", *at)).when(tab == Some(*at), "checked", "");
            face(part("label", "ot-sb-cell").add(self.wire(radio, "change", Deed::Tab(*at))), *at)
        });
        let plain = links.iter().filter_map(|at| {
            let href = self.flat[*at].item.href.as_deref().and_then(harmless)?;
            Some(face(self.wire(part("a", "ot-sb-cell").set("href", href).when(on == Some(*at), "aria-current", "page"), "click", Deed::Pick(*at)), *at))
        });
        let rail = part("div", "ot-sb-rail").add(part("div", "ot-sb-tabs").set("role", "radiogroup").set("aria-label", self.say(SideWord::Sections)).all(cells)).all(plain);
        let mut panes = part("div", "ot-sb-panes");
        if self.asked(mood).is_some() || branches.is_empty() {
            panes = panes.add(self.list(mood, &[], on));
        } else {
            panes = panes.all(branches.iter().map(|at| {
                let flat = &self.flat[*at];
                part("div", "ot-sb-pane")
                    .key(format!("pane{at}"))
                    .set("id", self.row_id("v", *at))
                    .add(part("p", "ot-sb-head").say(flat.item.label.clone()))
                    .add(part("ul", "ot-sb-list ot-sb-top").set("aria-label", flat.item.label.clone()).all(self.lines(mood, "r", &flat.kids, on)))
            }));
        }
        part("div", "ot-sb-dual").add(rail).add(panes)
    }

    fn bones<N>(&self) -> Part<N> {
        part("div", "ot-sb-bones").set("aria-hidden", "true").all((0..7).map(|_| part("span", "ot-sb-bone").add(part("i", "")).add(part("b", ""))))
    }

    fn grip<N>(&self, mood: &Mood) -> Part<N> {
        let (low, high) = self.bounds();
        let mut grip = part("div", "ot-sb-grip")
            .key("grip")
            .set("role", "separator")
            .set("tabindex", "0")
            .set("aria-orientation", "vertical")
            .set("aria-label", self.say(SideWord::Resize))
            .set("aria-controls", format!("{}-box", self.id))
            .set("aria-valuemin", format!("{low:.0}"))
            .set("aria-valuemax", format!("{high:.0}"))
            .set("aria-valuenow", format!("{:.0}", self.wide(mood).clamp(low, high)))
            .on("pointerdown", Act::Side(Deed::Grab))
            .on("dblclick", Act::Side(Deed::Usual))
            .on("keydown", Act::Side(Deed::SizeKey));
        if mood.pull.is_some() {
            grip = self.follows(grip);
        }
        grip
    }

    fn follows<N>(&self, piece: Part<N>) -> Part<N> {
        piece.on("pointermove", Act::Side(Deed::Drag)).on("pointerup", Act::Side(Deed::Let)).on("pointercancel", Act::Side(Deed::Let))
    }

    fn css(&self, mood: &Mood) -> String {
        let p = &self.p;
        let mut hues = vec![self.hue()];
        let extra = [&p.spaces, &p.user_menu].into_iter().flatten().flat_map(|rows| rows.0.iter());
        for item in self.flat.iter().map(|flat| &flat.item).chain(extra) {
            hues.extend([item.color, item.dot].into_iter().flatten().map(hue));
        }
        let mut css = sheet(&Wants {
            hues,
            rows: !self.flat.is_empty() || p.spaces.is_some() || p.user_menu.is_some(),
            heads: p.brand.is_some() || p.spaces.is_some() || p.user.is_some(),
            shrinks: p.shrinks(),
            find: self.has("search"),
            grip: self.live && self.has("resize"),
            dual: self.has("dual"),
            bones: p.waits(),
            paint: p.paint(),
            skin: p.skin(),
            floats: self.has("floating") || self.has("inset"),
            phone: self.phone(),
        });
        if p.sized() {
            css += &format!(".ot-sb-{}{{--sb-w:{:.0}px}}", self.uid, self.wide(mood));
        }
        if self.has("dual") {
            for at in self.roots.iter().filter(|at| !self.flat[**at].kids.is_empty()) {
                css += &format!(".ot-sb-{}:has([id=\"{}\"]:checked) [id=\"{}\"]{{display:flex}}", self.uid, escaped(&self.row_id("t", *at)), escaped(&self.row_id("v", *at)));
            }
        }
        css
    }

    fn hue(&self) -> &'static str {
        self.p.look.color.map_or("ink", hue)
    }

    fn phone(&self) -> &'static str {
        if self.has("drawer") {
            "drawer"
        } else if self.has("sheet") {
            "sheet"
        } else {
            "fold"
        }
    }

    fn door<N>(&self, mood: &Mood) -> Part<N> {
        let p = &self.p;
        let words = p.title.clone().or_else(|| p.brand.clone()).unwrap_or_else(|| self.say(SideWord::Menu).to_string());
        let button = part("summary", crate::tw("ot-sb-door", Some(&p.menu_classes())))
            .set("id", self.door_id())
            .add(sign("ot-sb-burger", icons::menu()))
            .add(sign("ot-sb-x", icons::x()))
            .add(part("span", "ot-sb-doorname min-w-0 flex-1 truncate").say(words))
            .add(sign("ot-sb-down", icons::chevron_down()));
        part("details", "ot-sb-gate").key(format!("gate{}", mood.door)).set("data-close", "true").add(button)
    }

    pub fn draw<N>(&self, mood: &Mood, mini: bool, seats: Seats<N>) -> Part<N> {
        let p = &self.p;
        let on = self.current(mood);
        let waits = p.waits();
        let name = p.label.clone().or_else(|| p.title.clone()).or_else(|| p.brand.clone()).unwrap_or_else(|| self.say(SideWord::Sidebar).to_string());
        let mut card = part("div", "ot-sb-box").set("id", format!("{}-box", self.id));
        let brand = self.brand(mood);
        if brand.is_some() || seats.head.is_some() {
            card = card.add(part("div", "ot-sb-crown").all(brand).all(seats.head.map(|own| part("div", "ot-sb-slot").add(Kid::Own(own)))));
        }
        card = card.all(p.title.clone().map(|title| part("p", "ot-sb-title").say(title)));
        if self.live && self.has("search") {
            card = card.add(self.finder(mood));
        }
        let mut middle = part("div", "ot-sb-mid");
        if waits {
            middle = middle.add(self.bones());
        } else if self.has("dual") {
            middle = middle.add(self.dual(mood, on));
        } else if !self.roots.is_empty() || self.asked(mood).is_some() {
            middle = middle.add(self.list(mood, &self.roots, on));
        }
        if !seats.kids.is_empty() && !waits {
            middle = middle.add(part("div", p.list_classes()).all(seats.kids.into_iter().map(Kid::Own)));
        }
        card = card.add(middle);
        let user = self.user();
        if !self.last.is_empty() || seats.foot.is_some() || user.is_some() {
            let last = (!self.last.is_empty()).then(|| part("ul", "ot-sb-list").all(self.lines(mood, "l", &self.last, on)));
            card = card.add(part("div", "ot-sb-foot").all(seats.foot.map(|own| part("div", "ot-sb-slot").add(Kid::Own(own)))).all(last).all(user));
        }
        let mut body = self.wire(part("div", "ot-sb-body").key("body").add(card), "keydown", Deed::Escape);
        if p.folds() {
            let input = part("input", "ot-sb-sw").set("type", "checkbox").set("role", "switch").set("form", "").set("aria-label", self.say(SideWord::Collapse)).when(mini, "checked", "");
            body = body.add(part("label", "ot-sb-turn").key("turn").add(self.wire(input, "change", Deed::Small)).add(sign("", icons::chevron_left())));
        }
        if self.live && self.has("resize") && !self.has("rail") {
            body = body.add(self.grip(mood));
            if mood.pull.is_some() {
                body = body.add(self.follows(part("div", "ot-sb-shield").key("shield").set("aria-hidden", "true")));
            }
        }
        let mut root = part("nav", cx(&[&p.class(), &format!("ot-sb-{}", self.uid)]))
            .set("id", self.id.clone())
            .set("aria-label", name)
            .set("data-hue", self.hue())
            .set("data-size", p.look.size.name())
            .put("data-round", p.look.radius.map(|radius| radius.pick(["0", "sm", "md", "lg", "xl", "full"]).to_string()))
            .put("data-look", p.paint().map(Into::into))
            .put("data-skin", p.skin().map(Into::into))
            .set("data-phone", self.phone())
            .when(p.sized(), "data-sized", "true")
            .when(self.has("rail"), "data-rail", "true")
            .when(self.has("peek") && p.shrinks(), "data-peek", "true")
            .when(self.has("sticky") || self.has("tall"), "data-scroll", "true")
            .when(self.has("right"), "data-right", "true")
            .when(self.has("edge"), "data-edge", "true")
            .when(self.has("dual"), "data-dual", "true")
            .when(self.has("floating"), "data-float", "true")
            .when(self.has("inset"), "data-inset", "true")
            .when(p.themed(), "data-own", "true")
            .when(mood.pull.is_some(), "data-pull", "true")
            .when(waits, "aria-busy", "true")
            .when(backward(p.lang.as_deref()), "dir", "rtl")
            .add(part("style", "").add(Kid::Text(self.css(mood))))
            .add(self.door(mood))
            .add(body);
        if self.live {
            root = root.add(part("p", "ot-sb-sr").set("role", "status").say(mood.said.clone()));
        }
        root.main = true;
        root
    }
}

fn escaped(id: &str) -> String {
    id.chars().filter(|c| !matches!(c, '"' | '\\' | '<' | '>' | '{' | '}') && !c.is_control()).collect()
}
