use std::f64::consts::PI;

use crate::kit::tick::{part, Part};

const TAGS: [&str; 6] = ["g", "path", "rect", "circle", "text", "svg"];
const NAMES: [&str; 16] = ["class", "d", "x", "y", "width", "height", "rx", "cx", "cy", "r", "transform", "pathLength", "clip-path", "font-size", "viewBox", "aria-hidden"];

pub const SCENES: [&str; 12] = ["speed", "secure", "globe", "graph", "sync", "edge", "ai", "code", "team", "deploy", "search", "notify"];

const LAND: [(i32, &[(i32, i32)]); 18] = [
    (70, &[(-162, -141), (-135, -70), (-54, -23), (20, 30), (67, 180)]),
    (63, &[(-165, -93), (-77, -66), (-50, -42), (-23, -15), (6, 30), (31, 180)]),
    (56, &[(-133, -88), (-78, -60), (-6, -2), (8, 14), (20, 138), (156, 163)]),
    (49, &[(-125, -55), (0, 142)]),
    (42, &[(-124, -71), (-8, 3), (12, 26), (32, 48), (52, 132), (140, 145)]),
    (35, &[(-120, -77), (-5, 10), (36, 128), (134, 140)]),
    (28, &[(-114, -97), (-83, -80), (-12, 34), (35, 122)]),
    (21, &[(-105, -97), (-91, -87), (-80, -75), (-17, 58), (70, 110)]),
    (14, &[(-92, -84), (-17, 50), (74, 80), (98, 108), (120, 124)]),
    (7, &[(-82, -58), (-12, 48), (79, 82), (98, 102), (117, 126)]),
    (0, &[(-80, -50), (9, 43), (99, 104), (109, 124)]),
    (-7, &[(-79, -36), (12, 39), (105, 114), (138, 147)]),
    (-14, &[(-76, -39), (13, 40), (45, 50), (126, 136), (142, 145)]),
    (-21, &[(-70, -41), (14, 35), (44, 48), (115, 149)]),
    (-28, &[(-71, -49), (15, 32), (114, 153)]),
    (-35, &[(-72, -57), (18, 25), (116, 120), (136, 150), (172, 175)]),
    (-42, &[(-74, -64), (145, 148), (171, 174)]),
    (-49, &[(-75, -67)]),
];
const BOLT: &str = "M2-13L-9 3h8l-3 10L9-4H1z";
const CHECK: &str = "M-7 0l5 5L8-6";
const SPARK: &str = "M0-15C1.6-5 5-1.6 15 0 5 1.6 1.6 5 0 15-1.6 5-5 1.6-15 0-5-1.6-1.6-5 0-15z";
const SHIELD: &str = "M200 40L262 62V112C262 156 236 184 200 200 164 184 138 156 138 112V62z";
const HALF: &str = "M200 40L262 62V112C262 156 236 184 200 200z";
const CURVE: &str = "M84 172C104 172 108 146 128 148S158 164 176 142 204 118 224 122 256 100 272 88 300 78 316 66";

fn comet(path: &str, late: usize, class: &str) -> String {
    format!("<path class=\"ln\" d=\"{path}\"/><path class=\"cm {class} d{late}\" pathLength=\"100\" d=\"{path}\"/><path class=\"cm hd {class} d{late}\" pathLength=\"100\" d=\"{path}\"/>")
}

