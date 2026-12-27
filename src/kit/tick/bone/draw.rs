use super::shape::{self, Bit, Rows, What};
use super::words::{say, Word};
use super::{kinds, BoneSpan, BoneTime, Skeleton, LOOKS, MOVES, SKINS};
use crate::kit::tick::bone_css::{sheet, Need, DAY, MIXES, NIGHT, REVEALS};
use crate::kit::color::math::parse;
use crate::kit::pace::paint::{short, Dye};
use crate::kit::tick::{part, Act, Kid, Part};
use crate::kit::cx;
use crate::look::{hash, short_hash};
use crate::{icons, Color, Size, Variant, Visual};

const MOST: usize = 600;
const NUMBERED: [&str; 4] = ["wave", "type", "draw", "stagger"];
const STEPS: usize = 48;
const WIDTHS: [u32; 10] = [100, 94, 98, 88, 96, 91, 100, 86, 97, 92];
const ENDS: [u32; 7] = [58, 44, 67, 38, 72, 52, 63];
const HEADS: [u32; 6] = [64, 72, 58, 70, 76, 62];
const COLUMNS: [u32; 14] = [38, 62, 48, 76, 56, 94, 70, 44, 66, 84, 58, 74, 50, 88];
const CODE: [(u32, &[u32]); 8] = [(0, &[12, 20, 9]), (6, &[9, 26]), (6, &[16, 11, 22]), (12, &[24, 14]), (12, &[8, 18, 27]), (6, &[13]), (0, &[5]), (0, &[14, 30])];
const REPEATED: [&str; 14] = ["list", "mail", "feed", "comments", "settings", "search", "files", "timeline", "faq", "job", "gallery", "stats", "team", "story"];

pub fn natural(seed: u32, at: usize, of: usize, title: bool) -> u32 {
    let turn = seed.rotate_left(at as u32 % 31).wrapping_mul(0x9E37_79B1).wrapping_add(at as u32 * 7) >> 8;
    let last = of > 1 && at + 1 == of;
    if title && !last {
        HEADS[(turn % HEADS.len() as u32) as usize] + if at + 1 < of { 24 } else { 0 }
    } else if last {
        ENDS[(turn % ENDS.len() as u32) as usize]
    } else {
        WIDTHS[(turn % WIDTHS.len() as u32) as usize]
    }
}

struct Painter<'a> {
    need: Need,
    seed: u32,
    drawn: usize,
    turn: usize,
    lines: usize,
    numbered: bool,
    plain: bool,
    bone: Option<&'a str>,
    line: Option<&'a str>,
    media: Option<&'a str>,
    round: Option<&'a str>,
    frame: Option<&'a str>,
    ratio: Option<(u32, u32)>,
}

fn name(size: Size) -> Option<&'static str> {
    (size != Size::Md).then(|| size.name())
}

