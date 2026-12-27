use std::collections::BTreeSet;

use super::badge_css::layered;
use crate::kit::many_css::{hex, hue as named};
use crate::Color;

const MOVES: &str = "@property --sa-r{syntax:\"<number>\";inherits:true;initial-value:0}\
@keyframes ot-sa-ready{to{--sa-r:1}}\
@keyframes ot-sa-up{from{translate:0 0}}\
@keyframes ot-sa-pulse{50%{opacity:.45}}\
@keyframes ot-sa-ping{75%,to{scale:2.4;opacity:0}}\
@keyframes ot-sa-blink{from{opacity:.3}}\
@keyframes ot-sa-bump{30%{scale:1.12}}\
@keyframes ot-sa-turn{to{rotate:360deg}}";

const BASE: &str = ".ot-sa,.ot-sa-set{--sa-dim:color-mix(in oklab,var(--sa-m) 68%,transparent);--sa-line:color-mix(in oklab,var(--sa-m) 11%,transparent);--sa-rail:color-mix(in oklab,var(--sa-m) 9%,transparent)}\
.ot-sa{animation:ot-sa-ready 1ms .8s forwards;text-align:start}\
.ot-sa[data-filled]{--sa-dim:color-mix(in oklab,var(--sa-m) 90%,transparent);--sa-line:color-mix(in oklab,var(--sa-m) 28%,transparent);--sa-rail:color-mix(in oklab,var(--sa-m) 24%,transparent)}\
.ot-sa:is([data-lay=card],[data-lay=hero],[data-lay=tile],[data-lay=split],[data-lay=score]){container-type:inline-size;contain-intrinsic-inline-size:14rem}\
.ot-sa:has(.ot-sa-hint,.ot-sa-tip,details[open]):is(:hover,:focus-within){z-index:10}\
.ot-sa-words{display:flex;flex-direction:column;gap:inherit;min-width:0;flex:1 1 auto}\
.ot-sa-row{display:flex;align-items:center;justify-content:space-between;gap:1rem;min-width:0}\
.ot-sa-row>.ot-sa-words{flex:1 1 0;gap:.375rem}\
.ot-sa-head{display:flex;align-items:flex-start;justify-content:space-between;gap:.75rem;min-width:0}\
.ot-sa-name-row{display:flex;align-items:center;gap:.4rem;min-width:0;min-height:1.25rem}\
.ot-sa-tools{display:flex;align-items:center;gap:.125rem;margin:-.25rem -.25rem -.25rem auto}\
.ot-sa-tool{position:relative;z-index:1;display:inline-grid;grid-auto-flow:column;place-items:center;gap:.25rem;flex:none;min-width:1.75rem;height:1.75rem;border-radius:.5rem;color:var(--sa-dim);cursor:pointer;transition:background-color .15s,color .15s,scale .15s}\
.ot-sa-tool svg{width:.9375rem;height:.9375rem}\
.ot-sa-tool:hover{background:var(--sa-rail);color:var(--sa-m)}\
.ot-sa-tool:active{scale:.92}\
.ot-sa-tool[data-on]{color:var(--sa-m)}\
.ot-sa-tool[aria-pressed=true]{background:var(--sa-rail)}\
.ot-sa-tool[aria-pressed=true] svg{fill:currentColor}\
.ot-sa-tool[data-busy] svg{animation:ot-sa-turn .8s linear infinite}\
.ot-sa-tool.ot-sa-switch{padding-inline:.5rem;font-size:.75rem;font-weight:600}\
.ot-sa-tool.ot-sa-switch svg{width:.75rem;height:.75rem}\
.ot-sa-tool.ot-sa-info{min-width:1.5rem;height:1.5rem;margin:-.125rem -.25rem;cursor:help}\
.ot-sa-hint{position:absolute;bottom:calc(100% + .4rem);left:50%;translate:-50% 0;z-index:50;display:none;width:max-content;max-width:min(15rem,70vw);padding:.4rem .6rem;border-radius:.6rem;background:var(--sa-m);color:var(--sa-p);font-size:.75rem;font-weight:500;line-height:1.4;text-align:start;text-wrap:balance;white-space:normal;pointer-events:none;box-shadow:0 .5rem 1.25rem -.5rem rgb(0 0 0/.4)}\
.ot-sa-info:is(:hover,:focus-visible) .ot-sa-hint{display:block}\
@supports(anchor-scope:--a){.ot-sa-info{anchor-name:--ot-sa;anchor-scope:--ot-sa}\
.ot-sa-hint{position:fixed;position-anchor:--ot-sa;bottom:calc(anchor(top) + .4rem);left:.5rem;right:.5rem;translate:none;justify-self:anchor-center;position-try-fallbacks:flip-block}}\
.ot-sa-link::after{content:\"\";position:absolute;inset:0;z-index:1;border-radius:inherit}\
.ot-sa[data-link] :is(button,label,summary,details,.ot-sa-foot,.ot-sa-pad){position:relative;z-index:2}\
.ot-sa[data-fx]{--ot-glare:9%}\
.ot-sa[data-link] .ot-sa-pad{position:absolute}\
.ot-sa-rank{flex:none;color:var(--sa-dim);font-size:.75rem;font-weight:600;font-variant-numeric:tabular-nums}\
.ot-sa-live{position:relative;flex:none;width:.5rem;height:.5rem;border-radius:99px;background:var(--sa-good)}\
.ot-sa-live::after{content:\"\";position:absolute;inset:0;border-radius:inherit;background:inherit;opacity:.6}\
.ot-sa-alarm{flex:none;color:var(--sa-bad)}.ot-sa-alarm svg{width:1rem;height:1rem}\
.ot-sa:is([data-alert],[data-picked])::after{content:\"\";position:absolute;inset:-1px;border-radius:inherit;border:1.5px solid color-mix(in oklab,var(--sa-bad) 60%,transparent);box-shadow:0 0 0 3px color-mix(in oklab,var(--sa-bad) 12%,transparent);pointer-events:none}\
.ot-sa-badge{flex:none;padding:.0625rem .4375rem;border-radius:99px;background:var(--sa-rail);color:var(--sa-m);font-size:.6875rem;font-weight:600;line-height:1.5}\
.ot-sa-number{display:flex;flex-wrap:wrap;align-items:baseline;gap:.25rem .625rem;min-width:0}\
.ot-sa{--sa-f:1.875rem}.ot-sa[data-size=xs]{--sa-f:1.25rem}.ot-sa[data-size=sm]{--sa-f:1.5rem}.ot-sa[data-size=lg]{--sa-f:2.375rem}.ot-sa[data-size=xl]{--sa-f:3rem}\
.ot-sa-v{position:relative;font-size:min(var(--sa-f),var(--sa-w,33cqi));line-height:1.2}\
.ot-sa-v.ot-sa-hero{--sa-f:clamp(2.75rem,17cqi,6rem);line-height:1.05;font-weight:650}\
.ot-sa-fit{display:inline-block;white-space:nowrap}\
.ot-sa-near{opacity:.55;margin-inline-end:.05em}\
.ot-sa-unit{margin-inline-start:.28em;color:var(--sa-dim);font-size:.5em;font-weight:500;letter-spacing:0}\
[data-long=\"24\"]>.ot-sa-open>.ot-sa-fit{white-space:normal;overflow-wrap:anywhere}\
.ot-sa-n{display:inline-flex;flex-direction:row-reverse;direction:ltr;line-height:1.16;line-height:round(1.16em,1px);font-variant-numeric:tabular-nums}\
[data-long=\"24\"] .ot-sa-n{flex-wrap:wrap-reverse}\
.ot-sa-d{--sa-i:0;display:block;width:1ch;height:1lh;margin-inline:-.015em;overflow:clip;text-align:center;letter-spacing:0;mask-image:linear-gradient(transparent,#000 9%,#000 91%,transparent)}\
.ot-sa-d::before{content:\"0\\a 1\\a 2\\a 3\\a 4\\a 5\\a 6\\a 7\\a 8\\a 9\\a 0\\a 1\\a 2\\a 3\\a 4\\a 5\\a 6\\a 7\\a 8\\a 9\";display:block;white-space:pre;translate:0 calc(var(--sa-i)*-1lh)}\
.ot-sa-c,.ot-sa-s{white-space:pre}\
.ot-sa-shut{display:none;letter-spacing:.08em}\
.ot-sa-hid{display:none}\
.ot-sa[data-mask]:not(:has(.ot-sa-eye :checked)) .ot-sa-v>:not(.ot-sa-shut){display:none}\
.ot-sa[data-mask]:not(:has(.ot-sa-eye :checked)) .ot-sa-shut{display:inline}\
.ot-sa[data-mask]:not(:has(.ot-sa-eye :checked)) :is(.ot-sa-zones,.ot-sa-pad,.ot-sa-meter,.ot-sa-spots){visibility:hidden}\
.ot-sa-eye:has(:checked) .ot-sa-seen{display:none}.ot-sa-eye:has(:checked) .ot-sa-hid{display:inline-flex}\
.ot-sa-below{display:flex;flex-wrap:wrap;gap:.125rem .5rem;min-width:0}\
.ot-sa-below>span+span::before{content:\"\\b7\"/\"\";margin-inline-end:.5rem}\
.ot-sa-fresh svg{display:inline;width:.75rem;height:.75rem;margin-inline-end:.25rem;vertical-align:-.1em}\
.ot-sa-fresh[data-stale]{color:var(--sa-warn);font-weight:500}\
.ot-sa[data-stale] .ot-sa-fit{opacity:.72}\
.ot-sa-verdict{display:inline-flex;align-items:center;gap:.25rem;flex:none;font-size:.75rem;font-weight:600;color:var(--sa-m)}\
.ot-sa-verdict svg{width:.875rem;height:.875rem}\
.ot-sa-verdict[data-tone=good]{color:var(--sa-good)}.ot-sa-verdict[data-tone=warn]{color:var(--sa-warn)}.ot-sa-verdict[data-tone=bad]{color:var(--sa-bad)}\
.ot-sa-bone{display:inline-block;width:5.5ch;height:.95em;border-radius:.3em;background:var(--sa-rail);vertical-align:-.1em}\
div.ot-sa-bone{display:block;width:100%;height:3.5rem;margin:0;border-radius:.6rem}\
.ot-sa-flash{position:absolute;inset:0;border-radius:inherit;pointer-events:none;opacity:0;background:var(--sa-good)}\
.ot-sa-flash[data-way=down]{background:var(--sa-bad)}\
.ot-sa-error{display:flex;flex-wrap:wrap;align-items:center;gap:.25rem .5rem;color:var(--sa-bad);font-size:.8125rem;font-weight:500}\
.ot-sa-error svg{width:1rem;height:1rem}\
.ot-sa-text{position:relative;z-index:1;display:inline-flex;align-items:center;align-self:flex-start;gap:.35rem;min-height:1.75rem;border-radius:.4rem;color:var(--sa-m);font-size:.75rem;font-weight:600;text-decoration:underline;text-decoration-color:var(--sa-line);text-underline-offset:.2em;cursor:pointer}\
.ot-sa-text:hover{text-decoration-color:currentColor}\
.ot-sa-text svg{width:.8125rem;height:.8125rem}\
.ot-sa-insight{display:flex;align-items:flex-start;gap:.5rem;padding:.6rem .75rem;border-radius:.75rem;background:var(--sa-rail);color:var(--sa-m);font-size:.8125rem;line-height:1.45}\
.ot-sa-insight svg{width:.9375rem;height:.9375rem;margin-top:.15rem;color:var(--sa-dim)}\
.ot-sa-more{font-size:.8125rem;border-top:1px solid var(--sa-line)}\
.ot-sa-more>summary{display:flex;align-items:center;justify-content:space-between;gap:.5rem;min-height:2.25rem;border-radius:.4rem;color:var(--sa-dim);font-weight:500;cursor:pointer;list-style:none}\
.ot-sa-more>summary::-webkit-details-marker{display:none}\
.ot-sa-more>summary:hover{color:var(--sa-m)}\
.ot-sa-more>summary svg{width:1rem;height:1rem;transition:rotate .2s}\
.ot-sa-more[open]>summary svg{rotate:180deg}\
.ot-sa-foot{padding-top:.6rem;border-top:1px solid var(--sa-line)}\
.ot-sa-big-mark{position:absolute;right:.75rem;bottom:.5rem;z-index:-1;opacity:.08;pointer-events:none}\
.ot-sa-big-mark svg{width:6.5rem;height:6.5rem}\
.ot-sa[data-center] :is(.ot-sa-head,.ot-sa-number,.ot-sa-below){justify-content:center}\
.ot-sa[data-center]{text-align:center}\
.ot-sa[data-accent]::before{content:\"\";position:absolute;inset-block:1rem;inset-inline-start:-1px;width:3px;border-radius:99px;background:var(--sa-a,var(--sa-m))}\
.ot-sa[data-tone=good]{--sa-a:var(--sa-good)}.ot-sa[data-tone=warn]{--sa-a:var(--sa-warn)}.ot-sa[data-tone=bad]{--sa-a:var(--sa-bad)}\
.ot-sa[data-picked]::after{border:2px solid var(--sa-m);box-shadow:none}\
button.ot-sa{cursor:pointer}\
@media(prefers-reduced-motion:no-preference){.ot-sa-live::after{animation:ot-sa-ping 1.8s ease-out infinite}\
.ot-sa-bone{animation:ot-sa-pulse 1.6s ease-in-out infinite}\
.ot-sa-flash{animation:ot-sa-lit .9s ease-out}\
[data-flash]{animation:ot-sa-bump .45s ease-out}\
.ot-sa-hint{transition:opacity .15s,display .15s allow-discrete;@starting-style{opacity:0}}\
.ot-sa-d::before{transition:translate .6s cubic-bezier(.3,1.1,.35,1)}\
.ot-sa-d{transition:width .45s cubic-bezier(.3,.9,.3,1),opacity .35s;@starting-style{width:calc(1ch*(1 - var(--sa-r)));opacity:calc(1 - var(--sa-r))}}\
.ot-sa-n[data-up] .ot-sa-d::before{animation:ot-sa-up 1.1s cubic-bezier(.16,.85,.25,1) backwards}\
.ot-sa-n[data-up] .ot-sa-d:nth-child(2n)::before{animation-duration:1.3s}\
.ot-sa-n[data-up] .ot-sa-d:nth-child(3n)::before{animation-duration:.95s}}\
@media(prefers-reduced-motion:reduce){.ot-sa-tool[data-busy] svg{animation-duration:4s}}\
@media(forced-colors:active){.ot-sa-tabs label[data-on],.ot-sa[data-picked]{outline:2px solid Highlight}.ot-sa-live{forced-color-adjust:none}}\
@media print{.ot-sa-tools,.ot-sa-info,.ot-sa-text{display:none}}";

