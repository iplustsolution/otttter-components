use super::words::Words;
use super::{own_part, tip_css, Tip};
use crate::kit::cx;
use crate::kit::prose::link::safe;
use crate::kit::tick::{part, sign, Kid, Part};
use crate::{icons, Strs, Variant, Visual};

const HUES: [(&str, [&str; 4]); 5] = [
    ("info", ["[--tt-k:#38bdf8]", "[--tt-k:#0369a1] dark:[--tt-k:#38bdf8]", "[--tt-k:#0369a1]", "[--tt-k:#38bdf8] dark:[--tt-k:#0369a1]"]),
    ("success", ["[--tt-k:#34d399]", "[--tt-k:#047857] dark:[--tt-k:#34d399]", "[--tt-k:#047857]", "[--tt-k:#34d399] dark:[--tt-k:#047857]"]),
    ("warning", ["[--tt-k:#fbbf24]", "[--tt-k:#b45309] dark:[--tt-k:#fbbf24]", "[--tt-k:#b45309]", "[--tt-k:#fbbf24] dark:[--tt-k:#b45309]"]),
    ("danger", ["[--tt-k:#f87171]", "[--tt-k:#b91c1c] dark:[--tt-k:#f87171]", "[--tt-k:#b91c1c]", "[--tt-k:#f87171] dark:[--tt-k:#b91c1c]"]),
    ("tip", ["[--tt-k:#c4b5fd]", "[--tt-k:#6d28d9] dark:[--tt-k:#c4b5fd]", "[--tt-k:#6d28d9]", "[--tt-k:#c4b5fd] dark:[--tt-k:#6d28d9]"]),
];
const STAR: &str = "M8 1.6l1.95 3.95 4.35.63-3.15 3.07.75 4.35L8 11.55 4.1 13.6l.75-4.35L1.7 6.18l4.35-.63z";
const POINTS: usize = 48;

fn kind_of(name: &str) -> &'static str {
    match name.trim().to_ascii_lowercase().as_str() {
        "success" | "ok" | "good" | "done" => "success",
        "warning" | "warn" | "caution" => "warning",
        "danger" | "error" | "critical" => "danger",
        "tip" | "hint" | "idea" => "tip",
        _ => "info",
    }
}

fn kind_icon(kind: &str) -> Visual {
    match kind {
        "success" => icons::circle_check().into(),
        "warning" => icons::triangle_exclamation_point().into(),
        "danger" => icons::octagon_exclamation_point().into(),
        "tip" => icons::lightbulb().into(),
        _ => icons::info().into(),
    }
}

fn paint(color: &str) -> String {
    if color.to_ascii_lowercase().contains("url") {
        return String::new();
    }
    color.chars().filter(|letter| letter.is_ascii_alphanumeric() || "#(),.%/ -".contains(*letter)).take(48).collect()
}

fn line(values: &[f64]) -> Option<(String, f64, f64)> {
    let known: Vec<f64> = values.iter().copied().filter(|value| value.is_finite()).collect();
    if known.len() < 2 {
        return None;
    }
    let count = known.len().min(POINTS);
    let picked: Vec<f64> = (0..count).map(|at| known[at * (known.len() - 1) / (count - 1)]).collect();
    let (low, high) = picked.iter().fold((f64::MAX, f64::MIN), |(low, high), value| (low.min(*value), high.max(*value)));
    let span = if high - low > 0.0 { high - low } else { 1.0 };
    let spot = |at: usize| (at as f64 * 100.0 / (count - 1) as f64, 27.0 - (picked[at] - low) / span * 24.0);
    let path: Vec<String> = (0..count).map(spot).map(|(x, y)| format!("{x:.1} {y:.1}")).collect();
    let (x, y) = spot(count - 1);
    Some((path.join("L"), x, y))
}

