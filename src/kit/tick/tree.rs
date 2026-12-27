use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::Part;
use crate::kit::data::{asked, outline, too_many};
use crate::kit::entry::Tell;
use crate::kit::facts::{FactNotes, FactSlots};
use crate::kit::many::Listed;
use crate::kit::sect::Run;
use crate::kit::table::Taken;
use crate::kit::{cx, FOCUS_RING};
use crate::{Color, Maybe, Num, Strs, Variant};

mod face;
mod json;
pub mod live;
pub mod moves;
pub mod plan;
pub mod sign;
pub mod twig;
mod view;

pub use live::{Asks, Cache, Deed, Done, Kit, Mood, Poke};
pub use twig::{treedata, twig, TreeData, Twig};

pub type Moved = Rc<dyn Fn(Vec<String>, String, usize)>;
pub type Named = Rc<dyn Fn(String, String)>;
pub type Changed = Rc<dyn Fn(TreeData)>;
pub type Judged = Rc<dyn Fn(&str, &str) -> Option<String>>;
pub type Preview<N> = Rc<dyn Fn(String) -> N>;
pub type Handed = Rc<dyn Fn(String, Vec<String>)>;

pub fn mover(tell: impl Fn(Vec<String>, String, usize) + 'static) -> Moved {
    Rc::new(tell)
}

pub fn changer(tell: impl Fn(TreeData) + 'static) -> Changed {
    Rc::new(tell)
}

pub fn judge<R: Maybe>(check: impl Fn(&str, &str) -> R + 'static) -> Judged {
    Rc::new(move |name, folder| check(name, folder).maybe())
}

pub fn preview<N>(show: impl Fn(String) -> N + 'static) -> Preview<N> {
    Rc::new(show)
}

#[derive(Clone)]
pub struct Both {
    pub get: Rc<dyn Fn() -> TreeData>,
    pub set: Rc<dyn Fn(TreeData)>,
}

pub fn both(get: impl Fn() -> TreeData + 'static, set: impl Fn(TreeData) + 'static) -> Both {
    Both { get: Rc::new(get), set: Rc::new(set) }
}

pub trait TreePick {
    fn read(&self) -> Vec<String>;
    fn write(all: Vec<String>) -> Self;
}

impl TreePick for Vec<String> {
    fn read(&self) -> Vec<String> {
        self.clone()
    }
    fn write(all: Vec<String>) -> Vec<String> {
        all
    }
}

impl TreePick for String {
    fn read(&self) -> Vec<String> {
        Some(self.clone()).filter(|one| !one.is_empty()).into_iter().collect()
    }
    fn write(all: Vec<String>) -> String {
        all.into_iter().next().unwrap_or_default()
    }
}

impl TreePick for Option<String> {
    fn read(&self) -> Vec<String> {
        self.iter().cloned().collect()
    }
    fn write(all: Vec<String>) -> Option<String> {
        all.into_iter().next()
    }
}

props! {
    Tree [
        "closed", "plain",
        "lines", "org", "mind", "family", "cards", "menu", "diff", "steps", "numbered",
        "compact", "quiet", "bare", "accordion", "sticky", "striped", "sizes", "counts", "vertical", "loading",
        "neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper",
        "pick", "many", "checks", "edit", "rename", "add", "remove", "drag", "sorted", "strict", "undo", "confirm",
        "search", "toolbar", "foot", "crumbs", "double", "tall", "haptic", "sound",
    ] {
        text: String,
        label: String,
        page_size: Num,
        empty: String,
        item_class: String,
        items: TreeData,
        paths: Strs,
        json: String,
        data: Both,
        title: String,
        layout: String,
        arrow: String,
        guides: String,
        depth: Num,
        current: String,
        git: FactNotes,
        badges: FactNotes,
        notes: FactNotes,
        put: FactSlots<N>,
        tools: N,
        footer: N,
        preview: Preview<N>,
        value: Strs,
        chosen: Taken,
        checked: Taken,
        opened: Taken,
        find: Taken,
        height: Num,
        name: String,
        remember: String,
        actions: Strs,
        kinds: FactNotes,
        loading: bool,
        error: String,
        check: Judged,
        onselect: Listed,
        oncheck: Listed,
        onopen: Tell,
        onmove: Moved,
        onrename: Named,
        onadd: Named,
        ondelete: Listed,
        onchange: Changed,
        onaction: Handed,
        onretry: Run,
    }
}

