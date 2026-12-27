use crate::kit::color::math::Rgba;
use crate::kit::many_css::{hex, hue};
use crate::Color;

pub const MIXES: &str = "[--er-m:#1c1917] [--er-dim:#57534e] [--er-p:#fff] [--er-b:#fff] [--er-k:var(--er-kd,78%)] [--er-u:4%] [--er-tint:8%] [--er-line:rgb(28_25_23/0.09)] [--er-wash:rgb(28_25_23/0.035)] [--er-top:rgb(255_255_255/0.8)] [--er-fall:rgb(28_25_23/0.06)] [--er-ok:#047857] [--er-a:var(--er-ad,100%)] [--er-w:12%] [--er-f:#059669] dark:[--er-m:#fafaf9] dark:[--er-dim:#b0aaa5] dark:[--er-p:#171314] dark:[--er-b:#100c0d] dark:[--er-k:var(--er-kn,58%)] dark:[--er-u:19%] dark:[--er-tint:12%] dark:[--er-line:rgb(255_255_255/0.1)] dark:[--er-wash:rgb(255_255_255/0.055)] dark:[--er-top:rgb(255_255_255/0.09)] dark:[--er-fall:rgb(0_0_0/0.4)] dark:[--er-ok:#6ee7b7] dark:[--er-a:var(--er-an,80%)] dark:[--er-w:26%] dark:[--er-f:#10b981]";
pub const NIGHT: &str = "[--er-m:#fafaf9] [--er-dim:#c8c3be] [--er-p:#110f16] [--er-b:#17141f] [--er-k:var(--er-kn,58%)] [--er-u:20%] [--er-tint:9%] [--er-line:rgb(255_255_255/0.1)] [--er-wash:rgb(255_255_255/0.055)] [--er-top:rgb(255_255_255/0.1)] [--er-fall:rgb(0_0_0/0.45)] [--er-ok:#6ee7b7] [--er-a:var(--er-an,74%)] [--er-w:26%] [--er-f:#10b981]";
pub const DAY: &str = "[--er-m:#1c1917] [--er-dim:#57534e] [--er-p:#fff] [--er-b:#fff] [--er-k:var(--er-kd,78%)] [--er-u:4%] [--er-tint:8%] [--er-line:rgb(28_25_23/0.12)] [--er-wash:rgb(28_25_23/0.045)] [--er-top:rgb(255_255_255/0.8)] [--er-fall:rgb(28_25_23/0.08)] [--er-ok:#047857] [--er-a:var(--er-ad,100%)] [--er-w:12%] [--er-f:#059669]";

pub const FRAMES: &str = "[class*=\"group/field\"],.ot-wh-box,.ot-up-zone,.ot-tp-case";

const SPRING: &str = "linear(0,.24 9%,.68 22%,.93 34%,1.03 44%,1.04 52%,1.01 70%,1)";
const OUT: &str = "cubic-bezier(.22,1,.36,1)";
const MOVES: &str = "@media screen and (prefers-reduced-motion:no-preference)";

