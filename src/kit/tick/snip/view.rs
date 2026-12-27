use std::cell::RefCell;

use super::guard::{self, Piece};
use super::item::{encode, SnipBlank, SnipFlag, SnipStep, SnipWay};
use super::quote::{Bit, Fill, Place, Row, Sort, Tongue};
use super::{Deed, Held, Kit, Mood, Plan, Snippet, NONE};
use crate::icons;
use crate::kit::data::SR;
use crate::kit::ink::shell::shell;
use crate::kit::ink::Ink;
use crate::kit::many_css::hue;
use crate::kit::tick::snip_css as css;
use crate::kit::tick::stat::figure::Format;
use crate::kit::tick::{button, part, sign, Act, Kid, Part};
use crate::kit::form::{POP_CARD, POP_MOTION, POP_SURFACE};
use crate::kit::{cx, MUTED};
use crate::{Color, Size, Visual};

const SEAT: u32 = 0xE000;
const SNUG: usize = 20;
const TICK: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M5 12.8l4.6 4.7L19.4 7\"/></svg>";

pub(super) struct Live<'a> {
    pub kit: &'a Kit,
    pub mood: &'a Mood,
    pub said: &'a str,
    pub shakes: usize,
    pub value: &'a str,
}

pub(super) struct Now<'a> {
    pub on: Option<&'a str>,
    pub live: Option<Live<'a>>,
}

struct Draw<'a> {
    p: &'a Snippet<()>,
    now: &'a Now<'a>,
    way: SnipWay,
    blanks: Vec<SnipBlank>,
    seen: RefCell<Vec<String>>,
}

fn act(deed: Deed) -> Act {
    Act::Snip(deed)
}

fn icon<N>(visual: impl Into<Visual>) -> Part<N> {
    sign("ot-sn-i", visual)
}

fn drawn<N>(path: &str) -> Part<N> {
    part("span", "ot-sn-i").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">{path}</svg>")))
}

fn mark<N>(name: &str) -> Option<Part<N>> {
    let lower = name.to_lowercase();
    let path = match lower.as_str() {
        "npm" => "<path d=\"M4 4h16v16H4zM12 20V9.5h3.6V20\"/>",
        "pnpm" => "<path d=\"M4 4h4.6v4.6H4zM9.7 4h4.6v4.6H9.7zM15.4 4H20v4.6h-4.6zM15.4 9.7H20v4.6h-4.6zM9.7 9.7h4.6v4.6H9.7zM9.7 15.4h4.6V20H9.7zM4 15.4h4.6V20H4zM15.4 15.4H20V20h-4.6z\"/>",
        "yarn" => "<circle cx=\"12\" cy=\"12\" r=\"8.4\"/><path d=\"M5 8c5 0 9.5 3.4 11.4 11M8 4.7c5 .5 9.8 4.5 11.6 9.6M4 14.5c3 .2 5.6 2.2 7 5.8\"/>",
        "bun" => "<path d=\"M3.6 13.2C3.6 8 7.6 5 12 5s8.4 3 8.4 8.2c0 3.6-3.4 5.8-8.4 5.8s-8.4-2.2-8.4-5.8zM8.8 12v.2M15.2 12v.2M10.4 14.6c1 .9 2.2.9 3.2 0\"/>",
        "deno" => "<circle cx=\"12\" cy=\"12\" r=\"8.6\"/><path d=\"M12.8 20.4c-.2-3-1.2-4.4-2.4-5.4-2.2-.2-3.6-1.5-3.6-3.4 0-2.4 2.2-4 4.9-4 3.2 0 5 2 5.6 5l1 4M12.4 10.4v.2\"/>",
        "cargo" | "cargo install" | "cargo binstall" => "<path d=\"M12 3.4l8 4.2v8.8l-8 4.2-8-4.2V7.6zM4.2 7.8L12 12l7.8-4.2M12 12v8.4M8 5.6l7.9 4.2\"/>",
        "pip" | "uv" | "poetry" => "<path d=\"M8.4 11.4h5.2a2 2 0 0 0 2-2V5.8a2 2 0 0 0-2-2h-3.2a2 2 0 0 0-2 2v1.8h4M8.4 7.6H6a2 2 0 0 0-2 2v4.6a2 2 0 0 0 2 2h2.4M15.6 12.4h-5.2a2 2 0 0 0-2 2v3.8a2 2 0 0 0 2 2h3.2a2 2 0 0 0 2-2v-1.8h-4M15.6 16.4H18a2 2 0 0 0 2-2V9.8a2 2 0 0 0-2-2h-2.4\"/>",
        "brew" => "<path d=\"M6 9.4h10v9a1.6 1.6 0 0 1-1.6 1.6H7.6A1.6 1.6 0 0 1 6 18.4zM16 11.4h2.2a1.6 1.6 0 0 1 1.6 1.6v2.4a1.6 1.6 0 0 1-1.6 1.6H16M6 9.4a2.4 2.4 0 0 1 1.4-4.2 3.6 3.6 0 0 1 6.6-.2 2.4 2.4 0 0 1 2 4.4\"/>",
        "winget" | "scoop" | "choco" | "windows" | "powershell" | "cmd" => "<path d=\"M4 5.8l6.8-1v6.5H4zM13 4.5l7-1v7.8h-7zM4 13.2h6.8v6.5l-6.8-1zM13 13.2h7v7.7l-7-1z\"/>",
        "docker" => "<path d=\"M3.6 12.6h16.8c-.4 4-3.4 6.6-8.2 6.6s-7.8-2.4-8.6-6.6zM6 12.4V9.6h3v2.8M9 12.4V9.6h3v2.8M12 12.4V9.6h3v2.8M9 9.6V6.8h3v2.8\"/>",
        "macos" | "mac" => "<path d=\"M4.6 5.4h14.8v9.8H4.6zM2.8 18.6h18.4M10.4 5.6h3.2\"/>",
        "linux" | "apt" | "dnf" | "pacman" | "apk" | "snap" | "unix" | "curl" | "wget" => "<path d=\"M3.6 5h16.8v14H3.6zM7 9.2l2.8 2.8L7 14.8M12.4 15h4.4\"/>",
        _ => return None,
    };
    Some(drawn(path))
}

