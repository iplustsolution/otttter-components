use std::collections::BTreeSet;

use super::{card_css, Kid, Part};
use crate::kit::fx;
use crate::kit::many_css::{hex, hue};
use crate::Color;

pub const MIXES: &str = "[--qt-m:#1c1917] [--qt-p:#fff] dark:[--qt-m:#fafaf9] dark:[--qt-p:#1c1917]";
pub const DAY: &str = "text-stone-900 [--qt-m:#1c1917] [--qt-p:#fff]";
pub const NIGHT: &str = "text-white [--qt-m:#fafaf9] [--qt-p:#1c1917]";
pub const SAME: &str = "[--qt-m:currentColor] [--qt-p:transparent]";
pub const SEAL: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path fill=\"currentColor\" d=\"M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76z\"/><path fill=\"none\" stroke=\"#fff\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" d=\"M16 9.3l-5.4 5.4L8 12.2\"/></svg>";
pub const PEN: &str = "<svg viewBox=\"0 0 64 48\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"3.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M25 6C13 10 6 19 6 30c0 7 4 12 10 12s10-4 10-9.500-4-9-9-9c-4 0-7 2-9 5\"/><path d=\"M57 6C45 10 38 19 38 30c0 7 4 12 10 12s10-4 10-9.500-4-9-9-9c-4 0-7 2-9 5\"/></svg>";
pub const GLYPH: &str = "<svg viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M10.500 5C6.400 6.500 4 9.700 4 13.700 4 16.800 5.700 19 8.100 19c2 0 3.500-1.500 3.500-3.500S10.200 12 8.300 12c-.500 0-1 .1-1.300.3.400-2 2-3.900 4.300-5zM19.500 5C15.400 6.500 13 9.700 13 13.700c0 3.100 1.700 5.300 4.100 5.300 2 0 3.500-1.500 3.500-3.500S19.200 12 17.300 12c-.5 0-1 .1-1.300.3.400-2 2-3.900 4.300-5z\"/></svg>";
pub const PLAY: &str = "<svg viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M8 5.600c0-1.100 1.200-1.800 2.200-1.200l9.500 6.400c.8.600.8 1.800 0 2.400l-9.500 6.400c-1 .6-2.200-.1-2.200-1.200z\"/></svg>";
pub const PAUSE: &str = "<svg viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><rect x=\"6\" y=\"4.500\" width=\"4.200\" height=\"15\" rx=\"1.400\"/><rect x=\"13.800\" y=\"4.500\" width=\"4.200\" height=\"15\" rx=\"1.400\"/></svg>";

const SPRING: &str = "linear(0,.24 9%,.68 22%,.93 34%,1.03 44%,1.04 52%,1.01 70%,1)";
const OUT: &str = "cubic-bezier(.2,.8,.2,1)";
const PUSH: &str = "max(0px,(var(--qt-tall) - 100% - .5px)*999)";

const BASE: &str = ".ot-qt,.ot-qt-set{--qt-dim:color-mix(in oklab,var(--qt-m) 68%,transparent);--qt-line:color-mix(in oklab,var(--qt-m) 13%,transparent);--qt-wash:color-mix(in oklab,var(--qt-m) 5%,transparent);--qt-ink:color-mix(in oklab,var(--qt-h) 66%,var(--qt-m))}\
.ot-qt{container:ot-qt/inline-size}.ot-qt figcaption{max-width:100%}.ot-qt[data-cd-skin]{--cd-h:var(--qt-h);--cd-m:var(--qt-m);--cd-p:var(--qt-p);--cd-line:var(--qt-line)}\
@media print{.ot-qt{break-inside:avoid;print-color-adjust:exact}}";

