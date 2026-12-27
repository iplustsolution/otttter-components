use crate::Visual;

const LAYER:&str = ":where(.ot-l){position:absolute;inset:0;border-radius:inherit;pointer-events:none;z-index:-1}";
const ZONES: &str = ".ot-zone{position:absolute;inset:-6px;z-index:1;display:grid;grid-template:repeat(3,1fr)/repeat(5,1fr)}\
[data-fx]:has(>.ot-zone>:nth-child(5n+1):hover){--ot-x:6}\
[data-fx]:has(>.ot-zone>:nth-child(5n+2):hover){--ot-x:28}\
[data-fx]:has(>.ot-zone>:nth-child(5n+4):hover){--ot-x:72}\
[data-fx]:has(>.ot-zone>:nth-child(5n):hover){--ot-x:94}\
[data-fx]:has(>.ot-zone>:nth-child(-n+5):hover){--ot-y:12}\
[data-fx]:has(>.ot-zone>:nth-child(n+11):hover){--ot-y:88}";
const LEAN: &str = "@media(hover:hover) and (prefers-reduced-motion:no-preference){\
[data-fx~=tilt]{--ot-lean:.2deg}[data-fx~=magnetic]{--ot-pull:.12px}\
[data-fx~=tilt],[data-fx~=magnetic]{transform:perspective(500px) translate(calc((var(--ot-x,50) - 50)*var(--ot-pull,0px)),calc((var(--ot-y,50) - 50)*var(--ot-pull,0px))) rotateY(calc((var(--ot-x,50) - 50)*var(--ot-lean,0deg))) rotateX(calc((50 - var(--ot-y,50))*var(--ot-lean,0deg)))}}";
const RIPPLE: &str = ".ot-wave{background:currentColor;opacity:0;clip-path:circle(150% at calc(var(--ot-x,50)*1%) calc(var(--ot-y,50)*1%));transition:clip-path .6s ease-out,opacity .7s ease-out}\
:active>.ot-wave{opacity:.35;clip-path:circle(0% at calc(var(--ot-x,50)*1%) calc(var(--ot-y,50)*1%));transition:none}\
@media(prefers-reduced-motion:reduce){.ot-wave{display:none}}";
const LIGHT: &str = ".ot-light{--ot-lx:var(--ot-x,50);--ot-ly:var(--ot-y,50);opacity:0;background:radial-gradient(circle at calc(var(--ot-lx)*1%) calc(var(--ot-ly)*1%),color-mix(in oklab,currentColor var(--ot-glare,38%),transparent),transparent 55%);transition:opacity .3s,--ot-lx .3s ease-out,--ot-ly .3s ease-out}\
:is(:hover,:focus-visible)>.ot-light{opacity:1}";
const LIGHT_VARS: &str = "@property --ot-lx{syntax:\"<number>\";inherits:false;initial-value:50}@property --ot-ly{syntax:\"<number>\";inherits:false;initial-value:50}";
const BEAM: &str = ".ot-beam{inset:-1px;padding:2px;z-index:0;background:conic-gradient(from var(--ot-a),transparent 55%,#38bdf8,#a78bfa,#f472b6,#fb923c,transparent);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}\
@media(prefers-reduced-motion:no-preference){.ot-beam{animation:ot-turn 2.6s linear infinite}}";
const BEAM_VARS: &str = "@property --ot-a{syntax:\"<angle>\";inherits:false;initial-value:0deg}@keyframes ot-turn{to{--ot-a:360deg}}";
const AURORA: &str = ".ot-aurora{background:linear-gradient(110deg,#c2410c,#be185d,#6d28d9,#0369a1,#be185d,#c2410c) 0 50%/300% 100%}\
@media(prefers-reduced-motion:no-preference){.ot-aurora{animation:ot-flow 7s linear infinite}}";
const AURORA_KEYS: &str = "@keyframes ot-flow{to{background-position:150% 50%}}";
const PULSE: &str = "@media(prefers-reduced-motion:no-preference){.ot-ring{animation:ot-ring 1.8s ease-out infinite}}";
const PULSE_KEYS: &str = "@keyframes ot-ring{from{box-shadow:0 0 0 0 color-mix(in oklab,currentColor 60%,transparent)}to{box-shadow:0 0 0 .9em transparent}}";
const SHEEN: &str = ".ot-sheen{background:linear-gradient(105deg,transparent 40%,color-mix(in oklab,currentColor 32%,transparent) 50%,transparent 60%) 150% 0/250% 100% no-repeat}";
const SHIMMER: &str = "@media(prefers-reduced-motion:no-preference){.ot-shimmer{animation:ot-sheen 2.6s ease-in-out infinite}}";
const SHIMMER_KEYS: &str = "@keyframes ot-sheen{60%,to{background-position:-50% 0}}";
const GLINT: &str = ":hover>.ot-glint{background-position:-50% 0;transition:background-position .7s ease-out}";
const NEON: &str = "[data-fx~=neon]{text-shadow:0 0 .5em color-mix(in oklab,currentColor 70%,transparent);box-shadow:0 0 .5em color-mix(in oklab,currentColor 55%,transparent),inset 0 0 .5em color-mix(in oklab,currentColor 35%,transparent)}\
[data-fx~=neon]:hover{box-shadow:0 0 1.2em color-mix(in oklab,currentColor 75%,transparent),inset 0 0 .8em color-mix(in oklab,currentColor 45%,transparent)}";
const BURST: &str = ".ot-burst{inset:50% auto auto 50%;width:5px;height:5px;border-radius:50%;opacity:0;scale:1.6;box-shadow:0 -44px #f97316,26px -36px #eab308,42px -13px #22c55e,42px 13px #06b6d4,26px 36px #3b82f6,0 44px #8b5cf6,-26px 36px #d946ef,-42px 13px #f43f5e,-42px -13px #f97316,-26px -36px #14b8a6;transition:scale .7s cubic-bezier(.1,.8,.3,1),opacity .8s ease-in}\
:active>.ot-burst{opacity:1;scale:.2;transition:none}\
@media(prefers-reduced-motion:reduce){.ot-burst{display:none}}";
const ROLL: &str = ".ot-roll{display:inline-grid;overflow:hidden}.ot-roll>*{grid-area:1/1;transition:translate .35s cubic-bezier(.3,.9,.3,1)}.ot-roll>:last-child{translate:0 110%}\
@media(prefers-reduced-motion:no-preference){:is(:hover,:focus-visible)>.ot-roll>:first-child{translate:0 -110%}:is(:hover,:focus-visible)>.ot-roll>:last-child{translate:0 0}}";
const GAUGE: &str = ".ot-count{font-variant-numeric:tabular-nums}.ot-gauge{overflow:hidden;opacity:.2;-webkit-touch-callout:none}.ot-gauge svg{display:block;width:100%!important;height:100%!important;scale:none!important}\
.ot-gauge :is(path,circle){stroke:currentColor;transition:stroke-dashoffset .3s linear}\
.ot-gauge[data-pace=tick] :is(path,circle){transition-duration:1s}.ot-gauge[data-pace=off]{opacity:0}.ot-gauge[data-pace=off] :is(path,circle){transition:none}\
.ot-round{inset:-5px;overflow:visible}.ot-round:not([data-pace=off]){opacity:1}";
const LIQUID: &str = ".ot-liquid{background:color-mix(in oklab,currentColor 24%,transparent);clip-path:ellipse(120% 0% at 50% 100%);transition:clip-path .55s cubic-bezier(.3,.9,.3,1)}\
:is(:hover,:focus-visible)>.ot-liquid{clip-path:ellipse(120% 135% at 50% 100%)}\
@media(prefers-reduced-motion:reduce){.ot-liquid{transition:none}}";
const SPARKLE: &str = ".ot-sparkle{inset:-7px;z-index:1;--ot-up:radial-gradient(50% 9%,#f59e0b 60%,transparent 65%);--ot-on:radial-gradient(9% 50%,#f59e0b 60%,transparent 65%);background:var(--ot-up) 6% 0/14px 14px,var(--ot-on) 6% 0/14px 14px,var(--ot-up) 98% 34%/10px 10px,var(--ot-on) 98% 34%/10px 10px,var(--ot-up) 72% 100%/12px 12px,var(--ot-on) 72% 100%/12px 12px;background-repeat:no-repeat}\
@media(prefers-reduced-motion:no-preference){.ot-sparkle{animation:ot-twinkle 1.1s ease-in-out infinite alternate}}";
const SPARKLE_KEYS: &str = "@keyframes ot-twinkle{from{opacity:.25;scale:.96}to{opacity:1;scale:1.04}}";
const JELLY: &str = "@media(prefers-reduced-motion:no-preference){[data-fx~=jelly]:hover:not(:active){animation:ot-jelly .65s ease-out}}";
const JELLY_KEYS: &str = "@keyframes ot-jelly{25%{scale:1.12 .88}45%{scale:.92 1.08}65%{scale:1.05 .96}82%{scale:.98 1.02}}";
const GLITCH: &str = "@media(prefers-reduced-motion:no-preference){[data-fx~=glitch]:is(:hover,:focus-visible){animation:ot-glitch .22s steps(2) 3}}";
const GLITCH_KEYS: &str = "@keyframes ot-glitch{25%{translate:-2px 1px;text-shadow:2px 0 #f0f,-2px 0 #0ff}50%{translate:2px -1px;text-shadow:-2px 0 #f0f,2px 0 #0ff}75%{translate:-1px -1px;text-shadow:1px 1px #f0f,-1px -1px #0ff}}";
const APPEAR: &str = "@media(prefers-reduced-motion:no-preference){[data-fx~=appear]{transition-duration:.45s;@starting-style{opacity:0;scale:.6;translate:0 .5em}}}";
const FILLED: &str = "[data-fx~=fill][aria-pressed=true]>.ot-icon svg{fill:currentColor}[data-fx~=fill][aria-pressed=true]>.ot-icon svg path:first-of-type{fill:currentColor;fill-opacity:1;opacity:1}\
@media(prefers-reduced-motion:no-preference){[data-fx~=fill][aria-pressed=true]>.ot-icon svg{animation:ot-fill .5s cubic-bezier(.34,1.56,.64,1)}}";
const FILLED_KEYS: &str = "@keyframes ot-fill{from{scale:.4}60%{scale:1.3}}";
const BUMP: &str = "@media(prefers-reduced-motion:no-preference){.ot-bump{animation:ot-bump-even .4s ease-out}.ot-bump[data-pace=odd]{animation-name:ot-bump-odd}}";
const BUMP_KEYS: &str = "@keyframes ot-bump-even{40%{scale:1.4}}@keyframes ot-bump-odd{40%{scale:1.4}}";
const STACK: &str = ".ot-stack{display:inline-grid}.ot-stack>*{grid-area:1/1;display:inline-flex;opacity:0;scale:.3;rotate:-90deg;transition:rotate .5s cubic-bezier(.34,1.56,.64,1),scale .5s cubic-bezier(.34,1.56,.64,1),opacity .2s}.ot-stack>.ot-one{opacity:1;scale:1;rotate:0deg}\
@media(prefers-reduced-motion:reduce){.ot-stack>*{transition:none}}";
const SHOWN: &str = "{opacity:1;scale:1;rotate:0deg}";
const SWAP: &str = ":not([aria-pressed=true])>.ot-stack>.ot-off,[aria-pressed=true]>.ot-stack>.ot-on";
const SKY: &str = ":root:not(.dark) .ot-sky>.ot-sun,:root.dark .ot-sky>.ot-moon";
const CYCLE: &str = ":root[data-theme=light] .ot-cycle>.ot-sun,:root[data-theme=dark] .ot-cycle>.ot-moon,:root:not([data-theme=light],[data-theme=dark]) .ot-cycle>.ot-auto";
const MOTIONS: [(&str, &str, &str); 12] = [
    ("spin", ".7s cubic-bezier(.4,0,.2,1)", "to{rotate:360deg}"),
    ("bounce", ".7s ease", "30%{translate:0 -28%}55%{translate:0 0}75%{translate:0 -10%}"),
    ("shake", ".5s ease", "20%,60%{translate:-12% 0}40%,80%{translate:12% 0}"),
    ("swing", ".8s ease", "20%{rotate:18deg}40%{rotate:-14deg}60%{rotate:9deg}80%{rotate:-5deg}"),
    ("beat", ".9s ease", "20%,60%{scale:1.28}40%{scale:1}"),
    ("pop", ".45s cubic-bezier(.34,1.56,.64,1)", "50%{scale:1.35;rotate:-10deg}"),
    ("float", "1.4s ease-in-out", "50%{translate:0 -16%}"),
    ("flip", ".7s cubic-bezier(.4,0,.2,1)", "from{transform:perspective(12em) rotateY(0)}to{transform:perspective(12em) rotateY(360deg)}"),
    ("nudge", ".6s ease", "40%{translate:24% 0}70%{translate:-6% 0}"),
    ("tada", ".8s ease", "15%{scale:.9;rotate:-6deg}35%,55%,75%{scale:1.2;rotate:7deg}45%,65%{scale:1.2;rotate:-7deg}"),
    ("launch", ".6s cubic-bezier(.4,0,.2,1)", "45%{translate:0 -110%;opacity:0}46%{translate:0 110%;opacity:0}"),
    ("draw", ".9s ease-in-out", "from{stroke-dasharray:72;stroke-dashoffset:72}to{stroke-dasharray:72;stroke-dashoffset:0}"),
];
const PHASES: &str = "@media(prefers-reduced-motion:no-preference){[data-phase=done]>.ot-icon svg{animation:ot-pop .35s cubic-bezier(.3,1.6,.5,1)}[data-phase=failed]{animation:ot-shake .4s}}";
const PHASE_KEYS: &str = "@keyframes ot-pop{from{scale:0}}@keyframes ot-shake{20%,60%{translate:-4px 0}40%,80%{translate:4px 0}}";

