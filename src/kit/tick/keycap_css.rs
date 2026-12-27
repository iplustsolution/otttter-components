use super::badge_css::layered;
use crate::kit::many_css::hex;

const TURN: &str = "@property --kc-turn{syntax:\"<angle>\";inherits:true;initial-value:0deg}@property --kc-spin{syntax:\"<angle>\";inherits:true;initial-value:0deg}";

const BASE: &str = r#".ot-kc{--kc-h:#ea580c;--kc-dim:color-mix(in oklab,var(--kc-m) 68%,transparent);--kc-ff:ui-sans-serif,system-ui,-apple-system,"Segoe UI",sans-serif;position:relative;gap:.5em;color:inherit}.ot-kc-set{display:inline-flex;flex-wrap:wrap;align-items:center;gap:.25rem}.ot-kc-k{position:relative;flex:none}
.ot-kc-t{position:relative;z-index:1;display:inline-flex;align-items:center;justify-content:center;gap:.35em}.ot-kc-i{display:inline-grid;flex:none;place-items:center}.ot-kc-i svg{width:1.15em;height:1.15em}
@media(forced-colors:active){.ot-kc-k,.ot-kc-c{border:1px solid CanvasText}}
"#;

const SIZES: [(&str, &str); 6] = [
    ("xs", ".ot-kc[data-size=xs]{--kc-u:1.25rem;--kc-f:.625rem}"),
    ("sm", ".ot-kc[data-size=sm]{--kc-u:1.5rem;--kc-f:.7rem}"),
    ("md", ".ot-kc[data-size=md]{--kc-u:1.75rem;--kc-f:.75rem}"),
    ("lg", ".ot-kc[data-size=lg]{--kc-u:2rem;--kc-f:.875rem}"),
    ("xl", ".ot-kc[data-size=xl]{--kc-u:2.5rem;--kc-f:1rem}"),
    ("giant", ".ot-kc[data-size=giant]{--kc-u:clamp(3rem,13vw,4.75rem);--kc-f:clamp(1.05rem,4.4vw,1.6rem);--kc-dip:3px}.ot-kc[data-size=giant] .ot-kc-set{gap:.6rem}"),
];

const FULL: &str = r#".ot-kc{--kc-spring:linear(0,.34 8%,.86 19%,1.05 29%,1.07 36%,1.015 52%,.995 68%,1);--kc-line:color-mix(in oklab,var(--kc-m) 11%,transparent);--kc-wash:color-mix(in oklab,var(--kc-m) 5%,transparent);--kc-deep:color-mix(in oklab,var(--kc-h) 68%,var(--kc-m));--kc-good:color-mix(in oklab,#047857 calc(var(--kc-day)*100%),#34d399);--kc-bad:color-mix(in oklab,#b91c1c calc(var(--kc-day)*100%),#fca5a5);--kc-warn:color-mix(in oklab,#92400e calc(var(--kc-day)*100%),#fcd34d)}
@media(prefers-reduced-motion:reduce){.ot-kc *{transition-duration:.01s!important}}
@media(forced-colors:active){.ot-kc :is([data-on],[data-lit]){background:Highlight!important;color:HighlightText!important}}
@media print{.ot-kc *{animation:none!important}}
"#;

const MOVE: &str = r#".ot-kc{--kc-dip:2px}.ot-kc-k{--n:0;transition:translate .32s var(--kc-spring),box-shadow .2s,background-color .2s,color .2s,opacity .25s,filter .25s}
.ot-kc-k::after{content:"";position:absolute;inset:-1px;border-radius:inherit;background:color-mix(in oklab,var(--kc-h) 20%,transparent);box-shadow:inset 0 0 0 1.5px var(--kc-h);opacity:0;transition:opacity .35s;pointer-events:none}
.ot-kc-k[data-on]{translate:0 var(--kc-dip);transition-duration:.05s}.ot-kc-k[data-on]::after{opacity:1;transition-duration:.05s}
.ot-kc-k[data-done]::after{opacity:1;background:color-mix(in oklab,var(--kc-good) 18%,transparent);box-shadow:inset 0 0 0 1.5px var(--kc-good)}
.ot-kc-k[data-n="1"]{--n:1}.ot-kc-k[data-n="2"]{--n:2}.ot-kc-k[data-n="3"]{--n:3}.ot-kc-k[data-n="4"]{--n:4}.ot-kc-k[data-n="5"]{--n:5}.ot-kc-k[data-n="6"]{--n:6}.ot-kc-k[data-n="7"]{--n:7}
"#;

const BETWEEN: &str = ".ot-kc-s{color:var(--kc-dim);font-size:max(.7rem,calc(var(--kc-f)*.92));font-weight:500}.ot-kc-s:empty{display:none}\n";
const LABEL: &str = ".ot-kc-label{font-size:.875rem;font-weight:500;line-height:1.35}\n";
const HINT: &str = ".ot-kc-hint{display:block;color:var(--kc-dim);font-size:.75rem;font-weight:400;line-height:1.35}\n";

const BUTTON: &str = r#".ot-kc[data-off]{opacity:.5;filter:grayscale(.6)}button.ot-kc{padding:.35rem .5rem;border-radius:.75rem;color:var(--kc-m);cursor:pointer;touch-action:manipulation;user-select:none;-webkit-touch-callout:none;outline-color:var(--kc-h);transition:background-color .2s}button.ot-kc:hover{background-color:var(--kc-wash)}button.ot-kc:disabled{cursor:not-allowed}
button.ot-kc:not(:disabled):active .ot-kc-k{translate:0 var(--kc-dip);transition-duration:.05s}
"#;

const BOTH: &str = r#".ot-kc-both{display:inline-flex;align-items:center;overflow:hidden;font-family:Zapfino,"Times New Roman",serif;white-space:nowrap}.ot-kc-both>*{font-family:var(--kc-ff)}.ot-kc-t:has(>.ot-kc-both){gap:0}
.ot-kc-both[data-os=a]{max-width:clamp(0px,calc((1ch - .85em)*999),9em)}.ot-kc-both[data-os=b]{max-width:clamp(0px,calc((.85em - 1ch)*999),9em)}
@supports(-webkit-touch-callout:none){.ot-kc-both[data-os=a]{max-width:9em}.ot-kc-both[data-os=b]{max-width:0}}
"#;

