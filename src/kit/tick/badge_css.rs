use std::f64::consts::PI;

use crate::kit::many_css::{hex, hue};
use crate::Color;

pub const MIXES: &str = "[--bd-m:#1c1917] [--bd-n:#fff] [--bd-p:#fff] dark:[--bd-m:#fff] dark:[--bd-n:#1c1917] dark:[--bd-p:#1c1917]";

const ROLL: &str = ".ot-bd-n{display:inline-flex;flex-direction:row-reverse;line-height:1.5;line-height:round(1.5em,2px);font-variant-numeric:tabular-nums}\
.ot-bd-d{--n:0;display:inline-block;width:1ch;height:1lh;overflow:hidden;text-align:center}\
.ot-bd-d::before{content:\"0\\a 1\\a 2\\a 3\\a 4\\a 5\\a 6\\a 7\\a 8\\a 9\";display:block;white-space:pre;translate:0 calc(var(--n)*-1lh)}\
[data-n=\"1\"]{--n:1}[data-n=\"2\"]{--n:2}[data-n=\"3\"]{--n:3}[data-n=\"4\"]{--n:4}[data-n=\"5\"]{--n:5}[data-n=\"6\"]{--n:6}[data-n=\"7\"]{--n:7}[data-n=\"8\"]{--n:8}[data-n=\"9\"]{--n:9}\
@media(prefers-reduced-motion:no-preference){.ot-bd-d::before{transition:translate .55s cubic-bezier(.3,1.25,.4,1)}}";
const TIP: &str = ".ot-bd-tip{position:absolute;bottom:calc(100% + .5rem);left:50%;translate:-50% 0;z-index:50;display:none;width:max-content;max-width:15rem;pointer-events:none}\
:is(:hover,:focus-visible)>.ot-bd-tip{display:block}\
@supports(anchor-scope:--a){:has(>.ot-bd-tip[data-free]){anchor-name:--ot-bd;anchor-scope:--ot-bd}\
.ot-bd-tip[data-free]{position:fixed;position-anchor:--ot-bd;bottom:calc(anchor(top) + .5rem);left:.5rem;right:.5rem;translate:none;justify-self:anchor-center;position-try-fallbacks:flip-block}}\
@media(prefers-reduced-motion:no-preference){.ot-bd-tip{transition:opacity .16s,scale .22s cubic-bezier(.34,1.56,.64,1);@starting-style{opacity:0;scale:.9}}}";
const LEAVE: &str = "@keyframes ot-bd-out{45%{opacity:0;scale:.7;filter:blur(2px)}99%{width:0;min-width:0;padding-inline:0;margin-inline:0;border-width:0;opacity:0}to{width:0;min-width:0;padding-inline:0;margin-inline:0;border-width:0;opacity:0;display:none}}\
@keyframes ot-bd-away{45%{opacity:0;scale:.7;filter:blur(2px)}to{width:0;min-width:0;padding-inline:0;margin-inline:0;border-width:0;opacity:0}}\
@keyframes ot-bd-told{to{opacity:.01}}\
.ot-bd-go{interpolate-size:allow-keywords}\
.ot-bd-go:has(>.ot-bd-x>:checked){pointer-events:none;overflow:hidden;animation:ot-bd-out .3s ease-in forwards}\
.ot-bd-go:has(>.ot-bd-x>:checked~[data-gone]){animation-name:ot-bd-away}\
.ot-bd-x>:checked~[data-gone]{animation:ot-bd-told .28s linear}\
@media(prefers-reduced-motion:reduce){.ot-bd-go:has(>.ot-bd-x>:checked),.ot-bd-x>:checked~[data-gone]{animation-duration:1ms}}";
const TICKED: &str = "@keyframes ot-bd-tick{from{stroke-dashoffset:16}}.ot-bd-tick path{stroke-dasharray:16;stroke-dashoffset:0}\
@media(prefers-reduced-motion:no-preference){.ot-bd-tick path{animation:ot-bd-tick .35s cubic-bezier(.6,0,.3,1)}}";
const FLOAT: &str = "@keyframes ot-bd-float{50%{translate:var(--tw-translate-x,0) calc(var(--tw-translate-y,0px) - .22em)}}@media(prefers-reduced-motion:no-preference){.ot-bd-float{animation:ot-bd-float 2.4s ease-in-out infinite}}";