fn sigil<N>(kind: &str) -> Option<Part<N>> {
    Some(match kind {
        "key" => icon(icons::key_round()),
        "hash" | "uuid" => icon(icons::hash()),
        "address" => icon(icons::map_pin()),
        "coupon" => icon(icons::ticket()),
        "link" => icon(icons::link()),
        "connection" => icon(icons::database()),
        "env" => icon(icons::lock()),
        _ => return None,
    })
}

fn sound(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    ["https://", "http://", "mailto:", "/", "#", "."].iter().any(|start| lower.starts_with(start))
}

fn many(count: f64) -> String {
    Format::new(None, None, None).write(count)
}

impl<'a> Draw<'a> {
    fn held(&self) -> Held<'a> {
        self.now.live.as_ref().map_or(NONE, |live| live.mood.held())
    }

    fn on(&self, key: &str) -> bool {
        self.now.on == Some(key)
    }

    fn spot(&self, name: &str) -> String {
        self.now.live.as_ref().map_or_else(String::new, |live| format!("{}-{name}", live.kit.id))
    }

    fn what(&self) -> &'static str {
        match self.p.sort() {
            "key" => "key",
            "hash" => "hash",
            "uuid" => "id",
            "address" => "address",
            "coupon" => "code",
            "color" => "color",
            "link" => "link",
            "connection" => "connection text",
            "env" => "settings",
            "text" => "text",
            _ => "command",
        }
    }

    fn done(&self) -> String {
        self.p.copied.clone().unwrap_or_else(|| "Copied".into())
    }

    fn pieces(&self, line: &str, sort: Sort, tongue: Tongue) -> Vec<Piece> {
        let plain = |ink: Ink| vec![Piece { ink, text: line.into(), secret: false }];
        let found = match (sort, self.p.sort()) {
            (Sort::Note, _) => plain(Ink::Note),
            (Sort::Result | Sort::Blank, _) => plain(Ink::Plain),
            (_, "env") => guard::env(line),
            (_, "connection" | "link") => guard::address(line),
            _ if tongue == Tongue::Plain => plain(Ink::Plain),
            _ => shell(line).into_iter().map(|(ink, text)| Piece { ink, text: text.into(), secret: false }).collect(),
        };
        let spots = self.p.spots(line);
        if spots.is_empty() { found } else { guard::hide(found, &spots) }
    }

    fn secret<N>(&self, text: &str) -> Vec<Part<N>> {
        let mut out = vec![part("span", "ot-sn-dots").set("aria-hidden", "true").say(guard::dots(text)), part("span", cx(&[SR, "ot-sn-hid"])).say("hidden part")];
        if self.p.has("reveal") && !self.p.has("masked") {
            out.push(part("span", "ot-sn-bare").say(text));
        }
        out
    }

    fn slot<N>(&self, blank: &SnipBlank, place: Place, first: bool, last: bool, tongue: Tongue) -> Vec<Part<N>> {
        let value = self.p.filled(&self.held(), &blank.name);
        let hidden = blank.secret;
        let quoted = match self.p.fill(&self.held(), &blank.name) {
            Fill::Text(text) => super::quote::quote(&text, tongue, place, first, last),
            _ => String::new(),
        };
        let wrapped = place == Place::Bare && (quoted.starts_with('\'') || quoted.starts_with('"'));
        let mark = || part("span", "ot-sn-q").set("aria-hidden", "true").say(&quoted[..1]);
        let shown = if value.trim().is_empty() { blank.hint.clone().unwrap_or_else(|| blank.title()) } else { value.clone() };
        let again = self.seen.borrow().contains(&blank.name);
        self.seen.borrow_mut().push(blank.name.clone());
        let live = match &self.now.live {
            Some(live) if !again && !self.p.off() => live,
            _ => {
                let text = if hidden && !value.is_empty() {
                    guard::dots(&value)
                } else if wrapped {
                    quoted[1..quoted.len() - 1].to_string()
                } else {
                    shown
                };
                let echo = part("span", "ot-sn-echo").when(value.trim().is_empty(), "data-empty", "").say(text);
                return if wrapped { vec![mark(), echo, mark()] } else { vec![echo] };
            }
        };
        let id = self.spot(&format!("in-{}", blank.name));
        let bad = live.mood.bad.as_deref() == Some(blank.name.as_str());
        let shell = part("span", "ot-sn-slot").key(format!("slot {}", blank.name)).when(bad, "data-bad", if live.shakes % 2 == 0 { "a" } else { "b" }).when(value.trim().is_empty(), "data-empty", "");
        let made = if blank.choices.is_empty() {
            let input = part("input", "ot-sn-in")
                .set("id", id)
                .set("type", "text")
                .set("size", "1")
                .set("form", "")
                .set("value", value)
                .set("aria-label", blank.title())
                .set("placeholder", blank.hint.clone().unwrap_or_else(|| blank.title()))
                .set("autocomplete", "off")
                .set("autocapitalize", "off")
                .set("spellcheck", "false")
                .when(blank.number, "inputmode", "decimal")
                .when(hidden, "data-hush", "")
                .when(bad, "aria-invalid", "true")
                .when(bad, "aria-describedby", &self.spot("bad"))
                .on("input", act(Deed::Fill(blank.name.clone())))
                .on("keydown", act(Deed::FillKey(blank.name.clone())));
            shell.add(part("span", "ot-sn-ghost").set("aria-hidden", "true").when(hidden, "data-hush", "").say(shown)).add(input)
        } else {
            let pop = format!("{id}-pop");
            let now = blank.choices.iter().position(|one| *one == value).unwrap_or(0);
            let options = blank.choices.iter().enumerate().map(|(at, one)| {
                let on = *one == value;
                button("ot-sn-opt", act(Deed::Pick(blank.name.clone(), one.clone())))
                    .set("id", format!("{id}-{at}"))
                    .set("role", "menuitemradio")
                    .set("aria-checked", on.to_string())
                    .set("popovertarget", pop.clone())
                    .set("popovertargetaction", "hide")
                    .when(at == now, "autofocus", "")
                    .on("keydown", act(Deed::PickKey(blank.name.clone(), at)))
                    .add(part("span", "").say(if one.is_empty() { "None" } else { one.as_str() }))
                    .add(sign("ot-sn-i", icons::check()))
            });
            let door = part("button", "ot-sn-door")
                .set("type", "button")
                .set("id", id.clone())
                .set("popovertarget", pop.clone())
                .set("aria-haspopup", "menu")
                .set("aria-label", format!("{}: {}", blank.title(), shown))
                .say(shown)
                .add(icon(icons::chevron_down()));
            shell.set("data-pick", "").add(door).add(part("span", cx(&["ot-sn-pop font-sans", POP_CARD, POP_MOTION, POP_SURFACE])).set("id", pop.clone()).set("popover", "auto").set("role", "menu").set("aria-label", blank.title()).all(options))
        };
        if wrapped { vec![mark(), made, mark()] } else { vec![made] }
    }

    fn cell<N>(&self, piece: &Piece, row: &Row, slots: &[&Bit], tongue: Tongue, out: &mut Vec<Kid<N>>) {
        if piece.secret {
            out.extend(self.secret(&piece.text).into_iter().map(Kid::from));
            return;
        }
        let mut text = String::new();
        let flush = |text: &mut String, out: &mut Vec<Kid<N>>| {
            if !text.is_empty() {
                let text = std::mem::take(text);
                out.push(match piece.ink {
                    Ink::Plain => Kid::Text(text),
                    ink => part("span", ink.class()).say(text).into(),
                });
            }
        };
        for c in piece.text.chars() {
            let slot = u32::from(c).checked_sub(SEAT).and_then(|at| slots.get(at as usize));
            let Some(Bit::Slot { name, place, first, last }) = slot else {
                text.push(c);
                continue;
            };
            flush(&mut text, out);
            if name == super::FLAGS && !self.p.flags().is_empty() {
                let held = self.held();
                for (at, flag) in self.p.flags().iter().filter(|flag| self.p.flagged(&held, flag)).enumerate() {
                    let text = if at == 0 { flag.text.clone() } else { format!(" {}", flag.text) };
                    out.push(part("span", "ot-sn-flag ot-ik-f").key(format!("flag {}", flag.text)).say(text).into());
                }
                continue;
            }
            match self.blanks.iter().find(|blank| blank.name == *name) {
                Some(blank) if row.sort != Sort::Note => out.extend(self.slot(blank, *place, *first, *last, tongue).into_iter().map(Kid::from)),
                _ => out.push(Kid::Text(self.p.filled(&self.held(), name))),
            }
        }
        flush(&mut text, out);
    }

    fn sign<N>(&self, prompt: &str) -> Part<N> {
        let gap = if matches!(self.p.lay(), "inline" | "button") { "ot-sn-p mr-1.5 select-none" } else { "ot-sn-p mr-3 select-none" };
        let mut made = part("span", gap).set("aria-hidden", "true");
        for (class, text) in [("ot-sn-who", &self.p.user), ("ot-sn-dir", &self.p.path), ("ot-sn-git", &self.p.branch)] {
            if let Some(text) = text {
                made = made.add(part("span", class).say(text.clone())).say(" ");
            }
        }
        made.say(prompt)
    }

    fn line<N>(&self, row: &Row, plan: &Plan) -> Part<N> {
        let slots: Vec<&Bit> = row.bits.iter().filter(|bit| matches!(bit, Bit::Slot { .. })).collect();
        let mut seat = SEAT;
        let mut text = String::new();
        for bit in &row.bits {
            match bit {
                Bit::Text(one) => text.push_str(one),
                Bit::Slot { .. } => {
                    text.extend(char::from_u32(seat));
                    seat += 1;
                }
            }
        }
        let mut kids: Vec<Kid<N>> = Vec::new();
        if !plan.prompt.is_empty() {
            match row.sort {
                Sort::Command => kids.push(self.sign(&plan.prompt).into()),
                Sort::More => kids.push(part("span", "ot-sn-void mr-3 select-none").set("aria-hidden", "true").say(plan.prompt.clone()).into()),
                _ => {}
            }
        }
        let cut = self.p.cut.map(|cut| cut.get().max(2.0) as usize).or(matches!(self.p.sort(), "hash").then_some(10));
        match cut.filter(|_| slots.is_empty()).and_then(|keep| guard::cut(&text, keep)) {
            Some((head, tail)) => {
                kids.push(part("span", "ot-sn-cut").set("aria-hidden", "true").say(head).add(part("span", "ot-sn-gap").say("…")).say(tail).into());
                kids.push(part("span", SR).say(text).into());
            }
            None => {
                for piece in self.pieces(&text, row.sort, plan.tongue) {
                    self.cell(&piece, row, &slots, plan.tongue, &mut kids);
                }
            }
        }
        if row.sort == Sort::Blank {
            kids.push(Kid::Text("\u{200b}".into()));
        }
        let mut line = part("span", "ot-sn-line block").all(kids);
        if let Sort::Note | Sort::Result = row.sort {
            line = line.set("data-sort", if row.sort == Sort::Note { "note" } else { "result" });
        }
        line
    }

    fn code<N>(&self, plan: &Plan) -> Part<N> {
        let single = self.p.has("lines") && !self.p.has("nocopy");
        let mut lines: Vec<Part<N>> = Vec::new();
        if single {
            let groups = Snippet::groups(&plan.rows);
            let mut at = 0;
            while at < plan.rows.len() {
                match groups.iter().position(|(from, _)| *from == at) {
                    Some(place) => {
                        let (from, to) = groups[place];
                        let key = format!("l{place}");
                        let group = part("span", "ot-sn-group").set("data-on", self.on(&key).to_string()).add(part("span", "ot-sn-lines").all(plan.rows[from..to].iter().map(|row| self.line(row, plan))));
                        lines.push(group.add(self.copy(&key, &format!("Copy line {}", place + 1), "ot-sn-mini")));
                        at = to;
                    }
                    None => {
                        lines.push(self.line(&plan.rows[at], plan));
                        at += 1;
                    }
                }
            }
        } else {
            lines = plan.rows.iter().map(|row| self.line(row, plan)).collect();
        }
        let caret = || part("span", "ot-sn-caret").set("aria-hidden", "true");
        if self.p.cycle.is_some() {
            lines.push(caret());
        } else if let Some(last) = lines.last_mut().filter(|_| self.p.has("cursor")) {
            last.kids.push(caret().into());
        }
        part("code", "").all(lines)
    }

    fn copy<N>(&self, key: &str, name: &str, small: &str) -> Part<N> {
        let on = self.on(key);
        let words = if key.is_empty() { self.p.copy.clone() } else { None };
        let lost = self.now.live.as_ref().is_some_and(|live| live.mood.lost.as_deref() == Some(key));
        let base = self.p.copy_class();
        let mut made = part("button", cx(&["ot-sn-copy", small, &base]))
            .set("type", "button")
            .set("data-on", on.to_string())
            .set("aria-label", if on { self.done() } else { name.into() })
            .set("title", if on { self.done() } else if lost { "Press Ctrl+C to copy".into() } else { "Copy".to_string() })
            .when(lost, "data-lost", "")
            .when(self.p.off(), "disabled", "")
            .on("click", act(Deed::Copy(key.into())));
        if let (true, Some(_)) = (key.is_empty(), &self.now.live) {
            made = made.set("id", self.spot("copy"));
        }
        made = made.add(sign("ot-sn-i ot-sn-rest", icons::copy())).add(part("span", "ot-sn-ok").set("aria-hidden", "true").add(Kid::Draw(TICK.into())));
        if self.p.has("burst") {
            made = made.add(part("span", "ot-sn-burst").set("aria-hidden", "true"));
        }
        if self.p.has("tip") {
            made = made.add(part("span", "ot-sn-tip font-sans").set("aria-hidden", "true").say(self.done()));
        }
        if let Some(words) = words {
            made = made.set("data-words", "").add(self.swap(vec![Kid::Text(words)], vec![Kid::Text(self.done())]));
        }
        if self.now.live.is_none() {
            made = made.add(part("span", SR).set("aria-live", "polite").say(if on { self.done() } else { String::new() }));
        }
        made
    }

    fn swap<N>(&self, rest: Vec<Kid<N>>, done: Vec<Kid<N>>) -> Part<N> {
        part("span", "ot-sn-swap").set("aria-hidden", "true").add(part("span", "").all(rest)).add(part("span", "").all(done))
    }

    fn tools<N>(&self) -> Vec<Part<N>> {
        let p = self.p;
        let mut out = Vec::new();
        if let Some(badge) = &p.badge {
            if p.lay() != "ticket" {
                out.push(part("span", "ot-sn-badge font-sans").say(badge.clone()));
            }
        }
        let tool = |visual: Visual, name: &str| part("a", cx(&["ot-sn-tool", crate::kit::FOCUS_RING])).set("title", name).set("aria-label", name).add(icon(visual));
        if let Some(url) = p.href.as_ref().filter(|url| sound(url)) {
            let away = url.contains("://");
            let mut link = match &p.link {
                Some(text) => part("a", cx(&["ot-sn-doc font-sans", crate::kit::FOCUS_RING])).say(text.clone()).add(icon(icons::arrow_up_right())),
                None => tool(icons::external_link().into(), "Read more"),
            };
            link = link.set("href", url.clone()).when(away, "target", "_blank").when(away, "rel", "noopener noreferrer");
            out.push(link);
        }
        if p.sort() == "link" {
            let url = self.way.code.trim();
            if sound(url) {
                out.push(tool(icons::external_link().into(), "Open link").set("href", url).set("target", "_blank").set("rel", "noopener noreferrer"));
                out.push(tool(icons::mail().into(), "Send by email").set("href", format!("mailto:?body={}", encode(url))));
                if !p.has("nocopy") {
                    out.push(button(&cx(&["ot-sn-tool", crate::kit::FOCUS_RING]), act(Deed::Share(url.into()))).set("title", "Share link").set("aria-label", "Share link").add(icon(icons::share_2())));
                }
            }
        }
        if p.has("reveal") && !p.has("masked") {
            out.push(part("label", "ot-sn-tool ot-sn-eye").set("title", "Show or hide").add(part("input", "").set("type", "checkbox").set("aria-label", "Show the hidden part")).add(icon(icons::eye())).add(icon(icons::eye_off())));
        }
        if p.onrun.is_some() {
            let name = if p.wait() { "Running" } else { "Run" };
            out.push(button(&cx(&["ot-sn-tool ot-sn-run", crate::kit::FOCUS_RING]), act(Deed::Run)).set("title", name).set("aria-label", name).when(p.off(), "disabled", "").add(if p.wait() { sign("ot-sn-i ot-sn-spin", icons::loader_circle()) } else { icon(icons::play()) }));
        }
        out
    }

    fn whole<N>(&self) -> Option<Part<N>> {
        (!self.p.has("nocopy")).then(|| self.copy("", &format!("Copy {}", self.what()), ""))
    }

    fn swatch<N>(&self) -> Option<Part<N>> {
        let paint = guard::paint(self.way.code.trim()).filter(|_| self.p.sort() == "color")?;
        Some(part("span", "ot-sn-swatch").set("aria-hidden", "true").add(Kid::Draw(format!("<svg viewBox=\"0 0 1 1\" preserveAspectRatio=\"none\" aria-hidden=\"true\"><rect width=\"1\" height=\"1\" fill=\"{paint}\"/></svg>"))))
    }

    fn lead<N>(&self) -> Option<Part<N>> {
        match &self.p.icon {
            Some(own) => Some(icon(own.clone()).set("data-lead", "")),
            None => self.swatch().or_else(|| sigil(self.p.sort()).map(|made: Part<N>| made.set("data-lead", ""))),
        }
    }

    fn tabs<N>(&self, live: &Live, ways: &[SnipWay]) -> Part<N> {
        let id = &live.kit.id;
        let tabs = ways.iter().enumerate().map(|(at, way)| {
            let on = way.name == self.way.name;
            button("ot-sn-tab", act(Deed::Way(way.name.clone())))
                .set("id", format!("{id}-tab-{at}"))
                .set("role", "tab")
                .set("aria-selected", on.to_string())
                .set("aria-controls", format!("{id}-panel"))
                .set("tabindex", if on { "0" } else { "-1" })
                .on("keydown", act(Deed::WayKey(at)))
                .all(mark(&way.name))
                .add(part("span", "").say(way.name.clone()))
        });
        part("div", "ot-sn-tabs font-sans").set("role", "tablist").set("aria-label", self.p.label.clone().unwrap_or_else(|| "Choose one".into())).all(tabs).add(part("i", "ot-sn-mark").set("aria-hidden", "true"))
    }

    fn top<N>(&self, tools: Vec<Part<N>>) -> Option<Part<N>> {
        let p = self.p;
        let ways = p.ways();
        let frame = p.lay() == "terminal";
        let tabs = self.now.live.as_ref().filter(|_| ways.len() > 1).map(|live| self.tabs(live, &ways));
        let title = p.title.clone().or_else(|| p.curl.as_ref().map(|call| call.url.split("://").last().unwrap_or("").split(['/', '?']).next().unwrap_or("").to_string())).filter(|text| !text.is_empty());
        if !frame && tabs.is_none() && title.is_none() {
            return None;
        }
        let mut top = part("div", "ot-sn-top");
        if frame {
            top = top.add(part("span", "ot-sn-lamps").set("aria-hidden", "true").all((0..3).map(|_| part("i", ""))));
        }
        if let Some(call) = &p.curl {
            let verb = call.verb();
            top = top.add(part("span", "ot-sn-verb").set("data-verb", verb.to_lowercase()).say(verb));
        }
        if let Some(title) = title {
            top = top.add(part("span", "ot-sn-title font-sans").say(title));
        }
        Some(top.all(tabs).add(part("span", "ot-sn-tools").all(tools)))
    }

    fn chips<N>(&self) -> Option<Part<N>> {
        let held = self.held();
        self.now.live.as_ref().filter(|_| !self.p.flags().is_empty())?;
        let chips = self.p.flags().iter().enumerate().map(|(at, flag): (usize, &SnipFlag)| {
            let on = self.p.flagged(&held, flag);
            let tip = self.spot(&format!("tip-{at}"));
            let chip = button("ot-sn-chip", act(Deed::Flag(flag.text.clone())))
                .set("role", "switch")
                .set("aria-checked", on.to_string())
                .when(self.p.off(), "disabled", "")
                .add(part("span", "ot-sn-knob").set("aria-hidden", "true"))
                .say(flag.text.clone());
            let wrap = part("span", "ot-sn-hang");
            if flag.tip.is_empty() {
                wrap.add(chip)
            } else {
                wrap.add(chip.set("aria-describedby", tip.clone())).add(part("span", "ot-sn-say font-sans").set("role", "tooltip").set("id", tip).say(flag.tip.clone()))
            }
        });
        Some(part("div", "ot-sn-chips").set("role", "group").set("aria-label", "Options").all(chips))
    }

    fn output<N>(&self) -> Option<Part<N>> {
        let text = self.p.output.as_ref()?;
        let live = self.now.live.as_ref()?;
        let open = self.p.has("open") || live.mood.shown;
        let wait = self.p.wait() && self.p.onrun.is_some();
        let mut inside = part("div", "ot-sn-fold");
        if open && !wait {
            let lines = text.lines().map(|line| part("span", "ot-sn-out-line block").say(if line.is_empty() { "\u{200b}" } else { line }));
            inside = inside.add(part("pre", "ot-sn-said").all(lines));
            if let Some(exit) = self.p.exit {
                let good = exit.get() == 0.0;
                inside = inside.add(part("span", "ot-sn-exit font-sans").set("data-good", good.to_string()).add(icon(if good { icons::check() } else { icons::x() })).say(if good { "Finished".to_string() } else { format!("Stopped with code {}", exit.get()) }));
            }
        } else if open {
            inside = inside.add(part("p", "ot-sn-busy font-sans").add(sign("ot-sn-i ot-sn-spin", icons::loader_circle())).say("Running…"));
        }
        Some(part("div", "ot-sn-out").set("data-open", open.to_string()).add(inside))
    }

    fn flow(&self, plan: &Plan) -> String {
        let class = self.p.pre_class();
        if stretch(plan) > SNUG && !self.p.has("wrap") { format!("ot-sn-edge {class}") } else { class }
    }

    fn steps<N>(&self, steps: &[SnipStep]) -> Part<N> {
        let ticks: &[String] = self.now.live.as_ref().map_or(&[], |live| &live.mood.ticks);
        let next = (0..steps.len()).find(|at| !ticks.contains(&format!("s{at}")));
        let rows = steps.iter().enumerate().map(|(at, step)| {
            let key = format!("s{at}");
            let ticked = ticks.contains(&key);
            let plan = self.p.plan(&SnipWay { name: self.way.name.clone(), code: step.code.clone(), prompt: None });
            let dot = part("span", "ot-sn-dot").set("aria-hidden", "true").add(part("span", "").say((at + 1).to_string())).add(part("span", "ot-sn-ok").add(Kid::Draw(TICK.into())));
            let name = if step.title.is_empty() { format!("Copy step {}", at + 1) } else { format!("Copy step {}: {}", at + 1, step.title) };
            let mut body = part("div", "ot-sn-step-body");
            if !step.title.is_empty() {
                body = body.add(part("p", "ot-sn-step-title font-sans").say(step.title.clone()).all(ticked.then(|| part("span", SR).say(" (copied)"))));
            }
            if let Some(note) = &step.note {
                body = body.add(part("p", "ot-sn-step-note font-sans").say(note.clone()));
            }
            let row = part("div", "ot-sn-step-code").set("data-on", self.on(&key).to_string()).add(part("pre", self.flow(&plan)).add(self.code(&plan))).all((!self.p.has("nocopy")).then(|| self.copy(&key, &name, "")));
            part("li", "ot-sn-step").set("data-done", ticked.to_string()).when(next == Some(at), "aria-current", "step").add(dot).add(body.add(row))
        });
        part("ol", "ot-sn-steps").all(rows)
    }

    fn body<N>(&self, kids: Vec<N>, tools: Vec<Part<N>>) -> Vec<Part<N>> {
        let p = self.p;
        let wait = p.wait() && p.onrun.is_none();
        let cycle = p.cycle.as_ref().filter(|cycle| !cycle.is_empty()).zip(self.now.live.as_ref());
        let (plan, at) = match cycle {
            Some((cycle, live)) => {
                let at = live.mood.at % cycle.len();
                (p.plan(&SnipWay { name: String::new(), code: cycle.0[at].clone(), prompt: None }), Some(at))
            }
            None => (p.plan(&self.way), None),
        };
        let mut class = self.flow(&plan);
        if let Some((cycle, _)) = cycle.filter(|_| p.lay() == "hero") {
            let most = cycle.0.iter().map(|code| stretch(&p.plan(&SnipWay { name: String::new(), code: code.clone(), prompt: None }))).max().unwrap_or(1);
            class = format!("ot-sn-m{} {class}", most.min(css::LONG));
        }
        let mut pre = part("pre", class);
        if p.has("select") {
            pre = pre.on("pointerup", act(Deed::Lift));
        }
        if wait {
            pre = pre.add(part("span", "ot-sn-wait").set("aria-hidden", "true")).add(part("span", SR).say("Loading"));
        } else {
            let code = self.code(&plan);
            let code = match (at, &self.now.live) {
                (Some(at), Some(live)) => {
                    code.key(format!("cycle {at}")).set("data-type", if live.mood.still { "still" } else { "go" }).set("class", format!("ot-sn-typed ot-sn-n{}", stretch(&plan).min(css::LONG)))
                }
                _ if self.now.live.is_some() => code.key(format!("way {}", self.way.name)).set("class", "ot-sn-now"),
                _ => code,
            };
            pre = pre.add(code);
        }
        if let (Some(live), true) = (&self.now.live, p.ways().len() > 1) {
            let at = p.ways().iter().position(|way| way.name == self.way.name).unwrap_or(0);
            pre = pre.set("id", format!("{}-panel", live.kit.id)).set("role", "tabpanel").set("aria-labelledby", format!("{}-tab-{at}", live.kit.id)).set("data-way", live.mood.way);
        }
        let mut out = Vec::new();
        if p.has("anywhere") && !p.off() && !p.has("nocopy") {
            out.push(part("span", "ot-sn-all").set("aria-hidden", "true").on("click", act(Deed::Copy(String::new()))));
        }
        out.extend(self.lead());
        out.push(pre);
        if let (Some((cycle, live)), Some(at)) = (cycle, at) {
            if cycle.len() > 1 {
                if !live.mood.still && !wait {
                    let beat = part("i", format!("ot-sn-beat ot-sn-n{} ot-sn-e{}", stretch(&plan).min(css::LONG), live.kit.pace())).key(format!("beat {at} {}", live.mood.beat)).set("aria-hidden", "true");
                    out.push(beat.on("animationend", act(Deed::Next)));
                }
                let dots = (0..cycle.len()).map(|one| button("ot-sn-pip", act(Deed::Show(one))).set("aria-label", format!("Command {}", one + 1)).when(one == at, "aria-current", "true"));
                out.push(part("span", "ot-sn-pips").set("role", "group").set("aria-label", "Commands").all(dots));
            }
        }
        if !kids.is_empty() {
            let mut held = part("span", "ot-sn-kids");
            held.kids = kids.into_iter().map(Kid::Own).collect();
            out.push(held);
        }
        out.extend(tools);
        out.extend(self.whole());
        out
    }

    fn base<N>(&self, class: String, tag: &'static str) -> Part<N> {
        let p = self.p;
        let state = if p.error.is_some() { Some("error") } else if p.wait() { Some("loading") } else if p.has("disabled") { Some("disabled") } else if p.has("done") || p.good.is_some() { Some("done") } else { None };
        part(tag, class)
            .put("data-hue", p.look.color.filter(|color| *color != Color::Default).map(|color| hue(color).to_string()))
            .put("data-lay", Some(p.lay()).filter(|lay| !lay.is_empty()).map(String::from))
            .put("data-skin", p.skin().map(String::from))
            .put("data-state", state.map(String::from))
            .put("data-size", Some(p.look.size).filter(|size| *size != Size::Md).map(|size| size.name().to_string()))
            .when(p.dark(), "data-dark", "")
            .when(p.has("anywhere") && !p.off(), "data-far", "")
            .when(!p.has("nocopy"), "data-on", if self.on("") { "true" } else { "false" })
    }

    fn boxed<N>(&self, kids: Vec<N>) -> Part<N> {
        let p = self.p;
        let root = self.base(p.root_class(), "div").when(p.wide(), "data-wide", "");
        let tools = self.tools();
        if !p.wide() {
            if p.lay() == "ticket" {
                return root.all(p.badge.clone().map(|badge| part("span", "ot-sn-worth font-sans").say(badge))).add(part("span", "ot-sn-tear").set("aria-hidden", "true")).all(self.body(kids, tools));
            }
            return root.all(self.body(kids, tools));
        }
        let steps = p.steps.as_ref().map(|steps| &steps.0);
        let headed = p.lay() == "terminal" || p.title.is_some() || p.curl.is_some() || p.ways().len() > 1;
        let (up, down) = if headed { (tools, Vec::new()) } else { (Vec::new(), tools) };
        let mut root = root.all(self.top(up));
        root = match steps {
            Some(steps) => root.add(self.steps(steps)).all(kids_part(kids)),
            None => root.add(part("div", "ot-sn-body").all(self.body(kids, down))),
        };
        root.all(self.chips()).all(self.output())
    }

    fn pressed<N>(&self, inline: bool) -> Part<N> {
        let p = self.p;
        let plan = p.plan(&self.way);
        let code = self.code::<N>(&plan);
        if p.has("nocopy") {
            return self.base(p.root_class(), if inline { "span" } else { "div" }).all(self.lead()).add(code);
        }
        let on = self.on("");
        let name = p.text(&plan, &plan.rows, &self.held()).unwrap_or_default();
        let name = if self.p.spots(&name).is_empty() { name } else { "hidden text".into() };
        let base = self.base(cx(&[&p.root_class(), crate::kit::FOCUS_RING, p.look.tone_or(Color::Primary).focus]), "button")
            .set("type", "button")
            .set("aria-label", if on { self.done() } else { format!("Copy {name}") })
            .set("title", if on { self.done() } else { "Copy".into() })
            .when(p.off(), "disabled", "")
            .on("click", act(Deed::Copy(String::new())));
        let words = if p.has("swap") || !inline { self.swap(vec![code.into()], vec![Kid::Text(self.done())]) } else { code };
        let icons = part("span", "ot-sn-turn").set("aria-hidden", "true").add(sign("ot-sn-i ot-sn-rest", icons::copy())).add(part("span", "ot-sn-ok").add(Kid::Draw(TICK.into())));
        base.all(self.lead())
            .add(words)
            .add(icons)
            .all(p.has("burst").then(|| part("span", "ot-sn-burst").set("aria-hidden", "true")))
            .all(p.has("tip").then(|| part("span", "ot-sn-tip font-sans").set("aria-hidden", "true").say(self.done())))
            .add(part("span", SR).set("aria-live", "polite").say(if on { self.done() } else { String::new() }))
    }

    fn around<N>(&self, inner: Part<N>) -> Part<N> {
        let p = self.p;
        let bad = self.now.live.as_ref().and_then(|live| live.mood.bad.as_ref()).and_then(|name| self.blanks.iter().find(|blank| blank.name == *name)).map(|blank| format!("Fill in the {} first", blank.title()));
        let lost = self.now.live.as_ref().filter(|live| live.mood.lost.is_some()).map(|_| "The browser did not allow copying. Select the text and press Ctrl+C.".to_string());
        let progress = p.steps.as_ref().zip(self.now.live.as_ref()).filter(|(steps, live)| steps.0.len() > 1 && !live.mood.ticks.is_empty());
        let said = self.now.live.as_ref().map(|live| part("span", SR).set("role", "status").say(live.said));
        let problem = p.error.clone().or_else(|| bad.clone()).or(lost);
        let asks = [&p.label, &p.hint, &p.caption, &p.good].into_iter().any(Option::is_some) || p.count.is_some() || p.error.is_some() || self.now.live.is_some();
        if !asks {
            return inner;
        }
        let quiet = |class: &str| part("p", cx(&[class, "m-0 font-sans text-xs", MUTED]));
        let mut wrap = part(if p.lay() == "inline" { "span" } else { "div" }, "ot-sn-wrap");
        if p.label.is_some() || p.hint.is_some() {
            let label = p.label.clone().map(|label| part("p", crate::tw("ot-sn-label m-0 font-sans text-sm font-medium text-stone-800 dark:text-stone-100", p.label_class.as_deref())).say(label));
            wrap = wrap.add(part("div", "ot-sn-head").all(label).all(p.hint.clone().map(|hint| quiet("ot-sn-hint").say(hint))));
        }
        wrap = wrap.add(inner);
        if let Some(problem) = problem {
            let retry = p.onretry.is_some() && p.error.is_some();
            wrap = wrap.add(part("p", "ot-sn-bad m-0 font-sans text-xs font-medium text-red-700 dark:text-red-300").put("id", Some(self.spot("bad")).filter(|id| !id.is_empty())).set("role", "alert").add(icon(icons::alert())).say(problem).all(retry.then(|| button(&cx(&["ot-sn-again", crate::kit::FOCUS_RING]), act(Deed::Again)).say("Try again"))));
        } else if let Some(good) = &p.good {
            wrap = wrap.add(part("p", "ot-sn-good m-0 font-sans text-xs font-medium text-emerald-700 dark:text-emerald-300").add(icon(icons::circle_check())).say(good.clone()));
        }
        let count = p.count.map(|count| quiet("ot-sn-count").key("count").add(icon(icons::copy())).add(part("span", "ot-sn-num").key(many(count.get())).say(many(count.get()))).say(if count.get() == 1.0 { " copy" } else { " copies" }));
        let progress = progress.map(|(steps, live)| {
            let (have, all) = (live.mood.ticks.len().min(steps.0.len()), steps.0.len());
            let words = if have == all { "All steps copied".to_string() } else { format!("{have} of {all} copied") };
            quiet("ot-sn-count").say(words).add(button(&cx(&["ot-sn-again", crate::kit::FOCUS_RING]), act(Deed::Reset)).say("Start over"))
        });
        let caption = p.caption.clone().map(|text| quiet("ot-sn-caption").say(text));
        if caption.is_some() || count.is_some() || progress.is_some() {
            wrap = wrap.add(part("div", "ot-sn-foot").all(caption).all(progress).all(count));
        }
        wrap.all(said)
    }
}