pub const WORDS: [&str; 17] = ["ripple", "spotlight", "tilt", "magnetic", "beam", "aurora", "pulse", "shimmer", "neon", "burst", "roll", "liquid", "sparkle", "jelly", "glitch", "appear", "fill"];

pub const BARS: [(&str, &str); 12] = [
    ("glide", "@keyframes ot-aurora-slide{to{background-position:150% 50%}}@keyframes ot-run-even{from{scale:0 1}}@keyframes ot-run-odd{from{scale:0 1}}\
[data-bar~=glide]{anchor-scope:--ot-bar,--ot-near}[data-bar~=glide]>:not(i){background-color:transparent;border-color:transparent;box-shadow:none;filter:none;transition:color .25s,scale .2s cubic-bezier(.34,1.56,.64,1)}\
.ot-slide,.ot-near{position:absolute;opacity:0;pointer-events:none}.ot-near{background:color-mix(in oklab,currentColor 9%,transparent)}\
.ot-slide[data-slide=paper]{background:#fff;box-shadow:0 1px 3px rgb(0 0 0/.18),0 0 0 1px rgb(0 0 0/.05)}\
:root.dark .ot-slide[data-slide=paper]{background:rgb(255 255 255/.16);box-shadow:inset 0 1px 0 rgb(255 255 255/.18),0 6px 16px -8px #000}\
@media(prefers-color-scheme:dark){:root:not([data-theme]) .ot-slide[data-slide=paper]{background:rgb(255 255 255/.16);box-shadow:inset 0 1px 0 rgb(255 255 255/.18),0 6px 16px -8px #000}}\
.ot-slide[data-slide=ring]{border:2px solid;box-shadow:0 0 14px -2px currentColor,inset 0 0 10px -4px currentColor}\
.ot-slide[data-slide=aurora]{color:#fff;background:linear-gradient(110deg,#c2410c,#be185d,#6d28d9,#0369a1,#be185d,#c2410c) 0 50%/300% 100%;box-shadow:0 6px 20px -8px #be185d}\
[data-bar~=glide]>[aria-pressed=true],[data-bar~=glide]:not(:has(>[aria-pressed=true]))>:is(:hover,:focus-visible){anchor-name:--ot-bar}\
[data-bar~=glide]:has(>[aria-pressed=true])>:hover:not([aria-pressed=true],i){anchor-name:--ot-near}\
[data-bar~=glide]:has(>[aria-pressed=true],>:is(:hover,:focus-visible))>.ot-slide{opacity:1;position-anchor:--ot-bar;top:anchor(top);left:anchor(left);right:anchor(right);bottom:anchor(bottom)}\
[data-bar~=glide]:has(>[aria-pressed=true]):has(>:hover:not([aria-pressed=true]))>.ot-near{opacity:1;position-anchor:--ot-near;top:anchor(top);left:anchor(left);right:anchor(right);bottom:anchor(bottom)}\
[data-bar~=glide]>.ot-slide[data-slide=line]{height:3px;top:auto!important;border-radius:9px;background:currentColor;box-shadow:0 0 12px currentColor}\
[data-bar~=vertical]>.ot-slide[data-slide=line]{height:auto;width:3px;top:anchor(top)!important;right:auto!important}\
[data-way=on]{--ot-tail:1.4;--ot-lead:.75}[data-way=back]{--ot-tail:.75;--ot-lead:1.4}\
@supports not (anchor-name:--a){.ot-slide,.ot-near{display:none}[data-bar~=glide]>[aria-pressed=true]{color:inherit!important;box-shadow:inset 0 0 0 99px color-mix(in oklab,currentColor 14%,transparent)}}\
@media(prefers-reduced-motion:no-preference){.ot-slide{--ot-from:calc(var(--ot-speed,.42s)*var(--ot-tail,1));--ot-to:calc(var(--ot-speed,.42s)*var(--ot-lead,1));transition:top var(--ot-from) cubic-bezier(.3,1.25,.5,1),left var(--ot-from) cubic-bezier(.3,1.25,.5,1),right var(--ot-to) cubic-bezier(.3,1.25,.5,1),bottom var(--ot-to) cubic-bezier(.3,1.25,.5,1),opacity .2s}\
.ot-near{transition:top .25s ease-out,left .25s ease-out,right .25s ease-out,bottom .25s ease-out,opacity .2s}\
.ot-slide[data-slide=aurora]{animation:ot-aurora-slide 7s linear infinite}\
.ot-slide[data-pace]::after{content:\"\";position:absolute;inset:auto 14% 3px;height:2px;border-radius:9px;background:currentColor;opacity:.75;transform-origin:left;animation:ot-run-even var(--ot-auto) linear}.ot-slide[data-pace=odd]::after{animation-name:ot-run-odd}}"),
    ("compact", "[data-bar~=compact]>:not(i){max-width:14rem;overflow:hidden}[data-bar~=compact]:has(>[aria-pressed=true]):not(:hover,:focus-within)>:not([aria-pressed=true],i){max-width:0;padding-inline:0;border-width:0;opacity:0}\
[data-bar~=compact]:not(:hover,:focus-within){gap:0}\
@media(prefers-reduced-motion:no-preference){[data-bar~=compact]{transition:gap .4s}[data-bar~=compact]>:not(i){transition:max-width .5s cubic-bezier(.3,.9,.3,1),padding .4s,opacity .3s,color .25s}}"),
    ("swipe", "[data-bar~=swipe]{touch-action:pan-y}"),
    ("frame", "@property --ot-edge{syntax:\"<angle>\";inherits:false;initial-value:0deg}@keyframes ot-edge{to{--ot-edge:360deg}}\
[data-bar~=frame]::before{content:\"\";position:absolute;inset:0;padding:2px;border-radius:inherit;pointer-events:none;background:conic-gradient(from var(--ot-edge),#fb923c,#f472b6,#a78bfa,#38bdf8,#a78bfa,#f472b6,#fb923c);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}\
@media(prefers-reduced-motion:no-preference){[data-bar~=frame]::before{animation:ot-edge 5s linear infinite}}"),
    ("dock", "@media(hover:hover) and (prefers-reduced-motion:no-preference){[data-bar~=dock]>*{transition:scale .25s cubic-bezier(.34,1.56,.64,1);transform-origin:bottom}\
[data-bar~=dock]>:hover{scale:1.28;z-index:10}[data-bar~=dock]>:has(+:hover),[data-bar~=dock]>:hover+*{scale:1.12}}"),
    ("grow", "@media(hover:hover){[data-bar~=grow]>*{transition:flex-grow .4s cubic-bezier(.3,.9,.3,1)}[data-bar~=grow]>:is(:hover,:focus-visible){flex-grow:1.7}}\
@media(prefers-reduced-motion:reduce){[data-bar~=grow]>*{transition:none}}"),
    ("dim", "[data-bar~=dim]>*{transition:opacity .25s,scale .25s}[data-bar~=dim]:has(>:is(:hover,:focus-visible))>:not(:hover,:focus-visible,i){opacity:.45}"),
    ("appear", "@keyframes ot-enter{from{opacity:0;translate:0 .7em;scale:.85}}@media(prefers-reduced-motion:no-preference){[data-bar~=appear]>:not(i){animation:ot-enter .5s cubic-bezier(.34,1.56,.64,1) backwards}\
[data-bar~=appear]>:nth-child(2){animation-delay:.07s}[data-bar~=appear]>:nth-child(3){animation-delay:.14s}[data-bar~=appear]>:nth-child(4){animation-delay:.21s}[data-bar~=appear]>:nth-child(5){animation-delay:.28s}[data-bar~=appear]>:nth-child(n+6){animation-delay:.35s}}"),
    ("divided", "[data-bar~=divided]:not([data-bar~=glide])>*+*{box-shadow:-1px 0 color-mix(in oklab,currentColor 35%,transparent)}"),
    ("phone_stack", "@media(max-width:639px){[data-bar~=phone_stack]{display:flex;flex-direction:column;align-items:stretch;gap:.5rem;width:100%}[data-bar~=phone_stack]>:not(i){margin:0;border-radius:.75rem}}"),
    ("scroll", "[data-bar~=scroll]{max-width:100%;flex-wrap:nowrap;overflow-x:auto;scroll-snap-type:x proximity;scrollbar-width:none}[data-bar~=scroll]>:not(i){flex:none;scroll-snap-align:center}"),
    ("pick", "[data-bar~=pick]>[aria-pressed=true]{box-shadow:inset 0 0 0 99px color-mix(in oklab,currentColor 18%,transparent)}[data-bar~=pick]>*{transition:box-shadow .25s,scale .2s,background-color .2s}"),
];

