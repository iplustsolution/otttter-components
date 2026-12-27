use super::badge_css::layered;
use super::stat::slim;
use super::{stat_css, Kid, Part};
use crate::kit::many_css::hex;
use crate::Color;

pub use crate::kit::many_css::hue as named;

const SPRING: &str = "linear(0,.34 8%,.86 19%,1.05 29%,1.07 36%,1.015 52%,.995 68%,1)";

const BASE: &str = ".ot-pr,.ot-pr-set{--pr-dim:color-mix(in oklab,var(--pr-m) 68%,transparent);--pr-line:color-mix(in oklab,var(--pr-m) 11%,transparent);--pr-rail:color-mix(in oklab,var(--pr-m) 7%,transparent);--pr-a:color-mix(in oklab,var(--pr-h) 58%,var(--pr-mix));--pr-tint:color-mix(in oklab,var(--pr-h) 13%,transparent);text-align:start}\
.ot-pr{--pr-f:2.75rem;isolation:isolate}\
.ot-pr[data-size=xs]{--pr-f:1.75rem}.ot-pr[data-size=sm]{--pr-f:2.25rem}.ot-pr[data-size=lg]{--pr-f:3.25rem}.ot-pr[data-size=xl]{--pr-f:4rem}\
.ot-pr:is([data-lay=compact],[data-lay=row]){--pr-f:1.875rem}\
.ot-pr[data-filled]{--pr-a:var(--pr-m);--pr-tint:color-mix(in oklab,var(--pr-m) 18%,transparent);--pr-dim:color-mix(in oklab,var(--pr-m) 88%,transparent);--pr-line:color-mix(in oklab,var(--pr-m) 26%,transparent);--pr-rail:color-mix(in oklab,var(--pr-m) 22%,transparent)}\
div.ot-pr{display:flex;flex-direction:column}\
.ot-pr:has(.ot-pr-info:is(:hover,:focus-visible)){z-index:20}\
.ot-pr-top{display:flex;flex-direction:column;gap:.375rem;min-width:0}\
.ot-pr-row{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:.25rem .75rem;min-height:1.75rem}\
.ot-pr-name{min-width:0;font-size:1.0625rem;font-weight:600;line-height:1.5;letter-spacing:-.012em;overflow-wrap:anywhere}\
.ot-pr-text{color:var(--pr-dim);font-size:.875rem;line-height:1.5;text-wrap:pretty}\
.ot-pr-cost{container-type:inline-size;min-width:0;margin-top:1.25rem}\
.ot-pr-line{--pr-s:min(var(--pr-f),var(--pr-w,30cqi));display:grid;grid-auto-flow:column;grid-auto-columns:max-content;align-content:end;align-items:baseline;gap:.375rem;height:calc(var(--pr-f)*1.2);white-space:nowrap}\
.ot-pr-price{font-size:var(--pr-s);line-height:1.2}\
.ot-pr-price[data-text]{letter-spacing:-.035em}\
.ot-pr-from,.ot-pr-per{color:var(--pr-dim);font-size:.875rem;font-weight:500}\
.ot-pr-below,.ot-pr-each{display:flex;align-items:center;gap:.5rem;min-width:0;min-height:1.5rem;color:var(--pr-dim);font-size:.8125rem;line-height:1.5rem}\
div.ot-pr .ot-pr-below{flex-wrap:wrap}\
.ot-pr-below{margin-top:.25rem}\
.ot-pr-billed{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}\
.ot-pr-act{display:grid;grid-template-columns:minmax(0,1fr);align-content:start;gap:.625rem;margin-top:1.25rem;min-width:0}\
.ot-pr-go{min-width:0;overflow-wrap:anywhere}.ot-pr-go svg{flex:none;width:1rem;height:1rem}\
.ot-pr-under{color:var(--pr-dim);font-size:.75rem;line-height:1.25rem;text-align:center;text-wrap:balance}\
.ot-pr-rest{display:grid;gap:1rem;margin-top:1.5rem;padding-top:1.375rem;border-top:1px solid var(--pr-line)}\
.ot-pr-lead{font-size:.8125rem;font-weight:600;line-height:1.5}\
.ot-pr[data-center]{text-align:center}\
.ot-pr[data-center] :is(.ot-pr-top){align-items:center}.ot-pr[data-center] :is(.ot-pr-row,.ot-pr-line,.ot-pr-below,.ot-pr-each){justify-content:center}\
.ot-pr[data-off] :is(.ot-pr-price,.ot-pr-name){opacity:.62}\
@media(prefers-reduced-motion:no-preference){.ot-pr-price{transition:font-size .45s cubic-bezier(.32,.72,0,1)}}\
@media(forced-colors:active){.ot-pr[data-popular],.ot-pr[data-picked]{outline:2px solid Highlight}}\
@media print{.ot-pr{break-inside:avoid}.ot-pr-beam{display:none}}";

