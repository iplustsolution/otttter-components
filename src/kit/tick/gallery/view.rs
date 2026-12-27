use super::live::{Deed, Eye};
use super::place::{self, Piece, Plan, Sheet};
use super::{own, vars, viewer, Extra, Gallery, Pictured};
use crate::kit::picker::Date;
use crate::kit::tick::gallery_css as css;
use crate::kit::tick::{button, part, sign, Act, Kid, Part};
use crate::kit::when::tongue;
use crate::kit::{cx, fx, initials, short_hash, MUTED};
use crate::{icons, Visual};

const MOST: usize = 240;
const PLACED: [&str; 9] = ["masonry", "justified", "bento", "mosaic", "honeycomb", "polaroid", "spiral", "parallax", "timeline"];
const MOVES: [&str; 6] = ["filter", "search", "sort", "reorder", "delete", "select"];

pub(super) type Room = (Option<String>, Vec<usize>);

pub(super) fn act(deed: Deed) -> Act {
    Act::Gallery(deed)
}

pub(crate) fn icon<N>(icon: icons::Icon) -> Kid<N> {
    Kid::from(Visual::from(icon))
}

pub(super) fn second(item: &Pictured) -> Option<&str> {
    [&item.author, &item.text, &item.place, &item.date].into_iter().find_map(|text| text.as_deref())
}

pub(crate) fn picture<N>(class: &str, src: &str, item: &Pictured) -> Part<N> {
    let size = |of: f64| (of.round() as u64).to_string();
    let class = item.focus.map_or_else(|| class.to_string(), |(x, y)| format!("{class} object-[{x}%_{y}%]"));
    part("img", "")
        .set("class", class)
        .set("src", src)
        .set("alt", "")
        .put("width", item.size.map(|(wide, _)| size(wide)))
        .put("height", item.size.map(|(_, tall)| size(tall)))
        .set("loading", "lazy")
        .set("decoding", "async")
        .set("draggable", "false")
}

pub(crate) fn face<N>(item: &Pictured) -> Option<Part<N>> {
    let name = item.author.as_ref()?;
    Some(match &item.avatar {
        Some(src) => part("img", "").set("src", src.clone()).set("alt", "").set("loading", "lazy").set("decoding", "async"),
        None => part("i", "").set("aria-hidden", "true").say(initials(name)),
    })
}

fn opened(p: &Gallery<()>, at: usize) -> String {
    let says = p.items().get(at).map(Pictured::says).unwrap_or_default();
    format!("Open picture {} of {}{}{says}", at + 1, p.items().len(), if says.is_empty() { "" } else { ": " })
}

fn thumb<N>(p: &Gallery<()>, at: usize, open: Option<&str>) -> Part<N> {
    let item = &p.items()[at];
    let picture = picture(super::THUMB_IMG, &item.src, item);
    match open {
        Some(target) => button(&p.thumb_classes(), act(Deed::Open(at))).set("popovertarget", target).set("aria-haspopup", "dialog").set("aria-label", opened(p, at)).add(picture),
        None => part("div", p.thumb_classes().replace("cursor-zoom-in", "")).put("role", (!item.says().is_empty()).then(|| "img".into())).put("aria-label", Some(item.says().to_string()).filter(|says| !says.is_empty())).add(picture),
    }
}

fn window(p: &Gallery<()>) -> std::ops::Range<usize> {
    let many = p.items().len();
    let (from, to) = p.window.unwrap_or((0, many));
    from.min(many)..to.min(many)
}

fn nothing<N>(p: &Gallery<()>) -> Option<Part<N>> {
    let row = if p.has("masonry") { "[column-span:all]" } else { "col-span-full" };
    p.empty.clone().filter(|_| p.items().is_empty()).map(|text| part("p", cx(&["text-sm", MUTED, row])).say(text))
}