const PLOT: &str = ".ot-sa-plot{position:relative;display:block;height:3.5rem;direction:ltr}\
[data-size=xs] .ot-sa-plot{height:2.25rem}[data-size=sm] .ot-sa-plot{height:2.75rem}[data-size=lg] .ot-sa-plot{height:4.75rem}[data-size=xl] .ot-sa-plot{height:6rem}\
.ot-sa-plot:has(.ot-sa-pad){height:7rem}[data-size=sm] .ot-sa-plot:has(.ot-sa-pad){height:5rem}[data-size=lg] .ot-sa-plot:has(.ot-sa-pad){height:9rem}[data-size=xl] .ot-sa-plot:has(.ot-sa-pad){height:11rem}\
.ot-sa-bleed{margin-top:auto;border-end-start-radius:inherit;border-end-end-radius:inherit}\
.ot-sa-bleed>.ot-sa-ink{border-radius:inherit}\
.ot-sa-stage .ot-sa-plot.ot-sa-large.ot-sa-large{height:clamp(11rem,34cqi,17rem);margin-top:1.25rem}\
.ot-sa-ink{position:absolute;inset:0;display:block;border-radius:inherit}\
.ot-sa-bleed>.ot-sa-ink{overflow:clip}\
.ot-sa-flat,.ot-sa-line,.ot-sa-fade{position:absolute;inset:0;display:block;width:100%;height:100%;overflow:visible;pointer-events:none}\
.ot-sa-line path{fill:none;stroke:currentColor;stroke-width:2px;vector-effect:non-scaling-stroke;stroke-linecap:round;stroke-linejoin:round}\
.ot-sa-large .ot-sa-line path{stroke-width:2.25px}\
.ot-sa-line.ot-sa-past path{stroke:color-mix(in oklab,var(--sa-m) 42%,transparent);stroke-width:1.5px;stroke-dasharray:3 4}\
.ot-sa-rest{opacity:.28}\
.ot-sa-fade{opacity:.24;mask-image:linear-gradient(#000,transparent 96%)}\
.ot-sa-fade.ot-sa-soft{mask-image:linear-gradient(#000,transparent 96%),linear-gradient(90deg,#000 82%,transparent 97%);mask-composite:intersect}\
.ot-sa-bar{opacity:.34}\
.ot-sa-bar[data-lit]{opacity:1}\
.ot-sa-pos{color:var(--sa-good)}.ot-sa-neg{color:var(--sa-bad)}\
.ot-sa-bar.ot-sa-pos{opacity:.8}.ot-sa-bar.ot-sa-neg{opacity:.8}\
.ot-sa-wick{opacity:.7}\
.ot-sa-rule{fill:var(--sa-line)}\
.ot-sa-band{fill:var(--sa-m);opacity:.07}\
.ot-sa-aim{stroke:color-mix(in oklab,var(--sa-m) 50%,transparent);stroke-width:1px;stroke-dasharray:4 4}\
.ot-sa-spots text{fill:var(--sa-m);font-size:.6875rem;font-weight:600;font-variant-numeric:tabular-nums;stroke:var(--sa-p);stroke-width:3px;paint-order:stroke;stroke-linejoin:round}\
.ot-sa[data-filled] .ot-sa-spots text{stroke:none}\
.ot-sa-spots .ot-sa-low,.ot-sa-spots .ot-sa-tick,.ot-sa-spots .ot-sa-goal{fill:var(--sa-dim);font-weight:500}\
.ot-sa-spot,.ot-sa-tail{fill:currentColor;stroke:var(--sa-p);stroke-width:2px}\
.ot-sa[data-filled] :is(.ot-sa-spot,.ot-sa-tail){stroke:none}\
.ot-sa-ghost{fill:color-mix(in oklab,var(--sa-m) 55%,var(--sa-p));stroke:var(--sa-p);stroke-width:1.5px}\
.ot-sa-ping{fill:currentColor;opacity:.5;transform-box:fill-box;transform-origin:center}\
.ot-sa-hair{fill:color-mix(in oklab,var(--sa-m) 34%,transparent);transform:translateX(-.5px)}\
.ot-sa-zones{position:absolute;inset:0;display:flex}\
.ot-sa-zones[data-cut]{right:3%}\
.ot-sa-z{position:relative;flex:1 1 0;min-width:0}\
.ot-sa-zones[data-edge]>.ot-sa-z:is(:first-child,:last-child){flex-grow:.5}\
.ot-sa-zones[data-cut]>.ot-sa-z:last-child::after{content:\"\";position:absolute;inset-block:0;left:100%;width:1.25rem}\
.ot-sa-z>*{visibility:hidden;opacity:0}\
.ot-sa-z:hover>*{visibility:visible;opacity:1}\
.ot-sa-tip{position:absolute;bottom:calc(100% + .25rem);left:50%;translate:-50% 0;z-index:20;display:flex;align-items:baseline;gap:.4rem;width:max-content;max-width:15rem;padding:.3rem .55rem;border-radius:.55rem;background:var(--sa-m);color:var(--sa-p);font-size:.75rem;line-height:1.35;white-space:nowrap;pointer-events:none;font-variant-numeric:tabular-nums;box-shadow:0 .5rem 1.25rem -.5rem rgb(0 0 0/.4)}\
.ot-sa-tip b{font-weight:650}.ot-sa-when{opacity:.78}\
.ot-sa-tip[data-side=start]{left:0;translate:0 0}.ot-sa-tip[data-side=end]{left:auto;right:0;translate:0 0}\
@media(prefers-reduced-motion:no-preference){.ot-sa-ink{animation:ot-sa-wipe .9s cubic-bezier(.35,.1,.2,1)}\
.ot-sa-ink:has(.ot-sa-bar,.ot-sa-wick){animation:none}\
.ot-sa-fade{animation:ot-sa-in .9s .35s backwards}\
.ot-sa-bar{transform-box:fill-box;transform-origin:bottom;transition:y .45s cubic-bezier(.3,.9,.3,1),height .45s cubic-bezier(.3,.9,.3,1),opacity .15s}\
.ot-sa-bar.ot-sa-neg{transform-origin:top}\
.ot-sa-bars .ot-sa-bar{animation:ot-sa-grow .55s cubic-bezier(.25,1.1,.4,1) backwards}\
.ot-sa-bars .ot-sa-bar:nth-child(n+4){animation-delay:.05s}.ot-sa-bars .ot-sa-bar:nth-child(n+8){animation-delay:.1s}.ot-sa-bars .ot-sa-bar:nth-child(n+12){animation-delay:.15s}.ot-sa-bars .ot-sa-bar:nth-child(n+18){animation-delay:.2s}.ot-sa-bars .ot-sa-bar:nth-child(n+24){animation-delay:.25s}\
.ot-sa-line path,.ot-sa-fade path{transition:d .5s cubic-bezier(.3,.9,.3,1)}\
.ot-sa-spots>:is(text,circle){animation:ot-sa-in .4s .7s backwards}\
.ot-sa-spots.ot-sa-cursor>:is(text,circle){animation:none}\
.ot-sa-spots .ot-sa-ping{animation:ot-sa-ping 1.8s ease-out infinite}\
.ot-sa-tail{transition:cx .3s,cy .3s}}\
@media print{.ot-sa-zones{display:none}}";