const BLOCKS: [(&str, &str); 21] = [
    ("ot-pr-was", ".ot-pr-was{color:var(--pr-dim);font-size:calc(var(--pr-s)*.42);font-weight:500;letter-spacing:-.02em;text-decoration-thickness:1.5px;text-decoration-color:color-mix(in oklab,var(--pr-m) 45%,transparent)}\
@media(prefers-reduced-motion:no-preference){.ot-pr-was{transition:opacity .35s,translate .35s;@starting-style{opacity:0;translate:-.35rem 0}}}"),
    ("ot-pr-save", ".ot-pr-save{flex:none;padding:0 .5rem;border-radius:99px;background:var(--pr-tint);color:var(--pr-a);font-size:.75rem;font-weight:600;line-height:1.375rem}\
@media(prefers-reduced-motion:no-preference){.ot-pr-save{transition:opacity .35s,scale .45s SPRING;@starting-style{opacity:0;scale:.8}}}"),
    ("ot-pr-ends", ".ot-pr-ends{display:inline-flex;align-items:center;gap:.3rem;color:var(--pr-a);font-weight:600}.ot-pr-ends svg{width:.875rem;height:.875rem}"),
    ("ot-pr-badge", ".ot-pr-badge{display:inline-flex;flex:none;align-items:center;max-width:100%;padding:0 .625rem;border-radius:99px;background:var(--pr-tint);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--pr-a) 22%,transparent);color:var(--pr-a);font-size:.75rem;font-weight:600;line-height:1.5rem}"),
    ("ot-pr-icon", ".ot-pr-icon{display:grid;place-items:center;width:2.75rem;height:2.75rem;margin-bottom:.5rem;border-radius:.875rem;background:linear-gradient(160deg,color-mix(in oklab,var(--pr-h) 20%,transparent),color-mix(in oklab,var(--pr-h) 8%,transparent));box-shadow:inset 0 1px 0 rgb(255 255 255/.25),inset 0 0 0 1px color-mix(in oklab,var(--pr-h) 18%,transparent);color:var(--pr-a);font-size:1.25rem}.ot-pr-icon svg{width:1.25rem;height:1.25rem}\
.ot-pr[data-filled] .ot-pr-icon{background:var(--pr-tint)}"),
    ("ot-pr-art", ".ot-pr-art{height:7rem;margin:0 0 1rem;overflow:hidden;border-radius:.875rem;box-shadow:inset 0 0 0 1px var(--pr-line)}.ot-pr-art svg{display:block;width:100%;height:100%;object-fit:cover}"),
    ("ot-pr-second", ".ot-pr-second{justify-self:center;border-radius:.375rem;padding:.125rem .375rem;font-size:.8125rem;font-weight:600;text-decoration:underline;text-decoration-color:var(--pr-line);text-underline-offset:.25em;transition:text-decoration-color .2s}.ot-pr-second:hover{text-decoration-color:currentColor}"),
    ("ot-pr-item", ".ot-pr-list{display:grid;align-content:start;font-size:.875rem;line-height:1.375rem}\
.ot-pr-item{display:flex;align-items:flex-start;gap:.625rem;min-width:0;padding-block:.28125rem}\
.ot-pr-word{min-width:0;overflow-wrap:anywhere}.ot-pr-item[data-strong] .ot-pr-word{font-weight:600}.ot-pr-item[data-off]{color:var(--pr-dim)}\
.ot-pr-head{padding:.875rem 0 .25rem;color:var(--pr-dim);font-size:.75rem;font-weight:600}.ot-pr-head:first-child{padding-top:0}\
.ot-pr-chip{display:inline-block;margin-inline-start:.4375rem;padding:0 .375rem;border-radius:.375rem;background:var(--pr-tint);color:var(--pr-a);font-size:.6875rem;font-weight:600;line-height:1.125rem;vertical-align:.0625rem}"),
    ("ot-pr-mark", ".ot-pr-mark{flex:none;width:1.125rem;height:1.125rem;margin-top:.125rem;border-radius:99px;background:var(--pr-tint);color:var(--pr-a)}\
.ot-pr-mark svg{display:block;width:100%;height:100%;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round}\
.ot-pr-mark:is([data-mark=no],[data-mark=soon]){background:none;color:var(--pr-dim)}.ot-pr-mark[data-mark=soon]{box-shadow:inset 0 0 0 1.5px var(--pr-line)}"),
    ("ot-pr-info", ".ot-pr-info{position:relative;display:inline-grid;place-items:center;width:1.5rem;height:1.375rem;margin-inline-start:.125rem;border-radius:.375rem;color:var(--pr-dim);cursor:help;vertical-align:top}.ot-pr-info svg{width:.875rem;height:.875rem}.ot-pr-info:hover{color:var(--pr-m)}.ot-pr-info:focus-visible{outline:2px solid var(--pr-a);outline-offset:-1px}\
.ot-pr-tip{position:absolute;bottom:calc(100% + .375rem);left:50%;translate:-50% 0;z-index:50;display:none;width:max-content;max-width:min(15rem,70vw);padding:.4375rem .625rem;border-radius:.625rem;background:var(--pr-m);color:var(--pr-p);box-shadow:0 .75rem 1.5rem -.75rem rgb(0 0 0/.5);font-size:.75rem;font-weight:500;line-height:1.45;text-align:start;text-wrap:pretty;white-space:normal;pointer-events:none}\
.ot-pr-info:is(:hover,:focus-visible) .ot-pr-tip{display:block}\
@supports(anchor-scope:--a){.ot-pr-info{anchor-name:--ot-pr-t;anchor-scope:--ot-pr-t}.ot-pr-tip{position:fixed;position-anchor:--ot-pr-t;bottom:calc(anchor(top) + .375rem);left:.5rem;right:.5rem;translate:none;justify-self:anchor-center;position-try-fallbacks:flip-block}}\
@media(prefers-reduced-motion:no-preference){.ot-pr-tip{transition:opacity .15s,display .15s allow-discrete;@starting-style{opacity:0}}}"),
    ("ot-pr-more", ".ot-pr-more{interpolate-size:allow-keywords;font-size:.875rem}\
.ot-pr-more>summary{display:inline-flex;align-items:center;gap:.25rem;min-height:1.75rem;border-radius:.375rem;color:var(--pr-a);font-size:.8125rem;font-weight:600;cursor:pointer;list-style:none}.ot-pr-more>summary::-webkit-details-marker{display:none}\
.ot-pr-more>summary svg{width:1rem;height:1rem;transition:rotate .3s}.ot-pr-more[open]>summary svg{rotate:180deg}.ot-pr-more>summary:focus-visible{outline:2px solid var(--pr-a);outline-offset:2px}\
.ot-pr-more:not([open]) .ot-pr-shut,.ot-pr-more[open] .ot-pr-open{display:none}\
.ot-pr-more::details-content{height:0;overflow:clip}.ot-pr-more[open]::details-content{height:auto}\
@media(prefers-reduced-motion:no-preference){.ot-pr-more::details-content{transition:height .35s cubic-bezier(.3,.9,.3,1),content-visibility .35s allow-discrete}}"),
    ("ot-pr-limits", ".ot-pr-limits{display:grid;gap:.5rem;font-size:.8125rem}.ot-pr-limits>div{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:.25rem .75rem}.ot-pr-limits dt{color:var(--pr-dim)}.ot-pr-limits dd{display:contents;font-weight:600;font-variant-numeric:tabular-nums}\
.ot-pr-meter{grid-column:1/-1;display:block;width:100%;height:.3125rem;border-radius:99px;color:var(--pr-a);fill:currentColor}.ot-pr-meter>:first-child{fill:var(--pr-rail)}.ot-pr-meter>:last-child{transition:width .5s cubic-bezier(.3,.9,.3,1)}.ot-pr-meter.ot-pr-full{color:color-mix(in oklab,#dc2626 78%,var(--pr-mix))}"),
    ("ot-pr-why", ".ot-pr-why{display:flex;gap:.5rem;padding:.625rem .75rem;border-radius:.75rem;background:var(--pr-tint);font-size:.8125rem;line-height:1.45}.ot-pr-why svg{width:.9375rem;height:.9375rem;margin-top:.125rem;color:var(--pr-a)}"),
    ("ot-pr-end", ".ot-pr-end{display:grid;gap:.75rem;margin-top:auto;padding-top:1.5rem;font-size:.8125rem;line-height:1.45}\
.ot-pr-safe,.ot-pr-rate{display:flex;align-items:center;gap:.375rem;color:var(--pr-dim)}.ot-pr-safe svg{width:1rem;height:1rem;color:var(--pr-a)}.ot-pr-rate b{color:var(--pr-m);font-weight:600}.ot-pr-star svg{width:1rem;height:1rem;color:#f59e0b;fill:currentColor}\
.ot-pr-pays{display:flex;flex-wrap:wrap;gap:.375rem}.ot-pr-pays>li{padding:0 .4375rem;border-radius:.3125rem;box-shadow:inset 0 0 0 1px var(--pr-line);color:var(--pr-dim);font-size:.6875rem;font-weight:600;line-height:1.375rem}"),
    ("ot-pr-beam", ".ot-pr-beam{position:absolute;inset:0;z-index:-1;border-radius:inherit;pointer-events:none}\
.ot-pr-beam i{position:absolute;inset:-1px;padding:1.5px;border-radius:inherit;background:conic-gradient(from var(--pr-turn),transparent 0 58%,color-mix(in oklab,var(--pr-h) 45%,transparent) 74%,var(--pr-h) 88%,color-mix(in oklab,var(--pr-h) 35%,#fff) 95%,transparent) border-box,color-mix(in oklab,var(--pr-h) 38%,transparent);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}\
.ot-pr-beam>b{position:absolute;inset:0;border-radius:inherit;filter:blur(9px);opacity:.8}.ot-pr-beam>b>i{inset:-4px;padding:7px;border-radius:calc(1.5rem + 4px);background:conic-gradient(from var(--pr-turn),transparent 0 62%,color-mix(in oklab,var(--pr-h) 60%,transparent) 90%,transparent) border-box}\
.ot-pr:has(>.ot-pr-beam)::before{box-shadow:0 2rem 4.5rem -2rem color-mix(in oklab,var(--pr-h) 45%,transparent)}\
@media(prefers-reduced-motion:no-preference){.ot-pr-beam i{animation:ot-pr-turn 7s linear infinite}}"),
    ("ot-pr-band", ".ot-pr-band{position:absolute;top:0;inset-inline-end:0;z-index:1;width:7rem;height:7rem;overflow:hidden;border-radius:inherit;pointer-events:none}.ot-pr-band>span{position:absolute;top:1.375rem;right:-2.25rem;width:9.5rem;rotate:45deg;background:linear-gradient(90deg,color-mix(in oklab,var(--pr-h) 62%,#1c1917),color-mix(in oklab,var(--pr-h) 48%,#1c1917));box-shadow:0 .25rem .75rem -.25rem rgb(0 0 0/.35);color:#fff;font-size:.6875rem;font-weight:600;line-height:1.75rem;text-align:center}\
.ot-pr-band:dir(rtl)>span{right:auto;left:-2.25rem;rotate:-45deg}"),
    ("ot-pr-lay", ".ot-pr:has(>.ot-pr-lay){container-type:inline-size}.ot-pr-lay{display:grid;min-width:0}\
.ot-pr-lay>.ot-pr-top{grid-area:top}.ot-pr-lay>.ot-pr-cost{grid-area:cost}.ot-pr-lay>.ot-pr-act{grid-area:act}.ot-pr-lay>.ot-pr-rest{grid-area:rest}.ot-pr-lay>.ot-pr-end{grid-area:end}.ot-pr-lay{grid-template-areas:\"top\" \"cost\" \"act\" \"rest\" \"end\"}"),
    ("ot-pr-in", "@media(prefers-reduced-motion:no-preference){.ot-pr-in{transition:scale .4s SPRING;@starting-style{scale:0}}}"),
    ("data-wait", "@layer utilities{.ot-pr[data-wait] :is(.ot-pr-name,.ot-pr-text,.ot-pr-price,.ot-pr-per,.ot-pr-billed,.ot-pr-word,.ot-pr-go,.ot-pr-under,.ot-pr-save,.ot-pr-lead,.ot-pr-badge){border-color:transparent;border-radius:.4rem;background:var(--pr-rail);box-shadow:none;color:transparent;pointer-events:none}.ot-pr[data-wait] :is(.ot-pr-price *,.ot-pr-go *){visibility:hidden}.ot-pr[data-wait] :is(.ot-pr-mark,.ot-pr-info){opacity:.3}.ot-pr[data-wait] .ot-pr-name:empty{width:6rem;height:1.25rem}\
@media(prefers-reduced-motion:no-preference){.ot-pr[data-wait]{animation:ot-pr-wait 1.6s ease-in-out infinite}}}"),
    ("data-glow", ".ot-pr[data-glow]:not(:has(>.ot-pr-beam))::before{box-shadow:0 0 0 1.5px color-mix(in oklab,var(--pr-h) 62%,transparent),0 2rem 4.5rem -2rem color-mix(in oklab,var(--pr-h) 55%,transparent),0 0 3rem -1.25rem color-mix(in oklab,var(--pr-h) 40%,transparent)}"),
    ("data-tinted", ".ot-pr[data-tinted]::after{background:linear-gradient(170deg,color-mix(in oklab,var(--pr-h) 17%,transparent),color-mix(in oklab,var(--pr-h) 6%,transparent) 60%)}"),
];

