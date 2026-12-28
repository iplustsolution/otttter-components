use super::item::SideKind;
use super::plan::Kit;
use super::words::SideWord;

const PHONE: f64 = 768.0;
const STEP: f64 = 8.0;
const LEAP: f64 = 40.0;
const SNAP: f64 = 56.0;
const KEPT: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Wake(String, Option<String>),
    Moved(String),
    Small,
    Turn,
    Fold(usize),
    Pick(usize),
    Act(usize, usize),
    Pin(usize),
    Key(usize),
    Tab(usize),
    Space(usize),
    Mine(usize),
    Typed,
    Wipe,
    FindKey,
    Find,
    Focused,
    Escape,
    Grab,
    Drag,
    Let,
    SizeKey,
    Usual,
}

#[derive(Clone, Debug, Default)]
pub struct Poke {
    pub key: String,
    pub value: String,
    pub checked: bool,
    pub shift: bool,
    pub button: i32,
    pub buttons: i32,
    pub x: f64,
    pub wide: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mood {
    pub typed: String,
    pub mark: usize,
    pub folds: Vec<(String, bool)>,
    pub pins: Option<Vec<String>>,
    pub recent: Vec<String>,
    pub now: Option<String>,
    pub space: Option<String>,
    pub wide: Option<f64>,
    pub pull: Option<(f64, f64)>,
    pub door: usize,
    pub here: String,
    pub tab: Option<usize>,
    pub said: String,
}

#[derive(Default)]
pub struct Out {
    pub mini: Option<bool>,
    pub keep: Option<(String, String)>,
    pub focus: Option<String>,
    pub click: Option<String>,
    pub calls: Vec<Box<dyn FnOnce()>>,
}

impl Out {
    fn call(&mut self, run: impl FnOnce() + 'static) {
        self.calls.push(Box::new(run));
    }
}

impl Kit {
    pub fn hotkeys(&self) -> Vec<(String, Deed)> {
        let turn = self.p.hotkey.clone().filter(|_| self.p.folds()).map(|keys| (keys, Deed::Turn));
        let find = self.p.find_key.clone().filter(|_| self.has("search")).map(|keys| (keys, Deed::Find));
        turn.into_iter().chain(find).collect()
    }

    pub fn save(&self, mood: &Mood, mini: bool) -> String {
        let mut lines = Vec::new();
        if self.p.folds() {
            lines.push(format!("mini={}", u8::from(mini)));
        }
        lines.extend(mood.wide.map(|wide| format!("wide={wide:.0}")));
        lines.extend(mood.folds.iter().map(|(key, open)| format!("fold={}{key}", if *open { '+' } else { '-' })));
        if let Some(pins) = &mood.pins {
            lines.push("pins".into());
            lines.extend(pins.iter().map(|key| format!("pin={key}")));
        }
        lines.extend(mood.recent.iter().map(|key| format!("last={key}")));
        lines.join("\n")
    }

    pub fn load(&self, mood: &mut Mood, text: &str) -> Option<bool> {
        let mut mini = None;
        let known = |key: &str| self.at(key).map(|_| key.to_string());
        for line in text.lines().take(KEPT) {
            match line.split_once('=') {
                Some(("mini", told)) if self.p.folds() => mini = Some(told == "1"),
                Some(("wide", told)) if self.has("resize") => {
                    let (low, high) = self.bounds();
                    mood.wide = told.parse::<f64>().ok().filter(|wide| wide.is_finite()).map(|wide| wide.clamp(low, high));
                }
                Some(("fold", told)) => {
                    let open = told.starts_with('+');
                    if let Some(key) = told.get(1..).and_then(known) {
                        self.set_fold(mood, key, open);
                    }
                }
                Some(("pin", told)) => {
                    let pins = mood.pins.get_or_insert_with(Vec::new);
                    if let Some(key) = known(told).filter(|key| !pins.contains(key)) {
                        pins.push(key);
                    }
                }
                Some(("last", told)) => mood.recent.extend(known(told).filter(|key| !mood.recent.contains(key))),
                None if line == "pins" => mood.pins = Some(Vec::new()),
                _ => {}
            }
        }
        mini
    }

    fn set_fold(&self, mood: &mut Mood, key: String, open: bool) {
        mood.folds.retain(|(old, _)| *old != key);
        mood.folds.push((key, open));
    }

    fn turn(&self, mood: &mut Mood, mini: bool, new: bool, out: &mut Out) {
        if !self.p.folds() || mini == new {
            return;
        }
        mood.pull = None;
        out.mini = Some(new);
        if let Some(tell) = self.p.oncollapse.clone() {
            out.call(move || tell(new));
        }
    }

    fn wake(&self, mood: &mut Mood, path: &str) {
        mood.here = path.to_string();
        if self.p.current.is_none() && mood.now.as_deref().and_then(|now| self.at(now)).is_some_and(|at| self.flat[at].item.href.as_deref().is_some_and(|href| href.starts_with('/'))) {
            mood.now = None;
        }
    }

