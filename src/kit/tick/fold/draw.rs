use super::live::{Deed, Kit, Mood, Pane};
use super::words::{say, told, FoldWord};
use super::{clean, hues, marked, paint, slug, Accordion, Fold, FoldRow, RowKind, SKINS, TONES};
use crate::kit::cx;
use crate::kit::many_css::hue;
use crate::kit::menu::address;
use crate::kit::tick::fold_css::{sheet, Wants};
use crate::kit::tick::{button, part, sign, Act, Kid, Part};
use crate::{icons, Color, Look, Variant};

const HEAD: &str = "ot-ac-s outline-none focus-visible:outline-2 focus-visible:outline-offset-[var(--ac-oo,4px)] focus-visible:outline-[color:var(--ac-h,currentColor)]";
const PRESS: &str = "outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--ac-h,currentColor)]";
const PIECES: usize = 40;

fn press<N>(class: &str, deed: Deed) -> Part<N> {
    button(&cx(&[class, PRESS]), Act::Accord(deed))
}

fn round(look: &Look) -> Option<String> {
    look.radius.map(|radius| radius.pick(["0", "sm", "md", "lg", "xl", "full"]).to_string())
}

fn size(look: &Look) -> Option<String> {
    (look.sized || look.pick([true, true, false, true, true])).then(|| look.pick(["xs", "sm", "md", "lg", "xl"]).to_string())
}

fn dyed(look: &Look) -> Option<String> {
    look.color.filter(|color| *color != Color::Default).map(|color| hue(color).to_string())
}

fn style<N>(css: String) -> Part<N> {
    part("style", "").set("data-ac-css", "").add(Kid::Text(css))
}

fn prose<N>(text: &str) -> Vec<Part<N>> {
    text.split("\n\n").map(str::trim).filter(|piece| !piece.is_empty()).map(|piece| part("p", "").say(piece)).collect()
}

fn sentinel<N>(key: &str, open: bool) -> Part<N> {
    part("i", "ot-ac-w").set("aria-hidden", "true").set("data-ac-at", if open { "on" } else { "off" }).on("animationstart", Act::Accord(Deed::Seen(key.into(), open)))
}

pub fn sentinels<N>(key: &str) -> [Part<N>; 2] {
    [sentinel(key, true), sentinel(key, false)]
}

pub fn done_word<N>(word: &str) -> Part<N> {
    part("span", "ot-ac-v").say(word)
}

pub fn anchored<N>(id: &str) -> Part<N> {
    part("span", "ot-ac-at").set("id", id)
}

pub fn anchor_link<N>(id: &str, label: &str) -> Part<N> {
    part("a", cx(&["ot-ac-link", PRESS])).set("href", format!("#{id}")).set("aria-label", label).set("title", label).add(sign("", icons::link()))
}

impl<N> Fold<N> {
    pub fn off(&self) -> bool {
        self.look.has("disabled") || self.disabled == Some(true)
    }

    pub fn key(&self) -> String {
        clean(&self.value.clone().or_else(|| self.look.id.clone()).unwrap_or_else(|| slug(self.title.as_deref().unwrap_or_default())))
    }

