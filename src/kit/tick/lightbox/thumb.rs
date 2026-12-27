use super::item::{BoxItem, BoxKind};
use super::live::{Deed, Kit, Shown};
use super::{icon, THUMB_IMG};
use crate::icons;
use crate::kit::gallery::view::picture;
use crate::kit::tick::{button, part, whole, Act, Kid, Part};

const PILE: usize = 3;
const FEW: usize = 4;
const LINES: usize = 9;

pub(super) fn sign(kind: BoxKind) -> icons::Icon {
    match kind {
        BoxKind::Picture => icons::image(),
        BoxKind::Video => icons::play(),
        BoxKind::Sound => icons::audio_lines(),
        BoxKind::Web => icons::globe(),
        BoxKind::Pdf => icons::file_text(),
        BoxKind::Code => icons::code(),
        BoxKind::Quote => icons::quote(),
        BoxKind::Pair => icons::columns_2(),
        BoxKind::Spin => icons::rotate_3d(),
        BoxKind::Slot => icons::expand(),
    }
}

pub(super) fn host(address: &str) -> String {
    let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if address.contains("://") { host.trim_start_matches("www.").into() } else { address.rsplit('/').next().unwrap_or_default().into() }
}

fn named(name: &str) -> Option<icons::Icon> {
    Some(match name {
        "zoom" => icons::zoom_in(),
        "play" => icons::play(),
        "expand" => icons::expand(),
        "eye" => icons::eye(),
        "plus" => icons::plus(),
        "arrow" => icons::arrow_up_right(),
        "images" => icons::images(),
        "info" => icons::info(),
        _ => return None,
    })
}

struct Look<'a> {
    kit: &'a Kit,
    now: &'a Shown,
}

