pub struct Shape {
    pub name: &'static str,
    pub path: &'static str,
    pub corner: &'static str,
}

const fn shape(name: &'static str, path: &'static str, corner: &'static str) -> Shape {
    Shape { name, path, corner }
}

pub const SHAPES: [Shape; 11] = [
    shape("squircle", "M50 0C88 0 100 12 100 50S88 100 50 100 0 88 0 50 12 0 50 0Z", "[--k:.09]"),
    shape("hex", "M50 .5Q56 .5 62.1 4L83.8 16.5Q95.9 23.5 95.9 37.5L95.9 62.5Q95.9 76.500 83.8 83.5L62.1 96Q50 103 37.9 96L16.2 83.5Q4.1 76.500 4.1 62.5L4.1 37.5Q4.1 23.5 16.2 16.5L37.9 4Q44 .5 50 .5Z", "[--k:.165]"),
    shape("octagon", "M50 .6L61.5 .6Q70.5 .6 76.8 6.9L93.1 23.2Q99.4 29.5 99.4 38.5L99.4 61.5Q99.4 70.5 93.1 76.8L76.8 93.1Q70.5 99.4 61.5 99.4L38.5 99.4Q29.5 99.4 23.2 93.1L6.9 76.8Q.6 70.5 .6 61.5L.6 38.5Q.6 29.5 6.9 23.2L23.2 6.9Q29.5 .6 38.5 .6Z", "[--k:.15]"),
    shape("diamond", "M50 1Q57 1 64.1 8.1L91.9 35.9Q106 50 91.9 64.1L64.1 91.9Q50 106 35.9 91.9L8.1 64.1Q-6 50 8.1 35.9L35.9 8.1Q43 1 50 1Z", "[--k:.24]"),
    shape("flower", "M50 0A18.3 18.3 0 0 1 66.5 10.3A18.3 18.3 0 0 1 89.7 33.5A18.3 18.3 0 0 1 89.7 66.5A18.3 18.3 0 0 1 66.5 89.7A18.3 18.3 0 0 1 33.5 89.7A18.3 18.3 0 0 1 10.3 66.5A18.3 18.3 0 0 1 10.3 33.5A18.3 18.3 0 0 1 33.5 10.3A18.3 18.3 0 0 1 50 0Z", "[--k:.13]"),
    shape("clover", "M50 0A26.3 26.3 0 0 1 76.2 23.8A26.3 26.3 0 0 1 76.2 76.2A26.3 26.3 0 0 1 23.8 76.2A26.3 26.3 0 0 1 23.8 23.8A26.3 26.3 0 0 1 50 0Z", "[--k:.2]"),
    shape("shield", "M50 1C62 8 76 11 90 11Q95 11 95 16V48C95 74 76 91 50 99 24 91 5 74 5 48V16Q5 11 10 11C24 11 38 8 50 1Z", "[--k:.17]"),
    shape("heart", "M50 19C54 11 62 6 72 6 86 6 98 17 98 34 98 56 82 74 50 96 18 74 2 56 2 34 2 17 14 6 28 6 38 6 46 11 50 19Z", "[--k:.2]"),
    shape("blob", "M52 2C75 1 94 14 97 36 100 56 93 70 84 82 74 96 56 100 38 97 18 94 5 80 3 58 1 38 8 22 22 11 32 3 42 2 52 2Z", "[--k:.13]"),
    shape("arch", "M50 0A46 46 0 0 1 96 46V88Q96 100 84 100H16Q4 100 4 88V46A46 46 0 0 1 50 0Z", "[--k:.09]"),
    shape("leaf", "M50 0H88Q100 0 100 12V50A50 50 0 0 1 50 100H12Q0 100 0 88V50A50 50 0 0 1 50 0Z", "[--k:.12]"),
];

pub fn find(name: &str) -> Option<&'static Shape> {
    let name = match name.trim() {
        "hexagon" => "hex",
        "rhombus" => "diamond",
        name => name,
    };
    SHAPES.iter().find(|shape| shape.name == name)
}

