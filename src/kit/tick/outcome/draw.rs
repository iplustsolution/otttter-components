use super::digits::{mark, mood, row, Face};
use super::kinds::{Mark, NOTFOUND, OTHER_WINDOWS};
use super::near::near;
use super::{bars, Status};
use crate::kit::alert::item::Lasting;
use crate::kit::tick::scenery::draw::{anchor, button, hushed, icon, View};
use crate::kit::tick::scenery::item::SceneItem;
use crate::kit::tick::scenery::live::{Deed, Kit, Mood, What};
use crate::kit::tick::scenery::{Known, Scene};
use crate::kit::tick::{outcome_css, part, void_css, Kid, Part};
use crate::kit::void::Empty;
use crate::{icons, tw, Variant, Visual};

const LAYOUTS: [&str; 13] = ["ticket", "receipt", "poster", "inside", "mosaic", "left", "split", "compact", "inline", "mini", "card", "banner", "hero"];
const RATES: [&str; 5] = ["bad", "poor", "fine", "good", "great"];
const BITS: usize = 26;

fn written(all: &[SceneItem]) -> String {
    all.iter().map(|item| format!("{}: {}\n", item.title, item.value.as_ref().or(item.text.as_ref()).map_or("", String::as_str))).collect()
}

impl<N: From<String>> Status<N> {
    pub fn kit(&mut self) -> Kit {
        self.base.look = std::mem::take(&mut self.look);
        self.base.kids = std::mem::take(&mut self.kids);
        if let Some(address) = self.search.take() {
            let label = self.word("find").to_string();
            self.base.field.get_or_insert(label);
            self.base.field_to.get_or_insert(address);
        }
        if self.onaction.is_none() && self.onretry.is_none() && self.retry_in.is_none() {
            let home = (self.cta.is_some() && self.known().cta == "home").then(|| "/".to_string());
            let href = self.href.take().or_else(|| self.next.clone()).or(home);
            self.href = href;
        }
        let facts = self.receipt.as_ref().map(|all| written(&all.0));
        let mut kit = self.base.base_kit();
        kit.next = self.next.clone();
        kit.after = self.after.map(Lasting::millis);
        kit.onrate = self.onrate.take();
        kit.copies.extend(facts.iter().map(|text| ("receipt", text.clone())));
        kit.copies.extend(self.request.iter().map(|text| ("request", text.clone())));
        kit.save = self.save.clone().map(|name| (name, facts.or_else(|| self.base.code.clone()).unwrap_or_default()));
        kit.share = self.share.clone().map(|address| (self.title.clone().unwrap_or_default(), address));
        kit
    }

    fn known(&self) -> Known {
        self.known.unwrap_or(NOTFOUND)
    }