fn gem(x: i32, y: i32, size: i32, inner: &str) -> String {
    let (left, top, round) = (x - size / 2, y - size / 2, size * 27 / 100);
    let clip = format!("inset({top}px {}px {}px {left}px round {round}px) view-box", 400 - left - size, 240 - top - size);
    format!(
        "<g class=\"gem\"><rect class=\"fa glow\" x=\"{left}\" y=\"{}\" width=\"{size}\" height=\"{size}\" rx=\"{round}\"/><rect class=\"fa\" x=\"{left}\" y=\"{top}\" width=\"{size}\" height=\"{size}\" rx=\"{round}\"/>\
<g clip-path=\"{clip}\"><circle class=\"fb soft\" cx=\"{}\" cy=\"{}\" r=\"{}\"/><circle class=\"fw soft lit\" cx=\"{}\" cy=\"{}\" r=\"{}\"/></g>\
<rect class=\"edge\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"/><g transform=\"translate({x} {y})\"><g class=\"on\">{inner}</g></g></g>",
        top + size / 6,
        left + size,
        top + size,
        size * 6 / 10,
        left + size / 5,
        top,
        size * 4 / 10,
        f64::from(left) + 0.75,
        f64::from(top) + 0.75,
        f64::from(size) - 1.5,
        f64::from(size) - 1.5,
        round - 1,
    )
}

fn panel(x: i32, y: i32, wide: i32, tall: i32, round: i32) -> String {
    format!("<rect class=\"pan\" x=\"{x}\" y=\"{y}\" width=\"{wide}\" height=\"{tall}\" rx=\"{round}\"/>")
}

fn bar(x: i32, y: i32, wide: i32, class: &str) -> String {
    format!("<rect class=\"{class}\" x=\"{x}\" y=\"{y}\" width=\"{wide}\" height=\"6\" rx=\"3\"/>")
}

fn round(x: f64, y: f64, r: f64, class: &str) -> String {
    format!("<circle class=\"{class}\" cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r}\"/>")
}

fn text(x: i32, y: i32, size: i32, class: &str, words: &str) -> String {
    format!("<text class=\"{class}\" x=\"{x}\" y=\"{y}\" font-size=\"{size}\">{words}</text>")
}

fn speed() -> String {
    let mut out = String::new();
    for (at, (y, late)) in [(30, 1), (62, 4), (94, 2), (128, 6), (164, 3), (196, 5), (222, 7)].into_iter().enumerate() {
        let class = if at % 2 == 0 { "far" } else { "" };
        out += &format!("<path class=\"ln thin\" d=\"M-300 {y}H700\"/><path class=\"streak {class} d{late}\" pathLength=\"100\" d=\"M-300 {y}H700\"/>");
    }
    out += "<circle class=\"fp disc\" cx=\"200\" cy=\"138\" r=\"98\"/><circle class=\"rim\" cx=\"200\" cy=\"138\" r=\"98\"/>";
    for at in 0..=40 {
        let turn = (200.0 - f64::from(at) * 5.5) * PI / 180.0;
        let (long, class) = if at % 5 == 0 { (10.0, "tk big") } else { (5.0, "tk") };
        let point = |r: f64| (200.0 + r * turn.cos(), 138.0 - r * turn.sin());
        let ((a, b), (c, d)) = (point(66.0), point(66.0 - long));
        out += &format!("<path class=\"{class}\" d=\"M{a:.1} {b:.1}L{c:.1} {d:.1}\"/>");
    }
    let turn = |angle: f64, r: f64| (200.0 + r * (angle * PI / 180.0).cos(), 138.0 - r * (angle * PI / 180.0).sin());
    let ((a, b), (c, d)) = (turn(200.0, 80.0), turn(-20.0, 80.0));
    let arc = format!("M{a:.1} {b:.1}A80 80 0 1 1 {c:.1} {d:.1}");
    out += &format!("<path class=\"track\" d=\"{arc}\"/><path class=\"rate blur\" pathLength=\"100\" d=\"{arc}\"/><path class=\"rate\" pathLength=\"100\" d=\"{arc}\"/>");
    out += "<path class=\"hand\" d=\"M197.4 138L199.2 84.5a.9.9 0 0 1 1.6 0L202.6 138z\"/><circle class=\"fk\" cx=\"200\" cy=\"138\" r=\"9\"/><circle class=\"fp\" cx=\"200\" cy=\"138\" r=\"3.5\"/>";
    out + &text(200, 186, 25, "num", "12") + &text(200, 202, 11, "unit", "ms")
}

