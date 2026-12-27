use std::collections::BTreeSet;

use super::rule::art::{color, whole, Shape, Tile};
use super::{quote_css, Part};
use crate::kit::many_css::hex;

pub const MIXES: &str = "[--dv-m:#1c1917] [--dv-p:#fff] [--dv-q:74%] [--dv-n:0%] dark:[--dv-m:#fafaf9] dark:[--dv-p:#0c0a09] dark:[--dv-q:56%] dark:[--dv-n:100%]";

const CALM: &str = "@media screen and (prefers-reduced-motion:no-preference)";
const OUT: &str = "cubic-bezier(.2,.8,.2,1)";
const SPRING: &str = "linear(0,.24 9%,.68 22%,.93 34%,1.03 44%,1.04 52%,1.01 70%,1)";

const BASE: &str = ".ot-dv{--dv-i:var(--dv-m);--dv-c:color-mix(in oklab,var(--dv-i) var(--dv-k,16%),transparent);--dv-t:color-mix(in oklab,var(--dv-m) 68%,transparent);--dv-g:1.5rem;position:relative;display:flex;align-items:center;gap:.875rem;box-sizing:border-box;width:100%;min-width:0;flex-shrink:0;margin:var(--dv-a,var(--dv-g)) 0 var(--dv-b,var(--dv-g));padding:0;border:0;color:var(--dv-t);font-size:.75rem;font-weight:500;line-height:1.4}\
.ot-dv[data-dv-size=xs]{--dv-g:.5rem}.ot-dv[data-dv-size=sm]{--dv-g:1rem}.ot-dv[data-dv-size=lg]{--dv-g:2rem}.ot-dv[data-dv-size=xl]{--dv-g:3rem}\
.ot-dv-line{--dv-k:16%;--dv-c:color-mix(in oklab,var(--dv-i) var(--dv-k),transparent);position:relative;display:block;flex:1 1 0;min-width:1rem;height:var(--dv-w,1px)}.ot-dv-line>b{position:absolute;inset:0;overflow:hidden;border-radius:inherit;background:var(--dv-c)}\
@media print{.ot-dv{print-color-adjust:exact;break-inside:avoid}}@media(forced-colors:active){.ot-dv-line,.ot-dv-line *{forced-color-adjust:none;--dv-c:CanvasText;--dv-i:CanvasText;--dv-h2:CanvasText}}";