pub(super) fn plain_still<N>(p: &Gallery<()>, extra: Extra<N>) -> Part<N> {
    let thumbs = window(p).map(|at| thumb(p, at, None));
    let mut root = part("div", p.plain_class()).put("id", p.look.id.clone()).all(thumbs).all(nothing(p)).all(extra.foot.into_iter().map(own));
    root = root.add(part("style", "").say(css::sheet(&[])));
    root.main = true;
    root
}

pub(super) fn plain_live<N>(p: &Gallery<()>, eye: &Eye, extra: Extra<N>) -> Part<N> {
    let target = eye.pop();
    let thumbs = window(p).map(|at| {
        let thumb = thumb(p, at, Some(&target)).key(eye.keys[at].clone());
        thumb.when(at == eye.album.at, "data-on", "")
    });
    let (view, rules) = viewer::popup(p, eye);
    let sheet = css::sheet(&["viewer"]) + &format!("@layer components{{[id=\"{}\"]>[data-on]{{anchor-name:--{}}}{rules}}}", eye.id, eye.anchor());
    part("div", p.plain_class())
        .set("id", eye.id)
        .all(thumbs)
        .all(nothing(p))
        .all(extra.foot.into_iter().map(own))
        .add(view.key("view"))
        .add(part("style", "").key("style").say(sheet))
}

impl Gallery<()> {
    pub(super) fn moves(&self) -> bool {
        MOVES.into_iter().any(|word| self.has(word)) || self.more.is_some() || self.tags.is_some()
    }

    pub(super) fn placed(&self, live: bool, many: usize) -> bool {
        let lay = self.lay();
        many <= MOST && (PLACED.contains(&lay) || live && self.moves() && matches!(lay, "grid" | "collage"))
    }

    pub(super) fn plan(&self) -> Plan {
        let lay = match self.lay() {
            "timeline" => "justified",
            other => other,
        };
        let usual = match lay {
            "honeycomb" => 96.0,
            "polaroid" => 140.0,
            "bento" => 120.0,
            _ => 150.0,
        };
        let row = if self.lay() == "timeline" && self.row.is_none() { 170.0 } else { self.row() };
        Plan { lay, cols: self.cols(), min: super::above(self.min, 40.0).unwrap_or(usual), gap: self.gap(), ratio: self.ratio(), row, foot: self.foot() }
    }

    pub(super) fn pieces(&self, shown: &[usize]) -> Vec<Piece> {
        let auto = place::spans(shown.len());
        let marked = shown.iter().any(|at| ["big", "wide", "tall"].into_iter().any(|word| self.items()[*at].has(word)));
        shown
            .iter()
            .zip(auto)
            .map(|(at, auto)| {
                let item = &self.items()[*at];
                let span = match (item.has("big"), item.has("wide"), item.has("tall")) {
                    (true, ..) => (2, 2),
                    (_, true, _) => (2, 1),
                    (_, _, true) => (1, 2),
                    _ if marked => (1, 1),
                    _ => auto,
                };
                Piece { ratio: item.ratio().unwrap_or(if self.lay() == "timeline" { 1.0 } else { 1.25 }), span }
            })
            .collect()
    }

    pub(super) fn sheets(&self, shown: &[usize]) -> Vec<Sheet> {
        place::sheets(&self.plan(), &self.pieces(shown))
    }

    pub(super) fn all(&self) -> Vec<usize> {
        window(self).collect()
    }

    pub(super) fn cut(&self, shown: &mut Vec<usize>) -> usize {
        let most = super::above(self.show, 1.0).map(|most| most as usize).or(match self.lay() {
            "mosaic" => Some(5),
            "spiral" => Some(8),
            "orbit" => Some(9),
            _ => None,
        });
        let rest = most.map_or(0, |most| shown.len().saturating_sub(most));
        shown.truncate(shown.len() - rest);
        rest
    }