const POPULAR: &str = ".ot-pr::before,.ot-pr::after{content:\"\";position:absolute;inset:0;z-index:-1;border-radius:inherit;pointer-events:none}\
.ot-pr[data-popular]:not([data-filled],[data-tinted])::after{background:radial-gradient(90% 45% at 50% 0,color-mix(in oklab,var(--pr-h) 11%,transparent),transparent)}\
.ot-pr[data-raised]::before{box-shadow:0 1px 0 rgb(255 255 255/.4) inset,0 2.5rem 3.5rem -2rem rgb(0 0 0/.38),0 1rem 1.5rem -1rem rgb(0 0 0/.22)}\
.ot-pr[data-picked]::before{box-shadow:0 0 0 2px var(--pr-a),0 0 0 6px var(--pr-tint)}";

const LAYS: [(&str, &str); 6] = [
    ("wide", "@container(min-width:36rem){.ot-pr[data-lay=wide]>.ot-pr-lay{grid-template:\"top rest\" auto \"cost rest\" auto \"act rest\" auto \"end rest\" 1fr/minmax(0,2fr) minmax(0,3fr);column-gap:2.5rem}.ot-pr[data-lay=wide] .ot-pr-rest{margin-top:0;padding:0;padding-inline-start:2.5rem;border:0;border-inline-start:1px solid var(--pr-line);align-content:center}}\
@container(min-width:46rem){.ot-pr[data-lay=wide] .ot-pr-list{grid-template-columns:1fr 1fr;column-gap:1.5rem}}"),
    ("split", ".ot-pr[data-lay=split]>.ot-pr-lay{gap:0}@container(min-width:36rem){.ot-pr[data-lay=split]>.ot-pr-lay{grid-template:\"top cost\" auto \"rest act\" auto \"rest end\" 1fr/minmax(0,3fr) minmax(0,2fr);column-gap:3.5rem}.ot-pr[data-lay=split]>.ot-pr-lay::before{content:\"\";position:absolute;inset-block:.5rem;inset-inline-end:.5rem;width:calc(40% + .25rem);z-index:-1;border-radius:1.125rem;background:linear-gradient(170deg,color-mix(in oklab,var(--pr-h) 15%,transparent),color-mix(in oklab,var(--pr-h) 6%,transparent));box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--pr-h) 14%,transparent)}.ot-pr[data-lay=split] .ot-pr-cost{margin-top:0;align-self:end}}"),
    ("row", ".ot-pr[data-lay=row] .ot-pr-rest{margin-top:.875rem;padding-top:.75rem}.ot-pr[data-lay=row] .ot-pr-list{display:flex;flex-wrap:wrap;column-gap:1.25rem;font-size:.8125rem}@container(min-width:27rem){.ot-pr[data-lay=row]>.ot-pr-lay{grid-template:\"top cost act\" auto \"rest rest rest\" auto \"end end end\" auto/minmax(0,1fr) minmax(8rem,auto) minmax(8rem,auto);align-items:center;column-gap:1.25rem}.ot-pr[data-lay=row] :is(.ot-pr-cost,.ot-pr-act){margin-top:0}.ot-pr[data-lay=row] .ot-pr-cost{width:9rem}}\
.ot-pr[data-lay=row] .ot-pr-row{justify-content:flex-start}"),
    ("minimal", ".ot-pr[data-lay=minimal]{padding-top:1.5rem}.ot-pr[data-lay=minimal]::before{border-top:1px solid var(--pr-line);border-radius:0}.ot-pr[data-lay=minimal][data-popular]::before{border-top:2px solid var(--pr-a);box-shadow:none}.ot-pr[data-lay=minimal]::after{display:none}.ot-pr[data-lay=minimal] .ot-pr-rest{border:0;margin-top:.25rem;padding-top:1rem}"),
    ("ticket", ".ot-pr[data-lay=ticket] .ot-pr-cost{padding-top:1.25rem;border-top:2px dashed var(--pr-line)}@container(min-width:32rem){.ot-pr[data-lay=ticket]>.ot-pr-lay{grid-template:\"top cost\" auto \"rest act\" auto \"rest end\" 1fr/calc(63cqi - 1rem) minmax(0,1fr);column-gap:3rem}.ot-pr[data-lay=ticket] .ot-pr-cost{margin-top:0;padding-top:0;border-top:0}.ot-pr[data-lay=ticket] .ot-pr-rest{margin-top:1rem;padding-top:0;border-top:0}.ot-pr[data-lay=ticket]>.ot-pr-lay::before{content:\"\";position:absolute;inset-block:1.25rem;inset-inline-start:63%;border-inline-start:2px dashed var(--pr-line)}}\
@layer utilities{.ot-pr[data-lay=ticket]{--pr-cut:calc(63% + clamp(0px,(36rem - 100%)*999,9999px));mask:radial-gradient(circle .75rem at var(--pr-cut) 0,#0000 97%,#000) intersect,radial-gradient(circle .75rem at var(--pr-cut) 100%,#0000 97%,#000)}.ot-pr[data-lay=ticket]:dir(rtl){--pr-cut:calc(37% + clamp(0px,(36rem - 100%)*999,9999px))}}"),
    ("receipt", "@layer utilities{.ot-pr[data-lay=receipt]{border-radius:.375rem .375rem 0 0;padding-bottom:2.5rem;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;mask:conic-gradient(from -45deg at bottom,#0000,#000 1deg 89deg,#0000 90deg) 50%/14px 100%}}\
.ot-pr[data-lay=receipt] .ot-pr-rest{border-top:2px dashed var(--pr-line)}.ot-pr[data-lay=receipt] .ot-pr-limits{gap:.375rem}.ot-pr[data-lay=receipt] .ot-pr-end{border-top:2px dashed var(--pr-line);margin-top:1.25rem;padding-top:1.25rem}.ot-pr[data-lay=receipt] .ot-pr-mark{background:none}"),
];