const BLOCKS: [(&str, &str, &str); 38] = [
    (
        "base",
        "",
        ".ot-er{--er-x:.3125rem;--er-r:1.125rem;--er-q:max(0rem,calc(var(--er-r) - var(--er-x) - 1px));--er-t:color-mix(in srgb,var(--er-h) var(--er-k),var(--er-m));position:relative;box-sizing:border-box;width:100%;height:fit-content;min-width:0;max-width:100%;padding:var(--er-sq,var(--er-x)) var(--er-x);border:1px solid color-mix(in oklab,var(--er-h) 30%,transparent);border-radius:var(--er-r);background:linear-gradient(color-mix(in oklab,var(--er-h) var(--er-u),var(--er-b)),color-mix(in oklab,var(--er-h) var(--er-tint),var(--er-b)));box-shadow:inset 0 1px 0 var(--er-top),0 1px 2px var(--er-fall),0 14px 30px -22px color-mix(in oklab,var(--er-h) 50%,transparent);color:var(--er-m);font-size:.875rem;line-height:1.45;text-align:start;outline:0}\
.ot-er[hidden]{display:none}.ot-er:focus-visible{outline:2px solid var(--er-h);outline-offset:2px}\
.ot-er-head{display:flex;align-items:center;gap:.75em;min-width:0;padding:.55em .7em var(--er-hb,.75em) .55em}.ot-er-top{flex:1;min-width:0}\
.ot-er-title{margin:0;font-size:1.0714em;line-height:1.35;font-weight:620;letter-spacing:-.011em;overflow-wrap:anywhere;text-wrap:balance}.ot-er-sub{margin:.05em 0 0;font-size:.9286em;color:var(--er-dim);font-variant-numeric:tabular-nums}\
.ot-er-i{display:block;flex:none;width:1.15em;height:1.15em;fill:none;stroke:currentColor;stroke-width:2;stroke-linecap:round;stroke-linejoin:round}\
.ot-er-panel{container:ot-er/inline-size;overflow:clip;border-radius:var(--er-q);background:var(--er-p);box-shadow:0 0 0 1px var(--er-line),0 1px 2px var(--er-fall)}.ot-er-list{margin:0;padding:0;list-style:none}\
.ot-er-row{position:relative;min-width:0}.ot-er-row+.ot-er-row::before{content:\"\";position:absolute;z-index:1;top:0;inset-inline:3.2143em 0;height:1px;background:var(--er-line)}\
.ot-er-go{display:grid;grid-template-columns:auto minmax(0,1fr) auto;gap:0 .75em;padding:.68em .85em .68em .75em;color:inherit;font-weight:500;text-decoration:none;outline:0;transition:background-color .15s}\
.ot-er-mark{position:relative;display:grid;place-items:center;width:1.7143em;height:1.7143em;margin-top:-.13em;border-radius:50%;background:color-mix(in oklab,var(--er-h) var(--er-w),transparent);color:var(--er-t)}.ot-er-mark>svg{width:.9286em;height:.9286em;stroke-width:2.2}\
.ot-er-words{min-width:0;overflow-wrap:anywhere;text-wrap:pretty}.ot-er-words>span{display:block}.ot-er-name{font-weight:600;letter-spacing:-.006em}.ot-er-text{font-weight:400;color:var(--er-dim)}",
    ),
    (
        "ring",
        "",
        ".ot-er-ring{position:relative;display:grid;place-items:center;flex:none;align-self:flex-start;width:2.5em;height:2.5em;border-radius:50%;color:var(--er-t)}.ot-er-arcs{position:absolute;inset:0;width:100%;height:100%;overflow:visible}.ot-er-arc{fill:none;stroke:color-mix(in srgb,var(--er-h) var(--er-a),var(--er-m));stroke-width:2.75;stroke-linecap:round}.ot-er-n{display:flex;font-size:1.0714em;line-height:1;font-weight:680;letter-spacing:-.03em;font-variant-numeric:tabular-nums}.ot-er-ring:has(+.ot-er-top>.ot-er-sub){margin-top:.15em}.ot-er-n[data-er-long]{font-size:.8571em}.ot-er-n[data-er-long=\"4\"]{font-size:.7143em}",
    ),
    (
        "tile",
        "",
        ".ot-er-tile{display:grid;place-items:center;flex:none;align-self:flex-start;width:2.5em;height:2.5em;border-radius:max(.25rem,calc(var(--er-q) - .1875rem));background:color-mix(in oklab,var(--er-h) var(--er-w),transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--er-h) 18%,transparent);color:var(--er-t)}.ot-er-tile>svg{width:1.3em;height:1.3em}",
    ),
    (
        "go",
        "",
        "a.ot-er-go{cursor:pointer}a.ot-er-go:hover{background:var(--er-wash)}a.ot-er-go:focus-visible{outline:2px solid var(--er-h);outline-offset:-3px;border-radius:calc(var(--er-q) + 1px)}\
.ot-er-arrow{display:flex;align-items:center;align-self:center;gap:.4em;color:var(--er-dim);font-size:.8571em;font-weight:600;transition:color .15s}.ot-er-arrow>svg{transition:translate .3s SPRING}.ot-er-arrow>span{opacity:0;translate:.35em 0;transition:opacity .15s,translate .3s SPRING}\
a.ot-er-go:is(:hover,:focus-visible)>.ot-er-arrow{color:var(--er-t)}a.ot-er-go:is(:hover,:focus-visible)>.ot-er-arrow>span{opacity:1;translate:0}a.ot-er-go:hover>.ot-er-arrow>svg{translate:.2em 0}.ot-er-arrow>svg:dir(rtl){scale:-1 1}@media(hover:none){.ot-er-arrow>span{display:none}}",
    ),
    (
        "parts",
        "",
        ".ot-er-val{display:inline-block;max-width:100%;box-sizing:border-box;padding:0 .45em;border-radius:.4em;background:var(--er-wash);box-shadow:inset 0 0 0 1px var(--er-line);color:var(--er-m);font:500 .8571em/1.5 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;vertical-align:baseline;overflow-wrap:anywhere}\
.ot-er-words>.ot-er-how,.ot-er-cell>.ot-er-how{display:flex;gap:.4em;margin-top:.2em;font-weight:450;color:var(--er-m)}.ot-er-how>svg{width:1em;height:1em;margin-top:.2em;color:var(--er-t)}.ot-er-how>svg:dir(rtl){scale:-1 1}.ot-er-how>span{min-width:0}\
.ot-er-tag{display:inline-block;margin-inline-start:.45em;padding:0 .5em;border-radius:.45em;background:var(--er-wash);box-shadow:inset 0 0 0 1px var(--er-line);color:var(--er-dim);font-size:.7857em;line-height:1.6;font-weight:550;letter-spacing:0;font-variant-numeric:tabular-nums;vertical-align:.08em;white-space:nowrap}.ot-er-tag[data-er-code]{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}",
    ),
    (
        "more",
        "",
        ".ot-er-extra{display:flex;flex-wrap:wrap;align-items:center;gap:.45em;padding:0 .85em .8em 3.2143em;margin-top:-.15em}.ot-er-go:not(:last-child){padding-bottom:.35em}.ot-er-go+.ot-er-extra{margin-top:.2em}.ot-er-extra:dir(rtl){padding:0 3.2143em .8em .85em}\
.ot-er-btn{display:inline-flex;align-items:center;justify-content:center;gap:.4em;min-height:2.1429em;max-width:100%;box-sizing:border-box;padding:.2em .85em;border:0;border-radius:99px;background:var(--er-p);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--er-m) 14%,transparent),0 1px 2px var(--er-fall);color:var(--er-m);font:inherit;font-size:.9286em;font-weight:560;line-height:1.35;text-align:start;text-decoration:none;overflow-wrap:anywhere;cursor:pointer;transition:background-color .15s,box-shadow .15s,scale .2s SPRING}\
.ot-er-btn>svg{width:1.05em;height:1.05em}.ot-er-btn:hover{background:color-mix(in oklab,var(--er-m) 5%,var(--er-p))}.ot-er-btn:active{scale:.97}.ot-er-btn:focus-visible{outline:2px solid var(--er-h);outline-offset:2px}.ot-er-btn[aria-disabled]{cursor:default;scale:none;color:var(--er-dim)}\
.ot-er-btn[data-er-kind=fix]{color:var(--er-t);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--er-t) 36%,transparent),0 1px 2px var(--er-fall)}.ot-er-btn[data-er-kind=fix]:hover{background:color-mix(in oklab,var(--er-h) 7%,var(--er-p))}.ot-er-btn[data-er-kind=quiet]{background:var(--er-wash);box-shadow:none;color:var(--er-m)}.ot-er-btn[data-er-kind=quiet]:hover{background:color-mix(in oklab,var(--er-m) 9%,transparent)}@media(pointer:coarse){.ot-er-btn{min-height:2.9em;padding-inline:1.05em}}\
@container ot-er (min-width:36rem){.ot-er-in[data-er-short]{display:flex;align-items:center}.ot-er-in[data-er-short]>.ot-er-go{flex:1;min-width:0;padding-bottom:.68em}.ot-er-in[data-er-short]>.ot-er-extra{flex:none;max-width:52%;justify-content:flex-end;margin:0;padding:.35em .85em}}",
    ),
    (
        "rules",
        "",
        ".ot-er-rules{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,12em),1fr));gap:.3em 1em;width:100%;margin:0;padding:0;list-style:none;font-size:.9286em}.ot-er-rule{display:flex;align-items:flex-start;gap:.5em;color:var(--er-dim);transition:color .25s}.ot-er-rule>svg{margin-top:.13em;border-radius:50%;box-shadow:inset 0 0 0 1.5px color-mix(in oklab,var(--er-m) 38%,transparent);padding:.13em;box-sizing:border-box;stroke-width:3.4;stroke-dasharray:24;stroke-dashoffset:24;color:var(--er-p);transition:background-color .25s,box-shadow .25s,stroke-dashoffset .3s .08s}\
.ot-er-rule[data-er-met]{color:var(--er-m)}.ot-er-rule[data-er-met]>svg{background:#059669;box-shadow:none;color:#fff;stroke-dashoffset:0}",
    ),
    (
        "sides",
        "",
        ".ot-er-sides{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,11em),1fr));gap:.45em;width:100%}.ot-er-side{display:block;min-width:0;padding:.6em .8em;border:0;border-radius:.75em;background:var(--er-wash);box-shadow:inset 0 0 0 1px var(--er-line);color:var(--er-m);font:inherit;font-weight:550;text-align:start;overflow-wrap:anywhere}.ot-er-side>small{display:block;margin-bottom:.1em;font-size:.8571em;font-weight:500;color:var(--er-dim)}\
button.ot-er-side{cursor:pointer;transition:background-color .15s,box-shadow .15s,scale .2s SPRING}button.ot-er-side:hover{background:color-mix(in oklab,var(--er-h) 6%,var(--er-p));box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--er-h) 45%,transparent)}button.ot-er-side:active{scale:.98}button.ot-er-side:focus-visible{outline:2px solid var(--er-h);outline-offset:2px}",
    ),
    (
        "busy",
        "@keyframes ot-er-turn{to{rotate:1turn}}",
        ".ot-er-mark>.ot-er-spin{animation:ot-er-turn .8s linear infinite}.ot-er[aria-busy] .ot-er-panel{opacity:.6;transition:opacity .2s}.ot-er[aria-busy] .ot-er-arcs{animation:ot-er-turn 1.1s linear infinite}@media(prefers-reduced-motion:reduce){.ot-er-mark>.ot-er-spin,.ot-er[aria-busy] .ot-er-arcs{animation-duration:4s}}",
    ),
    (
        "tools",
        "",
        ".ot-er-tools{display:flex;align-items:center;gap:.15em;flex:none;margin-inline-end:-.15em}.ot-er-tool{display:grid;place-items:center;width:2.2857em;height:2.2857em;padding:0;border:0;border-radius:.6em;background:none;color:var(--er-dim);font:inherit;cursor:pointer;transition:background-color .15s,color .15s,scale .2s SPRING}.ot-er-tool:hover{background:color-mix(in oklab,var(--er-h) 12%,transparent);color:var(--er-m)}.ot-er-tool:active{scale:.92}.ot-er-tool:focus-visible{outline:2px solid var(--er-h);outline-offset:-1px}.ot-er-tool[data-er-on]{color:var(--er-ok)}.ot-er-tool>svg{width:1.2em;height:1.2em}@media(pointer:coarse){.ot-er-tool{width:2.75em;height:2.75em}}",
    ),
    (
        "foot",
        "",
        ".ot-er-foot{display:flex;flex-wrap:wrap;align-items:center;gap:.5em .75em;padding:var(--er-sh,var(--er-fa,.65em)) .6em var(--er-sh,var(--er-fb,.45em)) .7em;font-size:.9286em;color:var(--er-dim)}.ot-er-req{display:inline-flex;align-items:center;gap:.4em;min-width:0;max-width:100%}.ot-er-req>code{min-width:0;overflow:hidden;text-overflow:ellipsis;font:500 .9231em/1.5 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;color:var(--er-m)}.ot-er-ends{display:flex;flex-wrap:wrap;align-items:center;gap:.5em;margin-inline-start:auto}.ot-er-own{padding:.35em .7em}",
    ),
    (
        "note",
        "@keyframes ot-er-rise{from{opacity:0;translate:0 .4em}}",
        ".ot-er-note{display:flex;align-items:center;gap:.55em;margin:0 .15em .45em;padding:.5em .75em;border-radius:.7em;background:var(--er-wash);box-shadow:inset 0 0 0 1px var(--er-line);font-size:.9286em;font-weight:500}.ot-er-note[data-er-on]{color:var(--er-ok)}MOVES{.ot-er-note{animation:ot-er-rise .32s OUT}}",
    ),
    (
        "find",
        "",
        ".ot-er-look{position:relative;display:flex;align-items:center;gap:.55em;padding:0 .85em;border-bottom:1px solid var(--er-line);color:var(--er-dim)}.ot-er-find{flex:1;min-width:0;padding:.7em 0;border:0;outline:0;background:none;color:var(--er-m);font:inherit;-webkit-appearance:none;appearance:none}.ot-er-find::placeholder{color:var(--er-dim);opacity:1}.ot-er-find::-webkit-search-cancel-button{display:none}.ot-er-look:focus-within{box-shadow:inset 0 -1px 0 var(--er-h)}.ot-er-none{margin:0;padding:1.6em .85em;text-align:center;color:var(--er-dim)}",
    ),
    (
        "rest",
        "",
        ".ot-er-rest>summary,.ot-er-next{display:flex;align-items:center;justify-content:center;gap:.4em;width:100%;box-sizing:border-box;padding:.7em .85em;border:0;border-top:1px solid var(--er-line);background:none;color:var(--er-dim);font:inherit;font-size:.9286em;font-weight:560;list-style:none;cursor:pointer;transition:background-color .15s,color .15s}.ot-er-rest>summary::-webkit-details-marker{display:none}.ot-er-rest>summary:hover,.ot-er-next:hover{background:var(--er-wash);color:var(--er-m)}.ot-er-rest>summary:focus-visible,.ot-er-next:focus-visible{outline:2px solid var(--er-h);outline-offset:-3px;border-radius:var(--er-q)}.ot-er-rest[open]>summary{display:none}.ot-er-rest .ot-er-row:first-child::before{content:\"\";position:absolute;top:0;inset-inline:3.2143em 0;height:1px;background:var(--er-line)}",
    ),
    (
        "group",
        "",
        ".ot-er-group+.ot-er-group{border-top:1px solid var(--er-line)}.ot-er-sum{display:flex;align-items:center;gap:.5em;padding:.6em .85em .5em .9em;color:var(--er-dim);font-size:.8571em;font-weight:620;letter-spacing:.01em;list-style:none;cursor:pointer;transition:background-color .15s,color .15s}.ot-er-sum::-webkit-details-marker{display:none}.ot-er-sum:hover{background:var(--er-wash);color:var(--er-m)}.ot-er-sum:focus-visible{outline:2px solid var(--er-h);outline-offset:-3px;border-radius:var(--er-q)}.ot-er-sum>span{flex:1;min-width:0}\
.ot-er-tally{min-width:1.7em;box-sizing:border-box;padding:0 .5em;border-radius:99px;background:color-mix(in oklab,var(--er-h) 12%,transparent);color:var(--er-t);font-style:normal;font-variant-numeric:tabular-nums;text-align:center;line-height:1.7}.ot-er-group[data-er-done] .ot-er-tally{background:color-mix(in oklab,#059669 14%,transparent);color:var(--er-ok)}.ot-er-sum>svg,.ot-er-chev>svg{transition:rotate .3s SPRING}:is(.ot-er-group,.ot-er-fold):not([open])>summary .ot-er-turned{rotate:-90deg}",
    ),
    (
        "fold",
        "",
        ".ot-er-fold>summary{list-style:none;cursor:pointer;border-radius:var(--er-q)}.ot-er-fold>summary::-webkit-details-marker{display:none}.ot-er-fold>summary:focus-visible{outline:2px solid var(--er-h);outline-offset:-2px}.ot-er-chev{display:grid;place-items:center;width:2.2857em;height:2.2857em;border-radius:.6em;color:var(--er-dim);transition:background-color .15s}.ot-er-fold>summary:hover .ot-er-chev{background:color-mix(in oklab,var(--er-h) 12%,transparent)}\
@supports(interpolate-size:allow-keywords){.ot-er :is(.ot-er-fold,.ot-er-group,.ot-er-rest){interpolate-size:allow-keywords}.ot-er :is(.ot-er-fold,.ot-er-group)::details-content{height:0;opacity:0;overflow:clip}.ot-er :is(.ot-er-fold,.ot-er-group)[open]::details-content{height:auto;opacity:1}MOVES{.ot-er :is(.ot-er-fold,.ot-er-group)::details-content{transition:height .32s OUT,opacity .24s,content-visibility .32s allow-discrete}}}",
    ),
    (
        "mid",
        "",
        ".ot-er[data-er-mid] .ot-er-head{flex-direction:column;text-align:center;gap:.6em;padding-block:1.1em var(--er-hb,1em)}.ot-er[data-er-mid] :is(.ot-er-ring,.ot-er-tile){align-self:center}.ot-er[data-er-mid] .ot-er-tools{position:absolute;top:.55em;inset-inline-end:.55em}.ot-er[data-er-mid] .ot-er-foot{justify-content:center}.ot-er[data-er-mid] .ot-er-ends{margin:0}",
    ),
    (
        "live",
        "@property --er-h{syntax:\"<color>\";inherits:true;initial-value:#dc2626}@keyframes ot-er-pop{from{opacity:0;translate:0 .35em}}@keyframes ot-er-no{0%,to{translate:0}14%{translate:-5px}32%{translate:4px}52%{translate:-3px}74%{translate:1.5px}}@keyframes ot-er-no2{0%,to{translate:0}14%{translate:-5px}32%{translate:4px}52%{translate:-3px}74%{translate:1.5px}}@keyframes ot-er-clip{from,to{overflow:clip}}@keyframes ot-er-halo{from{scale:.9;opacity:.55}to{scale:1.75;opacity:0}}@keyframes ot-er-draw{from{stroke-dashoffset:24}}@keyframes ot-er-ray{0%{stroke-dashoffset:5;opacity:1}55%{stroke-dashoffset:0;opacity:1}to{stroke-dashoffset:-5;opacity:0}}@keyframes ot-er-eye{from{order:0}to{order:1}}@keyframes ot-er-fold{to{--er-rows:0fr;--er-cols:0fr;--er-thin:0;--er-see:hidden}}@keyframes ot-er-shut{to{--er-sh:0;--er-hb:.55em;--er-lid:hidden;--er-non:none}}@keyframes ot-er-gone{to{--er-sq:0;--er-nix:none}}",
        ".ot-er-host{display:contents;--er-hush:.6s}.ot-er-host:has(>.ot-er[data-er-shut]){animation:none,ot-er-shut var(--er-hush) step-end forwards}.ot-er-host:has(>.ot-er[data-er-gone]){animation:ot-er-gone var(--er-hush) step-end forwards}.ot-er-host:has(>.ot-er[data-er-gone][data-er-shut]){animation:ot-er-gone var(--er-hush) step-end forwards,ot-er-shut var(--er-hush) step-end forwards}.ot-er-host.ot-er-host.ot-er-host:has(>.ot-er:focus-visible,>.ot-er :focus-visible){animation-play-state:paused,running}\
@media(hover:hover){.ot-er-host.ot-er-host.ot-er-host:has(>.ot-er:hover){animation-play-state:paused,running}.ot-er[data-er-live]:not([data-er-shut],[data-er-still]):hover>* .ot-er-row[data-er-fixed]{animation-play-state:paused}}\
.ot-er[data-er-gone]{display:var(--er-nix,block);height:var(--er-sq,fit-content);opacity:var(--er-sq,1);overflow:clip}.ot-er[data-er-shut] :is(.ot-er-panel,.ot-er-foot){height:var(--er-sh,auto);opacity:var(--er-sh,1);visibility:var(--er-lid,inherit);overflow:clip}.ot-er[data-er-shut] .ot-er-note{display:var(--er-non,flex)}\
.ot-er-eyes{position:absolute;width:0;height:0;overflow:hidden}.ot-er-eye{position:absolute;width:0;height:0}.ot-er-said{position:absolute;width:1px;height:1px;margin:-1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}\
.ot-er-fit{display:grid;grid-template-rows:var(--er-rows,1fr);visibility:var(--er-see,inherit)}.ot-er[data-er-live] .ot-er-in{min-height:0;min-width:0;overflow:clip}.ot-er[data-er-live] .ot-er-row::before{content:\"\";position:absolute;z-index:1;top:0;inset-inline:3.2143em 0;height:1px;background:var(--er-line);opacity:0}.ot-er[data-er-live] .ot-er-row:not([data-er-fixed])~.ot-er-row:not([data-er-fixed])::before{opacity:1}\
.ot-er-v{stroke-dasharray:24;stroke-dashoffset:24;stroke-width:3;stroke:#fff}.ot-er[data-er-live] :is(.ot-er-name,.ot-er-lone){width:fit-content;background:linear-gradient(currentColor,currentColor) 0 55%/0 1px no-repeat}.ot-er[data-er-live] :is(.ot-er-name,.ot-er-lone):dir(rtl){background-position:100% 55%}\
.ot-er-row[data-er-fixed]{--er-h:#059669}.ot-er-row[data-er-fixed] .ot-er-mark{background:#059669;color:#fff}.ot-er-row[data-er-fixed] .ot-er-g{opacity:0;scale:.5}.ot-er-row[data-er-fixed] .ot-er-v{stroke-dashoffset:0}.ot-er[data-er-live] .ot-er-row[data-er-fixed] :is(.ot-er-name,.ot-er-lone){background-size:100% 1px;color:var(--er-dim)}.ot-er-row[data-er-fixed] :is(.ot-er-text,.ot-er-how,.ot-er-rules){opacity:.82}.ot-er-row[data-er-fixed] :is(.ot-er-arrow,button){opacity:0;visibility:hidden}.ot-er-row[data-er-fixed] .ot-er-go{cursor:default;background:none}\
.ot-er[data-er-live]:not([data-er-still]) .ot-er-row[data-er-fixed]{animation:ot-er-fold var(--er-hush) step-end forwards}.ot-er-arc[data-er-fixed]{stroke:var(--er-f)}.ot-er-row[data-er-kept] :is(.ot-er-name,.ot-er-text,.ot-er-mark,.ot-er-how){opacity:.6}\
.ot-er[data-er-good]{--er-h:#059669}.ot-er-won{position:relative;width:1.4em;height:1.4em;stroke-width:2.75;stroke-dasharray:24;color:var(--er-ok)}.ot-er-rays{position:absolute;inset:-28%;width:156%;height:156%;overflow:visible;fill:none;stroke:var(--er-f);stroke-width:1.6;stroke-linecap:round;stroke-dasharray:5 60;stroke-dashoffset:5;opacity:0;pointer-events:none}\
.ot-er-send{display:inline-flex;align-items:center;gap:.45em;flex:none;min-height:2.4286em;padding:.25em 1.1em;border:0;border-radius:99px;background:linear-gradient(#0b7a5b,#046349);box-shadow:inset 0 1px 0 rgb(255 255 255/.25),0 1px 2px rgb(4 60 44/.4),0 8px 18px -10px #047857;color:#fff;font:inherit;font-weight:600;cursor:pointer;transition:filter .15s,scale .2s SPRING}.ot-er-send:hover{filter:brightness(1.1)}.ot-er-send:active{scale:.97}.ot-er-send:focus-visible{outline:2px solid #059669;outline-offset:2px}\
.ot-er-n>i{position:relative;display:block;width:.62em;height:1.2em;overflow:clip;font-style:normal;text-align:center}.ot-er-n>i::before{content:\"0\\a 1\\a 2\\a 3\\a 4\\a 5\\a 6\\a 7\\a 8\\a 9\";position:absolute;inset-inline:0;top:0;white-space:pre;line-height:1.2;translate:0 calc(var(--er-i,0)*-1.2em)}",
    ),
    (
        "moves",
        "",
        "MOVES{.ot-er-host{--er-hush:.85s}.ot-er{transition:--er-h .6s OUT}.ot-er-fit{transition:grid-template-rows .32s SPRING,visibility 0s}.ot-er-head{transition:padding .35s OUT}.ot-er-mark,.ot-er-g,.ot-er-text,.ot-er-how,.ot-er-rules,.ot-er-arrow{transition:background-color .2s,color .2s,opacity .25s,scale .2s}.ot-er-arc{transition:stroke .42s,stroke-dasharray .5s OUT,stroke-dashoffset .5s OUT}.ot-er-row[data-er-fixed] :is(.ot-er-arrow,button){transition:opacity .2s,visibility 0s .2s}.ot-er-name,.ot-er-lone{transition:background-size .3s .1s OUT,color .25s .1s}.ot-er-v{transition:stroke-dashoffset .28s .08s ease-out}\
.ot-er-row[data-er-fixed] .ot-er-fit{transition:grid-template-rows .3s cubic-bezier(.4,0,.2,1),visibility 0s .3s}.ot-er-row::before{transition:opacity .3s .85s}\
.ot-er-n>i::before{transition:translate .5s SPRING}\
.ot-er[data-er-live] :is(.ot-er-panel,.ot-er-foot){transition:height .32s OUT,padding .32s OUT,opacity .2s}.ot-er[data-er-shut] :is(.ot-er-panel,.ot-er-foot){transition:height .35s OUT,padding .35s OUT,opacity .25s,visibility 0s .35s}\
.ot-er[data-er-good] :is(.ot-er-title,.ot-er-sub){animation:ot-er-pop .34s OUT backwards}.ot-er[data-er-good] .ot-er-sub{animation-delay:.05s}.ot-er-won{animation:ot-er-draw .42s .18s ease-out backwards}.ot-er-rays{animation:ot-er-ray .6s .3s ease-out}.ot-er-ring[data-er-won]::after{content:\"\";position:absolute;inset:0;border-radius:50%;background:#059669;opacity:0;animation:ot-er-halo .7s .12s OUT}.ot-er-send{animation:ot-er-pop .4s .3s SPRING backwards}\
.ot-er[data-er-late]>.ot-er-head{animation:ot-er-pop .32s OUT backwards}.ot-er[data-er-late] .ot-er-in{animation:ot-er-pop .3s .1s OUT backwards}.ot-er[data-er-late] .ot-er-row:nth-child(2) .ot-er-in{animation-delay:.135s}.ot-er[data-er-late] .ot-er-row:nth-child(3) .ot-er-in{animation-delay:.17s}.ot-er[data-er-late] .ot-er-row:nth-child(4) .ot-er-in{animation-delay:.205s}.ot-er[data-er-late] .ot-er-row:nth-child(n+5) .ot-er-in{animation-delay:.24s}\
.ot-er[data-er-late=a]{animation:ot-er-no .42s .24s ease-out,ot-er-clip .34s}.ot-er[data-er-late=b]{animation:ot-er-no2 .42s .24s ease-out,ot-er-clip .34s}}\
@supports(interpolate-size:allow-keywords){MOVES{.ot-er{interpolate-size:allow-keywords;transition:--er-h .6s OUT,height .32s OUT,opacity .22s,display .32s allow-discrete}.ot-er[data-er-gone]{transition:height .4s OUT,padding .4s OUT,opacity .25s,display .4s allow-discrete}.ot-er[data-er-live]:not([hidden]){@starting-style{height:0;opacity:0}}.ot-er[hidden]{height:0;opacity:0;overflow:clip;transition:height .24s ease-in,opacity .18s ease-in,display .24s allow-discrete}}}",
    ),
    (
        "wait",
        "@keyframes ot-er-fill{from{transform:scaleX(0)}}",
        ".ot-er-retry{position:relative;isolation:isolate;overflow:hidden;font-variant-numeric:tabular-nums}.ot-er-retry[data-er-wait]::before{content:\"\";position:absolute;z-index:-1;inset:0;background:color-mix(in oklab,var(--er-h) 16%,transparent);transform-origin:0 50%;animation:ot-er-fill 1s linear both}.ot-er-retry[data-er-wait]:dir(rtl)::before{transform-origin:100% 50%}.ot-er-retry:not([data-er-wait])>svg{transition:rotate .4s SPRING}.ot-er-retry:not([data-er-wait]):hover>svg{rotate:60deg}",
    ),
    (
        "walk",
        "@keyframes ot-er-seen{0%{opacity:1;visibility:visible}6%,94%{opacity:0;visibility:hidden}to{opacity:1;visibility:visible}}@keyframes ot-er-up{from{opacity:0;translate:0 1rem;scale:.96}}",
        ".ot-er-bar{position:fixed;z-index:60;inset-inline:0;bottom:max(1rem,env(safe-area-inset-bottom));display:flex;justify-content:center;padding-inline:1rem;pointer-events:none;font-size:.875rem;line-height:1.35}.ot-er-pill{display:flex;align-items:center;gap:.7em;min-width:0;max-width:min(100%,30rem);padding:.4em .45em .4em .5em;border-radius:99px;background:#1c1917;color:#fafaf9;box-shadow:inset 0 0 0 1px rgb(255 255 255/.14),inset 0 1px 0 rgb(255 255 255/.12),0 2px 6px rgb(0 0 0/.25),0 18px 40px -12px rgb(0 0 0/.55);pointer-events:auto}\
.ot-er-bar{--er-m:#fafaf9;--er-dim:#b8b2ac;--er-t:#fff;--er-ok:#6ee7b7;--er-a:72%;--er-f:#34d399}.ot-er-bar .ot-er-ring{width:2em;height:2em;align-self:center;font-size:.9286em}.ot-er-bar .ot-er-arc{stroke-width:3.2}.ot-er-at{flex:1;min-width:0}.ot-er-at>b{display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:600}.ot-er-at>small{display:block;overflow:hidden;text-overflow:ellipsis;color:#b8b2ac;font-size:.8571em;font-variant-numeric:tabular-nums;white-space:nowrap}\
.ot-er-bar .ot-er-tool{border-radius:50%}.ot-er-bar .ot-er-tool:hover{background:rgb(255 255 255/.14)}.ot-er-bar .ot-er-tool:focus-visible{outline-color:#fff}.ot-er-bar .ot-er-send{min-height:2.1429em}\
.ot-er-tool.ot-er-step{width:auto;grid-auto-flow:column;gap:.35em;padding-inline:.9em;border-radius:99px;background:rgb(255 255 255/.12);color:#fff;font-weight:600}\
MOVES{.ot-er-pill{animation:ot-er-up .32s SPRING}}\
@supports(timeline-scope:--a) and (animation-timeline:view()){.ot-er-host{timeline-scope:--ot-er-box}.ot-er{view-timeline:--ot-er-box block}.ot-er-bar{animation:ot-er-seen linear both;animation-timeline:--ot-er-box;animation-range:cover}}@media print{.ot-er-bar{display:none}}",
    ),
    (
        "native",
        "",
        ".ot-er-nat{position:absolute;top:calc(var(--er-x) + .513em);inset-inline-start:calc(var(--er-x) + .513em);display:grid;place-items:center;width:2.333em;height:2.333em;font-size:1.0714em;font-weight:680;letter-spacing:-.03em;color:var(--er-t);font-variant-numeric:tabular-nums}.ot-er-nat::before{content:counter(ot-er)}.ot-er{counter-reset:ot-er}.ot-er:has(>.ot-er-nat) .ot-er-panel{container-type:normal}.ot-er-row[data-er-k]{counter-increment:ot-er}.ot-er-i.ot-er-win{display:none}.ot-er-mark{position:relative}.ot-er-v{stroke-dasharray:24;stroke-dashoffset:24;stroke-width:3;stroke:#fff}MOVES{.ot-er-v{transition:stroke-dashoffset .28s ease-out}.ot-er-mark,.ot-er-arc,.ot-er-g{transition:background-color .2s,stroke .4s,opacity .2s}}",
    ),
    (
        "weights",
        "",
        ".ot-er-row[data-er-w=warning]{--er-h:#d97706;--er-t:color-mix(in srgb,var(--er-h) var(--er-k),var(--er-m))}.ot-er-row[data-er-w=hint]{--er-h:#0284c7;--er-t:color-mix(in srgb,var(--er-h) var(--er-k),var(--er-m))}.ot-er-arc[data-er-w=warning]:not([data-er-fixed]){stroke:color-mix(in srgb,#d97706 min(var(--er-a),94%),var(--er-m))}",
    ),
    (
        "calm",
        "",
        "@media print{.ot-er{box-shadow:none;background:none;break-inside:avoid}.ot-er :is(.ot-er-tools,.ot-er-arrow,.ot-er-btn){display:none}}@media(forced-colors:active){.ot-er :is(.ot-er-mark,.ot-er-panel){border:1px solid}.ot-er-arc{stroke:CanvasText}}",
    ),
    (
        "inline",
        "",
        ".ot-er[data-er-lay=inline]{--er-x:0rem;border:0;border-radius:0;background:none;box-shadow:none}.ot-er[data-er-lay=inline] .ot-er-panel{overflow:visible;border-radius:0;background:none;box-shadow:none}.ot-er[data-er-lay=inline] .ot-er-head{padding:0 0 .35em}.ot-er[data-er-lay=inline] .ot-er-go{padding-inline:.4em}.ot-er[data-er-lay=inline] .ot-er-row::before{inset-inline-start:2.8571em}.ot-er[data-er-lay=inline] .ot-er-go{border-radius:.6em}.ot-er[data-er-lay=inline] .ot-er-extra{padding-inline:2.8571em .4em}",
    ),
    (
        "line",
        "",
        ".ot-er[data-er-lay=line]{--er-r:1rem;display:flex;flex-wrap:wrap;align-items:center;gap:.25em .5em;padding:var(--er-sq,.4em) .5em}.ot-er[data-er-lay=line][hidden]{display:none}.ot-er[data-er-lay=line][data-er-gone]{display:var(--er-nix,flex)}.ot-er[data-er-lay=line] .ot-er-head{padding:0 .35em 0 0;gap:.6em}.ot-er[data-er-lay=line] .ot-er-ring{width:2em;height:2em;font-size:.9286em}.ot-er[data-er-lay=line] .ot-er-tile{width:2em;height:2em}.ot-er[data-er-lay=line] .ot-er-title{font-size:1em}.ot-er[data-er-lay=line] .ot-er-panel{flex:0 1 auto;min-width:0;container-type:normal;background:none;box-shadow:none;border-radius:0;overflow:visible}.ot-er[data-er-lay=line] .ot-er-list{display:flex;flex-wrap:wrap;gap:.35em}.ot-er[data-er-lay=line] .ot-er-row::before{display:none}\
.ot-er[data-er-lay=line] .ot-er-go{display:inline-flex;align-items:center;gap:.4em;padding:.2em .8em .2em .3em;border-radius:99px;background:var(--er-p);box-shadow:0 0 0 1px var(--er-line),0 1px 2px var(--er-fall)}.ot-er[data-er-lay=line] a.ot-er-go:hover{background:color-mix(in oklab,var(--er-h) 8%,var(--er-p));box-shadow:0 0 0 1px color-mix(in oklab,var(--er-h) 40%,transparent)}.ot-er[data-er-lay=line] a.ot-er-go:focus-visible{border-radius:99px;outline-offset:1px}.ot-er[data-er-lay=line] .ot-er-mark{margin:0;width:1.5em;height:1.5em}@media(pointer:coarse){.ot-er[data-er-lay=line] .ot-er-go{min-height:2.6em}}.ot-er[data-er-lay=line] .ot-er-name{font-weight:560}.ot-er[data-er-lay=line] .ot-er-foot{padding:0;margin-inline-start:auto}\
.ot-er[data-er-lay=line] .ot-er-fit{grid-template:1fr/var(--er-cols,1fr);opacity:var(--er-thin,1)}MOVES{.ot-er[data-er-lay=line] .ot-er-fit{transition:grid-template-columns .3s,opacity .2s,visibility 0s .3s}}.ot-er[data-er-lay=line][data-er-live] .ot-er-in{overflow:visible}.ot-er[data-er-lay=line][data-er-live] .ot-er-row[data-er-fixed] .ot-er-in{overflow:clip}.ot-er[data-er-lay=line][data-er-shut]{flex-wrap:nowrap}.ot-er[data-er-lay=line][data-er-shut] .ot-er-panel{display:var(--er-non,block)}",
    ),
    (
        "banner",
        "",
        ".ot-er[data-er-lay=banner]{--er-r:0rem;--er-q:.875rem;border-width:0 0 1px;box-shadow:inset 0 1px 0 var(--er-top)}.ot-er[data-er-lay=banner]::before{content:\"\";position:absolute;inset-block:0;inset-inline-start:0;width:3px;background:var(--er-h)}.ot-er[data-er-lay=banner]{padding:var(--er-sq,.75em) clamp(.75rem,3vw,1.5rem)}@media(min-width:48rem){.ot-er[data-er-lay=banner]{display:grid;grid-template-columns:minmax(13rem,1fr) minmax(0,2fr);align-items:start;gap:0 1.5rem}.ot-er[data-er-lay=banner][hidden]{display:none}.ot-er[data-er-lay=banner][data-er-gone]{display:var(--er-nix,grid)}.ot-er[data-er-lay=banner] .ot-er-foot{grid-column:1/-1}}",
    ),
    (
        "rail",
        "",
        ".ot-er[data-er-lay=rail]{position:sticky;top:var(--er-stay,1.5rem);max-width:20rem}.ot-er[data-er-lay=rail] .ot-er-row::before{display:none}.ot-er[data-er-lay=rail] .ot-er-row:not(:last-child) .ot-er-mark::after{content:\"\";position:absolute;top:calc(100% + .2em);left:calc(50% - 1px);width:2px;height:100vh;background:color-mix(in oklab,var(--er-h) 22%,var(--er-line));border-radius:2px}.ot-er[data-er-lay=rail] .ot-er-go{position:relative;overflow:clip;padding-block:.6em .75em}.ot-er[data-er-lay=rail] .ot-er-mark{position:relative}.ot-er[data-er-lay=rail] .ot-er-row[data-er-fixed] .ot-er-mark::after{background:#059669}.ot-er[data-er-lay=rail] .ot-er-row:not(:last-child) .ot-er-go{clip-path:inset(0)}@media(max-width:48rem){.ot-er[data-er-lay=rail]{position:relative;top:auto;max-width:none}}",
    ),
    (
        "float",
        "",
        ".ot-er[data-er-lay=float]{position:fixed;z-index:50;bottom:max(1rem,env(safe-area-inset-bottom));inset-inline-end:1rem;width:min(23rem,calc(100% - 2rem));box-shadow:inset 0 1px 0 var(--er-top),0 0 0 1px var(--er-line),0 24px 56px -16px rgb(28 25 23/.4),0 4px 12px var(--er-fall)}.ot-er[data-er-lay=float][data-er-inside]{position:absolute}.ot-er[data-er-lay=float] .ot-er-panel{max-height:min(22rem,55vh);overflow-y:auto;overscroll-behavior:contain}.ot-er[data-er-lay=float]:has(>.ot-er-fold:not([open])){width:max-content;max-width:calc(100% - 2rem);--er-r:1.75rem}.ot-er[data-er-lay=float]:has(>.ot-er-fold:not([open])) .ot-er-head{padding:.2em .25em}.ot-er[data-er-lay=float]{interpolate-size:allow-keywords}MOVES{.ot-er[data-er-lay=float] :is(.ot-er-panel,.ot-er-foot){transition:height .3s OUT,opacity .2s,visibility .3s}}",
    ),
    (
        "sheet",
        "",
        "@media(max-width:40rem){.ot-er[data-er-lay=sheet]{position:fixed;z-index:50;inset-inline:0;bottom:0;width:100%;border-width:1px 0 0;border-radius:1.25rem 1.25rem 0 0;padding-bottom:max(var(--er-x),env(safe-area-inset-bottom));box-shadow:inset 0 1px 0 var(--er-top),0 -18px 48px -12px rgb(28 25 23/.35)}.ot-er[data-er-lay=sheet] .ot-er-panel{max-height:46vh;overflow-y:auto;overscroll-behavior:contain}}.ot-er[data-er-lay=sheet][data-er-inside]{position:absolute;z-index:5;inset-inline:0;bottom:0;width:100%;border-width:1px 0 0;border-radius:1.25rem 1.25rem 0 0;box-shadow:inset 0 1px 0 var(--er-top),0 -18px 48px -12px rgb(28 25 23/.35)}.ot-er[data-er-lay=sheet][data-er-inside] .ot-er-panel{max-height:15rem;overflow-y:auto}\
.ot-er-grip{display:none;width:2.25rem;height:.25rem;margin:.35rem auto .1rem;border-radius:9px;background:color-mix(in oklab,var(--er-m) 22%,transparent)}.ot-er[data-er-inside] .ot-er-grip{display:block}@media(max-width:40rem){.ot-er-grip{display:block}}.ot-er[data-er-lay=sheet]{interpolate-size:allow-keywords}MOVES{.ot-er[data-er-lay=sheet] :is(.ot-er-panel,.ot-er-foot){transition:height .3s OUT,opacity .2s,visibility .3s}}",
    ),
    (
        "card",
        "",
        ".ot-er[data-er-lay=card]{--er-r:1.5rem;--er-x:.4375rem}.ot-er[data-er-lay=card] .ot-er-head{flex-direction:column;gap:.9em;padding:1.6em 1em 1.3em;text-align:center}.ot-er[data-er-lay=card] .ot-er-title{font-size:1.2857em;letter-spacing:-.018em}.ot-er[data-er-lay=card] .ot-er-tools{position:absolute;top:.6em;inset-inline-end:.6em}.ot-er[data-er-lay=card] .ot-er-foot{justify-content:center;--er-fa:.9em;--er-fb:.7em}.ot-er[data-er-lay=card] .ot-er-ends{margin:0}\
.ot-er-art{position:relative;display:grid;gap:.45em;box-sizing:border-box;width:8.5em;padding:.85em .8em;border-radius:.9em;background:var(--er-p);box-shadow:0 0 0 1px var(--er-line),0 1px 2px var(--er-fall),0 16px 28px -16px color-mix(in oklab,var(--er-h) 55%,transparent);rotate:-2.5deg}.ot-er-art::before{content:\"\";position:absolute;z-index:-1;inset:.35em -.35em -.35em .35em;border-radius:.9em;background:color-mix(in oklab,var(--er-h) 14%,var(--er-p));box-shadow:0 0 0 1px var(--er-line);rotate:6deg}.ot-er-bit{display:flex;align-items:center;gap:.45em;height:.85em}.ot-er-bit::before{content:\"\";flex:none;width:.65em;height:.65em;border-radius:50%;background:var(--er-h);transition:background-color .4s}.ot-er-bit::after{content:\"\";flex:1;height:.36em;border-radius:9px;background:color-mix(in oklab,var(--er-h) 30%,var(--er-line));transition:background-color .4s}.ot-er-bit:nth-child(even)::after{margin-inline-end:26%}.ot-er-bit[data-er-fixed]::before{background:#059669}.ot-er-bit[data-er-fixed]::after{background:color-mix(in oklab,#059669 34%,var(--er-line))}",
    ),
    (
        "table",
        "",
        ".ot-er[data-er-lay=table] .ot-er-row::before{inset-inline-start:0}.ot-er[data-er-lay=table] .ot-er-go,.ot-er-cols{display:grid;grid-template-columns:3.4em minmax(4em,.7fr) minmax(4em,.8fr) minmax(0,1.6fr) 1.3em;align-items:baseline;gap:0 .9em;padding:.6em .95em}.ot-er[data-er-lay=table] .ot-er-go[data-er-flat],.ot-er-cols[data-er-flat]{grid-template-columns:minmax(4em,.7fr) minmax(4em,.8fr) minmax(0,1.6fr) 1.3em}.ot-er-cols{padding-block:.5em;border-bottom:1px solid var(--er-line);background:var(--er-wash);color:var(--er-dim);font-weight:600}.ot-er-cols>.ot-er-cell{font-size:.8571em}.ot-er-cell{min-width:0;overflow-wrap:anywhere}.ot-er-cell>.ot-er-val{overflow:clip;text-overflow:ellipsis;white-space:nowrap;vertical-align:bottom}.ot-er-num{color:var(--er-dim);font:500 .8929em/1.6 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-variant-numeric:tabular-nums}.ot-er[data-er-lay=table] .ot-er-extra{padding-inline:.95em}\
@container ot-er (max-width:33rem){.ot-er-cols,.ot-er-cols[data-er-flat]{display:none}.ot-er[data-er-lay=table] .ot-er-go,.ot-er[data-er-lay=table] .ot-er-go[data-er-flat]{display:flex;flex-wrap:wrap;gap:.1em .6em}.ot-er[data-er-lay=table] .ot-er-cell:last-of-type{flex:1 1 100%}.ot-er[data-er-lay=table] .ot-er-arrow{display:none}}",
    ),
    (
        "terminal",
        "@keyframes ot-er-caret{50%{opacity:0}}",
        ".ot-er[data-er-lay=terminal]{--er-r:.875rem;--er-x:0rem;overflow:clip;border-color:rgb(255 255 255/.12);background:#0f0d13;box-shadow:inset 0 1px 0 rgb(255 255 255/.09),0 24px 48px -24px rgb(0 0 0/.6);font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:.8125rem;line-height:1.65}.ot-er[data-er-lay=terminal] .ot-er-panel{border-radius:0;background:none;box-shadow:none}.ot-er[data-er-lay=terminal] .ot-er-head{gap:.6em;padding:.65em .95em;border-bottom:1px solid rgb(255 255 255/.09);background:rgb(255 255 255/.035)}.ot-er[data-er-lay=terminal] .ot-er-title{font-size:1em;font-weight:600;letter-spacing:0}.ot-er[data-er-lay=terminal] .ot-er-sub{display:inline}.ot-er[data-er-lay=terminal] .ot-er-row::before{display:none}\
.ot-er-dots{display:flex;gap:.4em}.ot-er-dots>i{width:.7em;height:.7em;border-radius:50%;background:#ff5f57}.ot-er-dots>i:nth-child(2){background:#febc2e}.ot-er-dots>i:nth-child(3){background:#28c840}\
.ot-er-out{display:block;padding:.75em .95em;color:#e7e5e4;text-decoration:none;white-space:pre-wrap;overflow-wrap:anywhere;outline:0;transition:background-color .15s}a.ot-er-out:hover{background:rgb(255 255 255/.045)}a.ot-er-out:focus-visible{outline:2px solid #fb7185;outline-offset:-3px}.ot-er-out>span{display:block}.ot-er-out b{font-weight:700;color:#ff8f9c}.ot-er-out strong{font-weight:650;color:#fff}.ot-er-out em{font-style:normal;color:#7dd3fc}.ot-er-out u{color:#ff8f9c;text-decoration:none}.ot-er-out q{quotes:none;color:#86efac}.ot-er-row[data-er-w=warning] .ot-er-out :is(b,u){color:#fcd34d}.ot-er-row[data-er-w=hint] .ot-er-out :is(b,u){color:#7dd3fc}.ot-er-row[data-er-fixed] .ot-er-out{opacity:.5;text-decoration:line-through}\
.ot-er-end{margin:0;padding:.2em .95em .95em;color:#b8b2ac}.ot-er-end::after{content:\"\";display:inline-block;width:.55em;height:1.05em;margin-inline-start:.4em;vertical-align:-.18em;background:#e7e5e4}MOVES{.ot-er-end::after{animation:ot-er-caret 1.1s steps(1) infinite}}.ot-er[data-er-lay=terminal] .ot-er-extra{padding-inline:.95em}.ot-er[data-er-lay=terminal] .ot-er-foot{padding-inline:.95em;--er-fb:.65em;border-top:var(--er-sh,1px) solid rgb(255 255 255/.09)}",
    ),
    ("paint-outline", "", ".ot-er[data-er-paint=outline]{background:none;border-color:color-mix(in oklab,var(--er-h) 48%,var(--er-line));box-shadow:none}"),
    ("paint-dashed", "", ".ot-er[data-er-paint=dashed]{background:none;border:1px dashed color-mix(in oklab,var(--er-h) 62%,var(--er-line));box-shadow:none}"),
    (
        "paint-ghost",
        "",
        ".ot-er[data-er-paint=ghost],.ot-er[data-er-paint=link]{border-color:transparent;background:none;box-shadow:none}",
    ),
    (
        "paint-solid",
        "",
        ".ot-er[data-er-paint=solid]{border-color:transparent;background:linear-gradient(color-mix(in srgb,var(--er-h) var(--er-s,72%),#1c1917),color-mix(in srgb,var(--er-h) calc(var(--er-s,72%) - 12%),#1c1917));box-shadow:inset 0 1px 0 rgb(255 255 255/.22),0 1px 2px var(--er-fall),0 18px 36px -20px var(--er-h)}.ot-er[data-er-paint=solid]>:is(.ot-er-head,.ot-er-foot),.ot-er[data-er-paint=solid]>.ot-er-fold>:is(.ot-er-head,.ot-er-foot){--er-m:#fff;--er-dim:rgb(255 255 255/.86);--er-t:#fff;--er-ok:#fff;color:#fff}.ot-er[data-er-paint=solid]>.ot-er-head .ot-er-arc,.ot-er[data-er-paint=solid]>.ot-er-fold .ot-er-head .ot-er-arc{stroke:#fff}.ot-er[data-er-paint=solid] .ot-er-head .ot-er-arc[data-er-fixed]{stroke:rgb(255 255 255/.38)}.ot-er[data-er-paint=solid] .ot-er-head .ot-er-tool:hover{background:rgb(255 255 255/.18)}.ot-er[data-er-paint=solid] .ot-er-head .ot-er-tile{background:rgb(255 255 255/.18);box-shadow:inset 0 0 0 1px rgb(255 255 255/.22)}.ot-er[data-er-paint=solid] .ot-er-send{background:#fff;color:#065f46}.ot-er[data-er-paint=solid] .ot-er-foot code{color:#fff}",
    ),
    (
        "paint-rest",
        "",
        ".ot-er[data-er-paint=glass]{background:color-mix(in oklab,color-mix(in oklab,var(--er-h) 14%,var(--er-b)) 62%,transparent);-webkit-backdrop-filter:blur(18px) saturate(1.7);backdrop-filter:blur(18px) saturate(1.7);box-shadow:inset 0 1px 0 var(--er-top),inset 0 0 0 1px rgb(255 255 255/.12),0 20px 44px -24px rgb(28 25 23/.5)}.ot-er[data-er-paint=glass] .ot-er-panel{background:color-mix(in oklab,var(--er-p) 82%,transparent)}\
.ot-er[data-er-paint=gradient]{border-color:transparent;background:linear-gradient(120deg,color-mix(in oklab,var(--er-h) 15%,var(--er-b)),color-mix(in oklab,var(--er-g) 15%,var(--er-b))) padding-box,linear-gradient(120deg,var(--er-h),var(--er-g)) border-box}\
.ot-er[data-er-paint=glow]{border-color:color-mix(in oklab,var(--er-h) 58%,transparent);box-shadow:inset 0 1px 0 var(--er-top),0 0 0 4px color-mix(in oklab,var(--er-h) 11%,transparent),0 0 40px -6px color-mix(in oklab,var(--er-h) 48%,transparent)}\
.ot-er[data-er-paint=raised]{box-shadow:inset 0 1px 0 var(--er-top),0 3px 0 color-mix(in oklab,var(--er-h) 34%,var(--er-b)),0 16px 28px -14px var(--er-fall)}\
.ot-er[data-er-paint=shadow]{border-color:var(--er-line);background:var(--er-p);box-shadow:0 1px 2px var(--er-fall),0 24px 48px -20px rgb(28 25 23/.32)}.ot-er[data-er-paint=shadow] .ot-er-panel{box-shadow:none;border-radius:0;border-top:var(--er-sh,1px) solid var(--er-line);margin-inline:calc(var(--er-x)*-1)}.ot-er[data-er-paint=shadow] .ot-er-panel:nth-last-child(-n+2){margin-bottom:var(--er-sh,calc(var(--er-x)*-1));border-radius:0 0 calc(var(--er-r) - 1px) calc(var(--er-r) - 1px)}.ot-er[data-er-paint=shadow] .ot-er-foot{border-top:var(--er-sh,1px) solid var(--er-line);margin-inline:calc(var(--er-x)*-1)}",
    ),
];