pub fn track(radius: f64, stroke: f64) -> String {
    let (low, high) = (stroke / 2.0, 100.0 - stroke / 2.0);
    let radius = radius.clamp(0.0, (high - low) / 2.0);
    let n = |value: f64| crate::kit::number(value);
    format!(
        "M50 {0}H{1}A{2} {2} 0 0 1 {3} {4}V{1}A{2} {2} 0 0 1 {1} {3}H{4}A{2} {2} 0 0 1 {0} {1}V{4}A{2} {2} 0 0 1 {4} {0}Z",
        n(low), n(high - radius), n(radius), n(high), n(low + radius)
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    BottomRight,
    TopRight,
    BottomLeft,
    TopLeft,
}

impl Corner {
    pub fn read(text: &str) -> Option<Corner> {
        let text = text.trim().to_ascii_lowercase().replace([' ', '_'], "-");
        Some(match text.as_str() {
            "br" | "bottom" | "right" | "bottom-right" | "right-bottom" => Corner::BottomRight,
            "tr" | "top" | "top-right" | "right-top" => Corner::TopRight,
            "bl" | "left" | "bottom-left" | "left-bottom" => Corner::BottomLeft,
            "tl" | "top-left" | "left-top" => Corner::TopLeft,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Status,
    Badge,
    Seal,
    Count,
    Plate,
}

pub fn spot(role: Role, corner: Corner) -> &'static str {
    use Corner::{BottomLeft as Bl, BottomRight as Br, TopLeft as Tl, TopRight as Tr};
    match (role, corner) {
        (Role::Status, Br) => "[--sx:calc(1_-_var(--k))] [--sy:calc(1_-_var(--k))]",
        (Role::Status, Tr) => "[--sx:calc(1_-_var(--k))] [--sy:var(--k)]",
        (Role::Status, Bl) => "[--sx:var(--k)] [--sy:calc(1_-_var(--k))]",
        (Role::Status, Tl) => "[--sx:var(--k)] [--sy:var(--k)]",
        (Role::Badge, Br) => "[--bx:calc(1_-_var(--k))] [--by:calc(1_-_var(--k))]",
        (Role::Badge, Tr) => "[--bx:calc(1_-_var(--k))] [--by:var(--k)]",
        (Role::Badge, Bl) => "[--bx:var(--k)] [--by:calc(1_-_var(--k))]",
        (Role::Badge, Tl) => "[--bx:var(--k)] [--by:var(--k)]",
        (Role::Seal, Br) => "[--vx:calc(1_-_var(--k))] [--vy:calc(1_-_var(--k))]",
        (Role::Seal, Tr) => "[--vx:calc(1_-_var(--k))] [--vy:var(--k)]",
        (Role::Seal, Bl) => "[--vx:var(--k)] [--vy:calc(1_-_var(--k))]",
        (Role::Seal, Tl) => "[--vx:var(--k)] [--vy:var(--k)]",
        (Role::Count, Br) => "[--cx:calc(1_-_var(--k))] [--cy:calc(1_-_var(--k))]",
        (Role::Count, Tr) => "[--cx:calc(1_-_var(--k))] [--cy:var(--k)]",
        (Role::Count, Bl) => "[--cx:var(--k)] [--cy:calc(1_-_var(--k))]",
        (Role::Count, Tl) => "[--cx:var(--k)] [--cy:var(--k)]",
        (Role::Plate, Br) => "[--px:calc(1_-_var(--k))] [--py:calc(1_-_var(--k))]",
        (Role::Plate, Tr) => "[--px:calc(1_-_var(--k))] [--py:var(--k)]",
        (Role::Plate, Bl) => "[--px:var(--k)] [--py:calc(1_-_var(--k))]",
        (Role::Plate, Tl) => "[--px:var(--k)] [--py:var(--k)]",
    }
}

pub const MIDDLE: &str = "[--px:.5] [--py:.97]";

pub fn measure(role: Role) -> &'static str {
    match role {
        Role::Status => "[--s:calc(var(--u)*.2_+_3px)]",
        Role::Badge => "[--b:calc(var(--u)*.33_+_5px)]",
        Role::Seal => "[--v:calc(var(--u)*.3_+_4px)]",
        Role::Count => "[--c:calc(var(--u)*.24_+_7px)]",
        Role::Plate => "[--p:calc(var(--u)*.18_+_8px)]",
    }
}

pub fn place(role: Role) -> &'static str {
    match role {
        Role::Status => "absolute left-[calc(var(--sx)*100%)] top-[calc(var(--sy)*100%)] size-[var(--s)] -translate-x-1/2 -translate-y-1/2",
        Role::Badge => "absolute left-[calc(var(--bx)*100%)] top-[calc(var(--by)*100%)] size-[var(--b)] -translate-x-1/2 -translate-y-1/2",
        Role::Seal => "absolute left-[calc(var(--vx)*100%)] top-[calc(var(--vy)*100%)] size-[var(--v)] -translate-x-1/2 -translate-y-1/2",
        Role::Count => "absolute left-[calc(var(--cx)*100%)] top-[calc(var(--cy)*100%)] h-[var(--c)] w-[var(--cw)] -translate-x-1/2 -translate-y-1/2",
        Role::Plate => "absolute left-[calc(var(--px)*100%)] top-[calc(var(--py)*100%)] h-[var(--p)] w-[var(--pw)] -translate-x-1/2 -translate-y-1/2",
    }
}

pub fn width(role: Role, letters: usize) -> &'static str {
    match (role, letters) {
        (Role::Count, 0 | 1) => "[--cw:var(--c)]",
        (Role::Count, 2) => "[--cw:calc(var(--c)*1.45)]",
        (Role::Count, 3) => "[--cw:calc(var(--c)*1.95)]",
        (Role::Count, _) => "[--cw:calc(var(--c)*2.4)]",
        (_, 0 | 1) => "[--pw:calc(var(--p)*1.3)]",
        (_, 2) => "[--pw:calc(var(--p)*1.6)]",
        (_, 3) => "[--pw:calc(var(--p)*2.05)]",
        (_, 4) => "[--pw:calc(var(--p)*2.5)]",
        (_, 5) => "[--pw:calc(var(--p)*3)]",
        (_, _) => "[--pw:calc(var(--p)*3.5)]",
    }
}