const SKINS: [(&str, &str); 9] = [
    ("neon", "&{border:1px solid color-mix(in oklab,var(--pr-h) 70%,transparent);background:color-mix(in oklab,var(--pr-h) 6%,var(--pr-p));box-shadow:0 0 2.5rem -.5rem color-mix(in oklab,var(--pr-h) 55%,transparent),inset 0 0 2rem -.75rem color-mix(in oklab,var(--pr-h) 45%,transparent)}& .ot-pr-price{filter:drop-shadow(0 0 .3em color-mix(in oklab,var(--pr-h) 50%,transparent))}"),
    ("aurora", "&{border:1px solid var(--pr-line);background:radial-gradient(70% 50% at 8% 0%,color-mix(in oklab,var(--pr-h) 28%,transparent),transparent 70%),radial-gradient(60% 45% at 95% 8%,rgb(99 102 241/.22),transparent 70%),radial-gradient(80% 40% at 60% 105%,rgb(45 212 191/.22),transparent 70%),var(--pr-p);box-shadow:0 1.5rem 3rem -2rem rgb(0 0 0/.35)}"),
    ("clay", "&{background:color-mix(in oklab,var(--pr-h) 14%,var(--pr-p));box-shadow:inset 0 .3rem .5rem rgb(255 255 255/.28),inset 0 -.45rem .8rem color-mix(in oklab,var(--pr-h) 18%,transparent),0 1.4rem 2.2rem -1.1rem color-mix(in oklab,var(--pr-h) 45%,rgb(0 0 0/.3))}"),
    ("crystal", "&{border:1px solid color-mix(in oklab,var(--pr-h) 26%,transparent);background:linear-gradient(165deg,color-mix(in oklab,var(--pr-h) 3%,var(--pr-p)),color-mix(in oklab,var(--pr-h) 17%,var(--pr-p)));box-shadow:inset 0 1px 0 rgb(255 255 255/.5),0 1.5rem 3rem -1.75rem var(--pr-h)}"),
    ("holo", "&{border:1px solid transparent;background:linear-gradient(115deg,rgb(103 232 249/.13),rgb(240 171 252/.15) 50%,rgb(252 211 77/.13)) padding-box,linear-gradient(var(--pr-p),var(--pr-p)) padding-box,linear-gradient(115deg,#22d3ee,#818cf8,#e879f9,#fb7185,#fbbf24) border-box;box-shadow:0 1.5rem 3rem -2rem rgb(129 140 248/.6)}"),
    ("terminal", "&{border:1px solid color-mix(in oklab,var(--pr-h) 40%,#0c0a09);background:repeating-linear-gradient(transparent 0 2px,rgb(255 255 255/.022) 2px 3px),#0c0a09;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}@layer utilities{&{--pr-m:color-mix(in oklab,var(--pr-h) 30%,#fff);--pr-p:#0c0a09;color:var(--pr-m)}}"),
    ("sketch", "&{border:2px solid color-mix(in oklab,var(--pr-h) 65%,var(--pr-m));border-radius:2.2rem .8rem 1.9rem 1rem/1rem 2rem .9rem 2.1rem;background:repeating-linear-gradient(-52deg,color-mix(in oklab,var(--pr-h) 8%,transparent) 0 1.5px,transparent 1.5px 8px),var(--pr-p)}"),
    ("metal", "&{background:linear-gradient(172deg,color-mix(in oklab,var(--pr-m) 4%,var(--pr-p)),color-mix(in oklab,color-mix(in oklab,var(--pr-h) 9%,#94979e) 40%,var(--pr-p)) 48%,color-mix(in oklab,color-mix(in oklab,var(--pr-h) 9%,#94979e) 26%,var(--pr-p)) 53%,color-mix(in oklab,var(--pr-m) 5%,var(--pr-p)));box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--pr-m) 26%,transparent),inset 0 1.5px 0 1px rgb(255 255 255/.4),0 1rem 2rem -1.2rem rgb(0 0 0/.5)}"),
    ("paper", "&{border-radius:.25rem;background:linear-gradient(color-mix(in oklab,#fcd34d 13%,var(--pr-p)),color-mix(in oklab,#fcd34d 7%,var(--pr-p)));box-shadow:0 1px 1px rgb(0 0 0/.12),0 1rem 1.5rem -1.2rem rgb(0 0 0/.5),0 3px 0 -1px var(--pr-p),0 3px 0 0 var(--pr-line),0 6px 0 -2px var(--pr-p),0 6px 0 -1px var(--pr-line)}"),
];

const SET: &str = ".ot-pr-set{container-type:inline-size;display:grid;gap:2rem;min-width:0;width:100%}\
.ot-pr-grid{display:grid;grid-template-columns:minmax(0,1fr);column-gap:1.25rem;margin-bottom:-1.25rem}\
.ot-pr-grid>li{--pr-pad:calc(var(--pr-u,2rem)*var(--pr-k,.75));display:grid;grid-template-rows:subgrid;row-gap:0;margin-bottom:1.25rem;padding:var(--pr-pad);align-content:start}.ot-pr-grid>li[data-size=xs]{--pr-u:1.25rem}.ot-pr-grid>li[data-size=sm]{--pr-u:1.625rem}.ot-pr-grid>li[data-size=lg]{--pr-u:2.5rem}.ot-pr-grid>li[data-size=xl]{--pr-u:3rem}\
.ot-pr-grid:not(:has(.ot-pr-item,.ot-pr-lead:not(:empty)))>li>.ot-pr-lead{display:none}\
.ot-pr-grid>li>.ot-pr-top{grid-row:1}.ot-pr-grid>li>.ot-pr-cost{grid-row:2}.ot-pr-grid>li>.ot-pr-act{grid-row:3}.ot-pr-grid>li>.ot-pr-mid{grid-row:4;display:grid;gap:.75rem;align-content:start}.ot-pr-grid>li>.ot-pr-lead{grid-row:5}.ot-pr-grid>li>.ot-pr-list{display:grid;grid-template-rows:subgrid;align-content:normal}.ot-pr-grid>li>.ot-pr-tail{display:flex;flex-direction:column}\
.ot-pr-mid:not(:empty){margin-top:1.25rem}.ot-pr-grid .ot-pr-lead{margin-top:1.25rem;padding-top:1.25rem;border-top:1px solid var(--pr-line)}.ot-pr-grid .ot-pr-lead:not(:empty){padding-bottom:.375rem}.ot-pr-grid .ot-pr-end{padding-top:1.25rem}\
.ot-pr-grid>li[data-out] :is(.ot-pr-line,.ot-pr-below,.ot-pr-each){opacity:.6}\
.ot-pr-grid[data-joined]{overflow:clip;column-gap:0;margin-bottom:0;border:1px solid var(--pr-line);border-radius:1.5rem;background:var(--pr-p);box-shadow:0 1px 2px rgb(0 0 0/.04),0 1.5rem 3rem -2rem rgb(0 0 0/.25)}.ot-pr-grid[data-joined]>li{margin-bottom:0}.ot-pr-grid[data-joined]>li+li{border-top:1px solid var(--pr-line)}\
.ot-pr-grid[data-joined]>li:first-child{border-start-start-radius:1.5rem;border-start-end-radius:1.5rem}\
@media(prefers-reduced-motion:no-preference){.ot-pr-set[data-rise] .ot-pr-grid>li{animation:ot-pr-rise .6s cubic-bezier(.2,.8,.2,1) backwards}.ot-pr-set[data-rise] .ot-pr-grid>li:nth-child(2){animation-delay:.08s}.ot-pr-set[data-rise] .ot-pr-grid>li:nth-child(3){animation-delay:.16s}.ot-pr-set[data-rise] .ot-pr-grid>li:nth-child(n+4){animation-delay:.24s}}\
.ot-pr-close{color:var(--pr-dim);font-size:.8125rem;text-align:center;text-wrap:balance}";

const SWIPE: &str = "@container(max-width:39.99rem){.ot-pr-grid[data-swipe][data-form]{grid-auto-flow:column;grid-template-columns:none;grid-auto-columns:min(86%,20rem);margin:-1rem -1rem -2rem;padding:1rem 1rem 2rem;overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:x mandatory;scroll-padding-inline:1rem;scrollbar-width:none}.ot-pr-grid[data-swipe][data-joined]{margin:0;padding:0;scroll-padding:0}.ot-pr-grid[data-swipe]>li{margin-bottom:0;scroll-snap-align:start}.ot-pr-grid[data-swipe][data-joined]>li+li{border-top:0;border-inline-start:1px solid var(--pr-line)}}";