impl Painter<'_> {
    fn full(&self) -> bool {
        self.drawn >= MOST
    }

    fn own<N>(&mut self, class: &str, more: Option<&str>) -> Part<N> {
        let class = crate::tw(&cx(&["ot-sk-b", class]), more);
        let class = crate::tw(&class, self.bone);
        let mut bone = part("i", class);
        if self.numbered {
            let at = self.drawn.min(STEPS);
            self.need.count = self.need.count.max(at + 1);
            bone = bone.when(at > 0, "data-sk-i", &at.to_string());
        }
        self.drawn += 1;
        bone
    }

    fn wide<N>(&mut self, bone: Part<N>, share: u32) -> Part<N> {
        if share >= 100 {
            return bone;
        }
        self.need.wides.insert(share);
        bone.set("data-sk-w", share.to_string())
    }

    fn marks(bit: &Bit) -> String {
        let mut out = Vec::new();
        for (mark, class) in [("end", "ot-sk-end"), ("grow", "ot-sk-grow"), ("top", "ot-sk-top"), ("center", "ot-sk-mid"), ("soft", "ot-sk-soft"), ("deep", "ot-sk-deep"), ("round", "ot-sk-round"), ("tight", "ot-sk-near")] {
            if bit.is(mark) {
                out.push(class);
            }
        }
        if bit.is("deep") || bit.is("round") {
            out.push("ot-sk-soft-set");
        }
        out.join(" ")
    }

    fn words<N>(&mut self, bit: &Bit, name: &str, share: Option<u32>) -> Part<N> {
        let base = match name {
            "title" => "ot-sk-h",
            "number" => "ot-sk-h ot-sk-big",
            "small" => "ot-sk-l ot-sk-s",
            _ => "ot-sk-l",
        };
        let big = name == "title" && matches!(bit.size, Some(Size::Lg | Size::Xl));
        let class = cx(&[base, if big { "ot-sk-big" } else { "" }, &Self::marks(bit)]);
        let line = self.line;
        let bone = self.own(&class, line);
        match share {
            Some(share) if self.turn > 0 && share < 100 => {
                let less = natural(self.seed ^ self.turn as u32, self.drawn, 0, false) % 17 + (self.turn as u32 * 7) % 15;
                self.wide(bone, (share * (100 - less) / 100).max(3))
            }
            Some(share) => self.wide(bone, share),
            None => bone,
        }
    }

    fn sized<N>(&mut self, class: &str, bit: &Bit, more: Option<&str>) -> Part<N> {
        let class = cx(&[class, &Self::marks(bit)]);
        let bone = self.own(&class, more);
        let bone = bone.put("data-sk-z", bit.size.and_then(name).map(Into::into));
        match bit.share {
            Some(share) if !matches!(bit.what, What::Bone("check" | "radio")) => self.wide(bone, share),
            _ => bone,
        }
    }

    fn picture<N>(&mut self, class: &str, bit: &Bit, usual: (u32, u32)) -> Part<N> {
        let ratio = bit.ratio.or(self.ratio).unwrap_or(usual);
        let class = cx(&["ot-sk-m", class]);
        let media = self.media;
        let bone = self.sized(&class, bit, media);
        if ratio == (16, 9) || bit.ratio.is_none() && class.contains("ot-sk-tall") {
            return bone;
        }
        let value = format!("{}-{}", ratio.0, ratio.1);
        let rule = format!("[data-sk-r=\"{value}\"][data-sk-r]{{aspect-ratio:{}/{};height:auto}}", ratio.0, ratio.1);
        if !self.need.own.contains(&rule) {
            self.need.own.push_str(&rule);
        }
        bone.set("data-sk-r", value)
    }

    fn bone_of<N>(&mut self, bit: &Bit, name: &'static str, at: usize, of: usize) -> Part<N> {
        let round = self.round;
        match name {
            "line" | "small" | "title" | "number" => {
                let share = bit.share.unwrap_or_else(|| natural(self.seed, at + self.drawn, of + self.drawn, name != "line"));
                self.words(bit, name, Some(share))
            }
            "avatar" => self.sized("ot-sk-o", bit, round),
            "dot" => self.sized("ot-sk-o ot-sk-dot", bit, round),
            "play" => self.sized("ot-sk-o ot-sk-play", bit, round),
            "icon" => self.sized("ot-sk-q ot-sk-icon", bit, None),
            "tile" => self.sized("ot-sk-q", bit, None),
            "logo" => self.sized("ot-sk-q ot-sk-logo", bit, None),
            "key" => self.sized("ot-sk-q ot-sk-key", bit, None),
            "qr" => self.sized("ot-sk-q ot-sk-qr", bit, None),
            "pin" => self.sized("ot-sk-pin", bit, None),
            "image" => self.picture("", bit, (16, 9)),
            "video" => self.picture("ot-sk-film", bit, (16, 9)),
            "block" => self.picture("ot-sk-bare", bit, (16, 9)),
            "map" => {
                let land = self.picture("", bit, (16, 9));
                part("div", "ot-sk-map").add(land).add(self.own::<N>("ot-sk-pin", None))
            }
            "btn" => self.sized(if bit.is("wide") { "ot-sk-btn ot-sk-wide" } else { "ot-sk-btn" }, bit, None),
            "tab" => self.sized("ot-sk-tab", bit, None),
            "badge" => self.sized("ot-sk-badge", bit, None),
            "input" => self.sized("ot-sk-box", bit, None),
            "notes" => self.sized("ot-sk-box ot-sk-notes", bit, None),
            "field" => {
                let share = 20 + natural(self.seed, self.drawn, 0, false) % 21;
                let head = self.words(&Bit::new(What::Bone("small")), "small", Some(share));
                part("div", cx(&["ot-sk-field", &Self::marks(bit)])).add(head).add(self.own::<N>("ot-sk-box", None))
            }
            "check" | "radio" => {
                let boxed = self.sized(if name == "radio" { "ot-sk-check ot-sk-dotted" } else { "ot-sk-check" }, bit, None);
                match bit.share {
                    Some(share) => part("div", "ot-sk-row").add(boxed).add(self.words::<N>(&Bit::new(What::Bone("line")), "line", Some(share))),
                    None => boxed,
                }
            }
            "switch" => self.sized("ot-sk-switch", bit, None),
            "slider" => self.sized("ot-sk-bar ot-sk-knob", bit, None),
            "bar" => self.sized("ot-sk-bar", bit, None),
            "stars" => self.sized("ot-sk-stars", bit, None),
            "hr" => part("i", "ot-sk-hr"),
            "gap" => part("i", "ot-sk-gap"),
            "fill" => part("i", "ot-sk-fill"),
            "bars" => {
                let count = if bit.plus > 0 { bit.plus } else { 12 };
                let first = (self.seed % 3) as usize;
                let kids: Vec<Part<N>> = (0..count)
                    .map(|at| {
                        let high = COLUMNS[(at + first) % COLUMNS.len()];
                        self.need.highs.insert(high);
                        self.own("", None).set("data-sk-h", high.to_string())
                    })
                    .collect();
                part("div", "ot-sk-bars").all(kids)
            }
            "wave" => self.sized("ot-sk-wave", bit, None),
            "spark" => self.sized("ot-sk-wave ot-sk-trace", bit, None),
            "donut" => self.sized("ot-sk-pie", bit, None),
            "voice" => self.sized("ot-sk-voice", bit, None),
            "code" => self.code(),
            "table" => self.table(if bit.plus > 0 { bit.plus } else { 4 }, bit.ratio.map_or(4, |(cols, _)| cols.clamp(1, 12) as usize)),
            "bubble" | "mine" => {
                let tall = ["", "ot-sk-two", "ot-sk-three"][bit.plus.min(2)];
                self.sized(&cx(&["ot-sk-bub", if name == "mine" { "ot-sk-mine" } else { "" }, tall]), &Bit { plus: 0, ..bit.clone() }, None)
            }
            "day" => self.sized("ot-sk-day", bit, None),
            "stack" => {
                let faces: Vec<Part<N>> = (0..if bit.plus > 0 { bit.plus } else { 4 }).map(|_| self.own("ot-sk-o", round)).collect();
                part("div", cx(&["ot-sk-stack", &Self::marks(bit)])).all(faces)
            }
            _ => self.words(bit, "line", None),
        }
    }

    fn code<N>(&mut self) -> Part<N> {
        let count = if self.lines > 0 { self.lines } else { CODE.len() };
        let mut all = part("div", "ot-sk-code");
        for (inset, words) in CODE.iter().cycle().take(count) {
            if self.full() {
                break;
            }
            let mut row = part("div", "ot-sk-row");
            if *inset > 0 {
                self.need.wides.insert(*inset);
                row = row.add(part("i", "ot-sk-gap").set("data-sk-w", inset.to_string()));
            }
            for share in *words {
                let bone = self.own("", None);
                row = row.add(self.wide::<N>(bone, *share));
            }
            all = all.add(row);
        }
        all
    }

    fn cells<N>(&mut self, bit: &Bit, cols: usize) -> Part<N> {
        self.need.grids.insert(cols);
        let kids: Vec<Part<N>> = match &bit.what {
            What::Group(rows, false) if bit.times == 1 => rows.iter().flatten().flat_map(|cell| self.each(cell, false)).collect(),
            _ => self.each(bit, false),
        };
        let class = cx(&["ot-sk-grid", if cols == 7 { "ot-sk-fix" } else { "" }, if bit.is("tight") { "ot-sk-tight" } else { "" }]);
        part("div", class).set("data-sk-k", cols.to_string()).all(kids)
    }

    fn each<N>(&mut self, bit: &Bit, row: bool) -> Vec<Part<N>> {
        let mut out = Vec::new();
        for at in 0..bit.times {
            if self.full() {
                break;
            }
            match &bit.what {
                What::Bone(name) if bit.plus > 0 && !matches!(*name, "bars" | "stack" | "bubble" | "mine" | "table") => {
                    let first = self.bone_of(&Bit { plus: 0, marks: Vec::new(), ..bit.clone() }, name, at, bit.times);
                    let small = matches!(bit.size, Some(Size::Xs | Size::Sm));
                    let lines: Vec<Part<N>> = (0..bit.plus)
                        .map(|line| {
                            let spread = natural(self.seed, self.drawn + line, 0, false) % 14;
                            let (kind, share) = if line == 0 { (if small { "small" } else { "line" }, 34 + spread) } else { ("small", 52 + spread * 2) };
                            self.words(&Bit::new(What::Bone("line")), kind, Some(share))
                        })
                        .collect();
                    let kind = part("div", cx(&["ot-sk-row", &Self::marks(bit)])).add(first).add(part("div", "ot-sk-p").all(lines));
                    out.push(kind);
                }
                What::Bone(name) => out.push(self.bone_of(bit, name, at, bit.times)),
                What::Group(rows, framed) => {
                    if bit.times > 1 {
                        self.turn = at;
                    }
                    if let (false, [row]) = (*framed, rows.as_slice()) {
                        if let [Bit { what: What::Group(..), times: 1, cols: None, .. }] = row.as_slice() {
                            let marks = [&bit.marks[..], &row[0].marks[..]].concat();
                            out.extend(self.each(&Bit { marks, ..row[0].clone() }, true));
                            continue;
                        }
                    }
                    let marks = Self::marks(bit);
                    let single = rows.len() == 1 && !framed;
                    if single && !(rows[0].len() == 1 && (row || rows[0][0].cols.is_some())) {
                        out.push(self.row(&rows[0], &marks));
                        continue;
                    }
                    let kids = self.rows(rows);
                    let texts = !framed && kids.len() == 1 && kids[0].attrs.iter().any(|(_, value)| value == "ot-sk-p");
                    if texts {
                        let mut kid = kids;
                        let mut only = kid.remove(0);
                        only.attrs[0].1 = cx(&["ot-sk-p", &marks]);
                        out.push(only);
                        continue;
                    }
                    let class = cx(&["ot-sk-col", if *framed && !self.plain { "ot-sk-card" } else { "" }, &marks]);
                    let class = if *framed { crate::tw(&class, self.frame) } else { class };
                    out.push(part("div", class).all(kids));
                }
            }
        }
        out
    }

    fn row<N>(&mut self, row: &[Bit], marks: &str) -> Part<N> {
        let kids: Vec<Part<N>> = row.iter().flat_map(|bit| self.each(bit, true)).collect();
        part("div", cx(&["ot-sk-row", marks])).all(kids)
    }

    fn rows<N>(&mut self, rows: &Rows) -> Vec<Part<N>> {
        let mut out: Vec<Part<N>> = Vec::new();
        let mut text: Vec<Part<N>> = Vec::new();
        for row in rows {
            if self.full() {
                break;
            }
            if let [bit] = row.as_slice() {
                let wordy = matches!(bit.what, What::Bone("line" | "title" | "small" | "number")) && bit.plus == 0 && bit.cols.is_none();
                if wordy {
                    text.extend(self.each(bit, false));
                    continue;
                }
                if !text.is_empty() {
                    out.push(part("div", "ot-sk-p").all(std::mem::take(&mut text)));
                }
                match (bit.cols, &bit.what) {
                    (_, What::Bone("table")) => out.extend(self.each(bit, false)),
                    (Some(cols), _) => out.push(self.cells(bit, cols)),
                    (None, What::Bone("hr" | "field" | "input" | "notes" | "bar" | "slider" | "check" | "radio" | "code")) => out.extend(self.each(bit, false)),
                    (None, What::Bone(_)) if bit.times > 1 || bit.is("end") || bit.is("center") => {
                        let kids: Vec<Part<N>> = self.each(&Bit { marks: bit.marks.iter().copied().filter(|mark| *mark != "center").collect(), ..bit.clone() }, true);
                        out.push(part("div", cx(&["ot-sk-row", if bit.is("center") { "ot-sk-mid" } else { "" }])).all(kids));
                    }
                    _ => out.extend(self.each(bit, false)),
                }
                continue;
            }
            if !text.is_empty() {
                out.push(part("div", "ot-sk-p").all(std::mem::take(&mut text)));
            }
            out.push(self.row(row, ""));
        }
        if !text.is_empty() {
            out.push(part("div", "ot-sk-p").all(text));
        }
        out
    }

    fn table<N>(&mut self, rows: usize, cols: usize) -> Part<N> {
        self.need.grids.insert(cols);
        let mut all = Vec::new();
        for line in 0..=rows {
            if self.full() {
                break;
            }
            let cells: Vec<Part<N>> = (0..cols)
                .map(|cell| {
                    let share = 34 + (natural(self.seed, line * 5 + cell, 0, false) * 7 + (line * 13 + cell * 29) as u32) % 45;
                    let bit = Bit::new(What::Bone("line"));
                    match (line, cell) {
                        (0, _) => self.words(&bit, "small", Some(share.min(52))),
                        (_, 0) => {
                            let face = self.sized("ot-sk-o", &Bit { size: Some(Size::Sm), ..Bit::new(What::Bone("avatar")) }, None);
                            part("div", "ot-sk-row").add(face).add(self.words::<N>(&bit, "line", Some(share)))
                        }
                        (_, last) if last + 1 == cols && cols > 2 => self.own("ot-sk-badge", None),
                        _ => self.words(&bit, "line", Some(share)),
                    }
                })
                .collect();
            all.push(part("div", "ot-sk-tr").all(cells));
        }
        part("div", crate::tw("ot-sk-table", self.frame)).set("data-sk-k", cols.to_string()).all(all)
    }
}

