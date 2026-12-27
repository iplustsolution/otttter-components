use super::badge_css::layered;
use super::{part, Kid, Part};
use crate::kit::many_css::hex;

pub const VARS: &str = "[--tv-p:#fff] [--tv-m:#1c1917] [--tv-good:#047857] [--tv-bad:#b91c1c] [--tv-warn:#a16207] [--tv-info:#0369a1] dark:[--tv-p:#1c1917] dark:[--tv-m:#fafaf9] dark:[--tv-good:#34d399] dark:[--tv-bad:#fca5a5] dark:[--tv-warn:#fcd34d] dark:[--tv-info:#7dd3fc]";

const CORE: &str = r#".ot-tv{--tv-f:.875rem;--tv-row:30px;--tv-step:16px;--tv-tw:16px;--tv-dim:color-mix(in oklab,var(--tv-m) 68%,transparent);--tv-line:color-mix(in oklab,var(--tv-m) 13%,transparent);--tv-edge:color-mix(in oklab,var(--tv-m) 18%,transparent);--tv-wash:color-mix(in oklab,var(--tv-m) 6%,transparent);--tv-deep:color-mix(in oklab,var(--tv-h) 62%,var(--tv-m));--tv-tint:color-mix(in oklab,var(--tv-h) 15%,transparent);--tv-spring:linear(0,.34 8%,.86 19%,1.05 29%,1.07 36%,1.015 52%,.995 68%,1);position:relative;box-sizing:border-box;width:100%;min-width:0;color:var(--tv-m);font-size:var(--tv-f);line-height:1.4;text-align:start}
.ot-tv *,.ot-tv ::before,.ot-tv ::after{box-sizing:border-box}.ot-tv :is(button,input){font:inherit;color:inherit;letter-spacing:inherit}.ot-tv button{cursor:pointer}
.ot-tv[data-size=xs]{--tv-f:.72rem;--tv-row:22px;--tv-step:12px;--tv-tw:13px}.ot-tv[data-size=sm]{--tv-f:.79rem;--tv-row:26px;--tv-step:14px;--tv-tw:14px}.ot-tv[data-size=lg]{--tv-f:1rem;--tv-row:36px;--tv-step:20px;--tv-tw:18px}.ot-tv[data-size=xl]{--tv-f:1.125rem;--tv-row:42px;--tv-step:22px;--tv-tw:20px}
.ot-tv[data-compact]{--tv-row:26px}.ot-tv[data-compact][data-size=xs]{--tv-row:18px}.ot-tv[data-compact][data-size=sm]{--tv-row:22px}.ot-tv[data-compact][data-size=lg]{--tv-row:32px}.ot-tv[data-compact][data-size=xl]{--tv-row:38px}
.ot-tv[data-framed]{padding:8px;border-radius:1rem}.ot-tv[data-round=none]{border-radius:0}.ot-tv[data-round=sm]{border-radius:.375rem}.ot-tv[data-round=md]{border-radius:.625rem}.ot-tv[data-round=lg]{border-radius:.875rem}.ot-tv[data-round=xl]{border-radius:1.25rem}.ot-tv[data-round=full]{border-radius:1.75rem;padding:12px}
.ot-tv-list,.ot-tv-kids{min-width:0;margin:0;padding:0;list-style:none}.ot-tv-li{min-width:0}
.ot-tv-row{position:relative;display:flex;align-items:center;gap:0 .45em;min-width:0;min-height:var(--tv-row);padding:0 6px;border-radius:min(.5em,8px);color:inherit;text-decoration:none;outline:0;-webkit-tap-highlight-color:transparent}
.ot-tv-row svg{display:block;flex:none;width:1.2em;height:1.2em}.ot-tv-nm{flex:0 1 auto;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.ot-tv-tw{display:flex;flex:none;align-items:center;justify-content:center;width:var(--tv-tw);color:var(--tv-dim)}.ot-tv-tw svg{width:1.1em;height:1.1em}.ot-tv-i{display:inline-grid;flex:none;place-items:center;width:1.1em;height:1.1em}.ot-tv-i svg{width:100%;height:100%}
.ot-tv-row[data-muted],.ot-tv-row[data-git=skip]{color:var(--tv-dim)}.ot-tv-row[data-strong]{font-weight:600}.ot-tv-row[data-off]{opacity:.55;cursor:not-allowed}.ot-tv-row[data-marked]{background:rgb(250 204 21/.22)}
.ot-tv-row:is(a):hover{background:var(--tv-wash)}.ot-tv-row:is(a,summary):focus-visible{outline:2px solid var(--tv-h);outline-offset:-2px}.ot-tv-row[data-now]{background:var(--tv-tint);color:var(--tv-deep);font-weight:600}
@media(forced-colors:active){.ot-tv[data-framed]{border:1px solid CanvasText}.ot-tv-row:is([data-now],[data-on]){outline:2px solid Highlight;outline-offset:-2px}.ot-tv :is(.ot-tv-find,.ot-tv-chip,.ot-tv-btn,.ot-tv-toast,.ot-tv-less){border:1px solid ButtonText}.ot-tv :is(.ot-tv-chip[aria-pressed=true],.ot-tv-find:focus-within,button:focus-visible,.ot-tv-less:focus-visible){outline:2px solid Highlight!important;outline-offset:1px}}
@media print{.ot-tv{box-shadow:none!important}.ot-tv,.ot-tv *{animation:none!important}.ot-tv :is(.ot-tv-tools,.ot-tv-tool,.ot-tv-find,.ot-tv-chips,.ot-tv-toast,.ot-tv-side){display:none!important}}
"#;

const FOLD: &str = r#".ot-tv-kids{margin-inline-start:calc(5.500px + var(--tv-tw)/2);padding-inline-start:calc(var(--tv-step) - var(--tv-tw)/2 - 5px);border-inline-start:1px solid var(--tv-line)}.ot-tv[data-guides=none] .ot-tv-kids{border-color:transparent}.ot-tv[data-guides=dots] .ot-tv-kids{border-inline-start-style:dotted;border-color:var(--tv-edge)}
.ot-tv-fold[open]>.ot-tv-kids:has(>.ot-tv-li>.ot-tv-row[data-now]),.ot-tv-fold:hover:not(:has(.ot-tv-fold:hover))>.ot-tv-kids{border-color:color-mix(in oklab,var(--tv-h) 65%,transparent)}
summary.ot-tv-row{cursor:pointer;list-style:none;user-select:none}summary.ot-tv-row::-webkit-details-marker,.ot-tv-side::-webkit-details-marker{display:none}summary.ot-tv-row:hover{background:var(--tv-wash)}
.ot-tv-fold[open]>summary>.ot-tv-tw svg{rotate:90deg}.ot-tv-fold[open]>summary>.ot-tv-tw[data-arrow=plus] svg,.ot-tv-fold[open]>summary>.ot-tv-tw[data-arrow=dot] svg{rotate:none}.ot-tv-fold[open]>summary .ot-tv-up{scale:1 0}.ot-tv-up{transform-origin:8px 8px}.ot-tv-fold:not([open])>summary>[data-arrow=dot]{color:var(--tv-deep)}.ot-tv-fold[open]>summary>[data-arrow=dot]{opacity:.45}
.ot-tv-fold[open]>summary .ot-tv-front{transform:skewX(-9deg) scaleY(.86)}
.ot-tv-li[data-split]{position:relative}.ot-tv-li[data-split]>.ot-tv-row{padding-inline-end:2.4em}.ot-tv-side{position:absolute;top:0;inset-inline-end:0;display:flex;align-items:center;justify-content:center;width:2.2em;height:var(--tv-row);border-radius:.5em;cursor:pointer;list-style:none;outline:0}.ot-tv-side:hover{background:var(--tv-wash)}.ot-tv-side:focus-visible{outline:2px solid var(--tv-h);outline-offset:-2px}
.ot-tv-list{container-type:inline-size;contain-intrinsic-inline-size:min(20rem,70vw)}@container(max-width:21rem){.ot-tv-bars,.ot-tv-date{display:none}}@container(max-width:15rem){.ot-tv-size,.ot-tv-tag{display:none}}
@media(prefers-reduced-motion:no-preference){.ot-tv-tw svg{transition:rotate .28s var(--tv-spring)}.ot-tv-row,.ot-tv-kids{transition:background-color .15s,border-color .2s,color .15s}@supports(interpolate-size:allow-keywords){.ot-tv-fold{interpolate-size:allow-keywords}.ot-tv-fold::details-content{height:0;overflow:clip;transition:height .28s cubic-bezier(.3,.9,.3,1),content-visibility .28s allow-discrete}.ot-tv-fold[open]::details-content{height:auto}}}
"#;

const ICON: &str = r#".ot-tv-ic{position:relative;display:flex;flex:none;align-items:center;justify-content:center;min-width:1.25em;color:var(--tv-deep)}.ot-tv-ic[data-hue]{color:color-mix(in oklab,var(--tv-h) 70%,var(--tv-m))}.ot-tv-ic>svg{width:1.25em;height:1.25em}.ot-tv-tile{position:absolute;inset:0;display:grid;place-items:center;color:#fff;font-family:ui-rounded,system-ui,sans-serif;font-size:.62em;font-weight:800;letter-spacing:-.03em;line-height:1}.ot-tv-tile[data-n="1"]{font-size:.76em}.ot-tv-tile[data-n="3"]{font-size:.47em}
.ot-tv-front{transform-origin:8px 13.500px}.ot-tv-glyph{fill:none;stroke:#fff;stroke-width:1.2;stroke-linecap:round;stroke-linejoin:round}
.ot-tv[data-quiet] .ot-tv-ic{filter:grayscale(1);opacity:.75}
@media(prefers-reduced-motion:no-preference){.ot-tv-front{transition:transform .3s var(--tv-spring)}}
"#;

const FACE: &str = r#".ot-tv-face{position:relative;display:inline-grid;flex:none;place-items:center;width:1.55em;height:1.55em;overflow:hidden;border-radius:99px;background:color-mix(in oklab,var(--tv-h) 20%,var(--tv-p));color:color-mix(in oklab,var(--tv-h) 62%,var(--tv-m));font-size:.95em;font-weight:700;letter-spacing:-.02em;line-height:1}.ot-tv-face{font-size:.82em;width:1.9em;height:1.9em}.ot-tv-face img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}
"#;

const TAIL: &str = r#".ot-tv-end{display:flex;flex:none;align-items:center;gap:.5em;margin-inline-start:auto;padding-inline-start:.4em;color:var(--tv-dim);font-size:.88em;font-weight:400;font-variant-numeric:tabular-nums;white-space:nowrap}.ot-tv-end .ot-tv-i{width:1em;height:1em}
.ot-tv-count,.ot-tv-badge{display:inline-flex;align-items:center;min-width:1.65em;justify-content:center;padding:.08em .5em;border-radius:99px;background:var(--tv-wash);color:var(--tv-dim);font-size:.9em;font-weight:600}.ot-tv-badge{background:var(--tv-tint);color:var(--tv-deep)}
.ot-tv-new{padding:.1em .5em;border-radius:99px;background:color-mix(in oklab,var(--tv-good) 15%,transparent);color:var(--tv-good);font-size:.85em;font-weight:700}.ot-tv-tag{padding:.08em .5em;border-radius:.4em;background:color-mix(in oklab,var(--tv-h) 14%,transparent);color:color-mix(in oklab,var(--tv-h) 62%,var(--tv-m));font-size:.88em;font-weight:550}
.ot-tv-size,.ot-tv-date{min-width:3.6em;text-align:end}.ot-tv-put{display:inline-flex;align-items:center;gap:.4em;color:var(--tv-m)}.ot-tv-lines{display:inline-flex;align-items:center;gap:.4em;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:.93em}span.ot-tv-plus{color:var(--tv-good)}span.ot-tv-minus{color:var(--tv-bad)}.ot-tv-row .ot-tv-bars svg{width:3.3em;height:.6em}rect.ot-tv-plus{fill:var(--tv-good)}rect.ot-tv-minus{fill:var(--tv-bad)}
"#;

const GIT: &str = r#".ot-tv-git{display:inline-grid;place-items:center;width:1.3em;color:var(--tv-warn);font-weight:700}.ot-tv-git.ot-tv-dot::before{content:"";width:.45em;height:.45em;border-radius:99px;background:currentColor;opacity:.75}.ot-tv-git[data-git=new]{color:var(--tv-good)}.ot-tv-git:is([data-git=gone],[data-git=clash]){color:var(--tv-bad)}.ot-tv-git[data-git=move]{color:var(--tv-info)}.ot-tv-git[data-git=skip]{color:var(--tv-dim)}
.ot-tv-row[data-git=edit]:not([data-on])>.ot-tv-nm{color:var(--tv-warn)}.ot-tv-row[data-git=new]:not([data-on])>.ot-tv-nm{color:var(--tv-good)}.ot-tv-row:is([data-git=gone],[data-git=clash]):not([data-on])>.ot-tv-nm{color:var(--tv-bad)}.ot-tv-row[data-git=gone]>.ot-tv-nm{text-decoration:line-through}.ot-tv-row[data-git=move]:not([data-on])>.ot-tv-nm{color:var(--tv-info)}
"#;

const HIT: &str = ".ot-tv-hit{border-radius:.2em;background:rgb(250 204 21/.5);color:inherit}";

const VALUE: &str = r#".ot-tv-key{flex:none;color:var(--tv-info)}.ot-tv-dim{color:var(--tv-dim)}.ot-tv-key+.ot-tv-dim{margin-inline-start:-.45em}.ot-tv-v[data-kind=text]{color:var(--tv-good)}.ot-tv-v[data-kind=number]{color:var(--tv-warn)}.ot-tv-v[data-kind=yes]{color:color-mix(in oklab,#7c3aed 60%,var(--tv-m))}.ot-tv-v[data-kind=null]{color:var(--tv-dim);font-style:italic}
"#;

const MORE: &str = r#".ot-tv-more{flex:1 0 100%;color:var(--tv-dim);font-size:.9em;font-weight:400}.ot-tv-row:has(>.ot-tv-more){flex-wrap:wrap;padding-block:.35em}.ot-tv-row>.ot-tv-tw~.ot-tv-more{padding-inline-start:calc(var(--tv-tw) + .5em)}.ot-tv-row>.ot-tv-ic~.ot-tv-more{padding-inline-start:calc(var(--tv-tw) + 2.2em)}
"#;

const HEAD: &str = r#".ot-tv-head{display:flex;align-items:center;gap:.6em;min-height:2.3em;padding:0 4px 4px 8px}.ot-tv-title{flex:1 1 auto;min-width:0;overflow:hidden;font-size:1.02em;font-weight:650;letter-spacing:-.01em;text-overflow:ellipsis;white-space:nowrap}.ot-tv-tools{display:flex;flex:none;align-items:center;gap:1px;margin-inline-start:auto}
"#;

const TOOL: &str = r#".ot-tv-tool{display:inline-grid;flex:none;place-items:center;width:1.95em;height:1.95em;border-radius:.5em;color:var(--tv-dim);outline:0;-webkit-tap-highlight-color:transparent}.ot-tv-tool:hover{background:color-mix(in oklab,var(--tv-m) 9%,transparent);color:var(--tv-m)}.ot-tv-tool:focus-visible{box-shadow:0 0 0 2px var(--tv-h)}.ot-tv-tool[data-on]{color:var(--tv-deep);background:var(--tv-tint)}.ot-tv-tool .ot-tv-i{width:1.15em;height:1.15em}
@media(pointer:coarse){.ot-tv-tool{width:2.6em;height:2.6em}}@media(prefers-reduced-motion:no-preference){.ot-tv-tool{transition:background-color .15s,color .15s,opacity .15s,scale .3s var(--tv-spring)}.ot-tv-tool:active{scale:.88}}
"#;

const BTN: &str = r#".ot-tv-btn,.ot-tv-again{display:inline-flex;flex:none;align-items:center;justify-content:center;min-height:2.2em;padding:.25em .8em;border-radius:.6em;background:var(--tv-p);box-shadow:inset 0 0 0 1px var(--tv-edge);color:var(--tv-m);font-weight:600;outline:0}.ot-tv-btn:hover,.ot-tv-again:hover{background:color-mix(in oklab,var(--tv-m) 7%,var(--tv-p))}.ot-tv :is(.ot-tv-btn,.ot-tv-again):focus-visible{box-shadow:0 0 0 2px var(--tv-p),0 0 0 4px var(--tv-h)}
@media(prefers-reduced-motion:no-preference){.ot-tv-btn{transition:background-color .15s,scale .3s var(--tv-spring)}.ot-tv-btn:active{scale:.95}}
"#;

const LIVE: &str = r#".ot-tv-live[data-framed]:not([data-paint],[data-skin]){border:1px solid var(--tv-line);background:var(--tv-p);box-shadow:0 1px 2px rgb(0 0 0/.04),0 1rem 2rem -1.8rem rgb(0 0 0/.25)}.ot-tv-live{user-select:none;-webkit-user-select:none;-webkit-touch-callout:none}.ot-tv-panes{display:flex;flex-wrap:wrap;gap:8px;min-width:0}.ot-tv-view{position:relative;isolation:isolate;flex:1 1 14rem;min-width:0;overflow:auto;overflow-x:hidden;overscroll-behavior:contain;outline:0;container-type:inline-size;scrollbar-width:thin;scrollbar-color:var(--tv-edge) transparent}.ot-tv[data-sticky] .ot-tv-view{scroll-padding-top:calc(var(--tv-row)*4)}
.ot-tv-hold{position:absolute;left:0;width:1px;height:var(--tv-row);padding:0;border:0;opacity:0;font-size:16px!important;pointer-events:none}.ot-tv-tree{position:relative}.ot-tv-live .ot-tv-row{height:var(--tv-row);min-height:0;cursor:default;scroll-margin-block:4px}.ot-tv-view .ot-tv-row>*{height:100%}.ot-tv-view .ot-tv-row>.ot-tv-nm{line-height:var(--tv-row)}.ot-tv-view .ot-tv-row>* *{pointer-events:none}.ot-tv-view .ot-tv-row :is(.ot-tv-tool,.ot-tv-grip,.ot-tv-edit,.ot-tv-put,.ot-tv-put *){pointer-events:auto}
.ot-tv-view .ot-tv-ic,.ot-tv-view .ot-tv-i{align-items:center}.ot-tv-view .ot-tv-row>.ot-tv-face{align-self:center;height:1.9em}
.ot-tv-g{position:relative;flex:none;width:var(--tv-step);margin-inline-end:-.45em}.ot-tv-g::before{content:"";position:absolute;inset-block:0;inset-inline-start:calc(var(--tv-tw)/2 - .5px);border-inline-start:1px solid var(--tv-line)}.ot-tv[data-guides=dots] .ot-tv-g::before{border-inline-start-style:dotted;border-color:var(--tv-edge)}.ot-tv[data-guides=none] .ot-tv-g::before{display:none}.ot-tv-g[data-lit]::before{border-color:color-mix(in oklab,var(--tv-h) 75%,transparent)}.ot-tv[data-hue=ink] .ot-tv-g[data-lit]::before{border-color:color-mix(in oklab,var(--tv-m) 50%,transparent)}
.ot-tv-live .ot-tv-tw[data-open] svg{rotate:90deg}.ot-tv-live .ot-tv-tw[data-open]:is([data-arrow=plus],[data-arrow=dot]) svg{rotate:none}.ot-tv-up{transform-origin:8px 8px}.ot-tv-tw[data-open] .ot-tv-up{scale:1 0}.ot-tv-tw[data-open][data-arrow=dot]{opacity:.45}.ot-tv-tw[data-open]~.ot-tv-ic .ot-tv-front{transform:skewX(-9deg) scaleY(.86)}
.ot-tv-live .ot-tv-row:hover{background:var(--tv-wash)}.ot-tv-live .ot-tv-row[data-now]{color:inherit;font-weight:inherit;background:none}.ot-tv-live .ot-tv-row[data-now]:hover{background:var(--tv-wash)}.ot-tv-live .ot-tv-row[data-strong]{font-weight:600}.ot-tv-live .ot-tv-row[data-on]{background:color-mix(in oklab,var(--tv-m) 9%,transparent)}.ot-tv-live:focus-within .ot-tv-row[data-on]{background:var(--tv-tint)}.ot-tv-live[data-hue=ink]:focus-within .ot-tv-row[data-on]{background:color-mix(in oklab,#3b82f6 19%,transparent)}
.ot-tv-row[data-on]+.ot-tv-row[data-on]{border-start-start-radius:0;border-start-end-radius:0}.ot-tv-row[data-on]:has(+.ot-tv-row[data-on]){border-end-start-radius:0;border-end-end-radius:0}.ot-tv[data-keys]:has(.ot-tv-hold:focus) .ot-tv-row[data-now]{outline:2px solid var(--tv-h);outline-offset:-2px}.ot-tv[data-keys][data-hue=ink]:has(.ot-tv-hold:focus) .ot-tv-row[data-now]{outline-color:#3b82f6}
.ot-tv-row[data-cut]{opacity:.5}.ot-tv-end>[data-more]{position:absolute;inset-inline-end:3px;top:50%;translate:0 -50%;height:min(1.95em,var(--tv-row));opacity:0;font-size:1em}@media(hover:hover){.ot-tv-row:hover>.ot-tv-end:has(>[data-more]){padding-inline-end:2.1em}.ot-tv-row:hover>.ot-tv-end>[data-more]{opacity:1}}.ot-tv[data-coarse] .ot-tv-end>[data-more]{position:static;translate:none;opacity:1}
.ot-tv-grip{display:grid;place-items:center;width:2.2em;height:100%;margin-inline-end:-6px;color:var(--tv-dim);touch-action:none;cursor:grab}.ot-tv[data-coarse]{--tv-tw:24px;--tv-step:18px}
.ot-tv[data-press]{z-index:40}.ot-tv[data-press]::before{content:"";position:fixed;inset:0;z-index:-1}.ot-tv[data-drag],.ot-tv[data-drag] *{cursor:grabbing!important}.ot-tv[data-drag] .ot-tv-row:not([data-into],[data-on]):hover{background:none}.ot-tv[data-drag] .ot-tv-end>[data-more]{visibility:hidden}
@container(max-width:19rem){.ot-tv-date,.ot-tv-bars{display:none}}@container(max-width:14rem){.ot-tv-size,.ot-tv-tag{display:none}}
.ot-tv-row[data-fresh]::after{content:"";position:absolute;inset:0;border-radius:inherit;background:color-mix(in oklab,var(--tv-h) 28%,transparent);opacity:0;pointer-events:none}
@media(prefers-reduced-motion:no-preference){.ot-tv-live .ot-tv-tw svg{transition:rotate .28s var(--tv-spring)}.ot-tv-row[data-move=slide-a]{animation:ot-tv-slide-a .32s cubic-bezier(.2,.9,.25,1)}.ot-tv-row[data-move=slide-b]{animation:ot-tv-slide-b .32s cubic-bezier(.2,.9,.25,1)}.ot-tv-row[data-move=rise]{animation:ot-tv-rise .3s cubic-bezier(.2,.9,.25,1)}.ot-tv-row[data-fresh]::after{animation:ot-tv-lit 1s ease-out}}
@keyframes ot-tv-slide-a{from{translate:0 var(--tv-y,0)}}@keyframes ot-tv-slide-b{from{translate:0 var(--tv-y,0)}}@keyframes ot-tv-rise{from{opacity:0;translate:0 -8px}}@keyframes ot-tv-lit{from{opacity:1}}
@media print{.ot-tv-view{max-height:none!important}}
"#;

const PINS: &str = r#".ot-tv-pins{position:sticky;top:0;z-index:5;height:0}.ot-tv-pinned{background:var(--tv-p);box-shadow:0 1px 0 var(--tv-line),0 .5rem .8rem -.7rem rgb(0 0 0/.35)}.ot-tv-pinned .ot-tv-row{font-weight:600;cursor:pointer}
"#;

const BOX: &str = r#".ot-tv-box{display:flex;flex:none;align-items:center;padding:0 1px;cursor:pointer}.ot-tv-box svg{width:1.2em;height:1.2em;border-radius:.32em;background:var(--tv-p);box-shadow:inset 0 0 0 1.5px color-mix(in oklab,var(--tv-m) 45%,transparent);color:transparent;stroke-width:2}.ot-tv-box:is([data-on=all],[data-on=some]) svg{background:var(--tv-h);box-shadow:none;color:#fff}
@media(prefers-reduced-motion:no-preference){.ot-tv-box svg{transition:background-color .15s,scale .3s var(--tv-spring)}.ot-tv-box:active svg{scale:.82}}@media(forced-colors:active){.ot-tv-box svg{border:1px solid ButtonText;color:Canvas}.ot-tv-box:not([data-on=none]) svg{color:ButtonText}}
"#;

const SPIN: &str = r#".ot-tv-spin{color:var(--tv-dim)}@media(prefers-reduced-motion:no-preference){.ot-tv-spin svg{animation:ot-tv-spin .8s linear infinite}}@keyframes ot-tv-spin{to{rotate:360deg}}
"#;

const PEN: &str = r#".ot-tv-pen{position:relative;display:flex;flex:1 1 auto;align-items:center;min-width:0}.ot-tv-edit{width:100%;min-width:0;height:calc(100% - 4px);margin-inline-start:-.35em;padding:0 .35em;border:0;border-radius:.35em;background:var(--tv-p);box-shadow:0 0 0 1.5px var(--tv-h);cursor:text;outline:0;user-select:text;-webkit-user-select:text}.ot-tv[data-hue=ink] .ot-tv-edit{box-shadow:0 0 0 1.5px #3b82f6}.ot-tv .ot-tv-edit[aria-invalid]{box-shadow:0 0 0 1.5px var(--tv-bad)}.ot-tv[data-coarse] .ot-tv-edit{font-size:16px}
.ot-tv-why{position:absolute;inset-inline-start:-.35em;top:100%;z-index:6;max-width:100%;height:auto!important;padding:.35em .6em;border-radius:.5em;background:color-mix(in oklab,var(--tv-bad) 14%,var(--tv-p));box-shadow:0 0 0 1px color-mix(in oklab,var(--tv-bad) 45%,transparent),0 .6rem 1rem -.5rem rgb(0 0 0/.35);color:var(--tv-bad);font-size:.88em;font-weight:500;line-height:1.35;white-space:normal}.ot-tv-row:has(.ot-tv-why){z-index:6}.ot-tv-view:has(.ot-tv-why){padding-bottom:3em}
@media(prefers-reduced-motion:no-preference){.ot-tv-why{animation:ot-tv-shake .3s ease-out}}@keyframes ot-tv-shake{25%{translate:-3px}50%{translate:3px}75%{translate:-2px}}
"#;

const FAILED: &str = r#".ot-tv-row[data-failed]{color:var(--tv-bad)}.ot-tv-view .ot-tv-row>.ot-tv-again{height:auto;min-height:0;margin-inline-start:auto;padding:.1em .6em;font-size:.88em}
"#;

const DRAG: &str = r#".ot-tv-line{position:absolute;z-index:4;inset-inline:calc(6px + var(--tv-tw)/2 + var(--tv-deep,0)*var(--tv-step)) 6px;height:2px;margin-top:-1px;border-radius:2px;background:var(--tv-drop);pointer-events:none}.ot-tv-line::before{content:"";position:absolute;top:50%;inset-inline-start:-4px;width:8px;height:8px;border:2px solid var(--tv-drop);border-radius:99px;background:var(--tv-p);translate:0 -50%}.ot-tv{--tv-drop:var(--tv-h)}.ot-tv[data-hue=ink]{--tv-drop:#3b82f6}
.ot-tv-row[data-lift]{opacity:.45}.ot-tv[data-drag] .ot-tv-row[data-into]{border-radius:0;background:color-mix(in oklab,var(--tv-drop) 13%,transparent)}.ot-tv[data-drag] .ot-tv-row[data-target]{border-radius:.5em;background:color-mix(in oklab,var(--tv-drop) 24%,transparent);box-shadow:inset 0 0 0 1.5px var(--tv-drop)}
.ot-tv-fly{position:fixed;z-index:70;display:grid;justify-items:start;gap:4px;max-width:17rem;translate:14px 10px;pointer-events:none}.ot-tv-card{position:relative;display:flex;align-items:center;gap:.5em;max-width:100%;padding:.4em .8em .4em .6em;border-radius:.7em;background:var(--tv-p);box-shadow:0 0 0 1px var(--tv-edge),0 1rem 1.8rem -.7rem rgb(0 0 0/.45);font-weight:600}.ot-tv-card svg{width:1.25em;height:1.25em}.ot-tv-fly[data-pile] .ot-tv-card::before{content:"";position:absolute;z-index:-1;inset:4px -4px -4px 4px;border-radius:inherit;background:var(--tv-p);box-shadow:0 0 0 1px var(--tv-edge)}
.ot-tv-to{max-width:100%;padding:.2em .6em;border-radius:.5em;background:#1c1917;color:#fff;font-size:.82em;font-weight:550}.ot-tv-fly[data-no] .ot-tv-to{background:#b91c1c}.ot-tv-fly[data-no] .ot-tv-card{opacity:.75}
@media(prefers-reduced-motion:no-preference){.ot-tv-line{transition:top .12s ease-out,inset-inline-start .12s ease-out}.ot-tv-card{animation:ot-tv-pick .22s var(--tv-spring)}}@keyframes ot-tv-pick{from{scale:.85;opacity:0}}
"#;

const FIND: &str = r#".ot-tv-find{position:relative;display:flex;align-items:center;gap:.5em;height:2.3em;margin:0 0 6px;padding:0 .3em 0 .65em;border-radius:.6em;background:var(--tv-wash);box-shadow:inset 0 0 0 1px var(--tv-line);color:var(--tv-dim)}.ot-tv-find:focus-within{box-shadow:inset 0 0 0 1.5px var(--tv-h),0 0 0 3px var(--tv-tint)}.ot-tv-seek{flex:1 1 auto;align-self:stretch;min-width:0;padding:0;border:0;background:none;outline:0}.ot-tv .ot-tv-seek{color:var(--tv-m)}.ot-tv-seek::placeholder{color:var(--tv-dim);opacity:1}.ot-tv-found{font-size:.85em;font-weight:600;font-variant-numeric:tabular-nums}@media(pointer:coarse){.ot-tv-find{height:2.8em}.ot-tv .ot-tv-seek{font-size:16px}}
"#;

const CHIPS: &str = r#".ot-tv-chips{display:flex;flex-wrap:wrap;gap:.35em;margin:0 0 8px;padding:0 2px}.ot-tv-chip{padding:.2em .7em;border-radius:99px;box-shadow:inset 0 0 0 1px var(--tv-edge);font-size:.88em;font-weight:550;outline:0}.ot-tv-chip:hover{background:var(--tv-wash)}.ot-tv-chip[aria-pressed=true]{background:var(--tv-m);box-shadow:none;color:var(--tv-p)}.ot-tv .ot-tv-chip:focus-visible{box-shadow:0 0 0 2px var(--tv-p),0 0 0 4px var(--tv-h)}@media(pointer:coarse){.ot-tv-chip{padding:.5em .9em}}
"#;

const CRUMBS: &str = r#".ot-tv-crumbs{margin:0 0 6px;padding:0 2px;color:var(--tv-dim)}.ot-tv-crumbs ol{display:flex;flex-wrap:wrap;align-items:center;margin:0;padding:0;list-style:none}.ot-tv-crumbs li{display:flex;align-items:center;min-width:0;max-width:100%}.ot-tv-crumbs li>.ot-tv-i{width:.95em;height:.95em;opacity:.7}.ot-tv-crumb{display:flex;align-items:center;gap:.4em;min-width:0;padding:.2em .4em;border-radius:.4em;font-size:.93em;outline:0}.ot-tv-crumb:hover{background:var(--tv-wash);color:var(--tv-m)}.ot-tv-crumb:focus-visible{box-shadow:0 0 0 2px var(--tv-h)}.ot-tv-crumb[aria-current]{color:var(--tv-m);font-weight:600}.ot-tv-crumb svg{width:1.2em;height:1.2em}
"#;

const FOOT: &str = r#".ot-tv-foot{display:flex;flex-wrap:wrap;align-items:center;gap:.3em .8em;margin-top:6px;padding:.55em .5em .25em;border-top:1px solid var(--tv-line);color:var(--tv-dim);font-size:.88em;font-variant-numeric:tabular-nums}.ot-tv-sum{white-space:pre-wrap}.ot-tv-own{margin-inline-start:auto}
"#;

const TOAST: &str = r#".ot-tv-toast{--tv-p:#292524;--tv-m:#fafaf9;--tv-bad:#fca5a5;position:absolute;z-index:20;bottom:3px;left:50%;display:flex;align-items:center;gap:.6em;width:max-content;max-width:calc(100% - 20px);padding:.4em .4em .4em .8em;border-radius:.85em;background:var(--tv-p);box-shadow:0 0 0 1px rgb(255 255 255/.12),0 1.2rem 2rem -.8rem rgb(0 0 0/.55);color:var(--tv-m);font-weight:550;translate:-50% 0}.ot-tv-toast>.ot-tv-i{color:#a8a29e}.ot-tv .ot-tv-toast .ot-tv-btn{background:rgb(255 255 255/.12);box-shadow:none;color:#fff}.ot-tv-toast .ot-tv-btn:hover{background:rgb(255 255 255/.22)}.ot-tv .ot-tv-toast .ot-tv-btn[data-bad]{background:#b91c1c}.ot-tv .ot-tv-toast .ot-tv-btn:focus-visible{box-shadow:0 0 0 2px #fff}
.ot-tv-ring{stroke-dashoffset:0}@media(prefers-reduced-motion:no-preference){.ot-tv-toast{animation:ot-tv-up .35s var(--tv-spring)}.ot-tv-ring{animation:ot-tv-ring 7s linear forwards}}@keyframes ot-tv-up{from{opacity:0;translate:-50% 14px}}@keyframes ot-tv-ring{to{stroke-dashoffset:47.2}}
"#;

const MENU: &str = r#".ot-tv-veil{position:fixed;inset:0;z-index:58;width:100%;padding:0;border:0;background:none;cursor:default!important}.ot-tv-menu{position:fixed;z-index:59;display:grid;width:14.5rem;max-width:calc(100vw - 1rem);max-height:calc(100dvh - 16px);overflow:auto;padding:5px;border-radius:.85rem;background:var(--tv-p);box-shadow:0 0 0 1px var(--tv-edge),0 1.4rem 2.6rem -.9rem rgb(0 0 0/.45),0 .3rem .8rem -.3rem rgb(0 0 0/.18);font-size:.84rem;transform-origin:0 0}.ot-tv-name{display:none}
.ot-tv-do{display:flex;align-items:center;gap:.65em;width:100%;height:34px;padding:0 .6em;border-radius:.55em;text-align:start;outline:0}.ot-tv-do>.ot-tv-i{color:var(--tv-dim)}.ot-tv-do>.ot-tv-nm{flex:1}.ot-tv-do[data-hot]{background:color-mix(in oklab,var(--tv-m) 9%,transparent)}.ot-tv-do[data-bad],.ot-tv-do[data-bad]>.ot-tv-i{color:var(--tv-bad)}.ot-tv-do[data-bad][data-hot]{background:color-mix(in oklab,var(--tv-bad) 13%,transparent)}.ot-tv-kbd{color:var(--tv-dim);font:inherit;font-size:.86em}.ot-tv-rule{height:1px;margin:5px 4px;background:var(--tv-line)}
@media(prefers-reduced-motion:no-preference){.ot-tv-menu{animation:ot-tv-pop .2s cubic-bezier(.2,.9,.25,1)}}@keyframes ot-tv-pop{from{opacity:0;scale:.95}}
@media(max-width:40rem) and (pointer:coarse){.ot-tv-veil{background:rgb(0 0 0/.35)}.ot-tv-menu{inset:auto 8px max(8px,env(safe-area-inset-bottom)) 8px!important;width:auto;max-width:none;max-height:75dvh;padding:8px;border-radius:1.3rem;font-size:1rem;animation-name:ot-tv-sheet}.ot-tv-do{height:46px}.ot-tv-kbd{display:none}.ot-tv-name{display:block;padding:.5em .7em .6em;font-weight:650}}@keyframes ot-tv-sheet{from{opacity:0;translate:0 40%}}
@media(forced-colors:active){.ot-tv-menu{border:1px solid CanvasText}.ot-tv-do[data-hot]{outline:2px solid Highlight}}
"#;

const PEEK: &str = r#".ot-tv-peek{flex:2 1 16rem;min-width:0;overflow:auto;border-radius:.7rem;background:var(--tv-wash);user-select:text;-webkit-user-select:text}.ot-tv-shown{padding:1em}@media(prefers-reduced-motion:no-preference){.ot-tv-shown{animation:ot-tv-shown .22s ease-out}}@keyframes ot-tv-shown{from{opacity:0;translate:0 5px}}
"#;

const NONE: &str = r#".ot-tv-none{display:grid;justify-items:center;gap:.6em;margin:0;padding:1.8em 1em;color:var(--tv-dim);text-align:center}.ot-tv-none>.ot-tv-i{width:1.8em;height:1.8em;opacity:.6}
"#;

const BAD: &str = r#".ot-tv-bad{display:flex;flex-wrap:wrap;align-items:center;gap:.55em;margin:0;padding:.7em .85em;border-radius:.7em;background:color-mix(in oklab,var(--tv-bad) 10%,transparent);color:var(--tv-bad);font-weight:500}.ot-tv-bad>span:not(.ot-tv-i){flex:1 1 9em}
"#;

const BONES: &str = r#".ot-tv-bones{overflow:hidden;color:color-mix(in oklab,var(--tv-m) 11%,transparent)}.ot-tv-bones svg{display:block;width:260px;max-width:100%;height:auto}@media(prefers-reduced-motion:no-preference){.ot-tv-bones{animation:ot-tv-beat 1.5s ease-in-out infinite}}@keyframes ot-tv-beat{50%{opacity:.5}}
"#;

const CHART: &str = r#".ot-tv-pan{overflow:auto;contain:inline-size;contain-intrinsic-inline-size:min(20rem,70vw);padding:6px 6px 10px;border-radius:.6rem;outline:0;overscroll-behavior-x:contain;scrollbar-width:thin}.ot-tv-pan:focus-visible{outline:2px solid var(--tv-h);outline-offset:-2px}.ot-tv-pan>.ot-tv-list{display:flex;justify-content:center;gap:1.5em;width:max-content;min-width:100%}
.ot-tv-pan .ot-tv-row{flex:none;z-index:1;padding:.5em .8em;border-radius:.8em;background:var(--tv-p);box-shadow:0 0 0 1px var(--tv-edge),0 .5rem 1rem -.8rem rgb(0 0 0/.4);white-space:nowrap}.ot-tv-pan .ot-tv-row[data-root]{font-weight:650;scroll-initial-target:nearest;scroll-snap-align:none center}.ot-tv-pan .ot-tv-row:has(>.ot-tv-more){display:grid;grid-template-columns:auto auto 1fr;gap:0 .6em;padding:.5em .8em}.ot-tv-pan .ot-tv-row>.ot-tv-more{grid-column:2/-1;padding:0}.ot-tv-pan .ot-tv-row:not(:has(>:is(.ot-tv-face,.ot-tv-ic)))>.ot-tv-more{grid-column:1/-1}.ot-tv-pan .ot-tv-row:has(>.ot-tv-more)>:is(.ot-tv-face,.ot-tv-ic){grid-row:1/3}.ot-tv-pan .ot-tv-row:has(>.ot-tv-more)>.ot-tv-face{width:2.6em;height:2.6em}.ot-tv-pan .ot-tv-row[data-now]{background:color-mix(in oklab,var(--tv-h) 15%,var(--tv-p));box-shadow:0 0 0 1.5px var(--tv-h)}
.ot-tv-less{-webkit-appearance:none;appearance:none;position:relative;z-index:2;display:grid;flex:none;place-items:center;min-width:1.5em;height:1.5em;margin:0;padding:0 .35em;border-radius:99px;background:var(--tv-p);box-shadow:0 0 0 1px var(--tv-edge);color:var(--tv-dim)!important;font-size:.76em!important;font-weight:700!important;line-height:1;cursor:pointer;outline:0}.ot-tv-less::before{content:attr(data-count)}.ot-tv-less:checked::before{content:"\2212"}.ot-tv-less:hover{color:var(--tv-m)!important;box-shadow:0 0 0 1.5px var(--tv-h)}.ot-tv-less:focus-visible{box-shadow:0 0 0 2px var(--tv-p),0 0 0 4px var(--tv-h)}.ot-tv-less:not(:checked)~.ot-tv-kids{display:none}@media(pointer:coarse){.ot-tv-less{min-width:2.2em;height:2.2em}}
.ot-tv-pan>.ot-tv-list{container-type:normal}.ot-tv-pan .ot-tv-li{position:relative;display:flex;align-items:center}.ot-tv-pan .ot-tv-kids{position:relative;display:flex;margin:0;padding:0;border:0}.ot-tv-pan .ot-tv-kids>.ot-tv-li::before,.ot-tv-pan .ot-tv-kids>.ot-tv-li::after,.ot-tv-pan .ot-tv-kids::before{content:"";position:absolute;border:0 solid var(--tv-ink,var(--tv-edge))}
@media(prefers-reduced-motion:no-preference){.ot-tv-pan .ot-tv-kids{animation:ot-tv-grow .32s cubic-bezier(.2,.9,.25,1)}.ot-tv-less{transition:box-shadow .15s,scale .3s var(--tv-spring)}.ot-tv-less:active{scale:.85}}@keyframes ot-tv-grow{from{opacity:0;scale:.96}}
"#;

const DOWN: &str = r#".ot-tv:is([data-lay=org]:not([data-vertical]),[data-lay=mind][data-vertical],[data-lay=family]){.ot-tv-pan .ot-tv-li{flex-direction:column}.ot-tv-less{margin:-.75em 0}.ot-tv-kids{justify-content:center;padding-top:1.5em}.ot-tv-kids::before{top:-.2em;left:50%;height:1.7em;border-left-width:1.5px}.ot-tv-kids>.ot-tv-li{padding:1em .45em 0}.ot-tv-kids>.ot-tv-li::before{top:0;left:0;right:0;border-top-width:1.5px}.ot-tv-kids>.ot-tv-li:first-child::before{left:50%}.ot-tv-kids>.ot-tv-li:last-child::before{right:50%}.ot-tv-kids>.ot-tv-li:only-child::before{display:none}.ot-tv-kids>.ot-tv-li::after{top:0;left:50%;height:1em;border-left-width:1.5px}}
"#;

const ACROSS: &str = r#".ot-tv:is([data-lay=org][data-vertical],[data-lay=mind]:not([data-vertical])){.ot-tv-less{margin:0 -.75em}.ot-tv-kids{flex-direction:column;padding-inline-start:1.7em}.ot-tv-kids::before{inset-inline-start:0;top:50%;width:1.7em;border-top-width:1.5px}.ot-tv-kids>.ot-tv-li{padding:.28em 0;padding-inline-start:1.1em}.ot-tv-kids>.ot-tv-li::before{inset-inline-start:0;top:0;bottom:0;border-inline-start-width:1.5px}.ot-tv-kids>.ot-tv-li:first-child::before{top:50%}.ot-tv-kids>.ot-tv-li:last-child::before{bottom:50%}.ot-tv-kids>.ot-tv-li:only-child::before{display:none}.ot-tv-kids>.ot-tv-li::after{inset-inline-start:0;top:50%;width:1.1em;border-top-width:1.5px}
.ot-tv-kids[data-left],.ot-tv-kids[data-left] .ot-tv-li{direction:rtl}.ot-tv-kids[data-left] .ot-tv-row{direction:ltr}.ot-tv-li[data-heart]>.ot-tv-less{display:none}.ot-tv-li[data-heart]>.ot-tv-less~.ot-tv-kids{display:flex}.ot-tv-li[data-heart]>.ot-tv-kids[data-left]{order:-1}.ot-tv-li[data-heart]>.ot-tv-kids::before{inset-inline-start:-.1em;width:1.8em}}
"#;

const MIND: &str = r#".ot-tv[data-lay=mind]{.ot-tv-li[data-hue]{--tv-ink:color-mix(in oklab,var(--tv-h) 70%,var(--tv-p))}.ot-tv-li[data-hue] .ot-tv-row{background:color-mix(in oklab,var(--tv-h) 11%,var(--tv-p));box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--tv-h) 38%,transparent)}.ot-tv-row[data-root]{padding:.7em 1.1em;border-radius:99px;background:var(--tv-m);box-shadow:none;color:var(--tv-p);font-size:1.08em}.ot-tv-kids .ot-tv-row{border-radius:99px;padding:.35em .85em}}
"#;

const LAYS: [(&str, &str); 7] = [
    ("lines", ".ot-tv[data-lay=lines]{--tv-row:1.55em;font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:calc(var(--tv-f)*.95);.ot-tv-kids{margin:0;padding:0;border:0}.ot-tv-trunk{align-self:stretch;margin-inline-end:-.45em;color:color-mix(in oklab,var(--tv-m) 38%,transparent);line-height:1.55;white-space:pre}.ot-tv-row{border-radius:.3em}}"),
    ("cards", ".ot-tv[data-lay=cards]{container-type:inline-size;contain-intrinsic-inline-size:min(20rem,70vw)}.ot-tv[data-lay=cards]>.ot-tv-list{container-type:normal;display:grid;grid-template-columns:repeat(auto-fill,minmax(min(15rem,100%),1fr));align-items:start;gap:.8em;>.ot-tv-li{padding:.55em;border-radius:1rem;background:var(--tv-p);box-shadow:0 0 0 1px var(--tv-line),0 1rem 1.8rem -1.6rem rgb(0 0 0/.45)}>.ot-tv-li>.ot-tv-fold>summary,>.ot-tv-li>.ot-tv-row{font-weight:650}}"),
    ("menu", ".ot-tv[data-lay=menu]{--tv-row:34px;.ot-tv-row{padding-inline:.7em}.ot-tv-row>.ot-tv-tw:not([data-arrow]){display:none}summary.ot-tv-row>.ot-tv-tw{order:9;margin-inline-start:auto}.ot-tv-end+.ot-tv-tw{margin:0}.ot-tv-kids{margin-inline-start:.95em;padding-inline-start:.55em}.ot-tv-list a.ot-tv-row:not([data-now]){color:var(--tv-dim)}.ot-tv-list a.ot-tv-row:not([data-now]):hover{color:var(--tv-m)}.ot-tv-row[data-now]::before{content:\"\";position:absolute;inset-block:.45em;inset-inline-start:0;width:3px;border-radius:3px;background:var(--tv-h)}.ot-tv-kids>.ot-tv-li>.ot-tv-row[data-now]::before{inset-inline-start:calc(-.55em - 2px)}.ot-tv-row[data-heading]{margin-top:.5em;padding-inline:.85em;font-size:.82em;letter-spacing:.02em;color:var(--tv-m)}}@media(pointer:coarse){.ot-tv[data-lay=menu]{--tv-row:42px}}"),
    ("json", ".ot-tv[data-lay=json]{--tv-row:1.75em;font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:calc(var(--tv-f)*.93)}.ot-tv-live[data-lay=json]{--tv-row:26px}.ot-tv[data-lay=json] .ot-tv-count{padding:0 .4em;font-weight:500}"),
    ("diff", ".ot-tv[data-lay=diff] .ot-tv-end{gap:.7em}"),
    ("steps", ".ot-tv[data-lay=steps]{.ot-tv-list,.ot-tv-kids{counter-reset:tv}.ot-tv-li{counter-increment:tv}.ot-tv-list>.ot-tv-li{position:relative;padding-bottom:.7em}.ot-tv-list>.ot-tv-li:not(:last-child)::before{content:\"\";position:absolute;top:1.2em;bottom:-.6em;inset-inline-start:calc(6px + .85em);width:2px;margin-inline-start:-1px;background:var(--tv-line)}.ot-tv-list>.ot-tv-li[data-done]:not(:last-child)::before{background:var(--tv-h)}.ot-tv-row>.ot-tv-tw:not([data-arrow]){display:none}.ot-tv-row>.ot-tv-tw{position:absolute;inset-inline-end:6px;top:.8em}.ot-tv-num{position:relative;display:grid;flex:none;place-items:center;width:1.7em;height:1.7em;border-radius:99px;background:color-mix(in oklab,var(--tv-m) 8%,var(--tv-p));box-shadow:0 0 0 1px var(--tv-edge);font-weight:650}.ot-tv-num:not([data-done])::before{content:counter(tv);font-size:.82em;font-variant-numeric:tabular-nums}.ot-tv-num[data-done]{background:var(--tv-h);box-shadow:none;color:#fff}.ot-tv-row[data-now]{background:none}.ot-tv-row[data-now]>.ot-tv-num{background:var(--tv-p);box-shadow:0 0 0 2px var(--tv-h),0 0 0 5px var(--tv-tint)}.ot-tv-list>.ot-tv-li>.ot-tv-row,.ot-tv-list>.ot-tv-li>.ot-tv-fold>.ot-tv-row{font-weight:600}.ot-tv-row>.ot-tv-more{padding-inline-start:2.35em!important;margin-top:-.2em}.ot-tv-kids{margin-inline-start:calc(6px + 1.9em);padding:0;border:0}.ot-tv-kids .ot-tv-num{width:1.15em;height:1.15em;font-size:.85em}.ot-tv-kids .ot-tv-num:not([data-done])::before{content:none}}"),
    ("outline", ".ot-tv[data-lay=outline]{.ot-tv-list,.ot-tv-kids{counter-reset:tv}.ot-tv-li{counter-increment:tv}.ot-tv-num{flex:none;min-width:1.6em;color:var(--tv-dim);font-variant-numeric:tabular-nums;font-weight:500}.ot-tv-num::before{content:counters(tv,\".\")}.ot-tv-kids{border-color:transparent}}"),
];

const PAINTS: [(&str, &str); 9] = [
    ("outline", ".ot-tv[data-paint=outline]{border:1px solid var(--tv-line);background:var(--tv-p);box-shadow:0 1px 2px rgb(0 0 0/.04),0 1rem 2rem -1.8rem rgb(0 0 0/.25)}"),
    ("dashed", ".ot-tv[data-paint=dashed]{border:1.5px dashed var(--tv-edge)}"),
    ("soft", ".ot-tv[data-paint=soft]{background:color-mix(in oklab,var(--tv-h) 7%,var(--tv-p))}"),
    ("solid", ".ot-tv[data-paint=solid]{background:linear-gradient(180deg,color-mix(in oklab,var(--tv-h) 34%,#1c1917),color-mix(in oklab,var(--tv-h) 24%,#100e0d));box-shadow:inset 0 1px 0 rgb(255 255 255/.14),0 1rem 2rem -1.4rem rgb(0 0 0/.6)}"),
    ("glass", ".ot-tv[data-paint=glass]{border:1px solid color-mix(in oklab,var(--tv-m) 13%,transparent);background:color-mix(in oklab,var(--tv-p) 62%,transparent);box-shadow:inset 0 1px 0 rgb(255 255 255/.4),0 1.2rem 2.4rem -1.6rem rgb(0 0 0/.4)}.ot-tv[data-paint=glass]::after{content:\"\";position:absolute;inset:0;z-index:-1;border-radius:inherit;backdrop-filter:blur(16px) saturate(1.7)}"),
    ("gradient", ".ot-tv[data-paint=gradient]{border:1px solid var(--tv-line);background:linear-gradient(165deg,color-mix(in oklab,var(--tv-h) 20%,var(--tv-p)),var(--tv-p) 55%);box-shadow:0 1rem 2rem -1.8rem var(--tv-h)}"),
    ("glow", ".ot-tv[data-paint=glow]{border:1px solid color-mix(in oklab,var(--tv-h) 45%,transparent);background:var(--tv-p);box-shadow:0 0 2.4rem -.6rem color-mix(in oklab,var(--tv-h) 60%,transparent)}"),
    ("raised", ".ot-tv[data-paint=raised]{border:1px solid var(--tv-line);background:var(--tv-p);box-shadow:inset 0 -3px 0 color-mix(in oklab,var(--tv-m) 9%,transparent),0 .5rem 1rem -.7rem rgb(0 0 0/.3)}"),
    ("shadow", ".ot-tv[data-paint=shadow]{background:var(--tv-p);box-shadow:0 0 0 1px var(--tv-line),0 .3rem .7rem -.3rem rgb(0 0 0/.12),0 1.8rem 3rem -1.6rem rgb(0 0 0/.35)}"),
];

const SKINS: [(&str, &str); 9] = [
    ("neon", ".ot-tv[data-skin=neon]{border:1px solid color-mix(in oklab,var(--tv-h) 75%,transparent);background:color-mix(in oklab,var(--tv-h) 7%,#0c0a12);box-shadow:0 0 2rem -.4rem color-mix(in oklab,var(--tv-h) 60%,transparent),inset 0 0 1.6rem -.6rem color-mix(in oklab,var(--tv-h) 50%,transparent)}.ot-tv[data-skin=neon][data-hue=ink]{--tv-h:#d946ef}"),
    ("aurora", ".ot-tv[data-skin=aurora]{border:1px solid var(--tv-line);--tv-sky:var(--tv-h);background:radial-gradient(70% 90% at 8% 0,color-mix(in oklab,var(--tv-sky) 24%,transparent),transparent 70%),radial-gradient(60% 80% at 95% 10%,rgb(99 102 241/.2),transparent 70%),radial-gradient(70% 70% at 60% 110%,rgb(45 212 191/.2),transparent 70%),var(--tv-p)}.ot-tv[data-skin=aurora][data-hue=ink]{--tv-sky:#d946ef}"),
    ("clay", ".ot-tv[data-skin=clay]{border-radius:1.6rem;padding:14px;background:color-mix(in oklab,var(--tv-h) 13%,var(--tv-p));box-shadow:inset 0 .3rem .5rem rgb(255 255 255/.28),inset 0 -.45rem .8rem color-mix(in oklab,var(--tv-h) 18%,transparent),0 1.1rem 1.8rem -.9rem color-mix(in oklab,var(--tv-h) 45%,rgb(0 0 0/.3))}"),
    ("crystal", ".ot-tv[data-skin=crystal]{border:1px solid color-mix(in oklab,var(--tv-h) 26%,transparent);background:linear-gradient(165deg,color-mix(in oklab,var(--tv-h) 3%,var(--tv-p)),color-mix(in oklab,var(--tv-h) 15%,var(--tv-p)));box-shadow:inset 0 1px 0 rgb(255 255 255/.5),0 1rem 2rem -1.2rem var(--tv-h)}"),
    ("holo", ".ot-tv[data-skin=holo]{border:1.5px solid transparent;background:linear-gradient(115deg,rgb(103 232 249/.13),rgb(240 171 252/.15) 50%,rgb(252 211 77/.13)) padding-box,linear-gradient(var(--tv-p),var(--tv-p)) padding-box,linear-gradient(115deg,#22d3ee,#818cf8,#e879f9,#fb7185,#fbbf24) border-box}"),
    ("terminal", ".ot-tv[data-skin=terminal]{border:1px solid #14532d;border-radius:.5rem;background:repeating-linear-gradient(rgb(52 211 153/.05) 0 1px,#0000 1px 3px),#07130c;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}.ot-tv[data-skin=terminal][data-hue=ink]{--tv-h:#10b981}"),
    ("sketch", ".ot-tv[data-skin=sketch]{border:2px solid color-mix(in oklab,var(--tv-h) 60%,var(--tv-m));border-radius:2.2rem .8rem 1.9rem 1rem/1rem 2rem .9rem 2.1rem;padding:14px;background:var(--tv-p);box-shadow:.25rem .3rem 0 -1px color-mix(in oklab,var(--tv-h) 45%,var(--tv-m))}"),
    ("metal", ".ot-tv[data-skin=metal]{border:1px solid #a8a29e;background:repeating-linear-gradient(92deg,rgb(255 255 255/.16) 0 1px,rgb(0 0 0/.03) 1px 2px,#0000 2px 4px),linear-gradient(125deg,#fafaf9,#d6d3d1 30%,#f0eeec 48%,#cfcbc7 72%,#e7e5e4);box-shadow:inset 0 1px 0 #fff,0 .8rem 1.5rem -1rem rgb(0 0 0/.5)}"),
    ("paper", ".ot-tv[data-skin=paper]{border-radius:.35rem;background:linear-gradient(#fdfaf3,#faf5e8);box-shadow:0 1px 1px rgb(0 0 0/.14),0 .7rem 1.1rem -.8rem rgb(60 40 10/.55),0 3px 0 -1px #f5efdf,0 4px 0 -1px rgb(120 90 40/.22)}"),
];

const INKS: [(&str, [&str; 6]); 5] = [
    ("paint=solid", ["#1c1917", "#fafaf9", "#34d399", "#fca5a5", "#fcd34d", "#7dd3fc"]),
    ("skin=neon", ["#0c0a12", "#fafaf9", "#34d399", "#fca5a5", "#fcd34d", "#7dd3fc"]),
    ("skin=terminal", ["#07130c", "#d1fae5", "#34d399", "#fca5a5", "#fcd34d", "#7dd3fc"]),
    ("skin=metal", ["#e7e5e4", "#1c1917", "#065f46", "#991b1b", "#713f12", "#075985"]),
    ("skin=paper", ["#fdfaf3", "#292524", "#047857", "#b91c1c", "#854d0e", "#0369a1"]),
];

const BLOCKS:[(&[&str], &str); 31] = [
    (&["ot-tv"], CORE),
    (&["ot-tv-fold", "ot-tv-list"], FOLD),
    (&["ot-tv-ic"], ICON),
    (&["ot-tv-face"], FACE),
    (&["ot-tv-end", "ot-tv-count", "ot-tv-badge", "ot-tv-put"], TAIL),
    (&["ot-tv-git"], GIT),
    (&["ot-tv-hit"], HIT),
    (&["ot-tv-v", "ot-tv-dim"], VALUE),
    (&["ot-tv-more"], MORE),
    (&["ot-tv-head"], HEAD),
    (&["ot-tv-tool"], TOOL),
    (&["ot-tv-btn", "ot-tv-again"], BTN),
    (&["ot-tv-live"], LIVE),
    (&["ot-tv-pins"], PINS),
    (&["ot-tv-box"], BOX),
    (&["ot-tv-spin"], SPIN),
    (&["ot-tv-pen"], PEN),
    (&["ot-tv-again"], FAILED),
    (&["ot-tv-line", "ot-tv-fly"], DRAG),
    (&["ot-tv-find"], FIND),
    (&["ot-tv-chips"], CHIPS),
    (&["ot-tv-crumbs"], CRUMBS),
    (&["ot-tv-foot"], FOOT),
    (&["ot-tv-toast"], TOAST),
    (&["ot-tv-menu"], MENU),
    (&["ot-tv-peek"], PEEK),
    (&["ot-tv-none"], NONE),
    (&["ot-tv-bad"], BAD),
    (&["ot-tv-bones"], BONES),
    (&["ot-tv-pan"], CHART),
    (&["lay-mind"], MIND),
];

fn collect<N>(root: &Part<N>, found: &mut Vec<String>) {
    for (name, value) in &root.attrs {
        match *name {
            "class" => found.extend(value.split_whitespace().filter(|word| word.starts_with("ot-tv")).map(String::from)),
            "data-lay" | "data-paint" | "data-skin" | "data-hue" => found.push(format!("{}-{value}", name.trim_start_matches("data-"))),
            "data-striped" => found.push("striped".into()),
            _ => {}
        }
    }
    for kid in &root.kids {
        if let Kid::Part(inner) = kid {
            collect(inner, found);
        }
    }
}

pub(crate) fn sheet(found: &[String]) -> String {
    let has = |name: &str| found.iter().any(|word| word == name);
    let mut css = String::new();
    for (names, block) in BLOCKS {
        if names.iter().any(|name| has(name)) {
            css.push_str(block);
        }
    }
    if has("ot-tv-pan") {
        css.push_str(DOWN);
        css.push_str(ACROSS);
    }
    if has("striped") {
        css.push_str(".ot-tv[data-striped] :is(.ot-tv-tree,.ot-tv-list){background:repeating-linear-gradient(#0000 0 var(--tv-row),color-mix(in oklab,var(--tv-m) 4%,transparent) var(--tv-row) calc(var(--tv-row)*2))}");
    }
    for (kind, list) in [("lay", &LAYS[..]), ("paint", &PAINTS[..]), ("skin", &SKINS[..])] {
        for (name, block) in list {
            if has(&format!("{kind}-{name}")) {
                css.push_str(block);
            }
        }
    }
    for (name, inks) in INKS.iter().filter(|(name, _)| has(&name.replace('=', "-"))) {
        let vars: String = ["p", "m", "good", "bad", "warn", "info"].iter().zip(inks).map(|(var, ink)| format!("--tv-{var}:{ink}!important;")).collect();
        css.push_str(&format!(".ot-tv[data-{name}]{{{vars}}}"));
    }
    for name in found.iter().filter_map(|word| word.strip_prefix("hue-")) {
        css.push_str(&format!("[data-hue={name}]:is(.ot-tv,.ot-tv *){{--tv-h:{}}}", hex(name)));
    }
    layered(&css)
}

pub fn dress<N>(root: Part<N>) -> Part<N> {
    let mut found = Vec::new();
    collect(&root, &mut found);
    found.sort_unstable();
    found.dedup();
    let css = sheet(&found);
    root.add(part("style", "").say(css))
}