const PLOT_MOVES: &str = "@keyframes ot-sa-wipe{from{clip-path:inset(-2rem 100% -2rem 0)}to{clip-path:inset(-2rem -1rem -2rem 0)}}\
@keyframes ot-sa-in{from{opacity:0}}\
@keyframes ot-sa-grow{from{transform:scaleY(0)}}";

const METERS: &str = ".ot-sa-meter{position:relative;display:grid;gap:.4rem;min-width:0}\
.ot-sa-flat{position:absolute;inset:0;display:block;width:100%;height:100%;overflow:visible;pointer-events:none}\
.ot-sa-ends{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:.125rem .75rem;color:var(--sa-dim);font-size:.75rem;font-variant-numeric:tabular-nums}\
.ot-sa-strong{color:var(--sa-m);font-weight:600;font-variant-numeric:tabular-nums}\
.ot-sa-ends>.ot-sa-strong{font-size:.8125rem}\
.ot-sa-rail{position:relative;display:block;height:.5rem;border-radius:99px;background:var(--sa-rail)}\
.ot-sa-rail>.ot-sa-flat:not(.ot-sa-pace){border-radius:inherit;overflow:hidden}\
.ot-sa-rail .ot-sa-fill{rx:.25rem}\
.ot-sa-pace rect{y:-4px;height:calc(100% + 8px);fill:var(--sa-m);stroke:var(--sa-p);stroke-width:4px;paint-order:stroke;rx:1px;transform:translateX(-1px)}\
.ot-sa-flat.ot-sa-split{position:relative;height:.625rem}\
.ot-sa-legend{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(11rem,100%),1fr));gap:.3rem 1.5rem;margin-top:.25rem;font-size:.8125rem}\
.ot-sa-legend li{display:flex;align-items:center;gap:.5rem;min-width:0}\
.ot-sa-key{display:inline-block;flex:none;width:.5rem;height:.5rem;border-radius:.1875rem;background:currentColor}\
.ot-sa-name{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--sa-dim)}\
.ot-sa-legend .ot-sa-name{flex:1 1 0}\
.ot-sa-of{min-width:2.5rem;text-align:end;color:var(--sa-dim);font-size:.75rem;font-variant-numeric:tabular-nums}\
.ot-sa-ring{position:relative;flex:none;width:4.75rem;aspect-ratio:1}\
[data-size=xs] .ot-sa-ring{width:3rem}[data-size=sm] .ot-sa-ring{width:3.75rem}[data-size=lg] .ot-sa-ring{width:6rem}[data-size=xl] .ot-sa-ring{width:7.5rem}\
.ot-sa[data-lay=compact] .ot-sa-ring{width:2.75rem}\
.ot-sa-ring svg{display:block;width:100%;height:100%}\
.ot-sa-track{stroke:var(--sa-rail);stroke-width:9px;fill:none}\
.ot-sa-arc{stroke:currentColor;stroke-width:9px;stroke-linecap:round;fill:none}\
.ot-sa-core{position:absolute;inset:0;display:grid;place-items:center;color:var(--sa-m)}\
.ot-sa-share{font-size:.875rem;font-weight:650;font-variant-numeric:tabular-nums}\
.ot-sa[data-lay=compact] .ot-sa-share{font-size:.6875rem}\
[data-size=lg] .ot-sa-share{font-size:1.125rem}[data-size=xl] .ot-sa-share{font-size:1.375rem}\
.ot-sa .ot-sa-ring.ot-sa-scored{width:5.5rem}.ot-sa-scored .ot-sa-v{font-size:1.625rem;line-height:1.1}\
.ot-sa[data-size=lg] .ot-sa-scored{width:7rem}.ot-sa[data-size=lg] .ot-sa-scored .ot-sa-v{font-size:2.125rem}\
@container(max-width:12.5rem){.ot-sa .ot-sa-row{gap:.625rem}.ot-sa .ot-sa-row .ot-sa-ring{width:3.5rem}.ot-sa .ot-sa-row .ot-sa-share{font-size:.75rem}}\
.ot-sa-dial{display:block}\
.ot-sa-gauge{position:relative;width:100%;max-width:15rem;margin-inline:auto}\
.ot-sa-gauge>svg{display:block;width:100%;overflow:visible}\
.ot-sa-gauge>.ot-sa-core{inset:auto 0 0;padding-bottom:.25rem}\
.ot-sa-gauge .ot-sa-track,.ot-sa-gauge .ot-sa-arc,.ot-sa-zone{stroke-width:14px;stroke-linecap:round;fill:none}\
.ot-sa-zone{stroke:currentColor;opacity:.26}.ot-sa-zone[data-lit]{opacity:1}\
.ot-sa-needle{color:var(--sa-m)}\
.ot-sa-pin{fill:var(--sa-p);stroke:var(--sa-m);stroke-width:4px}\
.ot-sa-gauge.ot-sa-needled>.ot-sa-core{position:static;padding:.125rem 0 0}\
.ot-sa-dial~.ot-sa-number,.ot-sa-dial~.ot-sa-below{justify-content:center;text-align:center}\
.ot-sa-funnel{position:relative;container-type:inline-size;display:grid;gap:.5rem;--sa-c:3}\
.ot-sa-funnel[data-count=\"1\"]{--sa-c:1}.ot-sa-funnel[data-count=\"2\"]{--sa-c:2}.ot-sa-funnel[data-count=\"4\"]{--sa-c:4}.ot-sa-funnel[data-count=\"5\"]{--sa-c:5}.ot-sa-funnel[data-count=\"6\"]{--sa-c:6}.ot-sa-funnel[data-count=\"7\"]{--sa-c:7}.ot-sa-funnel[data-count=\"8\"]{--sa-c:8}\
.ot-sa-funnel>ol{display:grid;gap:.5rem;order:-1}\
.ot-sa-funnel li{position:relative;display:grid;grid-template-columns:1fr auto 3rem;align-items:baseline;gap:.25rem .5rem;font-size:.8125rem}\
.ot-sa-funnel li>.ot-sa-flat{position:relative;grid-column:1/-1;height:.875rem}\
.ot-sa-kept{display:none;align-items:center;gap:.2rem;color:var(--sa-dim);font-size:.75rem;font-variant-numeric:tabular-nums}\
.ot-sa-kept svg{width:.75rem;height:.75rem}\
.ot-sa-flow{display:none;width:100%;height:5.5rem;opacity:.9}\
@container(min-width:27rem){.ot-sa-funnel>ol{grid-template-columns:repeat(var(--sa-c),1fr);gap:0}\
.ot-sa-funnel li{display:flex;flex-direction:column;align-items:flex-start;gap:.05rem;padding:0 .5rem .25rem .75rem;border-inline-start:1px solid var(--sa-line)}\
.ot-sa-funnel li:first-child{padding-inline-start:0;border:0}\
.ot-sa-funnel li>.ot-sa-flat,.ot-sa-funnel li>.ot-sa-of{display:none}\
.ot-sa-funnel li .ot-sa-name{max-width:100%}\
.ot-sa-funnel li .ot-sa-strong{font-size:1.125rem;letter-spacing:-.02em}\
.ot-sa-kept{display:inline-flex}.ot-sa-flow{display:block}}\
.ot-sa-flat.ot-sa-bullet{position:relative;height:1.5rem;border-radius:.375rem;overflow:hidden;background:var(--sa-rail)}\
.ot-sa-shade{fill:var(--sa-m);opacity:.2}.ot-sa-shade[data-l=\"1\"]{opacity:.12}.ot-sa-shade[data-l=\"2\"]{opacity:.05}.ot-sa-shade[data-l=\"3\"]{opacity:.02}\
.ot-sa-mark{fill:var(--sa-m);transform:translateX(-1.5px)}\
.ot-sa-people{flex:none;width:5.5rem}\
.ot-sa-people circle{opacity:.18}.ot-sa-people circle[data-lit]{opacity:1}\
.ot-sa-battery{flex:none;width:3.75rem}\
.ot-sa-case{stroke:color-mix(in oklab,var(--sa-m) 34%,transparent)}.ot-sa-cap{fill:color-mix(in oklab,var(--sa-m) 34%,transparent)}\
.ot-sa-thermo{position:relative;height:.625rem;margin-block:.25rem;border-radius:99px;background:linear-gradient(90deg,#38bdf8,#34d399 35%,#fbbf24 65%,#ef4444)}\
.ot-sa-thermo circle{fill:var(--sa-p);stroke:var(--sa-m);stroke-width:3px}\
.ot-sa-lights{display:inline-flex;gap:.25rem;flex:none;padding:.25rem .375rem;border-radius:99px;background:var(--sa-rail)}\
.ot-sa-lights i{width:.5rem;height:.5rem;border-radius:99px;background:currentColor;opacity:.2}\
.ot-sa-lights i[data-lit]{opacity:1;box-shadow:0 0 .4rem -.05rem currentColor}\
.ot-sa-rows{display:grid;font-size:.8125rem}\
.ot-sa-rows li{position:relative;display:flex;align-items:center;justify-content:space-between;gap:1rem;min-height:2rem}\
.ot-sa-rows:not([data-bars]) li+li{border-top:1px solid var(--sa-line)}\
.ot-sa-rows[data-bars]{gap:.25rem}\
.ot-sa-rows[data-bars] li{padding-inline:.6rem}\
.ot-sa-rows[data-bars] .ot-sa-flat{opacity:.15}.ot-sa-rows[data-bars] rect{rx:.4rem}\
.ot-sa-rows[data-bars] .ot-sa-name{color:var(--sa-m);z-index:1}\
.ot-sa-side{display:grid;gap:.125rem;font-size:.8125rem}.ot-sa-side+.ot-sa-side{text-align:end}\
.ot-sa-side .ot-sa-key{margin-inline-end:.4rem}\
.ot-sa-big{color:var(--sa-m);font-size:1.75rem;font-weight:650;letter-spacing:-.03em;line-height:1.15;font-variant-numeric:tabular-nums}\
.ot-sa-pair{display:grid;gap:.6rem;font-size:.8125rem}\
.ot-sa-pair li{display:grid;grid-template-columns:1fr auto;gap:.25rem .5rem}\
.ot-sa-pair .ot-sa-rail{grid-column:1/-1}\
.ot-sa-pair [data-old] .ot-sa-rail{opacity:.42}\
.ot-sa-days{display:flex;flex-wrap:wrap;gap:.375rem}\
.ot-sa-day{display:grid;justify-items:center;gap:.25rem;color:inherit}\
.ot-sa-day i{display:grid;place-items:center;width:1.625rem;height:1.625rem;border-radius:99px;background:var(--sa-rail)}\
.ot-sa-day[data-lit] i{background:currentColor}\
.ot-sa-day[data-today] i{box-shadow:0 0 0 2px var(--sa-p),0 0 0 3.5px var(--sa-line)}\
.ot-sa-day svg{width:.875rem;height:.875rem;color:var(--sa-p);stroke-width:3}\
.ot-sa-day small{color:var(--sa-dim);font-size:.6875rem}\
.ot-sa-time{display:grid;font-size:.8125rem}\
.ot-sa-time li{position:relative;display:flex;justify-content:space-between;gap:1rem;padding:0 0 .625rem 1.125rem;color:var(--sa-dim)}\
.ot-sa-time li:last-child{padding-bottom:0}\
.ot-sa-time li::before{content:\"\";position:absolute;left:0;top:.35rem;width:.5rem;height:.5rem;border-radius:99px;background:var(--sa-m)}\
.ot-sa-time li:not(:last-child)::after{content:\"\";position:absolute;left:.21875rem;top:1.05rem;bottom:-.1rem;width:1px;background:var(--sa-line)}\
.ot-sa-time .ot-sa-name{color:var(--sa-m)}\
.ot-sa-grade{color:var(--sa-m);font-size:1.125rem;font-weight:650;letter-spacing:-.02em}\
.ot-sa-clock{display:flex;gap:.375rem}\
.ot-sa-tile{display:grid;justify-items:center;gap:.125rem;min-width:3.25rem;padding:.5rem .375rem .4rem;border-radius:.75rem;background:var(--sa-rail);color:var(--sa-m);font-size:1.5rem;letter-spacing:-.02em}\
.ot-sa-tile small{color:var(--sa-dim);font-size:.6875rem;font-weight:500;letter-spacing:0}\
.ot-sa-heat{display:grid;grid-template-rows:repeat(7,1fr);grid-auto-flow:column;grid-auto-columns:minmax(0,1.125rem);gap:3px}\
.ot-sa-heat i{aspect-ratio:1;border-radius:.1875rem;background:var(--sa-rail)}\
.ot-sa-heat i[data-l=\"1\"]{background:color-mix(in oklab,currentColor 28%,transparent)}.ot-sa-heat i[data-l=\"2\"]{background:color-mix(in oklab,currentColor 50%,transparent)}.ot-sa-heat i[data-l=\"3\"]{background:color-mix(in oklab,currentColor 74%,transparent)}.ot-sa-heat i[data-l=\"4\"]{background:currentColor}\
@media(prefers-reduced-motion:no-preference){.ot-sa-arc{transition:stroke-dasharray .7s cubic-bezier(.3,.9,.3,1);animation:ot-sa-sweep 1s cubic-bezier(.3,.7,.2,1)}\
.ot-sa-needle{transition:transform .8s cubic-bezier(.3,1.3,.4,1);animation:ot-sa-needle 1s cubic-bezier(.3,1.25,.4,1)}\
.ot-sa-fill{transition:width .6s cubic-bezier(.3,.9,.3,1)}\
.ot-sa-rail>.ot-sa-flat:not(.ot-sa-pace),.ot-sa-split,.ot-sa-bullet .ot-sa-fill,.ot-sa-rows .ot-sa-flat,.ot-sa-flow{animation:ot-sa-open .8s cubic-bezier(.3,.7,.2,1)}\
.ot-sa-pace,.ot-sa-mark{animation:ot-sa-show .4s .6s backwards}\
.ot-sa-day[data-lit] i{animation:ot-sa-pop .35s cubic-bezier(.3,1.4,.5,1) backwards}\
.ot-sa-day:nth-child(2) i{animation-delay:.05s}.ot-sa-day:nth-child(3) i{animation-delay:.1s}.ot-sa-day:nth-child(4) i{animation-delay:.15s}.ot-sa-day:nth-child(5) i{animation-delay:.2s}.ot-sa-day:nth-child(6) i{animation-delay:.25s}.ot-sa-day:nth-child(n+7) i{animation-delay:.3s}\
.ot-sa-thermo circle{transition:cx .6s cubic-bezier(.3,.9,.3,1)}}\
@media(forced-colors:active){.ot-sa-rail,.ot-sa-thermo,.ot-sa-bullet,.ot-sa-day i{border:1px solid CanvasText}.ot-sa-key,.ot-sa-lights i,.ot-sa-heat i,.ot-sa-thermo{forced-color-adjust:none}}\
@media print{.ot-sa-rail,.ot-sa-heat i,.ot-sa-day i,.ot-sa-key,.ot-sa-thermo{print-color-adjust:exact}}";