const SKINS: [(&str, &str); 7] = [
    ("neon", "&{border:1px solid var(--bd-h);background:color-mix(in oklab,var(--bd-h) 9%,transparent);color:var(--bd-deep);text-shadow:0 0 .7em color-mix(in oklab,var(--bd-h) 65%,transparent);box-shadow:0 0 .8em -.1em color-mix(in oklab,var(--bd-h) 60%,transparent),inset 0 0 .6em color-mix(in oklab,var(--bd-h) 30%,transparent)}"),
    ("clay", "&{background:color-mix(in oklab,var(--bd-h) 26%,var(--bd-p));color:var(--bd-deep);box-shadow:inset 0 .14em .2em rgb(255 255 255/.38),inset 0 -.2em .32em color-mix(in oklab,var(--bd-h) 32%,transparent),0 .28em .55em -.18em color-mix(in oklab,var(--bd-h) 50%,rgb(0 0 0/.3))}"),
    ("crystal", "&{border:1px solid color-mix(in oklab,var(--bd-h) 34%,transparent);background:linear-gradient(165deg,color-mix(in oklab,var(--bd-h) 6%,var(--bd-p)),color-mix(in oklab,var(--bd-h) 28%,var(--bd-p)));color:var(--bd-deep);box-shadow:inset 0 1px 0 rgb(255 255 255/.55),0 .35em .8em -.4em var(--bd-h)}"),
    ("holo", "&{border:1px solid transparent;background:linear-gradient(110deg,rgb(103 232 249/.2),rgb(240 171 252/.22) 50%,rgb(252 211 77/.2)) padding-box,linear-gradient(var(--bd-p),var(--bd-p)) padding-box,linear-gradient(110deg,#22d3ee,#818cf8,#e879f9,#fb7185,#fbbf24) border-box;color:var(--bd-m)}"),
    ("terminal", "&{border:1px solid color-mix(in oklab,var(--bd-h) 45%,#0c0a09);border-radius:.3em;background:linear-gradient(#0c0a09,#0c0a09);color:color-mix(in oklab,var(--bd-h) 55%,#fff);font-family:ui-monospace,SFMono-Regular,Menlo,monospace}&::before{content:\">\";opacity:.65}&::after{content:\"\";width:.5em;height:1.05em;background:currentColor;opacity:.75}"),
    ("sketch", "&{border:1.5px solid currentColor;border-radius:1.6em .5em 1.4em .6em/.6em 1.3em .5em 1.5em;color:var(--bd-deep);background:repeating-linear-gradient(-52deg,color-mix(in oklab,var(--bd-h) 15%,transparent) 0 1.5px,transparent 1.5px 5px)}"),
    ("metal", "&{background:linear-gradient(172deg,color-mix(in oklab,var(--bd-h) 14%,#fff),color-mix(in oklab,var(--bd-h) 46%,#fff) 46%,color-mix(in oklab,var(--bd-h) 62%,#fff) 52%,color-mix(in oklab,var(--bd-h) 26%,#fff));color:color-mix(in oklab,var(--bd-h) 38%,#000);text-shadow:0 1px 0 rgb(255 255 255/.5);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--bd-h) 55%,#000),inset 0 1.5px 0 1px rgb(255 255 255/.7),0 1px 2px rgb(0 0 0/.25)}&[data-bd=amber]{--bd-h:#e0a800}&[data-bd=orange]{--bd-h:#b8622b}"),
];

const RING: &str = "::before{content:\"\";position:absolute;inset:0;z-index:-1;pointer-events:none;background:var(--bd-e,transparent)";

pub fn hues(color: Color) -> String {
    let (name, hex) = (hue(color), hex(hue(color)));
    let own = if name == "ink" { "--bd-fill:color-mix(in oklab,#57534e 12%,var(--bd-m));--bd-dusk:color-mix(in oklab,#57534e 45%,var(--bd-m));--bd-on:var(--bd-n)" } else { "--bd-fill:color-mix(in oklab,var(--bd-h) 80%,#000);--bd-dusk:color-mix(in oklab,var(--bd-h) 56%,#000);--bd-on:#fff" };
    let depth = if matches!(name, "ink" | "slate" | "gray" | "zinc" | "neutral" | "stone") { 38 } else { 58 };
    layered(&format!("[data-bd={name}]{{--bd-h:{hex};--bd-deep:color-mix(in oklab,var(--bd-h) {depth}%,var(--bd-m));--bd-tint:color-mix(in oklab,var(--bd-h) 14%,transparent);--bd-edge:color-mix(in oklab,var(--bd-h) 32%,transparent);{own}}}"))
}

pub fn layered(css: &str) -> String {
    format!("@layer components{{{css}}}")
}