const BLOCKS: &[(&str, &str, &str)] = &[
    (
        "data-qt-see",
        "@keyframes ot-qt-see{from{--qt-seen:0}to{--qt-seen:1}}",
        "@media(prefers-reduced-motion:no-preference){@supports(animation-timeline:view()){[data-qt-see]{animation:ot-qt-see steps(1,jump-end) both;animation-timeline:view();animation-range:entry 30% entry 31%}}}",
    ),
    (
        "ot-qt-mark",
        "",
        ".ot-qt-mark{background:none;color:inherit}.ot-qt-mark[data-qt-mark=marker]{margin:0 -.12em;padding:.04em .16em;border-radius:.3em .5em;background:linear-gradient(101deg,color-mix(in oklab,var(--qt-h) 12%,transparent),color-mix(in oklab,var(--qt-h) 34%,transparent) .5em,color-mix(in oklab,var(--qt-h) 25%,transparent) 82%,color-mix(in oklab,var(--qt-h) 40%,transparent)) 0 70%/calc(var(--qt-seen)*100%) 88% no-repeat}\
.ot-qt-mark[data-qt-mark=underline]{padding-bottom:.08em;background:linear-gradient(90deg,var(--qt-h),color-mix(in oklab,var(--qt-h) 55%,transparent)) 0 100%/calc(var(--qt-seen)*100%) .13em no-repeat}\
.ot-qt-mark[data-qt-mark=wavy]{text-decoration:underline wavy color-mix(in oklab,var(--qt-h) calc(var(--qt-seen)*100%),transparent) .075em;text-underline-offset:.2em}\
.ot-qt-mark[data-qt-mark=gradient]{background:linear-gradient(90deg,var(--qt-ink),color-mix(in oklab,var(--qt-ink) 45%,#d946ef)) 0 0/calc(var(--qt-seen)*100%) 100% no-repeat,linear-gradient(var(--qt-m),var(--qt-m));-webkit-background-clip:text;background-clip:text;color:transparent}\
.ot-qt-mark[data-qt-mark=box]{padding:.02em .24em;border-radius:.35em;box-shadow:inset 0 0 0 .07em color-mix(in oklab,var(--qt-h) calc(var(--qt-seen)*100%),transparent);-webkit-box-decoration-break:clone;box-decoration-break:clone}\
.ot-qt-mark[data-qt-mark=bold]{color:var(--qt-ink);font-weight:700}\
@media(prefers-reduced-motion:no-preference){.ot-qt-mark{transition:background-size .95s cubic-bezier(.55,0,.15,1) .3s,text-decoration-color .7s .3s,box-shadow .7s .3s}.ot-qt-mark~.ot-qt-mark{transition-delay:.85s}\
@starting-style{.ot-qt-mark[data-qt-mark=marker]{background-size:0 88%}.ot-qt-mark[data-qt-mark=underline]{background-size:0 .13em}.ot-qt-mark[data-qt-mark=gradient]{background-size:0 100%,auto}}}\
@media(forced-colors:active){.ot-qt-mark{color:CanvasText!important;text-decoration:underline}}",
    ),
    (
        "ot-qt-word",
        "",
        ".ot-qt-word{opacity:calc(.1 + var(--qt-seen)*.9)}span.ot-qt-word{display:inline-block;translate:0 calc((1 - var(--qt-seen))*.4em);filter:blur(calc((1 - var(--qt-seen))*.2em))}\
@media(prefers-reduced-motion:no-preference){.ot-qt-word{transition:opacity .5s ease-out,translate .6s OUT,filter .5s ease-out,background-size .9s cubic-bezier(.55,0,.15,1);@starting-style{opacity:.1;translate:0 .4em;filter:blur(.2em)}}@supports(order:sibling-index()){.ot-qt-word.ot-qt-word{transition-delay:calc(sibling-index()*38ms)}}}",
    ),
    ("ot-qt-hit", "", ".ot-qt-hit{border-radius:.2em;background:color-mix(in oklab,#facc15 45%,transparent);color:inherit;box-shadow:0 0 0 .1em color-mix(in oklab,#facc15 45%,transparent)}"),
    (
        "ot-qt-stars",
        "",
        ".ot-qt-stars svg svg path{clip-path:inset(0 calc((1 - var(--qt-seen))*100%) 0 0)}@media(prefers-reduced-motion:no-preference){.ot-qt-stars svg svg path{transition:clip-path .9s cubic-bezier(.5,0,.2,1);@starting-style{clip-path:inset(0 100% 0 0)}}}",
    ),
    (
        "ot-qt-num",
        "",
        ".ot-qt-num{display:inline-flex;font-variant-numeric:tabular-nums}.ot-qt-num .ot-sa-n{display:inline-flex;flex-direction:row-reverse;direction:ltr;line-height:1.16}\
.ot-qt-num .ot-sa-d{--sa-i:0;display:block;width:1ch;height:1lh;margin-inline:-.015em;overflow:clip;text-align:center;letter-spacing:0;mask-image:linear-gradient(transparent,#000 9%,#000 91%,transparent)}\
.ot-qt-num .ot-sa-d::before{content:\"0\\a 1\\a 2\\a 3\\a 4\\a 5\\a 6\\a 7\\a 8\\a 9\\a 0\\a 1\\a 2\\a 3\\a 4\\a 5\\a 6\\a 7\\a 8\\a 9\";display:block;white-space:pre;translate:0 calc(var(--sa-i)*var(--qt-seen)*-1lh)}.ot-qt-num :is(.ot-sa-c,.ot-sa-s){white-space:pre}WHEEL\
@media(prefers-reduced-motion:no-preference){.ot-qt-num .ot-sa-d::before{transition:translate 1.3s cubic-bezier(.16,.85,.25,1) .1s;@starting-style{translate:0 0}}.ot-qt-num .ot-sa-d:nth-child(2n)::before{transition-duration:1.6s}.ot-qt-num .ot-sa-d:nth-child(3n)::before{transition-duration:1.1s}}",
    ),
    (
        "ot-qt-nums",
        "",
        ".ot-qt-nums{display:flex;flex-wrap:wrap;gap:1.25rem 2.5rem;margin:0}.ot-qt-nums>div{display:flex;flex-direction:column-reverse;justify-content:flex-end;gap:.25rem;min-width:0}.ot-qt-nums dt{color:var(--qt-dim);font-size:.875rem;line-height:1.35}\
.ot-qt-nums dd{margin:0;color:var(--qt-ink);font-size:clamp(1.75rem,1.1rem + 3cqi,2.5rem);font-weight:650;letter-spacing:-.035em;line-height:1.1}[data-qt=hero] .ot-qt-nums{justify-content:center}",
    ),
    (
        "ot-qt-shift",
        "",
        ".ot-qt-shift{display:flex;flex-wrap:wrap;align-items:center;gap:.1em .3em}.ot-qt-before{color:var(--qt-dim);font-size:.62em;font-weight:500;letter-spacing:-.02em;text-decoration-thickness:.07em;text-decoration-color:color-mix(in oklab,var(--qt-m) 40%,transparent)}.ot-qt-arrow{display:inline-flex;color:var(--qt-dim);font-size:.6em}.ot-qt-arrow svg{width:1em;height:1em}",
    ),
    ("ot-qt-huge", "", ".ot-qt-huge{max-width:46rem;font-size:clamp(1.5rem,.95rem + 3.6cqi,3rem);line-height:1.2;letter-spacing:-.028em}"),
    ("ot-qt-large", "", ".ot-qt-large{font-size:clamp(1.125rem,.95rem + 1.3cqi,1.625rem);line-height:1.45}"),
    (
        "ot-qt-pen",
        "",
        ".ot-qt-pen{position:absolute;top:1.1rem;right:1.25rem;z-index:-1;width:3.25rem;opacity:.42}.ot-qt-pen path{stroke-dasharray:110;stroke-dashoffset:calc((1 - var(--qt-seen))*110)}@media(prefers-reduced-motion:no-preference){.ot-qt-pen path{transition:stroke-dashoffset 1s cubic-bezier(.5,0,.2,1);@starting-style{stroke-dashoffset:110}}.ot-qt-pen path+path{transition-delay:.35s}}",
    ),
    ("ot-qt-corner", "", ".ot-qt-corner{position:absolute;z-index:2;top:-1.125rem;left:1.5rem;display:grid;place-items:center;width:2.25rem;height:2.25rem;border-radius:50%;background:color-mix(in oklab,var(--qt-h) 88%,#000);color:#fff;box-shadow:0 0 0 4px var(--qt-p),0 8px 18px -8px var(--qt-h)}.ot-qt-corner svg{width:1.125rem;height:1.125rem}[data-qt-hue=same] .ot-qt-corner{background:#fff;color:#1c1917;box-shadow:0 8px 18px -8px rgb(0 0 0/.5)}"),
    ("ot-qt-edge", "", ".ot-qt-edge{position:absolute;inset:1.25rem auto 1.25rem 0;width:3px;border-radius:0 9px 9px 0;background:var(--qt-h);transform-origin:50% 0;scale:1 var(--qt-seen)}@media(prefers-reduced-motion:no-preference){.ot-qt-edge{transition:scale .7s OUT}}"),
    ("ot-qt-ribbon", "", ".ot-qt-ribbon{display:inline-flex;align-items:center;padding:.3rem .65rem;border-radius:9rem;background:color-mix(in oklab,var(--qt-h) 13%,transparent);color:var(--qt-ink);font-size:.75rem;font-weight:600;line-height:1}"),
    (
        "ot-qt-fold",
        "@keyframes ot-qt-fits{from,to{visibility:visible}}",
        ".ot-qt-fold{position:relative;overflow-y:clip}.ot-qt-clip{max-height:var(--qt-tall);overflow-y:clip}.ot-qt-more{cursor:pointer;user-select:none}.ot-qt-shutter{display:none}.ot-qt-more>:checked~.ot-qt-shutter{display:inline}.ot-qt-more>:checked~.ot-qt-open{display:none}\
.ot-qt-more{position:absolute;z-index:2}.ot-qt-more.ot-qt-inline{right:0;top:calc(100% - 1lh + min(2lh,PUSH));border-radius:.4em;color:var(--qt-ink);font-weight:600;text-decoration:underline;text-decoration-color:color-mix(in oklab,currentColor 35%,transparent);text-underline-offset:.2em}.ot-qt-more:has(:focus-visible){outline:2px solid var(--qt-h);outline-offset:3px}\
.ot-qt-fold:has(>.ot-qt-inline>input:not(:checked))>.ot-qt-clip{mask:linear-gradient(#000 0 0) 0 0/100% calc(100% - 1lh) no-repeat,linear-gradient(90deg,#000 calc(100% - 10em),transparent calc(100% - 5.7em)) 0 100%/100% 1lh no-repeat,linear-gradient(#000 0 0) 0 0/100% PUSH no-repeat}\
@supports(timeline-scope:--a){.ot-qt-fold:has(>.ot-qt-inline){timeline-scope:--ot-qt-long}.ot-qt-fold:has(>.ot-qt-inline)>.ot-qt-clip{overflow:hidden;scroll-timeline:--ot-qt-long}.ot-qt-inline:not(:has(>:checked)){visibility:hidden;animation:ot-qt-fits linear both;animation-timeline:--ot-qt-long}}\
.ot-qt-fold:has(>.ot-qt-more>:checked)>.ot-qt-clip,.ot-qt-fold[data-qt-wide]:has(>.ot-qt-clip :focus-visible)>.ot-qt-clip{max-height:none;mask:none}.ot-qt-inline:has(>:checked){position:static;display:block;width:max-content;margin-top:.25rem}\
@supports(height:calc-size(auto,size)){.ot-qt-clip{max-height:none;height:calc-size(auto,min(size,var(--qt-tall)))}.ot-qt-fold:has(>.ot-qt-more>:checked)>.ot-qt-clip,.ot-qt-fold[data-qt-wide]:has(>.ot-qt-clip :focus-visible)>.ot-qt-clip{height:calc-size(auto,size)}@media(prefers-reduced-motion:no-preference){.ot-qt-clip{transition:height .55s OUT}[data-qt-wide]>.ot-qt-clip{transition-duration:.9s}}}",
    ),
    (
        "ot-qt-broad",
        "",
        ".ot-qt-fold[data-qt-wide]>.ot-qt-clip{margin-inline:-1.5rem;padding-inline:1.5rem}.ot-qt-fold[data-qt-wide]:has(>.ot-qt-more>input:not(:checked)):not(:has(>.ot-qt-clip :focus-visible))>.ot-qt-clip{mask:linear-gradient(#000 calc(100% - 13rem + PUSH),transparent calc(100% - 1rem + PUSH))}\
.ot-qt-broad{inset-inline:0;top:calc(100% - 3.5rem + min(5rem,PUSH));width:max-content;margin-inline:auto;padding:.7rem 1.35rem;border-radius:9rem;background:var(--qt-m);color:var(--qt-p);font-size:.875rem;font-weight:600;line-height:1.1;box-shadow:0 1px 2px rgb(0 0 0/.2),0 8px 18px -8px rgb(0 0 0/.5)}.ot-qt-broad:has(>:checked){position:sticky;top:auto;bottom:1.25rem;display:block;margin-top:.5rem}\
@media(prefers-reduced-motion:no-preference){.ot-qt-broad{transition:scale .3s SPRING}.ot-qt-broad:hover{scale:1.04}.ot-qt-broad:active{scale:.97}}",
    ),
    (
        "ot-qt-tongue",
        "",
        ".ot-qt-was,.ot-qt-hide{display:none}.ot-qt:has(.ot-qt-tongue>:checked) :is(.ot-qt-now,.ot-qt-show){display:none}.ot-qt:has(.ot-qt-tongue>:checked) .ot-qt-was{display:block}.ot-qt:has(.ot-qt-tongue>:checked) .ot-qt-hide{display:inline}@media(prefers-reduced-motion:no-preference){:is(.ot-qt-now,.ot-qt-was){transition:opacity .35s ease-out,filter .35s ease-out;@starting-style{opacity:0;filter:blur(5px)}}}",
    ),
    (
        "ot-qt-tap",
        "@keyframes ot-qt-pop{from{scale:.5}55%{scale:1.3}}",
        ".ot-qt-tap{z-index:1}.ot-qt-plus{display:none}.ot-qt-tap:has(:checked) .ot-qt-plus{display:inline}.ot-qt-tap:has(:checked) .ot-qt-less{display:none}.ot-qt-tap:hover{background:var(--qt-wash)}.ot-qt-tap:has(:checked){border-color:color-mix(in oklab,var(--qt-h) 45%,transparent);background:color-mix(in oklab,var(--qt-h) 10%,transparent);color:var(--qt-ink)}\
.ot-qt-tap[data-qt-vote=like]:has(:checked){border-color:rgb(244 63 94/.4);background:rgb(244 63 94/.1);color:color-mix(in oklab,#e11d48 75%,var(--qt-m))}.ot-qt-tap[data-qt-vote=like]:has(:checked) svg{fill:currentColor}\
@media(prefers-reduced-motion:no-preference){.ot-qt-tap{transition:background-color .2s,border-color .2s,color .2s}.ot-qt-tap>:checked~span svg{animation:ot-qt-pop .45s SPRING}}",
    ),
    ("ot-qt-go", "", ".ot-qt-go{white-space:nowrap}.ot-qt-go[data-whole]::after{content:\"\";position:absolute;inset:0;border-radius:1.5rem}@media(prefers-reduced-motion:no-preference){.ot-qt-go svg{transition:translate .3s OUT}.ot-qt-go:hover svg{translate:.2rem 0}}"),
    ("ot-qt-thumb", "", ".ot-qt-thumb{position:relative;z-index:1}@media(prefers-reduced-motion:no-preference){.ot-qt-thumb{transition:scale .3s SPRING}.ot-qt-thumb:hover{scale:1.06}}"),
    (
        "ot-qt-sheet",
        "",
        ".ot-qt-sheet{position:fixed;inset:0;width:max-content;max-width:calc(100vw - 2rem);height:max-content;max-height:calc(100dvh - 2rem);margin:auto;padding:0;overflow:hidden;border:0;border-radius:1.25rem;background:#0c0a09;color:#fff;box-shadow:0 40px 100px -20px rgb(0 0 0/.7);opacity:0;scale:.92}.ot-qt-sheet:popover-open{opacity:1;scale:1}\
.ot-qt-sheet::backdrop{background:rgb(12 10 9/0)}.ot-qt-sheet:popover-open::backdrop{background:rgb(12 10 9/.72);backdrop-filter:blur(6px)}.ot-qt-sheet>img{display:block;max-width:min(64rem,calc(100vw - 2rem));max-height:calc(100dvh - 4rem);object-fit:contain}.ot-qt-sheet>video{display:block;width:min(60rem,calc(100vw - 2rem));max-height:calc(100dvh - 4rem);background:#000}\
.ot-qt-shut{position:absolute;top:.75rem;right:.75rem;display:grid;place-items:center;width:2.5rem;height:2.5rem;border-radius:50%;background:rgb(12 10 9/.6);color:#fff;cursor:pointer;backdrop-filter:blur(6px)}.ot-qt-shut:hover{background:rgb(12 10 9/.85)}.ot-qt-shut:focus-visible{outline:2px solid #fff;outline-offset:2px}.ot-qt-shut svg{width:1.1rem;height:1.1rem}\
@media(prefers-reduced-motion:no-preference){.ot-qt-sheet{transition:opacity .22s ease-out,scale .42s SPRING,overlay .3s allow-discrete,display .3s allow-discrete}.ot-qt-sheet::backdrop{transition:background-color .3s,overlay .3s allow-discrete,display .3s allow-discrete}@starting-style{.ot-qt-sheet:popover-open{opacity:0;scale:.86}.ot-qt-sheet:popover-open::backdrop{background:rgb(12 10 9/0)}}}",
    ),
    (
        "ot-qt-watch",
        "",
        ".ot-qt-watch{display:block;overflow:hidden;cursor:pointer}.ot-qt-play{position:absolute;top:50%;left:50%;display:grid;place-items:center;width:4rem;height:4rem;margin:-2rem 0 0 -2rem;border-radius:50%;background:rgb(255 255 255/.94);color:#1c1917;box-shadow:0 0 0 .5rem rgb(255 255 255/.22),0 16px 40px -10px rgb(0 0 0/.6)}.ot-qt-play svg{width:1.6rem;height:1.6rem;translate:.1rem 0}\
.ot-qt-long{position:absolute;right:.75rem;bottom:.75rem;padding:.25rem .55rem;border-radius:.5rem;background:rgb(12 10 9/.75);color:#fff;font-size:.75rem;font-weight:600;font-variant-numeric:tabular-nums}[data-qt=film] .ot-qt-long{top:.9rem;bottom:auto}[data-qt=film] .ot-qt-play{top:38%}\
@media(prefers-reduced-motion:no-preference){.ot-qt-play{transition:scale .35s SPRING,box-shadow .35s ease-out}.ot-qt-watch:hover .ot-qt-play{scale:1.08;box-shadow:0 0 0 .75rem rgb(255 255 255/.26),0 16px 40px -10px rgb(0 0 0/.6)}.ot-qt-watch img{transition:scale .8s OUT}.ot-qt-watch:hover img{scale:1.03}}",
    ),
    (
        "ot-qt-voice",
        "@keyframes ot-qt-beat{50%{opacity:.55}}",
        ".ot-qt-voice{display:flex;align-items:center;gap:.75rem;width:100%;max-width:22rem;padding:.4rem 1rem .4rem .4rem;border-radius:9rem;background:var(--qt-wash);box-shadow:inset 0 0 0 1px var(--qt-line)}.ot-qt-listen{display:grid;flex:none;place-items:center;width:2.5rem;height:2.5rem;border-radius:50%;background:var(--qt-m);color:var(--qt-p);cursor:pointer}.ot-qt-listen svg{width:1.15rem;height:1.15rem}\
.ot-qt-wave{flex:1;min-width:0;color:var(--qt-ink)}.ot-qt-wave>svg{display:block;width:100%;height:auto}.ot-qt-time{min-width:2.4rem;color:var(--qt-dim);font-size:.8125rem;font-weight:500;font-variant-numeric:tabular-nums;text-align:end}\
@media(prefers-reduced-motion:no-preference){.ot-qt-listen{transition:scale .3s SPRING}.ot-qt-listen:hover{scale:1.07}.ot-qt-listen:active{scale:.94}.ot-qt-heard{transition:width .3s linear}[data-on]>.ot-qt-time{animation:ot-qt-beat 1.6s ease-in-out infinite}}",
    ),
    ("ot-qt-points", "", ".ot-qt-points{display:grid;gap:.875rem 1.5rem}@container ot-qt (min-width:24rem){.ot-qt-points:has(>:nth-child(2)){grid-template-columns:1fr 1fr}}"),
    ("ot-qt-scores", "", ".ot-qt-scores{display:grid;gap:.6rem 2rem;width:100%;margin:0}.ot-qt-score{display:grid;grid-template-columns:minmax(4rem,7rem) minmax(2rem,1fr) auto;align-items:center;gap:.75rem}@container ot-qt (min-width:30rem){.ot-qt-scores:has(>:nth-child(2)){grid-template-columns:1fr 1fr}}"),
    ("ot-qt-bar", "", ".ot-qt-bar{display:block;height:.375rem;overflow:hidden;border-radius:9rem;background:var(--qt-line);color:var(--qt-h)}.ot-qt-bar svg{display:block;width:100%;height:100%}.ot-qt-bar rect{transform-origin:0 50%}@media(prefers-reduced-motion:no-preference){.ot-qt-bar rect{transition:width .7s OUT,scale .9s OUT;@starting-style{scale:0 1}}}"),
    ("ot-qt-reply", "", ".ot-qt-reply{display:grid;gap:.5rem;width:100%;padding:.875rem 1rem;border-radius:1rem;background:var(--qt-wash);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--qt-m) 6%,transparent);text-align:start}"),
    ("ot-qt-pads", "", ".ot-qt-pads{padding:clamp(1.25rem,4cqi,3.500rem)}@container ot-qt-set (min-width:0){.ot-qt-pads{padding:clamp(1.25rem,4cqi,3.500rem)}}"),
    ("data-qt-lift", "", "@media(hover:hover) and (prefers-reduced-motion:no-preference){[data-qt-lift]{transition:translate .45s SPRING,box-shadow .35s ease-out}[data-qt-lift]:hover{translate:0 -.375rem;box-shadow:0 2px 4px rgb(0 0 0/.06),0 28px 48px -24px color-mix(in oklab,var(--qt-h) 45%,rgb(0 0 0/.45))}}"),
    ("ot-qt-bone", "@keyframes ot-qt-wait{to{background-position:-150% 0}}", ".ot-qt-bone{border-radius:.4rem;background:linear-gradient(100deg,transparent 35%,color-mix(in oklab,var(--qt-p) 60%,transparent) 50%,transparent 65%) 150% 0/250% 100% no-repeat,var(--qt-line)}@media(prefers-reduced-motion:no-preference){.ot-qt-bone{animation:ot-qt-wait 1.5s ease-in-out infinite}}"),
    ("data-qt-star", "", "[data-qt-star]{background-image:linear-gradient(170deg,color-mix(in oklab,var(--qt-h) 13%,transparent),transparent 62%)}[data-qt-star]::after{content:\"\";position:absolute;inset:-1px;padding:1.5px;border-radius:inherit;background:linear-gradient(140deg,var(--qt-h),color-mix(in oklab,var(--qt-h) 25%,transparent) 45%,color-mix(in oklab,var(--qt-h) 70%,#d946ef));mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);pointer-events:none}"),
    (
        "ot-qt-split",
        "",
        ".ot-qt-split{display:grid;flex:1;border-radius:inherit;overflow:clip}.ot-qt-side{position:relative;min-height:15rem;overflow:clip}.ot-qt-side>span{position:absolute;inset:0}.ot-qt-split>.ot-qt-body{justify-content:center}@container ot-qt (min-width:38rem){.ot-qt-split{grid-template-columns:minmax(0,5fr) minmax(0,7fr)}[data-qt-back] .ot-qt-side{order:2}[data-qt-back] .ot-qt-split{grid-template-columns:minmax(0,7fr) minmax(0,5fr)}.ot-qt-side{min-height:22rem}}",
    ),
    ("ot-qt-body", "", ".ot-qt-body{display:flex;flex-direction:column;gap:1.25rem;min-width:0;padding:clamp(1.25rem,5cqi,3rem)}"),
    ("ot-qt-drawn", "", ".ot-qt-drawn{display:block;width:100%;height:100%}.ot-qt-drawn svg{width:100%!important;height:100%!important}"),
    (
        "ot-qt-behind",
        "",
        "[data-qt=cover]{min-height:min(26rem,130cqi)}[data-qt=film]{aspect-ratio:4/5}.ot-qt-behind{position:absolute;inset:0;z-index:-1;border-radius:inherit;overflow:clip;background:#1c1917}:is([data-qt=cover],[data-qt=film])>.ot-qt-body{margin-top:auto;padding-top:7rem;border-radius:inherit;background:linear-gradient(to top,rgb(12 10 9/.9),rgb(12 10 9/.74) 55%,transparent);text-shadow:0 1px 12px rgb(0 0 0/.35)}\
[data-qt=film]>.ot-qt-body{gap:.875rem;pointer-events:none}[data-qt=film]>.ot-qt-body :is(a,button,label){pointer-events:auto}",
    ),
    (
        "ot-qt-bubble",
        "",
        ".ot-qt-bubble{position:relative;align-self:flex-start;max-width:100%}.ot-qt-bubble[data-plain]{background:color-mix(in oklab,var(--qt-h) 11%,var(--qt-p))}.ot-qt-bubble[data-tail]::after{content:\"\";position:absolute;left:1.35rem;bottom:-.62rem;width:1.25rem;height:.65rem;background:inherit;clip-path:path(\"M0 0h20C13 2 6 6 1 10.400 2 6 1.500 3 0 0z\")}[data-qt-back] .ot-qt-bubble{align-self:flex-end}[data-qt-back] .ot-qt-bubble::after{left:auto;right:1.35rem;scale:-1 1}[data-qt-back][data-qt=bubble]>figcaption{flex-direction:row-reverse;text-align:end}",
    ),
    ("ot-qt-line", "", ".ot-qt-line{display:flex;flex-wrap:wrap;align-items:center;gap:.35rem .875rem}.ot-qt-line>blockquote{flex:1 1 13rem;min-width:0}.ot-qt-who{display:flex;flex-wrap:wrap;gap:0 .45rem;font-size:.8125rem;line-height:1.25rem}@container ot-qt (min-width:40rem){.ot-qt-line{flex-wrap:nowrap}.ot-qt-line>blockquote{flex:1 1 auto}.ot-qt-who{flex:none}}@container ot-qt (max-width:39.99rem){.ot-qt-line>.ot-qt-who{margin-inline-start:2.875rem}}"),
    ("ot-qt-hand", "", ".ot-qt-hand{font-family:\"Iowan Old Style\",Palatino,\"Palatino Linotype\",Georgia,serif;font-size:1.125rem;line-height:1.8}"),
    ("ot-qt-sign", "", ".ot-qt-sign{margin-block:-.5rem -.25rem;color:color-mix(in oklab,var(--qt-h) 45%,#1e293b);font-family:\"Snell Roundhand\",\"Segoe Script\",\"Brush Script MT\",cursive;font-size:2.125rem;line-height:1.1;rotate:-3deg;transform-origin:0 50%}"),
    ("letter", "", "[data-qt=letter]{background:linear-gradient(transparent calc(33.300% - 1px),rgb(120 90 40/.1) 33.300%,rgb(255 255 255/.55) calc(33.300% + 1px),transparent calc(33.300% + 12px)),linear-gradient(transparent calc(66.600% - 1px),rgb(120 90 40/.1) 66.600%,rgb(255 255 255/.55) calc(66.600% + 1px),transparent calc(66.600% + 12px)),linear-gradient(135deg,#fffdf8,#f8f1e2);box-shadow:0 0 0 1px rgb(120 90 40/.14),0 1px 2px rgb(68 48 20/.12),0 24px 44px -26px rgb(68 48 20/.55)}"),
    ("note", "", "[data-qt=note]{rotate:-1.200deg;border-radius:2px 2px 2px 1.6rem/2px 2px 2px .9rem;background:linear-gradient(165deg,color-mix(in oklab,var(--qt-h) 26%,#fffbeb),color-mix(in oklab,var(--qt-h) 42%,#fef3c7));box-shadow:0 1px 1px rgb(0 0 0/.08),0 18px 28px -18px rgb(0 0 0/.5)}[data-qt=note]::before{content:\"\";position:absolute;top:-.7rem;left:50%;width:5.5rem;height:1.45rem;margin-left:-2.75rem;rotate:1.5deg;background:rgb(255 255 255/.55);box-shadow:0 1px 3px rgb(0 0 0/.14);clip-path:polygon(0 0,2% 12%,0 25%,2% 37%,0 50%,2% 62%,0 75%,2% 88%,0 100%,100% 100%,98% 88%,100% 75%,98% 62%,100% 50%,98% 37%,100% 25%,98% 12%,100% 0)}[data-qt=note] blockquote{font-family:\"Bradley Hand\",\"Segoe Print\",\"Comic Sans MS\",cursive;letter-spacing:0}@media(prefers-reduced-motion:no-preference){[data-qt=note]{transition:rotate .5s SPRING}[data-qt=note]:hover{rotate:0deg}}"),
    ("stamp", "", "[data-qt=stamp]{padding:2.500rem 2rem;filter:drop-shadow(0 1px 1px rgb(0 0 0/.18)) drop-shadow(0 14px 16px rgb(0 0 0/.16))}[data-qt=stamp]::before{content:\"\";position:absolute;inset:0;z-index:-2;background:linear-gradient(150deg,#fffdf8,#f7f0e3);mask:linear-gradient(#000 0 0) 50%/calc(100% - 1rem) calc(100% - 1rem) no-repeat,radial-gradient(circle at 50% 50%,#0000 .3rem,#000 .33rem) -.5rem -.5rem/1rem 1rem round}[data-qt=stamp]::after{content:\"\";position:absolute;inset:1rem;z-index:-1;border:1.5px solid color-mix(in oklab,var(--qt-h) 55%,transparent);background:color-mix(in oklab,var(--qt-h) 8%,transparent);pointer-events:none}"),
    (
        "ot-qt-case",
        "",
        ".ot-qt-case{display:grid;gap:2rem}.ot-qt-tale{display:flex;flex-direction:column;gap:1.5rem;min-width:0}.ot-qt-case>.ot-qt-nums{align-content:start;padding-top:1.75rem;border-top:1px solid var(--qt-line)}.ot-qt-case>.ot-qt-nums dd{font-size:clamp(2rem,1.2rem + 3cqi,3.125rem)}\
@container ot-qt (min-width:42rem){.ot-qt-case{grid-template-columns:minmax(0,1fr) minmax(11rem,15rem);gap:3.5rem}.ot-qt-case>.ot-qt-nums{flex-direction:column;flex-wrap:nowrap;justify-content:center;gap:1.75rem;padding:0 0 0 3rem;border-top:0;border-inline-start:1px solid var(--qt-line)}}",
    ),
    (
        "ot-qt-list",
        "",
        ".ot-qt-list{margin:0;padding:0;list-style:none}.ot-qt-list>li{min-width:0}.ot-qt-list:is([data-qt-set=grid],[data-qt-set=bento],[data-qt-set=list]){display:grid;gap:var(--qt-gap)}.ot-qt-list[data-qt-set=grid]{grid-template-columns:repeat(auto-fill,minmax(min(100%,max(var(--qt-min),(100% - (var(--qt-cols,9) - 1)*var(--qt-gap))/var(--qt-cols,9))),1fr))}\
.ot-qt-list[data-qt-set=wall]{columns:var(--qt-cols,9) var(--qt-min);column-gap:var(--qt-gap);margin-bottom:calc(var(--qt-gap)*-1)}.ot-qt-list[data-qt-set=wall]>li{break-inside:avoid;padding-bottom:var(--qt-gap)}.ot-qt-list[data-qt-set=wall]>li>*{height:auto}\
.ot-qt-list[data-qt-set=list]{gap:0}.ot-qt-list[data-qt-set=list]>li{padding-block:1.75rem;border-top:1px solid var(--qt-line)}.ot-qt-list[data-qt-set=list]>li:first-child{padding-top:0;border-top:0}\
@media(prefers-reduced-motion:no-preference){.ot-qt-list[data-live]>li{transition:opacity .4s ease-out,scale .45s OUT;@starting-style{opacity:0;scale:.95}}}",
    ),
    ("bento", "", "@container ot-qt-set (min-width:36rem){.ot-qt-list[data-qt-set=bento]{grid-auto-flow:dense;grid-template-columns:repeat(2,minmax(0,1fr))}.ot-qt-list>[data-qt-span]{grid-column:span 2}.ot-qt-list>[data-qt-rows]{grid-row:span 2}}@container ot-qt-set (min-width:54rem){.ot-qt-list[data-qt-set=bento]{grid-template-columns:repeat(var(--qt-cols,3),minmax(0,1fr))}}"),
    ("data-qt-dim", "", "@media(hover:hover){[data-qt-dim]>li{transition:opacity .3s ease-out,filter .3s ease-out}[data-qt-dim]:has(>li:is(:hover,:focus-within))>li:not(:hover,:focus-within){opacity:.45;filter:saturate(.4)}}"),
    ("data-qt-wave", "@keyframes ot-qt-rise{from{opacity:0;translate:0 2.500rem;scale:.96}}", "@media(prefers-reduced-motion:no-preference){@supports(animation-timeline:view()){[data-qt-wave]>li{animation:ot-qt-rise ease-out backwards;animation-timeline:view();animation-range:entry 0% entry min(100%,16rem)}}}"),
    (
        "ot-qt-belts",
        "@keyframes ot-qt-run{to{translate:calc(-100% - var(--qt-gap)) 0}}@keyframes ot-qt-fall{to{translate:0 calc(-100% - var(--qt-gap))}}",
        ".ot-qt-belts [data-qt-see]{animation:none}.ot-qt-belts{display:grid;gap:var(--qt-gap);padding-block:.75rem 1.75rem;overflow:hidden;border-radius:1rem;mask:linear-gradient(90deg,transparent,#000 min(9%,6rem),#000 calc(100% - min(9%,6rem)),transparent)}.ot-qt-belts:focus-visible{outline:2px solid var(--qt-h);outline-offset:4px}.ot-qt-belt{display:flex;gap:var(--qt-gap);width:max-content}.ot-qt-belt>ul{display:flex;flex:none;gap:var(--qt-gap);margin:0;padding:0;list-style:none}.ot-qt-belt>ul>li{flex:none;width:min(80cqi,var(--qt-min))}\
@media(prefers-reduced-motion:no-preference){.ot-qt-belt>ul{animation:ot-qt-run var(--qt-pace) linear infinite}.ot-qt-belt[data-qt-turn]>ul{animation-direction:reverse}.ot-qt-belts:is(:hover,:focus-within)>.ot-qt-belt>ul{animation-play-state:paused}}\
@media(prefers-reduced-motion:reduce){.ot-qt-belts{overflow:auto}.ot-qt-belt>[inert]{display:none}}",
    ),
    (
        "data-qt-down",
        "",
        "@container ot-qt-set (min-width:38rem){.ot-qt-belts[data-qt-down]{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);height:var(--qt-tall);padding-block:0;padding-inline:1rem;margin-inline:-1rem;align-items:start;mask:linear-gradient(transparent,#000 min(16%,7rem),#000 calc(100% - min(16%,7rem)),transparent)}[data-qt-down]>.ot-qt-belt{flex-direction:column;width:auto}[data-qt-down]>.ot-qt-belt>ul{flex-direction:column}[data-qt-down]>.ot-qt-belt>ul>li{width:auto}[data-qt-down]>.ot-qt-belt>ul>li>*{height:auto}\
@media(prefers-reduced-motion:no-preference){[data-qt-down]>.ot-qt-belt>ul{animation-name:ot-qt-fall}}}",
    ),
    (
        "ot-qt-rail",
        "@property --qt-l{syntax:\"<length>\";inherits:false;initial-value:0px}@property --qt-e{syntax:\"<length>\";inherits:false;initial-value:0px}@keyframes ot-qt-shade{from{--qt-l:0px;--qt-e:3rem}8%,92%{--qt-l:3rem;--qt-e:3rem}to{--qt-l:3rem;--qt-e:0px}}",
        ".ot-qt-rail{display:flex;gap:var(--qt-gap);margin:-1.25rem;padding:1.25rem 1.25rem 2.75rem;overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:x mandatory;scroll-padding-inline:1.25rem;scrollbar-width:none;scroll-marker-group:after}.ot-qt-rail>li{flex:none;width:min(88%,var(--qt-min));scroll-snap-align:start}.ot-qt-rail:focus-visible{outline:2px solid var(--qt-h);outline-offset:-6px;border-radius:1.5rem}\
.ot-qt-rail::scroll-button(*){position:absolute;top:calc(50% - 2.250rem);z-index:5;width:2.75rem;height:2.75rem;padding:0 0 .25rem;border:1px solid var(--qt-line);border-radius:50%;background:var(--qt-p);color:var(--qt-m);font:500 1.7rem/1 ui-sans-serif,system-ui,sans-serif;box-shadow:0 8px 24px -8px rgb(0 0 0/.45);cursor:pointer}.ot-qt-rail::scroll-button(left){content:\"\\2039\" / \"Earlier quotes\";left:-.5rem}.ot-qt-rail::scroll-button(right){content:\"\\203A\" / \"More quotes\";right:-.5rem}.ot-qt-rail::scroll-button(*):hover{scale:1.07}.ot-qt-rail::scroll-button(*):focus-visible{outline:2px solid var(--qt-h);outline-offset:2px}.ot-qt-rail::scroll-button(*):disabled{opacity:0;pointer-events:none}\
.ot-qt-rail::scroll-marker-group{display:flex;justify-content:center;gap:.5rem;height:.5rem;margin-top:.25rem}.ot-qt-rail>li::scroll-marker{content:\"\";width:.5rem;height:.5rem;border-radius:9rem;background:color-mix(in oklab,var(--qt-m) 28%,transparent)}.ot-qt-rail>li::scroll-marker:target-current{width:1.5rem;background:var(--qt-m)}\
@media(prefers-reduced-motion:no-preference){.ot-qt-rail{scroll-behavior:smooth}.ot-qt-rail::scroll-button(*){transition:opacity .2s,scale .3s SPRING}.ot-qt-rail>li::scroll-marker{transition:width .35s OUT,background-color .3s}}\
@supports(animation-timeline:scroll()){.ot-qt-rail[data-qt-set=carousel]{mask:linear-gradient(90deg,transparent,#000 var(--qt-l),#000 calc(100% - var(--qt-e)),transparent);animation:ot-qt-shade linear both;animation-timeline:scroll(self x)}}",
    ),
    (
        "coverflow",
        "@keyframes ot-qt-flow{from{transform:perspective(1000px) rotateY(44deg) scale(.8);opacity:.35}50%{transform:perspective(1000px) rotateY(0) scale(1.02);opacity:1}to{transform:perspective(1000px) rotateY(-44deg) scale(.8);opacity:.35}}",
        ".ot-qt-rail[data-qt-set=coverflow]{gap:0;padding-inline:calc(50% - min(39%,var(--qt-min)/2));scroll-padding-inline:0}.ot-qt-rail[data-qt-set=coverflow]>li{width:min(78%,var(--qt-min));padding-inline:.5rem;scroll-snap-align:center}@supports(animation-timeline:view(inline)){@media(prefers-reduced-motion:no-preference){.ot-qt-rail[data-qt-set=coverflow]>li>*{animation:ot-qt-flow linear both;animation-timeline:view(x)}}}",
    ),
];