const RICH: &str = ".ot-pr-bar{display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:.875rem 1rem}\
.ot-pr-seg{position:relative;display:inline-grid;grid-auto-flow:column;grid-auto-columns:1fr;max-width:100%;padding:.25rem;border-radius:99px;background:var(--pr-rail);box-shadow:inset 0 1px 2px rgb(0 0 0/.05),inset 0 0 0 1px var(--pr-line)}\
.ot-pr-seg::before{content:\"\";position:absolute;inset-block:.25rem;inset-inline-start:.25rem;width:calc((100% - .5rem)/var(--pr-n));border-radius:99px;background:var(--pr-thumb);box-shadow:0 1px 2px rgb(0 0 0/.12),0 .25rem .75rem -.25rem rgb(0 0 0/.2),inset 0 0 0 1px var(--pr-line);translate:calc(100%*var(--pr-i)) 0}.ot-pr-seg:dir(rtl)::before{translate:calc(-100%*var(--pr-i)) 0}\
.ot-pr-seg>label{position:relative;z-index:1;display:flex;align-items:center;justify-content:center;gap:.4375rem;min-width:0;min-height:2.25rem;padding:0 1rem;border-radius:99px;color:var(--pr-dim);font-size:.875rem;font-weight:500;white-space:nowrap;cursor:pointer;transition:color .2s;user-select:none}.ot-pr-seg>label:hover,.ot-pr-seg>label:has(:checked){color:var(--pr-m)}.ot-pr-seg>label:has(:focus-visible){outline:2px solid var(--pr-a);outline-offset:1px}\
.ot-pr-seg input,.ot-pr-pick input{position:absolute;inset:0;opacity:0;cursor:pointer;margin:0;width:100%;height:100%}\
.ot-pr-gift{padding:0 .4375rem;border-radius:99px;background:color-mix(in oklab,#10b981 15%,transparent);color:color-mix(in oklab,#10b981 52%,var(--pr-mix));font-size:.6875rem;font-weight:600;line-height:1.25rem}\
@container(max-width:29.99rem){.ot-pr-seg{width:100%}.ot-pr-seg>label{flex-direction:column;gap:0;min-height:2.75rem;padding:.25rem .5rem;font-size:.8125rem;line-height:1.2}.ot-pr-gift{padding:0;background:none;line-height:1.1}}\
.ot-pr-coin{display:inline-flex;align-items:center;gap:.5rem;min-height:2.75rem;padding:0 .875rem 0 .375rem;border-radius:99px;box-shadow:inset 0 0 0 1px var(--pr-line);font-size:.875rem;font-weight:500;cursor:pointer;transition:background-color .2s}.ot-pr-coin:hover{background:var(--pr-rail)}.ot-pr-coin:focus-visible{outline:2px solid var(--pr-a);outline-offset:2px}.ot-pr-coin svg{width:1rem;height:1rem;color:var(--pr-dim)}\
.ot-pr-sign{display:grid;flex:none;place-items:center;min-width:2rem;height:2rem;padding:0 .4375rem;border-radius:99px;background:var(--pr-tint);color:var(--pr-a);font-size:.8125rem;font-weight:600}\
.ot-pr-coins{min-width:11rem}.ot-pr-coins>button{display:flex;align-items:center;gap:.625rem;width:100%;min-height:2.5rem;padding:.1875rem .625rem .1875rem .25rem;border-radius:.625rem;font-size:.875rem;text-align:start;cursor:pointer}.ot-pr-coins>button:hover{background:var(--pr-rail)}.ot-pr-coins>button:focus-visible{outline:2px solid var(--pr-a);outline-offset:-2px}.ot-pr-coins>button[aria-pressed=true]{font-weight:600}.ot-pr-coins svg{width:1rem;height:1rem;margin-inline-start:auto;color:var(--pr-a)}\
.ot-pr-spin{display:flex;align-items:center;padding:.1875rem;border-radius:99px;box-shadow:inset 0 0 0 1px var(--pr-line);background:var(--pr-thumb)}.ot-pr-spin:focus-within{box-shadow:inset 0 0 0 1px var(--pr-a),0 0 0 3px var(--pr-tint)}\
.ot-pr-spin>button{display:grid;place-items:center;width:2rem;height:2rem;border-radius:99px;color:var(--pr-dim);cursor:pointer;transition:background-color .15s,color .15s}.ot-pr-spin>button:hover:not([aria-disabled=true]){background:var(--pr-rail);color:var(--pr-m)}.ot-pr-spin>button[aria-disabled=true]{opacity:.4;cursor:default}.ot-pr-spin>button:focus-visible{outline:2px solid var(--pr-a);outline-offset:-1px}.ot-pr-spin svg{width:.9375rem;height:.9375rem}\
.ot-pr-spin>input{width:3.75rem;background:none;font-size:.9375rem;font-weight:600;font-variant-numeric:tabular-nums;text-align:center;outline:none}\
.ot-pr-seats{display:grid;gap:.75rem;width:min(100%,36rem);margin-inline:auto;padding:1.125rem 1.25rem 1.25rem;border-radius:1.25rem;background:var(--pr-p);box-shadow:0 0 0 1px var(--pr-line),0 1.25rem 2.5rem -2rem rgb(0 0 0/.3)}\
.ot-pr-over{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:.5rem 1rem;font-size:.9375rem;font-weight:600}\
.ot-pr-slide{appearance:none;display:block;width:100%;height:1.5rem;margin:0;background:none;cursor:pointer;touch-action:pan-y}.ot-pr-slide:focus{outline:none}\
.ot-pr-slide::-webkit-slider-runnable-track{height:.5rem;border-radius:99px;background:linear-gradient(to right,color-mix(in oklab,var(--pr-h) 92%,var(--pr-m)) var(--pr-fill,0%),var(--pr-rail) 0);box-shadow:inset 0 0 0 1px var(--pr-line)}.ot-pr-slide:dir(rtl)::-webkit-slider-runnable-track{background:linear-gradient(to left,var(--pr-h) var(--pr-fill,0%),var(--pr-rail) 0)}\
.ot-pr-slide::-moz-range-track{height:.5rem;border-radius:99px;background:linear-gradient(to right,var(--pr-h) var(--pr-fill,0%),var(--pr-rail) 0)}\
.ot-pr-slide::-webkit-slider-thumb{appearance:none;width:1.5rem;height:1.5rem;margin-top:-.5rem;border:0;border-radius:99px;background:#fff;box-shadow:0 0 0 1px rgb(0 0 0/.1),0 .125rem .375rem rgb(0 0 0/.28),0 0 0 0 var(--pr-tint);transition:box-shadow .2s}.ot-pr-slide::-moz-range-thumb{width:1.5rem;height:1.5rem;border:0;border-radius:99px;background:#fff;box-shadow:0 0 0 1px rgb(0 0 0/.1),0 .125rem .375rem rgb(0 0 0/.28)}\
.ot-pr-slide:hover::-webkit-slider-thumb{box-shadow:0 0 0 1px rgb(0 0 0/.1),0 .125rem .375rem rgb(0 0 0/.28),0 0 0 .3125rem var(--pr-tint)}.ot-pr-slide:active::-webkit-slider-thumb{box-shadow:0 0 0 1px rgb(0 0 0/.1),0 .125rem .5rem rgb(0 0 0/.32),0 0 0 .5rem var(--pr-tint)}.ot-pr-slide:focus-visible::-webkit-slider-thumb{box-shadow:0 0 0 2px #fff,0 0 0 4px var(--pr-a)}\
.ot-pr-tiers{display:flex;flex-wrap:wrap;gap:.375rem;color:var(--pr-dim);font-size:.75rem}.ot-pr-tiers>li{display:flex;gap:.375rem;padding:.125rem .5625rem;border-radius:99px;box-shadow:inset 0 0 0 1px var(--pr-line);line-height:1.25rem;font-variant-numeric:tabular-nums;transition:background-color .25s,color .25s}.ot-pr-tiers>li[data-on]{background:var(--pr-tint);color:var(--pr-a);font-weight:600}\
.ot-pr-card{border:1px solid var(--pr-line);border-radius:1.5rem;background:var(--pr-p);box-shadow:0 1px 2px rgb(0 0 0/.04),0 1.75rem 3.5rem -2.5rem rgb(0 0 0/.35)}\
@media(prefers-reduced-motion:no-preference){.ot-pr-seg::before{transition:translate .45s cubic-bezier(.32,.72,0,1)}.ot-pr-spin>button:active:not([aria-disabled=true]){scale:.9}}\
.ot-pr-gone{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}";