const METER_MOVES: &str = "@keyframes ot-sa-sweep{from{stroke-dasharray:0 200}}\
@keyframes ot-sa-needle{from{transform:rotate(-90deg)}}\
@keyframes ot-sa-open{from{clip-path:inset(0 100% 0 0)}to{clip-path:inset(0)}}\
@keyframes ot-sa-show{from{opacity:0}}\
@keyframes ot-sa-pop{from{scale:0}}";

const RICH: &str = ".ot-sa-pad{position:absolute;inset:0;border-radius:.375rem;touch-action:pan-y;cursor:crosshair}\
.ot-sa-pad:has(.ot-sa-hand:focus-visible){outline:2px solid currentColor;outline-offset:-3px}\
.ot-sa-hand{position:absolute;inset:0;width:100%;height:100%;margin:0;opacity:0;appearance:none;background:none;touch-action:pan-y;cursor:crosshair}\
.ot-sa-hand::-webkit-slider-runnable-track{height:100%;appearance:none}\
.ot-sa-hand::-webkit-slider-thumb{width:1px;height:100%;appearance:none}\
.ot-sa-hand::-moz-range-thumb{width:1px;height:100%;border:0}\
@media(hover:hover){.ot-sa-hand{pointer-events:none}}\
.ot-sa-cursor{opacity:0}\
.ot-sa-cursor[data-on]{opacity:1}\
.ot-sa-tabs{position:relative;display:grid;grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);padding:3px;border-radius:.7rem;background:var(--sa-rail);--sa-at:0;--sa-c:2}\
.ot-sa-tabs::before{content:\"\";position:absolute;inset-block:3px;inset-inline-start:3px;width:calc((100% - 6px)/var(--sa-c));border-radius:.5rem;background:color-mix(in oklab,var(--sa-m) 8%,var(--sa-p));background:var(--sa-thumb,var(--sa-p));box-shadow:0 1px 3px rgb(0 0 0/.16),0 0 0 .5px var(--sa-line);translate:calc(var(--sa-at)*100%) 0}\
[dir=rtl] .ot-sa-tabs::before{translate:calc(var(--sa-at)*-100%) 0}\
.ot-sa-tabs label{position:relative;display:grid;place-items:center;min-height:1.75rem;padding-inline:.25rem;border-radius:.5rem;color:var(--sa-dim);font-size:.75rem;font-weight:600;cursor:pointer;user-select:none;transition:color .15s}\
.ot-sa-tabs label:is(:hover,[data-on]){color:var(--sa-m)}\
.ot-sa[data-filled] .ot-sa-tabs{--sa-thumb:color-mix(in oklab,var(--sa-m) 24%,transparent)}\
.ot-sa-tabs span{max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}\
.ot-sa-edit{display:flex;align-items:center;gap:.75rem}.ot-sa-edit>.ot-sa-text{align-self:center;white-space:nowrap}\
.ot-sa-field{width:100%;max-width:9rem;height:2.25rem;padding-inline:.625rem;border-radius:.6rem;border:1px solid color-mix(in oklab,var(--sa-m) 45%,transparent);background:transparent;color:var(--sa-m);font-size:1rem;font-weight:600;font-variant-numeric:tabular-nums}\
@media(min-width:40rem){.ot-sa-field{font-size:.875rem}}\
@media(prefers-reduced-motion:no-preference){.ot-sa-cursor{transition:opacity .15s}\
.ot-sa-cursor .ot-sa-tail,.ot-sa-cursor .ot-sa-ghost{transition:cx .09s linear,cy .09s linear}\
.ot-sa-cursor .ot-sa-hair{transition:x .09s linear}\
.ot-sa-tabs::before{transition:translate .35s cubic-bezier(.3,1.15,.4,1)}\
.ot-sa:has(.ot-sa-cursor[data-on]) .ot-sa-d::before{transition-duration:.18s}\
.ot-sa-edit{animation:ot-sa-drop .2s ease-out}}";

