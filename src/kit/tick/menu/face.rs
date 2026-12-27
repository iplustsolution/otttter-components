use super::words::{word, MenuWord};
use super::MenuItem;
use crate::kit::cx;
use crate::kit::tick::{part, Kid, Part};
use crate::{Color, Visual};

const ROW: &str = "ot-me-r group/item relative flex w-full min-h-[2.125rem] cursor-pointer select-none items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-left no-underline outline-none transition-colors duration-100 hover:bg-[var(--ot-me-own,rgb(28_25_23/0.06))] focus-visible:bg-[var(--ot-me-own,rgb(28_25_23/0.06))] dark:hover:bg-[var(--ot-me-own,rgb(255_255_255/0.09))] dark:focus-visible:bg-[var(--ot-me-own,rgb(255_255_255/0.09))] pointer-coarse:min-h-10 [&_svg]:size-4 [&_svg]:shrink-0";
const CALM: &str = "hover:text-stone-950 focus-visible:text-stone-950 dark:hover:text-white dark:focus-visible:text-white";
const DANGER: &str = "ot-me-d hover:text-red-700 focus-visible:text-red-700 dark:hover:text-red-300 dark:focus-visible:text-red-300 [&_.mi-icon]:text-red-600 dark:[&_.mi-icon]:text-red-400";
const DANGER_OWN: &str = "hover:bg-red-500/10 focus-visible:bg-red-500/10 dark:hover:bg-red-400/12 dark:focus-visible:bg-red-400/12";
const OFF: &str = "cursor-default opacity-45 aria-disabled:cursor-default";
const TOLD: &str = "cursor-default text-stone-500 dark:text-stone-400";
const ARMED: &str = "bg-red-600 font-medium text-white hover:bg-red-600 focus-visible:bg-red-600 dark:bg-red-600 dark:text-white dark:hover:bg-red-600 dark:focus-visible:bg-red-600 hover:text-white focus-visible:text-white dark:hover:text-white dark:focus-visible:text-white [&_.mi-icon]:text-white dark:[&_.mi-icon]:text-white";
const ICON: &str = "mi-icon inline-flex size-4 shrink-0 items-center justify-center text-stone-500 transition-colors duration-100 group-hover/item:text-current group-focus-visible/item:text-current dark:text-stone-400";
const HINT: &str = "block truncate text-[0.85em] leading-snug text-stone-500 dark:text-stone-400";
const SIDE: &str = "ml-auto shrink-0 truncate pl-3 text-[0.92em] text-stone-500 dark:text-stone-400";
const KEYS: &str = "ml-auto shrink-0 pl-4 font-sans text-[0.86em] font-medium tabular-nums tracking-wide text-stone-500 dark:text-stone-400";
const NEW: &str = "ml-2 inline-flex rounded-full bg-orange-500/12 px-1.5 py-px align-[0.08em] text-[0.72em] font-semibold text-orange-800 dark:bg-orange-400/15 dark:text-orange-300";
const COUNT: &str = "ml-auto inline-flex min-w-5 shrink-0 items-center justify-center rounded-full bg-stone-900/[0.07] px-1.5 py-px text-[0.78em] font-semibold tabular-nums text-stone-700 dark:bg-white/12 dark:text-stone-200";
const MARK: &str = "ot-me-c mi-icon inline-flex size-4 shrink-0 items-center justify-center text-stone-900 dark:text-white";
const SWITCH: &str = "ot-me-sw relative ml-auto h-[1.125rem] w-[1.875rem] shrink-0 rounded-full bg-stone-900/20 transition-colors duration-200 data-[on=true]:bg-emerald-600 dark:bg-white/20 dark:data-[on=true]:bg-emerald-500";
const KNOB: &str = "absolute left-0.5 top-0.5 size-3.5 rounded-full bg-white shadow-sm transition-[translate] duration-200 ease-out in-data-[on=true]:translate-x-3";
const TILE: &str = "mi-icon inline-grid size-7 shrink-0 place-items-center rounded-[0.5rem]";
const FACE: &str = "relative inline-grid size-6 shrink-0 place-items-center overflow-hidden rounded-full text-[0.62rem] font-semibold";
const PICTURE: &str = "relative inline-block h-10 w-14 shrink-0 overflow-hidden rounded-md bg-stone-900/[0.06] dark:bg-white/10";
const IMAGE: &str = "absolute inset-0 h-auto max-h-full min-h-full w-full max-w-none object-cover";
const CHECK: &str = "<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.9\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M3.4 8.6l3 3 6.2-7\"/></svg>";
const RADIO: &str = "<svg viewBox=\"0 0 16 16\" fill=\"currentColor\" aria-hidden=\"true\"><circle cx=\"8\" cy=\"8\" r=\"3.2\"/></svg>";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asking {
    Never,
    Waiting,
    Early,
    Ready,
}