const ESTIMATE: &str = ".ot-pr-est{display:grid;gap:1.25rem;align-items:start}@container(min-width:46rem){.ot-pr-est{grid-template-columns:minmax(0,1.3fr) minmax(0,1fr)}.ot-pr-est:not(:has(.ot-pr-dials)){grid-template-columns:minmax(0,30rem);justify-content:center}}\
.ot-pr-dials{display:grid;gap:1.5rem;padding:1.5rem;min-width:0}.ot-pr-dials>:not(:first-child){border-top:1px solid var(--pr-line);padding-top:1.375rem}\
.ot-pr-dial{display:grid;gap:.375rem}.ot-pr-dial output{font-variant-numeric:tabular-nums}.ot-pr-dial .ot-pr-over{align-items:baseline}.ot-pr-hint{display:flex;flex-wrap:wrap;justify-content:space-between;gap:.125rem .75rem;color:var(--pr-dim);font-size:.8125rem;line-height:1.45}\
.ot-pr-usages{display:grid;gap:1.375rem}\
.ot-pr-adds{display:grid;gap:.5rem}.ot-pr-title{font-size:.9375rem;font-weight:600}\
.ot-pr-add{position:relative;display:flex;align-items:center;gap:.75rem;padding:.75rem .875rem;border-radius:1rem;box-shadow:inset 0 0 0 1px var(--pr-line);cursor:pointer;transition:background-color .2s,box-shadow .2s}.ot-pr-add:hover{background:var(--pr-rail)}.ot-pr-add:has(:checked){background:var(--pr-tint);box-shadow:inset 0 0 0 1.5px color-mix(in oklab,var(--pr-a) 55%,transparent)}.ot-pr-add:has(:focus-visible){outline:2px solid var(--pr-a);outline-offset:2px}.ot-pr-add>span:not(.ot-pr-sign){flex:1;min-width:0}.ot-pr-add small{display:block;color:var(--pr-dim);font-size:.8125rem;font-weight:400;line-height:1.45}.ot-pr-add b{flex:none;font-size:.8125rem;font-weight:600;font-variant-numeric:tabular-nums}.ot-pr-add>.ot-pr-sign{border-radius:.75rem;width:2.25rem;height:2.25rem}.ot-pr-add>.ot-pr-sign svg{width:1.125rem;height:1.125rem}\
.ot-pr-add{font-size:.875rem;font-weight:500}.ot-pr-add>input{appearance:none;position:relative;flex:none;width:2.25rem;height:1.375rem;margin:0;border-radius:99px;background:color-mix(in oklab,var(--pr-m) 24%,transparent);cursor:pointer;outline:none;transition:background-color .2s}.ot-pr-add>input::before{content:\"\";position:absolute;top:.1875rem;inset-inline-start:.1875rem;width:1rem;height:1rem;border-radius:99px;background:#fff;box-shadow:0 1px 3px rgb(0 0 0/.3)}.ot-pr-add>input:checked{background:color-mix(in oklab,var(--pr-h) 88%,#1c1917)}.ot-pr-add>input:checked::before{translate:.875rem 0}.ot-pr-add>input:checked:dir(rtl)::before{translate:-.875rem 0}.ot-pr-add[data-in]{cursor:default}\
.ot-pr-bill{display:grid;gap:1rem;padding:1.5rem;min-width:0}@container(min-width:46rem){.ot-pr-bill{position:sticky;top:var(--pr-top,1rem)}}\
.ot-pr-bill .ot-pr-seg{display:grid;border-radius:.875rem}.ot-pr-bill .ot-pr-seg::before,.ot-pr-bill .ot-pr-seg>label{border-radius:.6875rem}.ot-pr-bill .ot-pr-seg>label{min-height:2rem;padding:0 .25rem;font-size:.8125rem;overflow:hidden;text-overflow:ellipsis}\
.ot-pr-lines{display:grid;gap:.625rem;font-size:.875rem}.ot-pr-lines>div{display:flex;align-items:baseline;gap:.5rem}.ot-pr-lines dt{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 .4375rem;min-width:0;flex:1}.ot-pr-lines dt i{flex:none;align-self:center;width:.5rem;height:.5rem;border-radius:.1875rem;background:var(--pr-c)}.ot-pr-lines dt small{color:var(--pr-dim);font-size:.75rem}.ot-pr-lines dd{flex:none;font-weight:500;font-variant-numeric:tabular-nums}.ot-pr-lines [data-cut] :is(dt,dd){color:color-mix(in oklab,#10b981 52%,var(--pr-mix));font-weight:500}\
.ot-pr-lines>div{--pr-c:var(--pr-h)}.ot-pr-lines>div:nth-child(5n+2),.ot-pr-parts>i:nth-child(5n+2){--pr-c:#6366f1}.ot-pr-lines>div:nth-child(5n+3),.ot-pr-parts>i:nth-child(5n+3){--pr-c:#14b8a6}.ot-pr-lines>div:nth-child(5n+4),.ot-pr-parts>i:nth-child(5n+4){--pr-c:#ec4899}.ot-pr-lines>div:nth-child(5n),.ot-pr-parts>i:nth-child(5n){--pr-c:#eab308}\
.ot-pr-parts{display:flex;gap:2px;height:.625rem;overflow:hidden;border-radius:99px;background:var(--pr-rail)}.ot-pr-parts>i{--pr-c:var(--pr-h);flex:var(--pr-w) 1 0;min-width:0;background:var(--pr-c);transition:flex-grow .45s cubic-bezier(.3,.9,.3,1)}\
.ot-pr-sum{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:.125rem .75rem;padding-top:1rem;border-top:1px solid var(--pr-line)}.ot-pr-sum>b{font-size:1.875rem;font-weight:650;letter-spacing:-.04em;line-height:1.2;font-variant-numeric:tabular-nums}.ot-pr-sum>span:first-child{font-size:.875rem;font-weight:600}.ot-pr-sum>p{flex-basis:100%;color:var(--pr-dim);font-size:.8125rem;min-height:1.25rem}\
.ot-pr-code{display:grid;gap:.375rem}.ot-pr-code>div{display:flex;gap:.375rem;padding:.25rem;border-radius:.875rem;box-shadow:inset 0 0 0 1px var(--pr-line)}.ot-pr-code>div:focus-within{box-shadow:inset 0 0 0 1px var(--pr-a),0 0 0 3px var(--pr-tint)}.ot-pr-code input{flex:1;min-width:0;padding:0 .625rem;background:none;font-size:.875rem;text-transform:uppercase;outline:none}.ot-pr-code input::placeholder{color:var(--pr-dim);text-transform:none}.ot-pr-code button{min-height:2rem;padding:0 .75rem;border-radius:.625rem;background:var(--pr-rail);font-size:.8125rem;font-weight:600;cursor:pointer;transition:background-color .2s}.ot-pr-code button:hover{background:var(--pr-line)}.ot-pr-code button:focus-visible{outline:2px solid var(--pr-a)}\
.ot-pr-code p{font-size:.8125rem;font-weight:500}.ot-pr-code p[data-tone=bad]{color:color-mix(in oklab,#dc2626 78%,var(--pr-mix))}.ot-pr-code[data-on]>div{justify-content:space-between;align-items:center;background:color-mix(in oklab,#10b981 11%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,#10b981 40%,transparent)}.ot-pr-code[data-on]>div>span{display:flex;align-items:center;gap:.4375rem;min-width:0;padding-inline-start:.5rem;font-size:.875rem;font-weight:600}.ot-pr-code[data-on] svg{width:1rem;height:1rem;color:color-mix(in oklab,#10b981 60%,var(--pr-mix))}\
@media(prefers-reduced-motion:no-preference){.ot-pr-add>input::before{transition:translate .35s SPRING}.ot-pr-code[data-shake=\"1\"]>div{animation:ot-pr-no .35s}.ot-pr-code[data-shake=\"2\"]>div{animation:ot-pr-nope .35s}.ot-pr-lines>div{transition:opacity .3s,translate .3s;@starting-style{opacity:0;translate:0 -.375rem}}}";

const QUIZ: &str = ".ot-pr-quiz{width:min(100%,44rem);margin-inline:auto;interpolate-size:allow-keywords}.ot-pr-quiz>summary{display:flex;align-items:center;gap:.625rem;padding:.875rem 1.125rem;border-radius:inherit;font-size:.9375rem;font-weight:600;cursor:pointer;list-style:none}.ot-pr-quiz>summary::-webkit-details-marker{display:none}.ot-pr-quiz>summary:focus-visible{outline:2px solid var(--pr-a);outline-offset:2px}.ot-pr-quiz>summary>span:nth-child(2){flex:1;min-width:0}.ot-pr-quiz>summary svg{width:1.125rem;height:1.125rem}.ot-pr-quiz>summary>span:first-child{color:var(--pr-a)}.ot-pr-quiz>summary>span:last-child svg{color:var(--pr-dim);transition:rotate .3s}.ot-pr-quiz[open]>summary>span:last-child svg{rotate:180deg}\
.ot-pr-quiz::details-content{height:0;overflow:clip}.ot-pr-quiz[open]::details-content{height:auto}@media(prefers-reduced-motion:no-preference){.ot-pr-quiz::details-content{transition:height .4s cubic-bezier(.3,.9,.3,1),content-visibility .4s allow-discrete}}\
.ot-pr-asks{display:grid;gap:1.125rem;padding:.25rem 1.125rem 1.25rem}.ot-pr-asks fieldset{display:flex;flex-wrap:wrap;gap:.5rem;min-width:0}.ot-pr-asks legend{margin-bottom:.5rem;font-size:.875rem;font-weight:500}\
.ot-pr-pick{position:relative;display:inline-flex;align-items:center;min-height:2.25rem;padding:0 .875rem;border-radius:99px;box-shadow:inset 0 0 0 1px var(--pr-line);font-size:.8125rem;font-weight:500;cursor:pointer;transition:background-color .2s,box-shadow .2s,color .2s}.ot-pr-pick:hover{background:var(--pr-rail)}.ot-pr-pick:has(:checked){background:var(--pr-tint);box-shadow:inset 0 0 0 1.5px var(--pr-a);color:var(--pr-a);font-weight:600}.ot-pr-pick:has(:focus-visible){outline:2px solid var(--pr-a);outline-offset:2px}\
.ot-pr-found{display:flex;flex-wrap:wrap;align-items:center;gap:.25rem .75rem;padding:.75rem .875rem;border-radius:.875rem;background:var(--pr-tint);font-size:.875rem}.ot-pr-found b{font-weight:600}.ot-pr-found button{margin-inline-start:auto;border-radius:.375rem;color:var(--pr-a);font-size:.8125rem;font-weight:600;text-decoration:underline;text-underline-offset:.2em;cursor:pointer}.ot-pr-found button:focus-visible{outline:2px solid var(--pr-a);outline-offset:2px}";

