use super::book::INBOX;
use super::item::{joined, SceneItem};
use super::live::{Deed, Kit, Mood, What, FOCUS, POINTER};
use super::pen::{scene, Style};
use super::words::{english, filled};
use super::{ghosts, shade, Shade, Speak};
use crate::kit::alert::draw::face;
use crate::kit::badge::count::clock;
use crate::kit::cx;
use crate::kit::text::level_of;
use crate::kit::tick::quote::item::rtl;
use crate::kit::tick::stat::figure::cells;
use crate::kit::tick::{part, Act, Kid, Part};
use crate::kit::void::Empty;
use crate::{icons, tw, Color, Num, Variant, Visual};

const HEADS: [&str; 6] = ["h1", "h2", "h3", "h4", "h5", "h6"];
const TICK: &str = "<svg viewBox=\"0 0 16 16\" aria-hidden=\"true\"><path d=\"M3.500 8.500l3 3 6-6.500\"/></svg>";
const ACCENT: &str = "var(--scene-color,#ea580c)";
pub const SKINS: [&str; 8] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "paper", "metal"];
pub const FRAMES: [&str; 5] = ["dashed", "boxed", "dots", "spotlight", "corners"];

pub struct View<'a> {
    pub kit: &'a Kit,
    pub mood: &'a Mood,
    pub now: f64,
    pub rich: bool,
}

impl View<'_> {
    pub fn said(&self, name: &str) -> Option<bool> {
        self.mood.said.filter(|(known, ..)| *known == name).map(|(_, good, _)| good)
    }

    pub fn left(&self, what: What) -> Option<i64> {
        self.mood.clock.as_ref().filter(|clock| clock.what == what).map(|clock| clock.left(self.now))
    }
}

pub fn act(deed: Deed) -> Act {
    Act::Scenery(deed)
}

pub fn icon<N>(visual: impl Into<Visual>) -> Kid<N> {
    Kid::from(visual.into())
}

pub fn hushed<N>(class: impl Into<String>, kid: impl Into<Kid<N>>) -> Part<N> {
    part("span", class).set("aria-hidden", "true").add(kid)
}

pub fn button<N>(class: impl Into<String>, deed: Deed) -> Part<N> {
    part("button", class).set("type", "button").on("click", act(deed))
}

pub fn full(text: String) -> Option<String> {
    (!text.trim().is_empty()).then_some(text)
}

pub fn outside(href: &str) -> bool {
    href.starts_with("http://") || href.starts_with("https://")
}

pub fn anchor<N>(class: impl Into<String>, href: String) -> Part<N> {
    let far = outside(&href);
    part("a", class).set("href", href).when(far, "rel", "noreferrer")
}

pub fn pace<N>(share: f64) -> Part<N> {
    let share = if share.is_finite() { share.clamp(0.0, 100.0).round() as u32 } else { 0 };
    part("span", "ot-sc-bar").set("aria-hidden", "true").add(part("i", "").set("data-sc-bar", share.to_string()))
}

pub fn figures<N>(left: i64) -> Vec<Kid<N>> {
    let shown = clock(left);
    let text = if left < 60 { format!("{} s", left.max(0)) } else { shown.shown };
    vec![part("span", "sr-only").say(shown.said).into(), cells(&text, true).into()]
}

pub fn counted<N>(text: &str, left: i64) -> Part<N> {
    let mut out = part("span", "");
    for (at, piece) in text.split("{left}").enumerate() {
        if at > 0 {
            out = out.add(part("span", "whitespace-nowrap tabular-nums").set("role", "timer").set("aria-live", "off").all(figures(left)));
        }
        if !piece.is_empty() {
            out = out.say(piece);
        }
    }
    out
}

pub fn deep(variant: Option<Variant>) -> bool {
    matches!(variant, Some(Variant::Solid | Variant::Gradient | Variant::Glow))
}

