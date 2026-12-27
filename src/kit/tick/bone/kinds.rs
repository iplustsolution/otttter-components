pub struct Kind {
    pub name: &'static str,
    pub framed: bool,
    pub shape: &'static str,
}

const fn bare(name: &'static str, shape: &'static str) -> Kind {
    Kind { name, framed: false, shape }
}

const fn framed(name: &'static str, shape: &'static str) -> Kind {
    Kind { name, framed: true, shape }
}

pub const KINDS: [Kind; 71] = [
    bare("text", "line*3"),
    bare("paragraph", "line*5"),
    bare("heading", "title:62 | line:88"),
    bare("article", "badge | title*2 | avatar:sm+2 | image/16:9 | line*4 | line*3"),
    bare("circle", "avatar"),
    bare("row", "avatar+2"),
    bare("avatar", "avatar"),
    bare("avatars", "stack"),
    bare("image", "image"),
    bare("badge", "badge"),
    bare("button", "btn"),
    bare("field", "field"),
    bare("form", "[field:grow field:grow] | field | notes | [check:46 btn:end]"),
    framed("card", "image/16:9 | [title:72 | line*2] | [avatar:sm small:34]"),
    framed("product", "image/1:1 | [small:34 | line:82 | stars] | [number:34 btn:sm:end]"),
    bare("profile", "image/4:1 | [avatar:xl btn:end btn:sm] | [title:42 | small:28] | line*2 | [small:16 small:18 small:14]"),
    bare("user", "avatar+2"),
    framed("stat", "[small:46 tile:sm:end] | [number:52 | small:64]"),
    bare("stats", "{small:52 | [number:62 | small:74]}*4/4"),
    framed("chart", "[[title:64 | small:42]:grow tab:sm tab:sm] | bars"),
    framed("bars", "[[title:64 | small:42]:grow tab:sm tab:sm] | bars"),
    framed("area", "[[small:30 | number:34]:grow badge] | wave"),
    framed("donut", "title:44 | [donut [[dot small:60]*4]]"),
    bare("table", "table"),
    bare("list", "[avatar+2:grow btn:sm]*5"),
    framed("post", "[avatar+2:grow icon] | line*3 | image/16:9 | hr | [btn:grow btn:grow btn:grow]"),
    bare("feed", "post*3"),
    bare("comment", "[avatar:sm:top [[small:24 small:12] | line*2 | [small:9 small:9]]:grow:tight]"),
    bare("comments", "comment*3"),
    bare("chat", "[avatar:sm bubble:54] | mine:38 | [avatar:sm bubble:72+1] | mine:58+1 | [avatar:sm bubble:30]"),
    bare("message", "[avatar:sm bubble:62+1]"),
    bare("mail", "[check avatar:sm [[line:32 small:12:end] | line:64 | small:92]:grow:tight]*5"),
    framed("calendar", "[title:34 icon:end icon] | small:40*7/7 | day*35/7"),
    bare("kanban", "[[dot line:42 badge:sm:end] | {line:92 | line:58 | [badge:sm avatar:xs:end]}*3]*3/3"),
    bare("gallery", "image/1:1*8/4:tight"),
    bare("masonry", "[[image/3:4 | image/1:1] [image/1:1 | image/3:4] [image/4:5 | image/8:9]]/3:tight"),
    bare("video", "video/16:9 | [avatar:sm:top [line:94 | small:52]:grow]"),
    framed("player", "video/16:9 | bar:100 | [play small:12 icon:end icon icon]"),
    framed("song", "[tile:xl [line:52 | small:34 | voice]:grow play]"),
    bare("map", "map/16:9"),
    bare("sidebar", "[logo line:46] | input | [icon line:62]*5 | small:30 | [icon line:52]*3 | hr | avatar:sm+2"),
    bare("navbar", "[logo line:12 fill tab tab tab fill btn:sm avatar:sm]"),
    bare("tabs", "[tab tab tab tab] | hr | line*4"),
    bare("dashboard", "[title:32 btn:sm:end] | stats | [{[title:36 tab:end] | wave} {title:52 | donut:center}]/2 | table"),
    framed("code", "[dot dot dot] | code"),
    framed("terminal", "[dot dot dot] | code"),
    framed("invoice", "[[logo | small:44]:grow:tight [title:70:end | small:44:end]:grow] | [[small:22 | line*2]:grow [small:22 | line*2]:grow] | hr | [line:46 small:10:end small:14]*3 | hr | [small:18:end small:16] | [line:18:end number:22]"),
    bare("checkout", "[[title:38 | field | [field:grow field:grow] | field | btn:wide]:grow {title:46 | [tile:lg [line:72 | small:38]:grow small:16]*2 | hr | [small:24 small:16:end] | [line:22 number:26:end]}:grow]/2"),
    bare("pricing", "{line:38 | number:58 | small:84 | btn:wide | [check:78]*5}*3/3"),
    framed("testimonial", "stars | line*3 | avatar:sm+2"),
    bare("timeline", "[dot:top [[line:38 small:14:end] | small:88 | small:64]:grow:tight]*4"),
    bare("tree", "[icon line:34] | [gap icon line:42]*3 | [gap gap icon line:36]*2 | [icon line:28]*2"),
    bare("settings", "title:30 | [[line:36 | small:72]:grow switch]*4"),
    framed("file", "[tile:lg [line:58 | small:30]:grow icon]"),
    bare("files", "file*4"),
    bare("search", "input | [icon [line:52 | small:78]:grow key]*5"),
    bare("hero", "badge:center | title:78:lg:center | title:52:lg:center | line:64:center | line:46:center | [btn:lg btn:lg]:center | image/21:9"),
    bare("story", "[avatar:xl:center |small:70:center]*6/6:tight"),
    bare("reel", "video/9:16"),
    framed("banner", "[icon [line:70]:grow btn:sm icon]"),
    framed("toast", "[tile:sm [line:52 | small:80]:grow icon]"),
    framed("menu", "[icon line:58 key:end]*3 | hr | [icon line:44 key:end]*2"),
    framed("dialog", "title:48 | line*2 | field | [btn:end btn]"),
    framed("event", "[tile:xl [line:64 | small:44]:grow] | image/16:9 | [stack btn:sm:end]"),
    bare("steps", "[avatar:sm small:12 bar:grow avatar:sm small:12 bar:grow avatar:sm small:12]"),
    bare("faq", "[[line:62 icon:end] | hr]*5"),
    bare("team", "{avatar:xl:center | line:58:center | small:42:center}*4/4"),
    framed("ticket", "[[small:30 | title:64]:grow icon [small:30 | title:64]:grow] | hr | [[small:50 | line:70]:grow [small:50 | line:70]:grow [small:50 | line:70]:grow qr]"),
    bare("answer", "[icon small:18] | line*4 | code | line*2"),
    bare("job", "{[logo [line:56 | small:34]:grow btn:sm] | [badge badge badge]}*3"),
    bare("page", "navbar | hero | {tile | line:58 | small:92 | small:70}*3/3"),
];

pub fn find(name: &str) -> Option<&'static Kind> {
    let name = name.trim().to_ascii_lowercase();
    KINDS.iter().find(|kind| kind.name == name)
}