    pub fn draw(mut self, alone: bool, tied: bool, under: Option<Part<N>>) -> Part<N> {
        let (key, off) = (self.key(), self.off());
        let open = self.opened.unwrap_or_else(|| self.look.has("open")) && !off;
        let busy = self.busy == Some(true) || self.look.has("busy");
        let name = self.mark.take();
        let look = self.look.variant.and_then(|variant| paint(Some(variant)));
        let deep = self.look.has("anchor");
        let id = self.look.id.take();
        let wants = Wants { hues: dyed(&self.look).into_iter().collect(), ..Wants::default() };
        let mut root = part("details", self.look.finish(&cx(&["ot-ac-f", TONES])))
            .set("data-ac-f", key.clone())
            .put("data-ac-hue", dyed(&self.look))
            .put("data-ac-size", size(&self.look))
            .put("data-ac-round", round(&self.look))
            .put("data-ac-look", look.map(Into::into))
            .put("name", self.group.take())
            .put("id", id.clone().filter(|_| !deep))
            .when(open, "open", "")
            .when(off, "data-ac-off", "")
            .when(tied, "data-ac-tied", "")
            .when(busy, "data-ac-busy", "")
            .when(busy, "aria-busy", "true")
            .when(self.look.has("peek"), "data-ac-peek", "");
        root.main = true;

        let (sign_name, svg) = marked(name.as_deref().unwrap_or("chevron"));
        let note = self.why.take().filter(|_| off).or_else(|| self.note.take());
        let words = part("span", "ot-ac-t")
            .set("data-ac-t", "")
            .add(part("span", crate::tw("ot-ac-q", self.title_class.as_deref())).set("data-ac-q", "").say(self.title.take().unwrap_or_default()))
            .all(note.map(|note| part("span", "ot-ac-n").say(note)));
        let mark = part("span", "ot-ac-m").set("aria-hidden", "true").set("data-ac-m", sign_name).when(name.is_some(), "data-ac-own", "").add(Kid::Draw(svg.into()));
        let head = part("summary", crate::tw(HEAD, self.summary_class.as_deref()))
            .when(off, "aria-disabled", "true")
            .when(off, "tabindex", "-1")
            .when(self.look.has("left"), "data-ac-left", "")
            .all(self.icon.take().map(|icon| sign(&crate::tw("ot-ac-i", self.icon_class.as_deref()), icon)))
            .add(words)
            .all(self.end.take().map(|text| part("span", "ot-ac-e").say(text)))
            .all(self.badge.take().map(|text| part("span", "ot-ac-g").say(text)))
            .add(mark)
            .all((tied && !off).then(|| sentinels(&key)).into_iter().flatten());

        let mut inner = part("div", "ot-ac-x").set("data-ac-x", "").all(prose(&self.text.take().unwrap_or_default()));
        inner.kids.extend(std::mem::take(&mut self.kids).into_iter().map(Kid::Own));
        let picture = self.picture.take().and_then(|src| address(&src)).map(|src| {
            part("figure", "ot-ac-pic").add(part("img", "").set("src", src).set("alt", self.alt.take().unwrap_or_default()))
        });
        let body = part("div", crate::tw("ot-ac-b", self.body_class.as_deref()))
            .set("data-ac-b", "")
            .all(id.filter(|_| deep).map(|id| anchored(&id)))
            .add(inner)
            .all(picture)
            .all(under)
            .all(self.actions.take().map(|own| part("div", "ot-ac-acts").add(Kid::Own(own))));
        root.add(head).add(body).all(alone.then(|| style(sheet(&wants))))
    }
}

impl<N> FoldRow<N> {
    pub fn draw(self, item_class: Option<&str>, level: Option<usize>) -> Part<N> {
        let FoldRow { kind, mut fold, rows } = self;
        if kind == RowKind::Title {
            return part("p", "ot-ac-h").put("role", level.map(|_| "heading".into())).put("aria-level", level.map(|level| level.saturating_sub(1).clamp(2, 6).to_string())).say(fold.title.unwrap_or_default());
        }
        fold.look.class = Some(cx(&[item_class.unwrap_or_default(), fold.look.class.as_deref().unwrap_or_default()])).filter(|class| !class.is_empty());
        let under = (!rows.is_empty()).then(|| part("div", "ot-ac-in").all(rows.into_iter().map(|row| row.draw(None, level))));
        fold.draw(false, false, under)
    }
}