    fn pick(&self, mood: &mut Mood, at: usize, poke: &Poke, out: &mut Out) {
        let Some(flat) = self.flat.get(at).filter(|flat| !flat.item.off()) else { return };
        let paged = flat.item.href.as_deref().is_some_and(|href| href.starts_with('/'));
        if !flat.item.external {
            mood.now = (!paged).then(|| flat.key.clone());
        }
        if self.p.recent.is_some() {
            mood.recent.retain(|key| *key != flat.key);
            mood.recent.insert(0, flat.key.clone());
            mood.recent.truncate(12);
        }
        mood.typed.clear();
        mood.mark = 0;
        self.shut(mood, poke);
        if let Some(tell) = self.p.onpick.clone() {
            let id = flat.item.id.clone();
            out.call(move || tell(id));
        }
    }

    fn shut(&self, mood: &mut Mood, poke: &Poke) {
        if poke.wide < PHONE {
            mood.door = mood.door.wrapping_add(1);
        }
    }

    fn resized(&self, mood: &Mood, out: &mut Out) {
        if let Some(tell) = self.p.onresize.clone() {
            let wide = self.wide(mood);
            out.call(move || tell(wide));
        }
    }

    fn pin(&self, mood: &mut Mood, at: usize, out: &mut Out) {
        let Some(flat) = self.flat.get(at).filter(|flat| flat.item.kind == SideKind::Row) else { return };
        let mut pins = self.pinned(mood);
        let had = pins.contains(&flat.key);
        if had {
            pins.retain(|key| *key != flat.key);
        } else {
            pins.push(flat.key.clone());
        }
        if let Some(tell) = self.p.onpins.clone() {
            let ids = pins.iter().filter_map(|key| self.at(key)).map(|at| self.flat[at].item.id.clone()).collect();
            out.call(move || tell(ids));
        }
        mood.said = format!("{}: {}", self.say(SideWord::Favourites), pins.len());
        mood.pins = Some(pins);
    }

    fn pull(&self, mood: &mut Mood, mini: bool, x: f64, out: &mut Out) {
        let Some((from, wide)) = mood.pull else { return };
        let backward = super::words::backward(self.p.lang.as_deref()) != self.has("right");
        let by = if backward { from - x } else { x - from };
        let (low, high) = self.bounds();
        let asked = wide + by;
        if self.p.folds() && asked < low - SNAP {
            if !mini {
                out.mini = Some(true);
                if let Some(tell) = self.p.oncollapse.clone() {
                    out.call(move || tell(true));
                }
            }
            return;
        }
        if mini && asked >= low {
            out.mini = Some(false);
            if let Some(tell) = self.p.oncollapse.clone() {
                out.call(move || tell(false));
            }
        }
        mood.wide = Some(asked.clamp(low, high).round());
    }

    fn find_key(&self, mood: &mut Mood, poke: &Poke, out: &mut Out) {
        let found = self.asked(mood).map(|asked| self.found(asked)).unwrap_or_default();
        match poke.key.as_str() {
            "ArrowDown" if !found.is_empty() => mood.mark = (mood.mark + 1) % found.len(),
            "ArrowUp" if !found.is_empty() => mood.mark = (mood.mark + found.len() - 1) % found.len(),
            "Enter" => out.click = found.get(mood.mark).filter(|at| !self.flat[**at].item.off()).map(|at| self.row_id("f", *at)),
            "Escape" if mood.typed.is_empty() => self.leave(mood, poke, out),
            "Escape" => {
                mood.typed.clear();
                mood.said.clear();
                mood.mark = 0;
            }
            _ => {}
        }
    }

    fn leave(&self, mood: &mut Mood, poke: &Poke, out: &mut Out) {
        if poke.wide < PHONE {
            self.shut(mood, poke);
            out.focus = Some(self.door_id());
        }
    }