    pub(super) fn group_of(&self, at: usize) -> Option<String> {
        let kind = match (self.group.as_deref().map(str::trim), self.lay()) {
            (Some(kind), _) if !kind.is_empty() => kind,
            (_, "timeline") => "month",
            _ => return None,
        };
        let item = &self.items()[at];
        let date = || item.date.as_deref().and_then(Date::parse);
        let tongue = tongue(self.lang.as_deref());
        let name = match kind {
            "day" => date().map(|date| tongue.long(date)),
            "year" => date().map(|date| date.year.to_string()),
            "month" => date().map(|date| tongue.title(date.year * 12 + date.month as i32 - 1)),
            "author" => item.author.clone(),
            "place" => item.place.clone(),
            "tag" => item.tags.first().cloned(),
            _ => item.album.clone(),
        };
        Some(name.unwrap_or_else(|| "Other".into()))
    }

    pub(super) fn rooms(&self, shown: Vec<usize>) -> Vec<Room> {
        let mut rooms: Vec<Room> = Vec::new();
        for at in shown {
            let name = self.group_of(at);
            match rooms.iter_mut().find(|room| room.0 == name) {
                Some(room) => room.1.push(at),
                None => rooms.push((name, vec![at])),
            }
        }
        rooms
    }

    fn words(&self, at: usize) -> Option<(String, Option<String>)> {
        let item = &self.items()[at];
        let title = item.title.clone();
        let more = item.price.clone().filter(|_| self.lay() == "map").or_else(|| second(item).map(Into::into));
        match (title, more) {
            (None, None) => None,
            (Some(title), more) => Some((title, more)),
            (None, Some(more)) => Some((more, None)),
        }
    }

    fn caption<N>(&self, at: usize, class: &str) -> Option<Part<N>> {
        let item = &self.items()[at];
        let by = |more: String| {
            let small = part("small", "");
            match face(item) {
                Some(face) if item.author.as_ref() == Some(&more) && item.avatar.is_some() => small.add(part("span", "ot-gl-by").add(face).say(more)),
                _ => small.say(more),
            }
        };
        self.words(at).map(|(title, more)| part("span", class).add(part("b", "").say(title)).all(more.map(by)))
    }

    fn pic<N>(&self, at: usize, more: usize) -> Part<N> {
        let item = &self.items()[at];
        let low = item.blur.as_ref().map(|blur| picture("ot-gl-low", blur, &Pictured::default()));
        let play = item.video.as_ref().map(|_| part("span", "ot-gl-big").set("aria-hidden", "true").add(icon(icons::play())));
        let length = item.length.clone().filter(|_| item.video.is_some()).map(|length| part("span", "ot-gl-play").add(icon(icons::play())).say(length));
        let over = matches!(self.cap(), "over" | "hover" | "slide" | "bar") && more == 0;
        let tail = (more > 0).then(|| part("span", "ot-gl-more").say(format!("+{more} more")));
        part("span", if item.has("muted") { "ot-gl-pic ot-gl-muted" } else { "ot-gl-pic" })
            .all(low)
            .add(picture(&crate::tw("ot-gl-img", self.thumb_class.as_deref()), &item.src, item))
            .all(play)
            .all(length)
            .all(item.price.clone().filter(|_| self.lay() != "map").map(|price| part("span", "ot-gl-price").say(price)))
            .all(if over { self.caption(at, "ot-gl-in") } else { None })
            .all(tail)
    }