const BLOCKS: &[(&str, &str, &str)] = &[
    ("hue", "", ".ot-dv[data-dv-hue]{--dv-t:color-mix(in oklab,var(--dv-i) var(--dv-q),var(--dv-m));--dv-h2:var(--dv-i)}.ot-dv[data-dv-hue] .ot-dv-line{--dv-k:55%}@supports(color:oklch(from red l c h)){.ot-dv[data-dv-hue]{--dv-h2:oklch(from var(--dv-i) l c calc(h + 48))}}"),
    ("strong", "", ".ot-dv[data-dv-strong] .ot-dv-line{--dv-k:45%}.ot-dv[data-dv-strong][data-dv-hue] .ot-dv-line{--dv-k:100%}"),
    ("thick", "", ".ot-dv[data-dv-thick]{--dv-w:2px}"),
    ("caps", "", ".ot-dv[data-dv-caps]{letter-spacing:.12em;text-transform:uppercase}"),
    ("ot-dv-tag", "", ".ot-dv-tag{display:inline-flex;flex:0 1 auto;align-items:center;gap:.375rem;min-width:0;max-width:80%;text-align:center;text-wrap:balance;overflow-wrap:anywhere}.ot-dv-tag svg{flex:none;width:1rem;height:1rem}"),
    ("ot-dv-side", "", ".ot-dv-side{flex:0 1 auto;min-width:0;overflow-wrap:anywhere}"),
    ("ot-dv-count", "", ".ot-dv-count{display:inline-grid;place-items:center;min-width:1.375rem;padding:.0625rem .375rem;border-radius:9rem;background:color-mix(in oklab,var(--dv-i) 82%,#000);color:#fff;font-size:.6875rem;font-weight:650;line-height:1.5;letter-spacing:0;font-variant-numeric:tabular-nums}.ot-dv:not([data-dv-hue]) .ot-dv-count{background:color-mix(in oklab,var(--dv-m) 9%,transparent);color:var(--dv-m)}"),
    ("frame=pill", "", ".ot-dv[data-dv-frame=pill] .ot-dv-tag{padding:.25rem .75rem;border-radius:9rem;box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--dv-i) 24%,transparent);background:color-mix(in oklab,var(--dv-i) 5%,var(--dv-p))}.ot-dv[data-dv-frame=pill]{gap:0}"),
    ("frame=box", "", ".ot-dv[data-dv-frame=box] .ot-dv-tag{padding:.375rem .875rem;border-radius:.5rem;box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--dv-i) 24%,transparent),0 1px 2px rgb(28 25 23/.05);background:var(--dv-p)}.ot-dv[data-dv-frame=box]{gap:0}"),
    ("frame=solid", "", ".ot-dv[data-dv-frame=solid] .ot-dv-tag{padding:.25rem .75rem;border-radius:9rem;background:color-mix(in oklab,var(--dv-i) 82%,#000);color:#fff}.ot-dv:not([data-dv-hue])[data-dv-frame=solid] .ot-dv-tag{background:var(--dv-m);color:var(--dv-p)}.ot-dv[data-dv-frame=solid]{gap:0}"),
    ("place=start", "", ".ot-dv[data-dv-place=start]>.ot-dv-line[data-dv-part=a]{flex:0 0 1.5rem}"),
    ("place=end", "", ".ot-dv[data-dv-place=end]>.ot-dv-line[data-dv-part=b]{flex:0 0 1.5rem}"),
    ("place=over", "", ".ot-dv[data-dv-place=over]{flex-direction:column;align-items:stretch;gap:.625rem}.ot-dv[data-dv-place=over] .ot-dv-line{flex:none}.ot-dv[data-dv-place=over] .ot-dv-tag{max-width:none;text-align:start}"),
    ("place=under", "", ".ot-dv[data-dv-place=under]{flex-direction:column;align-items:stretch;gap:.625rem}.ot-dv[data-dv-place=under] .ot-dv-line{flex:none}.ot-dv[data-dv-place=under] .ot-dv-tag{max-width:none;text-align:start}"),
    ("ot-dv-cut", "", ".ot-dv-cut{flex:none;margin-inline-end:-.75rem;color:var(--dv-t);line-height:0}.ot-dv-cut svg{width:1.125rem;height:1.125rem}CALM{.ot-dv:hover>.ot-dv-cut svg{animation:ot-dv-snip .45s ease-in-out 2}}"),
    ("len=short", "", ".ot-dv[data-dv-len=short]{width:min(100%,6rem);margin-inline:auto}.ot-dv[data-dv-len=short]:has(>.ot-dv-tag,>.ot-dv-art){width:min(100%,18rem)}"),
    ("len=middle", "", ".ot-dv[data-dv-len=middle]{width:min(100%,60%);margin-inline:auto}"),
    ("len=bleed", "", ".ot-dv[data-dv-len=bleed]>.ot-dv-line>b{overflow:visible;box-shadow:0 0 0 100vmax var(--dv-c);clip-path:inset(0 -100vmax);border-radius:0}"),
    ("line=dashed", "", ".ot-dv-line[data-dv-line=dashed]>b{border-radius:0;background:linear-gradient(90deg,var(--dv-c) 58%,transparent 0) 0 0/14px 100% round}"),
    ("line=dotted", "", ".ot-dv-line[data-dv-line=dotted]{height:var(--dv-w,2px)}.ot-dv-line[data-dv-line=dotted]>b{border-radius:0;background:radial-gradient(circle closest-side,var(--dv-c) 86%,transparent) 0 0/calc(var(--dv-w,2px)*3) 100% round}.ot-dv-line[data-dv-line=dotted]{--dv-k:40%}"),
    ("line=double", "", ".ot-dv-line[data-dv-line=double]{height:max(5px,var(--dv-w,1px)*3)}.ot-dv-line[data-dv-line=double]>b{border-radius:0;background:linear-gradient(var(--dv-c) 0 var(--dv-w,1px),transparent var(--dv-w,1px) calc(100% - var(--dv-w,1px)),var(--dv-c) calc(100% - var(--dv-w,1px)))}"),
    ("line=groove", "", ".ot-dv-line[data-dv-line=groove]{height:2px}.ot-dv-line[data-dv-line=groove]>b{border-radius:0;background:linear-gradient(color-mix(in oklab,var(--dv-i) 26%,transparent) 50%,color-mix(in oklab,#fff calc(100% - var(--dv-n)*.88),transparent) 50%)}"),
    ("line=inset", "", ".ot-dv-line[data-dv-line=inset]{height:max(6px,var(--dv-w,1px));border-radius:9rem;box-shadow:0 1px 0 color-mix(in oklab,#fff calc(90% - var(--dv-n)*.8),transparent)}.ot-dv-line[data-dv-line=inset]>b{background:color-mix(in oklab,var(--dv-i) 10%,transparent);box-shadow:inset 0 1px 2px rgb(0 0 0/.28)}"),
    ("line=hairline", "", ".ot-dv-line[data-dv-line=hairline]{--dv-k:34%;scale:1 .5}.ot-dv-line[data-dv-line=hairline]>b{border-radius:0}"),
    ("line=gradient", "", ".ot-dv-line[data-dv-line=gradient]{height:var(--dv-w,2px);border-radius:9rem}.ot-dv-line[data-dv-line=gradient]>b{background:linear-gradient(90deg,var(--dv-i),var(--dv-h2,var(--dv-i)),color-mix(in oklab,var(--dv-i) 12%,transparent))}[dir=rtl] .ot-dv-line[data-dv-line=gradient]>b{scale:-1 1}"),
    ("line=glow", "", ".ot-dv-line[data-dv-line=glow]{height:var(--dv-w,2px);border-radius:9rem;box-shadow:0 0 12px 1px color-mix(in oklab,var(--dv-i) 65%,transparent),0 0 32px 3px color-mix(in oklab,var(--dv-i) 35%,transparent)}.ot-dv-line[data-dv-line=glow]>b{background:linear-gradient(90deg,transparent,color-mix(in oklab,var(--dv-i) 80%,#fff) 20% 80%,transparent)}.ot-dv-line[data-dv-line=glow]{mask:linear-gradient(90deg,transparent,#000 22% 78%,transparent) 0 50%/100% calc(100% + 80px) no-repeat;mask-clip:no-clip}"),
    ("line=fold", "", ".ot-dv-line[data-dv-line=fold]{height:28px;margin-block:-13px}.ot-dv-line[data-dv-line=fold]>b{border-radius:0;background:linear-gradient(transparent,color-mix(in oklab,var(--dv-m) 11%,transparent) 50%,color-mix(in oklab,#fff calc(92% - var(--dv-n)*.86),transparent) 50%,transparent);mask:linear-gradient(90deg,transparent,#000 12% 88%,transparent)}"),
    ("line=ticket", "", ".ot-dv-line[data-dv-line=ticket]{height:1.5rem}.ot-dv-line[data-dv-line=ticket]>b{inset:calc(50% - 1px) 1.25rem;border-radius:0;background:linear-gradient(90deg,var(--dv-c) 55%,transparent 0) 0 0/14px 100% round;height:2px}.ot-dv-line[data-dv-line=ticket]::before,.ot-dv-line[data-dv-line=ticket]::after{content:\"\";position:absolute;top:0;width:1.5rem;height:1.5rem;box-sizing:border-box;border:1px solid var(--dv-edge,color-mix(in oklab,var(--dv-m) 12%,transparent));border-radius:50%;background:var(--dv-page,var(--dv-p));background-clip:padding-box}.ot-dv-line[data-dv-line=ticket]::before{left:-.75rem;clip-path:inset(-1px -1px -1px calc(50% - 1px))}.ot-dv-line[data-dv-line=ticket]::after{right:-.75rem;clip-path:inset(-1px calc(50% - 1px) -1px -1px)}"),
    ("out", "", ".ot-dv[data-dv-out]{width:auto;align-self:stretch;margin-inline:calc(var(--dv-out)*-1)}"),
    ("fade", "", ".ot-dv[data-dv-fade]>.ot-dv-line{--dv-one:transparent;--dv-two:transparent;mask:linear-gradient(var(--dv-turn,90deg),var(--dv-one),#000 45% 55%,var(--dv-two))}.ot-dv[data-dv-fade]:has(>.ot-dv-tag,>.ot-dv-art)>.ot-dv-line[data-dv-part=a]{--dv-two:#000}.ot-dv[data-dv-fade]:has(>.ot-dv-tag,>.ot-dv-art)>.ot-dv-line[data-dv-part=b]{--dv-one:#000}.ot-dv[data-dv-fade=start]>.ot-dv-line{--dv-two:#000}.ot-dv[data-dv-fade=end]>.ot-dv-line{--dv-one:#000}[dir=rtl] .ot-dv[data-dv-fade]{--dv-turn:270deg}"),
    ("beam", "@keyframes ot-dv-beam{from{translate:-110%}to{translate:345%}}", ".ot-dv-beam{position:absolute;inset:0 auto 0 0;display:none;width:30%;background:linear-gradient(90deg,transparent,var(--dv-i),var(--dv-h2,var(--dv-i)),transparent)}CALM{.ot-dv-beam{display:block;animation:ot-dv-beam 4.5s cubic-bezier(.45,0,.55,1) infinite}.ot-dv:is(:hover,:focus-within) .ot-dv-beam{animation-play-state:paused}}"),
    ("flow", "@keyframes ot-dv-flow{to{translate:var(--dv-step)}}", ".ot-dv[data-dv-flow]>.ot-dv-line{overflow:clip}.ot-dv[data-dv-flow]>.ot-dv-line>b{inset-inline:calc(var(--dv-step)*-1) 0;border-radius:0}.ot-dv-line{--dv-step:var(--dv-span,14px)}.ot-dv[data-dv-flow]>.ot-dv-line[data-dv-line=dashed]>b{background-size:14px 100%;background-repeat:repeat-x}CALM{.ot-dv[data-dv-flow]>.ot-dv-line>b{animation:ot-dv-flow 1.6s linear infinite}.ot-dv[data-dv-flow]:is(:hover,:focus-within)>.ot-dv-line>b{animation-play-state:paused}}"),
    ("ot-dv-fill", "", ".ot-dv-fill{position:absolute;inset:0 auto 0 0;inset-inline:0 auto;width:var(--dv-v,100%);border-radius:inherit;background:linear-gradient(90deg,var(--dv-i),var(--dv-h2,var(--dv-i)));transition:width .6s OUT}.ot-dv-line[data-dv-known=flat]{border-radius:9rem;height:var(--dv-w,4px)}.ot-dv.ot-dv.ot-dv>.ot-dv-line[data-dv-known]{--dv-k:20%}@media(forced-colors:active){.ot-dv-line[data-dv-known]{outline:1px solid CanvasText}.ot-dv-line[data-dv-known]>b{background:Canvas}.ot-dv-line .ot-dv-fill{background:Highlight}}"),
    ("reading", "@keyframes ot-dv-read{from{scale:0 1}to{scale:1 1}}", "@supports(animation-timeline:scroll()){.ot-dv[data-dv-reading] .ot-dv-fill{width:100%;border-radius:0;transform-origin:0 50%;animation:ot-dv-read linear both;animation-timeline:scroll(root)}[dir=rtl] .ot-dv[data-dv-reading] .ot-dv-fill{transform-origin:100% 50%}}"),
    ("ot-dv-art", "", ".ot-dv-art{flex:none;color:var(--dv-t);line-height:0}.ot-dv-art svg{width:calc(var(--dv-tall,2.25rem)*5);height:var(--dv-tall,2.25rem);max-width:100%}.ot-dv:has(>.ot-dv-art){gap:.5rem;justify-content:center}.ot-dv:has(>.ot-dv-art)>.ot-dv-line{min-width:0;mask:linear-gradient(90deg,transparent,#000)}.ot-dv:has(>.ot-dv-art)>.ot-dv-line[data-dv-part=b]{mask:linear-gradient(270deg,transparent,#000)}"),
    ("sticky", "", ".ot-dv[data-dv-sticky]{position:sticky;z-index:5;top:var(--dv-top,.5rem);pointer-events:none}.ot-dv[data-dv-sticky] .ot-dv-tag{pointer-events:auto}.ot-dv[data-dv-sticky]:has(>.ot-dv-tag)>.ot-dv-line{opacity:0}@supports(container-type:scroll-state){.ot-dv[data-dv-sticky]:has(>.ot-dv-tag){container-type:scroll-state}.ot-dv[data-dv-sticky]:has(>.ot-dv-tag)>.ot-dv-line{opacity:1;transition:opacity .2s}@container scroll-state(stuck:top){.ot-dv[data-dv-sticky]:has(>.ot-dv-tag)>.ot-dv-line{opacity:0}}}"),
    ("draw", "@property --dv-on{syntax:\"<number>\";inherits:true;initial-value:1}@keyframes ot-dv-see{from{--dv-on:0}to{--dv-on:1}}", ".ot-dv[data-dv-draw]>.ot-dv-line{clip-path:inset(-48px var(--dv-r,0%) -48px var(--dv-l,0%));--dv-r:calc((1 - var(--dv-on,1))*50%);--dv-l:var(--dv-r)}.ot-dv[data-dv-draw]:has(>.ot-dv-tag,>.ot-dv-art)>.ot-dv-line[data-dv-part=a]{--dv-r:0%;--dv-l:calc((1 - var(--dv-on,1))*100%)}.ot-dv[data-dv-draw]:has(>.ot-dv-tag,>.ot-dv-art)>.ot-dv-line[data-dv-part=b]{--dv-l:0%;--dv-r:calc((1 - var(--dv-on,1))*100%)}.ot-dv[data-dv-draw]>:is(.ot-dv-tag,.ot-dv-art){opacity:var(--dv-on,1);scale:calc(.8 + var(--dv-on,1)*.2)}\
@supports(animation-timeline:view()){CALM{.ot-dv[data-dv-draw]{animation:ot-dv-see steps(1,jump-end) both;animation-timeline:view();animation-range:entry 40% entry 41%}.ot-dv[data-dv-draw]>.ot-dv-line{transition:clip-path 1.2s cubic-bezier(.6,0,.15,1) .1s}.ot-dv[data-dv-draw]>:is(.ot-dv-tag,.ot-dv-art){transition:opacity .4s,scale .6s SPRING}}}"),
    ("ot-dv-fold", "", ".ot-dv-fold{display:block;width:100%;min-width:0}.ot-dv-fold>summary{list-style:none;cursor:pointer;border-radius:.5rem;-webkit-tap-highlight-color:transparent}.ot-dv-fold>summary::-webkit-details-marker{display:none}.ot-dv-fold>summary:focus-visible{outline:2px solid var(--dv-t);outline-offset:4px}.ot-dv-fold>summary .ot-dv-tag{min-height:1.75rem}.ot-dv-fold>summary:hover .ot-dv-tag{color:var(--dv-m)}.ot-dv-turn{display:inline-flex}.ot-dv-turn svg{width:.875rem;height:.875rem}.ot-dv-fold[open]>summary .ot-dv-turn{rotate:180deg}CALM{.ot-dv-turn{transition:rotate .35s OUT}}\
@supports(interpolate-size:allow-keywords){.ot-dv-fold{interpolate-size:allow-keywords}.ot-dv-fold::details-content{height:0;overflow:clip;opacity:0}.ot-dv-fold[open]::details-content{height:auto;opacity:1}CALM{.ot-dv-fold::details-content{transition:height .4s OUT,opacity .3s,content-visibility .4s allow-discrete}}}@media print{.ot-dv-fold::details-content{height:auto;opacity:1;content-visibility:visible}}"),
    ("upright", "", ".ot-dv[data-dv-upright] .ot-dv-tag{writing-mode:vertical-rl}.ot-dv[data-dv-upright=up] .ot-dv-tag{rotate:180deg}"),
    ("ot-dv-panes", "", ".ot-dv-panes{container:ot-dv/inline-size;width:100%;min-width:0}.ot-dv-row{display:flex;flex-direction:column;align-items:stretch;min-width:0}.ot-dv-pane{flex:1 1 0;min-width:0}@container ot-dv (min-width:32rem){.ot-dv-row{flex-direction:row}}"),
    ("shape", "", ".ot-dv-shape{position:relative;display:block;flex-shrink:0;width:100%;height:calc(var(--dv-tall,clamp(2.5rem,7vw,7rem)) + 2px);margin:-1px 0;overflow:hidden;background:linear-gradient(var(--dv-from,transparent) calc(100% - 4.5px),var(--dv-to,var(--dv-p)) 0)}.ot-dv-shape>i{position:absolute;inset:0 0 3px;background:var(--dv-to,var(--dv-p));mask:var(--dv-mask);clip-path:inset(2px 0 0)}.ot-dv-shape[data-dv-hangs]{background:linear-gradient(var(--dv-from,var(--dv-p)) 4.5px,var(--dv-to,transparent) 0)}.ot-dv-shape[data-dv-hangs]>i{inset:3px 0 0;background:var(--dv-from,var(--dv-p));clip-path:inset(0 0 2px)}.ot-dv-shape[data-dv-up]>i{rotate:180deg;clip-path:inset(2px 0 0)}.ot-dv-shape[data-dv-flip]{scale:-1 1}@media print{.ot-dv-shape{print-color-adjust:exact}}@media(forced-colors:active){.ot-dv-shape{forced-color-adjust:none}}"),
    ("layers", "", ".ot-dv-shape[data-dv-layers]>i{top:26%}.ot-dv-shape[data-dv-layers]>i[data-dv-deep=\"1\"]{opacity:.5;top:13%;scale:-1.12 1}.ot-dv-shape[data-dv-layers]>i[data-dv-deep=\"2\"]{opacity:.28;top:0;scale:1.24 1}.ot-dv-shape[data-dv-layers][data-dv-hangs]>i{top:3px;bottom:26%}.ot-dv-shape[data-dv-layers][data-dv-hangs]>i[data-dv-deep=\"1\"]{bottom:13%}.ot-dv-shape[data-dv-layers][data-dv-hangs]>i[data-dv-deep=\"2\"]{bottom:0}"),
];