impl Look<'_> {
    fn mark<N>(&self, item: &BoxItem) -> Option<Part<N>> {
        let given = self.kit.p.mark.as_deref().map(str::trim);
        if given == Some("none") {
            return None;
        }
        let quiet = item.zooms() || item.shot.src.is_empty();
        let own = given.and_then(named);
        let big = given == Some("play") || given.is_none() && item.kind == BoxKind::Video;
        let shown = given.is_some() || !quiet;
        if item.shot.src.is_empty() && own.is_none() {
            return None;
        }
        let look = own.unwrap_or_else(|| if item.zooms() { icons::zoom_in() } else { sign(item.kind) });
        Some(part("span", "ot-lb-mark").set("aria-hidden", "true").when(shown, "data-shown", "").when(big, "data-big", "").add(icon(look)))
    }

    fn drawn<N>(&self, item: &BoxItem) -> Part<N> {
        let sheet = part("span", "ot-lb-drawn").set("data-kind", item.kind.name()).set("aria-hidden", "true");
        let title = item.shot.title.clone();
        match item.kind {
            BoxKind::Quote => sheet.add(icon(icons::quote())).add(part("span", "").say(item.source.clone())),
            BoxKind::Code => sheet.add(part("span", "ot-lb-dots3")).add(part("code", "").say(item.source.lines().take(LINES).collect::<Vec<&str>>().join("\n"))),
            BoxKind::Web | BoxKind::Pdf => sheet.add(icon(sign(item.kind))).add(part("b", "").say(title.unwrap_or_else(|| host(&item.source)))),
            _ => sheet.add(icon(sign(item.kind))).all(title.map(|title| part("b", "").say(title))),
        }
    }

    fn pic<N>(&self, item: &BoxItem) -> Part<N> {
        if item.shot.src.is_empty() {
            return self.drawn(item);
        }
        let img = picture(THUMB_IMG, &item.shot.src, &item.shot);
        let img = match &item.srcset {
            Some(srcset) => img.set("srcset", srcset.clone()).set("sizes", item.sizes.clone().unwrap_or_else(|| "(max-width:640px) 100vw, 40rem".into())),
            None => img,
        };
        part("span", "ot-lb-pic").add(img)
    }

    fn label(&self, item: &BoxItem) -> String {
        let says = item.told();
        let word = item.kind.word();
        if says == word { format!("Open the {word}") } else if item.zooms() || item.kind == BoxKind::Slot { format!("Open {says}") } else { format!("Open the {word}: {says}") }
    }

    fn hit<N>(&self, at: usize, class: String) -> Part<N> {
        let real = self.kit.mine + at;
        let on = self.now.at == real || at == 0 && !(self.kit.mine..self.kit.mine + self.shown()).contains(&self.now.at);
        let act = |deed: Deed| Act::Box(deed);
        button(&class, act(Deed::Open(real)))
            .set("popovertarget", self.kit.id.clone())
            .set("popovertargetaction", "show")
            .set("aria-haspopup", "dialog")
            .set("id", if at == 0 { format!("{}-thumb", self.kit.id) } else { format!("{}-thumb-{}", self.kit.id, at + 1) })
            .when(on, "data-on", "")
    }

    fn shown(&self) -> usize {
        match self.kit.p.look_name() {
            "row" | "grid" => self.kit.thumbs.min(whole(self.kit.p.most).unwrap_or(FEW).max(1)),
            _ => 1,
        }
    }

    fn cover(&self) -> BoxItem {
        let mut item = self.kit.item(self.kit.mine).cloned().unwrap_or_default();
        let p = &self.kit.p;
        if p.items.is_some() {
            if let Some(src) = &p.src {
                item.shot.src = src.clone();
                item.shot.blur = None;
            }
            for (own, given) in [(&mut item.shot.title, p.title.as_ref().or(p.caption.as_ref())), (&mut item.shot.alt, p.alt.as_ref()), (&mut item.shot.badge, p.badge.as_ref()), (&mut item.shot.length, p.length.as_ref())] {
                if given.is_some() {
                    *own = given.cloned();
                }
            }
        }
        item
    }

    fn thumb<N>(&self, at: usize, item: &BoxItem, more: usize, small: bool) -> Part<N> {
        let p = &self.kit.p;
        let show = if small { "none" } else { p.show() };
        let tilt = p.hover() == "tilt" && !small;
        let framed = p.frame().is_some() && !small;
        let class = format!("{} ot-lb-thumb", if framed { p.framed_classes() } else { p.thumb_classes() });
        let label = if more > 0 { format!("{}, and {more} more", self.label(item)) } else { self.label(item) };
        let title = || item.shot.title.clone();
        let over = title().filter(|_| matches!(show, "over" | "hover")).map(|title| part("span", "ot-lb-over").add(part("b", "").say(title)).all(item.shot.author.clone().or_else(|| item.shot.text.clone()).map(|text| part("small", "").say(text))));
        let ratio = if small { None } else { p.ratio() };
        let hit = self
            .hit(at, class)
            .set("aria-label", label)
            .set("data-hover", p.hover())
            .when(small, "data-small", "")
            .put("data-frame", p.frame().filter(|_| !small).map(Into::into))
            .put("data-show", (show != "none").then(|| show.into()))
            .put("data-ar", ratio)
            .when(tilt, "data-fx", "tilt")
            .all(tilt.then(|| part("span", "ot-zone").set("aria-hidden", "true").all((0..15).map(|_| part("i", "")))))
            .add(self.pic(item));
        let count = (more > 0).then(|| part("span", "ot-lb-rest").set("aria-hidden", "true").say(format!("+{more}")));
        let mark = if more > 0 { None } else { self.mark(item) };
        let badge = item.shot.badge.clone().filter(|_| !small).map(|badge| part("span", "ot-lb-badge").say(badge));
        let length = item.shot.length.clone().map(|length| part("span", "ot-lb-length").say(length));
        let under = title().filter(|_| show == "under").map(|title| part("span", "ot-lb-under").say(title));
        hit.all(over).all(mark).all(badge).all(length).all(count).all(under.filter(|_| framed))
    }

    fn pile<N>(&self) -> Part<N> {
        let many = self.kit.items.len();
        let back = self.kit.items.iter().enumerate().skip(1).take(PILE - 1).rev();
        let backs = back.map(|(at, item)| part("span", "ot-lb-leaf").set("data-leaf", at.to_string()).set("aria-hidden", "true").add(self.pic(item)));
        let count = part("span", "ot-lb-sum").set("aria-hidden", "true").add(icon(icons::images())).say(many.to_string());
        part("div", "ot-lb-pile").all(backs).add(self.thumb(0, &self.cover(), 0, false)).add(count)
    }

    fn set<N>(&self, look: &'static str) -> Part<N> {
        let shown = self.shown();
        let rest = self.kit.items.len().saturating_sub(self.kit.mine + shown);
        let rest = if self.kit.thumbs > shown { rest } else { 0 };
        let all = (0..shown).filter_map(|at| Some(self.thumb(at, self.kit.item(self.kit.mine + at)?, if at + 1 == shown { rest } else { 0 }, true)));
        part("div", "ot-lb-set").set("data-set", look).set("data-many", shown.to_string()).set("role", "group").set("aria-label", self.kit.p.label.clone().unwrap_or_else(|| "Pictures".into())).all(all)
    }
}

pub(super) fn opener<N>(kit: &Kit, now: &Shown, trigger: Option<N>, rules: &mut String) -> Option<Kid<N>> {
    if let Some(trigger) = trigger {
        return Some(Kid::Own(trigger));
    }
    if kit.items.is_empty() {
        return None;
    }
    let look = Look { kit, now };
    if let Some(ratio) = kit.p.ratio() {
        rules.push_str(&format!("ROOT [data-ar=\"{ratio}\"]{{aspect-ratio:{ratio}}}"));
    }
    let made = match kit.p.look_name() {
        "hidden" => return None,
        "link" => {
            let mark = kit.p.mark.as_deref().and_then(named).map(|look| part("span", "ot-lb-glyph").set("aria-hidden", "true").add(icon(look)));
            let class = crate::tw("ot-lb-link", kit.p.thumb_class.as_deref());
            look.hit(0, class).all(mark).say(kit.p.text.clone().unwrap_or_default())
        }
        "stack" if kit.items.len() > 1 => look.pile(),
        name @ ("row" | "grid") if kit.thumbs > 1 => look.set(name),
        _ => {
            let item = look.cover();
            let thumb = look.thumb(0, &item, 0, false);
            match item.shot.title.clone().filter(|_| kit.p.show() == "under" && kit.p.frame().is_none()) {
                Some(title) => {
                    let more = item.shot.author.clone().or_else(|| item.shot.text.clone()).map(|text| part("small", "").say(text));
                    part("figure", "ot-lb-figure").add(thumb).add(part("figcaption", "").add(part("b", "").say(title)).all(more))
                }
                None => thumb,
            }
        }
    };
    Some(Kid::Part(made.key("opener")))
}