const SETS: [(&str, &str, &str); 6] = [
    (
        "ot-qt-sum",
        "",
        ".ot-qt-sum{display:grid;gap:1.5rem 3.5rem;align-items:center}.ot-qt-average{font-size:3.75rem;font-weight:650;letter-spacing:-.05em;line-height:1}.ot-qt-shares{display:grid;gap:.125rem;margin:0;padding:0;list-style:none}.ot-qt-share{display:grid;grid-template-columns:auto minmax(0,1fr) auto;align-items:center;gap:.75rem;width:100%;padding:.3rem .6rem;border-radius:.6rem;color:inherit;font-size:.875rem;font-variant-numeric:tabular-nums;text-align:start}.ot-qt-share>:first-child{display:inline-flex;align-items:center;gap:.25rem;min-width:1.9rem;font-weight:600}.ot-qt-share>:last-child{min-width:2.5rem;color:var(--qt-dim);text-align:end}.ot-qt-share .ot-qt-bar{height:.5rem;color:#f59e0b}\
button.ot-qt-share{cursor:pointer}button.ot-qt-share:hover{background:var(--qt-wash)}button.ot-qt-share:focus-visible{outline:2px solid var(--qt-h);outline-offset:1px}button.ot-qt-share[aria-pressed=true]{background:color-mix(in oklab,var(--qt-m) 9%,transparent);box-shadow:inset 0 0 0 1.5px var(--qt-m)}button.ot-qt-share[aria-disabled=true]{cursor:default;opacity:.5}.ot-qt-shares:has([aria-pressed=true]) .ot-qt-share:not([aria-pressed=true]) .ot-qt-bar{opacity:.4}\
@container ot-qt-set (min-width:36rem){.ot-qt-sum{grid-template-columns:max-content minmax(0,1fr)}}@media(prefers-reduced-motion:no-preference){.ot-qt-share{transition:background-color .2s,box-shadow .2s}.ot-qt-share .ot-qt-bar{transition:opacity .25s}}\
@container ot-qt-set (min-width:56rem){.ot-qt-room[data-qt-aside]{display:grid;grid-template-columns:17rem minmax(0,1fr);gap:3.5rem;align-items:start}.ot-qt-room[data-qt-aside]>.ot-qt-sum{position:sticky;top:6rem;grid-template-columns:minmax(0,1fr)}}",
    ),
    (
        "ot-qt-tools",
        "",
        ".ot-qt-tools{display:flex;flex-wrap:wrap;align-items:center;gap:.75rem}.ot-qt-chips{display:flex;flex-wrap:wrap;gap:.375rem}.ot-qt-chip{display:inline-flex;align-items:center;gap:.4rem;min-height:2.25rem;padding:.4rem .875rem;border-radius:9rem;box-shadow:inset 0 0 0 1px var(--qt-line);color:var(--qt-m);font-size:.8125rem;font-weight:500;line-height:1.1;cursor:pointer}.ot-qt-chip small{color:var(--qt-dim);font-size:.75rem;font-variant-numeric:tabular-nums}.ot-qt-chip:hover{background:var(--qt-wash)}.ot-qt-chip[aria-pressed=true]{background:var(--qt-m);color:var(--qt-p)}.ot-qt-chip[aria-pressed=true] small{color:inherit;opacity:.75}.ot-qt-chip:focus-visible,.ot-qt-sort>button:focus-visible{outline:2px solid var(--qt-h);outline-offset:2px}.ot-qt-chip svg{width:.95rem;height:.95rem}\
.ot-qt-seek{display:flex;flex:1 1 13rem;align-items:center;gap:.5rem;max-width:22rem;height:2.5rem;padding-inline:.875rem .5rem;border-radius:9rem;box-shadow:inset 0 0 0 1px var(--qt-line);color:var(--qt-dim)}.ot-qt-seek:focus-within{box-shadow:inset 0 0 0 2px var(--qt-h)}.ot-qt-seek svg{flex:none;width:1.05rem;height:1.05rem}.ot-qt-seek input{flex:1;min-width:0;height:100%;background:none;color:var(--qt-m);font-size:.875rem;outline:none}.ot-qt-seek input::placeholder{color:var(--qt-dim)}.ot-qt-seek button{display:grid;place-items:center;width:1.625rem;height:1.625rem;border-radius:50%;cursor:pointer}.ot-qt-seek button:hover{background:var(--qt-wash);color:var(--qt-m)}.ot-qt-seek button:focus-visible{outline:2px solid var(--qt-h)}\
.ot-qt-sort{position:relative;display:flex;isolation:isolate;max-width:100%;overflow-x:auto;scrollbar-width:none;padding:.2rem;border-radius:9rem;background:color-mix(in oklab,var(--qt-m) 7%,transparent);anchor-scope:--ot-qt-by}.ot-qt-sort>button{flex:none;min-height:2.1rem;padding:.35rem .8rem;border-radius:9rem;color:var(--qt-dim);font-size:.8125rem;font-weight:500;cursor:pointer}.ot-qt-sort>button:hover{color:var(--qt-m)}.ot-qt-sort>button[aria-pressed=true]{color:var(--qt-m);anchor-name:--ot-qt-by}\
.ot-qt-sort>i{position:absolute;z-index:-1;border-radius:9rem;background:color-mix(in oklab,var(--qt-p) 82%,#fff);box-shadow:0 1px 3px rgb(0 0 0/.2);position-anchor:--ot-qt-by;top:anchor(top);right:anchor(right);bottom:anchor(bottom);left:anchor(left)}@supports not (anchor-name:--a){.ot-qt-sort>i{display:none}.ot-qt-sort>button[aria-pressed=true]{background:var(--qt-p)}}\
.ot-qt-none{display:grid;justify-items:center;gap:1rem;padding:3.5rem 1.5rem;border:1.5px dashed var(--qt-line);border-radius:1.5rem;color:var(--qt-dim);text-align:center}\
@media(prefers-reduced-motion:no-preference){.ot-qt-chip{transition:background-color .2s,color .2s,box-shadow .2s}.ot-qt-sort>button{transition:color .2s}.ot-qt-sort>i{transition:left .4s SPRING,right .4s SPRING}}",
    ),
    (
        "ot-qt-stage",
        "@keyframes ot-qt-fill{from{stroke-dashoffset:305}to{stroke-dashoffset:0}}@keyframes ot-qt-grow{from{scale:0 1}to{scale:1 1}}",
        ".ot-qt-stage{display:grid;min-width:0}.ot-qt-stage>*{grid-area:1/1;display:grid;align-items:center;min-width:0;opacity:0;visibility:hidden;translate:2.250rem 0;filter:blur(8px)}.ot-qt-stage>[data-past]{translate:-2.250rem 0}.ot-qt-stage>[data-on]{opacity:1;visibility:visible;translate:0 0;filter:blur(0)}\
.ot-qt-picks{position:relative;display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:1rem;isolation:isolate;anchor-scope:--ot-qt-on}.ot-qt-pick{position:relative;flex:none;color:var(--qt-m);cursor:pointer}.ot-qt-pick[aria-selected=true]{anchor-name:--ot-qt-on}.ot-qt-pick:focus-visible{outline:2px solid var(--qt-m);outline-offset:7px}\
.ot-qt-pick[data-face]{display:inline-flex;border-radius:50%}.ot-qt-pick[data-face]>span:first-child{opacity:.5;filter:grayscale(.75);scale:.88}.ot-qt-pick[data-face]:hover>span:first-child{opacity:.9;filter:none;scale:.96}.ot-qt-pick[data-face][aria-selected=true]>span:first-child{opacity:1;filter:none;scale:1}\
.ot-qt-ring{position:absolute;z-index:-1;pointer-events:none;color:var(--qt-h);position-anchor:--ot-qt-on;top:calc(anchor(top) - 6px);right:calc(anchor(right) - 6px);bottom:calc(anchor(bottom) - 6px);left:calc(anchor(left) - 6px)}.ot-qt-ring[data-in]{inset:-6px}.ot-qt-ring span{display:block;width:100%;height:100%}.ot-qt-ring svg{display:block;width:100%;height:100%;overflow:visible;rotate:-90deg}\
.ot-qt-pick[data-brand]{display:inline-flex;align-items:center;padding:.75rem 1rem;border-radius:.75rem;opacity:.5}.ot-qt-pick[data-brand]:hover{opacity:.85}.ot-qt-pick[data-brand][aria-selected=true]{opacity:1}.ot-qt-ring[data-line]{top:calc(anchor(bottom) - 1px);right:calc(anchor(right) + 1rem);bottom:auto;left:calc(anchor(left) + 1rem);height:2px;border-radius:9px;overflow:hidden;background:var(--qt-line)}.ot-qt-ring[data-line] i{display:block;height:100%;background:currentColor;transform-origin:0 50%}\
.ot-qt-pause{display:grid;place-items:center;width:2.25rem;height:2.25rem;border-radius:50%;color:var(--qt-dim);cursor:pointer}.ot-qt-pause:hover{background:var(--qt-wash);color:var(--qt-m)}.ot-qt-pause:focus-visible{outline:2px solid var(--qt-h);outline-offset:2px}.ot-qt-pause svg{width:1rem;height:1rem}\
@supports not (anchor-scope:--a){.ot-qt-ring:not([data-in]){display:none}.ot-qt-pick[aria-selected=true]{box-shadow:0 0 0 2px var(--qt-h)}}\
@media(prefers-reduced-motion:no-preference){.ot-qt-stage>*{transition:opacity .4s ease-out,translate .6s OUT,filter .4s ease-out,visibility 0s .4s}.ot-qt-stage>[data-on]{transition:opacity .5s .08s ease-out,translate .7s .08s OUT,filter .5s .08s ease-out,visibility 0s}\
.ot-qt-pick[data-face]>span:first-child{transition:opacity .3s,filter .3s,scale .45s SPRING}.ot-qt-pick[data-brand]{transition:opacity .3s}.ot-qt-ring:not([data-in]){transition:top .5s SPRING,right .5s SPRING,bottom .5s SPRING,left .5s SPRING}\
[data-qt-auto] .ot-qt-run{stroke-dasharray:305;animation:ot-qt-fill var(--qt-pace) linear both}[data-qt-auto] i.ot-qt-run{animation-name:ot-qt-grow}[data-qt-auto]:is(:hover,:has(:focus-visible),[data-halt]) .ot-qt-run{animation-play-state:paused}}",
    ),
    (
        "ot-qt-orbit",
        "@property --qt-turn{syntax:\"<percentage>\";inherits:true;initial-value:0%}@keyframes ot-qt-turn{to{--qt-turn:100%}}",
        "@container ot-qt-set (min-width:40rem){.ot-qt-orbit{position:relative;display:grid;place-items:center;min-height:36rem}.ot-qt-orbit>.ot-qt-stage{width:min(27rem,54cqi)}.ot-qt-orbit>.ot-qt-picks{position:absolute;inset:0;display:block;pointer-events:none}.ot-qt-orbit>.ot-qt-picks::before,.ot-qt-orbit>.ot-qt-picks::after{content:\"\";position:absolute;inset:7% 6%;z-index:-1;border:1px dashed var(--qt-line);border-radius:50%}.ot-qt-orbit>.ot-qt-picks::after{inset:0 -3%;border-style:solid;opacity:.5}\
.ot-qt-orbit>.ot-qt-picks>.ot-qt-pick{position:absolute;top:0;left:0;pointer-events:auto;offset-path:ellipse(44% 43% at 50% 50%);offset-rotate:0deg;offset-distance:calc(var(--qt-k)/var(--qt-n)*100% + var(--qt-turn))}KIDS}\
@media(prefers-reduced-motion:no-preference){.ot-qt-orbit>.ot-qt-picks{animation:ot-qt-turn 110s linear infinite}.ot-qt-orbit:is(:hover,:has(:focus-visible),[data-halt])>.ot-qt-picks{animation-play-state:paused}}",
    ),
    (
        "ot-qt-deck",
        "@keyframes ot-qt-off-0{0%{translate:var(--qt-from) 0;rotate:calc(var(--qt-side)*3deg);scale:1;z-index:9;opacity:1;visibility:visible}42%{translate:calc(var(--qt-side)*112%) .5rem;rotate:calc(var(--qt-side)*11deg);scale:.98;z-index:9;opacity:1;visibility:visible}43%{z-index:1}100%{z-index:1;visibility:visible}}@keyframes ot-qt-off-1{0%{translate:var(--qt-from) 0;rotate:calc(var(--qt-side)*3deg);scale:1;z-index:9;opacity:1;visibility:visible}42%{translate:calc(var(--qt-side)*112%) .5rem;rotate:calc(var(--qt-side)*11deg);scale:.98;z-index:9;opacity:1;visibility:visible}43%{z-index:1}100%{z-index:1;visibility:visible}}",
        "@media(max-width:90rem){.ot-qt-deck{margin-inline:-1rem;padding-inline:1rem;overflow-x:clip}}.ot-qt-deck{display:grid;justify-items:center;gap:1.5rem}.ot-qt-pile{position:relative;z-index:0;display:grid;width:min(100%,var(--qt-min));margin-block:.5rem 1.75rem;border-radius:1.75rem;cursor:grab;touch-action:pan-y;user-select:none;-webkit-user-select:none;outline:none}.ot-qt-pile:focus-visible{outline:2px solid var(--qt-h);outline-offset:10px}.ot-qt-pile:active{z-index:40;cursor:grabbing}.ot-qt-pile:active::before{content:\"\";position:fixed;inset:0;z-index:-1}.ot-qt-pile[data-hold]::after{content:\"\";position:fixed;inset:0;z-index:40;cursor:grabbing}.ot-qt-pile :is(a,img){-webkit-user-drag:none}\
.ot-qt-leaf{--qt-d:4;--qt-lean:0;grid-area:1/1;display:grid;min-width:0;opacity:0;visibility:hidden;z-index:0;transform-origin:50% 100%;translate:0 calc(var(--qt-d)*.85rem);scale:calc(1 - var(--qt-d)*.05);rotate:calc(var(--qt-lean)*1deg)}.ot-qt-leaf[data-d]{opacity:1;visibility:visible}.ot-qt-leaf[data-d=\"0\"]{--qt-d:0;z-index:5}.ot-qt-leaf[data-d=\"1\"]{--qt-d:1;--qt-lean:1.6;z-index:4}.ot-qt-leaf[data-d=\"2\"]{--qt-d:2;--qt-lean:-1.4;z-index:3}.ot-qt-leaf[data-d=\"3\"]{--qt-d:3;opacity:0;z-index:2}.ot-qt-leaf[data-qt-side]{--qt-from:0px;--qt-side:-1}.ot-qt-leaf[data-qt-side=right]{--qt-side:1}\
.ot-qt-keys{display:flex;align-items:center;gap:.75rem}.ot-qt-key{display:grid;place-items:center;width:2.75rem;height:2.75rem;border-radius:50%;background:var(--qt-p);box-shadow:0 0 0 1px var(--qt-line),0 8px 20px -10px rgb(0 0 0/.4);color:var(--qt-m);cursor:pointer}.ot-qt-key:focus-visible{outline:2px solid var(--qt-h);outline-offset:3px}.ot-qt-key svg{width:1.2rem;height:1.2rem}.ot-qt-tell{min-width:3.75rem;color:var(--qt-dim);font-size:.875rem;font-weight:500;font-variant-numeric:tabular-nums;text-align:center}.ot-qt-pace{width:4.5rem;height:3px;border-radius:9px;overflow:hidden;background:var(--qt-line);color:var(--qt-m)}.ot-qt-pace i{display:block;height:100%;background:currentColor;transform-origin:0 50%}\
@media(prefers-reduced-motion:no-preference){.ot-qt-leaf{transition:translate .5s SPRING,scale .5s OUT,rotate .5s OUT,opacity .3s ease-out,visibility 0s .3s}.ot-qt-leaf[data-d]{transition-delay:0s}.ot-qt-leaf[data-qt-fly=\"0\"]{animation:ot-qt-off-0 .62s cubic-bezier(.3,.6,.3,1)}.ot-qt-leaf[data-qt-fly=\"1\"]{animation:ot-qt-off-1 .62s cubic-bezier(.3,.6,.3,1)}.ot-qt-key{transition:scale .3s SPRING}.ot-qt-key:hover{scale:1.08}.ot-qt-key:active{scale:.92}\
[data-qt-auto] .ot-qt-pace .ot-qt-run{animation:ot-qt-grow var(--qt-pace) linear both}[data-qt-auto]:is(:hover,:has(:focus-visible),[data-halt]) .ot-qt-run{animation-play-state:paused}}",
    ),
    ("ot-qt-set", "", ".ot-qt-set{position:relative;container:ot-qt-set/inline-size}"),
];