fn upright(root: &str) -> String {
    let kids = [
        (">.ot-dv-line", "width:var(--dv-w,1px);min-width:0;height:auto;min-height:.75rem"),
        (">.ot-dv-line[data-dv-line=dashed]>b", "background:linear-gradient(var(--dv-c) 58%,transparent 0) 0 0/100% 14px round"),
        (">.ot-dv-line[data-dv-line=dotted]", "width:var(--dv-w,2px)"),
        (">.ot-dv-line[data-dv-line=dotted]>b", "background:radial-gradient(circle closest-side,var(--dv-c) 86%,transparent) 0 0/100% calc(var(--dv-w,2px)*3) round"),
        (">.ot-dv-line[data-dv-line=double]", "width:5px"),
        (">.ot-dv-line[data-dv-line=double]>b", "background:linear-gradient(90deg,var(--dv-c) 0 1px,transparent 1px calc(100% - 1px),var(--dv-c) calc(100% - 1px))"),
        (">.ot-dv-line[data-dv-line=groove]", "width:2px"),
        (">.ot-dv-line[data-dv-line=groove]>b", "background:linear-gradient(90deg,color-mix(in oklab,var(--dv-i) 26%,transparent) 50%,color-mix(in oklab,#fff calc(100% - var(--dv-n)*.88),transparent) 50%)"),
        (">.ot-dv-line[data-dv-line=inset]", "width:6px"),
        (">.ot-dv-line[data-dv-line=hairline]", "scale:.5 1"),
        (">.ot-dv-line:is([data-dv-line=gradient],[data-dv-line=glow])", "width:var(--dv-w,2px);height:auto;mask:none"),
        (">.ot-dv-line[data-dv-line=gradient]>b", "background:linear-gradient(var(--dv-i),var(--dv-h2,var(--dv-i)),color-mix(in oklab,var(--dv-i) 12%,transparent))"),
        (">.ot-dv-line[data-dv-line=glow]>b", "background:linear-gradient(transparent,color-mix(in oklab,var(--dv-i) 80%,#fff) 20% 80%,transparent)"),
        (">.ot-dv-line .ot-dv-beam", "inset:0 0 auto;width:auto;height:30%;background:linear-gradient(transparent,var(--dv-i),var(--dv-h2,var(--dv-i)),transparent);animation-name:ot-dv-fall"),
        (">.ot-dv-line .ot-dv-fill", "inset:0 0 auto;width:auto;height:var(--dv-v,100%);background:linear-gradient(var(--dv-i),var(--dv-h2,var(--dv-i)))"),
        ("[data-dv-flow]>.ot-dv-line>b", "inset:calc(var(--dv-step)*-1) 0 0;animation-name:ot-dv-down"),
        ("[data-dv-flow]>.ot-dv-line[data-dv-line=dashed]>b", "background-size:100% 14px;background-repeat:repeat-y"),
        ("[data-dv-place=start]>.ot-dv-line[data-dv-part=a],ROOT[data-dv-place=end]>.ot-dv-line[data-dv-part=b]", "flex:0 0 1rem"),
        ("[data-dv-draw]>.ot-dv-line", "clip-path:inset(var(--dv-l,0%) -48px var(--dv-r,0%))"),
        (" .ot-dv-tag", "max-width:none"),
    ];
    let mut out = format!("{root}{{flex-direction:column;align-self:stretch;width:auto;min-height:1rem;margin:0 var(--dv-b,calc(var(--dv-g)/2)) 0 var(--dv-a,calc(var(--dv-g)/2));gap:.5rem;--dv-turn:180deg}}");
    for (tail, css) in kids {
        out.push_str(&format!("{root}{}{{{css}}}", tail.replace("ROOT", root)));
    }
    out
}