fn secure() -> String {
    let mut out = String::from("<circle class=\"ring spin\" cx=\"200\" cy=\"120\" r=\"104\"/><circle class=\"ring wide back\" cx=\"200\" cy=\"120\" r=\"138\"/><circle class=\"ring wide spin\" cx=\"200\" cy=\"120\" r=\"178\"/>");
    let key = "<circle cx=\"-4\" cy=\"4\" r=\"4\"/><path d=\"M-1 1L7-7M4-4l3 3\"/>";
    let lock = "<path d=\"M-6-1H6V7H-6zM-4-1V-4a4 4 0 0 1 8 0V-1\"/>";
    let eye = "<path d=\"M-9 0Q0-9 9 0 0 9-9 0z\"/><circle r=\"2.6\"/>";
    let print = "<path d=\"M-6 5C-7-9 7-9 6 5M-2.5 7C-4-4 4-4 2.5 7M0 0V8\"/>";
    for (at, (x, y, icon)) in [(84, 70, key), (318, 62, lock), (72, 172, eye), (330, 168, print)].into_iter().enumerate() {
        out += &comet(&format!("M{x} {y}L200 120"), at * 3 + 2, "slow");
        out += &format!("<g class=\"bob d{}\">{}<g transform=\"translate({x} {y})\"><g class=\"ic\">{icon}</g></g></g>", at + 1, panel(x - 19, y - 19, 38, 38, 12));
    }
    out += &format!("<path class=\"fa glow\" d=\"{SHIELD}\"/><path class=\"fa\" d=\"{SHIELD}\"/><path class=\"fb shade\" d=\"{HALF}\"/><path class=\"edge fat\" d=\"{SHIELD}\"/>");
    out += "<g clip-path=\"path('M200 40L262 62V112C262 156 236 184 200 200 164 184 138 156 138 112V62z') view-box\"><path class=\"scan\" d=\"M120 36h160v26H120z\"/></g>";
    out + "<path class=\"tick\" pathLength=\"100\" d=\"M176 120l17 17 32-36\"/>"
}

fn lap(north: i32) -> f64 {
    470.0 * (f64::from(north) * PI / 180.0).cos()
}

pub fn laps() -> impl Iterator<Item = f64> {
    LAND.into_iter().map(|(north, _)| lap(north))
}

fn globe() -> String {
    const R: f64 = 98.0;
    let mut out = String::from("<circle class=\"fa halo\" cx=\"200\" cy=\"120\" r=\"96\"/><path class=\"way\" d=\"M52 164A154 45-16.6 0 1 348 76\"/><circle class=\"fp disc\" cx=\"200\" cy=\"120\" r=\"98\"/><circle class=\"fa sea\" cx=\"200\" cy=\"120\" r=\"98\"/>");
    out += "<g clip-path=\"circle(98px at 200px 120px) view-box\">";
    for (row, (north, spans)) in LAND.into_iter().enumerate() {
        let up = f64::from(north) * PI / 180.0;
        let around = (42.0 * up.cos()).round();
        let mut dots = String::new();
        for at in 0..(around * 1.5) as i32 {
            let turn = f64::from(at) * 360.0 / around - 72.0;
            let east = (turn + 180.0).rem_euclid(360.0) - 180.0;
            if spans.iter().any(|(from, to)| (f64::from(*from) - 3.0..=f64::from(*to) + 3.0).contains(&east)) {
                dots += &format!("M{:.1} {:.1}h0", 200.0 + lap(north) * (turn - 18.0) / 360.0, 120.0 - R * up.sin());
            }
        }
        out += &format!("<path class=\"land g{row}\" d=\"{dots}\"/>");
    }
    out += "<circle class=\"dusk\" cx=\"200\" cy=\"120\" r=\"101\"/></g><circle class=\"rim\" cx=\"200\" cy=\"120\" r=\"98\"/>";
    for (at, (path, x, y)) in [("M152 92Q196 34 252 84", 252.0, 84.0), ("M152 92Q150 140 184 164", 184.0, 164.0), ("M184 164Q246 172 252 84", 152.0, 92.0)].into_iter().enumerate() {
        out += &format!("<path class=\"hop\" d=\"{path}\"/><path class=\"cm hd slow d{}\" pathLength=\"100\" d=\"{path}\"/>", at * 4 + 5);
        out += &round(x, y, 9.0, &format!("fa ping d{}", at + 1));
        out += &round(x, y, 4.0, "pin");
    }
    out + "<path class=\"way near\" d=\"M52 164A154 45-16.6 0 0 348 76\"/><circle class=\"moon\" r=\"5\"/>"
}