const CAP: &str = r#".ot-kc-x{--kc-w:1;--k:color-mix(in oklab,#fcfbfa calc(var(--kc-day)*100%),#33302d);--kt:oklch(from var(--k) clamp(.2,calc((.6 - l)*1000),.98) .008 60);display:inline-flex;box-sizing:border-box;align-items:center;justify-content:center;min-width:calc(var(--kc-u)*var(--kc-w));height:var(--kc-u);padding:0 .55em;border-radius:.45em;color:var(--kt);font:600 var(--kc-f)/1 var(--kc-ff);white-space:nowrap}
.ot-kc[data-hue]:not([data-hue=ink]) .ot-kc-x,.ot-kc-x[data-hue]{--k:var(--kc-h)}.ot-kc[data-hue=ink] .ot-kc-x{--k:color-mix(in oklab,#292524 calc(var(--kc-day)*100%),#f5f5f4)}
.ot-kc[data-round=none] .ot-kc-x{border-radius:.12em}.ot-kc[data-round=full] .ot-kc-x{border-radius:9em}.ot-kc[data-round=xl] .ot-kc-x{border-radius:.75em}
"#;

const SKINS: [(&str, &str); 11] = [
    ("mac", r#"[data-skin=mac] .ot-kc-x{background:linear-gradient(180deg,color-mix(in oklab,var(--k) 94%,#fff),color-mix(in oklab,var(--k) 96%,#000));box-shadow:0 0 0 .5px rgb(0 0 0/.3),inset 0 1px 0 rgb(255 255 255/calc(.1 + var(--kc-day)*.8)),inset 0 -1px 1px rgb(0 0 0/.07),0 1px 0 rgb(0 0 0/.24),0 2px 4px -1px rgb(0 0 0/.28)}.ot-kc[data-skin=mac]{--kc-dip:1px}[data-skin=mac] .ot-kc-x[data-on]{box-shadow:0 0 0 .5px rgb(0 0 0/.36),inset 0 1px 2px rgb(0 0 0/.16)}
"#),
    ("mech", r#".ot-kc[data-skin=mech]{--kc-dip:calc(var(--kc-u)*.11)}[data-skin=mech] .ot-kc-x{min-width:calc(var(--kc-u)*1.42*var(--kc-w));height:calc(var(--kc-u)*1.42);padding:0 1.05em;border-radius:.5em;background:linear-gradient(90deg,rgb(255 255 255/.2),transparent 16% 84%,rgb(0 0 0/.16)),linear-gradient(180deg,rgb(255 255 255/.22),transparent 26% 70%,rgb(0 0 0/.18)),color-mix(in oklab,var(--k) 82%,#000);box-shadow:inset 0 0 0 .5px rgb(0 0 0/.34),inset 0 1px 0 rgb(255 255 255/.32),0 calc(var(--kc-u)*.09) 0 color-mix(in oklab,var(--k) 52%,#000),0 calc(var(--kc-u)*.2) calc(var(--kc-u)*.3) rgb(0 0 0/.36)}
[data-skin=mech] .ot-kc-x::before{content:"";position:absolute;inset:calc(var(--kc-u)*.09) calc(var(--kc-u)*.2) calc(var(--kc-u)*.31);border-radius:.42em;background:radial-gradient(110% 85% at 50% 118%,rgb(255 255 255/.3),transparent 62%),linear-gradient(180deg,color-mix(in oklab,var(--k) 91%,#000),var(--k) 55%,color-mix(in oklab,var(--k) 90%,#fff));box-shadow:inset 0 1px 0 rgb(255 255 255/.42),inset 0 -1px 1px rgb(0 0 0/.1),0 1px 2px rgb(0 0 0/.18)}[data-skin=mech] .ot-kc-t{translate:0 calc(var(--kc-u)*-.11)}[data-skin=mech] .ot-kc-set{gap:.3rem .22rem;padding-bottom:calc(var(--kc-u)*.1)}
[data-skin=mech] .ot-kc-x[data-on]{box-shadow:inset 0 0 0 .5px rgb(0 0 0/.4),inset 0 1px 0 rgb(255 255 255/.24),0 0 0 color-mix(in oklab,var(--k) 52%,#000),0 calc(var(--kc-u)*.04) calc(var(--kc-u)*.08) rgb(0 0 0/.4)}
"#),
    ("pudding", r#".ot-kc[data-skin=pudding]{--kc-dip:calc(var(--kc-u)*.1)}[data-skin=pudding] .ot-kc-x{--kt:#fff;min-width:calc(var(--kc-u)*1.42*var(--kc-w));height:calc(var(--kc-u)*1.42);padding:0 1.05em;border-radius:.5em;background:linear-gradient(180deg,color-mix(in oklab,var(--kc-h) 55%,#fff),var(--kc-h));box-shadow:inset 0 1px 0 rgb(255 255 255/.7),inset 0 0 .5em rgb(255 255 255/.35),0 calc(var(--kc-u)*.08) 0 color-mix(in oklab,var(--kc-h) 62%,#000),0 0 calc(var(--kc-u)*.55) color-mix(in oklab,var(--kc-h) 60%,transparent)}
[data-skin=pudding] .ot-kc-x::before{content:"";position:absolute;inset:calc(var(--kc-u)*.06) calc(var(--kc-u)*.17) calc(var(--kc-u)*.34);border-radius:.42em;background:linear-gradient(180deg,#1a1715,#34302c);box-shadow:inset 0 -1px 0 rgb(255 255 255/.14),0 1px 3px rgb(0 0 0/.35)}[data-skin=pudding] .ot-kc-t{translate:0 calc(var(--kc-u)*-.14)}[data-skin=pudding] .ot-kc-set{gap:.3rem .25rem;padding-bottom:calc(var(--kc-u)*.1)}[data-skin=pudding] .ot-kc-x[data-on]{filter:brightness(1.16) saturate(1.2)}
"#),
    ("neon", r#"[data-skin=neon] .ot-kc-x{--kn:color-mix(in oklab,var(--kc-h) 72%,#fff);background:color-mix(in oklab,var(--kc-h) 12%,#0c0a12);color:color-mix(in oklab,var(--kc-h) 36%,#fff);box-shadow:inset 0 0 0 1.5px var(--kn),inset 0 0 .8em color-mix(in oklab,var(--kc-h) 38%,transparent),0 0 .9em color-mix(in oklab,var(--kc-h) 55%,transparent);text-shadow:0 0 .6em var(--kc-h)}[data-skin=neon] .ot-kc-x[data-on]{background:var(--kc-h);box-shadow:inset 0 0 0 1.5px #fff,0 0 1.8em var(--kc-h)}
"#),
    ("clay", r#"[data-skin=clay] .ot-kc-x{--k:color-mix(in oklab,var(--kc-h) calc(34% + (1 - var(--kc-day))*22%),color-mix(in oklab,#fff calc(var(--kc-day)*100%),#292524));padding:0 .8em;height:calc(var(--kc-u)*1.18);min-width:calc(var(--kc-u)*1.18*var(--kc-w));border-radius:.85em;background:var(--k);box-shadow:inset .12em .16em .3em rgb(255 255 255/.5),inset -.12em -.2em .35em color-mix(in oklab,var(--kc-h) 46%,transparent),0 .3em .7em color-mix(in oklab,var(--kc-h) 34%,transparent)}[data-skin=clay] .ot-kc-x[data-on]{box-shadow:inset .14em .2em .4em color-mix(in oklab,var(--kc-h) 60%,transparent),inset -.08em -.1em .2em rgb(255 255 255/.35)}
"#),
    ("terminal", r#"[data-skin=terminal] .ot-kc-x{--kn:#4ade80;padding:0 .6em;border-radius:.2em;background:#07130c;color:var(--kn);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--kn) 62%,transparent),inset 0 0 1em color-mix(in oklab,var(--kn) 14%,transparent);font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-weight:500}[data-skin=terminal] .ot-kc-both>*{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}[data-skin=terminal] .ot-kc-x[data-on]{background:var(--kn);color:#07130c}[data-skin=terminal] .ot-kc-x::after{display:none}
"#),
    ("typewriter", r#".ot-kc[data-skin=typewriter]{--kc-dip:calc(var(--kc-u)*.14)}[data-skin=typewriter] .ot-kc-x{--kt:#fdf6e3;min-width:calc(var(--kc-u)*1.42*var(--kc-w));height:calc(var(--kc-u)*1.42);padding:0 1.05em;border-radius:9em;background:conic-gradient(from 210deg,#f5f5f4,#8f8781,#fafaf9,#a8a29e,#e7e5e4,#79716b,#f5f5f4);box-shadow:0 0 0 .5px rgb(0 0 0/.5),0 calc(var(--kc-u)*.1) 0 #57534e,0 calc(var(--kc-u)*.24) calc(var(--kc-u)*.3) rgb(0 0 0/.4);font-family:ui-serif,Georgia,serif}[data-skin=typewriter] .ot-kc-both>*{font-family:ui-serif,Georgia,serif}[data-skin=typewriter] .ot-kc-x::before{content:"";position:absolute;inset:calc(var(--kc-u)*.11);border-radius:inherit;background:radial-gradient(70% 46% at 50% 14%,rgb(255 255 255/.34),transparent 70%),radial-gradient(circle at 50% 40%,#3b3632,#14110f 78%);box-shadow:inset 0 .12em .3em #000}
.ot-kc[data-skin=typewriter][data-hue]:not([data-hue=ink]) .ot-kc-x::before,[data-skin=typewriter] .ot-kc-x[data-hue]::before{background:radial-gradient(70% 46% at 50% 14%,rgb(255 255 255/.4),transparent 70%),radial-gradient(circle at 50% 40%,color-mix(in oklab,var(--kc-h) 82%,#000),color-mix(in oklab,var(--kc-h) 48%,#000) 78%)}[data-skin=typewriter] .ot-kc-x[data-on]{box-shadow:0 0 0 .5px rgb(0 0 0/.5),0 1px 2px rgb(0 0 0/.5)}
"#),
    ("crystal", r#"[data-skin=crystal] .ot-kc-x{color:var(--kc-m);border-radius:.55em;background:linear-gradient(150deg,rgb(255 255 255/calc(.3 + var(--kc-day)*.5)),color-mix(in oklab,var(--kc-h) 10%,rgb(255 255 255/.06)) 55%,rgb(255 255 255/calc(.08 + var(--kc-day)*.3)));box-shadow:inset 0 0 0 1px rgb(255 255 255/calc(.18 + var(--kc-day)*.4)),inset 0 1px 1px rgb(255 255 255/.8),inset 0 -.3em .6em color-mix(in oklab,var(--kc-h) 14%,transparent),0 0 0 .5px color-mix(in oklab,var(--kc-m) 22%,transparent),0 .3em .8em -.15em rgb(0 0 0/.25);backdrop-filter:blur(10px) saturate(1.6)}
"#),
    ("metal", r#"[data-skin=metal] .ot-kc-x{--k:#d6d3d1;border-radius:.35em;background:linear-gradient(180deg,rgb(255 255 255/.75),transparent 45%,rgb(0 0 0/.16)),repeating-linear-gradient(90deg,rgb(255 255 255/.1) 0 1px,transparent 1px 3px),var(--k);box-shadow:inset 0 0 0 1px rgb(255 255 255/.4),0 0 0 .5px rgb(0 0 0/.45),0 2px 0 -.5px color-mix(in oklab,var(--k) 45%,#000),0 4px 7px -2px rgb(0 0 0/.42)}[data-skin=metal] .ot-kc-v,[data-skin=metal] .ot-kc-i{filter:drop-shadow(0 1px 0 rgb(255 255 255/.35))}[data-skin=metal] .ot-kc-x[data-on]{box-shadow:0 0 0 .5px rgb(0 0 0/.5),inset 0 1px 3px rgb(0 0 0/.35)}
"#),
    ("minimal", r#"[data-skin=minimal] .ot-kc-x{min-width:0;height:auto;padding:0;background:none;color:var(--kc-dim);font-weight:500}.ot-kc[data-skin=minimal]{--kc-dip:1px}[data-skin=minimal] .ot-kc-set{gap:.18em}[data-skin=minimal] .ot-kc-x::after{display:none}[data-skin=minimal] .ot-kc-x[data-on],.ot-kc[data-skin=minimal][data-hue] .ot-kc-x{color:var(--kc-deep)}[data-skin=minimal] .ot-kc-x[data-done]{color:var(--kc-good)}
"#),
    ("inline", r#".ot-kc[data-skin=inline]{--kc-f:.8em;--kc-dip:1px;display:inline;gap:0}[data-skin=inline] .ot-kc-set{display:inline-flex;gap:.18em;margin-inline:.12em;vertical-align:baseline}[data-skin=inline] .ot-kc-x{min-width:1.7em;height:1.6em;margin-block:-.3em;padding:0 .42em;border-radius:.38em;background:color-mix(in oklab,var(--kc-m) 5%,var(--kc-p));color:inherit;box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--kc-m) 17%,transparent),inset 0 -1.5px 0 color-mix(in oklab,var(--kc-m) 13%,transparent);font-size:.8em}.ot-kc[data-skin=inline][data-hue] .ot-kc-x{color:var(--kc-deep);background:color-mix(in oklab,var(--kc-h) 12%,var(--kc-p))}[data-skin=inline] .ot-kc-s{margin-inline:.15em;font-size:.86em}
"#),
];

const TOP: &str = ".ot-kc-t:has(>.ot-kc-top){flex-direction:column;gap:.1em}.ot-kc-top{opacity:.78;font-size:.76em}.ot-kc-top~*{font-size:.84em}\n";
const BUMP: &str = ".ot-kc-k[data-bump] .ot-kc-t::after{content:\"\";position:absolute;top:calc(100% + .16em);left:50%;width:.72em;height:2px;border-radius:9px;background:currentColor;opacity:.55;translate:-50% 0}\n";
const GLOW: &str = ".ot-kc[data-glow] .ot-kc-k{filter:drop-shadow(0 .12em .5em color-mix(in oklab,var(--kc-h) 72%,transparent))}\n";
const TIP: &str = r#".ot-kc-tip{position:absolute;bottom:calc(100% + .5rem);left:50%;z-index:30;width:max-content;max-width:min(16rem,70vw);padding:.4rem .6rem;border-radius:.55rem;background:#1c1917;box-shadow:0 0 0 1px rgb(255 255 255/.12),0 .6rem 1.5rem -.4rem rgb(0 0 0/.45);color:#fafaf9;font-size:.75rem;font-weight:500;line-height:1.35;text-align:center;opacity:0;translate:-50% .3rem;scale:.96;transform-origin:50% 100%;transition:opacity .16s,translate .28s var(--kc-spring),scale .28s var(--kc-spring);pointer-events:none}.ot-kc-tip::after{content:"";position:absolute;top:100%;left:50%;border:5px solid transparent;border-top-color:#1c1917;translate:-50% -1px}.ot-kc:is(:hover,:focus-visible)>.ot-kc-tip{opacity:1;translate:-50% 0;scale:1}
"#;
const HOVER: &str = ".ot-kc[data-hover]:hover .ot-kc-k{translate:0 var(--kc-dip);transition-delay:calc(var(--n)*50ms)}\n";
const ROW: &str = ":is(a,button,li,tr,label,summary,.group,[role=option],[role=menuitem]):is(:hover,:focus-visible) .ot-kc[data-row] .ot-kc-k{translate:0 var(--kc-dip);transition-delay:calc(var(--n)*50ms)}:is(a,button,li,tr,label,summary,.group,[role=option],[role=menuitem]):is(:hover,:focus-visible) .ot-kc[data-row] .ot-kc-k::after{opacity:.75;transition-delay:calc(var(--n)*50ms)}\n";
const PRESS: &str = "@keyframes ot-kc-tap{0%,34%,100%{translate:0 0}9%,22%{translate:0 var(--kc-dip)}}@keyframes ot-kc-tint{0%,40%,100%{opacity:0}9%,22%{opacity:1}}@media(prefers-reduced-motion:no-preference){.ot-kc[data-press] .ot-kc-k{animation:ot-kc-tap 2.8s ease-in-out calc(.4s + var(--n)*.24s) infinite}.ot-kc[data-press] .ot-kc-k::after{animation:ot-kc-tint 2.8s ease-in-out calc(.4s + var(--n)*.24s) infinite}}\n";
const RGB: &str = "@keyframes ot-kc-rgb{to{--kc-spin:360deg}}.ot-kc[data-rgb] :is(.ot-kc-k,.ot-kc-r){--kc-h:oklch(.68 .21 calc(var(--kc-spin) + var(--n,0)*46deg))}@media(prefers-reduced-motion:no-preference){.ot-kc[data-rgb]{animation:ot-kc-rgb 7s linear infinite}}\n";
const RING: &str = r#"button.ot-kc[data-hold]{padding:.5rem .75rem;border-radius:.95rem;box-shadow:inset 0 0 0 1px var(--kc-line)}.ot-kc-ring{position:absolute;inset:-1.5px;padding:3px;border-radius:inherit;background:conic-gradient(var(--kc-h) var(--kc-turn),transparent 0);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);pointer-events:none}.ot-kc[data-hold]{transition:--kc-turn .3s ease-out,background-color .2s}.ot-kc[data-holding]{--kc-turn:360deg;transition:--kc-turn var(--kc-hold) linear}
"#;
const FLASH: &str = "@keyframes ot-kc-good{from{box-shadow:0 0 0 0 color-mix(in oklab,var(--kc-good) 60%,transparent)}to{box-shadow:0 0 0 .8rem transparent}}@keyframes ot-kc-bad{20%,60%{translate:-4px 0}40%,80%{translate:4px 0}}@media(prefers-reduced-motion:no-preference){button.ot-kc[data-flash=good]{animation:ot-kc-good .5s ease-out}span.ot-kc[data-flash=bad] .ot-kc-set,.ot-kc-quiz[data-flash=bad] .ot-kc-set{animation:ot-kc-bad .36s ease-in-out}}\n";
const TELL: &str = r#"@keyframes ot-kc-in{from{opacity:0;translate:0 .3rem}}.ot-kc-tell{display:inline-flex;align-items:center;gap:.3em;margin:0;color:var(--kc-dim);font-size:.8125rem;font-weight:500;line-height:1.4}.ot-kc-tell[data-tone=good],.ot-kc-tell[data-tone=count]{color:var(--kc-good)}.ot-kc-tell[data-tone=bad]{color:var(--kc-bad)}@media(prefers-reduced-motion:no-preference){.ot-kc-tell{animation:ot-kc-in .22s ease-out}}
"#;
const TIME: &str = "@keyframes ot-kc-out{to{scale:0 1}}.ot-kc-time{position:absolute;right:.5rem;bottom:-1px;left:.5rem;height:2px;border-radius:9px;background:var(--kc-good);transform-origin:0 50%;animation:ot-kc-out var(--kc-wait) linear forwards}\n";
const EYES: &str = r#"@keyframes ot-kc-see{to{outline-color:transparent}}.ot-kc-eye{position:absolute;top:0;left:0;width:1px;height:1px;opacity:0;pointer-events:none;animation:ot-kc-see 1ms!important}
html:not(:has(:is(input:not([type=button],[type=submit],[type=reset],[type=image],[type=checkbox],[type=radio],[type=range],[type=color],[type=file]),textarea,select,[contenteditable]:not([contenteditable=false])):focus)) .ot-kc-eye[data-eye=a],html:has(:is(input:not([type=button],[type=submit],[type=reset],[type=image],[type=checkbox],[type=radio],[type=range],[type=color],[type=file]),textarea,select,[contenteditable]:not([contenteditable=false])):focus) .ot-kc-eye[data-eye=b],html:not(:has(input:is([type=password],[autocomplete*=password],[autocomplete=one-time-code]):focus)) .ot-kc-eye[data-eye=c],html:has(input:is([type=password],[autocomplete*=password],[autocomplete=one-time-code]):focus) .ot-kc-eye[data-eye=d],.ot-kc:focus-within>.ot-kc-eye[data-eye=e]{animation:none!important}
"#;

const HEAD: &str = r#".ot-kc-head{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:.75rem 1.25rem;min-width:0}.ot-kc-words{flex:1 1 11rem;min-width:0}.ot-kc-title{margin:0;color:var(--kc-m);font-size:1rem;font-weight:650;letter-spacing:-.012em;line-height:1.35}.ot-kc-text{margin:.15rem 0 0;color:var(--kc-dim);font-size:.875rem;line-height:1.45}.ot-kc-none{margin:0;padding:1.75rem 1rem;color:var(--kc-dim);font-size:.875rem;text-align:center}
"#;
const TOOL: &str = r#".ot-kc-tool{display:inline-flex;align-items:center;gap:.4em;height:1.9rem;padding:0 .7rem;border-radius:.55rem;background:var(--kc-wash);box-shadow:inset 0 0 0 1px var(--kc-line);color:var(--kc-m);font-size:.8125rem;font-weight:550;white-space:nowrap;cursor:pointer;transition:background-color .15s,scale .2s var(--kc-spring)}.ot-kc-tool:hover{background:var(--kc-line)}.ot-kc-tool:active{scale:.97}.ot-kc-tool:focus-visible{outline:2px solid var(--kc-h);outline-offset:2px}.ot-kc-tool:disabled{opacity:.5;cursor:default}
"#;

const SHEET: &str = r#".ot-kc.ot-kc-sheet{display:grid;grid-template-columns:minmax(0,1fr);gap:1.1rem;width:100%;min-width:0;color:var(--kc-m);container-type:inline-size;contain-intrinsic-inline-size:min(26rem,100vw - 9rem)}.ot-kc-sheet:not([data-bare]){padding:1.15rem 1.25rem;border-radius:1.15rem;background:var(--kc-p);box-shadow:0 0 0 1px var(--kc-line),inset 0 1px 0 rgb(255 255 255/.06),0 1px 2px rgb(0 0 0/.05),0 1rem 2.25rem -1.25rem rgb(0 0 0/.24)}
.ot-kc-groups{column-width:17rem;column-gap:2.25rem;min-width:0}.ot-kc-sheet[data-cols="1"] .ot-kc-groups{columns:1}@container(min-width:34rem){.ot-kc-sheet[data-cols="2"] .ot-kc-groups{columns:2}}@container(min-width:48rem){.ot-kc-sheet[data-cols="3"] .ot-kc-groups{columns:3}.ot-kc-sheet[data-cols="4"] .ot-kc-groups{columns:4}}
.ot-kc-groups{margin-bottom:-1.1rem}.ot-kc-group{break-inside:avoid;padding-bottom:1.1rem}.ot-kc-name{margin:0;padding:.1rem 0 .35rem;color:var(--kc-dim);font-size:.75rem;font-weight:600}.ot-kc-sheet[data-hue]:not([data-hue=ink]) .ot-kc-name{color:var(--kc-deep)}
.ot-kc-list{margin:0;padding:0;list-style:none}.ot-kc-item{position:relative}.ot-kc-line{display:flex;align-items:center;gap:.6rem;width:100%;min-height:2.35rem;padding:.3rem 0;color:inherit;font-size:.875rem;text-align:start}.ot-kc-sheet[data-dense] .ot-kc-line{min-height:1.9rem;padding:.1rem 0}
.ot-kc-item::before{content:"";position:absolute;inset:0 -.6rem;border-radius:.6rem;background:var(--kc-wash);opacity:0;transition:opacity .18s;pointer-events:none}.ot-kc-item:is(:hover,[data-lit])::before{opacity:1}.ot-kc-item[data-lit]::before{background:color-mix(in oklab,var(--kc-h) 13%,transparent)}.ot-kc-line>*{position:relative}.ot-kc-item[data-off]{opacity:.45}
.ot-kc-what{flex:0 1 auto;min-width:0;line-height:1.35;overflow-wrap:anywhere}.ot-kc-dots{flex:1;min-width:.75rem}.ot-kc-sheet[data-dots] .ot-kc-dots{align-self:flex-end;height:1px;margin-bottom:.95em;background:radial-gradient(circle,color-mix(in oklab,var(--kc-m) 34%,transparent) .9px,transparent 1.1px) 0 50%/7px 3px repeat-x;min-height:3px}.ot-kc-sheet .ot-kc-set{flex:none;max-width:62%;justify-content:flex-end}.ot-kc-unset{color:var(--kc-dim)}
.ot-kc-tile{display:grid;flex:none;place-items:center;width:1.75rem;height:1.75rem;border-radius:.5rem;background:var(--kc-wash);color:var(--kc-dim)}.ot-kc-tile svg{width:1rem;height:1rem}.ot-kc-badge{margin-inline-start:.45rem;padding:.1rem .4rem;border-radius:9rem;background:color-mix(in oklab,var(--kc-h) 14%,transparent);color:var(--kc-deep);font-size:.68rem;font-weight:650}
.ot-kc-sheet[data-divided] .ot-kc-item+.ot-kc-item{border-top:1px solid var(--kc-line)}.ot-kc-sheet[data-striped] .ot-kc-item:nth-child(odd)::before{opacity:.8}.ot-kc-go{cursor:pointer}.ot-kc-go:focus-visible{outline:2px solid var(--kc-h);outline-offset:3px;border-radius:.4rem}.ot-kc-go:disabled{cursor:not-allowed}
.ot-kc-find{position:relative;display:flex;flex:0 1 15rem;align-items:center;min-width:min(100%,11rem);color:var(--kc-dim)}.ot-kc-find>.ot-kc-i{position:absolute;left:.7rem;pointer-events:none}.ot-kc-find svg{width:.95rem;height:.95rem}.ot-kc-input{width:100%;height:2.25rem;padding:0 .7rem 0 2.1rem;border-radius:.65rem;border:0;background:var(--kc-wash);box-shadow:inset 0 0 0 1px var(--kc-line);color:var(--kc-m);font-size:.875rem;outline:none;transition:box-shadow .18s}.ot-kc-input::placeholder{color:var(--kc-dim)}.ot-kc-input:focus{box-shadow:inset 0 0 0 1.5px var(--kc-h),0 0 0 4px color-mix(in oklab,var(--kc-h) 16%,transparent)}
"#;

const RECORD: &str = r#".ot-kc.ot-kc-rec{display:grid;grid-template-columns:minmax(0,1fr);gap:.45rem;width:100%;max-width:28rem;color:var(--kc-m)}.ot-kc-field{position:relative;display:flex;align-items:center;gap:.35rem;min-height:3rem;padding:.4rem .5rem .4rem .75rem;border-radius:.9rem;background:var(--kc-p);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--kc-m) 17%,transparent),inset 0 1px 3px rgb(0 0 0/.05);transition:box-shadow .22s,background-color .22s}.ot-kc-field:hover{box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--kc-m) 32%,transparent),inset 0 1px 3px rgb(0 0 0/.05)}
.ot-kc-field:has(>.ot-kc-pit:focus-visible){box-shadow:inset 0 0 0 1.5px var(--kc-h),0 0 0 4px color-mix(in oklab,var(--kc-h) 15%,transparent)}.ot-kc-rec .ot-kc-field[data-state=bad]{box-shadow:inset 0 0 0 1.5px var(--kc-bad),0 0 0 4px color-mix(in oklab,var(--kc-bad) 13%,transparent)}.ot-kc-field[data-state=on]{background:color-mix(in oklab,var(--kc-h) 5%,var(--kc-p));box-shadow:inset 0 0 0 1.5px var(--kc-h),0 0 0 4px color-mix(in oklab,var(--kc-h) 20%,transparent)}
.ot-kc-pit{position:absolute;inset:0;width:100%;height:100%;border:0;border-radius:inherit;font-size:16px;opacity:0;cursor:pointer}.ot-kc-pit:disabled{cursor:not-allowed}.ot-kc-show{display:flex;flex:1;align-items:center;min-width:0;pointer-events:none}.ot-kc-ghost{color:var(--kc-dim);font-size:.875rem}.ot-kc-beat{display:inline-flex;flex:none;align-items:center;gap:.45rem;padding-inline-end:.35rem;color:var(--kc-dim);font-size:.75rem;pointer-events:none}.ot-kc-beat i{width:.55rem;height:.55rem;border-radius:9rem;background:#ef4444}
.ot-kc-act{position:relative;display:grid;flex:none;place-items:center;width:2rem;height:2rem;border-radius:.55rem;color:var(--kc-dim);font-size:.875rem;cursor:pointer;transition:background-color .15s,color .15s}.ot-kc-act:hover{background:var(--kc-line);color:var(--kc-m)}.ot-kc-act:focus-visible{outline:2px solid var(--kc-h);outline-offset:-1px}
.ot-kc-word{display:flex;flex-wrap:wrap;align-items:center;gap:.45rem .5rem;margin:0;color:var(--kc-dim);font-size:.8125rem;line-height:1.45}.ot-kc-word>span{flex:1 1 100%}.ot-kc-word[data-tone=bad]>span{color:var(--kc-bad)}.ot-kc-word[data-tone=warn]>span{color:var(--kc-warn)}
@keyframes ot-kc-beat{from{box-shadow:0 0 0 0 rgb(239 68 68/.6)}to{box-shadow:0 0 0 .5rem rgb(239 68 68/0)}}@media(prefers-reduced-motion:no-preference){.ot-kc-beat i{animation:ot-kc-beat 1.2s ease-out infinite}.ot-kc-word{animation:ot-kc-in .22s ease-out}}@keyframes ot-kc-in{from{opacity:0;translate:0 .3rem}}
"#;

const QUIZ: &str = r#".ot-kc.ot-kc-quiz{display:grid;grid-template-columns:minmax(0,1fr);gap:1.1rem;width:100%;max-width:30rem;padding:1.25rem;border-radius:1.35rem;background:var(--kc-p);box-shadow:0 0 0 1px var(--kc-line),0 1px 2px rgb(0 0 0/.05),0 1.5rem 3rem -1.75rem rgb(0 0 0/.35);color:var(--kc-m)}.ot-kc-bar{display:flex;align-items:center;gap:1rem}.ot-kc-steps{display:flex;flex:1;gap:.3rem}.ot-kc-steps i{flex:1;max-width:3rem;height:.3rem;border-radius:9rem;background:var(--kc-line);transition:background-color .3s}.ot-kc-steps i[data-done]{background:var(--kc-good)}.ot-kc-steps i[data-now]{background:var(--kc-h)}.ot-kc-score{color:var(--kc-dim);font-size:.8125rem;font-variant-numeric:tabular-nums}
.ot-kc-card{display:grid;justify-items:center;gap:1.1rem;padding:1.1rem 0 .25rem;text-align:center}.ot-kc-card .ot-kc-text{margin:-.7rem 0 0}.ot-kc-ask{margin:0;font-size:1.375rem;font-weight:650;letter-spacing:-.02em;line-height:1.25;text-wrap:balance}.ot-kc-final{margin:0;font-size:2.5rem;font-weight:700;letter-spacing:-.035em;line-height:1.1;font-variant-numeric:tabular-nums}.ot-kc-card .ot-kc-set{justify-content:center;gap:.45rem;min-height:calc(var(--kc-u)*1.5)}.ot-kc-acts{display:flex;flex-wrap:wrap;justify-content:center;gap:.5rem}
.ot-kc-k[data-blank]{opacity:.62}.ot-kc-k[data-blank] .ot-kc-t{visibility:hidden}@media(prefers-reduced-motion:no-preference){.ot-kc-card{animation:ot-kc-in .28s ease-out}}.ot-kc-card[data-great] .ot-kc-final{color:var(--kc-good)}
"#;

const BOARD: &str = r#".ot-kc.ot-kc-board{display:grid;grid-template-columns:minmax(0,1fr);gap:1.25rem;width:100%;min-width:0;color:var(--kc-m)}.ot-kc-stage{position:relative;width:100%;max-width:calc(var(--kc-units)*3.9rem);margin-inline:auto;container-type:inline-size;contain-intrinsic-inline-size:min(34rem,100vw - 7rem)}.ot-kc-board[data-size=sm] .ot-kc-stage{max-width:calc(var(--kc-units)*2.4rem)}.ot-kc-board[data-size=xs] .ot-kc-stage{max-width:calc(var(--kc-units)*1.7rem)}.ot-kc-board[data-size=lg] .ot-kc-stage{max-width:calc(var(--kc-units)*4.6rem)}
.ot-kc-plate{--u:calc(100cqw/(var(--kc-units) + .8));--case:color-mix(in oklab,#e4e1de calc(var(--kc-day)*100%),#2d2a27);position:relative;isolation:isolate;box-sizing:border-box;padding:calc(var(--u)*.4);border-radius:calc(var(--u)*.46);background:linear-gradient(180deg,color-mix(in oklab,var(--case) 90%,#fff),var(--case) 30%,color-mix(in oklab,var(--case) 93%,#000));box-shadow:inset 0 1px 0 rgb(255 255 255/calc(.14 + var(--kc-day)*.7)),inset 0 0 0 1px rgb(0 0 0/.09),inset 0 calc(var(--u)*-.05) calc(var(--u)*.08) rgb(0 0 0/.14),0 calc(var(--u)*.05) 0 color-mix(in oklab,var(--case) 74%,#000),0 calc(var(--u)*.14) calc(var(--u)*.25) rgb(0 0 0/.16),0 calc(var(--u)*.7) calc(var(--u)*1.3) calc(var(--u)*-.5) rgb(0 0 0/.42)}
.ot-kc-plate::before{content:"";position:absolute;inset:calc(var(--u)*.33);z-index:-1;border-radius:calc(var(--u)*.2);background:color-mix(in oklab,var(--case) calc(52% + var(--kc-day)*34%),#000);box-shadow:inset 0 1px calc(var(--u)*.06) rgb(0 0 0/.3),0 1px 0 rgb(255 255 255/calc(.06 + var(--kc-day)*.5))}
.ot-kc-r{display:flex;height:var(--u)}.ot-kc-g{--w:1;position:relative;display:flex;flex:none;flex-direction:column;box-sizing:border-box;width:calc(var(--u)*var(--w));height:100%;padding:calc(var(--u)*.04)}.ot-kc-g[data-tall]{height:200%;z-index:1}.ot-kc-g[data-half=low]{justify-content:flex-end}.ot-kc-g[data-half]>.ot-kc-c{flex:none;height:50%}
.ot-kc-c{--k:color-mix(in oklab,#fdfcfb calc(var(--kc-day)*100%),#211e1c);--kt:oklch(from var(--k) clamp(.25,calc((.6 - l)*1000),.96) .008 60);position:relative;display:block;flex:1;min-width:0;min-height:0;padding:0;border:0;border-radius:calc(var(--u)*.13);background:linear-gradient(180deg,color-mix(in oklab,var(--k) 95%,#fff),color-mix(in oklab,var(--k) 97%,#000));box-shadow:0 0 0 .5px rgb(0 0 0/.3),inset 0 1px 0 rgb(255 255 255/calc(.1 + var(--kc-day)*.8)),inset 0 calc(var(--u)*-.025) calc(var(--u)*.03) rgb(0 0 0/.05),0 calc(var(--u)*.03) 0 rgb(0 0 0/.24),0 calc(var(--u)*.05) calc(var(--u)*.07) rgb(0 0 0/.24);color:var(--kt);font:500 calc(var(--u)*.3)/1 var(--kc-ff);transition:translate .34s var(--kc-spring),background-color .5s,box-shadow .4s,color .3s}
.ot-kc-c::after{content:"";position:absolute;inset:0;border-radius:inherit;background:var(--kc-h);box-shadow:0 0 calc(var(--u)*.55) color-mix(in oklab,var(--kc-h) 75%,transparent),inset 0 1px 0 rgb(255 255 255/.4);opacity:0;transition:opacity .55s ease-out;pointer-events:none}.ot-kc-c[data-on]{translate:0 calc(var(--u)*.045);transition-duration:.04s}.ot-kc-c[data-on]::after,.ot-kc-c[data-lit]::after{opacity:1}.ot-kc-c[data-on]::after{transition-duration:.04s}.ot-kc-c:is([data-on],[data-lit]){color:oklch(from var(--kc-h) clamp(.16,calc((.64 - l)*1000),.99) 0 0)}.ot-kc-c[data-on][data-lit]::after{filter:brightness(1.2)}
.ot-kc-board[data-some] .ot-kc-c:not([data-lit],[data-on])>.ot-kc-t{opacity:.5}.ot-kc-c>.ot-kc-t{position:absolute;inset:0;z-index:1;flex-direction:column;gap:calc(var(--u)*.05);transition:opacity .2s}
.ot-kc-l{font-size:calc(var(--u)*.33)}.ot-kc-hi,.ot-kc-lo{font-size:calc(var(--u)*.25)}.ot-kc-hi{opacity:.82}.ot-kc-sm{font-size:calc(var(--u)*.195);white-space:nowrap}.ot-kc-ic svg{width:calc(var(--u)*.32);height:calc(var(--u)*.32)}.ot-kc-si svg{width:calc(var(--u)*.23);height:calc(var(--u)*.23)}.ot-kc-fi svg{width:calc(var(--u)*.27);height:calc(var(--u)*.27)}.ot-kc-fn{font-size:calc(var(--u)*.14);opacity:.8}.ot-kc-c :is(.ot-kc-ic,.ot-kc-si,.ot-kc-fi){display:grid;place-items:center}
.ot-kc-c[data-bump]>.ot-kc-t::after{content:"";position:absolute;bottom:calc(var(--u)*.1);left:50%;width:calc(var(--u)*.2);height:max(1px,calc(var(--u)*.028));border-radius:9px;background:currentColor;opacity:.55;translate:-50% 0}
.ot-kc-g[data-half] .ot-kc-ic svg{width:calc(var(--u)*.24);height:calc(var(--u)*.24)}
.ot-kc-plate :is([data-c^=shift],[data-c=escape],[data-c=tab],[data-c=capslock],[data-c=enter],[data-c=backspace])>.ot-kc-t{flex-direction:row;gap:calc(var(--u)*.09)}
[data-plan=mac] .ot-kc-c:is([data-c=escape],[data-c=tab],[data-c=capslock],[data-c=shiftleft])>.ot-kc-t{align-items:flex-end;justify-content:flex-start;padding:calc(var(--u)*.14)}[data-plan=mac] .ot-kc-c:is([data-c=backspace],[data-c=enter],[data-c=shiftright])>.ot-kc-t{align-items:flex-end;justify-content:flex-end;padding:calc(var(--u)*.14)}[data-plan=mac] .ot-kc-c:is([data-c^=control],[data-c^=alt],[data-c^=meta],[data-c=fn]) .ot-kc-si{position:absolute;top:calc(var(--u)*.13);right:calc(var(--u)*.13)}[data-plan=mac] .ot-kc-c:is([data-c^=control],[data-c^=alt],[data-c^=meta],[data-c=fn]) .ot-kc-sm{position:absolute;bottom:calc(var(--u)*.14);left:50%;font-size:calc(var(--u)*.17);translate:-50% 0}[data-plan=mac] .ot-kc-c:is([data-c=altright],[data-c=metaright]) .ot-kc-si{right:auto;left:calc(var(--u)*.13)}
[data-plan=mac] [data-c=power] .ot-kc-ic{opacity:.45}:is([data-plan=tkl],[data-plan=ansi],[data-plan="75"])>.ot-kc-r:first-child{margin-bottom:calc(var(--u)*.28)}
.ot-kc-c[data-ell]{clip-path:polygon(0 0,100% 0,100% 100%,25% 100%,25% 49%,0 49%)}.ot-kc-c[data-ell=a]>.ot-kc-t{padding-inline:0 calc(var(--u)*.09)!important}.ot-kc-c[data-ell=a] .ot-kc-sm{font-size:calc(var(--u)*.155)}.ot-kc-c[data-ell=b]{clip-path:polygon(0 0,100% 0,100% 100%,16.7% 100%,16.7% 49%,0 49%)}
button.ot-kc-c{cursor:pointer;touch-action:manipulation;user-select:none}button.ot-kc-c:active{translate:0 calc(var(--u)*.045);transition-duration:.04s}button.ot-kc-c:active::after{opacity:1;transition-duration:.04s}button.ot-kc-c:focus-visible{outline:2px solid var(--kc-h);outline-offset:1px;z-index:2}
.ot-kc-stage>.ot-kc-pit{position:absolute;inset:0;width:100%;height:100%;border:0;font-size:16px;opacity:0;cursor:pointer}.ot-kc-stage:has(>.ot-kc-pit:focus-visible)>.ot-kc-plate{outline:2px solid color-mix(in oklab,var(--kc-h) 65%,transparent);outline-offset:4px}
"#;

const PLANS: [(&str, &str); 4] = [
    ("noted", r#".ot-kc-noted>.ot-kc-t{padding-bottom:calc(var(--u)*.2)}.ot-kc-note{position:absolute;right:calc(var(--u)*.04);bottom:calc(var(--u)*.12);left:calc(var(--u)*.04);overflow:hidden;font-size:calc(var(--u)*.17);font-weight:600;text-align:center;text-overflow:ellipsis;white-space:nowrap}.ot-kc-noted.ot-kc-c[data-bump]>.ot-kc-t::after{display:none}
"#),
    ("heat", r#".ot-kc-c[data-heat],.ot-kc-ramp i{--heat:0}.ot-kc-c[data-heat]{--k:color-mix(in oklab,var(--kc-h) calc(var(--heat)*10%),color-mix(in oklab,#fdfcfb calc(var(--kc-day)*100%),#211e1c))}.ot-kc [data-heat="1"]{--heat:1}.ot-kc [data-heat="2"]{--heat:2}.ot-kc [data-heat="3"]{--heat:3}.ot-kc [data-heat="4"]{--heat:4}.ot-kc [data-heat="5"]{--heat:5}.ot-kc [data-heat="6"]{--heat:6}.ot-kc [data-heat="7"]{--heat:7}.ot-kc [data-heat="8"]{--heat:8}.ot-kc [data-heat="9"]{--heat:9}.ot-kc [data-heat="10"]{--heat:10}
.ot-kc-scale{display:flex;align-items:center;justify-content:center;gap:.6rem;color:var(--kc-dim);font-size:.75rem;font-variant-numeric:tabular-nums}.ot-kc-ramp{display:flex;overflow:hidden;border-radius:9rem;box-shadow:0 0 0 1px var(--kc-line)}.ot-kc-ramp i{width:1.1rem;height:.5rem;background:color-mix(in oklab,var(--kc-h) calc(var(--heat)*10%),var(--kc-p))}
"#),
    ("chips", r#".ot-kc-chips{display:flex;flex-wrap:wrap;justify-content:center;gap:.4rem 1rem;margin:0;padding:0;list-style:none}.ot-kc-chip{display:inline-flex;align-items:center;gap:.45rem;color:var(--kc-dim);font-size:.8125rem}.ot-kc-chip::before{content:"";width:.75rem;height:.75rem;border-radius:.25rem;background:color-mix(in oklab,var(--kc-h) 78%,var(--kc-p));box-shadow:inset 0 1px 0 rgb(255 255 255/.35)}.ot-kc-c[data-hue]:not([data-heat]){--k:color-mix(in oklab,var(--kc-h) calc(30% + (1 - var(--kc-day))*18%),color-mix(in oklab,#fdfcfb calc(var(--kc-day)*100%),#211e1c))}
"#),
    ("train", r#"@keyframes ot-kc-call{50%{opacity:.45}}.ot-kc-c[data-next]::after{opacity:.95}.ot-kc-c[data-next]{color:oklch(from var(--kc-h) clamp(.16,calc((.64 - l)*1000),.99) 0 0)}.ot-kc .ot-kc-c[data-wrong]{--kc-h:#dc2626}.ot-kc-c[data-wrong]::after{opacity:1}@media(prefers-reduced-motion:no-preference){.ot-kc-c[data-next]::after{animation:ot-kc-call 1.3s ease-in-out infinite}}
.ot-kc-train{display:grid;grid-template-columns:minmax(0,1fr);gap:.8rem;width:100%;max-width:46rem;margin-inline:auto}.ot-kc-sheetline{position:relative;padding:1rem 1.15rem;border-radius:1rem;background:var(--kc-p);box-shadow:inset 0 0 0 1px var(--kc-line),inset 0 1px 3px rgb(0 0 0/.05);cursor:text;transition:box-shadow .2s}.ot-kc-sheetline:has(>.ot-kc-pit:focus){box-shadow:inset 0 0 0 1.5px var(--kc-h),0 0 0 4px color-mix(in oklab,var(--kc-h) 14%,transparent)}.ot-kc-sheetline>.ot-kc-pit{position:absolute;inset:0;width:100%;height:100%;border:0;font-size:16px;opacity:0;cursor:text}
.ot-kc-copy{margin:0;color:var(--kc-dim);font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:clamp(1rem,3.4vw,1.25rem);line-height:1.7;overflow-wrap:anywhere;white-space:pre-wrap}.ot-kc-copy [data-as=done]{color:var(--kc-m)}.ot-kc-copy [data-as=miss]{border-radius:.2em;background:color-mix(in oklab,var(--kc-bad) 18%,transparent);color:var(--kc-bad)}.ot-kc-copy [data-as=now]{border-radius:.15em;box-shadow:inset 0 -2px 0 var(--kc-h);color:var(--kc-m)}.ot-kc-sheetline:has(>.ot-kc-pit:focus) [data-as=now]{background:color-mix(in oklab,var(--kc-h) 26%,transparent)}
.ot-kc-stats{display:flex;flex-wrap:wrap;align-items:center;gap:.4rem 1.4rem}.ot-kc-stats .ot-kc-tool{margin-inline-start:auto}.ot-kc-stat{color:var(--kc-dim);font-size:.8125rem}.ot-kc-stat b{margin-inline-end:.35rem;color:var(--kc-m);font-size:1.25rem;font-weight:650;letter-spacing:-.02em;font-variant-numeric:tabular-nums}
"#),
];

const BOARD_SKINS: [(&str, &str); 6] = [
    ("mech", r#"[data-skin=mech] .ot-kc-plate{--case:color-mix(in oklab,#d9d5d0 calc(var(--kc-day)*100%),#1f1c1a);border-radius:calc(var(--u)*.34);box-shadow:inset 0 1px 0 rgb(255 255 255/calc(.14 + var(--kc-day)*.6)),inset 0 0 0 1px rgb(0 0 0/.12),0 calc(var(--u)*.2) 0 color-mix(in oklab,var(--case) 70%,#000),0 calc(var(--u)*.24) 0 rgb(0 0 0/.35),0 calc(var(--u)*.8) calc(var(--u)*1.3) calc(var(--u)*-.3) rgb(0 0 0/.45)}[data-skin=mech] .ot-kc-plate::before{background:color-mix(in oklab,var(--case) 34%,#000);box-shadow:inset 0 calc(var(--u)*.05) calc(var(--u)*.12) rgb(0 0 0/.5)}[data-skin=mech] .ot-kc-stage{margin-bottom:.5rem}
[data-skin=mech] .ot-kc-g{padding:calc(var(--u)*.022)}[data-skin=mech] .ot-kc-c{--k:color-mix(in oklab,#faf7f2 calc(var(--kc-day)*100%),#46413c);border-radius:calc(var(--u)*.12);background:linear-gradient(90deg,rgb(255 255 255/.2),transparent 14% 86%,rgb(0 0 0/.15)),linear-gradient(180deg,rgb(255 255 255/.2),transparent 24% 72%,rgb(0 0 0/.16)),color-mix(in oklab,var(--k) 83%,#000);box-shadow:inset 0 0 0 .5px rgb(0 0 0/.32),inset 0 1px 0 rgb(255 255 255/.3),0 calc(var(--u)*.04) calc(var(--u)*.06) rgb(0 0 0/.4)}[data-skin=mech] .ot-kc-c[data-role=soft]{--k:color-mix(in oklab,#b9b2aa calc(var(--kc-day)*100%),#2e2a27)}[data-skin=mech] .ot-kc-c[data-role=accent]:not([data-heat]){--k:var(--kc-h)}[data-skin=mech] .ot-kc-c[data-hue]:not([data-heat]){--k:color-mix(in oklab,var(--kc-h) 82%,#fff)}
[data-skin=mech] .ot-kc-c::before{content:"";position:absolute;inset:calc(var(--u)*.045) calc(var(--u)*.12) calc(var(--u)*.19);border-radius:calc(var(--u)*.1);background:radial-gradient(110% 85% at 50% 118%,rgb(255 255 255/.28),transparent 62%),linear-gradient(180deg,color-mix(in oklab,var(--k) 91%,#000),var(--k) 55%,color-mix(in oklab,var(--k) 91%,#fff));box-shadow:inset 0 1px 0 rgb(255 255 255/.4),0 1px 2px rgb(0 0 0/.16)}[data-skin=mech] .ot-kc-c>.ot-kc-t{gap:calc(var(--u)*.025);inset:calc(var(--u)*.045) calc(var(--u)*.12) calc(var(--u)*.19)}[data-skin=mech] .ot-kc-c::after{background:color-mix(in oklab,var(--kc-h) 82%,transparent)}[data-skin=mech] .ot-kc-c[data-on]{translate:0 calc(var(--u)*.06)}[data-skin=mech] .ot-kc-hi,[data-skin=mech] .ot-kc-lo{font-size:calc(var(--u)*.22)}[data-skin=mech] .ot-kc-l{font-size:calc(var(--u)*.29);font-weight:600}[data-skin=mech] .ot-kc-sm{font-size:calc(var(--u)*.175)}[data-skin=mech] .ot-kc-c[data-bump]>.ot-kc-t::after{bottom:calc(var(--u)*.04)}
"#),
    ("neon", r#"[data-skin=neon] .ot-kc-plate{--case:#14101f;box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--kc-h) 40%,transparent),0 0 calc(var(--u)*1.2) color-mix(in oklab,var(--kc-h) 28%,transparent)}[data-skin=neon] .ot-kc-c{background:color-mix(in oklab,var(--kc-h) 9%,#0c0a12);color:color-mix(in oklab,var(--kc-h) 45%,#fff);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--kc-h) 52%,transparent),inset 0 0 calc(var(--u)*.22) color-mix(in oklab,var(--kc-h) 20%,transparent)}
"#),
    ("terminal", r#"[data-skin=terminal].ot-kc{--kc-h:#4ade80}[data-skin=terminal] .ot-kc-plate{--case:#07130c;box-shadow:inset 0 0 0 1px rgb(74 222 128/.4)}[data-skin=terminal] .ot-kc-c{border-radius:calc(var(--u)*.05);background:none;color:#4ade80;box-shadow:inset 0 0 0 1px rgb(74 222 128/.42);font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}
"#),
    ("clay", r#"[data-skin=clay] .ot-kc-plate{--case:color-mix(in oklab,var(--kc-h) 24%,color-mix(in oklab,#fff calc(var(--kc-day)*100%),#292524));border-radius:calc(var(--u)*.7);box-shadow:inset calc(var(--u)*.08) calc(var(--u)*.1) calc(var(--u)*.2) rgb(255 255 255/.4),inset calc(var(--u)*-.08) calc(var(--u)*-.14) calc(var(--u)*.25) color-mix(in oklab,var(--kc-h) 34%,transparent),0 calc(var(--u)*.6) calc(var(--u)*1.1) calc(var(--u)*-.3) color-mix(in oklab,var(--kc-h) 45%,transparent)}[data-skin=clay] .ot-kc-plate::before{background:none;box-shadow:none}[data-skin=clay] .ot-kc-c{border-radius:calc(var(--u)*.3);box-shadow:inset calc(var(--u)*.03) calc(var(--u)*.05) calc(var(--u)*.08) rgb(255 255 255/.6),inset calc(var(--u)*-.03) calc(var(--u)*-.06) calc(var(--u)*.1) color-mix(in oklab,var(--kc-h) 22%,transparent),0 calc(var(--u)*.05) calc(var(--u)*.1) color-mix(in oklab,var(--kc-h) 32%,transparent)}
"#),
    ("crystal", r#"[data-skin=crystal] .ot-kc-plate{background:linear-gradient(150deg,rgb(255 255 255/calc(.14 + var(--kc-day)*.5)),color-mix(in oklab,var(--kc-h) 9%,transparent));box-shadow:inset 0 0 0 1px rgb(255 255 255/calc(.16 + var(--kc-day)*.5)),0 0 0 .5px var(--kc-line),0 calc(var(--u)*.6) calc(var(--u)*1.1) calc(var(--u)*-.4) rgb(0 0 0/.35);backdrop-filter:blur(18px) saturate(1.6)}[data-skin=crystal] .ot-kc-plate::before{display:none}[data-skin=crystal] .ot-kc-c{color:var(--kc-m);background:linear-gradient(160deg,rgb(255 255 255/calc(.16 + var(--kc-day)*.6)),rgb(255 255 255/calc(.04 + var(--kc-day)*.25)));box-shadow:inset 0 0 0 1px rgb(255 255 255/calc(.14 + var(--kc-day)*.5)),0 0 0 .5px var(--kc-line),0 1px 3px rgb(0 0 0/.1)}
"#),
    ("typewriter", r#"[data-skin=typewriter] .ot-kc-plate{--case:color-mix(in oklab,#3f6b5e calc(var(--kc-day)*100%),#25433a)}[data-skin=typewriter] .ot-kc-c{--k:#1c1917;--kt:#fdf6e3;border-radius:9em;background:radial-gradient(70% 46% at 50% 12%,rgb(255 255 255/.3),transparent 70%),radial-gradient(circle at 50% 40%,#3b3632,#14110f 78%);box-shadow:0 0 0 calc(var(--u)*.045) #d6d3d1,0 0 0 calc(var(--u)*.055) rgb(0 0 0/.6),0 calc(var(--u)*.1) calc(var(--u)*.12) rgb(0 0 0/.5);font-family:ui-serif,Georgia,serif}[data-skin=typewriter] .ot-kc-g{padding:calc(var(--u)*.09)}
"#),
];

const LIGHTS: &str = r#"@keyframes ot-kc-flow{to{background-position:-200% 0}}.ot-kc:is([data-rgb],[data-glow]) .ot-kc-plate::before{background:linear-gradient(90deg,var(--kc-h),color-mix(in oklab,var(--kc-h) 60%,#fff),var(--kc-h)) 0 0/200% 100%}.ot-kc[data-rgb] .ot-kc-plate::before{background:linear-gradient(90deg,#ef4444,#f59e0b,#84cc16,#06b6d4,#6366f1,#d946ef,#ef4444) 0 0/200% 100%}.ot-kc:is([data-rgb],[data-glow]) .ot-kc-plate::after{content:"";position:absolute;inset:calc(var(--u)*.3);z-index:-2;background:inherit}.ot-kc[data-rgb] .ot-kc-stage::before{content:"";position:absolute;inset:8% 3% -3%;z-index:-1;border-radius:3rem;background:linear-gradient(90deg,#ef4444,#f59e0b,#84cc16,#06b6d4,#6366f1,#d946ef,#ef4444) 0 0/200% 100%;filter:blur(2.2rem);opacity:.5}@media(prefers-reduced-motion:no-preference){.ot-kc[data-rgb] :is(.ot-kc-plate,.ot-kc-stage)::before{animation:ot-kc-flow 9s linear infinite}}
"#;

const DEVICE: &str = r#".ot-kc-device{display:grid;place-items:center;width:100%}.ot-kc-pad{--b:color-mix(in oklab,#f1efed calc(var(--kc-day)*100%),#2b2825);width:100%;max-width:25rem;height:auto;overflow:visible;filter:drop-shadow(0 1rem 1.4rem rgb(0 0 0/.24))}.ot-kc-mouse{max-width:9.5rem}.ot-kc-body{fill:var(--b)}.ot-kc-rim{fill:none;stroke:rgb(255 255 255/calc(.14 + var(--kc-day)*.8));stroke-width:2;transform:translateY(1.5px);clip-path:inset(0 0 40% 0)}.ot-kc-well{fill:color-mix(in oklab,var(--b) 92%,#000)}
.ot-kc-b{fill:color-mix(in oklab,#fff calc(var(--kc-day)*100%),#45403b);color:color-mix(in oklab,var(--kc-m) 82%,transparent);stroke:rgb(0 0 0/.18);stroke-width:1;filter:drop-shadow(0 2px 1.5px rgb(0 0 0/.24));transition:fill .4s,scale .3s var(--kc-spring),translate .3s var(--kc-spring);transform-box:fill-box;transform-origin:50% 50%}.ot-kc-b .ot-kc-dip{fill:color-mix(in oklab,currentColor 12%,transparent);stroke:none}.ot-kc-sign{fill:none;stroke:currentColor;stroke-width:2.4;stroke-linecap:round;stroke-linejoin:round}.ot-kc-hot{fill:var(--kc-h);color:oklch(from var(--kc-h) clamp(.16,calc((.64 - l)*1000),.99) 0 0);filter:drop-shadow(0 0 7px color-mix(in oklab,var(--kc-h) 70%,transparent))}.ot-kc-in{translate:0 2px;fill:var(--kc-h)}@media(hover:hover){.ot-kc-b:hover{translate:0 1.5px}}
.ot-kc-notes{display:flex;flex-wrap:wrap;justify-content:center;gap:.5rem 1.25rem;margin:0;padding:0;list-style:none;font-size:.8125rem}.ot-kc-what2{display:inline-flex;align-items:center;gap:.5rem}.ot-kc-mini{display:inline-grid;place-items:center;min-width:1.6rem;height:1.6rem;padding:0 .4rem;border-radius:.5rem;background:var(--kc-p);box-shadow:0 0 0 1px var(--kc-line),0 2px 0 -.5px var(--kc-line);font-size:.75rem;font-weight:650}
"#;

pub fn sheet(found: &[String]) -> String {
    let has = |name: &str| found.iter().any(|word| word == name);
    let mut css = String::from(BASE);
    for (name, block) in SIZES {
        if has(&format!("size-{name}")) {
            css.push_str(block);
        }
    }
    let moves = ["ot-kc-eye", "ot-kc-rec", "ot-kc-quiz", "ot-kc-button", "data-press", "data-hover", "data-row"].into_iter().any(has);
    if moves || ["ot-kc-sheet", "ot-kc-board", "data-rgb", "skin-minimal", "skin-inline"].into_iter().any(has) {
        css.push_str(FULL);
    }
    if moves {
        css.push_str(MOVE);
    }
    let blocks: [(&str, &str); 24] = [
        ("ot-kc-s", BETWEEN),
        ("ot-kc-label", LABEL),
        ("ot-kc-hint", HINT),
        ("data-off", BUTTON),
        ("ot-kc-both", BOTH),
        ("ot-kc-x", CAP),
        ("ot-kc-top", TOP),
        ("data-bump", if has("ot-kc-k") { BUMP } else { "" }),
        ("data-glow", if has("ot-kc-k") { GLOW } else { "" }),
        ("ot-kc-tip", TIP),
        ("data-hover", HOVER),
        ("data-row", ROW),
        ("data-press", PRESS),
        ("data-rgb", RGB),
        ("ot-kc-ring", RING),
        ("ot-kc-tell", TELL),
        ("ot-kc-time", TIME),
        ("ot-kc-eye", EYES),
        ("ot-kc-head", HEAD),
        ("ot-kc-tool", TOOL),
        ("ot-kc-sheet", SHEET),
        ("ot-kc-rec", RECORD),
        ("ot-kc-quiz", QUIZ),
        ("ot-kc-board", BOARD),
    ];
    for (name, block) in blocks {
        if has(name) {
            css.push_str(block);
        }
    }
    if has("ot-kc-button") && !has("data-off") {
        css.push_str(BUTTON);
    }
    if has("ot-kc-eye") {
        css.push_str(FLASH);
    }
    if !has("ot-kc-head") && (has("ot-kc-none") || has("ot-kc-text")) {
        css.push_str(HEAD);
    }
    let board = has("ot-kc-plate");
    for (name, block) in if board { &BOARD_SKINS[..] } else { &SKINS[..] } {
        if has(&format!("skin-{name}")) {
            css.push_str(block);
        }
    }
    for (name, block) in PLANS {
        let on = match name {
            "noted" => has("ot-kc-note"),
            "heat" => has("data-heat"),
            "chips" => has("ot-kc-chips") || (board && found.iter().any(|word| word.starts_with("hue-"))),
            _ => has("ot-kc-train"),
        };
        if on {
            css.push_str(block);
        }
    }
    if board && (has("data-rgb") || has("data-glow")) {
        css.push_str(LIGHTS);
    }
    if has("ot-kc-pad") {
        css.push_str(DEVICE);
    }
    for word in found {
        if let Some(name) = word.strip_prefix("hue-") {
            css.push_str(&format!(".ot-kc[data-hue={name}],.ot-kc [data-hue={name}]{{--kc-h:{}}}", hex(name)));
        }
        if let Some(wide) = word.strip_prefix("w-").and_then(|wide| wide.parse::<f64>().ok()) {
            css.push_str(&if board { format!(".ot-kc-g[data-w=\"{wide}\"]{{--w:{}}}", wide / 100.0) } else { format!(".ot-kc-k[data-w=\"{wide}\"]{{--kc-w:{0}}}.ot-kc-k[data-w=\"{wide}\"]:not(.ot-kc-x){{min-width:calc(var(--kc-u)*{0})!important}}", wide / 100.0) });
        }
    }
    if has("ot-kc-ring") || has("data-rgb") {
        return format!("{TURN}{}", layered(&css));
    }
    layered(&css)
}
