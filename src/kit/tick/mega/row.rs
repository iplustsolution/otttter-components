use super::super::menu::address;
use super::super::menu::words::{word, MenuWord};
use super::{sign, FRESH};
use crate::kit::cx;
use crate::kit::tick::{part, Kid, Part};
use crate::{Color, Visual};

const ROW: &str = "ot-mg-r group/ml relative flex min-w-0 items-start gap-3 rounded-xl p-3 text-left no-underline outline-none transition-colors";
const LIVE: &str = "hover:bg-[var(--mg-own,rgb(28_25_23/0.045))] focus-visible:bg-[var(--mg-own,rgb(28_25_23/0.045))] focus-visible:outline-2 focus-visible:-outline-offset-2 dark:hover:bg-[var(--mg-own,rgb(255_255_255/0.07))] dark:focus-visible:bg-[var(--mg-own,rgb(255_255_255/0.07))]";
const TILE: &str = "ot-mg-i grid size-10 shrink-0 place-items-center rounded-lg border border-stone-900/10 bg-white text-stone-600 shadow-xs transition dark:border-white/10 dark:bg-white/[0.04] dark:text-stone-300 [&_svg]:size-5";
const THUMB: &str = "ot-mg-i relative block h-12 w-16 shrink-0 overflow-hidden rounded-lg bg-stone-900/[0.06] dark:bg-white/10";
const IMAGE: &str = "ot-mg-img absolute inset-0 h-auto max-h-full min-h-full w-full max-w-none object-cover";
const TITLE: &str = "ot-mg-ink flex items-center gap-2 font-semibold leading-6 text-stone-950 dark:text-white";
const TEXT: &str = "ot-mg-dim mt-0.5 block text-[0.93em] leading-snug text-stone-500 dark:text-stone-400";
const CARD: &str = "ot-mg-c group/ml relative flex min-w-0 flex-col overflow-hidden rounded-xl border border-stone-900/10 bg-white text-left no-underline shadow-xs outline-none dark:border-white/10 dark:bg-white/[0.04]";
const QUICK: &str = "ot-mg-q ot-mg-ink flex min-h-12 min-w-0 items-center justify-center gap-2.5 px-4 py-2.5 font-semibold text-stone-800 no-underline outline-none transition-colors dark:text-stone-100 [&_svg]:size-4 [&_svg]:shrink-0";

props! {
    #[derive(Clone)]
    Megalink ["new", "external", "disabled", "active", "card"] {
        label: String,
        href: String,
        icon: Visual,
        text: String,
        badge: String,
        target: String,
        icon_class: String,
        picture: String,
        alt: String,
        eyebrow: String,
        action: String,
        tile: Color,
        current: bool,
        why: String,
        end: N,
        lang: String,
    }
}

#[derive(Clone)]
pub struct MegaRow {
    pub item: Megalink<()>,
}

pub fn megarow(label: impl Into<String>, href: impl Into<String>) -> MegaRow {
    MegaRow { item: Megalink { label: Some(label.into()), href: Some(href.into()), ..Megalink::default() } }
}

pub fn megacard(label: impl Into<String>, href: impl Into<String>) -> MegaRow {
    megarow(label, href).carded()
}

impl MegaRow {
    pub fn icon(mut self, icon: impl Into<Visual>) -> MegaRow {
        self.item.icon = Some(icon.into());
        self
    }
    pub fn text(mut self, text: impl Into<String>) -> MegaRow {
        self.item.text = Some(text.into());
        self
    }
    pub fn badge(mut self, text: impl ToString) -> MegaRow {
        self.item.badge = Some(text.to_string());
        self
    }
    pub fn picture(mut self, address: impl Into<String>) -> MegaRow {
        self.item.picture = Some(address.into());
        self
    }
    pub fn alt(mut self, text: impl Into<String>) -> MegaRow {
        self.item.alt = Some(text.into());
        self
    }
    pub fn eyebrow(mut self, text: impl Into<String>) -> MegaRow {
        self.item.eyebrow = Some(text.into());
        self
    }
    pub fn action(mut self, text: impl Into<String>) -> MegaRow {
        self.item.action = Some(text.into());
        self
    }
    pub fn tile(mut self, color: impl Into<Color>) -> MegaRow {
        self.item.tile = Some(color.into());
        self
    }
    pub fn color(mut self, color: impl Into<Color>) -> MegaRow {
        self.item.look.color = Some(color.into());
        self
    }
    pub fn class(mut self, class: impl Into<String>) -> MegaRow {
        self.item.look.class = Some(class.into());
        self
    }
    pub fn current(mut self, on: bool) -> MegaRow {
        self.item.current = Some(on);
        self
    }
    pub fn why(mut self, reason: impl Into<String>) -> MegaRow {
        self.item.why = Some(reason.into());
        self
    }
    pub fn disabled(mut self, off: bool) -> MegaRow {
        self.item.look.words.retain(|word| *word != "disabled");
        self.item.look.words.extend(off.then_some("disabled"));
        self
    }
    pub fn external(mut self) -> MegaRow {
        self.item.look.words.push("external");
        self
    }
    pub fn fresh(mut self) -> MegaRow {
        self.item.look.words.push("new");
        self
    }