fn graph() -> String {
    let mut out = panel(56, 34, 288, 172, 18);
    out += &(bar(76, 54, 54, "fk") + &bar(76, 66, 34, "fd"));
    for y in [94, 120, 146, 172] {
        out += &format!("<path class=\"ln thin\" d=\"M76 {y}H324\"/>");
    }
    for (at, tall) in [30, 44, 36, 58, 48, 70, 62, 84, 96].into_iter().enumerate() {
        out += &format!("<rect class=\"col d{}\" x=\"{}\" y=\"{}\" width=\"14\" height=\"{tall}\" rx=\"4\"/>", at + 1, 80 + at * 27, 186 - tall);
    }
    out += &format!("<path class=\"was\" d=\"M84 178C110 170 128 172 150 166S200 160 224 152 280 146 316 130\"/><path class=\"trend blur\" pathLength=\"100\" d=\"{CURVE}\"/><path class=\"trend\" pathLength=\"100\" d=\"{CURVE}\"/>");
    out += &(round(0.0, 0.0, 10.0, "fa ride faint") + &round(0.0, 0.0, 5.0, "ride pin"));
    out + "<g class=\"bob d2\"><rect class=\"fk tag\" x=\"262\" y=\"20\" width=\"66\" height=\"28\" rx=\"14\"/><path class=\"up\" d=\"M275 38l5-6 5 6M280 32v9\"/>" + &text(305, 38, 12, "inv", "42%") + "</g>"
}

fn sync() -> String {
    let mut out = String::new();
    for (path, late, class) in [("M124 92C160 92 160 92 200 92S240 92 276 92", 2, ""), ("M276 148C240 148 240 148 200 148S160 148 124 148", 7, ""), ("M124 120H276", 4, "slow")] {
        out += &comet(path, late, class);
    }
    for (side, x) in [(0, 34), (1, 268)] {
        out += &panel(x, 50, 98, 140, 16);
        out += &format!("<rect class=\"fl\" x=\"{}\" y=\"62\" width=\"74\" height=\"30\" rx=\"8\"/><circle class=\"fa\" cx=\"{}\" cy=\"77\" r=\"7\"/>", x + 12, x + 26);
        out += &(bar(x + 40, 70, 34, "fk") + &bar(x + 40, 80, 22, "fd"));
        for row in 0..4 {
            let y = 106 + row * 19;
            out += &format!("<g><rect class=\"hit d{}\" x=\"{}\" y=\"{}\" width=\"82\" height=\"16\" rx=\"5\"/>", row * 2 + side, x + 8, y - 5);
            out += &(round(f64::from(x + 18), f64::from(y + 3), 3.5, if row == 3 { "fd" } else { "fa" }) + &bar(x + 28, y, [44, 34, 50, 28][row as usize], "fd") + "</g>");
        }
    }
    out + "<circle class=\"ring spin\" cx=\"200\" cy=\"120\" r=\"47\"/>" + &gem(200, 120, 60, "<path class=\"whirl\" d=\"M-12-2A12.5 12.5 0 0 1 10-8M12 2A12.5 12.5 0 0 1-10 8M11-15v8h-8M-11 15v-8h8\"/>")
}