pub const SOLO: &str = "[mask:radial-gradient(circle_at_calc(var(--sx)*100%)_calc(var(--sy)*100%),#0000_calc(var(--s)*.66),#000_calc(var(--s)*.66_+_.6px))]";
pub const CUTS: &str = "[--z:linear-gradient(#0000_0_0)] [mask:linear-gradient(#000_0_0)_exclude,var(--ms,var(--z)),var(--mb,var(--z)),var(--mv,var(--z)),var(--mc,var(--z)),var(--mp,var(--z))]";

pub fn cut(role: Role) -> &'static str {
    match role {
        Role::Status => "[--ms:radial-gradient(circle_at_calc(var(--sx)*100%_+_(1_-_2*var(--sx))*var(--e,0px))_calc(var(--sy)*100%_+_(1_-_2*var(--sy))*var(--e,0px)),#000_calc(var(--s)*.66),#0000_calc(var(--s)*.66_+_.6px))]",
        Role::Badge => "[--mb:radial-gradient(circle_at_calc(var(--bx)*100%_+_(1_-_2*var(--bx))*var(--e,0px))_calc(var(--by)*100%_+_(1_-_2*var(--by))*var(--e,0px)),#000_calc(var(--b)*.6),#0000_calc(var(--b)*.6_+_.6px))]",
        Role::Seal => "[--mv:radial-gradient(circle_at_calc(var(--vx)*100%_+_(1_-_2*var(--vx))*var(--e,0px))_calc(var(--vy)*100%_+_(1_-_2*var(--vy))*var(--e,0px)),#000_calc(var(--v)*.6),#0000_calc(var(--v)*.6_+_.6px))]",
        Role::Count => "[--cg:calc(var(--c)*.62)] [--cd:calc((var(--cw)_-_var(--c))/2)] [--cu:calc(var(--cx)*100%_+_(1_-_2*var(--cx))*var(--e,0px))] [--cv:calc(var(--cy)*100%_+_(1_-_2*var(--cy))*var(--e,0px))] [--mc:radial-gradient(circle_at_calc(var(--cu)_-_var(--cd))_var(--cv),#000_var(--cg),#0000_calc(var(--cg)_+_.6px)),radial-gradient(circle_at_calc(var(--cu)_+_var(--cd))_var(--cv),#000_var(--cg),#0000_calc(var(--cg)_+_.6px)),linear-gradient(#000_0_0)_calc(var(--cu)_+_(2*var(--cx)_-_1)*var(--cd))_calc(var(--cv)_+_(2*var(--cy)_-_1)*var(--cg))/calc(2*var(--cd))_calc(2*var(--cg))_no-repeat]",
        Role::Plate => "[--pg:calc(var(--p)*.62)] [--pd:calc((var(--pw)_-_var(--p))/2)] [--pu:calc(var(--px)*100%_+_(1_-_2*var(--px))*var(--e,0px))] [--pv:calc(var(--py)*100%_+_(1_-_2*var(--py))*var(--e,0px))] [--mp:radial-gradient(circle_at_calc(var(--pu)_-_var(--pd))_var(--pv),#000_var(--pg),#0000_calc(var(--pg)_+_.6px)),radial-gradient(circle_at_calc(var(--pu)_+_var(--pd))_var(--pv),#000_var(--pg),#0000_calc(var(--pg)_+_.6px)),linear-gradient(#000_0_0)_calc(var(--pu)_+_(2*var(--px)_-_1)*var(--pd))_calc(var(--pv)_+_(2*var(--py)_-_1)*var(--pg))/calc(2*var(--pd))_calc(2*var(--pg))_no-repeat]",
    }
}