const TABLE: &str = ".ot-pr-cmp{--pr-first:13rem;--pr-each:8rem;--pr-page:var(--pr-p);position:relative;min-width:0;padding:1rem 1.25rem 1.25rem;border:1px solid var(--pr-line);border-radius:1.5rem;background:var(--pr-page);box-shadow:0 1px 2px rgb(0 0 0/.04),0 1.75rem 3.5rem -2.5rem rgb(0 0 0/.35)}\
.ot-pr-cmp tbody:last-of-type>tr:last-child>*{border-bottom:0}\
.ot-pr-cap{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:.5rem 1rem;margin-bottom:.75rem}.ot-pr-cap>:is(h2,h3,h4,h5,h6){font-size:1.25rem;font-weight:600;letter-spacing:-.02em}\
.ot-pr-diff{display:inline-flex;align-items:center;gap:.5rem;min-height:2.25rem;font-size:.875rem;font-weight:500;cursor:pointer}.ot-pr-diff input{appearance:none;position:relative;width:2.25rem;height:1.375rem;margin:0;border-radius:99px;background:color-mix(in oklab,var(--pr-m) 24%,transparent);cursor:pointer;transition:background-color .2s}.ot-pr-diff input::before{content:\"\";position:absolute;top:.1875rem;inset-inline-start:.1875rem;width:1rem;height:1rem;border-radius:99px;background:#fff;box-shadow:0 1px 3px rgb(0 0 0/.3);transition:translate .25s}.ot-pr-diff input:checked{background:color-mix(in oklab,var(--pr-h) 88%,#1c1917)}.ot-pr-diff input:checked::before{translate:.875rem 0}.ot-pr-diff input:checked:dir(rtl)::before{translate:-.875rem 0}.ot-pr-diff input:focus-visible{outline:2px solid var(--pr-a);outline-offset:2px}\
.ot-pr-cmp:has(.ot-pr-diff input:checked) [data-same]{display:none}\
.ot-pr-cmp table{width:100%;border-collapse:separate;border-spacing:0;font-size:.875rem;table-layout:fixed}\
.ot-pr-cmp :is(th,td){padding:.75rem .875rem;border-bottom:1px solid var(--pr-line);text-align:center;vertical-align:middle;overflow-wrap:anywhere}.ot-pr-cmp :is(th,td):first-child{width:var(--pr-first);padding-inline-start:.25rem;text-align:start}\
.ot-pr-cmp tbody th[scope=row]{font-weight:400}.ot-pr-cmp tbody .ot-pr-mark{display:inline-block;margin:0;vertical-align:middle}\
.ot-pr-cmp thead th{position:sticky;top:var(--pr-top,0px);z-index:3;padding-block:.875rem 1rem;background:color-mix(in oklab,var(--pr-page,var(--pr-p)) 92%,transparent);backdrop-filter:blur(12px);vertical-align:bottom;font-weight:600}\
.ot-pr-col{display:grid;justify-items:center;gap:.25rem}.ot-pr-col>b{font-size:.9375rem;font-weight:600}.ot-pr-col>span{color:var(--pr-dim);font-size:.8125rem;font-weight:500;font-variant-numeric:tabular-nums}.ot-pr-col>:is(a,button){margin-top:.375rem}\
.ot-pr-cmp tr:not([data-group])>:is(th,td){transition:background-color .15s}.ot-pr-cmp tbody tr:not([data-group]):hover>*{background:var(--pr-rail)}\
.ot-pr-cmp td[data-best]{background:color-mix(in oklab,var(--pr-h) 6%,transparent)}.ot-pr-cmp thead th[data-best]{box-shadow:inset 0 2px 0 var(--pr-a)}\
.ot-pr-cmp tr[data-group]>th{padding-top:1.75rem;font-size:.9375rem;font-weight:600}.ot-pr-cmp tr[data-group] label{position:relative;display:inline-flex;align-items:center;gap:.375rem;border-radius:.375rem;cursor:pointer}.ot-pr-cmp tr[data-group] label:has(:focus-visible){outline:2px solid var(--pr-a);outline-offset:3px}.ot-pr-cmp tr[data-group] input{position:absolute;inset:0;margin:0;opacity:0;cursor:pointer}.ot-pr-cmp tr[data-group] svg{width:1rem;height:1rem;color:var(--pr-dim);transition:rotate .25s}.ot-pr-cmp tbody:has([data-group] :checked) tr:not([data-group]){display:none}.ot-pr-cmp tr[data-group]:has(:checked) svg{rotate:-90deg}\
.ot-pr-value{font-weight:500}.ot-pr-none{display:none;padding:1.5rem;color:var(--pr-dim);font-size:.875rem;text-align:center}.ot-pr-cmp[data-even]:has(.ot-pr-diff input:checked) .ot-pr-none{display:block}\
.ot-pr-cmp>.ot-pr-tabs{display:none}";

const PHONE: &str = "& .ot-pr-tabs{position:sticky;top:calc(var(--pr-top,0px) + .25rem);z-index:4;display:grid;width:100%;margin-bottom:.25rem;border-radius:1rem;background:color-mix(in oklab,var(--pr-m) 7%,var(--pr-page))}& .ot-pr-tabs::before,& .ot-pr-tabs>label{border-radius:.8125rem}& .ot-pr-tabs>label{flex-direction:row;min-height:2.25rem;overflow:hidden;text-overflow:ellipsis}\
& :is(table,thead,tbody){display:block}& tr{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,42%);align-items:center;border-bottom:1px solid var(--pr-line)}& tbody:last-of-type>tr:last-child{border-bottom:0}& tr>:is(th,td){width:auto;border-bottom:0}& tr[data-group]>th{grid-column:1/-1}& thead tr{grid-template-columns:0 minmax(0,1fr)}& thead th{position:static;padding:.5rem .25rem .875rem;background:none;backdrop-filter:none}& thead th[data-best]{box-shadow:none}& thead th:first-child .ot-pr-gone{display:none}& td[data-best]{background:none}& :is(td,thead th:not(:first-child)){text-align:end;padding-inline-end:.25rem}& .ot-pr-col{grid-template-columns:auto 1fr auto;align-items:baseline;gap:.5rem}& .ot-pr-col>:is(a,button){margin-top:0}& .ot-pr-col>span{justify-self:start}& tr>:is(td,th[scope=col]:not(:first-child)){display:none}";

const SCROLL: &str = "& .ot-pr-wide{max-height:min(85dvh,56rem);overflow:auto;overscroll-behavior-x:contain;scrollbar-width:thin}& table{min-width:calc(var(--pr-first) + var(--pr-each)*var(--pr-n))}& thead th{top:0}& :is(thead,tbody) th:first-child{position:sticky;inset-inline-start:0;z-index:2;background:var(--pr-page)}& thead th:first-child{z-index:5}& tbody tr:not([data-group]):hover>th:first-child{background:color-mix(in oklab,var(--pr-m) 7%,var(--pr-page))}\
@supports(animation-timeline:scroll()){& tbody th[scope=row]{animation:ot-pr-lean linear both;animation-timeline:scroll(nearest inline);animation-range:0 2rem}}";

const MOVES: [(&str, &str); 6] = [
    ("ot-pr-beam", "@property --pr-turn{syntax:\"<angle>\";inherits:false;initial-value:40deg}@keyframes ot-pr-turn{to{--pr-turn:400deg}}"),
    ("data-wait", "@keyframes ot-pr-wait{50%{opacity:.55}}"),
    ("data-rise", "@keyframes ot-pr-rise{from{opacity:0;translate:0 1.25rem}}"),
    ("ot-pr-slide", "@property --pr-fill{syntax:\"<length-percentage>\";inherits:true;initial-value:0px}"),
    ("ot-pr-code", "@keyframes ot-pr-no{25%,75%{translate:-.25rem 0}50%{translate:.25rem 0}}@keyframes ot-pr-nope{25%,75%{translate:-.25rem 0}50%{translate:.25rem 0}}"),
    ("ot-pr-cmp", "@keyframes ot-pr-lean{to{box-shadow:.75rem 0 .75rem -.75rem rgb(0 0 0/.25)}}"),
];

