use crate::look::{hash, short_hash};

const FAR: u32 = 100_000;
const SLOTS: u32 = 64;
const LINE: f64 = 112.0;
const SHARE: f64 = 0.25;
const LAST: f64 = 0.3;
const KNOWN: f64 = 10_000.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Track {
    Page,
    Around,
    Scroller(String),
    Article(String),
    Value(f64),
    Play(f64),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Since {
    #[default]
    Always,
    Pixels(f64),
    Gone(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    pub track: Track,
    pub parts: Vec<String>,
    pub weights: Vec<f64>,
    pub across: bool,
    pub offset: f64,
    pub line: Option<f64>,
    pub since: Since,
    pub leave: bool,
    pub pages: bool,
}

pub fn safe(id: &str) -> String {
    id.trim().trim_start_matches('#').chars().filter(|one| !matches!(one, '"' | '\\' | '<' | '>' | '{' | '}' | ';') && !one.is_control()).collect()
}

pub fn line_name(id: &str) -> String {
    format!("--rb-{}", short_hash(id))
}

pub fn plain(value: f64) -> String {
    let near = (value * 100_000.0).round() / 100_000.0;
    if !near.is_finite() || near == 0.0 { "0".into() } else { near.to_string() }
}

fn swing(mark: &str) -> String {
    let (name, share) = mark.split_once(' ').unwrap_or((mark, "0%"));
    format!("{name} calc({share} - {FAR}px) {name} calc({share} + {FAR}px)")
}

pub const RANGE: &str = "contain 0% entry-crossing 100%";

#[derive(Default)]
struct Runs {
    names: Vec<String>,
    lines: Vec<String>,
    ranges: Vec<String>,
}

impl Runs {
    fn add(&mut self, name: &str, line: &str, range: String) {
        self.names.push(format!("ot-rb-{name} linear both"));
        self.lines.push(line.into());
        self.ranges.push(range);
    }

    fn near(&mut self, name: &str, id: &str, mark: &str) {
        self.add(name, &line_name(id), swing(mark));
    }
}

impl Course {
    fn axis(&self) -> &'static str {
        if self.across { " inline" } else { "" }
    }

    pub fn main_line(&self) -> String {
        match &self.track {
            Track::Around => format!("scroll(nearest{})", self.axis()),
            Track::Article(id) | Track::Scroller(id) => line_name(id),
            _ => format!("scroll(root{})", self.axis()),
        }
    }

    pub fn known(&self) -> bool {
        matches!(self.track, Track::Value(_) | Track::Play(_))
    }

    fn measured(&self) -> bool {
        !self.known() && !self.pages
    }

    fn named(&self) -> Vec<(String, &'static str)> {
        let mut all = Vec::new();
        match &self.track {
            Track::Article(id) => all.push((id.clone(), "view")),
            Track::Scroller(id) => all.push((id.clone(), "scroll")),
            _ => {}
        }
        if self.measured() {
            all.extend(self.parts.iter().filter(|id| !id.is_empty()).map(|id| (id.clone(), "view")));
        }
        if let Since::Gone(id) = &self.since {
            all.push((id.clone(), "view"));
        }
        let mut seen: Vec<String> = Vec::new();
        all.retain(|(id, _)| {
            let fresh = !seen.contains(id);
            seen.push(id.clone());
            fresh
        });
        all
    }

    pub fn lines(&self) -> String {
        let named = self.named();
        if named.is_empty() {
            return String::new();
        }
        let list = named.iter().map(|(id, _)| line_name(id)).collect::<Vec<_>>().join(",");
        let slots = (0..SLOTS).map(|at| format!("var(--rb{at},--_)")).collect::<Vec<_>>().join(",");
        let (one, two) = (hash(&list) % SLOTS, hash(&format!("{list}+")) % SLOTS);
        let marks: String = named
            .iter()
            .map(|(id, kind)| {
                let axis = match (self.across, *kind) {
                    (true, "scroll") => "inline",
                    (false, "scroll") => "block",
                    (across, _) if across && !matches!(self.since, Since::Gone(ref gone) if gone == id) => "inline",
                    _ => "block",
                };
                format!("[id=\"{id}\"]{{{kind}-timeline:{} {axis}}}", line_name(id))
            })
            .collect();
        format!(":where(:root,body){{timeline-scope:{slots}}}:root{{--rb{one}:{list}}}body{{--rb{two}:{list}}}{marks}")
    }

    fn runs(&self) -> Runs {
        let mut runs = Runs::default();
        let long = |name: &str| if name == "s" { format!("calc(0% + 0px) calc(0% + {FAR}px)") } else { format!("calc(100% - {FAR}px) 100%") };
        match &self.track {
            Track::Article(id) => {
                runs.near("s", id, "exit-crossing 0%");
                runs.near("e", id, "entry-crossing 100%");
                if self.parts.len() > 1 || self.leave {
                    runs.near("b", id, "exit-crossing 100%");
                }
            }
            Track::Page | Track::Around | Track::Scroller(_) => {
                runs.add("s0", &self.main_line(), long("s"));
                runs.add("e0", &self.main_line(), long("e"));
                if let Some(first) = self.parts.iter().find(|id| !id.is_empty()).filter(|_| self.measured()) {
                    runs.near("b", first, "entry-crossing 0%");
                }
            }
            Track::Play(seconds) => {
                runs.names.push(format!("ot-rb-play {}s cubic-bezier(.45,.05,.55,.95) infinite", plain(*seconds)));
                runs.lines.push("auto".into());
                runs.ranges.push("normal".into());
            }
            Track::Value(_) => {}
        }
        if self.measured() {
            for (at, id) in self.parts.iter().enumerate().filter(|(at, id)| !id.is_empty() && (*at > 0 || !matches!(self.track, Track::Article(_)))) {
                runs.near(&format!("d{at}"), id, "exit-crossing 0%");
            }
        }
        match &self.since {
            Since::Gone(id) => runs.near("a", id, "exit-crossing 100%"),
            Since::Pixels(far) => runs.add("a", if matches!(self.track, Track::Around) { "scroll(nearest)" } else { "scroll(root)" }, format!("calc(0% + {0}px - {FAR}px) calc(0% + {0}px + {FAR}px)", plain(*far))),
            Since::Always => {}
        }
        runs
    }

    pub fn animation(&self) -> String {
        let runs = self.runs();
        if runs.names.is_empty() {
            return String::new();
        }
        format!("animation:{};animation-timeline:{};animation-range:{}", runs.names.join(","), runs.lines.join(","), runs.ranges.join(","))
    }

    pub fn keys(&self) -> String {
        let typed = |name: &str, falls: bool, start: &str| format!("@property --rb-{name}{{syntax:\"<number>\";inherits:{falls};initial-value:{start}}}");
        let number = |name: &str, start: &str| typed(name, true, start);
        let own = |name: &str| typed(name, false, "0");
        let run = |name: &str, held: &str| format!("@keyframes ot-rb-{name}{{from{{--rb-{held}:-{FAR}}}to{{--rb-{held}:{FAR}}}}}");
        let mut all: String = ["s", "e", "b", "a", "l", "k", "t", "r"].map(own).concat();
        all.push_str(&["p", "x", "lag", "w", "now", "end", "on", "f", "o", "g", "show", "turn", "hid", "z", "v"].map(|name| number(name, "0")).concat());
        all.push_str(&number("m", "1"));
        if self.aims() {
            all.push_str(&own("j"));
        }
        all.push_str("@property --rb-pc{syntax:\"<integer>\";inherits:true;initial-value:0}@property --rb-min{syntax:\"<integer>\";inherits:true;initial-value:0}");
        all.push_str(&["s", "e", "b", "a"].map(|name| run(name, name)).concat());
        all.push_str(&format!("@keyframes ot-rb-s0{{from{{--rb-s:0}}to{{--rb-s:{FAR}}}}}@keyframes ot-rb-e0{{from{{--rb-e:-{FAR}}}to{{--rb-e:0}}}}"));
        all.push_str("@keyframes ot-rb-play{0%{--rb-p:0}86%,100%{--rb-p:1}}");
        for at in 0..=self.parts.len() {
            all.push_str(&number(&format!("q{at}"), if at == 0 { "0" } else { "1" }));
            if at < self.parts.len() {
                all.push_str(&typed(&format!("d{at}"), false, &format!("-{FAR}")));
                all.push_str(&own(&format!("c{at}")));
                all.push_str(&run(&format!("d{at}"), &format!("d{at}")));
            }
        }
        all
    }

    pub fn shares(&self) -> Vec<f64> {
        let weight = |at: usize| self.weights.get(at).copied().filter(|one| one.is_finite() && *one > 0.0).unwrap_or(1.0);
        let all: f64 = (0..self.parts.len()).map(weight).sum();
        let mut sum = 0.0;
        (0..self.parts.len())
            .map(|at| {
                let from = sum;
                sum += weight(at);
                from / all.max(0.000_001)
            })
            .collect()
    }

    fn now(&self, tolerance: &str) -> String {
        let steps = (1..self.parts.len()).map(|at| format!("clamp(0,(var(--rb-p) - var(--rb-q{at}) + {tolerance})*1000000,1)")).collect::<Vec<_>>();
        if steps.is_empty() { "0".into() } else { format!("calc({})", steps.join(" + ")) }
    }

    pub fn aims(&self) -> bool {
        self.parts.len() > 2 && !self.pages && matches!(self.track, Track::Article(_))
    }

    pub fn aim(&self, at: usize) -> Option<String> {
        let after = at + 1;
        (self.aims() && at > 0 && after < self.parts.len() && !self.parts[at].is_empty())
            .then(|| format!("calc(var(--rb-j) - var(--rb-end)*clamp(0,var(--rb-s) - var(--rb-c{at}) + 3,1)*clamp(0,var(--rb-c{after}) - var(--rb-s) - 2,1)*(var(--rb-j) - {at}))"))
    }

    fn ends(&self) -> String {
        "min(clamp(0,(var(--rb-p) - 1)*var(--rb-m) + 2,1),clamp(0,var(--rb-p)*1000,1))".into()
    }

    pub fn numbers(&self) -> Vec<(String, String)> {
        let mut all: Vec<(String, String)> = Vec::new();
        let mut put = |name: String, value: String| all.push((format!("--rb-{name}"), value));
        let count = self.parts.len();
        match self.track {
            Track::Value(_) | Track::Play(_) => {
                put("m".into(), plain(KNOWN));
                if let Track::Value(value) = self.track {
                    put("p".into(), plain(value.clamp(0.0, 1.0)));
                }
                for (at, share) in self.shares().into_iter().enumerate().skip(1) {
                    put(format!("q{at}"), plain(share));
                }
                put("z".into(), "0.0001".into());
            }
            _ => {
                if !matches!(self.track, Track::Article(_)) {
                    put("e".into(), "-1".into());
                }
                put("m".into(), "round(max(1,var(--rb-s) - var(--rb-e)),.01)".into());
                put("p".into(), "clamp(0,1 + var(--rb-e)/var(--rb-m),1)".into());
                if self.pages {
                    for at in 1..count {
                        put(format!("q{at}"), plain(at as f64 / count as f64));
                    }
                } else if count > 1 {
                    let (view, whole) = match self.track {
                        Track::Article(_) => ("round(var(--rb-e) - var(--rb-b),.01)", "var(--rb-s) - var(--rb-b)"),
                        _ => ("round(var(--rb-b) - var(--rb-d0),.01)", "var(--rb-m) + var(--rb-v)"),
                    };
                    let view = if matches!(self.track, Track::Article(_)) { view } else if self.parts[0].is_empty() { "800" } else { view };
                    put("v".into(), view.into());
                    put("l".into(), format!("calc({} + min({},var(--rb-v)*{SHARE}))", plain(self.offset), plain(self.line.unwrap_or(LINE))));
                    for (at, share) in self.shares().into_iter().enumerate().skip(1) {
                        put(format!("d{at}"), format!("calc(var(--rb-s) - var(--rb-l) - var(--rb-m)*{})", plain(share)));
                        put(format!("c{at}"), format!("max(0,var(--rb-s) - var(--rb-d{at}) - var(--rb-l))"));
                    }
                    let reach = (1..count).map(|at| format!("var(--rb-c{at})*clamp(0,var(--rb-m) - var(--rb-c{at}) + 1,1)")).collect::<Vec<_>>().join(",");
                    put("k".into(), format!("max(0,{reach})"));
                    put("t".into(), format!("max(0,min(var(--rb-k),var(--rb-m) - var(--rb-v)*{LAST}))"));
                    put("r".into(), format!("calc((var(--rb-m) - var(--rb-t))/max(1,{whole} - var(--rb-l) - var(--rb-t)))"));
                    for at in 1..count {
                        put(format!("q{at}"), format!("round(min(var(--rb-m),var(--rb-c{at}),var(--rb-t) + (var(--rb-c{at}) - var(--rb-t))*var(--rb-r))/var(--rb-m),.00001)"));
                    }
                    put("z".into(), "calc(2/var(--rb-m))".into());
                }
            }
        }
        if count > 0 {
            put(format!("q{count}"), "1".into());
            let now = self.now("var(--rb-z)");
            if self.pages {
                put("now".into(), format!("round(var(--rb-p)*{},1)", count - 1));
            } else if self.aims() {
                put("j".into(), now);
                put("now".into(), "var(--rb-j)".into());
            } else {
                put("now".into(), now);
            }
        }
        if self.leave && matches!(self.track, Track::Article(_)) {
            put("show".into(), "min(clamp(0,var(--rb-a) + 1,1),clamp(0,0 - var(--rb-b),1),clamp(0,var(--rb-s) + 1,1))".into());
        }
        put("end".into(), self.ends());
        put("on".into(), "clamp(0,var(--rb-p)*var(--rb-m),1)".into());
        all
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Journey {
    pub top: f64,
    pub height: f64,
    pub view: f64,
    pub offset: f64,
    pub line: Option<f64>,
    pub heads: Vec<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub share: f64,
    pub now: usize,
    pub marks: Vec<f64>,
}

impl Journey {
    pub fn way(&self) -> f64 {
        (self.height - self.view).max(1.0)
    }

    pub fn marks(&self) -> Vec<f64> {
        let way = self.way();
        let line = self.offset + self.line.unwrap_or(LINE).min(self.view * SHARE);
        let from: Vec<f64> = self.heads.iter().enumerate().map(|(at, head)| if at == 0 { 0.0 } else { (head - self.top - line).max(0.0) }).collect();
        let reach = from.iter().copied().filter(|one| *one <= way).fold(0.0, f64::max);
        let turn = reach.min(way - self.view * LAST).max(0.0);
        let rest = (way - turn) / (self.height - line - turn).max(1.0);
        from.into_iter().map(|one| ((one.min(turn) + (one - turn).max(0.0) * rest) / way).min(1.0)).collect()
    }

    pub fn at(&self, scroll: f64) -> Place {
        let way = self.way();
        let end = scroll + self.view - self.top - self.height;
        let share = (1.0 + end / way).clamp(0.0, 1.0);
        let marks = self.marks();
        let now = marks.iter().skip(1).filter(|mark| share + 2.0 / way >= **mark).count();
        Place { share, now, marks }
    }

    pub fn scroll_for(&self, share: f64) -> f64 {
        self.top + share.clamp(0.0, 1.0) * self.way()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Told {
    pub share: f64,
    pub now: usize,
    pub end: bool,
}

const FINE: f64 = 2_000.0;

pub fn told(fine: bool, scroll: f64) -> Told {
    let scroll = scroll.max(0.0).round();
    if fine {
        let now = (scroll / FINE).floor();
        let share = ((scroll - now * FINE) / 1_000.0).clamp(0.0, 1.0);
        Told { share, now: now as usize, end: share >= 1.0 }
    } else {
        let now = (scroll / 20.0).floor();
        let end = scroll - now * 20.0 >= 9.0;
        Told { share: if end { 1.0 } else { 0.0 }, now: now as usize, end }
    }
}

pub fn telling(fine: bool) -> String {
    if fine { format!("calc((var(--rb-now)*{FINE} + min(round(var(--rb-p)*1000,1),999 + var(--rb-end)))*1px)") } else { "calc((var(--rb-now)*20 + var(--rb-end)*10)*1px)".into() }
}