pub fn skin(name: &str) -> Option<String> {
    SKINS.iter().find(|(known, _)| *known == name).map(|(_, css)| layered(&css.replace('&', &format!("[data-bd-skin={name}]"))))
}

pub fn loud() -> String {
    layered("[data-bd-live]{--bd-tint:var(--bd-fill)!important;--bd-deep:var(--bd-on)!important;--bd-edge:transparent!important}\
.ot-bd-live{position:relative;flex:none;width:.5em;height:.5em;border-radius:99px;background:currentColor}\
.ot-bd-live::after{content:\"\";position:absolute;inset:0;border-radius:inherit;background:inherit;opacity:0}\
@keyframes ot-bd-live{from{opacity:.7}to{scale:2.4;opacity:0}}\
@media(prefers-reduced-motion:no-preference){.ot-bd-live::after{animation:ot-bd-live 1.6s ease-out infinite}}")
}

pub fn roll() -> String {
    layered(ROLL)
}

pub fn tip() -> String {
    layered(TIP)
}

pub fn leave() -> &'static str {
    LEAVE
}

pub fn ticked() -> &'static str {
    TICKED
}

pub fn float() -> &'static str {
    FLOAT
}

pub fn narrow(letters: usize) -> String {
    format!("[data-bd-max=\"{letters}\"]{{max-width:{letters}ch}}")
}

fn traced(name: &str, outer: &str, inner: &str) -> String {
    let first = |points: &str| points.split(',').next().unwrap_or_default().to_string();
    let (start, end) = (first(outer), first(inner));
    format!(".ot-bd-{name}{{--c:calc(var(--bd-s)*.3);clip-path:polygon({outer})}}.ot-bd-{name}{RING};clip-path:polygon(evenodd,{outer},{start},{inner},{end},{start})}}")
}