impl<N: From<String>> Empty<N> {
    pub fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub fn word(&self, key: &str) -> &'static str {
        self.spoken(key).unwrap_or_else(|| english(key))
    }

    pub fn spoken(&self, key: &str) -> Option<&'static str> {
        let Speak(say) = self.speak?;
        say(self.lang.as_deref()?, key)
    }

    pub fn style(&self) -> Style {
        self.draw.as_deref().map(Style::named).unwrap_or_default()
    }

    pub fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|skin| self.has(skin))
    }

    pub fn frame(&self) -> Option<&'static str> {
        FRAMES.into_iter().find(|frame| self.has(frame)).or(match self.look.variant {
            Some(Variant::Dashed) => Some("dashed"),
            Some(Variant::Outline) => Some("boxed"),
            _ => None,
        })
    }

    pub fn painted(&self, usual: Option<Color>) -> Shade {
        match self.look.color.or(usual) {
            None if self.tint.is_none() => Shade {
                name: "scene".into(),
                light: ACCENT.into(),
                dark: format!("color-mix(in oklab,{ACCENT} 84%,#fff)"),
                fill: format!("color-mix(in oklab,{ACCENT} 80%,#0c0a09)"),
                on: "#fff",
            },
            color => shade(color, self.tint.as_deref()),
        }
    }

    pub fn tokens(&self, shade: &Shade) -> &'static str {
        match self.skin() {
            Some("neon" | "terminal") => super::css::NIGHT,
            Some("paper") => super::css::DAY,
            Some("metal") => super::css::STEEL,
            None if deep(self.look.variant) && shade.on == "#fff" => super::css::DEEP,
            None if deep(self.look.variant) => super::css::BRIGHT,
            _ => super::css::DAY_NIGHT,
        }
    }

    pub fn rooted(&mut self, tag: &'static str, layout: &'static str, class: &str, shade: &Shade) -> Part<N> {
        let look = &self.look;
        let paint = match look.variant {
            _ if self.skin().is_some() => None,
            Some(Variant::Soft) => Some("soft"),
            Some(Variant::Glass) => Some("glass"),
            Some(Variant::Raised | Variant::Shadow) => Some("raised"),
            Some(Variant::Solid) => Some("solid"),
            Some(Variant::Glow) => Some("glow"),
            Some(Variant::Gradient) => Some("gradient"),
            _ => None,
        };
        let radius = look.radius.map_or("", |radius| radius.pick(["[--sc-ra:0px]", "[--sc-ra:.375rem]", "[--sc-ra:.5rem]", "[--sc-ra:.75rem]", "[--sc-ra:1rem]", "[--sc-ra:2rem]"]));
        let size = look.pick(["xs", "sm", "md", "lg", "xl"]);
        let frame = if self.skin().is_some() { None } else { self.frame() };
        let mut root = part(tag, look.finish(&cx(&["ot-sc", class, self.tokens(shade), radius])))
            .set("data-sc", layout)
            .set("data-sc-hue", shade.name.clone())
            .when(size != "md", "data-sc-size", size)
            .put("data-sc-frame", frame.map(Into::into))
            .put("data-sc-look", paint.map(Into::into))
            .put("data-sc-skin", self.skin().map(Into::into))
            .when(look.color.is_some() || self.tint.is_some(), "data-sc-lit", "")
            .when(self.has("follow"), "data-sc-zones", "")
            .when(self.open.is_some(), "data-sc-gate", "")
            .when(self.open == Some(false), "hidden", "")
            .put("id", self.look.id.take())
            .put("lang", self.lang.clone())
            .when(rtl(self.lang.as_deref()), "dir", "rtl");
        root.main = true;
        root = root.all(match self.skin() {
            Some("aurora") => Some(hushed("ot-sc-sky", part("i", "")).add(part("i", "")).add(part("i", ""))),
            Some("holo") => Some(hushed("ot-sc-foil", Kid::Text(String::new()))),
            _ => None,
        });
        if self.skin() == Some("holo") {
            root = root.add(hushed("ot-sc-foil", Kid::Text(String::new())));
        }
        if self.has("follow") {
            let zones = part("span", "ot-sc-zones").set("aria-hidden", "true").all((0..15).map(|_| part::<N>("i", "")));
            root = root.add(zones);
        }
        root
    }

    pub fn finished(&self, root: Part<N>, shade: &Shade, more: &[super::css::Block]) -> Part<N> {
        let sheet = super::css::sheet(&root, shade, more);
        root.add(part("style", "").say(sheet))
    }

    pub fn sketch(&self, layers: &str, class: Option<&str>) -> Part<N> {
        let style = self.style();
        hushed(tw("ot-sc-art", class), Kid::Draw(scene(style, layers))).when(style != Style::Soft, "data-sc-draw", style.name())
    }

    pub fn picture(&mut self) -> Option<Part<N>> {
        let class = tw("ot-sc-pic", self.media_class.as_deref());
        if let Some(media) = self.media.take() {
            return Some(part("div", class).add(Kid::Own(media)));
        }
        let src = self.image.take()?;
        let alt = self.alt.take().unwrap_or_default();
        Some(part("div", class).add(part("img", "").set("src", src).set("alt", alt).set("loading", "lazy").set("decoding", "async")))
    }

    pub fn layers(&self) -> Option<String> {
        self.drawing.clone().or_else(|| self.art.map(|art| art.layers.to_string()))
    }

    pub fn lead(&mut self, usual: Option<super::Scene>) -> Option<Part<N>> {
        let class = self.art_class.clone();
        let bare = self.has("noart");
        let made = if bare { None } else { self.picture() }.or_else(|| {
            let layers = self.layers();
            match (layers, self.icon.take()) {
                _ if bare => None,
                (Some(layers), _) => Some(self.sketch(&layers, class.as_deref())),
                (None, Some(icon)) => Some(self.tile(icon)),
                (None, None) if self.ghosts.is_some() => None,
                (None, None) => Some(self.sketch(self.guess.or(usual).unwrap_or(INBOX).layers, class.as_deref())),
            }
        });
        let behind = self.ghosts.take().map(|name| hushed(tw("ot-sc-ghosts", self.ghosts_class.as_deref()), Kid::Draw(ghosts::ghosts(&name))));
        (made.is_some() || behind.is_some()).then(|| part("div", "ot-sc-lead").when(behind.is_some(), "data-sc-behind", "").all(behind).all(made))
    }

    pub fn tile(&self, icon: Visual) -> Part<N> {
        let kid: Kid<N> = match icon {
            Visual::Text(text) => part("b", "").say(text).into(),
            svg => Kid::from(svg),
        };
        hushed(tw("ot-sc-tile", self.icon_class.as_deref()), part("span", "").add(kid))
    }

    pub fn over(&mut self) -> Option<Part<N>> {
        let eyebrow = self.eyebrow.take().map(|text| part("span", "").say(text));
        let badge = self.badge.take().map(|text| part("span", "ot-sc-badge").say(text));
        (eyebrow.is_some() || badge.is_some()).then(|| part("p", tw("ot-sc-over", self.eyebrow_class.as_deref())).all(eyebrow).all(badge))
    }

    pub fn titled(&self, usual: u8, text: String) -> Option<Part<N>> {
        let tag = HEADS[usize::from(level_of(self.level, usual).clamp(1, 6)) - 1];
        full(text).map(|text| part(tag, tw("ot-sc-title", self.title_class.as_deref())).say(text))
    }

    pub fn worded(&self, text: String) -> Option<Part<N>> {
        full(text).map(|text| part("p", tw("ot-sc-text", self.text_class.as_deref())).say(text))
    }

    pub fn until_part(&mut self) -> Option<Part<N>> {
        self.until.as_ref()?;
        let left = self.left;
        if left.is_some_and(|left| left <= 0) {
            let text = self.ended.take().unwrap_or_else(|| self.word("ended").to_string());
            return Some(part("p", "ot-sc-hint").set("role", "status").set("data-sc-tone", "good").add(Kid::Draw(icons::check().to_string())).say(text));
        }
        let all = left.unwrap_or(0).max(0) as u64;
        let units = [("days", all / 86_400), ("hours", all / 3600 % 24), ("minutes", all / 60 % 60), ("seconds", all % 60)];
        let said = clock(left.unwrap_or(0)).said;
        let boxes = units.into_iter().skip(usize::from(all < 86_400 && left.is_some())).map(|(name, count)| {
            let shown = if left.is_some() { cells(&format!("{count:02}"), true) } else { part("span", "").say("--") };
            part::<N>("span", "ot-sc-unit").add(part("b", "").add(shown)).add(part("small", "").say(self.word(name)))
        });
        Some(part("div", "ot-sc-until").set("role", "timer").set("aria-live", "off").add(part("span", "sr-only").say(said)).add(part("span", "ot-sc-units").set("aria-hidden", "true").all(boxes.collect::<Vec<_>>())))
    }

    fn chip(&self, text: &str, view: &View<'_>) -> Part<N> {
        match &self.pick_href {
            Some(address) => anchor("ot-sc-chip", joined(address, text)),
            None if view.kit.onpick.is_some() => button("ot-sc-chip", Deed::Say(text.to_string())),
            None => part("span", "ot-sc-chip"),
        }
        .say(text)
    }

    pub fn chips(&self, view: &View<'_>) -> Vec<Part<N>> {
        let row = |lead: Option<&str>, all: &crate::Strs| {
            part("div", "ot-sc-chips").all(lead.map(|lead| part("span", "").say(lead))).all(all.iter().filter(|text| !text.is_empty()).map(|text| self.chip(text, view)).collect::<Vec<_>>())
        };
        let maybe = self.maybe.as_ref().filter(|all| !all.is_empty()).map(|all| row(Some(self.word("meant")), all));
        let suggest = self.suggest.as_ref().filter(|all| !all.is_empty()).map(|all| row(None, all));
        maybe.into_iter().chain(suggest).collect()
    }

    pub fn form(&mut self, view: &View<'_>) -> Vec<Part<N>> {
        let Some(label) = self.field.take() else { return Vec::new() };
        if let Some(sent) = &view.mood.sent {
            let thanks = filled(&self.thanks.take().unwrap_or_else(|| self.word("sent").to_string()), &[("value", sent)]);
            return vec![part("p", "ot-sc-hint").key("sent").set("role", "status").set("data-sc-tone", "good").add(Kid::Draw(icons::circle_check().to_string())).say(thanks)];
        }
        let email = self.field_kind.as_deref() == Some("email");
        let search = !email && (self.field_kind.is_none() || self.field_kind.as_deref() == Some("search"));
        let sign = if email { icons::mail() } else if search { icons::search() } else { icons::pen_line() };
        let name = self.field_name.take().unwrap_or_else(|| if email { "email" } else { "q" }.to_string());
        let mut input = part("input", "")
            .set("type", if email { "email" } else { "text" })
            .set("name", name)
            .set("aria-label", label.clone())
            .set("placeholder", self.field_hint.take().unwrap_or(label))
            .set("autocomplete", if email { "email" } else { "off" })
            .when(email, "inputmode", "email")
            .when(search, "enterkeyhint", "search")
            .when(view.mood.wrong, "aria-invalid", "true");
        input = if view.rich { input.set("value", view.kit.typed(view.mood)).on("input", act(Deed::Type)) } else { input.put("value", self.field_value.clone()) };
        let send = match self.field_button.take() {
            None if search => part("button", "ot-sc-btn ot-sc-side ot-sc-round").set("type", "submit").set("aria-label", self.word("find")).add(icon(icons::arrow_right())),
            label => part("button", "ot-sc-btn ot-sc-main").set("type", "submit").say(label.unwrap_or_else(|| self.word("send").to_string())),
        };
        let class = tw("ot-sc-form", self.field_class.as_deref());
        let mut form = part("form", class).key("form").when(search, "role", "search").put("action", self.field_to.clone()).when(view.mood.wrong, "data-sc-off", "").add(hushed("", icon(sign))).add(input).add(send);
        if view.kit.onsend.is_some() && view.rich {
            form = form.set("novalidate", "").on("submit", act(Deed::Send));
        }
        let wrong = view.mood.wrong && email;
        let hint = wrong.then(|| part("p", "ot-sc-hint").key("wrong").set("role", "alert").set("data-sc-tone", "bad").say(self.word("wrong")));
        std::iter::once(form).chain(hint).collect()
    }

    pub fn dropped(&mut self, view: &View<'_>) -> Option<Part<N>> {
        let text = self.drop.take()?;
        let mut input = part("input", "")
            .set("type", "file")
            .set("multiple", "")
            .set("aria-label", text.clone())
            .set("name", self.drop_name.take().unwrap_or_else(|| "files".to_string()))
            .put("accept", self.accept.take());
        if view.kit.onfiles.is_some() {
            input = input.on("change", act(Deed::Files));
        }
        let hint = self.drop_hint.take().map(|hint| part("span", "").say(hint));
        Some(part("label", "ot-sc-drop").add(hushed("", icon(icons::upload()))).add(part("b", "").say(text)).all(hint).add(input))
    }

    fn told(&self, item: &SceneItem, link: bool) -> Part<N> {
        let title = match item.href.clone().filter(|_| link) {
            Some(href) => part("b", "").add(anchor("", href).say(item.title.clone())),
            None => part("b", "").say(item.title.clone()),
        };
        part("span", "ot-sc-what").add(title).all(item.text.clone().map(|text| part("span", "").say(text)))
    }

    pub fn ticking(&self) -> bool {
        self.onstep.is_some() || self.remember.is_some()
    }

    pub fn plan(&self, view: &View<'_>) -> Option<Part<N>> {
        let steps = self.steps.as_ref().filter(|steps| !steps.0.is_empty())?;
        let ticks = view.kit.ticks(view.mood);
        let here = self.step.map(|step| step.get().max(1.0) as usize - 1).or_else(|| ticks.iter().position(|done| !done));
        let done = |at: usize| ticks.get(at).copied().unwrap_or(false);
        let ticking = view.rich && view.kit.steps > 0 && self.ticking();
        let rows = steps.0.iter().enumerate().map(|(at, item)| {
            let state = if done(at) { "done" } else if here == Some(at) { "here" } else { "next" };
            let mark: Kid<N> = match &item.icon {
                Some(sign) if !done(at) => icon(sign.clone()),
                _ if done(at) || ticking => Kid::Draw(TICK.into()),
                _ => Kid::Text((at + 1).to_string()),
            };
            let dot = if ticking && !view.kit.fixed(at) {
                button("ot-sc-dot", Deed::Step(at)).set("role", "checkbox").set("aria-checked", done(at).to_string()).set("aria-label", item.title.clone()).add(mark)
            } else {
                hushed("ot-sc-dot", mark)
            };
            let end = item.at.clone().or(item.value.clone()).map(|text| part("span", "").say(text));
            let go = item.href.as_ref().filter(|_| !done(at)).map(|_| icon::<N>(icons::chevron_right()));
            let end = (end.is_some() || go.is_some()).then(|| part("span", "ot-sc-end").all(end).all(go));
            part("li", "").set("data-sc-at", state).when(state == "here", "aria-current", "step").add(dot).add(self.told(item, true)).all(end)
        });
        let list = part("ol", tw("ot-sc-steps", self.steps_class.as_deref())).all(rows.collect::<Vec<_>>());
        let tracked = ticking || ticks.iter().any(|done| *done);
        let count = ticks.iter().filter(|done| **done).count();
        let text = filled(self.word("done"), &[("n", &count.to_string()), ("all", &ticks.len().to_string())]);
        let head = tracked.then(|| part("p", "").set("role", "status").add(part("span", "").say(text)).add(pace(count as f64 * 100.0 / ticks.len().max(1) as f64)));
        Some(part("div", "ot-sc-plan").all(head).add(list))
    }

    fn shot(&self, item: &SceneItem) -> Part<N> {
        let inside: Kid<N> = match (&item.image, item.art, &item.icon) {
            (Some(src), ..) => part("img", "").set("src", src.clone()).set("alt", "").set("loading", "lazy").into(),
            (None, Some(art), _) => self.sketch(art.layers, None).into(),
            (None, None, Some(sign)) => part("span", "").add(icon(sign.clone())).into(),
            _ => part("span", "").add(icon(icons::plus())).into(),
        };
        hushed("ot-sc-shot", inside)
    }

    pub fn cards(&self) -> Option<Part<N>> {
        let all = self.starters.as_ref().filter(|all| !all.0.is_empty())?;
        let rows = all.0.iter().enumerate().map(|(at, item)| {
            let card = match item.href.clone() {
                Some(href) => anchor("ot-sc-card", href),
                None => button("ot-sc-card", Deed::Pick(at)),
            };
            let badge = item.badge.clone().map(|badge| part("span", "ot-sc-badge").say(badge));
            part("li", "").add(card.add(self.shot(item)).add(self.told(item, false).all(badge)))
        });
        Some(part("ul", "ot-sc-cards").all(rows.collect::<Vec<_>>()))
    }

    pub fn places(&self) -> Vec<Part<N>> {
        let Some(all) = self.links.as_ref().filter(|all| !all.0.is_empty()) else { return Vec::new() };
        let rows = all.0.iter().map(|item| {
            let sign = item.icon.clone().map(|sign| hushed("ot-sc-sign", icon(sign)));
            let end = part("span", "ot-sc-end").all(item.badge.clone().map(|badge| part("span", "").say(badge))).add(icon(icons::chevron_right()));
            part("li", "").add(anchor("ot-sc-go", item.href.clone().unwrap_or_else(|| "/".into())).all(sign).add(self.told(item, false)).add(end))
        });
        let head = part("p", "ot-sc-fine").say(self.links_title.clone().unwrap_or_else(|| self.word("places").to_string()));
        vec![head, part("ul", "ot-sc-links").all(rows.collect::<Vec<_>>())]
    }

    pub fn meter(&self) -> Option<Part<N>> {
        let (used, of) = (self.used?.get(), self.of.map_or(100.0, Num::get));
        let show = crate::kit::number;
        let text = self.used_text.clone().unwrap_or_else(|| filled(self.word("used"), &[("n", &show(used)), ("all", &show(of))]));
        let share = if of > 0.0 { used * 100.0 / of } else { 100.0 };
        Some(part("div", "ot-sc-meter").add(pace(share)).add(part("span", "").say(text)))
    }

    pub fn copier(&self, name: &'static str, view: &View<'_>) -> Part<N> {
        let said = view.said(name);
        let (sign, text) = match said {
            Some(true) => (icons::check(), "copied"),
            Some(false) => (icons::x(), "refused"),
            None => (icons::copy(), "copy"),
        };
        button("ot-sc-copy", Deed::Copy(name)).put("data-sc-said", said.map(|good| if good { "yes" } else { "no" }.to_string())).add(icon(sign)).add(part("span", "").set("aria-live", "polite").say(self.word(text)))
    }

    pub fn coded(&mut self, view: &View<'_>) -> Option<Part<N>> {
        let code = self.code.take()?;
        let prompt = self.prompt.take().map(|prompt| part("i", "").set("aria-hidden", "true").say(prompt));
        let shown = part("code", "").set("tabindex", "0").all(prompt).say(code);
        Some(part("div", "ot-sc-code").set("dir", "ltr").add(shown).all((view.rich && self.has("copy")).then(|| self.copier("code", view))))
    }

    pub fn listed(&self) -> Option<Part<N>> {
        let points = self.points.as_ref().filter(|points| !points.is_empty())?;
        Some(part("ul", "ot-sc-points").all(points.iter().map(|text| part("li", "").add(icon(icons::check())).add(part("span", "").say(text.clone()))).collect::<Vec<_>>()))
    }

    pub fn marks(&self) -> Option<Part<N>> {
        let logos = self.logos.as_ref().filter(|logos| !logos.0.is_empty())?;
        let one = |visual: &Visual| part("span", "").add(match visual {
            Visual::Text(text) => part("span", "").say(text.clone()).into(),
            svg => Kid::from(svg.clone()),
        });
        Some(part("div", "ot-sc-logos").set("aria-hidden", "true").all(logos.0.iter().map(one).collect::<Vec<_>>()))
    }

    pub fn folk(&self) -> Option<Part<N>> {
        let people = self.people.as_ref().filter(|people| !people.is_empty())?;
        let faces = part("span", "ot-sc-faces").set("aria-hidden", "true").all(people.iter().take(5).map(|name| face(name, "", None)).collect::<Vec<_>>());
        let names = people.iter().cloned().collect::<Vec<_>>().join(", ");
        let text = self.people_text.clone();
        let hidden = text.is_none();
        Some(part("p", "ot-sc-folk").add(faces).add(part("span", if hidden { "sr-only" } else { "" }).say(text.unwrap_or(names))))
    }

    pub fn main_button(&mut self, usual: Option<&'static str>, view: &View<'_>) -> Option<Part<N>> {
        let trying = view.mood.trying.is_some();
        let retry = view.kit.onretry.is_some() || view.kit.retry.is_some();
        let alive = self.href.is_some() || view.kit.onaction.is_some() || retry;
        let given = self.cta.take();
        let label = given.or_else(|| alive.then(|| usual.filter(|_| !retry).unwrap_or_else(|| self.word("again")).to_string()))?;
        let busy = self.busy == Some(true) || trying;
        let label = if trying { self.word("trying").to_string() } else { label };
        let class = tw("ot-sc-btn ot-sc-main", self.button_class.as_deref());
        let made = match self.href.clone().filter(|_| view.kit.onaction.is_none() && !busy) {
            Some(href) => anchor(class, href),
            None => button(class, Deed::Main).when(busy, "aria-disabled", "true").when(busy, "aria-busy", "true"),
        };
        let sign = if busy { Some(hushed("ot-sc-spin", Kid::Text(String::new()))) } else { self.cta_icon.take().map(|sign| hushed("contents", icon(sign))) };
        let key = self.hotkey.as_ref().map(|keys| hushed("ot-sc-key", Kid::Text(keys.split(',').next().unwrap_or_default().trim().to_uppercase())));
        Some(made.put("aria-keyshortcuts", self.hotkey.clone()).all(sign).add(part("span", "").say(label)).all(key))
    }

    pub fn row(&mut self, usual: Option<&'static str>, view: &View<'_>) -> Vec<Kid<N>> {
        let main = self.main_button(usual, view);
        let second = self.cta2.take().map(|label| {
            let class = "ot-sc-btn ot-sc-side";
            match self.href2.take() {
                Some(href) => anchor(class, href),
                None => button(class, Deed::Second),
            }
            .say(label)
        });
        let more = self.more.take().map(|label| anchor("ot-sc-link", self.link.take().unwrap_or_else(|| "/".into())).say(label).add(icon(icons::chevron_right())));
        let own = self.action.take().map(Kid::Own);
        own.into_iter().chain([main, second, more].into_iter().flatten().map(Kid::from)).collect()
    }

    pub fn acts(&mut self, kids: Vec<Kid<N>>) -> Option<Part<N>> {
        (!kids.is_empty()).then(|| part("div", tw("ot-sc-acts", self.actions_class.as_deref())).all(kids))
    }

    pub fn waiting(&self, what: What, view: &View<'_>) -> Option<Part<N>> {
        let clock = view.mood.clock.as_ref().filter(|clock| clock.what == what)?;
        let left = view.left(what)?;
        let rests = clock.since.is_none();
        let ring = part("i", "").key(format!("{}{rests}", clock.stamp)).set("aria-hidden", "true").set("data-sc-clock", format!("{}-{}", clock.all as u64, clock.spent as u64)).when(rests, "data-sc-rest", "");
        let text = counted(self.word(if what == What::Retry { "retrying" } else { "next" }), left);
        Some(part("div", "ot-sc-wait").key("wait").add(ring).add(text))
    }

    pub fn net(&self, view: &View<'_>) -> Option<Part<N>> {
        (view.kit.auto && view.mood.back).then(|| part("p", "ot-sc-hint").key("net").set("role", "status").set("data-sc-tone", "good").add(icon(icons::wifi())).say(self.word("online")))
    }

    pub fn tail(&mut self) -> Vec<Part<N>> {
        let tip = self.tip.take().map(|text| part("p", "ot-sc-tip").add(icon(icons::lightbulb())).add(part("span", "").say(text)));
        let note = self.note.take().map(|text| part("p", "ot-sc-note").say(text));
        let foot = self.footer.take().map(|footer| part("div", tw("ot-sc-foot", self.footer_class.as_deref())).add(Kid::Own(footer)));
        [tip, note, foot].into_iter().flatten().collect()
    }

    pub fn holding(part: Part<N>) -> Part<N> {
        part.on("mouseenter", act(Deed::Hold(POINTER, true)))
            .on("mouseleave", act(Deed::Hold(POINTER, false)))
            .on("focusin", act(Deed::Hold(FOCUS, true)))
            .on("focusout", act(Deed::Hold(FOCUS, false)))
    }

    pub fn base_kit(&mut self) -> Kit {
        let steps = self.steps.as_ref().map(|steps| &steps.0[..]).unwrap_or_default();
        let until = self.step.map_or(0, |step| step.get().max(1.0) as usize - 1);
        let named = |all: &Option<super::item::SceneItems>| all.as_ref().map(|all| all.0.iter().map(|item| (item.title.clone(), item.run.clone())).collect::<Vec<_>>()).unwrap_or_default();
        Kit {
            steps: steps.len(),
            ready: steps.iter().enumerate().map(|(at, item)| item.done || at < until).collect(),
            remember: self.remember.clone(),
            retry: self.retry_in.map(crate::kit::alert::item::Lasting::millis),
            tries: self.tries.map(|tries| tries.get().max(0.0) as u32),
            auto: self.has("auto"),
            kind: self.field_kind.clone(),
            start: self.field_value.clone().unwrap_or_default(),
            copies: self.code.iter().map(|code| ("code", code.clone())).collect(),
            main_href: self.href.clone(),
            onaction: self.onaction.take(),
            onsecond: self.onsecond.take(),
            onretry: self.onretry.take(),
            onend: self.onend.take(),
            onsend: self.onsend.take(),
            onpick: self.onpick.take(),
            onfiles: self.onfiles.take(),
            onstep: self.onstep.clone(),
            picks: named(&self.starters),
            ..Kit::default()
        }
    }
}