fn tiled(tile: &Tile, bold: bool, up: bool) -> String {
    let url = tile.picture(bold, up);
    let step = format!("calc(var(--dv-tall,{}px)*{})", tile.height, tile.period / tile.height);
    match (tile.loose, up) {
        (true, false) => format!("{url} 0 0/{step} 100% round no-repeat"),
        (true, true) => format!("{url} 0 0/100% {step} no-repeat round"),
        (false, false) => format!("{url} 0 0/calc({step}*2) 100% repeat-x,{url} {step} 0/calc({step}*2) 100% repeat-x"),
        (false, true) => format!("{url} 0 0/100% calc({step}*2) repeat-y,{url} 0 {step}/100% calc({step}*2) repeat-y"),
    }
}

fn painted(name: &str, bold: bool, up: bool) -> Option<(f64, String)> {
    match (Tile::find(name), whole(name, up)) {
        (Some(tile), _) => Some((tile.height, tiled(tile, bold, up))),
        (None, Some((height, url))) => Some((if bold { height * 1.5 } else { height }, format!("{url} 0 0/100% 100% no-repeat"))),
        (None, None) => None,
    }
}

fn turned(names: &BTreeSet<String>, name: &str, root: &str) -> Option<String> {
    let (width, picture) = painted(name, names.contains("thick"), true)?;
    let line = format!("{root}>.ot-dv-line[data-dv-line={name}][data-dv-line]");
    Some(format!("{line}{{width:var(--dv-tall,{width}px);height:auto}}{line}>b{{mask:{picture}}}"))
}