    fn layout(&self) -> &'static str {
        LAYOUTS.into_iter().find(|layout| self.base.has(layout)).unwrap_or("center")
    }

    fn told(&self, part: &str, usual: &'static str) -> String {
        self.spoken(&format!("{}.{part}", self.known().name)).unwrap_or(usual).to_string()
    }

    fn worlds(&mut self, code: &str, art: Scene) -> Vec<Part<N>> {
        let own = self.base.picture().or_else(|| {
            let layers = self.layers();
            match (layers, self.icon.take()) {
                (None, Some(icon)) => {
                    let kid: Kid<N> = match icon {
                        Visual::Text(text) => part("b", "").say(text).into(),
                        svg => Kid::from(svg),
                    };
                    Some(part("span", tw("ot-rs-own", self.icon_class.as_deref())).add(kid))
                }
                (layers, _) => Some(self.sketch(&layers.unwrap_or_else(|| art.layers.to_string()), self.art_class.as_deref())),
            }
        });
        let seed: usize = code.bytes().map(usize::from).sum();
        let others = (0..code.matches('0').count().saturating_sub(1)).map(|at| self.sketch(OTHER_WINDOWS[(seed + at) % OTHER_WINDOWS.len()].layers, None));
        let others: Vec<Part<N>> = others.collect();
        own.into_iter().chain(others).collect()
    }

    fn numbers(&mut self, code: String, art: Scene) -> Option<Part<N>> {
        let face = self.code_look.as_deref().map(Face::named);
        let ported = code.contains('0') && !self.base.has("noart") && matches!(face, None | Some(Face::Window));
        let class = tw("ot-rs-code", self.code_class.as_deref());
        let push = self.base.has("push");
        if ported {
            let worlds = self.worlds(&code, art);
            return Some(part("div", "ot-sc-lead").add(row(&code, Face::Window, push, worlds, class)));
        }
        let face = face.filter(|face| *face != Face::Window).unwrap_or(Face::Solid);
        let digits = row(&code, face, push, Vec::new(), class);
        let own = self.art.is_some() || self.drawing.is_some() || self.image.is_some() || self.media.is_some() || self.icon.is_some();
        let stands = own || face == Face::Solid;
        let above = if stands { self.base.lead(Some(art)) } else { None };
        Some(match above {
            Some(above) => above.set("data-sc-stand", "").add(digits),
            None => part("div", "ot-sc-lead").add(digits),
        })
    }

    fn front(&mut self, known: Known) -> Option<Part<N>> {
        let own = self.art.is_some() || self.drawing.is_some() || self.image.is_some() || self.media.is_some() || self.icon.is_some();
        let usual = !known.code.is_empty() && self.mark.is_none();
        let code = self.code.take().or_else(|| usual.then(|| known.code.to_string())).filter(|code| !code.trim().is_empty());
        if let Some(code) = code {
            return self.numbers(code.trim().to_string(), known.art);
        }
        let asked = self.mark.take();
        let sign = match &asked {
            Some(name) => Mark::named(name).map(|sign| (sign, !own)),
            None => Mark::usual(known.name).map(|(sign, big)| (sign, big && !own)).filter(|(_, big)| *big || !own),
        };
        match sign {
            Some((sign, true)) if !self.base.has("noart") => Some(part("div", "ot-sc-lead").add(mark(sign, true))),
            sign => {
                let mut lead = self.base.lead(Some(known.art));
                if let (Some((sign, _)), Some(Kid::Part(art))) = (sign, lead.as_mut().and_then(|lead| lead.kids.last_mut())) {
                    art.kids.push(mark(sign, false).into());
                }
                lead
            }
        }
    }

    fn money(&mut self) -> Option<Part<N>> {
        let amount = self.amount.take()?;
        let small = self.amount_text.take().map(|text| part("small", "").say(text));
        let letters = amount.chars().map(|letter| part("i", "").say(if letter == ' ' { '\u{a0}' } else { letter }.to_string())).collect::<Vec<_>>();
        Some(part("p", "ot-rs-money").all(small).add(part("span", "sr-only").say(amount.clone())).add(part("b", "").set("aria-hidden", "true").set("dir", "ltr").all(letters)))
    }

    fn facts(&mut self) -> Option<Part<N>> {
        let all = self.receipt.take().filter(|all| !all.0.is_empty())?;
        let rows = all.0.into_iter().map(|item| {
            let sign = item.icon.map(|sign| hushed("ot-sc-sign", icon(sign)));
            let value = item.value.or(item.text).unwrap_or_default();
            let value: Kid<N> = match item.href {
                Some(href) => anchor("ot-sc-link", href).say(value).into(),
                None => Kid::Text(value),
            };
            part("div", "").when(item.strong, "data-sc-strong", "").add(part("dt", "").all(sign).say(item.title)).add(part("dd", "").add(value))
        });
        let head = self.receipt_title.take().map(|title| part("p", "").say(title));
        let list = part("dl", "").all(rows.collect::<Vec<_>>());
        Some(part("div", tw("ot-rs-facts", self.receipt_class.as_deref())).all(head).add(list))
    }

    fn close(&self) -> Option<Part<N>> {
        let from = self.from.as_deref()?;
        let shown = part("p", "ot-rs-from").set("dir", "ltr").add(hushed("", icon(icons::link_off()))).add(part("span", "").say(from));
        let pages = self.pages.as_ref().map(|pages| near(from, &pages.0)).unwrap_or_default();
        if pages.is_empty() {
            return Some(shown);
        }
        let links = pages.into_iter().map(|(title, href)| anchor("ot-sc-chip", href).say(title)).collect::<Vec<_>>();
        Some(part("div", "ot-rs-close").add(shown).add(part("div", "ot-sc-chips").add(part("span", "").say(self.word("meant"))).all(links)))
    }

    fn going(&self, view: &View<'_>) -> Option<Part<N>> {
        self.waiting(What::Next, view).map(|wait| wait.add(button("ot-rs-stop", Deed::Stop).say(self.word("stay"))))
    }

    fn asked(&mut self, view: &View<'_>) -> Option<Part<N>> {
        let text = self.rate.take()?;
        let rated = view.mood.rated;
        let faces = RATES.iter().enumerate().map(|(at, key)| {
            let value = at as u8 + 1;
            let on = rated == Some(value);
            button("ot-rs-face", Deed::Rate(value)).set("aria-pressed", on.to_string()).set("aria-label", self.word(key)).add(Kid::Draw(mood(at)))
        });
        let faces = part("span", "ot-rs-faces").set("role", "group").set("aria-label", text.clone()).all(faces.collect::<Vec<_>>());
        let said = part("span", "").set("aria-live", "polite").say(if rated.is_some() { self.word("thanks").to_string() } else { text });
        Some(part("div", "ot-rs-rate").add(said).add(faces))
    }

    fn tools(&self, view: &View<'_>) -> Option<Part<N>> {
        if !view.rich {
            return None;
        }
        let tool = |deed: Deed, sign: Visual, key: &str| button("ot-sc-copy", deed).add(icon(sign)).add(part("span", "").say(self.word(key)));
        let copy = (self.base.has("copy") && view.kit.copies.iter().any(|(name, _)| *name == "receipt")).then(|| self.copier("receipt", view));
        let print = self.base.has("print").then(|| tool(Deed::Print, icons::printer().into(), "print"));
        let save = self.save.is_some().then(|| tool(Deed::Save, icons::download().into(), "save"));
        let share = self.share.is_some().then(|| match view.said("share") {
            Some(_) => self.copier("share", view),
            None => tool(Deed::Share, icons::share_2().into(), "share"),
        });
        let all: Vec<Part<N>> = [copy, print, save, share].into_iter().flatten().collect();
        (!all.is_empty()).then(|| part("div", "ot-rs-tools").all(all))
    }

    fn named(&mut self, view: &View<'_>) -> Option<Part<N>> {
        let id = self.request.take()?;
        let copy = view.rich.then(|| self.copier("request", view));
        Some(part("p", "ot-rs-request").add(part("span", "").say(self.word("request"))).add(part("code", "").set("dir", "ltr").say(id)).all(copy))
    }

    fn fold(&mut self) -> Option<Part<N>> {
        let text = self.details.take()?;
        let title = self.details_title.take().unwrap_or_else(|| self.word("details").to_string());
        Some(part("details", "ot-rs-fold").add(part("summary", "").say(title).add(icon(icons::chevron_down()))).add(part("pre", "").set("dir", "ltr").set("tabindex", "0").say(text)))
    }

    fn stub(&mut self) -> Option<Part<N>> {
        let own = self.aside.take().map(|own| part("div", tw("ot-rs-aside", self.aside_class.as_deref())).add(Kid::Own(own)));
        let code = self.barcode.take().map(|text| part("div", "ot-rs-bars").add(Kid::Draw(bars::svg(&text))).add(part("span", "").set("dir", "ltr").say(text)));
        (own.is_some() || code.is_some()).then(|| part("div", "ot-rs-stub").all(own).all(code))
    }

    pub fn draw(mut self, kit: &Kit, mood: &Mood, now: f64, rich: bool) -> Part<N> {
        let view = View { kit, mood, now, rich };
        let known = self.known();
        let layout = self.layout();
        self.base.guess = None;
        if layout == "poster" && self.base.look.variant.is_none() {
            self.base.look.variant = Some(Variant::Gradient);
        }
        let small = matches!(layout, "compact" | "inline" | "mini" | "banner");
        let shade = self.painted(Some(known.color));
        let title = self.title.take().unwrap_or_else(|| self.told("title", known.title));
        let text = self.text.take().unwrap_or_else(|| self.told("text", known.text));
        let usual = if self.next.is_some() && self.cta.is_none() { "continue" } else { known.cta };
        let cta = self.word(usual);
        let full = self.base.has("full");
        let lead = if small { self.base.sign(Some(known.art)) } else { self.front(known) };
        let mut root = self.rooted("section", layout, "ot-rs", &shade).when(full, "data-sc-tall", "");
        if !self.base.has("plain") && !matches!(layout, "inline" | "mini" | "compact" | "banner" | "inside") {
            root = root.add(hushed("ot-rs-stage", Kid::Text(String::new())));
        }
        if self.base.has("confetti") {
            root = root.add(part("span", "ot-rs-bits").set("aria-hidden", "true").all((0..BITS).map(|_| part::<N>("i", ""))));
        }
        let head = [self.over(), self.titled(if full { 1 } else { 2 }, title), self.worded(text), self.money()];
        let facts = self.facts();
        let stub = self.stub();
        let paper = matches!(layout, "ticket" | "receipt");
        let mut body = part("div", tw("ot-sc-body", self.body_class.as_deref()));
        let (mut sheet, mut loose) = (None, None);
        if paper {
            let panel = part("div", "ot-rs-panel").all(lead).all(head.into_iter().flatten()).all(facts);
            let inside = if layout == "receipt" { vec![panel.all(stub)] } else { std::iter::once(panel).chain(stub).collect() };
            sheet = Some(part("div", "ot-rs-sheet").all(inside));
        } else {
            loose = lead;
            body = body.all(head.into_iter().flatten()).all(facts).all(stub);
        }
        body = body.all(self.until_part()).all(self.close()).all(self.chips(&view)).all(self.form(&view)).all(self.dropped(&view)).all(self.plan(&view)).all(self.cards()).all(self.meter()).all(self.coded(&view)).all(self.listed()).all(self.marks()).all(self.folk());
        let mut row = self.row(Some(cta), &view);
        row.extend(std::mem::take(&mut self.base.kids).into_iter().map(Kid::Own));
        let acts = self.acts(row);
        let waits: Vec<Part<N>> = self.waiting(What::Retry, &view).into_iter().chain(self.going(&view)).chain(self.net(&view)).collect();
        let places = self.places();
        let last: Vec<Part<N>> = self.tools(&view).into_iter().chain(self.asked(&view)).chain(self.fold()).chain(self.named(&view)).chain(self.tail()).collect();
        let mut inside = part("div", "ot-sc-in").all(loose).all(sheet);
        inside = match layout {
            _ if small => inside.add(body).all(acts).all(waits).all(places).all(last),
            "mosaic" => inside.add(body.all(acts).all(waits).all(last)).add(part("div", "ot-rs-tiles").all(places)),
            _ => inside.add(body.all(acts).all(waits).all(places).all(last)),
        };
        root = root.add(inside);
        if view.rich && kit.after.is_some() {
            root = Empty::holding(root);
        }
        self.finished(root, &shade, &[void_css::BLOCKS, outcome_css::BLOCKS].concat())
    }
}