impl<N> Tip<N> {
    pub(super) fn is_card(&self) -> bool {
        self.title.is_some()
            || self.image.is_some()
            || self.video.is_some()
            || self.avatar.is_some()
            || self.status.is_some()
            || self.link.is_some()
            || self.foot.is_some()
            || self.steps.is_some()
            || self.code.is_some()
            || self.colors.is_some()
            || self.progress.is_some()
            || self.chart.is_some()
            || self.rows.is_some()
            || self.more.is_some()
    }

    fn is_light(&self) -> bool {
        let look = &self.look;
        ["light", "paper", "clay", "crystal"].iter().any(|word| look.has(word)) || matches!(look.variant, Some(Variant::Soft | Variant::Outline | Variant::Ghost | Variant::Link | Variant::Dashed | Variant::Glass))
    }

    fn mark(&mut self) -> Option<Part<N>> {
        let ground = match () {
            () if self.look.has("invert") => 3,
            () if self.look.has("paper") => 2,
            () => usize::from(self.is_light()),
        };
        let kind = self.kind.as_deref().map(kind_of);
        let visual = self.icon.take().or_else(|| kind.map(kind_icon))?;
        let hue = kind.filter(|_| self.look.color.is_none()).and_then(|kind| HUES.iter().find(|(name, _)| *name == kind)).map_or("", |(_, grounds)| grounds[ground]);
        Some(sign(&cx(&["ot-tt-i", hue]), visual))
    }

    fn media(&mut self) -> Option<Part<N>> {
        let alt = self.alt.take().unwrap_or_default();
        if let Some(video) = self.video.take().as_deref().and_then(safe) {
            let still = self.image.take().as_deref().and_then(safe);
            let film = part("video", "").set("src", video).put("poster", still).set("muted", "").set("autoplay", "").set("loop", "").set("playsinline", "").set("preload", "metadata");
            let film = if alt.is_empty() { film.set("aria-hidden", "true") } else { film.set("aria-label", alt) };
            return Some(part("span", "ot-tt-pic").add(film));
        }
        let image = self.image.take().as_deref().and_then(safe)?;
        Some(part("span", "ot-tt-pic").add(part("img", "").set("src", image).set("alt", alt).set("loading", "lazy").set("decoding", "async")))
    }

    fn face(&mut self) -> Option<Part<N>> {
        let status = self.status.as_deref().map(|status| match crate::kit::presence::presence(status).map(|one| one.key) {
            Some("online" | "ok") => "on",
            Some("away" | "slow") => "away",
            Some("busy" | "dnd" | "down") => "busy",
            _ => "off",
        });
        if self.avatar.is_none() && status.is_none() {
            return None;
        }
        let name = self.title.clone().unwrap_or_default();
        let picture = self.avatar.take().as_deref().and_then(safe).map(|url| part("img", "").set("src", url).set("alt", "").set("loading", "lazy"));
        let dot = status.map(|key| part("span", "ot-tt-dot").set("data-s", key));
        let ground = if self.is_light() { "ot-tt-who [--tt-ground:#fff] dark:[--tt-ground:#292524]" } else { "ot-tt-who dark:[--tt-ground:#292524]" };
        Some(part("span", ground).set("aria-hidden", "true").add(part("span", "").say(crate::kit::initials(&name))).all(picture).all(dot))
    }

    fn number(&mut self) -> Option<Part<N>> {
        let value = self.value.take()?;
        let trend = self.trend.map(|trend| trend.get()).filter(|trend| trend.is_finite()).map(|trend| {
            let (way, arrow) = if trend < 0.0 { ("down", "\u{2193}") } else { ("up", "\u{2191}") };
            let shown = (trend.abs() * 10.0).round() / 10.0;
            part("span", "ot-tt-tr").set("data-way", way).say(format!("{arrow} {shown}%"))
        });
        Some(part("span", "ot-tt-n").add(part("b", "").say(value)).all(trend))
    }