fn masked(names: &BTreeSet<String>, name: &str) -> String {
    let bold = names.contains("thick");
    let edge = if bold { ".ot-dv[data-dv-thick]>" } else { "" };
    let line = format!("{edge}.ot-dv-line[data-dv-line={name}]");
    let mut out = String::new();
    let tile = Tile::find(name);
    let Some((height, picture)) = painted(name, bold, false) else { return out };
    let step = tile.map_or_else(|| "0px".to_string(), |tile| format!("calc(var(--dv-tall,{}px)*{})", tile.height, tile.period / tile.height));
    out.push_str(&format!("{line}{{height:var(--dv-tall,{height}px);--dv-span:{step}}}.ot-dv:not([data-dv-hue],[data-dv-strong])>.ot-dv-line[data-dv-line={name}]{{--dv-k:38%}}.ot-dv[data-dv-hue]>.ot-dv-line[data-dv-line={name}]{{--dv-k:85%}}{line}>b{{border-radius:0;mask:{picture}}}"));
    if names.contains("beam") {
        out.push_str(&format!(".ot-dv[data-dv-beam]>.ot-dv-line[data-dv-line={name}][data-dv-line]{{--dv-k:24%}}"));
    }
    if tile.is_some_and(|tile| tile.loose) {
        out.push_str(&format!(".ot-dv[data-dv-flow]>.ot-dv-line[data-dv-line={name}]>b{{mask-repeat:repeat}}"));
    }
    out
}