fn pair(text: &str) -> Option<(u32, u32)> {
    let (a, b) = text.split_once([':', '/', 'x']).unwrap_or((text, "1"));
    let read = |one: &str| one.trim().parse::<u32>().ok().filter(|one| (1..=1000).contains(one));
    Some((read(a)?, read(b)?))
}

fn paint(text: &str) -> Option<Dye> {
    let plain = Color::from(text.trim());
    if plain != Color::Default {
        return Some(Dye::of(plain));
    }
    parse(text.trim()).map(|color| Dye { light: color.solid(), dark: color.solid() })
}

fn mixed(dye: Dye) -> String {
    format!("color-mix(in srgb,{} var(--sk-n),{})", dye.dark.hex(), dye.light.hex())
}

impl<N> Skeleton<N> {
    fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    fn chosen<'a>(&self, list: &[&'a str], own: Option<&str>) -> Option<&'a str> {
        let own = own.map(str::trim);
        list.iter().find(|name| Some(**name) == own).or_else(|| list.iter().find(|name| self.has(name))).copied()
    }

    pub fn moves(&self) -> Option<&'static str> {
        match self.chosen(&MOVES, self.motion.as_deref()) {
            Some("light") => None,
            Some("still") => Some("none"),
            other => other,
        }
    }

    pub fn skin(&self) -> Option<&'static str> {
        self.chosen(&SKINS, self.motion.as_deref()).or_else(|| (self.shape.is_none() && self.kind_name() == Some("terminal")).then_some("terminal"))
    }

    fn look_name(&self) -> Option<&'static str> {
        self.chosen(&LOOKS, None).or_else(|| match self.look.variant? {
            Variant::Solid | Variant::Link | Variant::Glow => None,
            other => Some(other.name()),
        })
    }

    pub fn kind_name(&self) -> Option<&'static str> {
        if let Some(kind) = self.kind.as_deref().and_then(kinds::find) {
            return Some(kind.name);
        }
        const LATE: [&str; 2] = ["text", "terminal"];
        let first = ["card", "row"].into_iter().find(|name| self.has(name));
        let other = || kinds::KINDS.iter().map(|kind| kind.name).find(|name| self.has(name) && !LATE.contains(name));
        first.or_else(other).or_else(|| LATE.into_iter().rev().find(|name| self.has(name))).or_else(|| self.lines.is_some().then_some("text"))
    }

    fn count(number: Option<crate::Num>, most: usize) -> Option<usize> {
        number.map(|number| number.get()).filter(|number| number.is_finite()).map(|number| (number.max(1.0) as usize).min(most))
    }

    fn plan(&self) -> (Rows, bool) {
        let boxed = self.has("boxed");
        if let Some(shape) = &self.shape {
            return (shape::read(shape), boxed);
        }
        let name = self.kind_name().unwrap_or("text");
        let kind = kinds::find(name).unwrap_or(&kinds::KINDS[0]);
        let mut rows = shape::read(kind.shape);
        let lines = Self::count(self.lines, 50);
        if matches!(name, "text" | "paragraph") {
            if let (Some(lines), Some(bit)) = (lines, rows.first_mut().and_then(|row| row.first_mut())) {
                bit.times = lines;
            }
        } else if let Some(lines) = lines {
            relined(&mut rows, lines);
        }
        let (down, across) = (Self::count(self.rows, 60), Self::count(self.cols, 12));
        if REPEATED.contains(&name) || matches!(name, "pricing" | "kanban") {
            if let Some(bit) = rows.iter_mut().flatten().find(|bit| bit.times > 1) {
                if let (Some(cols), true) = (across, bit.cols.is_some()) {
                    bit.cols = Some(cols);
                    bit.times = cols * down.unwrap_or(1);
                } else if let Some(down) = down {
                    bit.times = down * bit.cols.unwrap_or(1);
                }
            }
        }
        if let (Some(cols), true) = (across, matches!(name, "chart" | "bars")) {
            rows.iter_mut().flatten().filter(|bit| bit.what == What::Bone("bars")).for_each(|bit| bit.plus = cols);
        }
        (rows, kind.framed || boxed)
    }

    fn bare(&self) -> bool {
        self.shape.is_none() && self.kind_name().is_none()
    }

    fn scoped(&self) -> String {
        let mut rules = Vec::new();
        if let Some(every) = self.every.map(BoneTime::millis).filter(|every| *every > 0.0) {
            rules.push(format!("--sk-t:{}ms;--sk-beat:{}ms", short(every.max(300.0)), short(every.max(300.0))));
        }
        if let Some(angle) = self.angle.map(|angle| angle.get()).filter(|angle| angle.is_finite()) {
            rules.push(format!("--sk-a:{}deg", short(90.0 + angle.clamp(-80.0, 80.0))));
        }
        let dye = self.dye.or_else(|| self.look.color.filter(|color| *color != Color::Default).map(Dye::of));
        if let Some(dye) = dye {
            rules.push(format!("--sk-c:{0};--sk-tone:{0};--sk-v:calc(17% + var(--sk-n)*.05);--sk-hue-l:{1};--sk-hue-d:{2}", mixed(dye), dye.light.hex(), dye.dark.hex()));
        } else if matches!(self.skin(), Some("neon" | "clay")) {
            rules.push(format!("--sk-c:{}", mixed(Dye::of(Color::Violet))));
        }
        if let Some(light) = self.light.as_deref().and_then(paint) {
            rules.push(format!("--sk-l:color-mix(in srgb,{} 62%,transparent)", mixed(light)));
        }
        let colors: Vec<Dye> = self.colors.iter().flat_map(|colors| colors.iter()).filter_map(|text| paint(text)).take(8).collect();
        if let Some(first) = colors.first() {
            let step = 98.48 / colors.len() as f64;
            let stops: Vec<String> = colors.iter().chain([first]).enumerate().map(|(at, dye)| format!("color-mix(in srgb,{} 46%,transparent) {}vw", mixed(*dye), short(at as f64 * step))).collect();
            rules.push(format!("--sk-own:repeating-linear-gradient(100deg,{})", stops.join(",")));
            if self.skin().is_none() && self.blur.is_none() && matches!(self.moves(), None | Some("shimmer" | "sweep")) {
                let glows: Vec<String> = colors.iter().enumerate().map(|(at, dye)| format!("color-mix(in srgb,{} 60%,transparent) calc(50% + var(--sk-s)*{})", mixed(*dye), short((at as f64 + 1.0) * 1.8 / (colors.len() as f64 + 1.0) - 0.9))).collect();
                rules.push(format!("--sk-im:linear-gradient(var(--sk-a),#0000 calc(50% - var(--sk-s)),{},#0000 calc(50% + var(--sk-s)))", glows.join(",")));
            }
        }
        for (value, name) in [(&self.width, "--sk-wide"), (&self.height, "--sk-tall")] {
            if let Some(BoneSpan(value)) = value.as_ref().filter(|value| !value.0.is_empty()) {
                rules.push(format!("{name}:{value}"));
            }
        }
        if let Some(radius) = self.look.radius {
            rules.push(format!("--sk-r:{}", radius.pick(["0px", ".25rem", ".5rem", ".75rem", "1rem", "99px"])));
        }
        if let Some(slow) = self.slow.map(|slow| slow.get()).filter(|slow| slow.is_finite() && *slow > 0.0) {
            rules.push(format!("--sk-late:{}s", short(slow)));
        }
        if let Some(delay) = self.wait() {
            rules.push(format!("--sk-hold:{}ms", short(delay)));
        }
        if self.on.as_deref().is_some_and(|on| matches!(on.trim(), "picture" | "color")) && self.look.variant.is_none() {
            rules.push("--sk-v:24%;--sk-l:rgb(255 255 255/.34)".into());
        }
        rules.join(";")
    }

    fn wait(&self) -> Option<f64> {
        self.delay.map(BoneTime::millis).filter(|delay| *delay > 0.0)
    }

    fn say(&self, own: &Option<String>, word: Word) -> String {
        own.clone().filter(|own| !own.trim().is_empty()).unwrap_or_else(|| say(self.lang.as_deref(), word))
    }

    fn back(&self) -> Option<String> {
        if let Some(picture) = crate::kit::photo::hash::preview(self.blur.as_deref()?) {
            return Some(format!("var(--sk-im) -400vw 0/200vw 100vh no-repeat fixed,url({picture}) center/cover;--sk-rest:50%"));
        }
        let one = self.blur.as_deref().and_then(paint);
        let colors: Vec<Dye> = one.into_iter().chain(self.colors.iter().flat_map(|colors| colors.iter()).filter_map(|text| paint(text))).take(5).collect();
        let first = *colors.first()?;
        const SPOTS: [&str; 5] = ["18% 20%", "85% 12%", "74% 88%", "12% 92%", "50% 50%"];
        let clouds: Vec<String> = colors.iter().zip(SPOTS).skip(1).map(|(dye, spot)| format!("radial-gradient(90% 110% at {spot},{},transparent 68%)", mixed(*dye))).collect();
        Some(format!("var(--sk-im) -400vw 0/200vw 100vh no-repeat fixed,{}{}", clouds.iter().map(|cloud| format!("{cloud},")).collect::<String>(), mixed(first)))
    }

    fn root(&self, tag: &'static str, class: &str, need: &mut Need) -> Part<N> {
        let mix = match self.on.as_deref().map(str::trim) {
            Some("dark" | "picture" | "color") => NIGHT,
            Some("light") => DAY,
            _ if self.skin() == Some("terminal") || self.look_name() == Some("blueprint") => NIGHT,
            _ => MIXES,
        };
        let rules = self.scoped();
        let mut mine = String::new();
        if let (Some(back), None) = (self.back(), self.skin()) {
            mine = format!("ot-sk-{}", short_hash(&back));
            need.own.push_str(&format!(".{mine} .ot-sk-m,.{mine}.ot-sk-m{{background:{back}}}.{mine} .ot-sk-m::after,.{mine}.ot-sk-m::after{{background:rgb(255 255 255/.55)}}"));
        }
        let back = mine;
        let mut mine = String::new();
        if !rules.is_empty() {
            mine = format!("ot-sk-{}", short_hash(&rules));
            need.own.push_str(&format!(".ot-sk.{mine}.{mine}.{mine}{{{rules}}}"));
            if self.look.radius.is_some() {
                const EDGES: &str = ".ot-sk-l,.ot-sk-h,.ot-sk-btn,.ot-sk-box,.ot-sk-tab,.ot-sk-day,.ot-sk-q:not(.ot-sk-qr)";
                need.own.push_str(&format!(".{mine}.{mine} :is({EDGES}),.{mine}.{mine}:is({EDGES}){{border-radius:var(--sk-r)}}.{mine}.{mine} :is(.ot-sk-m,.ot-sk-card,.ot-sk-table),.{mine}.{mine}:is(.ot-sk-m,.ot-sk-card){{border-radius:min(var(--sk-r),1.75rem)}}"));
            }
            if self.wait().is_some() && !need.wrapped {
                need.names.insert("wait".into());
                need.own.push_str(&format!("@media screen{{.ot-sk.{mine}[data-sk-wait]{{animation:ot-sk-wait var(--sk-hold) step-end,var(--sk-pulse,none)}}.ot-sk-b.ot-sk.{mine}[data-sk-wait]{{animation:ot-sk-wait var(--sk-hold) step-end,var(--sk-pulse,none),var(--sk-run,none)}}}}"));
            }
        }
        let set = |value: &Option<BoneSpan>| value.as_ref().is_some_and(|value| !value.0.is_empty());
        let sizes = [if set(&self.width) { "[width:var(--sk-wide)]" } else { "" }, if set(&self.height) { "[height:var(--sk-tall)]" } else { "" }];
        let class = self.look.finish(&cx(&["ot-sk", class, &mine, &back, sizes[0], sizes[1], mix]));
        let mut root = part(tag, class)
            .put("data-sk-size", name(self.look.size).filter(|_| !need.wrapped).map(Into::into))
            .put("data-sk-move", self.moves().or(if self.look.variant == Some(Variant::Glow) { Some("glow") } else { None }).map(Into::into))
            .put("data-sk-skin", self.skin().map(Into::into))
            .put("data-sk-look", self.look_name().map(Into::into))
            .when(self.failing(), "data-sk-state", "failed")
            .when(self.wait().is_some() && !need.wrapped, "data-sk-wait", "")
            .put("id", self.look.id.clone());
        root.main = true;
        root
    }

    fn extras(&mut self) -> Vec<Part<N>> {
        let mut out = Vec::new();
        if self.failing() {
            let told = self.failed.as_ref().and_then(|failed| failed.text.clone()).or_else(|| self.failed_text.clone());
            let class = crate::tw("ot-sk-plate", self.message_class.as_deref());
            let mut plate = part("div", class).set("role", "alert");
            plate = match self.message.take() {
                Some(own) => plate.add(Kid::Own(own)),
                None => plate.add(Visual::from(icons::triangle_exclamation_point())).add(part("span", "").say(self.say(&told, Word::Failed))),
            };
            if self.onretry.is_some() {
                let word = self.say(&self.retry_text, Word::Retry);
                let button = part("button", crate::tw("ot-sk-again", self.button_class.as_deref())).set("type", "button").on("click", Act::Retry).add(Visual::from(icons::refresh_cw())).say(word);
                plate = plate.add(button);
            }
            out.push(part("div", "ot-sk-msg").add(plate));
        } else if self.slow.is_some() && self.is_open() {
            let word = self.say(&self.slow_text, Word::Slow);
            out.push(part("div", "ot-sk-slow").add(part("span", crate::tw("", self.message_class.as_deref())).say(word)));
        }
        out
    }

    fn status(&self) -> Option<Part<N>> {
        let word = match self.label.as_deref() {
            Some(own) if own.trim().is_empty() => return None,
            Some(own) => own.to_string(),
            None => say(self.lang.as_deref(), Word::Busy),
        };
        (!self.has("quiet")).then(|| part("span", "sr-only").set("role", "status").say(word))
    }

    fn style(need: &mut Need, root: &Part<N>) -> Part<N> {
        crate::kit::tick::quote_css::seen(root, "sk", &mut need.names);
        part("style", "").add(Kid::Text(sheet(need)))
    }

    pub fn draw(mut self, wrapped: Option<(Vec<N>, usize)>) -> Vec<Part<N>> {
        vec![match wrapped {
            Some((kids, seen)) => self.wrapped(kids, seen),
            None => self.drawn(),
        }]
    }

    fn wrapped(&mut self, kids: Vec<N>, seen: usize) -> Part<N> {
        let on = self.shows_bones();
        let read = on && self.has("refresh") && !self.failing();
        let mut need = Need { wrapped: true, late: self.wait().is_some(), reveal: self.reveal.as_deref().map(str::trim).filter(|reveal| REVEALS.contains(reveal)).map(Into::into), ..Need::default() };
        need.count = (seen + 1).min(super::wrap::LAST + 1);
        for (guess, wide) in super::wrap::GUESSES {
            need.own.push_str(&format!(".ot-sk-e[data-sk-e=\"{guess}\"]{{--sk-e:{wide}}}"));
        }
        let pace = (360.0 / seen.clamp(1, super::wrap::LAST) as f64).min(42.0);
        let mut root = self.root("div", "ot-sk-wrap min-w-0", &mut need);
        need.own.push_str(&format!(".ot-sk-wrap[data-sk-n=\"{0}\"]{{--sk-pace:{0}ms}}", pace.round()));
        root = root.put("data-sk-out", need.reveal.clone().filter(|reveal| reveal != "clear")).when(need.late, "data-sk-late", "").set("data-sk-n", short(pace.round())).when(on && !read, "data-on", "").when(read, "data-sk-read", "").when(on, "aria-busy", "true");
        let inside = part("div", "ot-sk-in").when(on, "inert", "").all(kids.into_iter().map(Kid::Own));
        let word = if on && !self.failing() { self.status() } else { None };
        let extras = self.extras();
        root = root.all(word).add(inside).all(extras);
        if read {
            need.names.insert("read".into());
        }
        let style = Self::style(&mut need, &root);
        root.kids.insert(0, Kid::Part(style));
        root
    }

    fn single(&self, rows: &Rows) -> Option<Bit> {
        let alone = self.times.is_none() && !self.has("boxed") && !self.failing() && self.slow.is_none() && self.label.is_none();
        match rows.as_slice() {
            [row] if alone => match row.as_slice() {
                [bit] if bit.times == 1 && bit.plus == 0 && !matches!(bit.what, What::Group(..) | What::Bone("map" | "field" | "stack" | "bars" | "code" | "table" | "hr" | "gap" | "fill")) && !(matches!(bit.what, What::Bone("check" | "radio")) && bit.share.is_some()) => Some(bit.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    fn drawn(&mut self) -> Part<N> {
        let kind = self.kind_name();
        let seed = hash(self.seed.as_deref().or(kind).unwrap_or("bone"));
        let numbered = self.moves().is_some_and(|name| NUMBERED.contains(&name));
        let (rows, framed) = self.plan();
        let (bone, line, media, round, frame) = (self.bone_class.clone(), self.line_class.clone(), self.media_class.clone(), self.round_class.clone(), self.frame_class.clone());
        let mut painter = Painter {
            need: Need::default(),
            seed,
            drawn: 0,
            turn: 0,
            lines: self.lines.map_or(0, |lines| lines.get().clamp(1.0, 50.0) as usize),
            numbered,
            plain: self.has("plain"),
            bone: bone.as_deref(),
            line: line.as_deref(),
            media: media.as_deref(),
            round: round.as_deref(),
            frame: frame.as_deref(),
            ratio: self.ratio.as_deref().and_then(pair),
        };
        let inline = self.has("inline");
        let bare = self.bare();
        let sole = if bare { Some(Bit { share: Some(100), ..Bit::new(What::Bone("line")) }) } else { self.single(&rows) };
        if let Some(mut bit) = sole {
            let ball = kind == Some("circle") && self.shape.is_none();
            let tall = kind == Some("image") && self.shape.is_none() && self.ratio.is_none();
            if ball || tall {
                bit.size = self.look.sized.then_some(self.look.size);
            }
            let own: Part<N> = if ball {
                painter.sized("ot-sk-o ot-sk-ball", &bit, round.as_deref())
            } else if tall {
                painter.picture("ot-sk-tall", &bit, (16, 9))
            } else if let What::Bone(name) = bit.what {
                painter.bone_of(&bit, name, 0, 1)
            } else {
                painter.words(&bit, "line", None)
            };
            let mut need = std::mem::take(&mut painter.need);
            let mut class = own.attrs.first().map(|(_, class)| class.clone()).unwrap_or_default();
            if inline {
                class = cx(&["ot-sk-b ot-sk-one", bone.as_deref().unwrap_or_default()]);
            }
            let mut root = self.root(if inline { "span" } else { "div" }, &class, &mut need);
            root.attrs.extend(own.attrs.into_iter().skip(1).filter(|(name, _)| *name != "data-sk-i"));
            root = root.set("aria-hidden", "true");
            let style = Self::style(&mut need, &root);
            root.kids.insert(0, Kid::Part(style));
            return root;
        }
        let times = Self::count(self.times, 60).unwrap_or(1);
        let table = kind == Some("table") && self.shape.is_none();
        let (down, across) = (Self::count(self.rows, 60).unwrap_or(5), Self::count(self.cols, 12).unwrap_or(4));
        let one = |painter: &mut Painter| -> Vec<Part<N>> {
            if table { vec![painter.table(down, across)] } else { painter.rows(&rows) }
        };
        let framed = framed && !painter.plain && !table;
        let lines = kind.is_some_and(|kind| matches!(kind, "text" | "paragraph")) && self.shape.is_none();
        let class = if framed { "ot-sk-col ot-sk-card" } else { "ot-sk-col" };
        let class = crate::tw(class, frame.as_deref().filter(|_| framed));
        let class = if matches!(kind, Some("banner" | "toast" | "file" | "menu")) { cx(&[&class, "ot-sk-pad"]) } else { class };
        let grid = times > 1 && self.cols.is_some() && !table && !REPEATED.contains(&kind.unwrap_or_default());
        let mut root = if times > 1 {
            let mut all = Vec::new();
            for turn in 0..times {
                if painter.full() {
                    break;
                }
                painter.seed = seed.wrapping_add(turn as u32 * 7919);
                all.push(part("div", class.clone()).all(one(&mut painter)));
            }
            let mut need = std::mem::take(&mut painter.need);
            let root = self.root("div", if grid { "ot-sk-grid w-full min-w-0" } else { "ot-sk-col w-full" }, &mut need);
            painter.need = need;
            if grid {
                painter.need.grids.insert(across);
            }
            root.when(grid, "data-sk-k", &across.to_string()).all(all)
        } else {
            let kids = one(&mut painter);
            let mut need = std::mem::take(&mut painter.need);
            let root = self.root("div", &cx(&[&class, "w-full"]), &mut need);
            painter.need = need;
            root.all(kids)
        };
        let mut need = std::mem::take(&mut painter.need);
        if lines {
            root.kids.iter_mut().for_each(|kid| {
                if let Kid::Part(block) = kid {
                    if let Some((_, class)) = block.attrs.first_mut() {
                        class.push_str(" ot-sk-lines");
                    }
                }
            });
        }
        if self.has("fade") {
            if let Some((_, class)) = root.attrs.first_mut() {
                class.push_str(" ot-sk-fade");
            }
        }
        if self.moves() == Some("type") {
            need.own.push_str(&format!(".ot-sk-all{0}{{--sk-all:{0}}}", painter.drawn.min(STEPS)));
            if let Some((_, class)) = root.attrs.first_mut() {
                class.push_str(&format!(" ot-sk-all{}", painter.drawn.min(STEPS)));
            }
        }
        let extras = self.extras();
        let spoken = self.label.is_some() || self.failing() || self.slow.is_some();
        if spoken {
            root.kids.iter_mut().for_each(|kid| {
                if let Kid::Part(block) = kid {
                    block.attrs.push(("aria-hidden", "true".into()));
                }
            });
            let word = if self.failing() { None } else { self.status() };
            root = root.when(!self.failing(), "aria-busy", "true").all(word).all(extras);
        } else {
            root = root.set("aria-hidden", "true");
        }
        let style = Self::style(&mut need, &root);
        root.kids.insert(0, Kid::Part(style));
        root
    }
}

fn relined(rows: &mut Rows, lines: usize) {
    for bit in rows.iter_mut().flatten() {
        if bit.what == What::Bone("line") && bit.times > 1 {
            bit.times = lines;
            return;
        }
        if let What::Group(inner, _) = &mut bit.what {
            relined(inner, lines);
        }
    }
}