    pub(super) fn tile<N>(&self, at: usize, more: usize, eye: Option<&Eye>) -> Part<N> {
        let item = &self.items()[at];
        let under = matches!(self.cap(), "under" | "card").then(|| self.caption(at, "ot-gl-cap").unwrap_or_else(|| part("span", "ot-gl-cap")));
        let tilt = self.hovers().contains(&"tilt");
        let choosing = eye.is_some_and(Eye::choosing);
        let hit = match (&item.href, eye) {
            (Some(href), _) if !choosing => part("a", "ot-gl-hit").set("href", href.clone()).put("aria-label", self.words(at).is_none().then(|| if item.says().is_empty() { format!("Picture {}", at + 1) } else { item.says().into() })),
            (_, Some(eye)) if choosing => button("ot-gl-hit", act(Deed::Pick(at))).set("aria-pressed", eye.picked(at).to_string()).set("aria-label", format!("Choose {}", eye.name(self, at))),
            (_, Some(eye)) => {
                let open = eye.mood.drag.is_none() && !eye.mood.slid;
                let label = if more > 0 { format!("Show all {} pictures", self.items().len()) } else { opened(self, at) };
                button("ot-gl-hit", act(Deed::Open(at))).put("popovertarget", open.then(|| eye.pop())).set("aria-haspopup", "dialog").set("aria-label", label)
            }
            _ => part("span", "ot-gl-hit").put("role", (!item.says().is_empty()).then(|| "img".into())).put("aria-label", Some(item.says().to_string()).filter(|says| !says.is_empty())),
        };
        let hit = hit.when(tilt, "data-fx", "tilt").all(tilt.then(|| part("span", "ot-zone").set("aria-hidden", "true").all((0..15).map(|_| part("i", ""))))).add(self.pic(at, more)).all(under);
        let badge = item.badge.clone().map(|badge| {
            let badge = part("span", "ot-gl-badge").say(badge);
            match &item.icon {
                Some(icon) => Part { kids: std::iter::once(Kid::from(icon.clone())).chain(badge.kids).collect(), ..badge },
                None => badge,
            }
        });
        let cover = eye.is_some_and(|eye| eye.cover(self, at)) && item.badge.is_none();
        let tile = part("li", "ot-gl-tile").put("data-shape", self.shape(at).map(Into::into)).put("data-name", self.words(at).map(|(title, _)| title)).add(hit).all(badge).all(cover.then(|| part("span", "ot-gl-badge").say("Cover")));
        match eye {
            Some(eye) if more == 0 => eye.hands(self, at, tile),
            _ => tile,
        }
    }

    fn twin<N>(&self, at: usize, eye: Option<&Eye>) -> Part<N> {
        let hit = match (&self.items()[at].href, eye) {
            (Some(href), _) => part("a", "ot-gl-hit").set("href", href.clone()).set("tabindex", "-1"),
            (None, Some(eye)) => button("ot-gl-hit", act(Deed::Open(at))).set("popovertarget", eye.pop()).set("tabindex", "-1"),
            (None, None) => part("span", "ot-gl-hit"),
        };
        let under = matches!(self.cap(), "under" | "card").then(|| self.caption(at, "ot-gl-cap").unwrap_or_else(|| part("span", "ot-gl-cap")));
        part("li", "ot-gl-tile").put("data-shape", self.shape(at).map(Into::into)).add(hit.add(self.pic(at, 0)).all(under))
    }