const VARS: [(&str, &str, &str); 7] = [
    ("data-qt-lines", "--qt-tall", "calc(N*1lh + 1px)"),
    ("data-qt-tall", "--qt-tall", "Nrem"),
    ("data-qt-pace", "--qt-pace", "Ns"),
    ("data-qt-min", "--qt-min", "Nrem"),
    ("data-qt-gap", "--qt-gap", "Nrem"),
    ("data-qt-cols", "--qt-cols", "N"),
    ("data-qt-n", "--qt-n", "N"),
];

pub fn uses<N>(part: &Part<N>) -> bool {
    part.attrs.iter().any(|(name, value)| *name == "class" && value.split(' ').any(|class| class.starts_with("ot-qt-"))) || part.kids.iter().any(|kid| matches!(kid, Kid::Part(inner) if uses(inner)))
}

fn gather<N>(part: &Part<N>, names: &mut BTreeSet<String>, vars: &mut BTreeSet<(usize, String)>, hues: &mut BTreeSet<String>, skins: &mut BTreeSet<String>) {
    for (name, value) in &part.attrs {
        match *name {
            "class" => names.extend(value.split(' ').filter(|class| class.starts_with("ot-qt")).map(Into::into)),
            "data-qt" | "data-qt-set" => {
                names.insert(value.clone());
            }
            "data-qt-hue" => {
                hues.insert(value.clone());
            }
            "data-cd-skin" => {
                skins.insert(value.clone());
            }
            _ if name.starts_with("data-qt") => {
                names.insert((*name).into());
                if let Some(at) = VARS.iter().position(|(known, ..)| known == name) {
                    vars.insert((at, value.clone()));
                }
            }
            _ => {}
        }
    }
    for kid in &part.kids {
        if let Kid::Part(inner) = kid {
            gather(inner, names, vars, hues, skins);
        }
    }
}