    fn stars(&mut self) -> Option<Part<N>> {
        let rating = self.rating.map(|rating| rating.get()).filter(|rating| rating.is_finite())?.clamp(0.0, 5.0);
        let shown = (rating * 10.0).round() / 10.0;
        let stars: String = (0..5).map(|at| format!("<path transform=\"translate({} 0)\" d=\"{STAR}\"/>", at * 16)).collect();
        let part_of = shown * 16.0;
        let clip = format!(
            "<svg viewBox=\"0 0 80 16\" aria-hidden=\"true\"><g opacity=\".28\">{stars}</g><svg width=\"{part_of:.1}\" height=\"16\" viewBox=\"0 0 {part_of:.1} 16\" preserveAspectRatio=\"xMinYMin slice\"><g class=\"ot-tt-gold\">{stars}</g></svg></svg>"
        );
        Some(part("span", "ot-tt-rt").add(Kid::Draw(clip)).add(part("b", "").say(format!("{shown}"))))
    }

    fn bar(&mut self) -> Option<Part<N>> {
        let share = self.progress.map(|share| share.get()).filter(|share| share.is_finite())?.clamp(0.0, 100.0);
        let whole = share.round();
        Some(
            part("span", "ot-tt-bar")
                .add(Kid::Draw(format!("<svg viewBox=\"0 0 100 6\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"100\" height=\"6\" opacity=\".2\"/><rect class=\"ot-tt-go\" width=\"{share:.1}\" height=\"6\"/></svg>")))
                .add(part("b", "").say(format!("{whole}%"))),
        )
    }

    fn table(&mut self) -> Option<Part<N>> {
        let rows = self.rows.take()?;
        let rows = rows.0.into_iter().take(12).enumerate().map(|(at, (name, value))| {
            part("span", "ot-tt-row").set("role", "listitem").add(part("i", "").set("data-c", (at % 6).to_string()).set("aria-hidden", "true")).add(part("span", "").say(name)).add(part("b", "").say(value))
        });
        Some(part("span", "ot-tt-rows").set("role", "list").all(rows))
    }

    fn swatches(&mut self) -> Option<Part<N>> {
        let Strs(all) = self.colors.take()?;
        let all: Vec<String> = all.iter().map(|color| paint(color)).filter(|color| !color.trim().is_empty()).take(12).collect();
        let several = all.len() > 3;
        let chips = all.into_iter().map(|color| {
            let chip = Kid::Draw(format!("<svg viewBox=\"0 0 16 16\" aria-hidden=\"true\"><rect width=\"16\" height=\"16\" rx=\"5\" fill=\"{color}\"/></svg>"));
            let said = part("span", if several { "sr-only" } else { "" }).say(color);
            part("span", "ot-tt-sw").set("role", "listitem").add(chip).add(said)
        });
        Some(part("span", "ot-tt-sws").set("role", "list").all(chips))
    }

    fn way(&mut self) -> Option<Part<N>> {
        let link = self.link.take()?;
        let href = safe(&link.href)?;
        let words = if link.words.is_empty() { Words::of(self.lang.as_deref()).learn.into() } else { link.words };
        let away = href.starts_with("http");
        Some(
            part("a", "ot-tt-a")
                .set("href", href)
                .when(away, "target", "_blank")
                .when(away, "rel", "noopener noreferrer")
                .say(words)
                .add(sign("", if away { icons::arrow_up_right() } else { icons::arrow_right() })),
        )
    }

    fn place_of_finger(&self, id: &str) -> Option<String> {
        let (x, y) = self.at?;
        let quiet = x < 0.0 && y < 0.0;
        let across = "position:fixed;left:anchor(--ot-tt-w left);right:anchor(--ot-tt-w right)";
        let down = "top:anchor(--ot-tt-w top);bottom:anchor(--ot-tt-w bottom)";
        let spot = match () {
            () if quiet => format!("{across};{down}"),
            () if self.look.has("follow_x") => format!("position:fixed;left:{x:.0}px;width:0;{down}"),
            () if self.look.has("follow_y") => format!("{across};top:{y:.0}px;height:0"),
            () => format!("position:fixed;left:{x:.0}px;top:{y:.0}px;width:0;height:0"),
        };
        Some(format!("#{id}-at{{{spot}}}@media(prefers-reduced-motion:no-preference){{#{id}-at{{transition:left .09s linear,top .09s linear}}}}"))
    }

