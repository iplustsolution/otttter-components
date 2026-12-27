use crate::kit::many_css::hex;

pub const SHADE: &str = "[--cf-d:0%] dark:[--cf-d:100%]";
pub const NIGHT: &str = "[--cf-d:100%]";
pub const DAY: &str = "[--cf-d:0%]";
pub const DEPTH: &str = "shadow-[0_1px_2px_rgb(28_25_23/.06),0_14px_28px_-12px_rgb(28_25_23/.2),0_44px_84px_-28px_rgb(28_25_23/.34)] dark:shadow-[0_1px_2px_rgb(0_0_0/.4),0_14px_28px_-12px_rgb(0_0_0/.6),0_44px_84px_-28px_rgb(0_0_0/.85)]";

pub const CALM: &str = "shadow-[0_1px_2px_rgb(28_25_23/.05),0_10px_24px_-14px_rgb(28_25_23/.16),0_28px_56px_-32px_rgb(28_25_23/.2)] dark:shadow-[0_1px_2px_rgb(0_0_0/.4),0_10px_24px_-14px_rgb(0_0_0/.5),0_28px_56px_-32px_rgb(0_0_0/.7)]";
pub const NIGHT_NO: &str = "border-white/20 bg-white/5 text-stone-100 hover:bg-white/10 dark:border-white/20 dark:bg-white/5 dark:text-stone-100 dark:hover:bg-white/10";
pub const DAY_NO: &str = "border-stone-900/20 bg-white/50 text-stone-800 hover:bg-white dark:border-stone-900/20 dark:bg-white/50 dark:text-stone-800 dark:hover:bg-white";

const HEAD:&str = "@layer theme,base,components,utilities;@layer components{@layer cf-base,cf-part,cf-look,cf-own;@layer cf-base{";

const KEYS: &str = "@keyframes ot-cf-arm{to{visibility:hidden}}\
@keyframes ot-cf-land{from{scale:.5;opacity:0}}\
@keyframes ot-cf-halo{from{scale:.7;opacity:.55}to{scale:1.75;opacity:0}}\
@keyframes ot-cf-nod{0%,to{rotate:0deg}28%{rotate:-11deg}58%{rotate:8deg}80%{rotate:-3deg}}\
@keyframes ot-cf-gut{from,to{scrollbar-gutter:stable}}";

const MOVES: &str = "@keyframes ot-cf-swap{from{opacity:0;translate:0 .4rem;filter:blur(3px)}}\
@keyframes ot-cf-draw{from{stroke-dashoffset:21}to{stroke-dashoffset:0}}\
@keyframes ot-cf-turn{to{rotate:360deg}}\
@keyframes ot-cf-shake{18%{translate:-5px 0}38%{translate:4px 0}58%{translate:-3px 0}78%{translate:2px 0}}\
@keyframes ot-cf-shakes{18%{translate:-5px 0}38%{translate:4px 0}58%{translate:-3px 0}78%{translate:2px 0}}\
@keyframes ot-cf-nudge{40%{scale:1.016}}\
@keyframes ot-cf-nudges{40%{scale:1.016}}";