    pub fn carded(mut self) -> MegaRow {
        self.item.look.words.push("card");
        self
    }

    pub fn draw<N>(self, color: Option<Color>, lang: Option<&str>) -> Part<N> {
        self.dress(color, lang).draw()
    }

    fn dress<N>(self, color: Option<Color>, lang: Option<&str>) -> Megalink<N> {
        let Megalink { mut look, label, href, icon, text, badge, target, icon_class, picture, alt, eyebrow, action, tile, current, why, lang: own, .. } = self.item;
        look.color = look.color.or(color);
        Megalink { look, kids: Vec::new(), label, href, icon, text, badge, target, icon_class, picture, alt, eyebrow, action, tile, current, why, end: None, lang: own.or_else(|| lang.map(Into::into)) }
    }

    pub fn quick<N>(self) -> Part<N> {
        let mut link: Megalink<N> = self.dress(None, None);
        let class = link.look.finish(&cx(&[QUICK, if link.off() { "opacity-50" } else { "hover:bg-stone-900/[0.045] focus-visible:bg-stone-900/[0.045] focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-orange-600 dark:hover:bg-white/[0.06] dark:focus-visible:bg-white/[0.06]" }]));
        let icon = link.icon.take().map(|icon| sign("ot-mg-dim text-stone-500 dark:text-stone-400", icon));
        let (label, tail) = (link.label.take().unwrap_or_default(), link.marks());
        link.anchor(class).all(icon).add(part("span", "min-w-0 truncate").say(label)).all(tail)
    }
}

impl From<(&str, &str)> for MegaRow {
    fn from((label, href): (&str, &str)) -> MegaRow {
        megarow(label, href)
    }
}

impl From<(String, String)> for MegaRow {
    fn from((label, href): (String, String)) -> MegaRow {
        megarow(label, href)
    }
}

#[derive(Clone, Default)]
pub struct MegaRows(pub Vec<MegaRow>);