#[derive(Clone, Debug)]
pub struct Opens {
    pub panel: String,
    pub id: String,
}

fn cut(words: &str) -> String {
    let mut letters = words.split_whitespace().filter_map(|word| word.chars().next());
    letters.next().into_iter().chain(letters.next_back()).flat_map(char::to_uppercase).collect()
}

impl<N> MenuItem<N> {
    fn red(&self) -> bool {
        matches!(self.look.color, Some(Color::Danger | Color::Red))
    }

    pub fn off(&self) -> bool {
        self.disabled == Some(true) || self.look.has("disabled") || self.why.is_some()
    }

    pub fn silent(&self) -> bool {
        self.off() || self.busy()
    }

    fn busy(&self) -> bool {
        self.loading.unwrap_or_else(|| self.look.has("loading"))
    }

    pub fn stays(&self) -> bool {
        self.look.has("stay") || self.look.has("switch") || self.switch.is_some()
    }

    fn turned(&self) -> Option<(bool, &'static str)> {
        let kind = if self.look.has("radio") { "radio" } else if self.look.has("switch") { "switch" } else { "check" };
        self.radio.map(|on| (on, "radio")).or_else(|| self.switch.map(|on| (on, "switch"))).or_else(|| self.checked.map(|on| (on, kind)))
    }