pub(super) const LAYOUTS: [&str; 9] = ["lines", "org", "mind", "family", "cards", "menu", "diff", "steps", "outline"];
pub(super) const SKINS: [&str; 9] = ["neon", "aurora", "clay", "crystal", "holo", "terminal", "sketch", "metal", "paper"];

const ROW: &str = "flex w-full min-w-0 items-center gap-1.5 rounded-lg px-1.5 text-left text-stone-700 transition hover:bg-stone-900/[0.05] hover:text-stone-950 dark:text-stone-300 dark:hover:bg-white/[0.06] dark:hover:text-white";
pub const DETAILS: &str = "group/branch [interpolate-size:allow-keywords] [&::details-content]:h-0 [&::details-content]:overflow-clip [&::details-content]:transition-[height,content-visibility] [&::details-content]:duration-200 [&::details-content]:ease-out [&::details-content]:[transition-behavior:allow-discrete] [&[open]::details-content]:h-auto motion-reduce:[&::details-content]:transition-none [&[open]>summary_[data-chev]]:rotate-90 [&[open]>summary_[data-closed]]:hidden [&:not([open])>summary_[data-opened]]:hidden";
const LEAF_FAR: &str = "min-w-0 [content-visibility:auto] [contain-intrinsic-block-size:auto_1.75rem]";

#[derive(Debug, Default)]
pub struct Branches {
    open: HashSet<String>,
    pages: HashMap<String, usize>,
}

impl Branches {
    pub fn flip(&mut self, key: &str) {
        if !self.open.remove(key) {
            self.open.insert(key.to_string());
        }
    }

