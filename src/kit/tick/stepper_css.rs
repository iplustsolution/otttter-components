use super::badge_css::layered;
use crate::kit::many_css::hex;

pub const ROOT: &str = "ot-wz w-full min-w-0 [--wz-p:#fff] [--wz-m:#1c1917] [--wz-gleam:rgb(255_255_255/0.8)] [--wz-far:rgb(28_25_23/0.22)] dark:[--wz-p:#1c1917] dark:[--wz-m:#fafaf9] dark:[--wz-gleam:rgb(255_255_255/0.06)] dark:[--wz-far:#000]";

const NARROW: &str = "34rem";
const DONE: &str = ":is([data-state=done],[data-seek]:has(~.ot-wz-step>.ot-wz-hit[aria-current]))";
const HERE: &str = ":is([data-now],[data-state=now],[data-seek]:has(>.ot-wz-hit[aria-current]):not(:has(~.ot-wz-step>.ot-wz-hit[aria-current])))";
const FULL: &str = ":is([data-state=done],[data-state=now],[data-state=error],[data-state=warning],[data-state=loading],[data-seek]:has(>.ot-wz-hit[aria-current],~.ot-wz-step>.ot-wz-hit[aria-current]))";

const CORE: &str = r#".ot-wz{--wz-spring:linear(0,.34 8%,.86 19%,1.05 29%,1.07 36%,1.015 52%,.995 68%,1);--wz-ease:cubic-bezier(.22,1,.36,1);--wz-f:.875rem;--wz-b:2rem;--wz-t:2px;--wz-r:99px;--wz-h:var(--wz-m);--wz-on:var(--wz-p);position:relative;container-type:inline-size;contain-intrinsic-inline-size:min(22rem,70vw);color:var(--wz-m);font-size:var(--wz-f);line-height:1.45;text-align:start}
.ot-wz,.ot-wz-step{--wz-fill:color-mix(in oklab,var(--wz-h) 90%,#000);--wz-deep:color-mix(in oklab,var(--wz-h) 62%,var(--wz-m));--wz-tint:color-mix(in oklab,var(--wz-h) 15%,transparent)}
.ot-wz{--wz-dim:color-mix(in oklab,var(--wz-m) 68%,transparent);--wz-line:color-mix(in oklab,var(--wz-m) 12%,transparent);--wz-edge:color-mix(in oklab,var(--wz-m) 24%,transparent);--wz-wash:color-mix(in oklab,var(--wz-m) 5%,transparent)}
.ot-wz .ot-wz-step[data-state=error]{--wz-h:#dc2626;--wz-on:#fff}.ot-wz .ot-wz-step[data-state=warning]{--wz-h:#d97706;--wz-on:#fff}
.ot-wz[data-size=xs]{--wz-f:.75rem;--wz-b:1.5rem}.ot-wz[data-size=sm]{--wz-f:.8125rem;--wz-b:1.75rem}.ot-wz[data-size=lg]{--wz-f:1rem;--wz-b:2.5rem;--wz-t:3px}.ot-wz[data-size=xl]{--wz-f:1.125rem;--wz-b:3rem;--wz-t:3px}
.ot-wz[data-round=none]{--wz-r:0px}.ot-wz[data-round=sm]{--wz-r:calc(var(--wz-b)*.14)}.ot-wz[data-round=md]{--wz-r:calc(var(--wz-b)*.22)}.ot-wz[data-round=lg]{--wz-r:calc(var(--wz-b)*.3)}.ot-wz[data-round=xl]{--wz-r:calc(var(--wz-b)*.38)}
.ot-wz[data-dots]{--wz-b:.75rem}.ot-wz[data-dots][data-size=xs]{--wz-b:.5rem}.ot-wz[data-dots][data-size=sm]{--wz-b:.625rem}.ot-wz[data-dots][data-size=lg]{--wz-b:.875rem}.ot-wz[data-dots][data-size=xl]{--wz-b:1rem}
.ot-wz :where(.ot-wz-list,.ot-wz-subs){margin:0;padding:0;list-style:none}.ot-wz :where(.ot-wz-head,.ot-wz-text,.ot-wz-facts,.ot-wz-here,.ot-wz-why){margin:0}
.ot-wz-list{display:flex;align-items:flex-start;min-width:0}
.ot-wz-step{position:relative;display:flex;flex:1 1 0;flex-direction:column;align-items:center;min-width:0;text-align:center}
.ot-wz-hit{display:flex;flex-direction:column;align-items:center;width:100%;min-width:0;border-radius:.75em;color:inherit;font:inherit;text-align:inherit;text-decoration:none;outline:0;-webkit-tap-highlight-color:transparent}
.ot-wz-mark{position:relative;z-index:1;display:inline-grid;flex:none;place-items:center;width:var(--wz-b);height:var(--wz-b);border-radius:var(--wz-r);background:var(--wz-p);box-shadow:inset 0 0 0 1.5px var(--wz-edge);color:var(--wz-dim)}
.ot-wz-mark:has(.ot-wz-dial){border-radius:99px}.ot-wz-i{grid-area:1/1;display:grid;place-items:center;font-size:calc(var(--wz-b)*.42);font-weight:650;font-variant-numeric:tabular-nums;line-height:1}.ot-wz-i svg{width:1.3em;height:1.3em}.ot-wz-late{display:none}
.ot-wz-step%FULL .ot-wz-mark{background:linear-gradient(180deg,color-mix(in oklab,var(--wz-fill) 84%,#fff),var(--wz-fill));box-shadow:inset 0 1px 0 rgb(255 255 255/.28),0 1px 2px rgb(0 0 0/.16),0 .5em .9em -.55em var(--wz-h);color:var(--wz-on)}
.ot-wz-step%HERE .ot-wz-mark{box-shadow:inset 0 1px 0 rgb(255 255 255/.28),0 1px 2px rgb(0 0 0/.16),0 0 0 4px var(--wz-tint)}
.ot-wz-step[data-state=skipped] .ot-wz-mark{outline:1.5px dashed var(--wz-edge);outline-offset:-1.5px;box-shadow:none}
.ot-wz-step[data-seek]%DONE .ot-wz-i{display:none}.ot-wz-step[data-seek]%DONE .ot-wz-late{display:grid}
.ot-wz-dial{position:absolute;inset:-5px;color:var(--wz-h);pointer-events:none}.ot-wz-dial svg{display:block;width:100%;height:100%;rotate:-90deg}.ot-wz-dial circle{stroke-width:3;stroke-linecap:round}.ot-wz-dial .ot-wz-rest{color:var(--wz-line)}
.ot-wz-line{position:absolute;inset-block-start:calc((var(--wz-b) - var(--wz-t))/2);inset-inline:calc(50% + var(--wz-b)/2 + .5em) calc(-50% + var(--wz-b)/2 + .5em);height:var(--wz-t);border-radius:99px;background:var(--wz-line)}
.ot-wz-line::after{content:"";position:absolute;inset:0;border-radius:inherit;background:var(--wz-fill);transform:scaleX(var(--wz-go,0));transform-origin:left}.ot-wz-line:dir(rtl)::after{transform-origin:right}
.ot-wz-line[data-thin]{opacity:.45}
.ot-wz-words{display:block;width:100%;min-width:0;margin-top:.75em;padding-inline:.4em}.ot-wz-name{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:center;gap:.1em .5em}.ot-wz-title{min-width:0;color:var(--wz-dim);font-weight:600;letter-spacing:-.005em;overflow-wrap:anywhere}
.ot-wz-step%FULL .ot-wz-title,.ot-wz-ring .ot-wz-title{color:var(--wz-m)}.ot-wz-step:is([data-state=error],[data-state=warning]) .ot-wz-title{color:var(--wz-deep)}
.ot-wz-text,.ot-wz-time{display:block;color:var(--wz-dim);font-size:.93em;overflow-wrap:anywhere}.ot-wz-text[data-bad]{color:var(--wz-deep);font-weight:500}.ot-wz-time{font-variant-numeric:tabular-nums}.ot-wz-mute{color:var(--wz-dim);font-size:.86em;font-weight:400}
.ot-wz-badge{padding:.08em .55em;border-radius:99px;background:var(--wz-tint);color:var(--wz-deep);font-size:.8em;font-weight:650;line-height:1.5}
.ot-wz-bits{display:inline-flex;align-items:center;gap:.5em;margin-top:.35em;color:var(--wz-dim)}.ot-wz-bits>span{display:flex;gap:3px}.ot-wz-bits i{display:block;width:.85em;height:3px;border-radius:9px;background:var(--wz-line)}.ot-wz-bits i[data-on]{background:var(--wz-fill)}.ot-wz-bits small{font-size:.8em;font-variant-numeric:tabular-nums}
.ot-wz-step[data-off]>.ot-wz-hit{opacity:.5}.ot-wz-sr{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
.ot-wz :is(button,a).ot-wz-hit{cursor:pointer}.ot-wz button.ot-wz-hit[aria-disabled]{cursor:not-allowed}.ot-wz .ot-wz-hit:focus-visible{outline:2px solid var(--wz-h);outline-offset:4px}
.ot-wz :is(button,a).ot-wz-hit:not([aria-disabled]):hover .ot-wz-title{color:var(--wz-m);text-decoration:underline;text-decoration-color:var(--wz-edge);text-underline-offset:.25em}
.ot-wz-step:not(%FULL) :is(button,a).ot-wz-hit:not([aria-disabled]):hover .ot-wz-mark{box-shadow:inset 0 0 0 1.5px var(--wz-h),0 0 0 4px var(--wz-tint);color:var(--wz-deep)}
.ot-wz-here{display:none}.ot-wz-ring{display:none}.ot-wz-room{min-width:0}.ot-wz-list~.ot-wz-room:has(>:not(.ot-wz-sr)){margin-top:1.5em}
.ot-wz-panel,.ot-wz-end{min-width:0;outline:0}.ot-wz-panel[hidden]{display:none}
.ot-wz-why{display:flex;align-items:flex-start;gap:.5em;margin-top:1em;padding:.65em .85em;border-radius:.7em;background:color-mix(in oklab,#dc2626 9%,transparent);color:color-mix(in oklab,#dc2626 68%,var(--wz-m));font-weight:500}.ot-wz-why svg{flex:none;width:1.15em;height:1.15em;margin-top:.15em}
@media(forced-colors:active){.ot-wz-mark{border:1px solid CanvasText}.ot-wz-step%FULL .ot-wz-mark{background:Highlight;color:HighlightText;forced-color-adjust:none}.ot-wz-line{background:GrayText}.ot-wz-line::after{background:Highlight}}
@media print{.ot-wz *{animation:none!important}.ot-wz-mark,.ot-wz-line,.ot-wz-line::after{print-color-adjust:exact}.ot-wz-nav{display:none}}
@keyframes ot-wz-pop{from{opacity:0;scale:.4}}@keyframes ot-wz-draw{from{stroke-dasharray:1;stroke-dashoffset:1}to{stroke-dasharray:1;stroke-dashoffset:0}}@keyframes ot-wz-halo{to{opacity:0;scale:1.75}}@keyframes ot-wz-turn{to{rotate:360deg}}@keyframes ot-wz-rise{from{opacity:0;translate:0 .4em}}@keyframes ot-wz-odd{20%,60%{translate:-5px 0}40%,80%{translate:5px 0}}@keyframes ot-wz-even{20%,60%{translate:-5px 0}40%,80%{translate:5px 0}}
@media(prefers-reduced-motion:no-preference){.ot-wz-mark{transition:background-color .3s,box-shadow .35s var(--wz-ease),color .2s,scale .4s var(--wz-spring)}.ot-wz-title{transition:color .3s}.ot-wz-line::after{transition:transform .6s var(--wz-ease)}.ot-wz-dial .ot-wz-gone{transition:stroke-dasharray .6s var(--wz-ease)}.ot-wz-bits i{transition:background-color .3s}
.ot-wz-i{animation:ot-wz-pop .4s var(--wz-spring)}.ot-wz-step[data-state=done] .ot-wz-i path{animation:ot-wz-draw .4s .08s cubic-bezier(.5,.1,.2,1) backwards}.ot-wz-step[data-state=loading] .ot-wz-i svg{animation:ot-wz-turn .85s linear infinite}
.ot-wz-step%HERE:not([data-state=error],[data-state=warning]) .ot-wz-mark::after{content:"";position:absolute;inset:0;z-index:-1;border-radius:inherit;border:2px solid var(--wz-h);opacity:.5;animation:ot-wz-halo 1.8s ease-out 2 forwards}.ot-wz[data-pulse] .ot-wz-step%HERE .ot-wz-mark::after{animation-iteration-count:infinite}
.ot-wz button.ot-wz-hit:not([aria-disabled]):active .ot-wz-mark{scale:.92}.ot-wz-why{animation:ot-wz-rise .24s var(--wz-ease)}}
@media(prefers-reduced-motion:reduce){.ot-wz-step[data-state=loading] .ot-wz-i svg{opacity:.7}}
"#;

const TALL: &str = r#"& .ot-wz-list{flex-direction:column;align-items:stretch}& .ot-wz-step{display:block;flex:none;padding-bottom:1.75em;text-align:start}& .ot-wz-step:last-child{padding-bottom:0}
& .ot-wz-hit{display:grid;grid-template-columns:auto minmax(0,1fr);align-items:start;gap:0 1em;text-align:start}& .ot-wz-mark{margin-top:max(0px,calc((1.45em - var(--wz-b))/2))}
& .ot-wz-step .ot-wz-words{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:0 1em;width:auto;margin:0;padding:max(0px,calc((var(--wz-b) - 1.45em)/2)) 0 0}& .ot-wz-name{justify-content:flex-start}& .ot-wz-text{display:block;grid-column:1/-1;margin-top:.1em}& .ot-wz-bits{grid-column:1/-1;justify-self:start}
& .ot-wz-line{inset-block:calc(max(var(--wz-b),1.45em) + .4em) .4em;inset-inline:calc((var(--wz-b) - var(--wz-t))/2) auto;position:absolute;width:var(--wz-t);min-width:0;height:auto}& .ot-wz-line::after{transform:scaleY(var(--wz-go,0));transform-origin:top}
"#;

const VERTICAL: &str = r#".ot-wz-step>:is(.ot-wz-panel,.ot-wz-nav,.ot-wz-why,.ot-wz-subs){margin-inline-start:calc(var(--wz-b) + 1em)}.ot-wz-step>.ot-wz-panel{padding-top:1em}
.ot-wz-subs{display:grid;gap:.55em;padding-top:.9em}.ot-wz-sub{display:flex;align-items:baseline;gap:.7em}.ot-wz-dot{position:relative;display:inline-grid;flex:none;place-items:center;align-self:flex-start;width:1.05em;height:1.05em;margin-top:.2em;border-radius:99px;box-shadow:inset 0 0 0 1.5px var(--wz-edge);color:var(--wz-on)}.ot-wz-dot svg{width:.75em;height:.75em}
.ot-wz-sub[data-state=done]>.ot-wz-dot{background:var(--wz-fill);box-shadow:none}.ot-wz-sub:is([data-state=now],[data-state=loading])>.ot-wz-dot{box-shadow:inset 0 0 0 .3em var(--wz-fill),0 0 0 3px var(--wz-tint)}.ot-wz-sub[data-state=error]>.ot-wz-dot{box-shadow:inset 0 0 0 .3em #dc2626}
.ot-wz-subname{flex:1;min-width:0;color:var(--wz-dim);overflow-wrap:anywhere}.ot-wz-subname small{display:block;font-size:.9em}.ot-wz-sub:is([data-state=done],[data-state=now],[data-state=loading])>.ot-wz-subname{color:var(--wz-m)}.ot-wz-sub[data-state=now]>.ot-wz-subname{font-weight:550}
@media(prefers-reduced-motion:no-preference){.ot-wz-subs{animation:ot-wz-rise .32s var(--wz-ease)}.ot-wz-dot{transition:background-color .25s,box-shadow .3s}}
"#;

const RIDE: &str = r#".ot-wz-ride{position:absolute;z-index:1;top:50%;left:50%;display:grid;place-items:center;width:1.95em;height:1.95em;margin:-.975em;border-radius:99px;background:var(--wz-p);box-shadow:0 0 0 1px var(--wz-line),0 .4em .9em -.35em var(--wz-far);color:var(--wz-deep)}.ot-wz-ride svg{width:1.1em;height:1.1em}.ot-wz-ride:dir(rtl) svg{scale:-1 1}.ot-wz[data-lay=vertical] .ot-wz-step:has(.ot-wz-ride){padding-bottom:3.6em}
@keyframes ot-wz-ride{50%{translate:.35em 0}}@media(prefers-reduced-motion:no-preference){.ot-wz-ride{animation:ot-wz-ride 2.4s ease-in-out infinite}}
"#;

const WHEEL: &str = r#".ot-wz[data-dots] .ot-wz-ring{--wz-b:2rem}.ot-wz-ring{align-items:center;gap:1.1em;min-width:0}.ot-wz-wheel{position:relative;display:grid;flex:none;place-items:center;width:calc(var(--wz-b)*2);height:calc(var(--wz-b)*2);color:var(--wz-fill)}.ot-wz-wheel>svg{position:absolute;inset:0;width:100%;height:100%;rotate:-90deg;overflow:visible}.ot-wz-wheel circle{stroke-width:4.5}.ot-wz-wheel .ot-wz-rest{color:var(--wz-line)}.ot-wz-wheel .ot-wz-near{color:color-mix(in oklab,var(--wz-h) 48%,transparent)}.ot-wz-wheel .ot-wz-bad{color:#dc2626}
.ot-wz-ring .ot-wz-words{flex:1;width:auto;margin:0;padding:0}.ot-wz-ring .ot-wz-title{display:block;font-size:1.1em}.ot-wz-ring .ot-wz-mute{display:block}.ot-wz-middle{color:var(--wz-m);font-size:calc(var(--wz-b)*.56);font-weight:700;font-variant-numeric:tabular-nums;letter-spacing:-.02em;line-height:1}.ot-wz-middle small{color:var(--wz-dim);font-size:.64em;font-weight:600}.ot-wz-middle svg{display:block;width:1.4em;height:1.4em;color:var(--wz-deep)}
.ot-wz-ring~.ot-wz-room:has(>:not(.ot-wz-sr)){margin-top:1.5em}
@keyframes ot-wz-near{50%{opacity:.5}}@media(prefers-reduced-motion:no-preference){.ot-wz-wheel circle{transition:color .4s,stroke-dasharray .6s var(--wz-ease)}.ot-wz-wheel .ot-wz-near{animation:ot-wz-near 1.8s ease-in-out 3}.ot-wz-middle[data-all] svg{animation:ot-wz-pop .45s var(--wz-spring)}}
"#;

const LAYS: [(&str, &str); 5] = [
    ("inline", r#".ot-wz[data-lay=inline] .ot-wz-step{flex:1 1 auto;flex-direction:row;gap:.75em;padding-inline-end:.75em;text-align:start}.ot-wz[data-lay=inline] .ot-wz-step:last-child{flex:none;padding-inline-end:0}.ot-wz[data-lay=inline] .ot-wz-hit{flex-direction:row;width:auto;gap:.7em}.ot-wz[data-lay=inline] .ot-wz-list{align-items:center}.ot-wz[data-lay=inline] .ot-wz-step .ot-wz-words{width:auto;margin:0;padding:0}.ot-wz[data-lay=inline] .ot-wz-name{justify-content:flex-start}.ot-wz[data-lay=inline] .ot-wz-line{position:relative;inset:auto;flex:1 1 1.5em;min-width:1em}
"#),
    ("bar", r#".ot-wz[data-lay=bar] .ot-wz-list{gap:.5em}.ot-wz[data-lay=bar] .ot-wz-step{align-items:stretch;padding-top:calc(var(--wz-t)*2.5 + .8em);text-align:start}.ot-wz[data-lay=bar] .ot-wz-mark{display:none}.ot-wz[data-lay=bar] .ot-wz-line{inset:0 0 auto;height:calc(var(--wz-t)*2.5);overflow:hidden}.ot-wz[data-lay=bar] .ot-wz-step .ot-wz-words{margin:0;padding:0}.ot-wz[data-lay=bar] .ot-wz-name{justify-content:flex-start}
.ot-wz[data-lay=bar] .ot-wz-step[data-seek]:has(>.ot-wz-hit[aria-current],~.ot-wz-step>.ot-wz-hit[aria-current])>.ot-wz-line{--wz-go:1}
"#),
    ("arrows", r#".ot-wz[data-lay=arrows]{--wz-n:.8em}.ot-wz[data-lay=arrows] .ot-wz-list{align-items:stretch;gap:0}.ot-wz[data-lay=arrows] .ot-wz-step{flex:1 1 auto;margin-inline-start:calc(var(--wz-n)*-1 + 4px);clip-path:polygon(0 0,calc(100% - var(--wz-n)) 0,100% 50%,calc(100% - var(--wz-n)) 100%,0 100%,var(--wz-n) 50%);background:var(--wz-wash);text-align:start}.ot-wz[data-lay=arrows] .ot-wz-step:first-child{margin:0;clip-path:polygon(0 0,calc(100% - var(--wz-n)) 0,100% 50%,calc(100% - var(--wz-n)) 100%,0 100%);border-start-start-radius:.7em;border-end-start-radius:.7em}.ot-wz[data-lay=arrows] .ot-wz-step:last-child{border-start-end-radius:.7em;border-end-end-radius:.7em}.ot-wz[data-lay=arrows] .ot-wz-step:last-child:not(:first-child){clip-path:polygon(0 0,100% 0,100% 100%,0 100%,var(--wz-n) 50%)}
.ot-wz[data-lay=arrows] .ot-wz-step:dir(rtl){clip-path:polygon(100% 0,var(--wz-n) 0,0 50%,var(--wz-n) 100%,100% 100%,calc(100% - var(--wz-n)) 50%)}.ot-wz[data-lay=arrows] .ot-wz-step:first-child:dir(rtl){clip-path:polygon(100% 0,var(--wz-n) 0,0 50%,var(--wz-n) 100%,100% 100%)}.ot-wz[data-lay=arrows] .ot-wz-step:last-child:not(:first-child):dir(rtl){clip-path:polygon(100% 0,0 0,0 100%,100% 100%,calc(100% - var(--wz-n)) 50%)}
.ot-wz[data-lay=arrows] .ot-wz-hit{flex:1;flex-direction:row;gap:.65em;padding:.7em 1.4em .7em 1.6em}.ot-wz[data-lay=arrows] .ot-wz-hit:focus-visible{outline-offset:-4px}.ot-wz[data-lay=arrows] .ot-wz-mark{--wz-b:1.55rem;box-shadow:inset 0 0 0 1.5px var(--wz-edge)}.ot-wz[data-lay=arrows] .ot-wz-step .ot-wz-words{width:auto;margin:0;padding:0}.ot-wz[data-lay=arrows] .ot-wz-name{justify-content:flex-start}
.ot-wz[data-lay=arrows] .ot-wz-step%DONE{background:var(--wz-tint)}.ot-wz[data-lay=arrows] .ot-wz-step%HERE{background:var(--wz-fill);color:var(--wz-on)}.ot-wz[data-lay=arrows] .ot-wz-step%HERE .ot-wz-hit :is(.ot-wz-title,.ot-wz-text,.ot-wz-time,.ot-wz-mute,.ot-wz-bits){color:inherit}.ot-wz[data-lay=arrows] .ot-wz-step%HERE .ot-wz-badge{background:color-mix(in oklab,var(--wz-on) 22%,transparent);color:inherit}.ot-wz[data-lay=arrows] .ot-wz-step%HERE .ot-wz-hit:focus-visible{outline-color:var(--wz-on)}
.ot-wz[data-lay=arrows] .ot-wz-step%HERE .ot-wz-mark{background:color-mix(in oklab,var(--wz-on) 20%,transparent);box-shadow:none;color:inherit}.ot-wz[data-lay=arrows] .ot-wz-mark::after{display:none}@media(prefers-reduced-motion:no-preference){.ot-wz[data-lay=arrows] .ot-wz-step{transition:background-color .35s,color .25s}}@media(forced-colors:active){.ot-wz[data-lay=arrows] .ot-wz-step%HERE{background:Highlight;color:HighlightText;forced-color-adjust:none}}
"#),
    ("cards", r#".ot-wz[data-lay=cards] .ot-wz-list{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,11.5rem),1fr));align-items:stretch;gap:.75em}.ot-wz[data-lay=cards] .ot-wz-step{align-items:stretch;border-radius:1em;background:var(--wz-p);box-shadow:inset 0 0 0 1px var(--wz-line),inset 0 1px 0 var(--wz-gleam),0 1px 2px rgb(0 0 0/.04);text-align:start}
.ot-wz[data-lay=cards] .ot-wz-hit{flex:1;align-items:flex-start;padding:1.1em 1.15em;border-radius:inherit}.ot-wz[data-lay=cards] .ot-wz-step .ot-wz-words{margin-top:.9em;padding:0}.ot-wz[data-lay=cards] .ot-wz-name{justify-content:flex-start}.ot-wz[data-lay=cards] .ot-wz-hit:focus-visible{outline-offset:2px}
.ot-wz[data-lay=cards] .ot-wz-step%HERE{background:linear-gradient(180deg,color-mix(in oklab,var(--wz-h) 9%,var(--wz-p)),var(--wz-p) 70%);box-shadow:inset 0 0 0 1.5px var(--wz-h),0 1.4em 2.2em -1.7em var(--wz-h)}.ot-wz[data-lay=cards] :is(button,a).ot-wz-hit:not([aria-disabled]):hover{background:var(--wz-wash)}@media(prefers-reduced-motion:no-preference){.ot-wz[data-lay=cards] .ot-wz-step{transition:box-shadow .3s,background-color .3s}}
"#),
    ("ring", ".ot-wz[data-lay=ring]>.ot-wz-ring{display:flex}"),
];

const TOP: &str = r#".ot-wz-top{display:flex;flex-wrap:wrap;align-items:flex-end;justify-content:space-between;gap:.5em 1.5em;margin-bottom:1.5em}.ot-wz-lead{flex:1 1 12em;min-width:0}.ot-wz-head{font-size:1.2em;font-weight:650;letter-spacing:-.015em;line-height:1.3}.ot-wz-lead .ot-wz-text{margin-top:.2em}.ot-wz-facts{display:flex;flex-wrap:wrap;gap:.2em .9em;color:var(--wz-dim);font-size:.93em;font-weight:500;font-variant-numeric:tabular-nums}
.ot-wz[data-boxed]{padding:1.5em;border-radius:1.35em;background:var(--wz-p);box-shadow:inset 0 0 0 1px var(--wz-line),inset 0 1px 0 var(--wz-gleam),0 1px 2px -1px var(--wz-far),0 1em 1.8em -1.2em var(--wz-far),0 3em 4.5em -2.8em var(--wz-far)}.ot-wz[data-boxed][data-round=none]{border-radius:0}.ot-wz[data-boxed][data-paint=glass]{background:color-mix(in oklab,var(--wz-p) 74%,transparent);backdrop-filter:blur(18px) saturate(1.6)}
"#;

const WIZARD: &str = r#".ot-wz-nav{display:flex;flex-wrap:wrap;align-items:center;gap:.6em;margin-top:1.4em}.ot-wz-gap{flex:1}
.ot-wz-btn{display:inline-flex;align-items:center;justify-content:center;gap:.5em;min-height:2.85em;padding:0 1.15em;border-radius:.8em;color:var(--wz-m);font:inherit;font-weight:600;cursor:pointer;outline:0;-webkit-tap-highlight-color:transparent}.ot-wz-btn:focus-visible{outline:2px solid var(--wz-h);outline-offset:2px}.ot-wz-btn[aria-disabled]{cursor:progress;opacity:.7}.ot-wz[data-round=none] .ot-wz-btn{border-radius:0}.ot-wz[data-round=full] .ot-wz-btn{border-radius:99px}
.ot-wz-go{background:linear-gradient(180deg,color-mix(in oklab,var(--wz-fill) 88%,#fff),var(--wz-fill));box-shadow:inset 0 1px 0 rgb(255 255 255/.25),0 1px 2px rgb(0 0 0/.2),0 .8em 1.3em -.9em var(--wz-h);color:var(--wz-on)}.ot-wz-go:hover{filter:brightness(1.08)}.ot-wz-back:hover{background:var(--wz-wash)}.ot-wz-arrow{display:grid}.ot-wz-arrow svg{width:1.15em;height:1.15em}.ot-wz:dir(rtl) .ot-wz-arrow{scale:-1 1}
.ot-wz-end{display:grid;justify-items:center;gap:.8em;padding:1.2em 0;text-align:center}.ot-wz-seal{display:grid;place-items:center;width:3.6em;height:3.6em;border-radius:99px;background:color-mix(in oklab,#059669 14%,transparent);box-shadow:0 0 0 .55em color-mix(in oklab,#059669 6%,transparent);color:color-mix(in oklab,#059669 75%,var(--wz-m))}.ot-wz-seal svg{width:1.8em;height:1.8em}
@media(pointer:coarse){.ot-wz-btn{min-height:max(2.85em,2.75rem)}}@container (max-width:24rem){.ot-wz-nav .ot-wz-gap{display:none}.ot-wz-go{flex:1 1 9em}}
@keyframes ot-wz-fore{from{opacity:0;translate:1.4em 0}}@keyframes ot-wz-aft{from{opacity:0;translate:-1.4em 0}}@keyframes ot-wz-fade{from{opacity:0}}
@media(prefers-reduced-motion:no-preference){.ot-wz-panel[data-way=next]:dir(ltr),.ot-wz-panel[data-way=back]:dir(rtl){animation:ot-wz-fore .36s var(--wz-ease)}.ot-wz-panel[data-way=back]:dir(ltr),.ot-wz-panel[data-way=next]:dir(rtl){animation:ot-wz-aft .36s var(--wz-ease)}.ot-wz .ot-wz-step>.ot-wz-panel[data-way]{animation:ot-wz-rise .36s var(--wz-ease)}
.ot-wz-btn{transition:background-color .15s,filter .15s,box-shadow .2s}.ot-wz-arrow{transition:translate .25s var(--wz-spring)}.ot-wz:dir(ltr) .ot-wz-go:hover .ot-wz-arrow,.ot-wz:dir(rtl) .ot-wz-back:hover .ot-wz-arrow{translate:.2em 0}.ot-wz:dir(rtl) .ot-wz-go:hover .ot-wz-arrow,.ot-wz:dir(ltr) .ot-wz-back:hover .ot-wz-arrow{translate:-.2em 0}.ot-wz-go[aria-busy] svg{animation:ot-wz-turn .85s linear infinite}
.ot-wz-go[data-shake=odd]{animation:ot-wz-odd .34s}.ot-wz-go[data-shake=even]{animation:ot-wz-even .34s}.ot-wz-end{animation:ot-wz-rise .4s var(--wz-ease)}.ot-wz-seal{animation:ot-wz-pop .5s var(--wz-spring)}.ot-wz-seal path{animation:ot-wz-draw .45s .2s cubic-bezier(.5,.1,.2,1) backwards}}
@media(prefers-reduced-motion:reduce){.ot-wz-panel[data-way]{animation:ot-wz-fade .2s}}
"#;

const SHORT: &str = r#"@container (max-width:%NARROW){.ot-wz-here{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:.1em 1em;margin-top:.9em}.ot-wz-here>b{min-width:0;font-weight:650;overflow-wrap:anywhere}.ot-wz-here>span{color:var(--wz-dim);font-size:.93em;font-variant-numeric:tabular-nums}
.ot-wz-list .ot-wz-words{position:absolute!important;width:1px!important;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}.ot-wz[data-lay=row] .ot-wz-step:not(:last-child){flex:1 1 0}.ot-wz[data-lay=row] .ot-wz-step{align-items:flex-start}.ot-wz[data-lay=row] .ot-wz-step:last-child{flex:none}.ot-wz[data-lay=row] .ot-wz-hit{width:auto}.ot-wz[data-lay=row] .ot-wz-line{inset-inline:calc(var(--wz-b) + .4em) .4em}.ot-wz[data-lay=bar] .ot-wz-step{padding-top:calc(var(--wz-t)*2.5 + .2em)}.ot-wz[data-lay=bar] :is(button,a).ot-wz-hit{min-height:1.6em}.ot-wz[data-lay=arrows] .ot-wz-hit{justify-content:center;padding-inline:1.1em}}
"#;

const SAME: &str = r#"@container (max-width:%NARROW){.ot-wz:not([data-lay=cards]) .ot-wz-list .ot-wz-text:not([data-bad]){display:none}.ot-wz[data-lay=row] .ot-wz-words{padding-inline:.2em;font-size:.93em}}
"#;

const RING: &str = r#"@container (max-width:%NARROW){.ot-wz[data-phone=ring]>.ot-wz-list{display:none}.ot-wz[data-phone=ring]>.ot-wz-ring{display:flex}}
"#;

const SCROLL: &str = r#"@container (max-width:%NARROW){.ot-wz[data-phone=scroll] .ot-wz-list{%ROLL}.ot-wz[data-phone=scroll] .ot-wz-list>.ot-wz-step{%WIDE}}.ot-wz[data-scroll] .ot-wz-list{%ROLL}.ot-wz[data-scroll] .ot-wz-list>.ot-wz-step{%WIDE}.ot-wz-list::-webkit-scrollbar{display:none}
"#;
const ROLL: &str = "overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:x proximity;scrollbar-width:none;margin:-.75em;padding:.75em;mask:linear-gradient(90deg,transparent,#000 1em calc(100% - 1.5em),transparent)";
const WIDE: &str = "flex:1 0 9.5em;scroll-snap-align:center";

const PAINTS: [(&str, &str); 9] = [
    ("soft", "& .ot-wz-step%FULL .ot-wz-mark{background:var(--wz-tint);box-shadow:none;color:var(--wz-deep)}& .ot-wz-step%HERE .ot-wz-mark{box-shadow:inset 0 0 0 1.5px var(--wz-h)}& .ot-wz-go{background:var(--wz-tint);box-shadow:none;color:var(--wz-deep)}& .ot-wz-step:not(%FULL) .ot-wz-mark{background:var(--wz-wash);box-shadow:none}"),
    ("outline", "& .ot-wz-step%FULL .ot-wz-mark{background:var(--wz-p);box-shadow:inset 0 0 0 2px var(--wz-h);color:var(--wz-deep)}& .ot-wz-step%HERE .ot-wz-mark{box-shadow:inset 0 0 0 2px var(--wz-h),0 0 0 4px var(--wz-tint)}& .ot-wz-go{background:none;box-shadow:inset 0 0 0 1.5px var(--wz-h);color:var(--wz-deep)}"),
    ("ghost", "& .ot-wz-step .ot-wz-mark,& .ot-wz-step%FULL .ot-wz-mark{background:none;box-shadow:none;color:var(--wz-dim)}& .ot-wz-step%FULL .ot-wz-mark{color:var(--wz-deep)}& .ot-wz-step%HERE .ot-wz-mark{background:var(--wz-tint)}& .ot-wz-i{font-size:calc(var(--wz-b)*.5)}"),
    ("link", "& .ot-wz-step .ot-wz-mark,& .ot-wz-step%FULL .ot-wz-mark{background:none;box-shadow:none;color:var(--wz-deep)}& .ot-wz-step%HERE .ot-wz-title{text-decoration:underline;text-decoration-color:var(--wz-h);text-decoration-thickness:2px;text-underline-offset:.35em}"),
    ("gradient", "& .ot-wz-step:is([data-state=done],[data-state=now],[data-state=loading]) .ot-wz-mark,& .ot-wz-go{background:linear-gradient(140deg,color-mix(in oklab,var(--wz-h) 72%,#fff),var(--wz-h) 45%,color-mix(in oklab,var(--wz-h) 72%,#000));color:#fff}& .ot-wz-line::after{background:linear-gradient(90deg,color-mix(in oklab,var(--wz-h) 70%,#fff),var(--wz-h))}&[data-hue=ink]{--wz-h:#db2777;--wz-on:#fff}"),
    ("glow", "& .ot-wz-step%FULL .ot-wz-mark{box-shadow:inset 0 1px 0 rgb(255 255 255/.3),0 0 1.1em -.1em color-mix(in oklab,var(--wz-h) 75%,transparent)}& .ot-wz-step%HERE .ot-wz-mark{box-shadow:inset 0 1px 0 rgb(255 255 255/.3),0 0 0 4px var(--wz-tint),0 0 1.7em .1em color-mix(in oklab,var(--wz-h) 80%,transparent)}& .ot-wz-line::after{box-shadow:0 0 .7em color-mix(in oklab,var(--wz-h) 70%,transparent)}"),
    ("glass", "& .ot-wz-mark{background:color-mix(in oklab,var(--wz-p) 50%,transparent);backdrop-filter:blur(8px) saturate(1.6)}& .ot-wz-step%FULL .ot-wz-mark{background:color-mix(in oklab,var(--wz-h) 24%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--wz-h) 45%,transparent),inset 0 1px 0 rgb(255 255 255/.45);color:var(--wz-deep)}& .ot-wz-step%HERE .ot-wz-mark{box-shadow:inset 0 0 0 1.5px var(--wz-h),0 0 0 4px var(--wz-tint)}"),
    ("raised", "& .ot-wz-mark{box-shadow:inset 0 0 0 1px var(--wz-line),0 3px 0 color-mix(in oklab,var(--wz-m) 18%,var(--wz-p)),0 .4em .6em -.2em rgb(0 0 0/.25)}& .ot-wz-step%FULL .ot-wz-mark{box-shadow:inset 0 1px 0 rgb(255 255 255/.35),0 3px 0 color-mix(in oklab,var(--wz-h) 65%,#000),0 .5em .7em -.2em rgb(0 0 0/.35)}& .ot-wz-go{box-shadow:inset 0 1px 0 rgb(255 255 255/.35),0 3px 0 color-mix(in oklab,var(--wz-h) 65%,#000)}& .ot-wz-go:active{translate:0 2px}"),
    ("dashed", "& .ot-wz-line{background:repeating-linear-gradient(90deg,var(--wz-edge) 0 5px,transparent 5px 10px)}&[data-lay=vertical] .ot-wz-line{background:repeating-linear-gradient(180deg,var(--wz-edge) 0 5px,transparent 5px 10px)}& .ot-wz-step:not(%FULL) .ot-wz-mark{outline:1.5px dashed var(--wz-edge);outline-offset:-1.5px;box-shadow:none}"),
];

const SKINS: [(&str, &str); 7] = [
    ("neon", "& .ot-wz-step%FULL .ot-wz-mark{background:color-mix(in oklab,var(--wz-h) 10%,var(--wz-p));box-shadow:inset 0 0 0 1.5px var(--wz-h),inset 0 0 .7em color-mix(in oklab,var(--wz-h) 45%,transparent),0 0 1em color-mix(in oklab,var(--wz-h) 55%,transparent);color:var(--wz-deep)}& .ot-wz-i svg{filter:drop-shadow(0 0 3px var(--wz-h))}& .ot-wz-line::after{background:var(--wz-h);box-shadow:0 0 .8em var(--wz-h)}@keyframes ot-wz-buzz{0%,38%,44%,to{opacity:1}41%{opacity:.35}}@media(prefers-reduced-motion:no-preference){& .ot-wz-step%HERE .ot-wz-i{animation:ot-wz-buzz .6s linear}}"),
    ("aurora", "& .ot-wz-step:is([data-state=done],[data-state=now],[data-state=loading]) .ot-wz-mark{background:conic-gradient(from 210deg,#f97316,#db2777,#7c3aed,#0369a1,#7c3aed,#f97316);color:#fff}& .ot-wz-step%HERE .ot-wz-mark{box-shadow:0 0 0 4px rgb(168 85 247/.18),0 0 1.4em -.2em #a855f7}& .ot-wz-line::after{background:linear-gradient(90deg,#f97316,#db2777,#7c3aed)}& .ot-wz-go{background:linear-gradient(100deg,#c2410c,#be185d 50%,#6d28d9);color:#fff}"),
    ("clay", "& .ot-wz-mark{background:color-mix(in oklab,var(--wz-h) 12%,var(--wz-p));box-shadow:inset 0 -3px 5px color-mix(in oklab,var(--wz-h) 22%,transparent),inset 0 3px 5px rgb(255 255 255/.45),0 5px 10px -5px color-mix(in oklab,var(--wz-h) 55%,transparent)}& .ot-wz-step%FULL .ot-wz-mark,& .ot-wz-go{background:var(--wz-fill);box-shadow:inset 0 -4px 6px rgb(0 0 0/.24),inset 0 3px 5px rgb(255 255 255/.38),0 8px 14px -6px var(--wz-h)}&{--wz-t:6px}"),
    ("crystal", "& .ot-wz-step%FULL .ot-wz-mark{background:linear-gradient(150deg,rgb(255 255 255/.55),transparent 42%),linear-gradient(330deg,color-mix(in oklab,var(--wz-h) 65%,#fff),transparent 55%),var(--wz-fill);box-shadow:inset 0 0 0 1px rgb(255 255 255/.4),0 .7em 1.2em -.6em var(--wz-h)}& .ot-wz-line::after{background:linear-gradient(180deg,rgb(255 255 255/.5),transparent),var(--wz-fill)}"),
    ("holo", "& .ot-wz-step:is([data-state=done],[data-state=now],[data-state=loading]) .ot-wz-mark{background:linear-gradient(110deg,#67e8f9,#a5b4fc,#f0abfc,#fda4af,#fcd34d,#86efac,#67e8f9) 0 0/300% 100%;box-shadow:inset 0 1px 0 rgb(255 255 255/.7),0 .6em 1.2em -.6em #a78bfa;color:#1c1917}& .ot-wz-line::after{background:linear-gradient(90deg,#67e8f9,#a5b4fc,#f0abfc,#fcd34d)}@keyframes ot-wz-holo{to{background-position:300% 0}}@media(prefers-reduced-motion:no-preference){& .ot-wz-step[data-state=now] .ot-wz-mark{animation:ot-wz-holo 7s linear infinite}}"),
    ("terminal", "&{--wz-r:0px;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}& .ot-wz-step%FULL .ot-wz-mark{background:none;box-shadow:inset 0 0 0 1px var(--wz-h);color:var(--wz-deep)}& .ot-wz-step%HERE .ot-wz-mark{background:var(--wz-fill);color:var(--wz-on)}& .ot-wz-line{border-radius:0;background:repeating-linear-gradient(90deg,var(--wz-edge) 0 4px,transparent 4px 8px)}&[data-lay=vertical] .ot-wz-line{background:repeating-linear-gradient(180deg,var(--wz-edge) 0 4px,transparent 4px 8px)}& .ot-wz-btn{border-radius:0}& .ot-wz-step%HERE .ot-wz-title::before{content:\"> \"/\"\"}"),
    ("paper", "&{font-family:ui-serif,Georgia,Cambria,serif}& .ot-wz-mark{border-radius:52% 48% 55% 45%/47% 54% 46% 53%;box-shadow:inset 0 0 0 1.5px var(--wz-edge)}& .ot-wz-step%FULL .ot-wz-mark{background:none;box-shadow:inset 0 0 0 1.8px var(--wz-deep);color:var(--wz-deep)}& .ot-wz-step%HERE .ot-wz-mark{background:var(--wz-tint)}& .ot-wz-title{font-weight:650}"),
];

fn tall(root: &str) -> String {
    TALL.replace('&', root)
}

pub struct Wants<'a> {
    pub lay: &'a str,
    pub phone: &'a str,
    pub paint: Option<&'a str>,
    pub skin: Option<&'a str>,
    pub hues: Vec<&'a str>,
    pub wizard: bool,
    pub ride: bool,
    pub wheel: bool,
    pub rolls: bool,
}

pub fn sheet(wants: &Wants) -> String {
    let (lay, phone) = (wants.lay, wants.phone);
    let mut css = String::with_capacity(16_000);
    css.push_str(CORE);
    for go in 1..=10 {
        css.push_str(&format!(".ot-wz-line[data-go=\"{go}\"]{{--wz-go:{}}}", f64::from(go) / 10.0));
    }
    css.push_str(".ot-wz-step[data-seek]:has(~.ot-wz-step>.ot-wz-hit[aria-current])>.ot-wz-line{--wz-go:1}\n");
    for hue in wants.hues.iter().filter(|hue| **hue != "ink") {
        css.push_str(&format!(".ot-wz[data-hue={hue}],.ot-wz-step[data-hue={hue}]{{--wz-h:{};--wz-on:#fff}}", hex(hue)));
    }
    if lay == "vertical" {
        css.push_str(&tall(".ot-wz[data-lay=vertical]"));
        css.push_str(VERTICAL);
    }
    css.push_str(TOP);
    for (wanted, block) in [(wants.ride, RIDE), (wants.wheel, WHEEL)] {
        if wanted {
            css.push_str(block);
        }
    }
    for (name, block) in LAYS {
        if name == lay {
            css.push_str(block);
        }
    }
    if wants.wizard {
        css.push_str(WIZARD);
    }
    for (kind, name, list) in [("paint", wants.paint, &PAINTS[..]), ("skin", wants.skin, &SKINS[..])] {
        for (known, block) in list.iter().filter(|(known, _)| Some(*known) == name) {
            css.push_str(&block.replace('&', &format!(".ot-wz[data-{kind}={known}]")));
        }
    }
    match phone {
        "short" => css.push_str(SHORT),
        "ring" => css.push_str(RING),
        "vertical" => css.push_str(&format!("@container (max-width:%NARROW){{{}}}", tall(".ot-wz[data-phone=vertical]"))),
        "same" if lay != "vertical" => css.push_str(SAME),
        _ => {}
    }
    if wants.rolls {
        css.push_str(&SCROLL.replace("%ROLL", ROLL).replace("%WIDE", WIDE));
    }
    layered(&css.replace("%DONE", DONE).replace("%HERE", HERE).replace("%FULL", FULL).replace("%NARROW", NARROW))
}