pub fn bar_css(names: &[&str]) -> Option<String> {
    (!names.is_empty()).then(|| BARS.iter().filter(|(name, _)| names.contains(name)).map(|(_, style)| *style).collect())
}

pub fn css(names: &[&str]) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let mut inside = String::from(LAYER);
    let mut outside = String::new();
    let mut add = |style: &str, keys: &str| {
        inside.push_str(style);
        outside.push_str(keys);
    };
    if names.iter().any(|name| aimed(name)) {
        add(ZONES, "");
    }
    if names.contains(&"tilt") || names.contains(&"magnetic") {
        add(LEAN, "");
    }
    if names.contains(&"shimmer") || names.contains(&"glint") {
        add(SHEEN, "");
    }
    for name in names {
        match *name {
            "ripple" => add(RIPPLE, ""),
            "spotlight" => add(LIGHT, LIGHT_VARS),
            "beam" => add(BEAM, BEAM_VARS),
            "aurora" => add(AURORA, AURORA_KEYS),
            "pulse" => add(PULSE, PULSE_KEYS),
            "shimmer" => add(SHIMMER, SHIMMER_KEYS),
            "glint" => add(GLINT, ""),
            "neon" => add(NEON, ""),
            "burst" => add(BURST, ""),
            "roll" => add(ROLL, ""),
            "gauge" => add(GAUGE, ""),
            "phases" => add(PHASES, PHASE_KEYS),
            "liquid" => add(LIQUID, ""),
            "sparkle" => add(SPARKLE, SPARKLE_KEYS),
            "jelly" => add(JELLY, JELLY_KEYS),
            "glitch" => add(GLITCH, GLITCH_KEYS),
            "appear" => add(APPEAR, ""),
            "fill" => add(FILLED, FILLED_KEYS),
            "bump" => add(BUMP, BUMP_KEYS),
            "swap" => add(&format!("{STACK}{SWAP}{SHOWN}"), ""),
            "sky" => add(&format!("{STACK}{SKY}{SHOWN}"), ""),
            "cycle" => add(&format!("{STACK}{CYCLE}{SHOWN}"), ""),
            _ => {}
        }
    }
    Some(format!("{outside}@layer components{{{inside}}}"))
}