const RICH_MOVES: &str = "@keyframes ot-sa-drop{from{opacity:0;translate:0 -.25rem}}";

const LAYOUT: &str = ".ot-sa:is([data-lay=split],[data-lay=compact],[data-lay=aside],[data-lay=score])>:not(.ot-sa-words,.ot-sa-plot,.ot-sa-ring,.ot-sa-tile,span,style){flex:1 1 100%}\
.ot-sa[data-lay=compact]>.ot-sa-words,.ot-sa[data-lay=ticker]>.ot-sa-words{gap:.125rem;flex:1 1 5rem}\
.ot-sa[data-lay=compact]>.ot-sa-plot,.ot-sa[data-lay=ticker]>.ot-sa-plot{flex:0 1 5.5rem;min-width:3.5rem;height:2.25rem}\
.ot-sa[data-lay=ticker]>.ot-sa-number{flex:none;flex-direction:column;align-items:flex-end;gap:.2rem}\
.ot-sa[data-lay=split]>.ot-sa-words{flex:1 1 9rem}\
.ot-sa[data-lay=split]>.ot-sa-plot{flex:1 1 9rem;min-width:0;height:5rem;margin:0}\
.ot-sa[data-lay=aside]>.ot-sa-words{flex:1 1 7rem}.ot-sa[data-lay=aside]>.ot-sa-plot{flex:0 1 7rem;height:3rem;margin:0}\
.ot-sa[data-lay=score]>.ot-sa-words{flex:1 1 8rem;gap:.25rem}\
.ot-sa[data-lay=inline] .ot-sa-head,.ot-sa[data-lay=inline] .ot-sa-number{flex:none;align-items:center;gap:.4rem}\
.ot-sa[data-lay=inline]>.ot-sa-plot{flex:none;width:4rem;height:1.5rem}\
.ot-sa[data-lay=tile]{min-height:9.5rem}\
.ot-sa[data-lay=tile]>.ot-sa-words{position:relative;z-index:1;pointer-events:none}\
.ot-sa[data-lay=tile]>.ot-sa-words :is(button,a,label){pointer-events:auto}\
.ot-sa[data-lay=tile]>.ot-sa-plot{position:absolute;inset:auto 0 0;height:58%;margin:0;border-end-start-radius:inherit;border-end-end-radius:inherit}\
.ot-sa[data-lay=tile]>.ot-sa-plot>.ot-sa-ink{overflow:clip}\
.ot-sa[data-lay=hero]{padding-top:clamp(1.25rem,5cqi,2.5rem)}\
.ot-sa[data-lay=hero]>.ot-sa-plot{height:9rem}.ot-sa[data-lay=hero]>.ot-sa-plot:has(.ot-sa-pad){height:13rem}";