    fn list<N>(&self, room: usize, shown: &[usize], more: usize, eye: Option<&Eye>, rules: &mut String) -> Part<N> {
        let many = shown.len();
        let placed = self.placed(eye.is_some(), many);
        let lay = self.lay();
        let rail = matches!(lay, "carousel" | "coverflow" | "strip");
        let flow = !placed && !rail && !matches!(lay, "accordion" | "orbit" | "map");
        let mut order: Vec<usize> = shown.to_vec();
        let mut gone = Vec::new();
        if let Some(eye) = eye.filter(|_| placed) {
            gone = if eye.shown.len() == many { eye.fading(shown) } else { Vec::new() };
            order = eye.standing(shown, &gone);
        }
        if placed {
            write(&self.sheets(shown), room, rules);
        }
        let drag = eye.is_some_and(|eye| eye.mood.drag.is_some());
        let mut list = part("ul", "ot-gl-list")
            .set("role", "list")
            .when(placed, "data-placed", "")
            .when(flow, "data-flow", "")
            .when(rail, "data-rail", "")
            .when(rail, "tabindex", "0")
            .when(drag, "data-drag", "")
            .put("aria-label", self.label.clone().or_else(|| rail.then(|| "Pictures".into())));
        let sorts = self.has("reorder") && placed && eye.is_some_and(|eye| eye.shown.len() == many);
        if sorts {
            list = list.on("pointerenter", act(Deed::Start)).on("pointermove", act(Deed::Drag)).on("pointerup", act(Deed::Drop)).on("pointercancel", act(Deed::Abort));
        }
        let tiles = order.into_iter().map(|at| {
            let place = shown.iter().position(|one| *one == at);
            let last = more > 0 && place == Some(many - 1);
            let tile = self.tile(at, if last { more + 1 } else { 0 }, eye);
            let out = place.is_none();
            let key = eye.map_or_else(|| at.to_string(), |eye| eye.keys[at].clone());
            tile.key(key).put("data-n", placed.then(|| place.or_else(|| gone.iter().position(|one| *one == at).map(|spot| spot.min(many.saturating_sub(1)))).unwrap_or(0).to_string())).when(out, "data-out", "").when(out, "inert", "")
        });
        let list = list.all(tiles);
        if sorts {
            part("div", "ot-gl-edge").on("pointerenter", act(Deed::Edge)).add(list)
        } else {
            list
        }
    }

    pub(super) fn body<N>(&self, mut shown: Vec<usize>, eye: Option<&Eye>, rules: &mut String) -> Part<N> {
        let lay = self.lay();
        let cut = self.cut(&mut shown);
        let more = if matches!(lay, "grid" | "masonry" | "justified" | "bento" | "mosaic" | "collage") { cut } else { 0 };
        match lay {
            "marquee" => {
                let rows = super::above(self.rows, 1.0).map_or(1, |rows| rows as usize).min(4);
                let belts = (0..rows).map(|row| {
                    let mine: Vec<usize> = shown.iter().copied().skip(row).step_by(rows).collect();
                    let set = |twin: bool| {
                        let tiles = mine.iter().map(|at| if twin { self.twin(*at, eye) } else { self.tile(*at, 0, eye) });
                        part("ul", "ot-gl-list").set("role", "list").when(twin, "aria-hidden", "true").put("aria-label", self.label.clone().filter(|_| !twin && row == 0)).all(tiles)
                    };
                    part("div", "ot-gl-belt").key(format!("belt {row}")).add(set(false)).add(set(true))
                });
                part("div", "ot-gl-room").key("room").all(belts)
            }
            "map" => {
                let land = match &self.map {
                    Some(src) => picture("ot-gl-land", src, &Pictured::default()),
                    None => part("span", "ot-gl-land").set("aria-hidden", "true"),
                };
                for (place, at) in shown.iter().enumerate() {
                    let (x, y) = self.items()[*at].at.unwrap_or((50.0, 50.0));
                    rules.push_str(&format!("ROOT .ot-gl-tile:nth-child({}){{left:{x}%;top:{y}%}}", place + 1));
                }
                part("div", "ot-gl-map").key("room").add(land).add(self.list(0, &shown, 0, eye, rules))
            }
            "compare" => self.duo(eye, rules),
            "stack" => match eye {
                Some(eye) => eye.pile(self, rules),
                None => {
                    let tiles = shown.iter().enumerate().map(|(deep, at)| self.tile(*at, 0, None).put("data-d", (deep < 4).then(|| deep.to_string())));
                    part("ul", "ot-gl-pile").key("room").set("role", "list").all(tiles)
                }
            },
            _ => {
                if lay == "orbit" {
                    let ring = shown.len().saturating_sub(1).max(1);
                    for place in 1..shown.len() {
                        rules.push_str(&format!("ROOT .ot-gl-tile:nth-child({}){{--gl-o:{:.2}%}}", place + 1, (place - 1) as f64 * 100.0 / ring as f64));
                    }
                }
                let rooms = self.rooms(shown);
                let named = rooms.iter().any(|room| room.0.is_some());
                let roll = matches!(lay, "carousel" | "coverflow");
                let boxed = |at: usize, list: Part<N>| part("div", "ot-gl-room").set("data-room", at.to_string()).when(roll, "data-roll", "").add(list);
                if named {
                    let days = rooms.iter().enumerate().map(|(at, (name, shown))| {
                        let name = name.clone().unwrap_or_default();
                        let count = if shown.len() == 1 { "1 picture".into() } else { format!("{} pictures", shown.len()) };
                        part("section", "ot-gl-day")
                            .key(name.clone())
                            .set("aria-label", name.clone())
                            .add(part("h3", "ot-gl-when").say(name).add(part("small", "").say(count)))
                            .add(boxed(at, self.list(at, shown, 0, eye, rules)))
                    });
                    let days: Vec<Part<N>> = days.collect();
                    part("div", "ot-gl-days").key("room").all(days)
                } else {
                    let shown = rooms.into_iter().next().map(|room| room.1).unwrap_or_default();
                    boxed(0, self.list(0, &shown, more, eye, rules)).key("room")
                }
            }
        }
    }