const LOOKS: [(&str, &str, &str); 8] = [
    (
        "neon",
        "",
        "&{border-color:color-mix(in oklab,var(--er-h) 80%,#fff);background:#0c0a12;box-shadow:0 0 0 1px color-mix(in oklab,var(--er-h) 40%,transparent),0 0 26px -4px var(--er-h),inset 0 0 26px -14px var(--er-h)}& .ot-er-title{text-shadow:0 0 18px color-mix(in oklab,var(--er-h) 90%,transparent)}& .ot-er-arc{filter:drop-shadow(0 0 3px var(--er-h))}& .ot-er-panel{background:rgb(255 255 255/.035)}& .ot-er-arc[data-er-fixed]{filter:drop-shadow(0 0 3px var(--er-f))}",
    ),
    (
        "aurora",
        "@keyframes ot-er-sky{to{background-position:0 0,100% 100%,0 100%,0 0}}",
        "&{border-color:rgb(255 255 255/.16);background:radial-gradient(60% 120% at 12% 0,color-mix(in oklab,var(--er-h) var(--er-sky,62%),transparent),transparent 70%),radial-gradient(50% 120% at 88% 0,color-mix(in oklab,var(--er-g) 58%,transparent),transparent 72%),radial-gradient(60% 90% at 50% 100%,rgb(56 189 248/.2),transparent 70%),#14101f;background-size:180% 100%,170% 100%,100% 100%,auto}& .ot-er-panel{background:rgb(15 12 24/.78)}MOVES{&{animation:ot-er-sky 16s ease-in-out infinite alternate}}",
    ),
    (
        "clay",
        "",
        "&{--er-r:1.75rem;--er-x:.5rem;border:0;background:color-mix(in oklab,var(--er-h) 22%,var(--er-b));box-shadow:inset 0 -6px 12px color-mix(in oklab,var(--er-h) 26%,transparent),inset 0 5px 10px var(--er-top),0 18px 32px -18px color-mix(in oklab,var(--er-h) 70%,transparent)}& .ot-er-panel{box-shadow:inset 0 -3px 8px var(--er-fall),0 2px 6px var(--er-fall)}& .ot-er-mark{box-shadow:inset 0 -2px 3px color-mix(in oklab,var(--er-h) 26%,transparent),inset 0 1px 2px var(--er-top)}",
    ),
    (
        "crystal",
        "",
        "&{border-color:color-mix(in oklab,var(--er-h) 34%,rgb(255 255 255/.5));background:linear-gradient(135deg,color-mix(in oklab,var(--er-h) 18%,var(--er-b)) 0 24%,color-mix(in oklab,var(--er-h) 7%,var(--er-b)) 24% 46%,color-mix(in oklab,var(--er-h) 14%,var(--er-b)) 46% 72%,color-mix(in oklab,var(--er-h) 5%,var(--er-b)) 72%);box-shadow:inset 0 1px 0 var(--er-top),inset 0 0 0 1px var(--er-line),0 20px 40px -24px var(--er-h)}& .ot-er-panel{background:color-mix(in oklab,var(--er-p) 90%,transparent)}",
    ),
    (
        "holo",
        "@keyframes ot-er-foil{to{background-position:200% 0,0 0}}",
        "&{border:1.5px solid transparent;background:linear-gradient(color-mix(in oklab,var(--er-h) 5%,var(--er-b)),color-mix(in oklab,var(--er-h) 5%,var(--er-b))) padding-box,linear-gradient(100deg,#f472b6,#fbbf24,#34d399,#38bdf8,#a78bfa,#f472b6) border-box;background-size:auto,200% 100%}MOVES{&{animation:ot-er-foil 9s linear infinite}}",
    ),
    (
        "paper",
        "",
        "&{--er-r:.25rem;--er-x:.5rem;border-color:#d9cfb8;background:linear-gradient(174deg,#fffcf3,#f8f0db);box-shadow:0 1px 1px rgb(68 52 20/.16),0 14px 26px -16px rgb(68 52 20/.5)}&::before{content:\"\";position:absolute;top:-.6rem;left:calc(50% - 2.6rem);width:5.2rem;height:1.25rem;background:color-mix(in oklab,var(--er-h) 26%,rgb(255 250 235/.86));rotate:-1.5deg;box-shadow:0 1px 2px rgb(68 52 20/.2)}& .ot-er-panel{background:rgb(255 253 246/.88);box-shadow:0 0 0 1px #e3d9c2}& .ot-er-title{font-family:\"Iowan Old Style\",\"New York\",Palatino,Georgia,serif;font-size:1.2143em}",
    ),
    (
        "metal",
        "",
        "&{border-color:color-mix(in oklab,var(--er-m) 32%,var(--er-b));background:repeating-linear-gradient(90deg,color-mix(in oklab,var(--er-m) 3%,transparent) 0 1px,transparent 1px 3px),linear-gradient(180deg,color-mix(in oklab,var(--er-m) 5%,var(--er-b)),color-mix(in oklab,var(--er-m) 15%,var(--er-b)) 48%,color-mix(in oklab,var(--er-m) 20%,var(--er-b)) 52%,color-mix(in oklab,var(--er-m) 10%,var(--er-b)));box-shadow:inset 0 1px 0 var(--er-top),inset 0 -1px 0 var(--er-line),0 14px 28px -16px rgb(28 25 23/.55)}& .ot-er-panel{box-shadow:inset 0 1px 2px var(--er-line),0 1px 0 var(--er-top)}",
    ),
    ("terminal", "", ""),
];