impl<N> Accordion<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    fn columns(&self) -> Option<usize> {
        self.columns.map(|columns| columns.get().clamp(1.0, 3.0) as usize).filter(|columns| *columns > 1)
    }

    fn flush(&self) -> bool {
        let asked = self.has("flush") || matches!(self.look.variant, Some(Variant::Ghost | Variant::Link));
        self.has("timeline") || asked && self.skin().is_none()
    }

    pub fn surface(&self) -> Option<&'static str> {
        (!self.flush()).then(|| paint(self.look.variant).unwrap_or("outline"))
    }

    pub fn cards(&self) -> bool {
        !self.flush() && (self.has("separate") || self.has("lift") || self.columns().is_some())
    }

    pub fn rows(&mut self) -> Vec<Part<N>> {
        let level = self.level();
        let class = self.item_class.clone();
        self.items.take().unwrap_or_default().0.into_iter().map(|row| row.draw(class.as_deref(), level)).collect()
    }

    fn level(&self) -> Option<usize> {
        self.level.map(|level| level.get().clamp(2.0, 6.0) as usize)
    }

    pub fn kit(&mut self, uid: &str, panes: Vec<Pane>, live: bool) -> Kit {
        let first = self.value.map(|first| first.get().max(0.0).round() as usize);
        let numbers = self.numbers.clone().or_else(|| self.has("numbered").then(|| "1".to_string()));
        Kit {
            uid: self.look.id_with("accordion", uid),
            panes,
            live,
            single: self.has("single") || self.has("stage"),
            anchors: self.has("anchors"),
            schema: self.has("schema"),
            checklist: self.has("checklist"),
            helpful: self.has("helpful"),
            arrows: self.has("arrows"),
            stage: self.has("stage"),
            level: self.level(),
            numbers: numbers.or_else(|| self.has("checklist").then(|| "1".to_string())),
            cards: self.surface().filter(|_| self.cards()),
            mark: self.mark.clone(),
            show: self.show.map(|show| show.get().max(1.0) as usize),
            lang: self.lang.clone(),
            remember: self.remember.clone().filter(|name| !name.trim().is_empty()),
            tied: self.tied.take(),
            ticked: self.done.take(),
            change: self.change.take(),
            onopen: self.onopen.take(),
            ondone: self.ondone.take(),
            onvote: self.onvote.take(),
        }
        .settle(first)
    }

    fn top(&mut self, kit: &Kit, mood: &Mood) -> Option<Part<N>> {
        let lang = self.lang.clone();
        let lang = lang.as_deref();
        let title = self.title.take().map(|title| {
            let level = kit.level.map(|level| level.saturating_sub(1).max(2));
            part("p", crate::tw("ot-ac-name", self.title_class.as_deref())).set("id", format!("{}-name", kit.uid)).put("role", level.map(|_| "heading".into())).put("aria-level", level.map(|level| level.to_string())).say(title)
        });
        let text = self.text.take().map(|text| part("p", "ot-ac-sub").say(text));
        let words = (title.is_some() || text.is_some()).then(|| part("div", "ot-ac-head").all(title).all(text));
        let find = self.has("search").then(|| self.find(kit, mood));
        let many = !kit.single && kit.steps().len() > 1;
        let all = (self.has("expand") && many).then(|| {
            let open = kit.all_open(mood);
            press("ot-ac-all", Deed::All).add(sign("", icons::chevrons_up_down())).add(part("span", "").say(say(lang, if open { FoldWord::Collapse } else { FoldWord::Expand })))
        });
        let progress = kit.checklist.then(|| {
            let (n, m) = kit.tally(mood);
            let said = told(lang, FoldWord::Tally, n, m);
            let shown = m.min(PIECES);
            let lit = (n * shown).checked_div(m).unwrap_or(0);
            let bar = part("span", "ot-ac-bar").set("role", "progressbar").set("aria-valuemin", "0").set("aria-valuemax", m.to_string()).set("aria-valuenow", n.to_string()).set("aria-label", said.clone());
            part("div", "ot-ac-pace").when(m > 0 && n == m, "data-ac-all", "").add(bar.all((0..shown).map(|at| part("i", "").when(at < lit, "data-ac-lit", "")))).add(part("span", "ot-ac-tally").set("role", "status").say(said))
        });
        let bare = words.is_none() && find.is_none() && all.is_none() && progress.is_none();
        (!bare).then(|| part("div", "ot-ac-top").all(words).all(find).all(all).all(progress))
    }

    fn find(&mut self, kit: &Kit, mood: &Mood) -> Part<N> {
        let lang = self.lang.clone();
        let lang = lang.as_deref();
        let label = self.placeholder.take().unwrap_or_else(|| say(lang, FoldWord::Search).to_string());
        let typed = !mood.asked.trim().is_empty();
        let input = part("input", "ot-ac-type outline-none")
            .set("id", format!("{}-find", kit.uid))
            .set("type", "search")
            .set("form", "")
            .set("autocomplete", "off")
            .set("spellcheck", "false")
            .set("enterkeyhint", "search")
            .set("maxlength", "120")
            .set("placeholder", label.clone())
            .set("aria-label", label)
            .set("value", mood.asked.clone())
            .on("input", Act::Accord(Deed::Type))
            .on("keydown", Act::Accord(Deed::Key));
        part("div", "ot-ac-find")
            .add(sign("ot-ac-lens", icons::search()))
            .add(input)
            .add(part("span", "ot-ac-count").set("role", "status").say(if typed { told(lang, FoldWord::Found, kit.found(mood), 0) } else { String::new() }))
            .all(typed.then(|| press("ot-ac-wipe", Deed::Clear).set("aria-label", say(lang, FoldWord::Clear)).add(sign("", icons::x()))))
    }

    pub fn foot(&self, kit: &Kit, mood: &Mood, at: usize, done: bool) -> Option<Part<N>> {
        let pane = &kit.panes[at];
        if pane.parent.is_some() || pane.off {
            return None;
        }
        let lang = self.lang.as_deref();
        let tick = kit.checklist.then(|| {
            let word = say(lang, if done { FoldWord::Unmark } else { FoldWord::Mark });
            press("ot-ac-tick", Deed::Done(pane.key.clone())).set("aria-pressed", done.to_string()).add(sign("", icons::check())).add(part("span", "").say(word))
        });
        let vote = kit.helpful.then(|| {
            let mine = mood.votes.iter().find(|(key, _)| *key == pane.key).map(|(_, up)| *up);
            let hand = |up: bool| {
                let icon = if up { icons::thumbs_up() } else { icons::thumbs_down() };
                press("ot-ac-vote", Deed::Vote(pane.key.clone(), up)).set("aria-pressed", (mine == Some(up)).to_string()).set("aria-label", say(lang, if up { FoldWord::Yes } else { FoldWord::No })).add(sign("", icon))
            };
            let question = self.vote.clone().unwrap_or_else(|| say(lang, FoldWord::Helpful).to_string());
            let thanks = self.thanks.clone().unwrap_or_else(|| say(lang, FoldWord::Thanks).to_string());
            part("div", "ot-ac-votes")
                .set("role", "group")
                .set("aria-label", question.clone())
                .add(part("span", "").say(question))
                .add(hand(true))
                .add(hand(false))
                .add(part("span", "ot-ac-thanks").set("role", "status").say(if mine.is_some() { thanks } else { String::new() }))
        });
        (tick.is_some() || vote.is_some()).then(|| part("div", "ot-ac-foot").all(tick).all(vote))
    }

    fn wants(&self, kit: &Kit) -> Wants {
        let own = dyed(&self.look).into_iter().chain(kit.panes.iter().filter_map(|pane| pane.hue.clone()));
        Wants {
            hues: hues(own),
            skin: self.skin(),
            tools: self.title.is_some() || self.text.is_some() || self.has("search") || self.has("expand") || kit.checklist || kit.helpful || kit.show.is_some() || self.loading == Some(true),
            path: self.has("timeline") || kit.checklist || kit.numbers.is_some(),
            stage: kit.stage,
            lift: self.has("lift"),
            columns: self.columns().is_some(),
        }
    }

    pub fn draw(mut self, kit: &Kit, mood: &Mood, rows: Vec<N>) -> Part<N> {
        let lang = self.lang.clone();
        let lang = lang.as_deref();
        let css = sheet(&self.wants(kit));
        let busy = self.loading == Some(true);
        let label = self.label.take();
        let titled = self.title.is_some();
        let top = self.top(kit, mood);
        let searching = !mood.asked.trim().is_empty();
        let bare = kit.panes.is_empty() && rows.is_empty();
        let none = match (busy, searching && kit.found(mood) == 0, bare) {
            (true, ..) | (_, false, false) => None,
            (_, true, _) => Some(say(lang, FoldWord::Nothing).to_string()),
            _ => self.empty.take(),
        };
        let after = part("div", "ot-ac-end")
            .all(none.map(|text| part("p", "ot-ac-none").say(text)))
            .all(kit.hiding(mood).then(|| press("ot-ac-more", Deed::More).say(told(lang, FoldWord::More, kit.panes.iter().filter(|pane| pane.parent.is_none()).count(), 0)).add(sign("", icons::chevron_down()))));
        let after = (!after.kids.is_empty()).then_some(after);
        let split = top.is_some() || after.is_some();
        let flag = |word: &str| self.has(word).then(String::new);
        let (cards, surface) = (self.cards(), self.surface());
        let dress = |list: Part<N>| {
            let list = list
                .put("data-ac-look", surface.filter(|_| !cards).map(Into::into))
                .when(cards, "data-ac-cards", "")
                .when(surface.is_none(), "data-ac-flush", "")
                .put("data-ac-lift", flag("lift").filter(|_| cards))
                .put("data-ac-cols", self.columns().filter(|_| cards).map(|columns| columns.to_string()))
                .put("data-ac-path", flag("timeline"))
                .put("data-ac-checks", flag("checklist"))
                .put("data-ac-bar", flag("bar").filter(|_| !kit.stage))
                .put("data-ac-tiles", flag("tiles"))
                .put("data-ac-left", flag("left"))
                .put("data-ac-sticky", flag("sticky"))
                .put("data-ac-peek", flag("peek"))
                .put("data-ac-stage", flag("stage"));
            if !busy {
                return list.all(rows.into_iter().map(Kid::Own));
            }
            let bones = (0..4).map(|_| part("div", "ot-ac-bone").add(part("i", "")).add(part("i", "")));
            list.set("aria-busy", "true").all(bones).add(part("span", "ot-ac-v").set("role", "status").say(say(lang, FoldWord::Loading)))
        };
        let own = if split { "ot-ac" } else { "ot-ac ot-ac-l" };
        let mut root = part("div", self.look.finish(&cx(&[own, TONES])))
            .set("data-ac", "")
            .put("id", self.look.id.clone())
            .put("data-ac-hue", dyed(&self.look))
            .put("data-ac-size", size(&self.look))
            .put("data-ac-round", round(&self.look))
            .put("data-ac-skin", self.skin().map(Into::into))
            .put("aria-labelledby", (titled && label.is_none()).then(|| format!("{}-name", kit.uid)))
            .when(titled || label.is_some(), "role", "group")
            .put("aria-label", label);
        if kit.schema {
            root = root.set("itemscope", "").set("itemtype", "https://schema.org/FAQPage");
        }
        root.main = true;
        root = root.add(style(css));
        if split {
            root.all(top).add(dress(part("div", "ot-ac-l"))).all(after)
        } else {
            dress(root)
        }
    }
}