fn edge() -> String {
    let mut out = String::new();
    for (at, (y, right, left)) in [(48, "8 ms", "11 ms"), (120, "5 ms", "7 ms"), (192, "14 ms", "9 ms")].into_iter().enumerate() {
        let bend = |way: i32, edge: i32| match y {
            120 => format!("M200 120H{edge}"),
            _ => {
                let down = if y > 120 { 1 } else { -1 };
                format!("M200 {}H{}Q{} {} {} {}V{}Q{} {y} {} {y}H{edge}", 120 + down * 14, 200 + way * 62, 200 + way * 74, 120 + down * 14, 200 + way * 74, 120 + down * 26, y - down * 12, 200 + way * 74, 200 + way * 86)
            }
        };
        for (way, words, late) in [(1, right, at * 3 + 3), (-1, left, at * 3 + 5)] {
            let from = if way > 0 { 304 } else { 22 };
            out += &comet(&bend(way, if way > 0 { 304 } else { 96 }), late, "slow");
            out += &format!("{}<circle class=\"fa ping d{late}\" cx=\"{}\" cy=\"{y}\" r=\"7\"/><circle class=\"fa\" cx=\"{}\" cy=\"{y}\" r=\"4\"/>", panel(from, y - 15, 74, 30, 15), from + 16, from + 16);
            out += &text(from + 45, y + 4, 12, "lab", words);
        }
    }
    let plate = |size: i32, class: &str| format!("<rect class=\"{class}\" x=\"{}\" y=\"{}\" width=\"{size}\" height=\"{size}\" rx=\"{}\"/>", 200 - size / 2, 120 - size / 2, size * 27 / 100);
    out + &plate(124, "halo-box d3") + &plate(98, "halo-box") + &gem(200, 120, 72, &format!("<path class=\"fill\" transform=\"scale(1.35)\" d=\"{BOLT}\"/>"))
}

fn ai() -> String {
    let mut out = String::new();
    for (at, y) in [66, 120, 174].into_iter().enumerate() {
        out += &comet(&format!("M96 {y}C136 {y} 140 120 200 120"), at * 2 + 2, "slow");
        out += &(panel(18, y - 17, 84, 34, 11) + &round(35.0, f64::from(y), 6.0, ["fa", "fb", "fk"][at]) + &bar(48, y - 7, [42, 34, 38][at], "fk") + &bar(48, y + 2, [28, 40, 22][at], "fd"));
    }
    out += &comet("M200 120H270", 4, "slow");
    out += &panel(268, 48, 116, 144, 16);
    for (at, wide) in [84, 66, 90, 58, 76, 40].into_iter().enumerate() {
        out += &bar(282, 66 + at as i32 * 19, wide, &format!("write d{} {}", at + 1, if at % 3 == 0 { "fa" } else { "fd" }));
    }
    out += "<circle class=\"fa halo\" cx=\"200\" cy=\"120\" r=\"52\"/><circle class=\"ring spin\" cx=\"200\" cy=\"120\" r=\"58\"/><circle class=\"fa\" cx=\"200\" cy=\"120\" r=\"44\"/>";
    out += "<g clip-path=\"circle(44px at 200px 120px) view-box\"><g class=\"swirl\"><circle class=\"fb soft\" cx=\"226\" cy=\"140\" r=\"30\"/><circle class=\"fc soft\" cx=\"172\" cy=\"142\" r=\"24\"/><circle class=\"fw soft lit\" cx=\"190\" cy=\"88\" r=\"22\"/></g></g><circle class=\"edge\" cx=\"200\" cy=\"120\" r=\"43.2\"/>";
    out + &format!("<g transform=\"translate(200 120)\"><g class=\"on\"><path class=\"fill beat\" transform=\"scale(1.3)\" d=\"{SPARK}\"/></g></g>")
}