const ROUNDS: [(&str, &str); 7] = [("0", "0rem"), ("xs", ".25rem"), ("sm", ".375rem"), ("md", ".5rem"), ("lg", ".75rem"), ("xl", "1rem"), ("xxl", "1.5rem")];
const SIZES: [(&str, &str); 4] = [("xs", ".75rem"), ("sm", ".8125rem"), ("lg", "1rem"), ("xl", "1.125rem")];

fn dressed(css: &str) -> String {
    css.replace("SPRING", SPRING)
        .replace(" OUT", &format!(" {OUT}"))
        .replace("MOVES", MOVES)
        .replace(".ot-er[data-er-lay=", &strong(2, "[data-er-lay="))
        .replace(".ot-er[data-er-paint=", &strong(3, "[data-er-paint="))
}

fn strong(times: usize, end: &str) -> String {
    format!("{}{end}", ".ot-er".repeat(times))
}

pub fn sheet(names: &[&str], skin: Option<&str>) -> String {
    let wanted = || BLOCKS.iter().filter(|(name, ..)| names.contains(name));
    let look = LOOKS.iter().find(|(name, ..)| skin == Some(*name));
    let mut outside: String = wanted().map(|(_, outside, _)| *outside).collect();
    let mut inside: String = wanted().map(|(.., inside)| *inside).collect();
    if let Some((name, frames, css)) = look {
        outside += frames;
        inside += &css.replace('&', &strong(4, &format!("[data-er-skin={name}]")));
    }
    dressed(&format!("{outside}@layer components{{{inside}}}"))
}

