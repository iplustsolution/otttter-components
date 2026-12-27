use super::live::{Deed, Kit, Mood};
use super::{formula, Callout};
use crate::kit::alert::draw::{face, full, hushed, icon, tint_of, HEADS};
use crate::kit::alert::sign::Sign;
use crate::kit::alert::words::say;
use crate::kit::ink;
use crate::kit::prose::inline::{read, Mark, Span};
use crate::kit::prose::link::Refs;
use crate::kit::cx;
use crate::kit::tick::quote::item::rtl;
use crate::kit::tick::{callout_css as css, part, Act, Kid, Part};
use crate::{icons, Color, Strs, Variant};

struct Scene<'a> {
    kit: &'a Kit,
    mood: &'a Mood,
    rich: bool,
    group: String,
}

impl Scene<'_> {
    fn said(&self, name: &str) -> Option<bool> {
        self.mood.said.filter(|(known, ..)| *known == name).map(|(_, good, _)| good)
    }
}

pub fn ticked(text: &str) -> (bool, &str) {
    let rest = text.trim_start();
    match (rest.strip_prefix("[x]").or_else(|| rest.strip_prefix("[X]")), rest.strip_prefix("[ ]")) {
        (Some(rest), _) => (true, rest.trim_start()),
        (_, Some(rest)) => (false, rest.trim_start()),
        _ => (false, rest),
    }
}

pub fn lines<N>(text: String) -> Vec<Kid<N>> {
    if ["`", "**", "]("].iter().any(|sign| text.contains(sign)) {
        spans(read(&text, &Refs::default(), false))
    } else {
        vec![Kid::Text(text)]
    }
}

fn spans<N>(from: Vec<Span>) -> Vec<Kid<N>> {
    let mut out = Vec::new();
    for span in from {
        match span {
            Span::Text(text) | Span::Image { alt: text, .. } => out.push(Kid::Text(text)),
            Span::Break => out.push(Kid::Text(" ".into())),
            Span::Note(label) => out.push(Kid::Text(format!("[^{label}]"))),
            Span::Code(text) => out.push(part("code", "").say(text).into()),
            Span::Small(tag, text) => out.push(part(tag, "").say(text).into()),
            Span::Mark(mark, kids) => {
                let tag = match mark {
                    Mark::Strong => "strong",
                    Mark::Em => "em",
                    Mark::Del => "del",
                    Mark::High => "mark",
                };
                out.push(part(tag, "").all(spans(kids)).into());
            }
            Span::Link { to: Some(to), title, kids } => out.push(part("a", "").set("href", to).put("title", title).all(spans(kids)).into()),
            Span::Link { kids, .. } => out.extend(spans(kids)),
        }
    }
    out
}