    pub fn act(&self, mood: &mut Mood, mini: bool, deed: &Deed, poke: &Poke) -> Out {
        let mut out = Out::default();
        let before = self.save(mood, mini);
        let pulled = mood.pull.is_some();
        let backward = super::words::backward(self.p.lang.as_deref());
        let away = backward != self.has("right");
        let (forward, back) = if backward { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        match deed {
            Deed::Wake(path, text) => {
                self.wake(mood, path);
                let told = text.as_deref().and_then(|text| self.load(mood, text));
                out.mini = told.filter(|told| *told != mini);
                return out;
            }
            Deed::Moved(path) => {
                self.wake(mood, path);
                mood.tab = None;
            }
            Deed::Small => self.turn(mood, mini, poke.checked, &mut out),
            Deed::Turn => self.turn(mood, mini, !mini, &mut out),
            Deed::Fold(at) => {
                if let Some(flat) = self.flat.get(*at) {
                    let small = mini && poke.wide >= PHONE && flat.item.kind == SideKind::Row;
                    let open = small || !self.opened(mood, *at);
                    self.set_fold(mood, flat.key.clone(), open);
                    if small {
                        self.turn(mood, mini, false, &mut out);
                    }
                }
            }
            Deed::Key(at) => {
                if poke.key == "Escape" {
                    self.leave(mood, poke, &mut out);
                } else if let Some(flat) = self.flat.get(*at).filter(|flat| !flat.kids.is_empty()) {
                    let open = self.opened(mood, *at);
                    if (poke.key == forward && !open) || (poke.key == back && open) {
                        self.set_fold(mood, flat.key.clone(), !open);
                    }
                }
            }
            Deed::Pick(at) => self.pick(mood, *at, poke, &mut out),
            Deed::Act(at, which) => {
                let told = self.flat.get(*at).and_then(|flat| flat.item.acts.get(*which).map(|act| (flat.item.id.clone(), act.name.clone())));
                if let Some(((id, name), tell)) = told.zip(self.p.onaction.clone()) {
                    out.call(move || tell(id, name));
                }
            }
            Deed::Pin(at) => self.pin(mood, *at, &mut out),
            Deed::Tab(at) => {
                mood.tab = Some(*at);
                self.turn(mood, mini, false, &mut out);
            }
            Deed::Space(at) => {
                if let Some(one) = self.p.spaces.as_ref().and_then(|all| all.0.get(*at)).filter(|one| !one.off()) {
                    mood.space = Some(one.id.clone());
                    mood.said = one.label.clone();
                    out.click = one.href.is_some().then(|| format!("{}-spaces-x", self.id));
                    if let Some(tell) = self.p.onspace.clone() {
                        let id = one.id.clone();
                        out.call(move || tell(id));
                    }
                }
            }
            Deed::Mine(at) => {
                let one = self.p.user_menu.as_ref().and_then(|all| all.0.get(*at)).filter(|one| !one.off());
                out.click = one.filter(|one| one.href.is_some()).map(|_| format!("{}-user-x", self.id));
                if let Some((id, tell)) = one.map(|one| one.id.clone()).zip(self.p.onpick.clone()) {
                    out.call(move || tell(id));
                }
            }
            Deed::Typed => {
                mood.typed = poke.value.chars().take(120).collect();
                mood.mark = 0;
                mood.said = match self.asked(mood) {
                    Some(asked) => match self.found(asked).len() {
                        0 => self.say(SideWord::Nothing).to_string(),
                        count => self.count(SideWord::Found, count),
                    },
                    None => String::new(),
                };
            }
            Deed::Wipe => {
                mood.typed.clear();
                mood.said.clear();
                mood.mark = 0;
                out.focus = Some(self.find_id());
            }
            Deed::FindKey => self.find_key(mood, poke, &mut out),
            Deed::Find => {
                self.turn(mood, mini, false, &mut out);
                out.focus = Some(self.find_id());
            }
            Deed::Focused => {
                if poke.wide >= PHONE {
                    self.turn(mood, mini, false, &mut out);
                }
            }
            Deed::Escape => {
                if poke.key == "Escape" {
                    self.leave(mood, poke, &mut out);
                }
            }
            Deed::Grab => {
                if poke.button == 0 {
                    mood.pull = Some((poke.x, if mini { self.bounds().0 - SNAP - 1.0 } else { self.wide(mood) }));
                }
            }
            Deed::Drag => {
                if mood.pull.is_some() && poke.buttons == 0 {
                    mood.pull = None;
                    self.resized(mood, &mut out);
                } else {
                    self.pull(mood, mini, poke.x, &mut out);
                }
            }
            Deed::Let => {
                if mood.pull.take().is_some() {
                    self.resized(mood, &mut out);
                }
            }
            Deed::SizeKey => {
                let (low, high) = self.bounds();
                let step = if poke.shift { LEAP } else { STEP };
                let (grow, shrink) = if away { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
                let wide = self.wide(mood);
                let new = match poke.key.as_str() {
                    key if key == grow => Some(wide + step),
                    key if key == shrink => Some(wide - step),
                    "Home" => Some(low),
                    "End" => Some(high),
                    _ => None,
                };
                if poke.key == "Enter" {
                    self.turn(mood, mini, !mini, &mut out);
                } else if let Some(new) = new.filter(|_| !mini) {
                    mood.wide = Some(new.clamp(low, high).round());
                    self.resized(mood, &mut out);
                }
            }
            Deed::Usual => {
                mood.wide = None;
                mood.pull = None;
                self.resized(mood, &mut out);
            }
        }
        let after = self.save(mood, out.mini.unwrap_or(mini));
        if mood.pull.is_none() && (pulled || after != before) {
            out.keep = self.p.remember.clone().map(|name| (name, after));
        }
        out
    }
}