pub fn second(color: Color) -> &'static str {
    match hue(color) {
        "red" | "rose" => "#ea580c",
        "orange" | "amber" | "yellow" => "#db2777",
        "lime" | "green" | "emerald" => "#0891b2",
        "teal" | "cyan" => "#4f46e5",
        "sky" | "blue" => "#9333ea",
        "indigo" | "violet" | "purple" => "#db2777",
        "fuchsia" | "pink" => "#ea580c",
        _ => "#78716c",
    }
}

pub fn tone(color: Color, own: Option<&str>) -> (String, String, String) {
    let name = own.map_or_else(|| hue(color).to_string(), |own| format!("o{}", own.trim_start_matches('#')));
    let code = own.unwrap_or_else(|| hex(hue(color))).to_string();
    let rule = format!("[data-er-hue={name}]{{--er-h:{code};--er-g:{}{}}}", second(color), depths(&code));
    (name, code, rule)
}

fn depths(code: &str) -> String {
    let Some(tone) = Rgba::from_hex(code) else { return String::new() };
    let ink = |code: &str| Rgba::from_hex(code).unwrap_or(tone);
    let (dark, pale, white) = (ink("#1c1917"), ink("#fafaf9"), ink("#ffffff"));
    let (paper, sky, panel, tinted) = (ink("#f8f0db"), ink("#14101f"), ink("#1a1618"), tone.mix(ink("#100c0d"), 0.78));
    let night = if tinted.glow() > panel.glow() { tinted } else { panel };
    let quiet = ink("#c8c3be");
    let kept = |most: u32, good: &dyn Fn(f64) -> bool| (0..=most).rev().find(|share| good(f64::from(*share) / 100.0)).unwrap_or_default();
    let all = [
        ("kd", 78, kept(78, &|share| dark.mix(tone, share).contrast(paper) >= 4.55)),
        ("kn", 58, kept(58, &|share| pale.mix(tone, share).contrast(night) >= 4.55)),
        ("ad", 100, kept(100, &|share| dark.mix(tone, share).contrast(paper) >= 3.05)),
        ("an", 80, kept(80, &|share| pale.mix(tone, share).contrast(night) >= 3.05)),
        ("s", 72, kept(72, &|share| {
            let ground = dark.mix(tone, share);
            ground.mix(white, 0.86).contrast(ground) >= 4.55
        })),
        ("sky", 62, kept(62, &|share| quiet.contrast(sky.mix(tone, share)) >= 4.55)),
    ];
    all.into_iter().filter(|(_, most, share)| share < most).map(|(name, _, share)| format!(";--er-{name}:{share}%")).collect()
}