impl<R: Into<MegaRow>, const N: usize> From<[R; N]> for MegaRows {
    fn from(rows: [R; N]) -> MegaRows {
        MegaRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<R: Into<MegaRow>> From<Vec<R>> for MegaRows {
    fn from(rows: Vec<R>) -> MegaRows {
        MegaRows(rows.into_iter().map(Into::into).collect())
    }
}

impl<N> Megalink<N> {
    pub fn off(&self) -> bool {
        self.look.has("disabled") || self.why.is_some()
    }

    fn outside(&self) -> bool {
        self.look.has("external")
    }

    fn anchor(&mut self, class: String) -> Part<N> {
        let off = self.off();
        let href = self.href.take().unwrap_or_else(|| "#".into());
        let href = address(&href).filter(|_| !off);
        let target = self.target.take().or_else(|| self.outside().then(|| "_blank".to_string())).filter(|_| href.is_some());
        let current = href.is_some() && (self.look.has("active") || self.current == Some(true));
        part("a", class)
            .put("id", self.look.id.take())
            .when(href.is_none(), "aria-disabled", "true")
            .put("href", href)
            .when(current, "aria-current", "page")
            .when(target.is_some(), "rel", "noopener noreferrer")
            .put("target", target)
    }

    fn marks(&mut self) -> Vec<Part<N>> {
        let mut all = Vec::new();
        all.extend(self.badge.take().map(|badge| part("span", FRESH).say(badge)));
        if self.look.has("new") {
            all.push(part("span", FRESH).say(word(self.lang.as_deref(), MenuWord::New)));
        }
        if self.outside() {
            all.push(sign("ot-mg-dim text-stone-500 dark:text-stone-400 [&_svg]:size-3.5", crate::icons::arrow_up_right()));
            all.push(part("span", "sr-only").say(format!("({})", word(self.lang.as_deref(), MenuWord::Outside))));
        }
        all
    }

    fn image(&mut self) -> Option<Part<N>> {
        let src = self.picture.take().and_then(|src| address(&src))?;
        Some(part("img", IMAGE).set("src", src).set("alt", self.alt.take().unwrap_or_default()).set("loading", "lazy").set("decoding", "async"))
    }

    fn heading(&mut self) -> Part<N> {
        let marks = self.marks();
        part("span", TITLE).add(part("span", "truncate").say(self.label.take().unwrap_or_default())).all(marks)
    }

    fn row(mut self) -> Part<N> {
        let tone = self.look.tone_or(Color::Primary);
        let class = self.look.finish(&cx(&[ROW, if self.off() { "opacity-55" } else { LIVE }, tone.focus]));
        let paint = match (self.tile, self.look.color) {
            (Some(color), _) => cx(&["border-transparent dark:border-transparent", color.tone().fill_soft, color.tone().ink]),
            (_, None | Some(Color::Primary | Color::Orange)) => "group-hover/ml:text-orange-600 dark:group-hover/ml:text-orange-400".to_string(),
            _ => tone.text.to_string(),
        };
        let image = self.image().map(|image| part("span", THUMB).add(image));
        let icon = self.icon.take().filter(|_| image.is_none());
        let icon = icon.map(|icon| part("span", crate::tw(&cx(&[TILE, &paint]), self.icon_class.as_deref())).set("aria-hidden", "true").add(Kid::from(icon)));
        let words = part("span", "min-w-0 flex-1")
            .add(self.heading())
            .all(self.why.clone().or_else(|| self.text.take()).map(|text| part("span", TEXT).say(text)))
            .all(std::mem::take(&mut self.kids).into_iter().map(Kid::Own));
        let end = self.end.take().map(|own| part("span", "ml-auto inline-flex shrink-0 self-center pl-2").add(Kid::Own(own)));
        self.anchor(class).all(image).all(icon).add(words).all(end)
    }

    fn poster(mut self) -> Part<N> {
        let tone = self.look.tone_or(Color::Primary);
        let class = self.look.finish(&cx(&[CARD, "focus-visible:outline-2 focus-visible:outline-offset-2", tone.focus, if self.off() { "opacity-55" } else { "" }]));
        let image = self.image();
        let icon = self.icon.take().filter(|_| image.is_none());
        let art = match image {
            Some(image) => part("span", "ot-mg-art relative block aspect-[16/10] shrink-0 overflow-hidden").add(image),
            None => part("span", cx(&["ot-mg-art ot-mg-mesh relative grid aspect-[16/10] shrink-0 place-items-center overflow-hidden [&_svg]:size-9", tone.text])).set("aria-hidden", "true").all(icon.map(Kid::from)),
        };
        let words = part("span", "flex min-w-0 flex-1 flex-col p-3.5")
            .all(self.eyebrow.take().map(|text| part("span", cx(&["ot-mg-own mb-1 block text-[0.8em] font-semibold", tone.text])).say(text)))
            .add(self.heading())
            .all(self.why.clone().or_else(|| self.text.take()).map(|text| part("span", TEXT).say(text)))
            .all(std::mem::take(&mut self.kids).into_iter().map(Kid::Own))
            .all(self.end.take().map(Kid::Own))
            .all(self.action.take().map(|text| part("span", cx(&["ot-mg-own mt-auto inline-flex items-center gap-1.5 pt-2.5 font-semibold [&_svg]:size-3.5", tone.text])).say(text).add(sign("ot-mg-go rtl:-scale-x-100", crate::icons::arrow_right()))));
        self.anchor(class).add(art).add(words)
    }

    pub fn draw(self) -> Part<N> {
        if self.look.has("card") {
            self.poster()
        } else {
            self.row()
        }
    }

    pub fn mine(self) -> Part<N> {
        let mut made = self.draw();
        made.main = true;
        made
    }
}