const SET: &str = ".ot-sa-set{position:relative;container-type:inline-size;contain-intrinsic-inline-size:18rem}\
.ot-sa-list{display:grid;grid-template-columns:minmax(0,1fr);margin:0;padding:0;list-style:none}\
.ot-sa-list>li{position:relative;display:grid;min-width:0}\
.ot-sa-list>li>.ot-sa{height:100%}\
.ot-sa-clip .ot-sa-list>li>.ot-sa{padding:1.125rem 1.25rem}\
[data-size=xs] .ot-sa-clip .ot-sa-list>li>.ot-sa,[data-size=sm] .ot-sa-clip .ot-sa-list>li>.ot-sa{padding:.75rem 1rem}\
[data-size=lg] .ot-sa-clip .ot-sa-list>li>.ot-sa,[data-size=xl] .ot-sa-clip .ot-sa-list>li>.ot-sa{padding:1.5rem 1.75rem}\
.ot-sa-clip>.ot-sa-list>li::before{content:\"\";position:absolute;inset-block:1.125rem;inset-inline-start:0;width:1px;background:var(--sa-line)}\
.ot-sa-clip>.ot-sa-list>li::after{content:\"\";position:absolute;inset-inline:1.25rem;top:0;height:1px;background:var(--sa-line)}\
:is([data-kind=grid],[data-kind=bento])>.ot-sa-list{gap:.875rem}\
[data-kind=band]>.ot-sa-list{gap:2rem 1.5rem}\
[data-kind=band] .ot-sa.ot-sa{--sa-f:clamp(2.25rem,22cqi,3.75rem)}[data-kind=band] .ot-sa-v{line-height:1.1;font-weight:650}\
[data-kind=strip]>.ot-sa-list{display:flex;gap:.75rem;overflow-x:auto;scroll-snap-type:x proximity;scrollbar-width:none;padding:.25rem .125rem 1rem;border-radius:.75rem}\
[data-kind=strip]>.ot-sa-list>li{flex:1 0 min(14rem,78cqi);scroll-snap-align:start}\
[data-kind=strip]>.ot-sa-list:focus-visible,.ot-sa-sheet:focus-visible{outline:2px solid var(--sa-m);outline-offset:2px}\
.ot-sa-belt{display:flex;overflow:hidden;mask-image:linear-gradient(90deg,transparent,#000 2.5rem,#000 calc(100% - 2.5rem),transparent)}\
.ot-sa-run{display:flex;flex:none;align-items:center;justify-content:space-around;min-width:100%;padding-block:.75rem;list-style:none}\
.ot-sa-run>li{flex:none;padding-inline:1.25rem;border-inline-end:1px solid var(--sa-line)}\
.ot-sa-sheet{overflow-x:auto;border-radius:inherit}\
.ot-sa-sheet table{width:100%;border-collapse:collapse;font-size:.875rem;font-variant-numeric:tabular-nums}\
.ot-sa-sheet :is(th,td){padding:.75rem 1rem;text-align:end;white-space:nowrap;vertical-align:middle}\
.ot-sa-sheet :is(th,td):first-child{text-align:start;padding-inline-start:1.25rem}\
.ot-sa-sheet :is(th,td):last-child{padding-inline-end:1.25rem}\
.ot-sa-sheet thead th{color:var(--sa-dim);font-size:.75rem;font-weight:500;padding-block:.625rem}\
.ot-sa-sheet tbody tr{border-top:1px solid var(--sa-line);transition:background-color .15s}\
.ot-sa-sheet tbody tr:hover{background:color-mix(in oklab,var(--sa-m) 3%,transparent)}\
.ot-sa-sheet .ot-sa-v{color:var(--sa-m);font-weight:600}\
.ot-sa-sheet .ot-sa-chart{width:9rem}.ot-sa-sheet .ot-sa-plot{width:7rem;height:1.75rem;margin-inline-start:auto}\
.ot-sa-cellname{display:grid;align-items:center;column-gap:.6rem;font-weight:500;color:var(--sa-m)}\
.ot-sa-cellname:has(.ot-sa-mini){grid-template-columns:auto 1fr}\
.ot-sa-mini~*{grid-column:2}\
.ot-sa-cellname small{color:var(--sa-dim);font-size:.75rem;font-weight:400}\
.ot-sa-mini{color:var(--sa-dim);grid-row:span 2}.ot-sa-mini svg{width:1rem;height:1rem}\
@container(max-width:28rem){.ot-sa-sheet .ot-sa-chart{display:none}.ot-sa-sheet :is(th,td){padding-inline:.5rem}}\
.ot-sa-choice{display:grid;grid-auto-flow:column;grid-auto-columns:minmax(8.75rem,1fr);overflow-x:auto;scrollbar-width:none;border-bottom:1px solid var(--sa-line);border-start-start-radius:inherit;border-start-end-radius:inherit}\
.ot-sa-choice>.ot-sa{padding:1rem 1.25rem;cursor:pointer;border-radius:0}\
.ot-sa-choice>.ot-sa+.ot-sa{border-inline-start:1px solid var(--sa-line)}\
.ot-sa-choice>.ot-sa:first-child{border-start-start-radius:inherit}.ot-sa-choice>.ot-sa:last-child{border-start-end-radius:inherit}\
.ot-sa-choice>.ot-sa:focus-visible{outline:2px solid var(--sa-m);outline-offset:-4px;border-radius:.75rem}\
.ot-sa-choice>.ot-sa:not([aria-selected=true]):hover{background:color-mix(in oklab,var(--sa-m) 2.5%,transparent)}\
.ot-sa-choice>.ot-sa[aria-selected=true]{background:color-mix(in oklab,var(--sa-m) 2.5%,transparent)}\
.ot-sa-choice>.ot-sa::after{content:\"\";position:absolute;inset-inline:0;bottom:0;height:2px;background:var(--sa-m);scale:0 1}\
.ot-sa-choice>.ot-sa[aria-selected=true]::after{scale:1 1}\
.ot-sa-choice .ot-sa-number{flex-direction:column;align-items:flex-start;gap:.3rem}\
.ot-sa-choice :is(.ot-sa-words,.ot-sa-head,.ot-sa-number,.ot-sa-below){width:100%}\
.ot-sa-panel{padding:1rem 1.25rem 1.25rem}\
.ot-sa-stage{padding-inline-end:2.5rem}\
.ot-sa-axis{display:block;width:100%;height:1.125rem;margin-top:.25rem;overflow:visible;font-size:.6875rem;font-variant-numeric:tabular-nums}\
.ot-sa-axis text{fill:var(--sa-dim)}\
.ot-sa-past-key{display:flex;align-items:center;gap:.4rem;color:var(--sa-dim);font-size:.75rem}\
.ot-sa-past-key i{width:.875rem;height:0;border-top:2px solid currentColor;border-radius:1px}\
.ot-sa-past-key span+i{margin-inline-start:.625rem}\
.ot-sa-past-key .ot-sa-dash{height:2px;border:0;background:repeating-linear-gradient(90deg,currentColor 0 3px,transparent 3px 6px)}\
[data-rise]>*>.ot-sa-list>li:nth-child(2),[data-rise]>.ot-sa-list>li:nth-child(2){animation-delay:.07s}\
[data-rise]>*>.ot-sa-list>li:nth-child(3),[data-rise]>.ot-sa-list>li:nth-child(3){animation-delay:.14s}\
[data-rise]>*>.ot-sa-list>li:nth-child(4),[data-rise]>.ot-sa-list>li:nth-child(4){animation-delay:.21s}\
[data-rise]>*>.ot-sa-list>li:nth-child(n+5),[data-rise]>.ot-sa-list>li:nth-child(n+5){animation-delay:.28s}\
@media(prefers-reduced-motion:no-preference){[data-rise] .ot-sa-list>li{animation-name:ot-sa-rise;animation-duration:.55s;animation-timing-function:cubic-bezier(.2,.8,.3,1);animation-fill-mode:backwards}\
.ot-sa-choice>.ot-sa::after{transition:scale .3s cubic-bezier(.3,1.1,.4,1)}\
.ot-sa-run{animation:ot-sa-run 36s linear infinite}\
.ot-sa-belt:is(:hover,:focus-within) .ot-sa-run{animation-play-state:paused}}\
@media(prefers-reduced-motion:reduce){.ot-sa-belt{overflow-x:auto}.ot-sa-run[aria-hidden]{display:none}}\
@media print{[data-kind=strip]>.ot-sa-list{flex-wrap:wrap}.ot-sa-list>li{break-inside:avoid}}";