pub fn round(name: &str) -> String {
    ROUNDS.iter().find(|(known, _)| *known == name).map_or(String::new(), |(_, long)| format!("{}{{--er-r:{long}}}", strong(5, &format!("[data-er-round=\"{name}\"]"))))
}

pub fn size(name: &str) -> String {
    SIZES.iter().find(|(known, _)| *known == name).map_or(String::new(), |(_, long)| format!("{}{{font-size:{long}}}", strong(5, &format!("[data-er-size={name}]"))))
}

pub fn digits() -> String {
    (1..=9).map(|digit| format!(".ot-er-n>[data-er-d=\"{digit}\"]{{--er-i:{digit}}}")).collect()
}

pub fn layered(css: &str) -> String {
    format!("@layer components{{{css}}}")
}

pub fn escaped(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for (at, letter) in id.chars().enumerate() {
        match letter {
            '0'..='9' if at == 0 => out.push_str(&format!("\\3{letter} ")),
            '-' if at == 0 && id.len() == 1 => out.push_str("\\-"),
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => out.push(letter),
            letter if letter.is_control() => out.push_str(&format!("\\{:x} ", letter as u32)),
            letter if !letter.is_ascii() => out.push(letter),
            letter => {
                out.push('\\');
                out.push(letter);
            }
        }
    }
    out
}