    fn duo<N>(&self, eye: Option<&Eye>, rules: &mut String) -> Part<N> {
        let side = |at: usize| {
            let item = self.items().get(at).cloned().unwrap_or_default();
            let tag = item.title.clone().map(|title| part("span", "ot-gl-tag").say(title));
            part("div", "ot-gl-side").put("role", (!item.says().is_empty()).then(|| "img".into())).put("aria-label", Some(item.says().to_string()).filter(|says| !says.is_empty())).add(picture("ot-gl-img", &item.src, &item)).all(tag)
        };
        let cut = eye.map_or(50.0, |eye| eye.mood.cut.unwrap_or(50.0));
        rules.push_str(&format!("ROOT .ot-gl-duo{{--gl-cut:{cut}%}}"));
        let slider = eye.map(|_| {
            part("input", "")
                .key("cut")
                .set("type", "range")
                .set("min", "0")
                .set("max", "100")
                .set("step", "1")
                .set("value", format!("{cut}"))
                .set("form", "")
                .set("aria-label", self.label.clone().unwrap_or_else(|| "Compare the two pictures".into()))
                .set("aria-valuetext", format!("{}% of the first picture", cut.round()))
                .on("input", act(Deed::Cut))
        });
        part("div", "ot-gl-duo").key("room").add(side(0)).add(side(1)).all(slider).add(part("span", "ot-gl-bar").set("aria-hidden", "true"))
    }

    fn bones<N>(&self, rules: &mut String) -> Part<N> {
        let many = if self.items().is_empty() { self.cols() * 2 } else { self.items().len().min(12) };
        let foot = self.foot() > 0.0;
        let pieces: Vec<Piece> = place::spans(many).into_iter().enumerate().map(|(at, span)| Piece { ratio: [1.5, 0.8, 1.2, 0.7, 1.6, 1.0][at % 6], span }).collect();
        let sheets = place::sheets(&self.plan(), &pieces);
        write(&sheets, 0, rules);
        let bone = |at: usize| part("li", "ot-gl-tile").set("data-n", at.to_string()).put("data-shape", self.shape(at).map(Into::into)).add(part("span", "ot-gl-hit").add(part("span", "ot-gl-pic")).all(foot.then(|| part("span", "ot-gl-line"))));
        part("div", "ot-gl-room ot-gl-bone").key("bones").set("data-room", "0").set("role", "status").set("aria-label", "Loading pictures").set("aria-busy", "true").add(part("ul", "ot-gl-list").set("role", "list").set("aria-hidden", "true").set("data-placed", "").all((0..many).map(bone)))
    }