fn code() -> String {
    let mut out = panel(52, 30, 296, 178, 18) + "<path class=\"ln\" d=\"M52 60H348\"/>";
    for x in [70, 84, 98] {
        out += &round(f64::from(x), 45.0, 4.0, "fd");
    }
    out += &(String::from("<rect class=\"fl\" x=\"118\" y=\"37\" width=\"76\" height=\"16\" rx=\"8\"/>") + &bar(134, 42, 44, "fd"));
    let lines: [(i32, &[(i32, &str)]); 7] = [
        (0, &[(28, "fa"), (52, "fk"), (18, "fd")]),
        (1, &[(40, "fb"), (34, "fd"), (62, "fa")]),
        (1, &[(22, "fa"), (70, "fd")]),
        (2, &[(48, "fk"), (30, "fb"), (44, "fd")]),
        (2, &[(64, "fd"), (26, "fa")]),
        (1, &[(16, "fk")]),
        (0, &[(12, "fk")]),
    ];
    for (row, (tab, words)) in lines.into_iter().enumerate() {
        let y = 76 + row as i32 * 18;
        let mut x = 96 + tab * 18;
        out += &format!("{}<g class=\"type d{}\">", bar(68, y, 10, "fl"), row + 1);
        for (wide, class) in words {
            out += &bar(x, y, *wide, class);
            x += wide + 8;
        }
        out += "</g>";
    }
    out += "<rect class=\"fa caret\" x=\"118\" y=\"181\" width=\"2.5\" height=\"13\" rx=\"1\"/>";
    out + "<g class=\"bob d3\">" + &gem(336, 190, 52, &format!("<path class=\"okay\" pathLength=\"100\" transform=\"scale(1.2)\" d=\"{CHECK}\"/>")) + "</g>"
}

fn team() -> String {
    let mut out = panel(44, 32, 312, 176, 18) + "<path class=\"ln\" d=\"M44 66H356\"/>" + &bar(64, 46, 60, "fk");
    for (at, (x, class)) in [(286, "fa"), (306, "fb"), (326, "fc")].into_iter().enumerate() {
        let x = f64::from(x);
        out += &format!("<g>{}{}<g clip-path=\"circle(10px at {x}px 49px) view-box\">{}{}</g>{}</g>", round(x, 49.0, 12.0, "fp"), round(x, 49.0, 10.0, class), round(x, 46.0, 3.8, "fw"), round(x, 60.0, 8.0, "fw"), round(x + 7.5, 56.5, 2.6, if at == 2 { "fd idle" } else { "live" }));
    }
    out += "<rect class=\"fl\" x=\"64\" y=\"84\" width=\"112\" height=\"50\" rx=\"10\"/><rect class=\"fl\" x=\"64\" y=\"144\" width=\"50\" height=\"46\" rx=\"10\"/><rect class=\"fl\" x=\"124\" y=\"144\" width=\"52\" height=\"46\" rx=\"10\"/>";
    out += "<g class=\"grown\"><rect class=\"fa mild\" x=\"196\" y=\"86\" width=\"132\" height=\"96\" rx=\"12\"/><rect class=\"sel\" x=\"190\" y=\"80\" width=\"144\" height=\"108\" rx=\"3\"/>";
    for (x, y) in [(190, 80), (334, 80), (190, 188), (334, 188)] {
        out += &format!("<rect class=\"knob\" x=\"{}\" y=\"{}\" width=\"7\" height=\"7\" rx=\"1.5\"/>", f64::from(x) - 3.5, f64::from(y) - 3.5);
    }
    out += &(bar(212, 104, 64, "fa") + &bar(212, 118, 92, "fd") + &bar(212, 130, 74, "fd") + "</g>");
    for (at, (x, y, name, class, wide)) in [(120, 116, "Ava", "fa", 34), (262, 150, "Noor", "fb", 40), (92, 172, "Kai", "fc", 32)].into_iter().enumerate() {
        out += &format!("<g class=\"walk w{at}\"><g transform=\"translate({x} {y})\"><path class=\"{class} cur\" d=\"M0 0l5.2 15.4 3-6.4 6.6-2.4z\"/><rect class=\"{class}\" x=\"11\" y=\"13\" width=\"{wide}\" height=\"18\" rx=\"9\"/><text class=\"who\" x=\"{}\" y=\"26\" font-size=\"11\">{name}</text></g></g>", 11 + wide / 2);
    }
    out
}