pub fn sheet<N>(root: &Part<N>, colors: &[Color], borrowed: &[&'static str]) -> String {
    let (mut names, mut vars, mut hues, mut skins) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    gather(root, &mut names, &mut vars, &mut hues, &mut skins);
    hues.extend(colors.iter().map(|color| hue(*color).to_string()));
    let mut outside = String::from("@property --qt-seen{syntax:\"<number>\";inherits:true;initial-value:1}");
    let mut inside = String::from(BASE);
    for name in &hues {
        let code = if name == "same" { "currentColor" } else { hex(name) };
        inside.push_str(&format!("[data-qt-hue={name}]{{--qt-h:{code}}}"));
    }
    for (at, value) in &vars {
        let (name, var, text) = VARS[*at];
        inside.push_str(&format!("[{name}=\"{value}\"]{{{var}:{}}}", text.replace('N', value)));
    }
    for (_, keys, css) in BLOCKS.iter().chain(&SETS).filter(|(name, ..)| names.contains(*name)) {
        outside.push_str(keys);
        inside.push_str(css);
    }
    let wheel = || (0..20).map(|at| format!(".ot-qt-num .ot-sa-d[data-n=\"{at}\"]{{--sa-i:{at}}}")).collect::<String>();
    let kids = || (1..=24).map(|at| format!(".ot-qt-orbit .ot-qt-pick:nth-child({at}){{--qt-k:{}}}", at - 1)).collect::<String>();
    let inside = inside.replace("PUSH", PUSH).replace(" SPRING", &format!(" {SPRING}")).replace(" OUT", &format!(" {OUT}"));
    let inside = if inside.contains("WHEEL") { inside.replace("WHEEL", &wheel()) } else { inside };
    let inside = if inside.contains("KIDS") { inside.replace("KIDS", &kids()) } else { inside };
    let skins: Vec<&str> = skins.iter().map(String::as_str).collect();
    let more = if skins.is_empty() { String::new() } else { card_css::sheet(&skins) };
    format!("{outside}@layer components{{{inside}}}{more}{}", fx::css(borrowed).unwrap_or_default())
}