pub fn hold_rule(seconds: f64) -> String {
    format!("@layer components{{.ot-gauge[data-pace=\"{seconds}s\"] :is(path,circle){{transition-duration:{seconds}s}}}}")
}

pub fn motion(name: &str, always: bool) -> Option<(&'static str, String)> {
    let (name, pace, frames) = MOTIONS.iter().find(|(known, ..)| *known == name)?;
    let when = if always { "" } else { ":is(:hover,:focus-visible)" };
    let part = if *name == "draw" { " svg *" } else { "" };
    let origin = if *name == "swing" { ";transform-origin:50% 0" } else { "" };
    let times = if always { " infinite" } else { "" };
    Some((name, format!("@keyframes ot-m-{name}{{{frames}}}@layer components{{@media(prefers-reduced-motion:no-preference){{[data-motion={name}]{when}>.ot-icon{part}{{animation:ot-m-{name} {pace}{times}{origin}}}}}}}")))
}

pub fn ring(level: f64) -> Visual {
    Visual::Svg(format!("<svg viewBox=\"0 0 40 40\" fill=\"none\" aria-hidden=\"true\"><circle cx=\"20\" cy=\"20\" r=\"18.8\" stroke-width=\"2.4\" stroke-linecap=\"butt\" stroke-dasharray=\"118.2\" stroke-dashoffset=\"{:.1}\" transform=\"rotate(-90 20 20)\"/></svg>", 118.2 * (1.0 - level / 100.0)))
}

pub fn fill(level: f64) -> Visual {
    Visual::Svg(format!("<svg viewBox=\"0 0 100 10\" preserveAspectRatio=\"none\" fill=\"none\" aria-hidden=\"true\"><path d=\"M0 5H100\" stroke-width=\"10\" stroke-dasharray=\"100\" stroke-dashoffset=\"{:.1}\"/></svg>", 100.0 - level))
}

pub fn aimed(name: &str) -> bool {
    matches!(name, "ripple" | "spotlight" | "tilt" | "magnetic")
}

pub fn layer(name: &str) -> Option<&'static str> {
    Some(match name {
        "ripple" => "ot-l ot-wave",
        "spotlight" => "ot-l ot-light",
        "beam" => "ot-l ot-beam",
        "aurora" => "ot-l ot-aurora",
        "pulse" => "ot-l ot-ring",
        "shimmer" => "ot-l ot-sheen ot-shimmer",
        "glint" => "ot-l ot-sheen ot-glint",
        "burst" => "ot-l ot-burst",
        "liquid" => "ot-l ot-liquid",
        "sparkle" => "ot-l ot-sparkle",
        _ => return None,
    })
}