fn deploy() -> String {
    let mut out = comet("M-300 104H88", 3, "slow") + &comet("M88 104H200", 5, "slow") + &comet("M200 104H312", 8, "slow") + &comet("M312 104H700", 2, "slow");
    let branch = "<circle cx=\"-7\" cy=\"-8\" r=\"3.5\"/><circle cx=\"-7\" cy=\"8\" r=\"3.5\"/><circle cx=\"8\" cy=\"-6\" r=\"3.5\"/><path d=\"M-7-4.5V4.5M8-2.5C8 3-7 0-7 4.5\"/>";
    let cube = "<path d=\"M0-11L10-5.5V5.5L0 11-10 5.5V-5.5zM-10-5.5L0 0 10-5.5M0 0V11\"/>";
    for (at, (x, icon)) in [(88, branch), (312, "<circle r=\"10.5\"/><path d=\"M-10.5 0h21M0-10.5c7 6 7 15 0 21M0-10.5c-7 6-7 15 0 21\"/>")].into_iter().enumerate() {
        out += &format!("{}<g transform=\"translate({x} 104)\"><g class=\"ic\">{icon}</g></g><g class=\"done d{}\"><circle class=\"live rimmed\" cx=\"{}\" cy=\"80\" r=\"9\"/><path class=\"mini\" transform=\"translate({} 80) scale(.5)\" d=\"{CHECK}\"/></g>", panel(x - 27, 77, 54, 54, 16), at * 4 + 1, x + 25, x + 25);
    }
    out += "<rect class=\"halo-box\" x=\"153\" y=\"57\" width=\"94\" height=\"94\" rx=\"26\"/>";
    out += &gem(200, 104, 72, &format!("<g class=\"hop-up\" transform=\"scale(1.35)\">{cube}</g>"));
    out += &panel(76, 170, 248, 40, 14);
    out += "<circle class=\"load\" pathLength=\"100\" cx=\"98\" cy=\"190\" r=\"7\"/><rect class=\"fl\" x=\"116\" y=\"187\" width=\"150\" height=\"6\" rx=\"3\"/><rect class=\"fa flow\" x=\"116\" y=\"187\" width=\"150\" height=\"6\" rx=\"3\"/>";
    out + &text(296, 194, 12, "lab", "v2.4")
}

fn search() -> String {
    let mut out = panel(62, 26, 276, 188, 20) + "<path class=\"ln\" d=\"M62 72H338\"/><g transform=\"translate(86 49)\"><g class=\"ic lens\"><circle r=\"7\"/><path d=\"M5.2 5.2l5 5\"/></g></g>";
    out += &(String::from("<g class=\"query\">") + &bar(106, 46, 34, "fk") + &bar(146, 46, 52, "fk") + "</g><rect class=\"fa caret\" x=\"204\" y=\"41\" width=\"2.5\" height=\"16\" rx=\"1\"/>");
    out += &("<rect class=\"key\" x=\"290\" y=\"39\" width=\"32\" height=\"20\" rx=\"6\"/>".to_string() + &text(306, 53, 11, "unit", "\u{2318}K"));
    out += "<g class=\"glide\"><rect class=\"fa mild\" x=\"72\" y=\"82\" width=\"256\" height=\"36\" rx=\"11\"/><rect class=\"fa\" x=\"72\" y=\"92\" width=\"3\" height=\"16\" rx=\"1.5\"/></g>";
    for (row, (one, two, class)) in [(86, 128, "fa"), (64, 150, "fb"), (104, 96, "fc")].into_iter().enumerate() {
        let y = 100 + row as i32 * 40;
        out += &format!("<rect class=\"{class} mark\" x=\"86\" y=\"{}\" width=\"24\" height=\"24\" rx=\"8\"/><path class=\"mini\" d=\"M92 {}h12M92 {}h8\"/>", y - 12, y - 3, y + 3);
        out += &(bar(122, y - 9, one, "fk") + &bar(122, y + 3, two, "fd") + &format!("<path class=\"go\" d=\"M306 {}l5 5-5 5\"/>", y - 5));
    }
    out
}