    pub fn more(&mut self, key: &str) {
        *self.pages.entry(key.to_string()).or_insert(1) += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sprout {
    Leaf,
    Folder,
    Branch(bool),
    More,
}

#[derive(Clone, Debug)]
pub struct TreeRow {
    pub depth: usize,
    pub label: String,
    pub key: String,
    pub kind: Sprout,
    pub place: Option<(usize, usize)>,
}

pub fn whole_tree(items: Vec<(usize, String)>) -> Vec<TreeRow> {
    let folders: Vec<bool> = (0..items.len()).map(|at| items.get(at + 1).is_some_and(|next| next.0 > items[at].0)).collect();
    let rows = items.into_iter().zip(folders);
    rows.map(|((depth, label), folder)| TreeRow { depth, label, key: String::new(), kind: if folder { Sprout::Folder } else { Sprout::Leaf }, place: None }).collect()
}

pub fn open_branches(items: &[(usize, String)], size: usize, now: &Branches) -> Vec<TreeRow> {
    let mut ends = vec![items.len(); items.len()];
    let mut above: Vec<usize> = Vec::new();
    for (at, (depth, _)) in items.iter().enumerate() {
        while above.last().is_some_and(|last| items[*last].0 >= *depth) {
            ends[above.pop().unwrap_or_default()] = at;
        }
        above.push(at);
    }
    let mut rows = Vec::new();
    draw_branch(items, &ends, (0, items.len()), "", size, now, &mut rows);
    rows
}

fn draw_branch(items: &[(usize, String)], ends: &[usize], (from, to): (usize, usize), parent: &str, size: usize, now: &Branches, rows: &mut Vec<TreeRow>) {
    let children: Vec<usize> = std::iter::successors(Some(from).filter(|at| *at < to), |at| Some(ends[*at]).filter(|next| *next < to)).collect();
    let shown = size.saturating_mul(now.pages.get(parent).copied().unwrap_or(1)).min(children.len());
    let mut same: HashMap<&str, usize> = HashMap::new();
    for (place, at) in children.iter().copied().take(shown).enumerate() {
        let (depth, label) = &items[at];
        let twin = same.entry(label).or_default();
        *twin += 1;
        let key = format!("{parent}\n{label}\n{twin}");
        let inside = (at + 1, ends[at]);
        let folder = inside.0 < inside.1;
        let open = folder && now.open.contains(&key);
        let kind = if folder { Sprout::Branch(open) } else { Sprout::Leaf };
        rows.push(TreeRow { depth: *depth, label: label.clone(), key: key.clone(), kind, place: Some((place + 1, children.len())) });
        if open {
            draw_branch(items, ends, inside, &key, size, now, rows);
        }
    }
    if let Some(next) = children.get(shown) {
        let left = children.len() - shown;
        let label = format!("Show {} more of {left}", size.min(left));
        rows.push(TreeRow { depth: items[*next].0, label, key: parent.to_string(), kind: Sprout::More, place: None });
    }
}

macro_rules! bare {
    ($from:ident: $($field:ident)*) => {
        Tree { look: $from.look, kids: Vec::new(), put: None, tools: None, footer: None, preview: None, $($field: $from.$field,)* }
    };
}

pub struct Extra<N> {
    pub kids: Vec<N>,
    pub puts: Vec<(String, N)>,
    pub tools: Option<N>,
    pub footer: Option<N>,
    pub preview: Option<Preview<N>>,
}

impl<N> Tree<N> {
    pub(super) fn split(mut self) -> (Tree<()>, Extra<N>) {
        let extra = Extra {
            kids: std::mem::take(&mut self.kids),
            puts: self.put.take().unwrap_or_default().0,
            tools: self.tools.take(),
            footer: self.footer.take(),
            preview: self.preview.take(),
        };
        let bare = bare!(self: text label page_size empty item_class items paths json data title layout arrow guides depth current git badges notes value chosen checked opened find height name
            remember actions kinds loading error check onselect oncheck onopen onmove onrename onadd ondelete onchange onaction onretry);
        (bare, extra)
    }

    pub fn is_plain(&self) -> bool {
        let look = &self.look;
        look.variant.is_none()
            && look.words.iter().all(|word| ["closed", "plain"].contains(word))
            && [&self.json, &self.title, &self.layout, &self.arrow, &self.guides, &self.current, &self.error].into_iter().all(Option::is_none)
            && [&self.git, &self.badges, &self.notes].into_iter().all(Option::is_none)
            && self.items.is_none()
            && self.paths.is_none()
            && self.data.is_none()
            && self.depth.is_none()
            && self.put.is_none()
            && self.tools.is_none()
            && self.footer.is_none()
            && self.loading.is_none()
    }

    pub fn asked(&self) -> Option<usize> {
        asked(self.page_size)
    }

    pub fn leaf_class(&self, total: usize) -> Option<&'static str> {
        too_many(self.page_size, total).then_some(LEAF_FAR)
    }

    pub fn sample_classes(&self) -> String {
        let row = self.row_classes(true);
        let leaf = self.row_classes(false);
        cx(&[&row, &leaf, self.group_class(), self.folder_tone(), "inline-block size-4 inline-flex shrink-0 text-stone-500 dark:text-stone-400 min-w-0 truncate rotate-90"])
    }

    pub fn root_class(&self) -> String {
        self.look.finish("w-full min-w-0 select-none")
    }

    pub fn row_classes(&self, folder: bool) -> String {
        let size = self.look.pick(["py-0.5 text-xs [&_svg]:size-3.5", "py-0.5 text-[0.8rem] [&_svg]:size-4", "py-1 text-sm [&_svg]:size-4", "py-1.5 text-[0.95rem] [&_svg]:size-[1.125rem]", "py-2 text-base [&_svg]:size-5"]);
        let kind = if folder {
            cx(&["cursor-pointer list-none font-medium [&::-webkit-details-marker]:hidden", FOCUS_RING, self.look.tone_or(Color::Primary).focus])
        } else {
            "cursor-default".to_string()
        };
        crate::tw(&cx(&[ROW, size, &kind]), self.item_class.as_deref())
    }

    pub fn group_class(&self) -> &'static str {
        if self.look.has("plain") {
            "pl-5"
        } else {
            "ml-[0.95rem] border-l border-stone-900/10 pl-2 transition-colors duration-150 hover:border-stone-900/25 dark:border-white/10 dark:hover:border-white/25"
        }
    }