    fn sizes(&self) -> String {
        let mut out = format!("--gl-h:{};--gl-r:{};--gl-gap:{}px;--gl-min:{}px;--gl-cols:{};--gl-ratio:{:.4};--gl-row:{}px", self.accent(), self.round(), self.gap(), self.plan().min, self.cols(), self.ratio(), self.row());
        if let Some(width) = super::above(self.width, 80.0) {
            out.push_str(&format!(";--gl-wide:{width}px"));
        }
        match self.lay() {
            "marquee" => out.push_str(&format!(";--gl-pace:{}s", super::above(self.seconds, 1.0).unwrap_or(self.items().len().max(4) as f64 * 5.0))),
            "orbit" => out.push_str(&format!(";--gl-pace:{}s", super::above(self.seconds, 1.0).unwrap_or(60.0))),
            _ => {}
        }
        out
    }

    fn wants(&self, live: bool, many: usize) -> Vec<&'static str> {
        let lay = self.lay();
        let mut wants = vec!["tile"];
        let rail = matches!(lay, "carousel" | "coverflow" | "strip");
        if self.placed(live, many) || self.wait() {
            wants.push("placed");
        }
        wants.extend(["flow", "rail"].into_iter().filter(|name| (*name == "rail") == rail));
        wants.extend(["carousel", "coverflow", "strip", "marquee", "accordion", "honeycomb", "polaroid", "orbit", "parallax", "map", "compare", "stack"].into_iter().filter(|name| *name == lay));
        if self.group.is_some() || lay == "timeline" {
            wants.push("days");
        }
        if !self.hovers().is_empty() {
            wants.push("hover");
        }
        if !matches!(self.cap(), "none" | "under" | "over") {
            wants.push("caps");
        }
        let shaped = (0..self.items().len()).any(|at| self.shape(at).is_some());
        for (on, name) in [(self.frame().is_some(), "frames"), (shaped, "shapes"), (self.has("stagger"), "wave"), (self.has("arrive"), "arrive"), (self.wait(), "bones")] {
            if on {
                wants.push(name);
            }
        }
        wants.extend(self.skin());
        wants
    }
}

pub(super) fn write(sheets: &[Sheet], room: usize, rules: &mut String) {
    for sheet in sheets {
        let mut text = format!("ROOT [data-room=\"{room}\"] .ot-gl-list{{height:{}}}", sheet.tall.css());
        for (at, rect) in sheet.rects.iter().enumerate() {
            text.push_str(&format!("ROOT [data-room=\"{room}\"] [data-n=\"{at}\"]{{translate:{} {};width:{};height:{};--gl-drift:{}}}", rect.x.css(), rect.y.css(), rect.w.css(), rect.h.css(), [1.0, 0.35, 1.25, 0.55][rect.col % 4]));
        }
        if sheet.from > 0.0 {
            rules.push_str(&format!("@container ot-gl (min-width:{}px){{{text}}}", sheet.from));
        } else {
            rules.push_str(&text);
        }
    }
}