fn shaped(name: &str) -> String {
    let Some((_, shape)) = Shape::find(name) else { return String::new() };
    let url = shape.picture();
    let own = format!(".ot-dv-shape[data-dv-shape={name}]");
    let mask = match shape {
        Shape::Stretch(_) => format!("{url} 0 0/100% 100% no-repeat"),
        Shape::Loop(_) => format!("{url} 0 0/200% 100% no-repeat"),
        Shape::Repeat(wide, tall, _) => {
            let step = format!("calc(var(--dv-tall,{})*{})", if *tall < 100.0 { "2.25rem" } else { "4.5rem" }, wide / tall);
            let tall = if *tall < 100.0 { "2.25rem" } else { "4.5rem" };
            return format!("{own}{{height:calc(var(--dv-tall,{tall}) + 2px);--dv-span:calc({step}*2);--dv-mask:{url} 0 0/calc({step}*2) 100% repeat-x,{url} {step} 0/calc({step}*2) 100% repeat-x}}");
        }
        Shape::Point => return format!("{own}{{height:calc(var(--dv-tall,2.25rem) + 1px)}}{own}[data-dv-hangs]>i{{inset:3px auto 0 50%;width:calc(var(--dv-tall,2.25rem)*2);translate:-50%;rotate:none;clip-path:polygon(0 0,100% 0,50% 100%)}}{own}[data-dv-hangs][data-dv-up]>i{{inset:0 auto 3px 50%;clip-path:polygon(0 100%,100% 100%,50% 0);background:var(--dv-to,var(--dv-p))}}{own}[data-dv-up]{{background:linear-gradient(var(--dv-from,transparent) calc(100% - 4.5px),var(--dv-to,var(--dv-p)) 0)}}"),
    };
    format!("{own}{{--dv-mask:{mask}}}")
}