    pub fn folder_tone(&self) -> &'static str {
        self.look.tone_or(Color::Primary).text
    }
}

impl Tree<()> {
    pub(super) fn has(&self, word: &str) -> bool {
        self.look.has(word)
    }

    pub(super) fn wait(&self) -> bool {
        self.loading.unwrap_or_else(|| self.has("loading"))
    }

    pub(super) fn lay(&self) -> &'static str {
        let named = self.layout.as_deref().and_then(|name| LAYOUTS.into_iter().find(|known| *known == name.trim()));
        let said = || LAYOUTS.into_iter().find(|name| self.has(if *name == "outline" { "numbered" } else { name }));
        named.or_else(said).unwrap_or(if self.json.is_some() { "json" } else { "files" })
    }

    pub(super) fn skin(&self) -> Option<&'static str> {
        SKINS.into_iter().find(|name| self.has(name))
    }

    pub(super) fn paint(&self) -> Option<&'static str> {
        match self.look.variant {
            Some(Variant::Ghost | Variant::Link) | None => None,
            Some(variant) => Some(variant.name()),
        }
    }

    pub(super) fn given(&self) -> Result<TreeData, String> {
        if let Some(items) = &self.items {
            return Ok(items.clone());
        }
        if let Some(json) = &self.json {
            return TreeData::json(json);
        }
        Ok(match &self.paths {
            Some(paths) => TreeData::paths(paths.iter()),
            None => TreeData::from(self.text.as_deref().unwrap_or_default()),
        })
    }

    pub(super) fn marked(&self, data: TreeData) -> TreeData {
        if [&self.git, &self.badges, &self.notes].into_iter().all(Option::is_none) {
            return data;
        }
        let pairs = |notes: &Option<FactNotes>| notes.as_ref().map(|notes| notes.0.iter().cloned().collect::<HashMap<String, String>>()).unwrap_or_default();
        let (git, badges, notes) = (pairs(&self.git), pairs(&self.badges), pairs(&self.notes));
        let mut leaves = data.leaves().to_vec();
        for leaf in &mut leaves {
            let (git, badge, note) = (git.get(&*leaf.id), badges.get(&*leaf.id), notes.get(&*leaf.id));
            if git.is_none() && badge.is_none() && note.is_none() {
                continue;
            }
            let mut new = (*leaf.twig).clone();
            if let Some(mark) = git {
                new = new.git(mark);
            }
            if let Some(text) = badge {
                new = new.badge(text);
            }
            if let Some(text) = note {
                new = new.note(text);
            }
            leaf.twig = Rc::new(new);
        }
        TreeData::build(leaves)
    }
}

pub fn lines_of<N>(p: &Tree<N>) -> Vec<(usize, String)> {
    outline(p.text.as_deref().unwrap_or(""))
}

pub fn light<N>(p: Tree<N>, site: &str) -> Part<N> {
    let (p, extra) = p.split();
    view::light(&p, extra, site)
}