    pub fn inside(&mut self, keys: Option<N>) -> Part<N> {
        let card = self.is_card();
        let mut root = if self.done == Some(true) {
            let done = self.done_words();
            part("span", "ot-tt-r").add(part("span", "ot-tt-ok").set("aria-hidden", "true").add(Kid::Draw("<svg viewBox=\"0 0 16 16\"><path d=\"M3.2 8.6l3.1 3.1 6.5-7\"/></svg>".into()))).add(part("span", "").say(done))
        } else if card {
            self.card(keys)
        } else {
            let typed = if self.look.has("typed") { "ot-tt-ty" } else { "" };
            let (mark, number, stars) = (self.mark(), self.number(), self.stars());
            part("span", "ot-tt-r").all(mark).all(self.text.take().map(|text| part("span", typed).say(text))).all(number).all(stars).all(own_part(keys))
        };
        if let Some(seconds) = self.timer.map(|timer| timer.get()).filter(|timer| timer.is_finite() && *timer > 0.0) {
            root = root.add(part("i", "ot-tt-tm").set("data-s", format!("{:.0}", seconds.clamp(1.0, 600.0))).set("aria-hidden", "true"));
        }
        root
    }

    pub fn css(&self, id: &str, inside: &Part<N>) -> String {
        let mut css = tip_css::sheet(inside);
        css.push_str(&self.place_of_finger(id).unwrap_or_default());
        if self.look.has("cut") {
            css.push_str(tip_css::CUT);
        }
        css
    }

    fn card(&mut self, keys: Option<N>) -> Part<N> {
        let media = self.media();
        let (face, mark) = (self.face(), self.mark());
        let typed = if self.look.has("typed") { "ot-tt-ty" } else { "" };
        let (title, text) = (self.title.take(), self.text.take().filter(|text| !text.is_empty()));
        let single = title.is_none();
        let words = part("span", "ot-tt-w")
            .all(title.map(|title| part("b", "").say(title)))
            .all(text.map(|text| part("span", cx(&["ot-tt-x", typed])).say(text)));
        let head = part("span", "ot-tt-h").set("data-one", if single { "true" } else { "false" }).all(face).all(mark).add(words).all(own_part(keys));
        let chart = self.chart.take().and_then(|chart| line(&chart.0)).map(|(path, x, y)| {
            Kid::Draw(format!(
                "<svg class=\"ot-tt-ch\" viewBox=\"0 0 100 30\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><path class=\"ot-tt-ar\" d=\"M{path}L100 30L0 30Z\"/><path class=\"ot-tt-li\" vector-effect=\"non-scaling-stroke\" d=\"M{path}\"/><path class=\"ot-tt-en\" vector-effect=\"non-scaling-stroke\" d=\"M{x:.1} {y:.1}h.01\"/></svg>"
            ))
        });
        let steps = self.steps.take().filter(|steps| !steps.is_empty()).map(|steps| part("span", "ot-tt-st").set("role", "list").all(steps.0.into_iter().take(9).map(|step| part("span", "").set("role", "listitem").say(step))));
        let code = self.code.take().map(|code| part("code", "ot-tt-code").say(code));
        let more = self.more.take().map(|more| part("span", "ot-tt-more").add(part("span", "").add(part("span", "ot-tt-x").say(more))));
        let (number, stars, bar, table, swatches) = (self.number(), self.stars(), self.bar(), self.table(), self.swatches());
        let foot = own_part(self.foot.take()).into_iter().chain(self.way().map(Kid::Part)).collect::<Vec<_>>();
        let foot = (!foot.is_empty()).then(|| part("span", "ot-tt-f").all(foot));
        let inner = part("span", if media.is_some() { "ot-tt-c ot-tt-under" } else { "ot-tt-c" }).add(head).all(number).all(chart).all(table).all(stars).all(bar).all(swatches).all(steps).all(code).all(more).all(foot);
        match media {
            Some(media) => part("span", "ot-tt-m").add(media).add(inner),
            None => inner,
        }
    }
}