fn notify() -> String {
    let mut out = String::new();
    for (at, r) in [54, 84, 114].into_iter().enumerate() {
        out += &round(200.0, 72.0, f64::from(r), &format!("wave d{}", at * 3));
    }
    for (at, (one, two, class)) in [(92, 138, "fc"), (74, 120, "fb"), (108, 130, "fa")].into_iter().enumerate() {
        out += &format!("<g class=\"card c{at}\">{}<rect class=\"{class}\" x=\"92\" y=\"142\" width=\"30\" height=\"30\" rx=\"10\"/><path class=\"mini\" d=\"{}\"/>{}{}{}</g>", panel(78, 130, 244, 54, 16), ["M101 157l4 4 8-9", "M100 153h14v9h-14zM100 153l7 5 7-5", "M107 150v8M107 163h0"][at], bar(134, 147, one, "fk"), bar(134, 161, two, "fd"), round(306.0, 157.0, 3.5, "fa"));
    }
    out += &gem(200, 72, 72, "<g class=\"ring-it\"><path class=\"fill\" d=\"M0-16C-8-16-12-10-12-3-12 5-15 7-15 9H15C15 7 12 5 12-3 12-10 8-16 0-16z\"/><path d=\"M-4 14a4.500 4.500 0 0 0 8 0\"/></g>");
    out + "<g class=\"pop\"><circle class=\"hot rimmed\" cx=\"232\" cy=\"42\" r=\"11\"/><text class=\"who\" x=\"232\" y=\"46\" font-size=\"12\">3</text></g>"
}

pub fn known(name: &str) -> &'static str {
    let name = name.trim().to_lowercase();
    SCENES.into_iter().find(|scene| *scene == name).unwrap_or(SCENES[0])
}

pub fn scene(name: &str) -> String {
    let name = known(name);
    let body = match name {
        "secure" => secure(),
        "globe" => globe(),
        "graph" => graph(),
        "sync" => sync(),
        "edge" => edge(),
        "ai" => ai(),
        "code" => code(),
        "team" => team(),
        "deploy" => deploy(),
        "search" => search(),
        "notify" => notify(),
        _ => speed(),
    };
    format!("<svg viewBox=\"0 0 400 240\" class=\"ot-ft-svg ot-ft-s-{name}\" aria-hidden=\"true\">{body}</svg>")
}

fn one_of(names: &[&'static str], wanted: &str) -> &'static str {
    names.iter().copied().find(|name| *name == wanted).unwrap_or(names[0])
}

pub fn drawing<N>(name: &str) -> Part<N> {
    let mut open = vec![part("div", "ot-ft-scene").set("aria-hidden", "true")];
    for piece in scene(name).split('<').skip(1) {
        let (tag, words) = piece.split_once('>').unwrap_or((piece, ""));
        let (body, alone) = tag.strip_suffix('/').map_or((tag, false), |body| (body, true));
        let done = if body.is_empty() || body.starts_with('/') {
            open.pop()
        } else {
            let (kind, rest) = body.split_once(' ').unwrap_or((body, ""));
            let mut made = part(one_of(&TAGS, kind), "");
            for (name, value) in rest.split("\" ").filter_map(|pair| pair.split_once("=\"")) {
                made = made.set(one_of(&NAMES, name), value.trim_end_matches('"'));
            }
            if !words.is_empty() {
                made = made.say(words);
            }
            if alone {
                Some(made)
            } else {
                open.push(made);
                None
            }
        };
        if let (Some(done), Some(up)) = (done, open.last_mut()) {
            up.kids.push(done.into());
        }
    }
    open.swap_remove(0)
}