#[macro_export]
macro_rules! tree {
    (@view $p:ident $a:tt [] [$($o:tt)*]) => { $crate::__weigh_tree!([$($o)*] $p $a) };
    (@view $p:ident $a:tt [$b:expr] [$($o:tt)*]) => {{
        let __bound = $b;
        $p.chosen = ::core::option::Option::Some($crate::kit::table::taken(move || $crate::kit::tree::TreePick::read(&__bound.get()), move |__new| __bound.set($crate::kit::tree::TreePick::write(__new))));
        $crate::__tree_rich!($p $a)
    }};
    ($text:literal $(, $($t:tt)*)?) => { $crate::__go!(@start tree Tree; text: $text $(, $($t)*)?) };
    ($k:ident : $($t:tt)*) => { $crate::__go!(@start tree Tree; $k: $($t)*) };
    ($text:expr $(, $($t:tt)*)?) => { $crate::__go!(@start tree Tree; text: $text $(, $($t)*)?) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_tree {
    ([] $p:ident $a:tt) => { $crate::__tree_light!($p $a) };
    ([(pick) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(many) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(checks) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(edit) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(rename) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(add) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(remove) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(drag) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(sorted) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(search) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(toolbar) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(foot) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(crumbs) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([(tall) $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([data $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([checked $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([opened $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([find $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([height $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([preview $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([value $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([name $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([remember $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([actions $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([kinds $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([onselect $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([oncheck $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([onopen $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([onmove $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([onrename $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([onadd $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([ondelete $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([onchange $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([onaction $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([onretry $($o:tt)*] $($n:tt)*) => { $crate::__tree_rich!($($n)*) };
    ([$x:tt $($o:tt)*] $($n:tt)*) => { $crate::__weigh_tree!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tree_light {
    ($p:ident [$($a:tt)*]) => {
        if $p.is_plain() {
            $crate::__tree_plain!($p [$($a)*])
        } else {
            fn __node(part: $crate::kit::tick::Part<Node>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
                let __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
                let __mine = part.main.then(|| ::std::mem::take(own));
                let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                    $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                    $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                    $crate::kit::tick::Kid::Own(__own) => __own,
                    $crate::kit::tick::Kid::Part(__part) => __node(__part, own),
                }).collect();
                let __made = Node::element(part.tag, __attrs, __kids);
                match __mine {
                    ::core::option::Option::Some(__mine) => $crate::__pk_merge!(__made, __mine),
                    ::core::option::Option::None => __made,
                }
            }
            let (mut __own, _) = $crate::__pk_split!([$($a)*], ["-"]);
            __node($crate::kit::tree::light($p, ::core::concat!(::core::line!(), ":", ::core::column!())), &mut __own)
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tree_plain {
    ($p:ident [$($a:tt)*]) => {{
        let __items = $crate::kit::tree::lines_of(&$p);
        let __branches = $p.asked().map(|__size| (__size, state($crate::kit::tree::Branches::default())));
        let __leaf_far = $p.leaf_class(__items.len());
        let __rows = match __branches {
            ::core::option::Option::Some((__size, __now)) if __items.len() > __size => __now.with(|__now| $crate::kit::tree::open_branches(&__items, __size, __now)),
            _ => $crate::kit::tree::whole_tree(__items),
        };
        let __open = !$p.look.has("closed");
        let __leaf_class = $p.row_classes(false);
        let __folder_class = $p.row_classes(true);
        let __group_class = $p.group_class();
        let __tone = $crate::kit::cx(&["inline-flex shrink-0", $p.folder_tone()]);
        let __close = |__row: $crate::kit::tree::TreeRow, kids: ::std::vec::Vec<Node>| -> Node {
            let (label, __key) = (__row.label, __row.key);
            let (__place, __count) = (__row.place.map(|__place| __place.0), __row.place.map(|__place| __place.1));
            match __row.kind {
                $crate::kit::tree::Sprout::Leaf => li![class: __leaf_far, aria-setsize: __count, aria-posinset: __place, div![class: __leaf_class.clone(),
                    span![class: "inline-block size-4 shrink-0", aria-hidden: "true"],
                    span![class: "inline-flex shrink-0 text-stone-500 dark:text-stone-400", aria-hidden: "true", markup($crate::kit::tree::sign::quiet(&label))],
                    span![class: "min-w-0 truncate", label],
                ]],
                $crate::kit::tree::Sprout::Branch(__shown) => li![aria-setsize: __count, aria-posinset: __place,
                    button![class: __folder_class.clone(), "type": "button", aria-expanded: __shown.to_string(),
                        onclick: move || if let ::core::option::Option::Some((_, __now)) = __branches { __now.update(|__now| __now.flip(&__key)) },
                        span![class: if __shown { "inline-flex shrink-0 text-stone-400 transition-transform duration-150 rotate-90" } else { "inline-flex shrink-0 text-stone-400 transition-transform duration-150" }, aria-hidden: "true", markup($crate::icons::chevron_right().to_string())],
                        span![class: __tone.clone(), aria-hidden: "true", markup(if __shown { $crate::icons::folder_open().to_string() } else { $crate::icons::folder().to_string() })],
                        span![class: "min-w-0 truncate", label],
                    ],
                    __shown.then(|| ul![class: __group_class, role: "group", kids]),
                ],
                $crate::kit::tree::Sprout::More => li![button![class: __folder_class.clone(), "type": "button",
                    onclick: move || if let ::core::option::Option::Some((_, __now)) = __branches { __now.update(|__now| __now.more(&__key)) },
                    span![class: "inline-block size-4 shrink-0", aria-hidden: "true"],
                    span![class: "min-w-0 truncate", label],
                ]],
                $crate::kit::tree::Sprout::Folder => li![details![class: $crate::kit::tree::DETAILS, open: __open,
                    summary![class: __folder_class.clone(),
                        span![class: "inline-flex shrink-0 text-stone-400 transition-transform duration-150", data-chev: "true", aria-hidden: "true", markup($crate::icons::chevron_right().to_string())],
                        span![class: __tone.clone(), data-closed: "true", aria-hidden: "true", markup($crate::icons::folder().to_string())],
                        span![class: __tone.clone(), data-opened: "true", aria-hidden: "true", markup($crate::icons::folder_open().to_string())],
                        span![class: "min-w-0 truncate", label],
                    ],
                    ul![class: __group_class, role: "group", kids],
                ]],
            }
        };
        let mut __roots: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        let mut __stack: ::std::vec::Vec<($crate::kit::tree::TreeRow, ::std::vec::Vec<Node>)> = ::std::vec::Vec::new();
        for __row in __rows.into_iter().map(::core::option::Option::Some).chain([::core::option::Option::None]) {
            let __depth = __row.as_ref().map_or(0, |__row| __row.depth);
            while __stack.len() > __depth {
                let ::core::option::Option::Some((__done, kids)) = __stack.pop() else { break };
                let __node = __close(__done, kids);
                __stack.last_mut().map_or(&mut __roots, |(_, __kids)| __kids).push(__node);
            }
            __stack.extend(__row.map(|__row| (__row, ::std::vec::Vec::new())));
        }
        let __sample = __branches.map(|_| li![hidden: true, aria-hidden: "true", span![class: $p.sample_classes()]]);
        let __none = $p.empty.take().filter(|_| __roots.is_empty() && $p.kids.is_empty()).map(|__text| li![class: $crate::kit::MUTED, __text]);
        ul![class: $p.root_class(), id: $p.look.id.take(), aria-label: $p.label.take(), $($a)* __roots, ::std::mem::take(&mut $p.kids), __none, __sample]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tree_rich {
    ($p:ident [$($a:tt)*]) => {{
        struct __Run {
            kit: $crate::kit::tree::Kit,
            mood: State<$crate::kit::tree::Mood>,
        }
        fn __go(run: &::std::rc::Rc<__Run>, deed: &$crate::kit::tree::Deed, poke: &$crate::kit::tree::Poke) {
            let __before = run.mood.get();
            let mut __mood = __before.clone();
            let __done = run.kit.act(&mut __mood, deed, poke);
            if __mood != __before {
                run.mood.set(__mood);
            }
            if let ::core::option::Option::Some(__tone) = __done.tone {
                if run.kit.p.look.has("haptic") {
                    vibrate::pulse(12);
                }
                if run.kit.p.look.has("sound") {
                    audio::play(&audio::Tone { frequency: __tone, milliseconds: 45, volume: 0.08, ..::core::default::Default::default() });
                }
            }
            for __call in __done.calls {
                __call();
            }
            for __ask in __done.asks {
                match __ask {
                    $crate::kit::tree::Asks::Copy(__text) => clipboard::write(&__text),
                    $crate::kit::tree::Asks::Focus(__id) => {
                        timer::after(0, move || page::focus(&__id));
                    }
                    $crate::kit::tree::Asks::Select(__id) => {
                        timer::after(0, move || page::select(&__id));
                    }
                    $crate::kit::tree::Asks::Roll(__by) => {
                        let __now = window::scroll();
                        page::scroll_to(__now.x, __now.y + __by, page::Scroll::Instant);
                    }
                }
            }
            for (__wait, __next) in __done.later {
                let __later = ::std::rc::Rc::clone(run);
                timer::after(__wait, move || {
                    let __view = window::size();
                    let __scrolled = window::scroll();
                    __go(&__later, &__next, &$crate::kit::tree::Poke { view: __view.height, page: (0.0, __scrolled.y), ..::core::default::Default::default() });
                });
            }
        }
        fn __node(part: $crate::kit::tick::Part<Node>, run: &::std::rc::Rc<__Run>, own: &mut ::std::vec::Vec<::otttter::Attr>) -> Node {
            let mut __attrs: ::std::vec::Vec<::otttter::Attr> = part.attrs.into_iter().map(|(__name, __value)| ::otttter::Attr { name: __name, value: ::otttter::Value::Text(__value) }).collect();
            for (__event, __act) in part.acts {
                let $crate::kit::tick::Act::Tree(__deed) = __act else { continue };
                let __mine = ::std::rc::Rc::clone(run);
                __attrs.push(::otttter::Attr { name: __event, value: ::otttter::Value::Handler(::otttter::EventHandler::new(move |__e: ::otttter::Event| {
                    __go(&__mine, &__deed, &$crate::kit::tree::Poke {
                        key: __e.key, value: __e.value, shift: __e.shift, alt: __e.alt, command: __e.ctrl || __e.meta, button: __e.button, buttons: __e.buttons,
                        page: (__e.page_x, __e.page_y), at: (__e.x, __e.y), inner: __e.offset_y, scroll: __e.scroll_top, finger: __e.pointer_type == "touch" || __e.pointer_type == "pen", view: window::size().height,
                    });
                })) });
            }
            let __mine = part.main.then(|| ::std::mem::take(own));
            let __kids: ::std::vec::Vec<Node> = part.kids.into_iter().map(|__kid| match __kid {
                $crate::kit::tick::Kid::Text(__text) => Node::from(__text),
                $crate::kit::tick::Kid::Draw(__svg) => markup(__svg),
                $crate::kit::tick::Kid::Own(__own) => __own,
                $crate::kit::tick::Kid::Part(__part) => __node(__part, run, own),
            }).collect();
            let mut __made = Node::element(part.tag, __attrs, __kids);
            if let ::core::option::Option::Some(__mine) = __mine {
                __made = $crate::__pk_merge!(__made, __mine);
            }
            match part.key {
                ::core::option::Option::Some(__key) => ::otttter::keyed(__key, __made),
                ::core::option::Option::None => __made,
            }
        }
        fn __draw(p: $crate::kit::Tree<Node>, mut own: ::std::vec::Vec<::otttter::Attr>) -> Node {
            let __uid = uid();
            let __mood: State<$crate::kit::tree::Mood> = state($crate::kit::tree::Mood::default());
            let __cache: ::otttter::Keep<$crate::kit::tree::Cache> = keep(::core::default::Default::default());
            let __told = keep(false);
            let (__kit, __extra) = $crate::kit::tree::Kit::new(p, &__uid, __cache.get());
            let __now = __mood.get();
            let __part = __kit.draw(&__now, __extra);
            let (__name, __saved) = (__kit.p.remember.clone(), __kit.save(&__now));
            let __run = ::std::rc::Rc::new(__Run { kit: __kit, mood: __mood });
            let __mine = ::std::rc::Rc::clone(&__run);
            effect((__name.clone(), __saved.clone()), move || {
                if !__told.get() {
                    __told.set(true);
                    let __text = __name.as_deref().and_then(storage::local::get);
                    __go(&__mine, &$crate::kit::tree::Deed::Wake(window::matches("(pointer: coarse)"), __text), &::core::default::Default::default());
                } else if let ::core::option::Option::Some(__name) = __name {
                    storage::local::set(&__name, &__saved);
                }
            });
            __node(__part, &__run, &mut own)
        }
        let (__own, _) = $crate::__pk_split!([$($a)*], ["-"]);
        __draw($p, __own)
    }};
}
