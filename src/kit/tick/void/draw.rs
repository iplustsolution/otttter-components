use super::Empty;
use crate::kit::tick::scenery::book::INBOX;
use crate::kit::tick::scenery::draw::{hushed, View};
use crate::kit::tick::scenery::live::{Kit, Mood, What};
use crate::kit::tick::scenery::words::filled;
use crate::kit::tick::{part, void_css, Kid, Part};
use crate::Visual;

const LAYOUTS: [&str; 9] = ["left", "split", "compact", "inline", "mini", "card", "banner", "hero", "full"];

impl<N: From<String>> Empty<N> {
    pub fn kit(&mut self) -> Kit {
        self.base_kit()
    }

    fn layout(&self) -> &'static str {
        let asked = LAYOUTS.into_iter().find(|layout| self.has(layout));
        asked.unwrap_or("center")
    }

    pub fn sign(&mut self, usual: Option<crate::kit::tick::scenery::Scene>) -> Option<Part<N>> {
        if self.has("noart") {
            return None;
        }
        if let Some(icon) = self.icon.take() {
            let kid: Kid<N> = match icon {
                Visual::Text(text) => part("span", "").say(text).into(),
                svg => Kid::from(svg),
            };
            return Some(hushed(crate::tw("ot-sc-sign", self.icon_class.as_deref()), kid));
        }
        let guess = self.guess.or(usual).or(Some(INBOX)).filter(|_| self.layout() != "inline");
        let layers = self.layers().or_else(|| guess.map(|art| art.layers.to_string()))?;
        Some(self.sketch(&layers, self.art_class.as_deref()))
    }

    pub fn draw(mut self, kit: &Kit, mood: &Mood, now: f64, rich: bool) -> Part<N> {
        let view = View { kit, mood, now, rich };
        let known = self.known;
        let layout = self.layout();
        let shade = self.painted(known.map(|known| known.color).filter(|color| *color != crate::Color::Default));
        let usual = known.map(|known| known.art);
        let word = |this: &Self, part: &str, usual: &'static str| known.and_then(|known| this.spoken(&format!("{}.{part}", known.name))).unwrap_or(usual).to_string();
        let term = self.term.take().filter(|term| !term.trim().is_empty());
        let title = match (self.title.take(), &term) {
            (Some(title), term) => Some(filled(&title, &[("term", term.as_deref().unwrap_or_default())])),
            (None, Some(term)) => Some(filled(self.word("noterm"), &[("term", term)])),
            (None, None) => known.map(|known| word(&self, "title", known.title)),
        };
        let text = self.text.take().or_else(|| known.map(|known| word(&self, "text", known.text)));
        let cta = known.map(|known| self.word(known.cta));
        let small = matches!(layout, "compact" | "inline" | "mini" | "banner");
        let lead = if small { self.sign(usual) } else { self.lead(usual) };
        let mut root = self.rooted("div", layout, "ot-em", &shade);
        let head = [self.over(), title.and_then(|title| self.titled(3, title)), text.and_then(|text| self.worded(text)), self.until_part()];
        let mut body = part("div", crate::tw("ot-sc-body", self.body_class.as_deref())).all(head.into_iter().flatten());
        body = body.all(self.chips(&view)).all(self.form(&view)).all(self.dropped(&view)).all(self.plan(&view)).all(self.cards()).all(self.meter()).all(self.coded(&view)).all(self.listed()).all(self.marks()).all(self.folk());
        let row = self.row(cta, &view);
        let acts = self.acts(row);
        let kids = std::mem::take(&mut self.kids);
        let rest = (!kids.is_empty()).then(|| part("div", "ot-sc-kids").all(kids.into_iter().map(Kid::Own)));
        let after: Vec<Part<N>> = self.waiting(What::Retry, &view).into_iter().chain(self.net(&view)).chain(rest).chain(self.places()).chain(self.tail()).collect();
        let mut inside = part("div", "ot-sc-in").all(lead);
        inside = if small { inside.add(body).all(acts).all(after) } else { inside.add(body.all(acts).all(after)) };
        root = root.add(inside);
        let made = self.finished(root, &shade, void_css::BLOCKS);
        match self.colspan {
            Some(wide) => part("tr", "").add(part("td", "p-0").set("colspan", (wide.get().max(1.0) as u32).to_string()).add(made)),
            None => made,
        }
    }
}