fn framed(spot: &str) -> String {
    format!(":is({FRAMES}):has({spot}),{spot}:not(:is({FRAMES}) *)")
}

const AIM: &str = "0%{outline:3px solid transparent;outline-offset:14px}24%{outline:3px solid var(--er-aim);outline-offset:3px}72%{outline:3px solid var(--er-aim);outline-offset:3px}to{outline:3px solid transparent;outline-offset:3px}";
const CALM: &str = "0%{outline:3px solid transparent;outline-offset:3px}12%,72%{outline:3px solid var(--er-aim);outline-offset:3px}to{outline:3px solid transparent;outline-offset:3px}";

fn ringed(name: &str, spot: &str, tone: &str) -> String {
    format!(
        "@keyframes ot-er-{name}{{{AIM}}}@keyframes ot-er-{name}-calm{{{CALM}}}{}{{--er-aim:color-mix(in oklab,{tone} 80%,transparent);animation:ot-er-{name}-calm 1.5s both}}{MOVES}{{{}{{animation:ot-er-{name} 1.5s {OUT} both}}}}",
        framed(spot),
        framed(spot)
    )
}

pub fn hop(ids: &[&str], tone: &str, room: f64, below: f64) -> String {
    if ids.is_empty() {
        return String::new();
    }
    margins(ids, room, below) + &ringed("aim", &format!("{}:target", spots(ids)), tone)
}