fn wheel(bumps: usize, steps: usize, reach: impl Fn(f64) -> f64, shrink: f64) -> String {
    let total = bumps * steps;
    (0..total)
        .map(|at| {
            let turn = at as f64 / total as f64;
            let far = reach(turn * bumps as f64) * shrink;
            format!("{:.1}% {:.1}%", 50.0 + far * (turn * 2.0 * PI).sin(), 50.0 - far * (turn * 2.0 * PI).cos())
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn round(name: &str, small: bool, bumps: usize, steps: usize, reach: impl Fn(f64) -> f64 + Copy) -> String {
    let line = "::after{content:\"\";position:absolute;inset:11%;border-radius:50%;border:1px dashed color-mix(in oklab,currentColor 50%,transparent);pointer-events:none}";
    let line = if small { String::new() } else { format!(".ot-bd-{name}[data-big]{line}") };
    traced(name, &wheel(bumps, steps, reach, 1.0), &wheel(bumps, steps, reach, 0.965)) + &line
}

pub fn shape(name: &str, small: bool) -> String {
    let c = "var(--c)";
    let css = match name {
        "hex" => traced(
            "hex",
            &format!("{c} 0,calc(100% - {c}) 0,100% 50%,calc(100% - {c}) 100%,{c} 100%,0 50%"),
            &format!("calc({c} + .57px) 1px,calc(100% - {c} - .57px) 1px,calc(100% - 1.17px) 50%,calc(100% - {c} - .57px) calc(100% - 1px),calc({c} + .57px) calc(100% - 1px),1.17px 50%"),
        ),
        "slant" => traced(
            "slant",
            &format!("{c} 0,100% 0,calc(100% - {c}) 100%,0 100%"),
            &format!("calc({c} + .74px) 1px,calc(100% - 1.34px) 1px,calc(100% - {c} - .74px) calc(100% - 1px),1.34px calc(100% - 1px)"),
        ),
        "flag" => traced(
            "flag",
            &format!("0 0,100% 0,calc(100% - {c}) 50%,100% 100%,0 100%"),
            &format!("1px 1px,calc(100% - 1.77px) 1px,calc(100% - {c} - 1.17px) 50%,calc(100% - 1.77px) calc(100% - 1px),1px calc(100% - 1px)"),
        ),
        "ribbon" => traced(
            "ribbon",
            &format!("0 0,100% 0,calc(100% - {c}) 50%,100% 100%,0 100%,{c} 50%"),
            &format!("1.77px 1px,calc(100% - 1.77px) 1px,calc(100% - {c} - 1.17px) 50%,calc(100% - 1.77px) calc(100% - 1px),1.77px calc(100% - 1px),calc({c} + 1.17px) 50%"),
        ),
        "bookmark" => traced(
            "bookmark",
            &format!("0 0,100% 0,100% 100%,50% calc(100% - {c}),0 100%"),
            &format!("1px 1px,calc(100% - 1px) 1px,calc(100% - 1px) calc(100% - 1.8px),50% calc(100% - {c} - 1.2px),1px calc(100% - 1.8px)"),
        ),
        "fold" => traced(
            "fold",
            &format!("0 0,calc(100% - {c}) 0,100% {c},100% 100%,0 100%"),
            &format!("1px 1px,calc(100% - {c} - .41px) 1px,calc(100% - 1px) calc({c} + .41px),calc(100% - 1px) calc(100% - 1px),1px calc(100% - 1px)"),
        ) + ".ot-bd-fold::after{content:\"\";position:absolute;top:0;right:0;width:var(--c);height:var(--c);clip-path:polygon(0 0,100% 100%,0 100%);background:color-mix(in oklab,currentColor 45%,transparent)}",
        "seal" => round("seal", small, 12, 8, |bump| 46.4 + 3.6 * (bump * PI).cos().abs()),
        "burst" => round("burst", small, 18, 2, |bump| 46.75 + 3.25 * (bump * 2.0 * PI).cos().signum()),
        "ticket" => "[data-bd].ot-bd-ticket{--c:calc(var(--bd-s)*.2);border:1px solid var(--bd-e,transparent);border-radius:calc(var(--bd-s)*.22);mask:radial-gradient(circle at 0 50%,#0000 calc(var(--c) - .4px),#000 calc(var(--c) + .1px)) 0 0/51% 100% no-repeat,radial-gradient(circle at 100% 50%,#0000 calc(var(--c) - .4px),#000 calc(var(--c) + .1px)) 100% 0/51% 100% no-repeat}\
.ot-bd-ticket::before{content:\"\";position:absolute;inset:-1px;pointer-events:none;background:radial-gradient(circle at 0 50%,#0000 calc(var(--c) - .4px),var(--bd-e,transparent) calc(var(--c) + .1px) calc(var(--c) + .7px),#0000 calc(var(--c) + 1.2px)) 0 0/50% 100% no-repeat,radial-gradient(circle at 100% 50%,#0000 calc(var(--c) - .4px),var(--bd-e,transparent) calc(var(--c) + .1px) calc(var(--c) + .7px),#0000 calc(var(--c) + 1.2px)) 100% 0/50% 100% no-repeat}"
            .into(),
        "bubble" => ".ot-bd-bubble{border:1px solid var(--bd-e,transparent);border-radius:.8em}.ot-bd-bubble[data-line]::after{background:var(--bd-e)}\
.ot-bd-bubble::after{content:\"\";position:absolute;top:100%;left:.9em;width:.75em;height:.45em;background:inherit;clip-path:polygon(0 0,100% 0,0 100%)}"
            .into(),
        "tab" => foot("tab", ".55em .55em 0 0", "bottom", "0"),
        _ => foot("notch", "0 0 .7em .7em", "top", "100%"),
    };
    layered(&css)
}

fn foot(name: &str, corners: &str, edge: &str, far: &str) -> String {
    let curve = |x: &str| format!("mask:radial-gradient(circle at {x} {far},#0000 calc(.45em - .4px),#000 calc(.45em + .1px))");
    format!(
        ".ot-bd-{name}{{border-radius:{corners}}}.ot-bd-{name}::before,.ot-bd-{name}::after{{content:\"\";position:absolute;{edge}:0;width:calc(.45em + 1px);height:.45em;background:inherit}}.ot-bd-{name}::before{{right:calc(100% - 1px);{}}}.ot-bd-{name}::after{{left:calc(100% - 1px);{}}}",
        curve("0"),
        curve("100%")
    )
}

pub fn hole(x: &str, y: &str) -> String {
    let discs: Vec<String> = (-2..=2).map(|step| format!("radial-gradient(circle at calc({x} + {step}*var(--k)) {y},#0000 calc(var(--r) - .4px),#000 calc(var(--r) + .1px))")).collect();
    let key = format!("{x}{y}").replace(['%', '.'], "");
    format!(
        ".ot-bd-on{{--l:1;--w:calc(var(--bd-s) + (var(--l) - 1)*var(--bd-s)*.36);--k:calc((var(--w) - var(--bd-s))/4);--r:calc(var(--bd-s)/2 + 2px)}}[data-l=\"2\"]{{--l:2}}[data-l=\"3\"]{{--l:3}}[data-l=\"4\"]{{--l:4}}\
[data-bd-hole=h{key}]:not([data-l=\"0\"])>:first-child{{mask:{};mask-composite:intersect}}",
        discs.join(",")
    )
}