const CORE: &str = r#"
.ot-cf{--cf-p:color-mix(in oklab,#fff,#211f1d var(--cf-d));--cf-ink:color-mix(in oklab,#1c1917,#fafaf9 var(--cf-d));--cf-dim:color-mix(in oklab,#57534e,#b5aea8 var(--cf-d));--cf-line:color-mix(in oklab,rgb(28 25 23/.1),rgb(255 255 255/.11) var(--cf-d));--cf-wash:color-mix(in oklab,rgb(28 25 23/.032),rgb(255 255 255/.045) var(--cf-d));--cf-top:color-mix(in oklab,rgb(255 255 255/.9),rgb(255 255 255/.07) var(--cf-d));
--cf-deep:color-mix(in oklab,color-mix(in oklab,var(--cf-h) 74%,#1c1917),color-mix(in oklab,var(--cf-h) 62%,#fff) var(--cf-d));--cf-tint:color-mix(in oklab,var(--cf-h) calc(10% + var(--cf-d)*.09),transparent);--cf-good:color-mix(in oklab,#047857,#34d399 var(--cf-d));--cf-bad:color-mix(in oklab,#b91c1c,#fca5a5 var(--cf-d));
--cf-in:cubic-bezier(.22,1,.36,1);--cf-spring:cubic-bezier(.22,1,.36,1);--cf-r:20px;--cf-w:28rem;--cf-x:1.5rem;--cf-f:.875rem;box-sizing:border-box;color:var(--cf-ink);font-size:var(--cf-f);line-height:1.5;text-align:start;-webkit-tap-highlight-color:transparent}
@supports(transition-timing-function:linear(0,1)){.ot-cf{--cf-spring:linear(0,.26 8%,.7 19%,.95 30%,1.035 40%,1.045 48%,1.01 66%,1)}}
.ot-cf *,.ot-cf ::before,.ot-cf ::after{box-sizing:border-box}
.ot-cf-card{position:relative;display:flex;flex-direction:column;width:100%;min-width:0;max-height:calc(100dvh - 2rem);overflow:clip;border:1px solid var(--cf-line);border-radius:var(--cf-r);background:var(--cf-p);background-clip:padding-box;outline:none;overflow-wrap:anywhere}
.ot-cf-card::before{content:"";position:absolute;inset:0;z-index:2;border-radius:calc(var(--cf-r) - 1px);box-shadow:inset 0 1px 0 var(--cf-top);pointer-events:none}
.ot-cf-head{display:flex;flex:none;align-items:flex-start;gap:1rem;padding:var(--cf-x) var(--cf-x) 1.25rem}
.ot-cf-words{flex:1;min-width:0;align-self:center}
.ot-cf-title{margin:0;color:var(--cf-ink);font-size:1.2143em;font-weight:620;line-height:1.35;letter-spacing:-.014em;text-wrap:balance}.ot-cf-swap{display:block}
.ot-cf-text{margin:0;padding-top:.3rem;color:var(--cf-dim);font-size:1em;line-height:1.55;text-wrap:pretty}
.ot-cf-fold{display:grid;min-height:0}.ot-cf-flat{display:flex;flex-direction:column;min-width:0;min-height:0;overflow:hidden}
.ot-cf-sign{position:relative;display:grid;flex:none;place-items:center;width:2.75rem;height:2.75rem;border-radius:.875rem;background:var(--cf-tint);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cf-h) 14%,transparent);color:var(--cf-deep);transition:background-color .3s ease,color .3s ease,box-shadow .3s ease}
.ot-cf-sign svg{width:1.375rem;height:1.375rem}.ot-cf-now{display:grid;place-items:center}
.ot-cf-halo{position:absolute;inset:0;border-radius:inherit;background:var(--cf-h);opacity:0;pointer-events:none}
.ot-cf:has(.ot-cf-yes:is(:hover,:focus-visible):not([aria-disabled])) .ot-cf-sign,.ot-cf[data-holding] .ot-cf-sign,.ot-cf:has(.ot-cf-slide[data-grab]) .ot-cf-sign{background:var(--cf-fill);box-shadow:inset 0 1px 0 rgb(255 255 255/.25),0 6px 16px -6px var(--cf-h);color:var(--cf-on)}
.ot-cf-x{display:grid;flex:none;place-items:center;width:2.25rem;height:2.25rem;margin:-.5rem -.625rem 0 0;padding:0;border:0;border-radius:50%;background:transparent;color:var(--cf-dim);cursor:pointer;transition:background-color .16s ease,color .16s ease,scale .16s ease}
[dir=rtl] .ot-cf-x{margin:-.5rem 0 0 -.625rem}.ot-cf-x svg{width:1.125rem;height:1.125rem}.ot-cf-x:hover{background:var(--cf-wash);color:var(--cf-ink)}.ot-cf-x:active{scale:.92}
.ot-cf :is(.ot-cf-x,.ot-cf-small,.ot-cf-bit,.ot-cf-plain):focus-visible{outline:2px solid var(--cf-deep);outline-offset:2px}
.ot-cf-foot{display:flex;flex:none;flex-wrap:wrap;align-items:center;justify-content:flex-end;gap:.625rem;padding:1rem var(--cf-x);border-top:1px solid var(--cf-line);background:var(--cf-wash)}
.ot-cf-yes,.ot-cf-yes>span:last-child{min-width:0}
.ot-cf-out{position:absolute;inset:-100vmax;z-index:-1;display:block;margin:0;padding:0;border:0;background:transparent;cursor:default;-webkit-tap-highlight-color:transparent}
.ot-cf-guard{position:absolute;inset:-100vmax;z-index:50;animation:ot-cf-arm .34s step-end forwards}
@media(prefers-reduced-motion:no-preference){.ot-cf-sign{animation:ot-cf-land .5s .05s var(--cf-spring) backwards}.ot-cf-halo{animation:ot-cf-halo .9s .16s ease-out both}.ot-cf-now>svg{animation:ot-cf-nod .62s .2s ease-in-out}}
@media(forced-colors:active){.ot-cf-sign{border:1px solid}}
"#;

const ROOM: [(&str, &str); 10] = [
    ("size-xs", ".ot-cf[data-size=xs]{--cf-w:20rem;--cf-x:1.25rem;--cf-r:16px;--cf-f:.8125rem}"),
    ("size-sm", ".ot-cf[data-size=sm]{--cf-w:24rem;--cf-x:1.25rem;--cf-r:18px;--cf-f:.8125rem}"),
    ("size-lg", ".ot-cf[data-size=lg]{--cf-w:32rem;--cf-x:1.75rem;--cf-r:22px;--cf-f:.9375rem}"),
    ("size-xl", ".ot-cf[data-size=xl]{--cf-w:36rem;--cf-x:2rem;--cf-r:24px;--cf-f:1rem}"),
    ("round-0", ".ot-cf[data-round=\"0\"]{--cf-r:0px}"),
    ("round-sm", ".ot-cf[data-round=sm]{--cf-r:8px}"),
    ("round-md", ".ot-cf[data-round=md]{--cf-r:12px}"),
    ("round-lg", ".ot-cf[data-round=lg]{--cf-r:16px}"),
    ("round-xl", ".ot-cf[data-round=xl]{--cf-r:24px}"),
    ("round-full", ".ot-cf[data-round=full]{--cf-r:32px}"),
];

const PART: [(&str, &str); 23] = [
    ("pop", r#"
.ot-cf-pop{position:fixed;inset:0;width:calc(100% - 2rem);max-width:var(--cf-w);height:fit-content;max-height:none;margin:auto;padding:0;overflow:visible;border:0;background:transparent;outline:none;opacity:0;scale:.965;translate:0 .625rem;transition:opacity .17s cubic-bezier(.4,0,1,1),scale .17s cubic-bezier(.4,0,1,1),translate .17s cubic-bezier(.4,0,1,1),overlay .2s allow-discrete,display .2s allow-discrete}
.ot-cf-pop:is([open],:popover-open){opacity:1;scale:1;translate:0 0;transition-duration:.26s,.26s,.26s,.26s,.26s;transition-timing-function:ease-out,var(--cf-in),var(--cf-in),linear,linear}
@starting-style{.ot-cf-pop:is([open],:popover-open){opacity:0;scale:.965;translate:0 .625rem}}
.ot-cf-after{position:fixed;inset:0;z-index:9999;visibility:hidden;transition:visibility 0s .36s}.ot-cf-pop:is([open],:popover-open)+.ot-cf-after{visibility:visible;pointer-events:none;transition:none}
.ot-cf-pop::backdrop{background:color-mix(in oklab,rgb(12 10 9/.45),rgb(12 10 9/.64) var(--cf-d,0%));opacity:0;transition:opacity .2s ease,overlay .2s allow-discrete,display .2s allow-discrete}
.ot-cf-pop:is([open],:popover-open)::backdrop{opacity:1}@starting-style{.ot-cf-pop:is([open],:popover-open)::backdrop{opacity:0}}
@media(min-width:640px){.ot-cf-pop[data-top]{margin-top:8vh}}
@media(max-width:639.98px){.ot-cf-pop:not([data-center]){width:100%;max-width:none;margin:auto 0 0;opacity:1;scale:1;translate:0 calc(100% + 3rem);transition-duration:.22s}
.ot-cf-pop:not([data-center]):is([open],:popover-open){translate:0 0;transition-duration:.36s}@starting-style{.ot-cf-pop:not([data-center]):is([open],:popover-open){opacity:1;scale:1;translate:0 calc(100% + 3rem)}}
.ot-cf-pop:not([data-center]) .ot-cf-card{max-height:92dvh;border-width:1px 0 0;border-end-start-radius:0;border-end-end-radius:0;padding-bottom:env(safe-area-inset-bottom)}
.ot-cf-pop:not([data-center]) .ot-cf-card::after{content:"";position:absolute;inset:.5rem 0 auto;width:2.25rem;height:.25rem;margin:auto;border-radius:9px;background:var(--cf-line)}}
@media(prefers-reduced-motion:reduce){.ot-cf-pop.ot-cf-pop,.ot-cf-pop.ot-cf-pop:is([open],:popover-open){scale:1;translate:0 0}.ot-cf-pop.ot-cf-pop:not([open],:popover-open){opacity:0}@starting-style{.ot-cf-pop.ot-cf-pop:is([open],:popover-open){opacity:0;scale:1;translate:0 0}}}
LOCK"#),
    ("near", r#"
.ot-cf-near{display:inline-flex;max-width:100%;anchor-name:--ot-cf;anchor-scope:--ot-cf}
.ot-cf-pop[data-form=near]{--cf-w:20rem;--cf-x:1rem;--cf-r:14px;--cf-f:.8125rem}
.ot-cf[data-form=near] .ot-cf-head{gap:.75rem;padding-bottom:.875rem}.ot-cf[data-form=near] .ot-cf-sign{width:2rem;height:2rem;border-radius:.625rem}.ot-cf[data-form=near] .ot-cf-sign svg{width:1.0625rem;height:1.0625rem}.ot-cf[data-form=near] .ot-cf-title{font-size:1.0769em}.ot-cf[data-form=near] .ot-cf-foot{padding-block:.75rem}.ot-cf[data-form=near] .ot-cf-x{margin-top:-.375rem}
.ot-cf[data-form=near] .ot-cf-guard{inset:0}
@media(min-width:640px){.ot-cf-pop[data-form=near]::backdrop{background:transparent}
@supports(anchor-scope:all){.ot-cf-pop[data-form=near]{inset:auto;margin:8px 0;width:min(var(--cf-w),calc(100vw - 1rem));position-anchor:--ot-cf;position-area:bottom span-right;position-try-fallbacks:flip-block,flip-inline,flip-block flip-inline;transform-origin:1.5rem 0;translate:0 -5px}.ot-cf-pop[data-form=near]:is([open],:popover-open){translate:0 0;transition-duration:.2s}@starting-style{.ot-cf-pop[data-form=near]:is([open],:popover-open){translate:0 -5px}}
.ot-cf-pop[data-form=near][data-top]{position-area:top span-right;transform-origin:1.5rem 100%;margin:8px 0}.ot-cf-pop[data-form=near][data-end]{position-area:bottom span-left;transform-origin:calc(100% - 1.5rem) 0}.ot-cf-pop[data-form=near][data-top][data-end]{position-area:top span-left;transform-origin:calc(100% - 1.5rem) 100%}}}
"#),
    ("bound", r#"
.ot-cf-layer{position:fixed;inset:0;z-index:80;display:flex;align-items:center;justify-content:center;padding:1rem;visibility:hidden;transition:visibility .32s}
.ot-cf-layer[data-open=true]{visibility:visible;transition-duration:0s}
.ot-cf-layer>.ot-cf-out{inset:0;z-index:0;background:color-mix(in oklab,rgb(12 10 9/.45),rgb(12 10 9/.64) var(--cf-d));opacity:0;transition:opacity .2s ease}.ot-cf-layer[data-open=true]>.ot-cf-out{opacity:1}
.ot-cf-layer[data-blur]>.ot-cf-out{-webkit-backdrop-filter:blur(6px);backdrop-filter:blur(6px)}
.ot-cf-sheet{position:relative;width:100%;max-width:var(--cf-w);outline:none;opacity:0;scale:.965;translate:0 .625rem;transition:opacity .17s cubic-bezier(.4,0,1,1),scale .17s cubic-bezier(.4,0,1,1),translate .17s cubic-bezier(.4,0,1,1)}
.ot-cf-layer[data-open=true]>.ot-cf-sheet{opacity:1;scale:1;translate:0 0;transition-duration:.26s;transition-timing-function:ease-out,var(--cf-in),var(--cf-in)}
.ot-cf-layer:not([data-open=true]) :is(.ot-cf-guard,.ot-cf-sign,.ot-cf-halo,.ot-cf-arc,svg){animation:none}
@media(min-width:640px){.ot-cf-layer[data-top]{align-items:flex-start;padding-top:8vh}}
@media(max-width:639.98px){.ot-cf-layer:not([data-center]){align-items:flex-end;padding:0}.ot-cf-layer:not([data-center])>.ot-cf-sheet{max-width:none;opacity:1;scale:1;translate:0 calc(100% + 3rem);transition-duration:.22s}.ot-cf-layer[data-open=true]:not([data-center])>.ot-cf-sheet{translate:0 0;transition-duration:.36s}
.ot-cf-layer:not([data-center]) .ot-cf-card{max-height:92dvh;border-width:1px 0 0;border-end-start-radius:0;border-end-end-radius:0;padding-bottom:env(safe-area-inset-bottom)}
.ot-cf-layer:not([data-center]) .ot-cf-card::after{content:"";position:absolute;inset:.5rem 0 auto;width:2.25rem;height:.25rem;margin:auto;border-radius:9px;background:var(--cf-line)}}
@media(prefers-reduced-motion:reduce){.ot-cf-layer.ot-cf-layer>.ot-cf-sheet{opacity:0;scale:1;translate:0 0}.ot-cf-layer.ot-cf-layer[data-open=true]>.ot-cf-sheet{opacity:1}}
@supports(overflow:hidden){html:has(.ot-cf-layer[data-open=true]){overflow:hidden;scrollbar-gutter:stable}}
@supports(animation-timeline:scroll()){html:has(.ot-cf-layer[data-open=true]){scrollbar-gutter:auto;animation:ot-cf-gut linear both;animation-timeline:scroll(self)}}
"#),
    ("card", r#"
.ot-cf-stage{position:relative;width:100%;max-width:var(--cf-w);margin-inline:auto}.ot-cf-stage .ot-cf-card{max-height:none}
"#),
    ("line", r#"
.ot-cf-inline{position:relative;display:inline-flex;max-width:100%;vertical-align:middle}.ot-cf-was{display:inline-flex;max-width:100%}
.ot-cf-pill{display:inline-flex;align-items:center;gap:.25rem;max-width:100%;min-height:2.5rem;padding:.25rem;padding-inline-start:.875rem;border-radius:var(--cf-r);background:var(--cf-p);box-shadow:0 0 0 1px var(--cf-line),inset 0 1px 0 var(--cf-top),0 1px 2px rgb(28 25 23/.06),0 8px 18px -10px rgb(28 25 23/.28);outline:none;font-size:var(--cf-f);font-weight:500}
.ot-cf-inline{--cf-r:12px;--cf-f:.8125rem}.ot-cf-asks{min-width:0;margin-inline-end:.375rem;overflow-wrap:anywhere}.ot-cf-asks[data-bad]{color:var(--cf-bad)}
.ot-cf-bit{display:inline-flex;flex:none;align-items:center;gap:.375rem;min-height:2rem;padding:0 .75rem;border:0;border-radius:8px;background:transparent;color:var(--cf-ink);font:inherit;font-weight:600;white-space:nowrap;cursor:pointer;transition:background-color .15s ease,color .15s ease,scale .15s ease,filter .15s ease}.ot-cf-bit:hover{background:color-mix(in oklab,var(--cf-ink) 7%,transparent)}.ot-cf-bit:active{scale:.96}
.ot-cf-bit.ot-cf-yes{background:var(--cf-fill);color:var(--cf-on);box-shadow:inset 0 1px 0 rgb(255 255 255/.2)}.ot-cf-bit.ot-cf-yes:hover{filter:brightness(1.08)}.ot-cf-bit.ot-cf-undo{color:var(--cf-deep)}.ot-cf-bit[aria-disabled]{opacity:.7;cursor:progress}.ot-cf-bit svg{width:1rem;height:1rem}
.ot-cf-pill>.ot-cf-ok{display:grid;color:var(--cf-good)}.ot-cf-pill>.ot-cf-ok svg{width:1.125rem;height:1.125rem}.ot-cf-pill[data-good]{padding-inline:.75rem .5rem}.ot-cf-pill>.ot-cf-count{margin-inline:-.5rem .375rem}
@keyframes ot-cf-grow{from{opacity:0;scale:.94;clip-path:inset(0 30% 0 30% round 12px)}to{opacity:1;scale:1;clip-path:inset(-20px round 12px)}}
@media(prefers-reduced-motion:no-preference){.ot-cf-pill{animation:ot-cf-grow .28s var(--cf-in)}body:has([data-o]) .ot-cf-inline[data-live] .ot-cf-was{animation:ot-cf-swap .24s var(--cf-in)}}
@media(pointer:coarse){.ot-cf-bit{min-height:2.5rem}.ot-cf-pill{min-height:3rem}}
"#),
    ("body", r#"
.ot-cf-body{display:flex;flex:1 1 auto;flex-direction:column;gap:1rem;min-height:0;overflow-y:auto;overscroll-behavior:contain;padding:.125rem var(--cf-x) 1.375rem;color:var(--cf-dim);scrollbar-width:thin}
"#),
    ("still", r#"
.ot-cf[data-still] :is(.ot-cf-sign,.ot-cf-halo,.ot-cf-now,svg:not(.ot-cf-spin,.ot-cf-ring)){animation:none}
"#),
    ("blur", r#"
.ot-cf-pop[data-blur]::backdrop{-webkit-backdrop-filter:blur(6px);backdrop-filter:blur(6px)}
"#),
    ("rich", r#"
.ot-cf-fold{grid-template-rows:1fr;transition:grid-template-rows .34s var(--cf-in),opacity .2s ease}.ot-cf[data-phase=done] .ot-cf-fold{grid-template-rows:0fr;opacity:0;visibility:hidden;transition:grid-template-rows .34s var(--cf-in),opacity .2s ease,visibility .34s}
.ot-cf-spin{animation:ot-cf-turn .8s linear infinite}@media(prefers-reduced-motion:reduce){.ot-cf-spin{animation-duration:3.2s}.ot-cf-fold{transition:none}}
.ot-cf-why{flex-basis:100%;margin:0 0 .125rem;color:var(--cf-deep);font-size:.9286em;font-weight:500;line-height:1.4;text-align:end}.ot-cf-why[data-calm]{color:var(--cf-dim);font-weight:400}.ot-cf-why:empty{position:absolute;width:1px;height:1px;margin:0;overflow:hidden}
.ot-cf-fail{display:flex;flex-basis:100%;align-items:flex-start;gap:.5rem;margin:0 0 .25rem;padding:.5rem .75rem;border-radius:10px;background:color-mix(in oklab,var(--cf-bad) 10%,transparent);color:var(--cf-bad);font-size:.9286em;font-weight:500;line-height:1.45}.ot-cf-fail svg{width:1rem;height:1rem;margin-top:.15em}.ot-cf-fail>span:first-child{flex:none}
.ot-cf .ot-cf-yes[aria-disabled]{pointer-events:auto!important;opacity:1!important;border-color:transparent!important;background:color-mix(in oklab,var(--cf-ink) 9%,transparent)!important;box-shadow:none!important;color:color-mix(in oklab,var(--cf-ink) 66%,transparent)!important;cursor:not-allowed;transition:background-color .35s ease,color .35s ease,scale .2s ease}.ot-cf[data-phase=busy] .ot-cf-foot button{cursor:progress}.ot-cf[data-phase=busy] .ot-cf-no{opacity:.5}
.ot-cf-yes>svg{flex:none;width:1.125rem;height:1.125rem}
.ot-cf-orbit{position:absolute;inset:-5px;color:var(--cf-h)}.ot-cf-orbit svg.ot-cf-spin{width:100%;height:100%;stroke-width:1.1}
.ot-cf-draw{stroke-dasharray:21}
.ot-cf[data-phase=done] .ot-cf-sign{background:color-mix(in oklab,#059669 16%,transparent);box-shadow:inset 0 0 0 1px rgb(5 150 105/.25);color:var(--cf-good)}.ot-cf[data-phase=done] .ot-cf-halo{background:#059669}.ot-cf[data-phase=done] .ot-cf-head{padding-bottom:var(--cf-x);transition:padding .34s var(--cf-in)}
@media(prefers-reduced-motion:no-preference){.ot-cf-why[data-shake=odd],.ot-cf-fail{animation:ot-cf-shake .36s ease-out}.ot-cf-why[data-shake=even]{animation:ot-cf-shakes .36s ease-out}.ot-cf-card[data-nudge=odd]{animation:ot-cf-nudge .26s ease-in-out}.ot-cf-card[data-nudge=even]{animation:ot-cf-nudges .26s ease-in-out}
.ot-cf[data-phase=done] .ot-cf-draw{animation:ot-cf-draw .42s .1s cubic-bezier(.6,0,.2,1) both}.ot-cf[data-phase=done] .ot-cf-now>svg{animation:none}.ot-cf[data-phase=done] .ot-cf-swap{animation:ot-cf-swap .32s var(--cf-in)}
.ot-cf[data-phase=done] .ot-cf-halo{animation:ot-cf-shine .8s .08s ease-out both}@keyframes ot-cf-shine{from{scale:.7;opacity:.5}to{scale:1.9;opacity:0}}
.ot-cf[data-ready] .ot-cf-yes::after{content:"";position:absolute;inset:0;z-index:-1;border-radius:inherit;background:linear-gradient(105deg,transparent 35%,rgb(255 255 255/.45) 50%,transparent 65%) no-repeat;background-size:220% 100%;animation:ot-cf-wake .8s .05s ease-out both}@keyframes ot-cf-wake{from{background-position:140% 0}to{background-position:-60% 0;opacity:0}}}
"#),
    ("rows", r#"
.ot-cf-block{padding:.75rem .875rem;border-radius:12px;background:var(--cf-wash);box-shadow:inset 0 0 0 1px var(--cf-line);transition:background-color .25s ease,box-shadow .25s ease,opacity .25s ease}.ot-cf-label{margin:0 0 .4rem;color:var(--cf-dim);font-size:.8571em;font-weight:600;line-height:1.35}
.ot-cf-rows{display:grid;gap:.375rem;margin:0;padding:0;list-style:none;color:var(--cf-ink)}.ot-cf-rows li{display:flex;align-items:flex-start;gap:.5rem;line-height:1.45}
.ot-cf-dot{display:grid;flex:none;place-items:center;width:1.0714em;height:1.45em;color:var(--cf-dim)}.ot-cf-dot svg{width:1em;height:1em}.ot-cf-lost .ot-cf-dot{color:var(--cf-bad)}.ot-cf-kept .ot-cf-dot{color:var(--cf-good)}
.ot-cf-lost li>span:last-child{background:linear-gradient(currentColor,currentColor) no-repeat 0 56%/0 1px;transition:background-size .32s var(--cf-in),color .25s ease}[dir=rtl] .ot-cf-lost li>span:last-child{background-position:100% 56%}
.ot-cf:has(.ot-cf-yes:is(:hover,:focus-visible):not([aria-disabled])) .ot-cf-lost li>span:last-child,.ot-cf[data-holding] .ot-cf-lost li>span:last-child{background-size:100% 1px;color:var(--cf-dim)}
.ot-cf:has(.ot-cf-yes:is(:hover,:focus-visible):not([aria-disabled])) .ot-cf-lost,.ot-cf[data-holding] .ot-cf-lost{background:color-mix(in oklab,var(--cf-bad) 7%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cf-bad) 24%,transparent)}
.ot-cf:has(.ot-cf-no:is(:hover,:focus-visible)) .ot-cf-kept{background:color-mix(in oklab,var(--cf-good) 8%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cf-good) 24%,transparent)}
"#),
    ("people", r#"
.ot-cf-people{display:flex;align-items:center;gap:.75rem}.ot-cf-faces{display:flex;flex:none}.ot-cf-names{min-width:0;color:var(--cf-ink);font-weight:500;line-height:1.4}
.ot-cf-face{--cf-c:#78716c;display:grid;flex:none;place-items:center;width:2rem;height:2rem;border-radius:50%;background:color-mix(in oklab,var(--cf-c) 22%,var(--cf-p));box-shadow:0 0 0 2px var(--cf-p),inset 0 0 0 1px color-mix(in oklab,var(--cf-c) 26%,transparent);color:color-mix(in oklab,color-mix(in oklab,var(--cf-c) 62%,#1c1917),color-mix(in oklab,var(--cf-c) 50%,#fff) var(--cf-d));font-size:.6875rem;font-style:normal;font-weight:700;letter-spacing:.01em}
.ot-cf-face+.ot-cf-face{margin-inline-start:-.3125rem}
"#),
    ("files", r#"
.ot-cf-files{display:grid;margin:0;padding:.25rem .875rem;border-radius:12px;background:var(--cf-wash);box-shadow:inset 0 0 0 1px var(--cf-line);list-style:none;color:var(--cf-ink)}.ot-cf-files li{display:flex;align-items:center;gap:.625rem;min-height:2.5rem;transition:opacity .25s ease,translate .25s var(--cf-in)}.ot-cf-files li+li{border-top:1px solid var(--cf-line)}.ot-cf-files small{margin-inline-start:auto;flex:none;color:var(--cf-dim);font-size:.9286em;font-variant-numeric:tabular-nums}
.ot-cf-file{--cf-c:#78716c;display:grid;flex:none;place-items:center;width:2.125rem;height:1.5rem;border-radius:6px;background:color-mix(in oklab,var(--cf-c) 16%,transparent);color:color-mix(in oklab,color-mix(in oklab,var(--cf-c) 62%,#1c1917),color-mix(in oklab,var(--cf-c) 50%,#fff) var(--cf-d));font-size:.625rem;font-weight:700;letter-spacing:.02em}.ot-cf-file svg{width:1rem;height:1rem}.ot-cf-name{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:500}.ot-cf-rest{color:var(--cf-dim)}
.ot-cf[data-level=danger]:has(.ot-cf-yes:is(:hover,:focus-visible):not([aria-disabled])) .ot-cf-files li,.ot-cf[data-level=critical]:has(.ot-cf-yes:is(:hover,:focus-visible):not([aria-disabled])) .ot-cf-files li,.ot-cf[data-holding] .ot-cf-files li{opacity:.42}
"#),
    ("facts", r#"
.ot-cf-changes{display:grid;margin:0;padding:.25rem .875rem;border-radius:12px;background:var(--cf-wash);box-shadow:inset 0 0 0 1px var(--cf-line)}.ot-cf-changes>div{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:.125rem 1rem;min-height:2.5rem;padding:.375rem 0}.ot-cf-changes>div+div{border-top:1px solid var(--cf-line)}.ot-cf-changes dd{display:flex;flex-wrap:wrap;align-items:center;gap:.5rem;margin:0}.ot-cf-changes del{color:var(--cf-dim);text-decoration-thickness:1px}.ot-cf-changes ins{color:var(--cf-ink);font-weight:600;text-decoration:none}.ot-cf-to{display:grid;color:var(--cf-dim)}.ot-cf-to svg{width:.875rem;height:.875rem}[dir=rtl] .ot-cf-to svg{scale:-1 1}
.ot-cf-cost{display:flex;align-items:flex-end;justify-content:space-between;gap:1rem;margin:0;color:var(--cf-ink)}.ot-cf-for{display:grid}.ot-cf-for b{font-weight:600}.ot-cf-for small{color:var(--cf-dim);font-size:.9286em}.ot-cf-cost{flex-wrap:wrap}.ot-cf-for{flex:1 1 6rem;min-width:0}.ot-cf-cost strong{flex:none;max-width:100%;overflow-wrap:normal;font-size:1.7143em;font-weight:650;line-height:1.15;letter-spacing:-.03em;font-variant-numeric:tabular-nums}
.ot-cf-risk{--cf-m:#059669;display:flex;align-items:center;gap:.75rem;color:var(--cf-ink)}.ot-cf-risk[data-tone=middle]{--cf-m:#d97706}.ot-cf-risk[data-tone=high]{--cf-m:#dc2626}.ot-cf-risk>span:first-child{color:var(--cf-dim)}.ot-cf-risk b{font-weight:600}.ot-cf-bars{display:grid;flex:1;grid-template-columns:repeat(5,1fr);gap:.25rem}.ot-cf-bars i{height:.375rem;border-radius:9px;background:color-mix(in oklab,var(--cf-ink) 11%,transparent)}.ot-cf-bars i[data-on]{background:var(--cf-m)}
@media(prefers-reduced-motion:no-preference){.ot-cf-bars i[data-on]{transform-origin:0;animation:ot-cf-fillup .34s calc(.12s + var(--i,0)*.05s) var(--cf-in) backwards}.ot-cf-bars i:nth-child(2){--i:1}.ot-cf-bars i:nth-child(3){--i:2}.ot-cf-bars i:nth-child(4){--i:3}.ot-cf-bars i:nth-child(5){--i:4}@keyframes ot-cf-fillup{from{scale:0 1}}}
@media(forced-colors:active){.ot-cf-bars i[data-on]{background:CanvasText}}
"#),
    ("checks", r#"
.ot-cf-ticks{display:grid;gap:.125rem;margin-inline:-.5rem}.ot-cf-tick{display:flex;align-items:flex-start;gap:.625rem;padding:.4375rem .5rem;border-radius:9px;color:var(--cf-ink);line-height:1.45;cursor:pointer;transition:background-color .15s ease}.ot-cf-tick:hover{background:var(--cf-wash)}
.ot-cf-box{position:relative;display:inline-grid;flex:none;place-items:center;width:1.125rem;height:1.125rem;margin-top:.1em;color:var(--cf-on)}.ot-cf-check{position:absolute;inset:0;width:100%;height:100%;margin:0;appearance:none;border-radius:6px;background:var(--cf-p);box-shadow:inset 0 0 0 1.5px color-mix(in oklab,var(--cf-ink) 48%,transparent);cursor:pointer;transition:background-color .16s ease,box-shadow .16s ease,scale .2s var(--cf-spring)}.ot-cf-check:checked{background:var(--cf-fill);box-shadow:inset 0 0 0 1.5px var(--cf-fill)}.ot-cf-check:active{scale:.88}.ot-cf-check:focus-visible{outline:2px solid var(--cf-deep);outline-offset:2px}
.ot-cf-box svg{position:relative;width:.875rem;height:.875rem;stroke-width:3.2;pointer-events:none}.ot-cf-box .ot-cf-draw{stroke-dasharray:21;stroke-dashoffset:21;opacity:0;transition:stroke-dashoffset .24s cubic-bezier(.6,0,.2,1),opacity .01s .2s}.ot-cf-box .ot-cf-check:checked+svg .ot-cf-draw{stroke-dashoffset:0;opacity:1;transition-delay:0s}
.ot-cf-again{display:inline-flex;flex:1 1 auto;align-items:center;gap:.5rem;margin-inline-end:auto;padding-block:.375rem;color:var(--cf-dim);cursor:pointer}.ot-cf-again .ot-cf-box{margin-top:0}.ot-cf-again:hover{color:var(--cf-ink)}
@media(forced-colors:active){.ot-cf-check{border:1px solid}}
"#),
    ("fields", r#"
.ot-cf-gate{display:grid;gap:.5rem}.ot-cf-ask{color:var(--cf-ink);font-weight:500;line-height:1.9}.ot-cf-word{display:inline;margin-inline:.125rem;padding:.1875rem .4375rem;border-radius:7px;background:color-mix(in oklab,var(--cf-ink) 7%,transparent);box-shadow:inset 0 0 0 1px var(--cf-line);font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:.9286em;font-weight:600;white-space:pre-wrap;box-decoration-break:clone;-webkit-box-decoration-break:clone;-webkit-user-select:none;user-select:none}.ot-cf-word[data-free]{-webkit-user-select:all;user-select:all}
.ot-cf-word i{font-style:normal;border-radius:3px;transition:color .16s ease,background-color .16s ease}.ot-cf-word i[data-on]{background:color-mix(in oklab,var(--cf-good) 20%,transparent);color:var(--cf-good)}.ot-cf-word i[data-off]{background:color-mix(in oklab,var(--cf-bad) 20%,transparent);color:var(--cf-bad)}
.ot-cf-line{position:relative;display:block}.ot-cf-field{width:100%;height:2.75rem;padding:0 2.5rem 0 .875rem;border:0;border-radius:11px;background:var(--cf-p);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cf-ink) 24%,transparent);color:var(--cf-ink);font:inherit;font-size:max(1em,16px);outline:none;transition:box-shadow .16s ease}[dir=rtl] .ot-cf-field{padding:0 .875rem 0 2.5rem}
.ot-cf-field:focus{box-shadow:inset 0 0 0 1.5px var(--cf-deep),0 0 0 4px color-mix(in oklab,var(--cf-h) 18%,transparent)}.ot-cf-line[data-good] .ot-cf-field{box-shadow:inset 0 0 0 1.5px var(--cf-good),0 0 0 4px color-mix(in oklab,var(--cf-good) 14%,transparent)}
.ot-cf-line :is(.ot-cf-ok,.ot-cf-key){position:absolute;inset-block:0;inset-inline-end:.75rem;display:grid;place-items:center;color:var(--cf-good);pointer-events:none}.ot-cf-line .ot-cf-key{color:var(--cf-dim)}.ot-cf-line :is(.ot-cf-ok,.ot-cf-key) svg{width:1.125rem;height:1.125rem}.ot-cf-line .ot-cf-draw{stroke-dasharray:21;stroke-dashoffset:21;opacity:0}.ot-cf-line[data-good] .ot-cf-draw{stroke-dashoffset:0;opacity:1;transition:stroke-dashoffset .3s cubic-bezier(.6,0,.2,1)}
.ot-cf-code{position:relative;display:inline-block;justify-self:start;max-width:100%;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:1.25rem;font-weight:600}.ot-cf-cells{display:flex;gap:.375rem}.ot-cf-cells i{width:2.625rem;height:3rem;border-radius:11px;background:var(--cf-p);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cf-ink) 24%,transparent);transition:box-shadow .16s ease,background-color .16s ease}.ot-cf-cells i[data-on]{background:var(--cf-tint)}.ot-cf-code:focus-within .ot-cf-cells i[data-at]{box-shadow:inset 0 0 0 1.5px var(--cf-deep),0 0 0 3px color-mix(in oklab,var(--cf-h) 18%,transparent)}.ot-cf-code[data-bad] .ot-cf-cells i{box-shadow:inset 0 0 0 1.5px var(--cf-bad)}
.ot-cf-digits{position:absolute;inset:0;width:calc(100% + 3rem);height:100%;padding:0;padding-inline-start:calc(1.3125rem - .5ch);border:0;background:transparent;color:var(--cf-ink);font:inherit;letter-spacing:calc(3rem - 1ch);outline:none;clip-path:inset(0 3rem 0 0)}
@media(max-width:400px){.ot-cf-cells i{width:2.25rem}.ot-cf-digits{padding-inline-start:calc(1.125rem - .5ch);letter-spacing:calc(2.625rem - 1ch)}}
@media(forced-colors:active){.ot-cf-field,.ot-cf-cells i{border:1px solid}}
"#),
    ("second", r#"
.ot-cf-second{display:flex;align-items:center;gap:.75rem;padding:.625rem .75rem;border-radius:12px;background:var(--cf-wash);box-shadow:inset 0 0 0 1px var(--cf-line);transition:background-color .3s ease,box-shadow .3s ease}.ot-cf-second .ot-cf-names{flex:1}.ot-cf-second[data-state=good]{background:color-mix(in oklab,var(--cf-good) 9%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cf-good) 28%,transparent)}
.ot-cf-second>.ot-cf-ok{display:grid;color:var(--cf-good)}.ot-cf-second>.ot-cf-ok svg{width:1.25rem;height:1.25rem}.ot-cf-second .ot-cf-draw{stroke-dasharray:21}
.ot-cf-small{flex:none;min-height:2rem;padding:0 .75rem;border:0;border-radius:9px;background:var(--cf-p);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cf-ink) 18%,transparent),0 1px 2px rgb(28 25 23/.06);color:var(--cf-ink);font:inherit;font-size:.9286em;font-weight:600;cursor:pointer;transition:background-color .15s ease,scale .15s ease}.ot-cf-small:hover{background:color-mix(in oklab,var(--cf-ink) 5%,var(--cf-p))}.ot-cf-small:active{scale:.96}
.ot-cf-dots{display:flex;gap:.25rem}.ot-cf-dots i{width:.3125rem;height:.3125rem;border-radius:50%;background:var(--cf-dim);animation:ot-cf-blink 1.2s ease-in-out infinite}.ot-cf-dots i:nth-child(2){animation-delay:.16s}.ot-cf-dots i:nth-child(3){animation-delay:.32s}@keyframes ot-cf-blink{0%,70%,to{opacity:.3}35%{opacity:1}}
@media(prefers-reduced-motion:no-preference){.ot-cf-second[data-state=good] .ot-cf-draw{animation:ot-cf-draw .4s cubic-bezier(.6,0,.2,1) both}}
"#),
    ("clock", r#"
.ot-cf-count{position:relative;display:inline-grid;flex:none;place-items:center;width:1.5rem;height:1.5rem;margin-inline-end:-.25rem}.ot-cf-yes>.ot-cf-count{margin-inline:-.25rem 0}.ot-cf-count .ot-cf-ring{position:absolute;inset:0;width:100%!important;height:100%!important;stroke-width:2}.ot-cf-count b{font-size:.625rem;font-weight:700;line-height:1;font-variant-numeric:tabular-nums}
.ot-cf-arc{stroke-dasharray:48;stroke-dashoffset:0;animation:ot-cf-empty var(--cf-ends,10s) linear forwards}.ot-cf-yes .ot-cf-count .ot-cf-arc{animation-duration:var(--cf-wait,5s)}@keyframes ot-cf-empty{to{stroke-dashoffset:48}}
"#),
    ("hold", r#"
.ot-cf .ot-cf-yes[data-hold]{overflow:clip;touch-action:none;-webkit-touch-callout:none}.ot-cf-fill{position:absolute;inset:0;z-index:-1;border-radius:inherit;background:linear-gradient(90deg,rgb(0 0 0/.16),rgb(0 0 0/.3));transform-origin:0 50%;scale:0 1;transition:scale .36s var(--cf-in)}[dir=rtl] .ot-cf-fill{transform-origin:100% 50%}
.ot-cf[data-holding] .ot-cf-fill{scale:1 1;transition:scale var(--cf-hold,1.2s) linear}.ot-cf-yes[data-hold]>.ot-cf-ring .ot-cf-arc{animation:none;stroke-dashoffset:48;transition:stroke-dashoffset .36s var(--cf-in)}.ot-cf[data-holding] .ot-cf-yes>.ot-cf-ring .ot-cf-arc{stroke-dashoffset:0;transition:stroke-dashoffset var(--cf-hold,1.2s) linear}
.ot-cf[data-holding] .ot-cf-yes{scale:.985}
@media(prefers-reduced-motion:no-preference){.ot-cf[data-holding] .ot-cf-now{animation:ot-cf-fear var(--cf-hold,1.2s) linear}@keyframes ot-cf-fear{0%{rotate:0deg}15%{rotate:-2deg}25%{rotate:2deg}35%{rotate:-3deg}45%{rotate:4deg}55%{rotate:-5deg}65%{rotate:6deg}75%{rotate:-7deg}85%{rotate:8deg}95%{rotate:-9deg}to{rotate:9deg}}}
"#),
    ("slide", r#"
.ot-cf-slide{--cf-s:3rem;position:relative;isolation:isolate;flex:1 1 14rem;order:9;height:var(--cf-s);overflow:clip;border-radius:9rem;background:color-mix(in oklab,var(--cf-h) 13%,var(--cf-p));box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cf-h) 24%,transparent),inset 0 2px 5px color-mix(in oklab,var(--cf-h) 12%,transparent)}
.ot-cf-hint{position:absolute;inset:0;display:grid;place-items:center;padding-inline:calc(var(--cf-s) + .25rem) 1.25rem;color:var(--cf-deep);font-weight:600;text-align:center;line-height:1.2;opacity:calc(1 - var(--cf-at,0)*.024)}
.ot-cf-trail{position:absolute;inset-block:0;inset-inline-start:0;width:calc(var(--cf-s) + (100% - var(--cf-s))*var(--cf-at,0)/100);border-radius:inherit;background:color-mix(in oklab,var(--cf-h) 30%,transparent);opacity:min(1,var(--cf-at,0)*.1);transition:width .42s var(--cf-spring),opacity .3s ease}
.ot-cf-thumb{position:absolute;top:4px;inset-inline-start:calc(4px + (100% - var(--cf-s))*var(--cf-at,0)/100);display:grid;place-items:center;width:calc(var(--cf-s) - 8px);height:calc(var(--cf-s) - 8px);border-radius:50%;background:var(--cf-fill);box-shadow:inset 0 1px 0 rgb(255 255 255/.28),0 2px 8px -1px color-mix(in oklab,var(--cf-h) 60%,rgb(0 0 0/.4));color:var(--cf-on);pointer-events:none;transition:inset-inline-start .42s var(--cf-spring),scale .2s ease,background-color .3s ease}.ot-cf-thumb svg{width:1.25rem;height:1.25rem}[dir=rtl] .ot-cf-thumb svg{scale:-1 1}
.ot-cf-slide[data-grab] :is(.ot-cf-thumb,.ot-cf-trail){transition:scale .2s ease,opacity .2s ease}.ot-cf-slide[data-grab] .ot-cf-thumb{scale:1.06}
.ot-cf-range{position:absolute;inset:0;z-index:1;width:100%;height:100%;margin:0;padding:0;appearance:none;background:transparent;opacity:0;cursor:grab;touch-action:none}.ot-cf-range:active{cursor:grabbing}.ot-cf-range::-webkit-slider-thumb{appearance:none;width:3rem;height:3rem}.ot-cf-range::-moz-range-thumb{width:3rem;height:3rem;border:0}.ot-cf-slide:has(.ot-cf-range:focus-visible){outline:2px solid var(--cf-deep);outline-offset:2px}
.ot-cf-slide[data-lock]{filter:saturate(.35);opacity:.72}.ot-cf-slide[data-lock] .ot-cf-range{cursor:not-allowed}
@media(prefers-reduced-motion:no-preference){.ot-cf-slide:not([data-lock]):hover .ot-cf-thumb svg{animation:ot-cf-lead .9s ease-in-out infinite}@keyframes ot-cf-lead{50%{translate:3px 0}}}
"#),
    ("critical", r#"
.ot-cf-tape{display:block;flex:none;height:6px;background:repeating-linear-gradient(-45deg,var(--cf-fill) 0 9px,color-mix(in oklab,var(--cf-fill) 62%,#000) 9px 18px);opacity:.92}.ot-cf[data-level=critical] .ot-cf-sign{background:var(--cf-fill);box-shadow:inset 0 1px 0 rgb(255 255 255/.25),0 6px 16px -6px var(--cf-h);color:var(--cf-on)}
"#),
    ("system", r#"
.ot-cf[data-system]{--cf-w:17.5rem;--cf-r:16px;--cf-x:1.25rem}.ot-cf[data-system] .ot-cf-card{background:color-mix(in oklab,var(--cf-p) 88%,transparent);-webkit-backdrop-filter:blur(24px) saturate(1.7);backdrop-filter:blur(24px) saturate(1.7)}.ot-cf[data-system] .ot-cf-head{flex-direction:column;align-items:center;padding-bottom:1rem;text-align:center}.ot-cf[data-system] .ot-cf-words{align-self:stretch}.ot-cf[data-system] .ot-cf-title{font-size:1.1429em}.ot-cf[data-system] .ot-cf-text{color:var(--cf-ink);font-size:.9286em;line-height:1.4}
.ot-cf[data-system] .ot-cf-foot{flex-wrap:nowrap;gap:0;padding:0;background:transparent}.ot-cf[data-system] .ot-cf-foot:has(.ot-cf-why:not(:empty),.ot-cf-fail,.ot-cf-again){flex-wrap:wrap}.ot-cf[data-system] :is(.ot-cf-why,.ot-cf-again,.ot-cf-fail){margin:.625rem 1rem}
.ot-cf-plain{position:relative;isolation:isolate;display:flex;flex:1 1 0;align-items:center;justify-content:center;gap:.5rem;min-height:2.875rem;padding:.5rem .75rem;border:0;border-radius:0;background:transparent;color:color-mix(in oklab,#1d63d8,#7db4ff var(--cf-d));font:inherit;font-size:1.0714em;line-height:1.25;cursor:pointer;transition:background-color .12s ease}.ot-cf-plain:hover{background:color-mix(in oklab,var(--cf-ink) 6%,transparent)}.ot-cf-plain:active{background:color-mix(in oklab,var(--cf-ink) 11%,transparent)}.ot-cf-plain+.ot-cf-plain{border-inline-start:1px solid var(--cf-line)}.ot-cf .ot-cf-plain:focus-visible{outline-offset:-3px;border-radius:12px}
.ot-cf-plain.ot-cf-no{font-weight:650}.ot-cf:is([data-level=danger],[data-level=critical]) .ot-cf-plain.ot-cf-yes{color:var(--cf-bad)}.ot-cf[data-system]:has(.ot-cf-plain:nth-of-type(3)) .ot-cf-foot{flex-direction:column}.ot-cf[data-system]:has(.ot-cf-plain:nth-of-type(3)) .ot-cf-plain{width:100%;border-inline:0}.ot-cf[data-system]:has(.ot-cf-plain:nth-of-type(3)) .ot-cf-plain+.ot-cf-plain{border-top:1px solid var(--cf-line)}
"#),
    ("phone", r#"
@media(max-width:480px){.ot-cf:not([data-system]) .ot-cf-foot{flex-direction:column-reverse;align-items:stretch}.ot-cf:not([data-system]) .ot-cf-foot>:is(button,a){width:100%;min-height:2.875rem}.ot-cf-foot>:is(.ot-cf-why,.ot-cf-fail){order:1;flex-basis:auto;text-align:start}.ot-cf-foot>.ot-cf-again{order:1;flex:none}.ot-cf-foot>.ot-cf-slide{flex:none;order:0;width:100%}}
"#),
    ("print", "@media print{.ot-cf-pop,.ot-cf-layer{display:none!important}}"),
];

const LOCK: &str = "html:has(.ot-cf-pop:popover-open:not([data-form=near])){overflow:hidden;scrollbar-gutter:stable}html:has(.ot-cf-pop:modal){overflow:hidden;scrollbar-gutter:stable}\
@supports(animation-timeline:scroll()){html:has(.ot-cf-pop:popover-open:not([data-form=near])){scrollbar-gutter:auto;animation:ot-cf-gut linear both;animation-timeline:scroll(self)}html:has(.ot-cf-pop:modal){scrollbar-gutter:auto;animation:ot-cf-gut linear both;animation-timeline:scroll(self)}}";

const LOOKS: [(&str, &str); 7] = [
    ("aurora", ".ot-cf[data-skin~=aurora] .ot-cf-card{background:radial-gradient(22rem 12rem at 0 0,color-mix(in oklab,var(--cf-h) 22%,transparent),transparent 70%),radial-gradient(20rem 12rem at 100% 0,rgb(124 58 237/.16),transparent 70%),radial-gradient(18rem 10rem at 60% 0,rgb(14 165 233/.12),transparent 70%),var(--cf-p)}"),
    ("neon", ".ot-cf[data-skin~=neon]{--cf-d:100%}.ot-cf[data-skin~=neon] .ot-cf-card{--cf-p:#0c0a09;border-color:color-mix(in oklab,var(--cf-h) 70%,#fff);box-shadow:0 0 0 1px color-mix(in oklab,var(--cf-h) 40%,transparent),0 0 44px -8px var(--cf-h),inset 0 0 34px -20px var(--cf-h)}.ot-cf[data-skin~=neon] .ot-cf-title{text-shadow:0 0 18px color-mix(in oklab,var(--cf-h) 70%,transparent)}"),
    ("clay", ".ot-cf[data-skin~=clay]{--cf-r:28px;--cf-p:color-mix(in oklab,color-mix(in oklab,var(--cf-h) 9%,#fff),color-mix(in oklab,var(--cf-h) 13%,#211f1d) var(--cf-d))}.ot-cf[data-skin~=clay] .ot-cf-card{border-color:transparent;box-shadow:inset 0 3px 4px color-mix(in oklab,rgb(255 255 255/.9),rgb(255 255 255/.12) var(--cf-d)),inset 0 -8px 14px color-mix(in oklab,var(--cf-h) 13%,transparent),0 26px 50px -22px color-mix(in oklab,var(--cf-h) 45%,rgb(28 25 23/.6))}.ot-cf[data-skin~=clay] .ot-cf-foot{border-color:transparent;background:transparent}"),
    ("crystal", ".ot-cf[data-skin~=crystal] .ot-cf-card{background:color-mix(in oklab,var(--cf-p) 80%,transparent);-webkit-backdrop-filter:blur(22px) saturate(1.6);backdrop-filter:blur(22px) saturate(1.6);border-color:color-mix(in oklab,rgb(255 255 255/.75),rgb(255 255 255/.18) var(--cf-d))}"),
    ("paper", ".ot-cf[data-skin~=paper]{--cf-d:0%;--cf-p:#fbf7ec;--cf-r:4px}.ot-cf[data-skin~=paper] .ot-cf-card{background:repeating-linear-gradient(transparent 0 1.6875rem,rgb(120 90 40/.07) 1.6875rem 1.75rem),var(--cf-p)}.ot-cf[data-skin~=paper] .ot-cf-title{font-family:ui-serif,Georgia,serif}"),
    ("terminal", ".ot-cf[data-skin~=terminal]{--cf-d:100%;--cf-p:#0b0f0c;--cf-r:8px;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}.ot-cf[data-skin~=terminal] .ot-cf-title{color:#86efac;font-weight:600}.ot-cf[data-skin~=terminal] .ot-cf-swap::before{content:\"$ \";opacity:.6}"),
    ("metal", ".ot-cf[data-skin~=metal] .ot-cf-card{background:linear-gradient(160deg,color-mix(in oklab,#fcfcfd,#3a3d42 var(--cf-d)),color-mix(in oklab,#e6e8eb,#24262a var(--cf-d)) 55%,color-mix(in oklab,#f3f4f6,#303338 var(--cf-d)));border-color:color-mix(in oklab,#c9ccd1,#53575e var(--cf-d))}"),
];

const TINTS: [&str; 6] = ["#2563eb", "#7c3aed", "#db2777", "#ea580c", "#0d9488", "#65a30d"];

pub fn fill(hue: &str) -> (&'static str, &'static str) {
    match hue {
        "slate" => ("#334155", "#fff"),
        "gray" => ("#374151", "#fff"),
        "zinc" => ("#3f3f46", "#fff"),
        "neutral" => ("#404040", "#fff"),
        "red" => ("#c81e1e", "#fff"),
        "orange" => ("#c2410c", "#fff"),
        "amber" => ("#fbbf24", "#1c1917"),
        "yellow" => ("#facc15", "#1c1917"),
        "lime" => ("#a3e635", "#1c1917"),
        "green" => ("#15803d", "#fff"),
        "emerald" => ("#047857", "#fff"),
        "teal" => ("#0f766e", "#fff"),
        "cyan" => ("#0e7490", "#fff"),
        "sky" => ("#0369a1", "#fff"),
        "blue" => ("#1d4ed8", "#fff"),
        "indigo" => ("#4338ca", "#fff"),
        "violet" => ("#6d28d9", "#fff"),
        "purple" => ("#7e22ce", "#fff"),
        "fuchsia" => ("#a21caf", "#fff"),
        "pink" => ("#be185d", "#fff"),
        "rose" => ("#be123c", "#fff"),
        _ => ("#44403c", "#fff"),
    }
}

pub fn paint(hue: &str) -> String {
    let (fill, on) = fill(hue);
    format!(".ot-cf[data-hue={hue}]{{--cf-h:{};--cf-fill:{fill};--cf-on:{on}}}", hex(hue))
}

pub fn sheet(wants: &[&str], own: &str) -> String {
    let mut out = String::with_capacity(12_000);
    out.push_str(HEAD);
    out.push_str(KEYS);
    if wants.iter().any(|want| matches!(*want, "rich" | "checks")) {
        out.push_str(MOVES);
    }
    out.push_str(CORE);
    for (_, css) in ROOM.iter().filter(|(name, _)| wants.contains(name)) {
        out.push_str(css);
    }
    out.push_str("}@layer cf-part{");
    let near = wants.contains(&"near");
    for (name, css) in PART {
        let always = matches!(name, "phone" | "print");
        if always || wants.contains(&name) || (name == "pop" && near) {
            out.push_str(&css.replace("LOCK", LOCK));
        }
    }
    if wants.contains(&"people") || wants.contains(&"files") {
        for (at, tint) in TINTS.iter().enumerate() {
            out.push_str(&format!(".ot-cf [data-tint=\"{at}\"]{{--cf-c:{tint}}}"));
        }
    }
    out.push_str("}@layer cf-look{");
    for (_, css) in LOOKS.iter().filter(|(name, _)| wants.contains(name)) {
        out.push_str(css);
    }
    out.push_str("}@layer cf-own{");
    out.push_str(own);
    out.push_str("}}");
    out
}