fn spots(ids: &[&str]) -> String {
    let all: Vec<String> = ids.iter().map(|id| format!("#{}", escaped(id))).collect();
    format!(":is({})", all.join(","))
}

fn busy(ids: &[&str]) -> String {
    let all = spots(ids);
    format!(":root:has({all}:focus,{all} :focus)")
}

pub fn margins(ids: &[&str], room: f64, below: f64) -> String {
    if ids.is_empty() {
        return String::new();
    }
    let all = spots(ids);
    format!("{all},{all} :is(input,button){{scroll-margin-block:{room}rem {below}rem}}")
}

pub fn leap(host: &str, id: &str, tone: &str, beat: u32) -> String {
    let name = if beat % 2 == 0 { "leap" } else { "hop" };
    format!("{}{MOVES}{{:root:has(#{}){{scroll-behavior:smooth}}}}", ringed(name, &format!(":is(#{0},#{0}-0)", escaped(id)), tone), escaped(host))
}

pub fn eyes(host: &str, spots: &[(usize, &str)]) -> String {
    if spots.is_empty() {
        return String::new();
    }
    let host = escaped(host);
    let picks = |end: &str| spots.iter().map(|(at, id)| format!(":root:has(#{0}:focus,#{0} :focus) #{host} [data-er-k=\"{at}\"]{end}", escaped(id))).collect::<Vec<_>>().join(",");
    format!("{}{{animation:ot-er-eye 1ms}}{}{{background:color-mix(in oklab,var(--er-h) 7%,transparent);box-shadow:inset 3px 0 0 var(--er-h)}}", picks(".ot-er-eye"), picks(".ot-er-row"))
}

pub fn hold(host: &str, ids: &[&str]) -> String {
    if ids.is_empty() {
        return String::new();
    }
    let host = format!("{} #{}", busy(ids), escaped(host));
    format!("{host},{host} .ot-er-row{{animation-play-state:paused}}")
}

pub fn duck(id: &str, ids: &[&str], float: bool, inside: bool) -> String {
    if ids.is_empty() {
        return String::new();
    }
    let id = escaped(id);
    let rule = format!("{} #{id}:not([data-er-good]) :is(.ot-er-panel,.ot-er-foot){{height:0;padding-block:0;opacity:0;visibility:hidden;overflow:clip}}", busy(ids));
    let room = if inside { String::new() } else { format!(":root:has(#{id}:not([hidden])){{padding-bottom:7rem}}") };
    if float || inside {
        format!("{rule}@media(max-width:40rem){{{room}}}")
    } else {
        format!("@media(max-width:40rem){{{rule}{room}}}")
    }
}

pub fn native(host: &str, spots: &[(usize, &str)]) -> String {
    if spots.is_empty() {
        return String::new();
    }
    let host = escaped(host);
    let fine = |id: &str| format!(":has(#{0}:user-valid,#{0} :user-valid)", escaped(id));
    let picks = |end: &str| spots.iter().map(|(at, id)| format!(":root{} #{host} [data-er-k=\"{at}\"]{end}", fine(id))).collect::<Vec<_>>().join(",");
    let all: String = spots.iter().map(|(_, id)| fine(id)).collect();
    format!(
        "{}{{counter-increment:ot-er 0}}{}{{background:#059669}}{}{{opacity:0}}{}{{stroke-dashoffset:0}}{}{{text-decoration:line-through;opacity:.6}}{}{{stroke:#059669}}:root{all} #{host}{{--er-h:#059669}}:root{all} #{host} .ot-er-win{{display:block}}:root{all} #{host} .ot-er-pre{{display:none}}",
        picks(".ot-er-row"),
        picks(" .ot-er-mark"),
        picks(" :is(.ot-er-g,.ot-er-arrow)"),
        picks(" .ot-er-v"),
        picks(" :is(.ot-er-name,.ot-er-lone)"),
        picks(".ot-er-arc")
    )
}

pub fn fill(host: &str, seconds: u32) -> String {
    format!("#{} .ot-er-retry[data-er-wait]::before{{animation-duration:{seconds}s}}", escaped(host))
}