fn worn<N>(whole: &Part<N>, seen: &mut String) {
    for (name, text) in &whole.attrs {
        seen.push(' ');
        seen.push_str(if *name == "class" { text } else { name });
    }
    for kid in &whole.kids {
        if let Kid::Part(inner) = kid {
            worn(inner, seen);
        }
    }
}

fn hues(color: Color) -> String {
    let name = named(color);
    format!("[data-pr={name}]{{--pr-h:{}}}", hex(name))
}

fn fits() -> String {
    (4..=30).map(|long| format!(".ot-pr-cost[data-long=\"{long}\"]{{--pr-w:{:.1}cqi}}", 140.0 / f64::from(long))).collect()
}

fn cards(seen: &str, colors: &[Color], skins: &[&str], lays: &[&str]) -> (String, String) {
    let wears = |name: &str| seen.split_whitespace().any(|word| word == name);
    let mut css = format!("{BASE}{}", fits());
    for color in colors {
        let one = hues(*color);
        if !css.contains(&one) {
            css.push_str(&one);
        }
    }
    if ["data-popular", "data-raised", "data-tinted", "data-picked", "data-glow", "ot-pr-beam"].iter().any(|name| wears(name)) || lays.contains(&"minimal") {
        css.push_str(POPULAR);
    }
    for (name, block) in BLOCKS {
        if wears(name) && !(name == "data-glow" && wears("ot-pr-beam")) {
            css.push_str(block);
        }
    }
    css.extend(LAYS.iter().filter(|(name, _)| lays.contains(name)).map(|(_, block)| *block));
    for (name, block) in SKINS.iter().filter(|(name, _)| skins.contains(name)) {
        css.push_str(&block.replace('&', &format!(".ot-pr[data-skin={name}]")));
    }
    let moves = MOVES.iter().filter(|(name, _)| wears(name)).map(|(_, keys)| *keys).collect();
    (moves, css)
}

const READY: &str = ".ot-pr,.ot-pr-set{animation:ot-sa-ready 1ms .8s forwards}";

fn sheet(moves: &str, css: &str) -> String {
    let (inside, utilities) = lift(css);
    let layers = format!("{moves}{}", layered(&inside)).replace("SPRING", SPRING);
    if utilities.is_empty() { layers } else { format!("{layers}@layer utilities{{{utilities}}}") }
}

fn lift(css: &str) -> (String, String) {
    const MARK: &str = "@layer utilities{";
    let (mut inside, mut out, mut rest) = (String::new(), String::new(), css);
    while let Some(at) = rest.find(MARK) {
        inside.push_str(&rest[..at]);
        let body = &rest[at + MARK.len()..];
        let mut depth = 1;
        let end = body.bytes().position(|byte| {
            match byte {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            depth == 0
        }).unwrap_or(body.len());
        out.push_str(&body[..end]);
        rest = body.get(end + 1..).unwrap_or_default();
    }
    inside.push_str(rest);
    (inside, out)
}

pub fn one<N>(root: &Part<N>, color: Color, skin: Option<&str>, lay: &str, rolls: bool) -> String {
    let mut seen = String::new();
    worn(root, &mut seen);
    let skins: Vec<&str> = skin.into_iter().collect();
    let (moves, css) = cards(&seen, &[color], &skins, &[lay]);
    let digits = if rolls { format!("{}{READY}", slim(root, &stat_css::base())) } else { String::new() };
    format!("{digits}{}", sheet(&moves, &css))
}

pub struct Wears<'a> {
    pub colors: &'a [Color],
    pub skins: &'a [&'a str],
    pub plans: usize,
    pub rows: usize,
    pub columns: Option<usize>,
}

pub fn form(plans: usize, rows: usize, columns: Option<usize>) -> String {
    format!("{plans}-{rows}-{}", columns.unwrap_or(0))
}

fn across(plans: usize, columns: Option<usize>, rows: usize) -> String {
    let steps: Vec<(f64, usize)> = match (columns, plans) {
        (Some(1), _) | (None, 0 | 1) => Vec::new(),
        (Some(columns), _) => vec![(34.0, columns.min(2)), (13.0 * columns as f64, columns)],
        (None, 2) => vec![(34.0, 2)],
        (None, 3) => vec![(40.0, 3)],
        (None, 4) => vec![(34.0, 2), (56.0, 4)],
        (None, 5) => vec![(40.0, 3), (70.0, 5)],
        (None, 6) => vec![(34.0, 2), (40.0, 3)],
        _ => vec![(34.0, 2), (40.0, 3), (56.0, 4)],
    };
    let grid = format!(".ot-pr-grid[data-form=\"{}\"]", form(plans, rows, columns));
    let mut css = format!("{grid}>li{{grid-row:span {}}}{grid}>li>.ot-pr-list{{grid-row:6/span {rows}}}{grid}>li>.ot-pr-tail{{grid-row:{}}}", rows + 6, rows + 6);
    for (from, across) in &steps {
        css.push_str(&format!("@container(min-width:{from}rem){{{grid}{{--pr-k:.625;grid-template-columns:repeat({across},minmax(0,1fr))}}{grid}[data-joined]>li:nth-child(-n+{across}){{border-top:0}}{grid}[data-joined]>li:not(:nth-child({across}n+1)){{border-inline-start:1px solid var(--pr-line)}}"));
        if *across >= plans && plans > 1 {
            css.push_str(&format!("{grid}[data-joined]>li:first-child{{border-radius:1.5rem 0 0 1.5rem}}{grid}[data-joined]>li:last-child{{border-radius:0 1.5rem 1.5rem 0}}{grid}:not([data-joined])>li[data-popular]{{margin-block:-.75rem .5rem;padding-block:calc(var(--pr-pad) + .75rem)}}"));
        }
        css.push_str(&format!("}}@container(min-width:{}rem){{{grid}{{--pr-k:1}}}}", 18 * across));
    }
    css
}

fn numbered(most: usize) -> String {
    let mut css: String = (0..most).map(|at| format!(".ot-pr-seg[data-at=\"{at}\"]{{--pr-i:{at}}}")).collect();
    css.extend((1..=most).map(|count| format!(":is(.ot-pr-seg,.ot-pr-cmp)[data-n=\"{count}\"]{{--pr-n:{count}}}")));
    css
}

fn compared(plans: usize) -> String {
    let wide = 15.7 + 8.0 * plans as f64;
    let own = format!(".ot-pr-cmp[data-n=\"{plans}\"]");
    let mine = |block: &str| block.replace('&', &own);
    let mut css = format!("{TABLE}@container(max-width:39.99rem){{{}", mine(PHONE));
    for at in 1..=plans {
        css.push_str(&format!("{own}:has(.ot-pr-tabs>label:nth-child({at}) :checked) tr>:is(td,th[scope=col]):nth-child({}){{display:block}}", at + 1));
        css.push_str(&format!("{own}:has(.ot-pr-tabs>label:nth-child({at}) :checked) .ot-pr-tabs{{--pr-i:{}}}", at - 1));
    }
    css.push('}');
    if wide > 40.0 {
        css.push_str(&format!("@container(min-width:40rem) and (max-width:{:.2}rem){{{}}}", wide - 0.01, mine(SCROLL)));
    }
    css
}

pub fn set<N>(root: &Part<N>, wears: &Wears) -> String {
    let mut seen = String::new();
    worn(root, &mut seen);
    let has = |name: &str| seen.split_whitespace().any(|word| word == name);
    let (moves, mut css) = cards(&seen, wears.colors, wears.skins, &[]);
    css.push_str(SET);
    css.push_str(&across(wears.plans, wears.columns, wears.rows));
    for (name, block) in [("data-swipe", SWIPE), ("ot-pr-est", ESTIMATE), ("ot-pr-quiz", QUIZ)] {
        if has(name) {
            css.push_str(block);
        }
    }
    if ["ot-pr-seg", "ot-pr-coin", "ot-pr-seats", "ot-pr-card"].iter().any(|name| has(name)) {
        css.push_str(RICH);
        css.push_str(&numbered(9));
    }
    if has("ot-pr-cmp") {
        css.push_str(&compared(wears.plans));
    }
    format!("{}{READY}{}", slim(root, &stat_css::base()), sheet(&moves, &css))
}