const SET_MOVES: &str = "@keyframes ot-sa-rise{from{opacity:0;translate:0 .9rem}}@keyframes ot-sa-run{to{translate:-100% 0}}";

const SKINS: [(&str, &str); 9] = [
    ("neon", "&{border:1px solid color-mix(in oklab,var(--sa-h) 70%,transparent);background:color-mix(in oklab,var(--sa-h) 7%,var(--sa-p));box-shadow:0 0 1.75rem -.35rem color-mix(in oklab,var(--sa-h) 55%,transparent),inset 0 0 1.5rem -.5rem color-mix(in oklab,var(--sa-h) 45%,transparent)}& .ot-sa-v{filter:drop-shadow(0 0 .3em color-mix(in oklab,var(--sa-h) 55%,transparent))}& .ot-sa-line:not(.ot-sa-past){filter:drop-shadow(0 0 4px color-mix(in oklab,var(--sa-h) 70%,transparent))}"),
    ("aurora", "&{border:1px solid var(--sa-line);background:radial-gradient(70% 90% at 8% 0%,color-mix(in oklab,var(--sa-h) 26%,transparent),transparent 70%),radial-gradient(60% 80% at 95% 10%,rgb(99 102 241/.2),transparent 70%),radial-gradient(70% 70% at 60% 110%,rgb(45 212 191/.2),transparent 70%),var(--sa-p)}"),
    ("clay", "&{background:color-mix(in oklab,var(--sa-h) 14%,var(--sa-p));box-shadow:inset 0 .3rem .5rem rgb(255 255 255/.28),inset 0 -.45rem .8rem color-mix(in oklab,var(--sa-h) 18%,transparent),0 1.1rem 1.8rem -.9rem color-mix(in oklab,var(--sa-h) 45%,rgb(0 0 0/.3))}"),
    ("crystal", "&{border:1px solid color-mix(in oklab,var(--sa-h) 26%,transparent);background:linear-gradient(165deg,color-mix(in oklab,var(--sa-h) 3%,var(--sa-p)),color-mix(in oklab,var(--sa-h) 17%,var(--sa-p)));box-shadow:inset 0 1px 0 rgb(255 255 255/.5),0 1rem 2rem -1.2rem var(--sa-h)}"),
    ("holo", "&{border:1px solid transparent;background:linear-gradient(115deg,rgb(103 232 249/.14),rgb(240 171 252/.16) 50%,rgb(252 211 77/.14)) padding-box,linear-gradient(var(--sa-p),var(--sa-p)) padding-box,linear-gradient(115deg,#22d3ee,#818cf8,#e879f9,#fb7185,#fbbf24) border-box}"),
    ("terminal", "&{border:1px solid color-mix(in oklab,var(--sa-h) 40%,#0c0a09);background:repeating-linear-gradient(transparent 0 2px,rgb(255 255 255/.022) 2px 3px),#0c0a09;color:color-mix(in oklab,var(--sa-h) 50%,#fff);font-family:ui-monospace,SFMono-Regular,Menlo,monospace;--sa-m:color-mix(in oklab,var(--sa-h) 40%,#fff);--sa-p:#0c0a09}"),
    ("sketch", "&{border:2px solid color-mix(in oklab,var(--sa-h) 65%,var(--sa-m));border-radius:2.2rem .8rem 1.9rem 1rem/1rem 2rem .9rem 2.1rem;background:repeating-linear-gradient(-52deg,color-mix(in oklab,var(--sa-h) 8%,transparent) 0 1.5px,transparent 1.5px 8px),var(--sa-p)}"),
    ("metal", "&{background:linear-gradient(172deg,color-mix(in oklab,var(--sa-m) 4%,var(--sa-p)),color-mix(in oklab,color-mix(in oklab,var(--sa-h) 30%,#a8a29e) 34%,var(--sa-p)) 48%,color-mix(in oklab,color-mix(in oklab,var(--sa-h) 30%,#a8a29e) 24%,var(--sa-p)) 53%,color-mix(in oklab,var(--sa-m) 5%,var(--sa-p)));box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--sa-m) 26%,transparent),inset 0 1.5px 0 1px rgb(255 255 255/.4),0 .6rem 1.2rem -.7rem rgb(0 0 0/.5)}"),
    ("paper", "&{border-radius:.25rem;background:linear-gradient(color-mix(in oklab,#fcd34d 13%,var(--sa-p)),color-mix(in oklab,#fcd34d 7%,var(--sa-p)));box-shadow:0 1px 1px rgb(0 0 0/.12),0 .6rem 1rem -.8rem rgb(0 0 0/.5),0 3px 0 -1px var(--sa-p),0 3px 0 0 var(--sa-line),0 6px 0 -2px var(--sa-p),0 6px 0 -1px var(--sa-line)}"),
];