fn drift(name: &str) -> (String, String) {
    let (keys, wide, move_by) = match Shape::find(name) {
        Some((_, Shape::Loop(_))) => ("@keyframes ot-dv-roll{to{translate:-50%}}", "width:200%;right:auto;mask-size:100% 100%", "ot-dv-roll"),
        Some((_, Shape::Repeat(..))) => ("@keyframes ot-dv-slip{to{translate:calc(var(--dv-span)*-1)}}", "right:calc(var(--dv-span)*-1)", "ot-dv-slip"),
        _ => return (String::new(), String::new()),
    };
    let own = format!(".ot-dv-shape[data-dv-live][data-dv-shape={name}]");
    let css = format!("CALM{{{own}>i{{{wide};animation:{move_by} 24s linear infinite}}{own}>i[data-dv-deep=\"1\"]{{animation-duration:38s;animation-delay:-13s;scale:1 1}}{own}>i[data-dv-deep=\"2\"]{{animation-duration:55s;animation-delay:-31s;scale:1 1}}{own}:hover>i{{animation-play-state:paused}}}}");
    (keys.into(), css)
}

pub fn sheet<N>(root: &Part<N>) -> String {
    let mut names = BTreeSet::new();
    quote_css::seen(root, "dv", &mut names);
    let mut outside = String::new();
    let mut inside = String::from(if names.contains("shape") { "" } else { BASE });
    for (_, keys, css) in BLOCKS.iter().filter(|(name, ..)| names.contains(*name)) {
        outside.push_str(keys);
        inside.push_str(css);
    }
    let mut late = String::new();
    let up = [("up", ".ot-dv[data-dv-up]", ""), ("auto", ".ot-dv[data-dv-auto]", "@media(min-width:40rem)"), ("inner", ".ot-dv[data-dv-inner]", "@container ot-dv (min-width:32rem)")].into_iter().find(|(name, ..)| names.contains(*name));
    if let (Some((_, own, query)), false) = (up, names.contains("shape")) {
        outside.push_str("@keyframes ot-dv-fall{from{translate:0 -110%}to{translate:0 345%}}@keyframes ot-dv-down{to{translate:0 var(--dv-step)}}");
        let mut css = upright(own);
        for name in names.iter().filter_map(|name| name.strip_prefix("line=")) {
            css.push_str(&turned(&names, name, own).unwrap_or_default());
        }
        late = if query.is_empty() { css } else { format!("{query}{{{css}}}") };
    }
    for name in &names {
        match name.split_once('=') {
            Some(("line", value)) => inside.push_str(&masked(&names, value)),
            Some(("shape", value)) => {
                inside.push_str(&shaped(value));
                if names.contains("live") {
                    let (keys, css) = drift(value);
                    outside.push_str(&keys);
                    inside.push_str(&css);
                }
            }
            Some(("hue", value)) => inside.push_str(&format!(".ot-dv[data-dv-hue={value}]{{--dv-i:{}}}", hex(value))),
            Some((key @ ("from" | "to" | "page"), value)) => {
                if let Some(paint) = color(value) {
                    inside.push_str(&format!("[data-dv-{key}=\"{value}\"]{{--dv-{key}:{paint}}}"));
                }
            }
            Some((key @ ("a" | "b" | "tall" | "out" | "top"), value)) => inside.push_str(&format!("[data-dv-{key}=\"{value}\"]{{--dv-{key}:{value}px}}")),
            Some(("w", value)) => inside.push_str(&format!(".ot-dv[data-dv-w=\"{value}\"]{{--dv-w:{value}px}}")),
            Some(("v", value)) => inside.push_str(&format!("[data-dv-v=\"{value}\"]{{--dv-v:{value}%}}")),
            _ => {}
        }
    }
    inside.push_str(&late);
    let all = format!("{outside}@layer components{{{inside}}}");
    [("CALM", CALM), (" SPRING", &format!(" {SPRING}")), (" OUT", &format!(" {OUT}"))].iter().fold(all, |all, (token, text)| if all.contains(token) { all.replace(token, text) } else { all })
}