    pub fn role(&self) -> &'static str {
        match self.turned() {
            Some((_, "radio")) => "menuitemradio",
            Some(_) => "menuitemcheckbox",
            None => "menuitem",
        }
    }

    fn class(&self, asking: Asking) -> String {
        let armed = matches!(asking, Asking::Early | Asking::Ready);
        let color = self.look.color.filter(|color| *color != Color::Default && !self.red());
        let paint = match (armed, self.red(), color) {
            (true, ..) => ARMED.to_string(),
            (_, true, _) => cx(&[DANGER, DANGER_OWN]),
            (_, _, Some(color)) => color.tone().text.to_string(),
            _ => CALM.to_string(),
        };
        let rest = match (self.why.is_some(), self.off()) {
            (true, _) => TOLD,
            (_, true) => OFF,
            _ => "",
        };
        self.look.finish(&cx(&[ROW, &paint, rest]))
    }

    fn lead(&mut self) -> Vec<Part<N>> {
        let mut all = Vec::new();
        if let Some((on, kind)) = self.turned().filter(|(_, kind)| *kind != "switch") {
            all.push(part("span", MARK).set("data-on", on.to_string()).set("data-as", kind).set("aria-hidden", "true").add(Kid::Draw(if kind == "radio" { RADIO } else { CHECK }.to_string())));
        }
        if self.busy() {
            self.icon = None;
            all.push(part("span", "ot-me-b mi-icon inline-block size-4 shrink-0 rounded-full border-2 border-current border-r-transparent opacity-60").set("aria-hidden", "true"));
        }
        if let Some(color) = self.dot.take() {
            all.push(part("span", cx(&["size-3 shrink-0 rounded-full shadow-[inset_0_0_0_1px_rgb(0_0_0/0.12)]", color.tone().fill])).set("aria-hidden", "true"));
        }
        if let Some(icon) = self.icon.take() {
            let class = match self.tile {
                Some(color) => cx(&[TILE, color.tone().fill_soft, color.tone().ink]),
                None => ICON.to_string(),
            };
            all.push(part("span", class).set("aria-hidden", "true").add(Kid::from(icon)));
        }
        let image = |src: String| super::address(&src).map(|src| part("img", IMAGE).set("src", src).set("alt", "").set("loading", "lazy").set("decoding", "async"));
        if self.avatar.is_some() || self.photo.is_some() {
            let name = self.avatar.take().or_else(|| self.label.clone()).unwrap_or_default();
            let tone = Color::from_text(&name).tone();
            all.push(part("span", cx(&[FACE, tone.fill_soft, tone.ink])).set("aria-hidden", "true").say(cut(&name)).all(self.photo.take().and_then(image)));
        }
        if let Some(src) = self.picture.take() {
            all.push(part("span", PICTURE).set("aria-hidden", "true").all(image(src)));
        }
        all
    }

    fn tail(&mut self, apple: Option<bool>, opens: bool) -> Vec<Part<N>> {
        let mut all = Vec::new();
        if let Some(text) = self.text.take() {
            all.push(part("span", SIDE).say(text));
        }
        if let Some(badge) = self.badge.take() {
            all.push(part("span", COUNT).say(badge));
        }
        if let Some(keys) = self.keys.take() {
            all.push(part("kbd", KEYS).say(super::plan::shown(&keys, apple)));
        }
        if let Some((on, "switch")) = self.turned() {
            all.push(part("span", SWITCH).set("data-on", on.to_string()).set("aria-hidden", "true").add(part("span", KNOB)));
        }
        if let Some(end) = self.end.take() {
            all.push(part("span", "ml-auto inline-flex shrink-0 items-center gap-1.5 pl-3").add(Kid::Own(end)));
        }
        if self.look.has("external") {
            all.push(part("span", "sr-only").say(format!("({})", word(self.lang.as_deref(), MenuWord::Outside))));
            all.push(sign("ml-auto text-stone-500 dark:text-stone-400", crate::icons::arrow_up_right()));
        }
        if opens {
            all.push(sign("ot-me-v -mr-1 ml-auto text-stone-500 dark:text-stone-400 rtl:-scale-x-100", crate::icons::chevron_right()));
        }
        all
    }

    pub fn row(mut self, asking: Asking, apple: Option<bool>, opens: Option<&Opens>) -> Part<N> {
        let armed = matches!(asking, Asking::Early | Asking::Ready);
        let (class, role, off, silent, stays) = (self.class(asking), self.role(), self.off(), self.silent(), self.stays());
        let (turned, told, busy) = (self.turned(), self.why.is_some(), self.busy());
        let bound = self.look.has("bound");
        let lang = self.lang.clone();
        self.keys = self.keys.take().filter(|_| !armed);
        let (lead, tail) = (self.lead(), self.tail(apple, opens.is_some()));
        let label = if armed { self.ask.take().filter(|text| !text.is_empty()).or_else(|| Some(word(lang.as_deref(), MenuWord::Again).to_string())) } else { self.label.take() };
        let fresh = self.look.has("new") && !armed;
        let words = part("span", "ot-me-t min-w-0 flex-1")
            .all(label.map(|label| part("span", "block truncate font-medium").say(label).all(fresh.then(|| part("span", NEW).say(word(lang.as_deref(), MenuWord::New))))))
            .all(std::mem::take(&mut self.kids).into_iter().map(Kid::Own))
            .all(self.why.take().or_else(|| self.hint.take()).filter(|_| !armed).map(|hint| part("span", HINT).say(hint)));
        let href = self.href.take().and_then(|href| super::address(&href)).filter(|_| opens.is_none());
        let outside = href.is_some() && self.look.has("external");
        let kind = match (opens.is_some(), stays || silent || (asking != Asking::Never && asking != Asking::Ready)) {
            (true, _) => "sub",
            (_, true) => "stay",
            _ if bound => "bound",
            _ => "",
        };
        let link = href.is_some();
        let mut made = part(if link { "a" } else { "button" }, class).put("href", href).when(!link, "type", "button");
        made.main = true;
        made = made.put("id", opens.map(|opens| opens.id.clone()).or_else(|| self.look.id.take())).set("role", role).set("data-item", kind);
        if let Some(opens) = opens {
            made = made.set("aria-haspopup", "menu").set("popovertarget", opens.panel.clone()).set("popovertargetaction", "toggle");
        }
        made.when(outside, "target", "_blank")
            .when(outside, "rel", "noopener noreferrer")
            .when(off && !link && !told, "disabled", "")
            .when(silent && (link || told || !off), "aria-disabled", "true")
            .when(link && off && !told, "tabindex", "-1")
            .put("aria-checked", turned.map(|(on, _)| on.to_string()))
            .put("aria-busy", busy.then(|| "true".to_string()))
            .when(armed, "data-armed", if asking == Asking::Ready { "ready" } else { "early" })
            .all(lead)
            .add(words)
            .all(tail)
            .all(armed.then(|| part("span", "ot-me-u").set("aria-hidden", "true")))
    }
}

fn sign<N>(class: &str, visual: impl Into<Visual>) -> Part<N> {
    part("span", cx(&["inline-flex shrink-0", class])).set("aria-hidden", "true").add(Kid::from(visual.into()))
}