fn count(name: &str, own: &str, last: usize) -> String {
    (0..=last).map(|at| format!("{name}=\"{at}\"]{{--{own}:{at}}}")).collect()
}

fn close(css: &str, open: usize) -> usize {
    let mut depth = 0;
    for (at, byte) in css.bytes().enumerate().skip(open) {
        match byte {
            b'{' => depth += 1,
            b'}' if depth == 1 => return at,
            b'}' => depth -= 1,
            _ => {}
        }
    }
    css.len()
}

pub fn worn(text: &str) -> impl Iterator<Item = &str> {
    text.split("ot-sa-").skip(1).map(|rest| rest.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '-').next().unwrap_or(""))
}

pub fn only(css: &str, seen: &BTreeSet<String>) -> String {
    let (mut out, mut from) = (String::new(), 0);
    while let Some(open) = css[from..].find('{').map(|at| at + from) {
        let end = close(css, open);
        let (head, body) = (&css[from..open], css.get(open + 1..end).unwrap_or(""));
        from = (end + 1).min(css.len());
        if ["@layer", "@media", "@container", "@supports"].iter().any(|kind| head.starts_with(kind)) {
            let inner = only(body, seen);
            if !inner.is_empty() {
                out.push_str(&format!("{head}{{{inner}}}"));
            }
        } else if head.starts_with('@') || head.contains(":not(.ot-sa-") || !head.contains(".ot-sa-") || worn(head).any(|class| seen.contains(class)) {
            out.push_str(&format!("{head}{{{body}}}"));
        }
    }
    out
}

pub fn base() -> String {
    let fits: String = (6..=24).map(|long| format!("[data-long=\"{long}\"]{{--sa-w:{:.1}cqi}}", 165.0 / long as f64)).collect();
    format!("{MOVES}@keyframes ot-sa-lit{{from{{opacity:.28}}}}{}", layered(&format!("{BASE}{}{fits}", count(".ot-sa-d[data-n", "sa-i", 19))))
}

pub fn plot() -> String {
    format!("{PLOT_MOVES}{}", layered(PLOT))
}

pub fn meters() -> String {
    format!("{METER_MOVES}{}", layered(METERS))
}

pub fn rich() -> String {
    format!("{RICH_MOVES}{}", layered(&format!("{RICH}{}{}", count(".ot-sa-tabs[data-at", "sa-at", 11), count(".ot-sa-tabs[data-count", "sa-c", 12))))
}

pub fn layout() -> String {
    layered(LAYOUT)
}

fn columns(list: &str, lines: bool, across: usize) -> String {
    let mut css = format!("{list}{{grid-template-columns:repeat({across},minmax(0,1fr))}}{list}>li:last-child:nth-child(n){{grid-column:auto}}");
    for over in 1..across {
        css.push_str(&format!("{list}>li:last-child:nth-child({across}n+{over}){{grid-column:span {}}}", across + 1 - over));
    }
    if lines {
        css.push_str(&format!(".ot-sa-clip>{list}>li:nth-child({across}n+1)::before,.ot-sa-clip>{list}>li:nth-child(-n+{across})::after{{display:none}}.ot-sa-clip>{list}>li:nth-child(n+{})::after,.ot-sa-clip>{list}>li:not(:nth-child({across}n+1))::before{{display:block}}", across + 1));
    }
    css
}

pub fn set() -> String {
    let mut css = SET.to_string();
    css.push_str(".ot-sa-clip>.ot-sa-list>li::before,.ot-sa-clip>.ot-sa-list>li:first-child::after{display:none}");
    css.push_str("@container(min-width:20rem){");
    css.push_str(&columns(".ot-sa-list:not([data-count=\"1\"])", true, 2));
    css.push('}');
    for (from, sizes) in [
        ("40rem", [2, 3, 4, 3, 3, 4, 4, 3, 5, 4, 4]),
        ("60rem", [2, 3, 4, 5, 6, 4, 4, 3, 5, 6, 6]),
    ] {
        css.push_str(&format!("@container(min-width:{from}){{"));
        for (at, across) in sizes.into_iter().enumerate() {
            css.push_str(&columns(&format!(".ot-sa-list[data-count=\"{}\"]", at + 2), true, across));
        }
        css.push('}');
    }
    css.push_str("@container(min-width:40rem){");
    for across in 1..=8 {
        css.push_str(&columns(&format!(".ot-sa-list.ot-sa-list[data-columns=\"{across}\"]"), true, across));
    }
    css.push('}');
    css.push_str("@container(min-width:20rem){[data-kind=bento]>.ot-sa-list.ot-sa-list>li:first-child{grid-column:1/-1}[data-kind=bento]>.ot-sa-list.ot-sa-list>li:last-child{grid-column:auto}}\
@container(min-width:40rem){[data-kind=bento]>.ot-sa-list.ot-sa-list{grid-template-columns:repeat(4,minmax(0,1fr));grid-auto-flow:dense}\
[data-kind=bento]>.ot-sa-list.ot-sa-list>li:first-child{grid-column:span 2;grid-row:span 2}\
[data-kind=bento]>.ot-sa-list.ot-sa-list>li:first-child .ot-sa-plot{height:auto;flex:1 1 9rem}}");
    format!("{SET_MOVES}{}", layered(&css))
}

pub fn hue(color: Color) -> String {
    let name = named(color);
    layered(&format!("[data-sa={name}]{{--sa-h:{}}}", hex(name)))
}

pub fn skin(name: &str) -> String {
    SKINS.iter().find(|(known, _)| *known == name).map_or(String::new(), |(_, css)| layered(&css.replace('&', &format!(".ot-sa[data-sa-skin={name}]"))))
}