fn stretch(plan: &Plan) -> usize {
    plan.rows.iter().map(|row| row.bits.iter().map(|bit| if let Bit::Text(text) = bit { text.chars().count() } else { 0 }).sum::<usize>()).max().unwrap_or(1) + plan.prompt.chars().count() + 2
}

fn kids_part<N>(kids: Vec<N>) -> Option<Part<N>> {
    (!kids.is_empty()).then(|| {
        let mut held = part("div", "ot-sn-kids");
        held.kids = kids.into_iter().map(Kid::Own).collect();
        held
    })
}

pub(super) fn draw<N>(p: &Snippet<()>, now: &Now, kids: Vec<N>) -> Part<N> {
    let value = now.live.as_ref().map_or("", |live| live.value);
    let draw = Draw { p, now, way: p.way(value), blanks: p.blanks(), seen: RefCell::new(Vec::new()) };
    let inner = match p.lay() {
        "inline" => draw.pressed(true),
        "button" => draw.pressed(false),
        _ => draw.boxed(kids),
    };
    draw.around(inner)
}

fn collect<N>(part: &Part<N>, found: &mut Vec<String>) {
    for (name, value) in &part.attrs {
        match *name {
            "class" => found.extend(value.split_whitespace().filter(|word| word.starts_with("ot-")).map(String::from)),
            "data-hue" | "data-lay" | "data-skin" | "data-state" => found.push(format!("{name}={value}")),
            "data-far" | "data-wide" => found.push((*name).into()),
            _ => {}
        }
    }
    for kid in &part.kids {
        if let Kid::Part(part) = kid {
            collect(part, found);
        }
    }
}

pub(super) fn dress<N>(mut root: Part<N>, p: &Snippet<()>) -> Part<N> {
    let mut found = Vec::new();
    collect(&root, &mut found);
    found.sort_unstable();
    found.dedup();
    let wrapped = root.attrs.iter().any(|(name, value)| *name == "class" && value == "ot-sn-wrap");
    if wrapped {
        for kid in &mut root.kids {
            if let Kid::Part(inner) = kid {
                if inner.attrs.iter().any(|(name, value)| *name == "class" && value.starts_with("ot-sn ")) {
                    sharpen(inner, p.box_class.as_deref());
                }
            }
        }
    }
    let own = if wrapped { p.look.class.clone() } else { Some(cx(&[p.box_class.as_deref().unwrap_or(""), p.look.class.as_deref().unwrap_or("")])).filter(|class| !class.is_empty()) };
    sharpen(&mut root, own.as_deref());
    root = root.put("id", p.look.id.clone());
    root.main = true;
    root.add(part("style", "").say(css::sheet(&found)))
}

fn sharpen<N>(part: &mut Part<N>, class: Option<&str>) {
    if let Some((_, value)) = part.attrs.iter_mut().find(|(name, _)| *name == "class") {
        *value = crate::tw(value, class);
    }
}