impl<N> Callout<N> {
    fn word(&self, key: &str) -> &'static str {
        say(self.lang.as_deref(), key)
    }

    fn kind_name(&self) -> String {
        self.name.clone().unwrap_or_else(|| {
            let known = match self.color() {
                _ if self.term.is_some() => "definition",
                Color::Success => "success",
                Color::Warning => "warning",
                Color::Danger => "danger",
                _ => "note",
            };
            self.word(self.own_kind().map_or(known, |kind| kind.name)).to_string()
        })
    }

    fn labelled(&self) -> bool {
        self.has("named") || self.term.is_some() || self.name.is_some() && !self.has("tab") && !self.has("corner")
    }

    fn quoted(&self) -> bool {
        self.own_kind().is_some_and(|kind| kind.name == "quote")
    }

    fn own_title(&mut self) -> Option<String> {
        let kind = self.own_kind();
        let labelled = self.quoted() || self.has("tab") || self.has("corner") || self.labelled();
        self.title.take().or_else(|| kind.filter(|_| !labelled).map(|kind| self.word(kind.name).to_string())).and_then(full)
    }

    fn mark(&mut self, titled: bool) -> Option<Part<N>> {
        if self.has("numbered") || self.number.is_some() {
            let own = self.number.take();
            let sign = part("span", crate::tw("ot-as-num", self.icon_class.as_deref())).when(own.is_none(), "data-as-count", "").all(own.map(Kid::Text));
            return Some(part("span", "inline-flex h-[1lh] shrink-0 items-center").add(sign));
        }
        if self.has("big") || self.has("tab") {
            return None;
        }
        let large = !titled && self.quoted();
        let class = if large { crate::tw(&self.icon_classes(), Some("[&_svg]:size-[1.7em]")) } else { self.icon_classes() };
        self.icon_now().map(|visual| hushed(class, icon(visual)))
    }

    fn back_part(&mut self) -> Option<Part<N>> {
        let back = self.back.take()?;
        Some(part("a", "ot-as-back").set("href", back).set("aria-label", self.word("back")).add(icon(icons::corner_down_left())))
    }

    fn gap(&self, titled: bool) -> &'static str {
        if titled && self.skin() != Some("paper") {
            "mt-1"
        } else {
            ""
        }
    }

    fn text_part(&mut self, titled: bool) -> Option<Part<N>> {
        let text = self.text.take().and_then(full)?;
        let back = self.back_part();
        let words = lines(text);
        let marks = !matches!(words.as_slice(), [Kid::Text(_)]);
        Some(part("p", cx(&[self.gap(titled), &self.text_classes(marks)])).all(words).all(back))
    }

    fn own_part(&mut self, titled: bool) -> Option<Part<N>> {
        let kids = std::mem::take(&mut self.kids);
        (!kids.is_empty()).then(|| part("div", cx(&[self.gap(titled), &self.text_classes(true)])).all(kids.into_iter().map(Kid::Own)))
    }

    pub fn draw(mut self, kit: &Kit, mood: &Mood, rich: bool) -> Part<N> {
        for list in [&mut self.points, &mut self.steps, &mut self.checks, &mut self.dos, &mut self.donts] {
            *list = list.take().filter(|list| !list.0.is_empty());
        }
        let seed = [&self.title, &self.text, &self.anchor, &self.vote].into_iter().flatten().fold(String::new(), |seed, part| seed + part);
        let scene = Scene { kit, mood, rich, group: self.look.id_or("vote", &seed) };
        let styled = self.styled() || kit.onvote.is_some();
        let tint = self.tint.as_deref().and_then(tint_of);
        self.tint = tint.as_ref().map(|(name, ..)| name.clone());
        let mut root = part("div", self.root_class(styled))
            .set("role", "note")
            .put("id", self.look.id.take().or_else(|| self.anchor.clone()))
            .put("lang", self.lang.clone())
            .when(rtl(self.lang.as_deref()), "dir", "rtl");
        root.main = true;
        if !styled {
            return self.plain(root);
        }
        let root = root
            .put("data-as", self.layout().map(Into::into))
            .put("data-as-skin", self.skin().map(Into::into))
            .put("data-al-tint", self.tint.clone())
            .put("data-as-bar", self.barred().map(|_| self.bar_name().unwrap_or("solid").into()))
            .when(matches!(self.look.variant, Some(Variant::Outline | Variant::Ghost | Variant::Link | Variant::Gradient)) && self.skin().is_none() && self.layout().is_none(), "data-as-edge", "")
            .put("data-as-full", self.filled().map(Into::into))
            .when(self.has("drawn"), "data-as-drawn", "")
            .when(self.has("numbered") && self.number.is_none(), "data-as-counted", "")
            .when(self.quoted(), "data-as-kind", "quote");
        let root = root.all(self.ornament());
        let title = self.own_title();
        let named = title.is_some() || self.term.is_some();
        for part in [&mut self.name, &mut self.badge, &mut self.since, &mut self.stamp] {
            *part = part.take().and_then(full);
        }
        let titled = named || self.labelled() || self.badge.is_some() || self.since.is_some() || self.stamp.is_some();
        let folds = named && (self.has("fold") || self.has("closed"));
        let root = if titled {
            let head = self.head(&scene, title, folds);
            let body = self.body(&scene, true);
            if folds {
                let summary = Part { tag: "summary", ..head }.add(hushed("ot-as-turn", icon(icons::chevron_down())));
                root.add(part("details", "ot-as-fold").when(!self.has("closed"), "open", "").add(summary).add(body))
            } else {
                root.add(head).add(body)
            }
        } else {
            let mark = self.mark(false);
            let bare = mark.is_none();
            let body = self.body(&scene, false);
            if bare { root.add(body) } else { root.add(part("div", "ot-as-row").all(mark).add(body)) }
        };
        let root = root.all(self.foot(&scene));
        let style = css::sheet(&root, tint.as_ref());
        root.add(part("style", "").say(style))
    }

    fn plain(mut self, root: Part<N>) -> Part<N> {
        let title = self.own_title();
        let titled = title.is_some();
        let mark = self.mark(titled);
        let Some(title) = title else {
            let (text, own) = (self.text_part(false), self.own_part(false));
            return match mark {
                Some(mark) => root.add(part("div", "flex items-start gap-2.5").add(mark).add(part("div", "min-w-0 flex-1").all(text).all(own))),
                None => root.all(text).all(own),
            };
        };
        let head = part(self.level_tag(), self.title_classes()).all(mark).add(part("span", "min-w-0").all(lines(title)));
        let (text, own) = (self.text_part(titled), self.own_part(titled));
        root.add(head).all(text).all(own)
    }

    fn level_tag(&self) -> &'static str {
        self.level.map_or("p", |level| HEADS[(level.get() as usize).clamp(2, 6) - 2])
    }

    fn ornament(&mut self) -> Vec<Part<N>> {
        let mut out = Vec::new();
        if self.has("tab") || self.has("corner") {
            let class = if self.has("tab") { "ot-as-tab" } else { "ot-as-corner" };
            let mark = if self.has("tab") { self.icon_now().map(|visual| hushed("ot-as-mini", icon(visual))) } else { None };
            out.push(part("p", crate::tw(class, self.name_class.as_deref())).all(mark).say(self.kind_name()));
        }
        if self.has("big") {
            out.extend(self.icon_now().map(|visual| hushed("ot-as-big", hushed("", icon(visual)))));
        }
        if self.skin() == Some("aurora") {
            out.push(part("span", "ot-as-sky").set("aria-hidden", "true").all((0..2).map(|_| part("i", ""))));
        }
        out
    }

    fn head(&mut self, scene: &Scene<'_>, title: Option<String>, folds: bool) -> Part<N> {
        let mut mark = self.mark(true);
        let label = self.labelled().then(|| self.kind_name());
        let term = self.term.take().map(|term| {
            let spoken = self.spoken.take().map(|spoken| part("span", "ot-as-spoken").say(spoken));
            part("p", crate::tw("ot-as-term", self.title_class.as_deref())).add(part("dfn", "").say(term)).all(spoken)
        });
        if term.is_some() {
            mark = None;
        }
        let title = title.map(|title| {
            let words = part("span", "min-w-0").all(lines(title));
            let mark = mark.take();
            part(if folds && self.level.is_none() { "span" } else { self.level_tag() }, self.title_classes()).all(mark).add(words)
        });
        let badge = self.badge.take().map(|badge| part("span", crate::tw("ot-as-chip", self.badge_class.as_deref())).say(badge));
        let since = self.since.take().map(|since| part("span", "ot-as-since").say(format!("{} {since}", self.word("since"))));
        let stamp = self.stamp.take().map(|stamp| part("span", "ot-as-stamp").say(stamp));
        let link = self.anchor.clone().map(|id| self.hash(scene, id));
        let back = if self.text.is_none() { self.back_part() } else { None };
        let extra: Vec<Part<N>> = [badge, since, stamp, link, back].into_iter().flatten().collect();
        let line = if extra.is_empty() && !folds { title } else { Some(part("div", "ot-as-line").all(mark.take()).all(title).all(extra)) };
        let name = label.map(|label| part("p", crate::tw("ot-as-name", self.name_class.as_deref())).all(mark).say(label));
        part("div", crate::tw("ot-as-head", self.head_class.as_deref())).all(name).all(term).all(line.filter(|line| !line.kids.is_empty()))
    }

    fn hash(&self, scene: &Scene<'_>, id: String) -> Part<N> {
        if !(scene.rich && self.has("copy")) {
            return part("a", "ot-as-hash").set("href", format!("#{id}")).set("aria-label", self.word("link")).add(icon(icons::link()));
        }
        let (sign, told) = self.copy_mark(scene, "link");
        part("button", "ot-as-hash").set("type", "button").set("aria-label", told).put("data-as-said", scene.said("link").map(|good| if good { "yes" } else { "no" }.into())).on("click", Act::Callout(Deed::Copy("link"))).add(sign)
    }

    fn copy_mark(&self, scene: &Scene<'_>, name: &'static str) -> (Kid<N>, &'static str) {
        match scene.said(name) {
            Some(true) => (icon(icons::check()), self.word("copied")),
            Some(false) => (icon(icons::x()), self.word("refused")),
            None if name == "link" => (icon(icons::link()), self.word("link")),
            None => (icon(icons::copy()), self.word("copy")),
        }
    }

    fn body(&mut self, scene: &Scene<'_>, titled: bool) -> Part<N> {
        let text = self.text_part(titled);
        let own = self.own_part(titled);
        let math = self.formula.take().map(|formula| part("div", "ot-as-math").set("role", "math").set("aria-label", formula.clone()).add(part("div", "").set("aria-hidden", "true").all(formula::draw(formula::read(&formula)))));
        let points = self.points.take().map(|points| part("ul", "ot-as-points").all(points.0.into_iter().map(|point| part("li", "").all(lines(point)))));
        let steps = self.steps.take().map(|steps| part("ol", "ot-as-steps").all(steps.0.into_iter().map(|step| part("li", "").all(lines(step)))));
        let checks = self.checks_part(scene);
        let code = self.code_part(scene);
        let pair = self.pair();
        let compare = self.compare.take().map(|sides| part("dl", "ot-as-cols").all(sides.0.into_iter().map(|(name, text)| part("div", "").add(part("dt", "").say(name)).add(part("dd", "").all(lines(text))))));
        let media = self.media.take().map(|media| part("div", crate::tw("ot-as-media", self.media_class.as_deref())).add(Kid::Own(media)));
        let more = self.link.take().map(|link| {
            let text = self.more.take().unwrap_or_else(|| self.word("details").into());
            part("p", "ot-as-more").add(part("a", crate::tw("ot-as-link", self.link_class.as_deref())).set("href", link).say(text).add(icon(icons::arrow_right())))
        });
        let see = self.see_part();
        let all = [text, own, math, points, steps, checks, code, pair, compare, media, more, see];
        let body = part("div", crate::tw(if self.has("columns") { "ot-as-body ot-as-wrap" } else { "ot-as-body" }, self.body_class.as_deref())).all(all.into_iter().flatten());
        match self.picture() {
            Some(picture) => part("div", "ot-as-flow").add(body).add(picture),
            None => body,
        }
    }

    fn picture(&mut self) -> Option<Part<N>> {
        let src = self.image.take()?;
        let alt = self.alt.take().unwrap_or_default();
        let shown = part("span", crate::tw("ot-as-pic", self.media_class.as_deref())).add(part("img", "").set("src", src).set("alt", alt).set("loading", "lazy").set("decoding", "async"));
        Some(part("figure", "ot-as-figure").add(shown).all(self.caption.take().map(|caption| part("figcaption", "").say(caption))))
    }

    fn checks_part(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        let checks = self.checks.take()?.0;
        let all = checks.len();
        let on = scene.kit.ticks(scene.mood);
        let rows = checks.iter().enumerate().map(|(at, text)| {
            let input = part("input", "").set("type", "checkbox").when(on.contains(&at), "checked", "");
            let heard = scene.rich || scene.kit.oncheck.is_some();
            let input = if heard { input.on("change", Act::Callout(Deed::Tick(at))) } else { input };
            let mark = part("i", "").set("aria-hidden", "true").add(Kid::Draw("<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M3.6 8.5l2.9 2.9 5.9-6.6\"/></svg>".into()));
            part("li", "").add(part("label", "").add(input).add(mark).add(part("span", "").add(part("span", "").all(lines(ticked(text).1.to_string())))))
        });
        let list = part("ul", "ot-as-checks").all(rows);
        let sum = part("p", "ot-as-sum").set("aria-hidden", "true").set("data-as-of", format!("/{all}")).set("data-as-end", self.word("finished"));
        Some(part("div", "ot-as-tally").set("data-as-list", "").add(list).add(sum))
    }

    fn code_part(&mut self, scene: &Scene<'_>) -> Option<Part<N>> {
        let code = self.code.take()?;
        let lang = self.code_lang.take();
        let known = match lang.as_deref() {
            Some(name) => ink::find(name),
            None => ink::guess(&code),
        };
        let mut body = part("code", "");
        match known {
            Some(known) => {
                for (row, line) in ink::read(&code, known.name).into_iter().enumerate() {
                    if row > 0 {
                        body = body.say("\n");
                    }
                    body = body.all(line.into_iter().map(|(ink, words)| match ink.class() {
                        "" => Kid::Text(words.to_string()),
                        class => part("span", class).say(words).into(),
                    }));
                }
            }
            None => body = body.say(code),
        }
        let copy = (scene.rich && self.has("copy")).then(|| {
            let (sign, told) = self.copy_mark(scene, "code");
            part("button", "ot-as-copy").set("type", "button").put("data-as-said", scene.said("code").map(|good| if good { "yes" } else { "no" }.into())).on("click", Act::Callout(Deed::Copy("code"))).add(sign).add(part("span", "").set("role", "status").say(told))
        });
        let paper = if matches!(self.skin(), Some("neon" | "terminal" | "blueprint" | "chalk")) { ink::NIGHT } else { ink::PAPER };
        let frame = part("div", crate::tw(&cx(&["ot-as-code", paper]), self.code_class.as_deref()));
        Some(frame.add(part("pre", "").set("tabindex", "0").set("role", "group").set("aria-label", self.word("example")).add(body)).all(copy))
    }

    fn pair(&mut self) -> Option<Part<N>> {
        let side = |good: bool, name: String, list: Strs| {
            let sign = if good { Sign::Done } else { Sign::Stop };
            let title = part("p", "").add(hushed("", Kid::Draw(sign.svg("var(--as-in)")))).say(name);
            part("div", "").set("data-as-good", if good { "yes" } else { "no" }).add(title).add(part("ul", "").all(list.0.into_iter().map(|line| part("li", "").all(lines(line)))))
        };
        let dos = self.dos.take().map(|list| side(true, self.dos_title.take().unwrap_or_else(|| self.word("do").into()), list));
        let donts = self.donts.take().map(|list| side(false, self.donts_title.take().unwrap_or_else(|| self.word("dont").into()), list));
        (dos.is_some() || donts.is_some()).then(|| part("div", "ot-as-pair").all(dos).all(donts))
    }

    fn see_part(&mut self) -> Option<Part<N>> {
        let links = self.see.take()?.0;
        let title = self.see_title.take().unwrap_or_else(|| self.word("see").into());
        let rows = links.into_iter().map(|(name, href)| part("li", "").add(part("a", "").set("href", href).add(part("span", "").say(name)).add(icon(icons::arrow_right()))));
        Some(part("div", "ot-as-see").add(part("p", "").say(title)).add(part("ul", "").all(rows)))
    }

    fn foot(&mut self, scene: &Scene<'_>) -> Vec<Part<N>> {
        let author = (self.by.is_some() || self.avatar.is_some()).then(|| {
            let name = self.by.take().unwrap_or_default();
            let role = self.role.take().map(|role| part("span", "ot-as-role").say(role));
            let shown = face(&name, "ot-as-face", self.avatar.take());
            part("div", "ot-as-by").add(shown).add(part("p", "").add(part("b", "").say(name)).all(role))
        });
        let footer = self.footer.take().map(|footer| part("div", crate::tw("ot-as-foot", self.footer_class.as_deref())).add(Kid::Own(footer)));
        let vote = (self.has("helpful") || self.vote.is_some() || scene.kit.onvote.is_some()).then(|| self.vote_part(scene));
        [author, footer, vote].into_iter().flatten().collect()
    }

    fn vote_part(&mut self, scene: &Scene<'_>) -> Part<N> {
        let ask = self.vote.take().unwrap_or_else(|| self.word("helpful").into());
        let thanks = self.thanks.take().unwrap_or_else(|| self.word("thanks").into());
        let heard = scene.rich || scene.kit.onvote.is_some();
        let choice = |good: bool| {
            let input = part("input", "").set("type", "radio").set("name", scene.group.clone()).when(scene.mood.vote == Some(good), "checked", "");
            let input = if heard { input.on("change", Act::Callout(Deed::Vote(good))) } else { input };
            let thumb = if good { icon(icons::thumbs_up()) } else { icon(icons::thumbs_down()) };
            part("label", "").add(input).add(hushed("", thumb)).say(self.word(if good { "yes" } else { "no" }))
        };
        part("div", "ot-as-vote")
            .set("role", "radiogroup")
            .set("aria-label", ask.clone())
            .add(part("p", "").set("aria-hidden", "true").say(ask))
            .add(choice(true))
            .add(choice(false))
            .add(part("p", "ot-as-thanks").set("role", "status").add(part("span", "").say(thanks)))
    }
}