pub(super) fn draw<N>(p: &Gallery<()>, eye: Option<&Eye>, extra: Extra<N>) -> Part<N> {
    let lay = p.lay();
    let empty = p.items().is_empty();
    let shown = eye.map_or_else(|| p.all(), |eye| eye.shown.to_vec());
    let mut rules = String::new();
    let level = ["h1", "h2", "h3", "h4", "h5", "h6"][usize::from(crate::kit::text::level_of(p.level, 2)) - 1];
    let head = (p.title.is_some() || p.text.is_some() || extra.actions.is_some()).then(|| {
        let words = part("div", "").all(p.title.clone().map(|title| part(level, "").say(title))).all(p.text.clone().map(|text| part("p", "").say(text)));
        part("header", "ot-gl-head").key("head").add(words).all(extra.actions.map(own))
    });
    let bad = p.error.clone().filter(|error| !error.is_empty()).map(|error| {
        let retry = eye.filter(|_| p.onretry.is_some()).map(|_| button("ot-gl-key", act(Deed::Retry)).add(icon(icons::refresh_cw())).say("Try again"));
        part("div", "ot-gl-bad").key("bad").set("role", "alert").add(part("p", "").say(error)).all(retry)
    });
    let mut wants = p.wants(eye.is_some(), shown.len());
    let mut root = part("div", vars(&p.look));
    root = root.all(head).all(bad);
    if let Some(eye) = eye {
        root = root.all(eye.tools(p));
        if ["filter", "search", "sort", "select", "reorder", "delete", "like", "cover", "endless"].into_iter().any(|word| p.has(word)) || p.tags.is_some() || p.acts.is_some() || p.more.is_some() || p.error.is_some() || lay == "stack" {
            wants.extend(["tools", "hands"]);
        }
    }
    let inline = eye.filter(|_| matches!(lay, "inline" | "story"));
    if p.wait() {
        root = root.add(p.bones(&mut rules));
    } else if empty {
        let text = p.empty.clone().unwrap_or_else(|| if p.title.is_some() || extra.add.is_some() { "No pictures yet".into() } else { String::new() });
        let none = !text.is_empty() || extra.add.is_some();
        root = root.all(none.then(|| part("div", "ot-gl-none").key("none").add(sign("", icons::images())).add(part("p", "").say(text)).all(extra.add.map(own))));
    } else if let Some(eye) = inline {
        let (deck, more) = viewer::inline(p, eye);
        rules.push_str(&more);
        wants.extend(["viewer", "inline"]);
        if lay == "story" {
            wants.push("story");
        }
        root = root.add(part("div", "ot-gl-room").key("room").add(deck));
    } else if shown.is_empty() {
        root = root.all(eye.map(|eye| eye.lost(p)));
    } else {
        root = root.add(p.body(shown, eye, &mut rules)).all(extra.add.map(own));
    }
    if let Some(eye) = eye {
        root = root.all(eye.feet(p)).all(eye.dock(p));
    }
    let paged = eye.map_or(true, |eye| !eye.busy());
    root = root.all(if paged { extra.foot } else { Vec::new() }.into_iter().map(own));
    if !extra.kids.is_empty() {
        root = root.add(part("div", "ot-gl-kids").key("kids").all(extra.kids.into_iter().map(own)));
    }
    let mut moving = String::new();
    let pops = eye.is_some() && inline.is_none() && !empty && lay != "compare";
    if let Some(eye) = eye {
        root = root.add(part("span", "sr-only").key("said").set("role", "status").say(eye.said));
        if pops {
            let (view, more) = viewer::popup(p, eye);
            root = root.add(view.key("view"));
            moving = more + &format!("ROOT .ot-gl-tile[data-on]{{anchor-name:--{}}}", eye.anchor()) + &eye.dragged();
            wants.push("viewer");
        }
    }
    let sizes = p.sizes();
    let key = short_hash(&format!("{sizes}{rules}"));
    let place = format!("[data-gl-key=\"{key}\"]");
    let words = p.hovers().join(" ");
    let mut sheet = css::sheet(&wants);
    if p.hovers().contains(&"tilt") {
        sheet.push_str(&fx::css(&["tilt"]).unwrap_or_default());
    }
    sheet.push_str(&format!("@layer components{{ROOT{{{sizes}}}{rules}{moving}}}").replace("ROOT", &place));
    let mut root = root
        .put("id", eye.map(|eye| eye.id.to_string()).or_else(|| p.look.id.clone()))
        .set("data-gl-key", key)
        .set("data-lay", lay)
        .set("data-cap", p.cap())
        .put("data-hover", Some(words).filter(|words| !words.is_empty()))
        .put("data-frame", p.frame().map(Into::into))
        .put("data-skin", p.skin().map(Into::into))
        .when(p.has("stagger"), "data-wave", "")
        .when(p.has("arrive"), "data-arrive", "")
        .when(p.has("select") && eye.is_some(), "data-pickable", "")
        .when(eye.is_some_and(Eye::choosing), "data-choosing", "")
        .add(part("style", "").key("style").say(sheet));
    root.main = !pops;
    root
}
