pub const BASE: &str = ".ot-ld-box{position:relative;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:.85em;min-width:0;max-width:100%}\
.ot-ld-words{display:grid;justify-items:center;gap:.3em;min-width:0;max-width:100%;text-wrap:balance;overflow-wrap:anywhere}\
.ot-ld-acts{display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:.5rem}";

pub const STILL: &str = "@keyframes ot-ld-rest{to{opacity:.45}}";

pub const RADIUS: &str = "@property --ld-r{syntax:\"<number>\";inherits:false;initial-value:-10}";

pub const GATE: &str = ".ot-ld-gate{transition:opacity .4s ease-out,display .4s allow-discrete,filter .4s}.ot-ld-gate>.ot-ld-box{transition:opacity .22s ease-out,translate .4s EXPO,scale .4s EXPO}\
.ot-ld-gate[hidden]{opacity:0;pointer-events:none}.ot-ld-gate[hidden]>.ot-ld-box{opacity:0;translate:0 -.5em;scale:.98}\
@starting-style{body:has([data-o]) .ot-ld-gate:not([hidden]){opacity:0}body:has([data-o]) .ot-ld-gate:not([hidden])>.ot-ld-box{opacity:0;translate:0 .6em;scale:.97}}\
@media (prefers-reduced-motion:reduce){.ot-ld-gate,.ot-ld-gate>.ot-ld-box{transition-duration:.12s}.ot-ld-gate>.ot-ld-box{translate:none!important;scale:none!important}}";

pub const MASKS: [(&str, &str); 4] = [
    ("iris", ".ot-ld[data-ld-out=iris]{--ld-m:radial-gradient(circle farthest-corner,#0000 calc(var(--ld-r)*1%),#000 calc(var(--ld-r)*1% + 1.2%))}"),
    ("wipe", ".ot-ld[data-ld-out=wipe]{--ld-m:linear-gradient(100deg,#0000 calc(var(--ld-r)*1%),#000 calc(var(--ld-r)*1% + 9%))}"),
    ("curtain", ".ot-ld[data-ld-out=curtain]{--ld-m:linear-gradient(90deg,#000 calc(50% - var(--ld-r)*.5%),#0000 0 calc(50% + var(--ld-r)*.5%),#000 0)}"),
    ("slide", ".ot-ld[data-ld-out=slide]{--ld-m:linear-gradient(0deg,#0000 calc(var(--ld-r)*1%),#000 calc(var(--ld-r)*1% + .3%))}"),
];

pub const MASKED: &str = ".ot-ld[data-ld-out]{--ld-r:-10}\
MOVE{.ot-ld.ot-ld-gate[data-ld-out][hidden]{opacity:1;--ld-r:102;mask:var(--ld-m) -1px -1px/calc(100% + 2px) calc(100% + 2px) no-repeat;mask-clip:no-clip;transition:--ld-r .8s cubic-bezier(.65,0,.15,1),display .8s allow-discrete}}";

pub const ENDS: &str = ".ot-ld[data-ld-ends]{animation:ot-ld-over .8s cubic-bezier(.65,0,.15,1) var(--ld-ends) forwards}.ot-ld[data-ld-ends][data-ld-out]{mask:var(--ld-m) -1px -1px/calc(100% + 2px) calc(100% + 2px) no-repeat;mask-clip:no-clip;animation-name:ot-ld-part}.ot-ld[data-ld-ends]>.ot-ld-box{animation:ot-ld-gone .3s ease-in var(--ld-ends) forwards}\
@media (prefers-reduced-motion:reduce){.ot-ld[data-ld-ends][data-ld-out]{mask:none;animation-name:ot-ld-over}}";
pub const ENDS_KEY: &str = "@keyframes ot-ld-over{99%{visibility:visible}to{opacity:0;visibility:hidden}}@keyframes ot-ld-part{99%{visibility:visible}to{--ld-r:102;visibility:hidden}}@keyframes ot-ld-gone{to{opacity:0;translate:0 -.6em}}";

pub const LOCK: &str = "@media not print{:root:has(.ot-ld-lock:not([hidden])){overflow:hidden;scrollbar-gutter:stable}}";
pub const INERT: &str = "@media not print{:has(.ot-ld-lock:not([hidden]))>:not(.ot-ld-lock,:has(.ot-ld-lock:not([hidden]))){interactivity:inert}}";
pub const SEALED: &str = "@media not print{:root:has(.ot-ld-seal:not([hidden])){visibility:hidden}.ot-ld-seal:not([hidden]){visibility:visible}}";
pub const HOLD: &str = "@container style(--ld-held:1){:has(.ot-ld-held)>:not(.ot-ld-held,:has(.ot-ld-held)){interactivity:inert}}.ot-ld-held:not([hidden]){visibility:visible}";
pub const HOLD_KEY: &str = "@keyframes ot-ld-hold{0%{overflow:hidden;--ld-held:1}}@keyframes ot-ld-seal{0%{overflow:hidden;--ld-held:1;visibility:hidden}}";

pub const LATE: &str = ".ot-ld-late{animation:ot-ld-in .35s EXPO var(--ld-wait) backwards}";
pub const LATE_KEY: &str = "@keyframes ot-ld-in{0%{opacity:0;visibility:hidden}1%{opacity:0;visibility:visible}}";

pub const TIMES: &str = ".ot-ld{--ld-say:ot-ld-say;--ld-hush:ot-ld-hush;--ld-tire:ot-ld-tire;--ld-room:ot-ld-room;--ld-wide:ot-ld-wide}.ot-ld[data-ld-turn=b]{--ld-say:ot-ld-say-b;--ld-hush:ot-ld-hush-b;--ld-tire:ot-ld-tire-b;--ld-room:ot-ld-room-b;--ld-wide:ot-ld-wide-b}\
.ot-ld-msgs{display:grid;justify-items:center}.ot-ld-msgs>div{grid-area:1/1;min-height:0}\
.ot-ld-room{--ld-from:var(--ld-t0);display:grid;grid-template-rows:minmax(0,1fr);animation:var(--ld-room) .5s EXPO var(--ld-from) backwards}.ot-ld-room>.ot-ld-then{min-height:0}.ot-ld-acts.ot-ld-room{display:grid;--ld-from:var(--ld-t2)}\
.ot-ld-acts:not(.ot-ld-room)>.ot-ld-then{animation-name:var(--ld-wide)}\
.ot-ld-first{animation:var(--ld-hush) .35s ease-in var(--ld-t0) forwards}.ot-ld-slow{animation:var(--ld-say) .5s EXPO var(--ld-t1) backwards,var(--ld-hush) .35s ease-in var(--ld-t2) forwards}\
.ot-ld-then{animation:var(--ld-say) .5s EXPO var(--ld-t2) backwards}.ot-ld[data-ld-end] .ot-ld-tired{animation:var(--ld-tire) .5s ease-out var(--ld-t2) forwards}\
@media (prefers-reduced-motion:reduce){.ot-ld-first,.ot-ld-slow,.ot-ld-then{animation-duration:.01s}}";
pub const TIMES_KEY: &str = "@keyframes ot-ld-say{0%{opacity:0;visibility:hidden;translate:0 .5em}1%{visibility:visible}}@keyframes ot-ld-say-b{0%{opacity:0;visibility:hidden;translate:0 .5em}1%{visibility:visible}}\
@keyframes ot-ld-hush{99%{visibility:visible}to{opacity:0;visibility:hidden;translate:0 -.5em}}@keyframes ot-ld-hush-b{99%{visibility:visible}to{opacity:0;visibility:hidden;translate:0 -.5em}}\
@keyframes ot-ld-room{0%{grid-template-rows:0fr;margin-top:-.85em}}@keyframes ot-ld-room-b{0%{grid-template-rows:0fr;margin-top:-.85em}}\
@keyframes ot-ld-wide{0%{max-width:0;margin-inline:-.25rem;opacity:0;visibility:hidden}1%{visibility:visible}to{max-width:14rem}}@keyframes ot-ld-wide-b{0%{max-width:0;margin-inline:-.25rem;opacity:0;visibility:hidden}1%{visibility:visible}to{max-width:14rem}}\
@keyframes ot-ld-tire{to{opacity:.35;scale:.86}}@keyframes ot-ld-tire-b{to{opacity:.35;scale:.86}}";

pub const WRAP: &str = ".ot-ld-in{transition:opacity .5s ease-out,filter .5s ease-out,translate .6s EXPO}.ot-ld-wrap:has(>[inert]){min-height:var(--ld-least,6rem)}@container (min-height:24rem){.ot-ld-wrap>.ot-ld>.ot-ld-box{position:sticky;top:1.5rem;bottom:1.5rem}}\
.ot-ld-wrap:is([data-ld-out=blur],[data-ld-out=rise]){transition:overflow .6s step-end allow-discrete}.ot-ld-wrap:is([data-ld-out=blur],[data-ld-out=rise]):has(>[inert]){overflow:clip;transition:none}.ot-ld-wrap>.ot-ld-in[inert]{opacity:.6}.ot-ld-wrap[data-ld-out=blur]>.ot-ld-in[inert]{filter:blur(7px)}.ot-ld-wrap[data-ld-out=rise]>.ot-ld-in[inert]{translate:0 1rem;opacity:.3}\
@media (prefers-reduced-motion:reduce){.ot-ld-in{transition-duration:.12s;translate:none!important}}@media print{.ot-ld-wrap>.ot-ld-in{opacity:1!important;filter:none!important;translate:none!important}}";

pub const SNUG: &str = ".ot-ld-snug{container-type:size}@container (max-height:7rem){.ot-ld-snug>.ot-ld-box{flex-direction:row;gap:.7rem;text-align:start}.ot-ld-snug>.ot-ld-box>.ot-ld-words{justify-items:start}.ot-ld-snug .ot-ld-more,.ot-ld-snug .ot-ld-s{display:none}}@container (max-height:2.6rem) or (max-width:7rem){.ot-ld-snug .ot-ld-words{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}}";

pub const BAR: &str = ".ot-ld-bar{position:relative;display:block;width:18rem;max-width:100%;height:.375rem;border-radius:99px;overflow:hidden;background:color-mix(in srgb,currentColor 17%,transparent)}\
[dir=rtl] .ot-ld-bar:not([data-ld-free])>i{scale:-1 1}.ot-ld-bar>i{position:absolute;inset:0;overflow:hidden;border-radius:inherit;background:currentColor;translate:calc((var(--ld-v,0) - 100)*1%) 0;transition:translate .7s EXPO}[dir=rtl] .ot-ld-bar>i{translate:calc((100 - var(--ld-v,0))*1%) 0}\
.ot-ld-bar>i::after{content:\"\";position:absolute;inset:0;background:linear-gradient(90deg,#0000 30%,rgb(255 255 255/.45),#0000 70%);translate:-100% 0}MOVE{.ot-ld-bar>i::after{animation:ot-ld-sheen 2.2s cubic-bezier(.4,0,.5,1) infinite}}\
.ot-ld-bar[data-ld-free]>i{translate:none;transform-origin:0 50%;transform:scaleX(.38)}MOVE{.ot-ld-bar[data-ld-free]>i{animation:ot-ld-run 1.7s cubic-bezier(.55,.1,.35,.95) infinite}.ot-ld-bar[data-ld-free]>i::after{display:none}}.ot-ld-bar[data-ld-rest]>i,.ot-ld-bar[data-ld-rest]>i::after{animation:none}\
.ot-ld-nums{display:flex;width:18rem;margin-top:-.35em;max-width:100%;align-items:baseline;justify-content:space-between;gap:1rem;font-variant-numeric:tabular-nums}.ot-ld-nums>:only-child{margin-inline:auto}";
pub const BAR_KEY: &str = "@keyframes ot-ld-sheen{60%,to{translate:100% 0}}@keyframes ot-ld-run{0%{transform:translateX(-45%) scaleX(.2)}50%{transform:translateX(24%) scaleX(.62)}to{transform:translateX(104%) scaleX(.2)}}";

pub const LINE: &str = ".ot-ld-line{pointer-events:none;overflow:hidden}.ot-ld-line>i{position:absolute;inset:0 0 0 -100%;border-radius:0 9px 9px 0;background:currentColor;transform:translateX(-11%);transition:translate .5s EXPO}\
.ot-ld-line>i::after{content:\"\";position:absolute;inset:0 0 0 auto;width:6rem;background:linear-gradient(90deg,#0000,rgb(255 255 255/.75));opacity:.8}MOVE{.ot-ld-line>i{animation:ot-ld-trickle 14s cubic-bezier(.1,.7,.3,1) both}.ot-ld-line>i::after{animation:ot-ld-glint 1.3s ease-in-out infinite alternate}}\
.ot-ld-line[data-ld-known]>i{animation:none;transform:none;translate:calc((var(--ld-v,0) - 100)*.5%) 0}.ot-ld-line.ot-ld-gate{transition:opacity .35s ease-out,display .7s allow-discrete}\
.ot-ld-line.ot-ld-gate[hidden]{transition-delay:.32s,0s}.ot-ld-line[hidden]>i{animation-play-state:paused;translate:50% 0;transition:translate .42s cubic-bezier(.3,0,.2,1)}.ot-ld-line[hidden][data-ld-known]>i{translate:none}";
pub const LINE_KEY: &str = "@keyframes ot-ld-trickle{0%{transform:translateX(-50%)}to{transform:translateX(-3.5%)}}@keyframes ot-ld-glint{to{opacity:.25}}";

pub const FOLD: &str = ".ot-ld-fold{width:100%;max-width:21rem}.ot-ld-fold>summary{display:flex;align-items:center;justify-content:center;gap:.5rem;cursor:pointer;list-style:none;border-radius:.5rem}.ot-ld-fold>summary::-webkit-details-marker{display:none}.ot-ld-fold>summary:focus-visible{outline:2px solid currentColor;outline-offset:4px}\
.ot-ld-fold>summary::after{content:\"\";width:.45em;height:.45em;border:solid;border-width:0 .14em .14em 0;transform:translateY(-.12em) rotate(45deg);transition:transform .3s EXPO;opacity:.7}.ot-ld-fold[open]>summary::after{transform:translateY(.1em) rotate(225deg)}.ot-ld-fold>ol{margin-top:.6rem}\
@supports (interpolate-size:allow-keywords){.ot-ld-fold{interpolate-size:allow-keywords}.ot-ld-fold::details-content{height:0;overflow:clip;opacity:0;transition:height .35s EXPO,opacity .25s,content-visibility .35s allow-discrete}.ot-ld-fold[open]::details-content{height:auto;opacity:1}}";

pub const LOG: &str = ".ot-ld-log{display:flex;flex-direction:column;justify-content:flex-end;width:32rem;max-width:100%;height:10.5em;overflow:hidden;border-radius:.8rem;background:#0c0a09;color:#d6d3d1;padding:.9em 1em;text-align:start;font:500 .75rem/1.65 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;box-shadow:inset 0 0 0 1px rgb(255 255 255/.1);direction:ltr}\
.ot-ld-log>span{display:block;flex:none;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.ot-ld-log>[data-ld-tone=good]{color:#4ade80}.ot-ld-log>[data-ld-tone=warn]{color:#fbbf24}.ot-ld-log>[data-ld-tone=bad]{color:#f87171}.ot-ld-log[data-ld-live]>:last-child::after{content:\"\";display:inline-block;width:.55em;height:1.05em;margin-inline-start:.4em;vertical-align:-.16em;background:currentColor;opacity:.8}\
MOVE{.ot-ld-log[data-ld-live]>:last-child::after{animation:ot-ld-caret 1.1s step-end infinite}body:has([data-o]) .ot-ld-log>span{transition:opacity .3s,translate .3s EXPO}}@starting-style{body:has([data-o]) .ot-ld-log>span{opacity:0;translate:0 .7em}}";
pub const LOG_KEY: &str = "@keyframes ot-ld-caret{50%{opacity:0}}";

pub const TIPS: &str = ".ot-ld-tips{--sp-each:6s;justify-items:center}.ot-ld-tips.ot-sp-turns>*{white-space:normal;text-wrap:balance}";

pub const FOOT: &str = ".ot-ld-foot{width:100%}.ot-ld-foot::before,.ot-ld-foot::after{content:\"\";flex:1;height:1px;max-width:8rem;background:linear-gradient(90deg,#0000,color-mix(in srgb,currentColor 30%,transparent));scale:0 1;transform-origin:100% 50%;transition:scale .6s EXPO}.ot-ld-foot::after{background:linear-gradient(270deg,#0000,color-mix(in srgb,currentColor 30%,transparent));transform-origin:0 50%}.ot-ld-foot[data-ld-now=done]::before,.ot-ld-foot[data-ld-now=done]::after{scale:1}\
.ot-ld-foot>.ot-ld-box{flex-direction:row;gap:.7em;flex:none}.ot-ld-foot[data-ld-now=done] .ot-ld-sign{display:none}";

pub const PULL: &str = ".ot-ld-pull>.ot-ld-box{gap:.4em}.ot-ld-pull .ot-ld-sign{position:relative}.ot-ld-arrow{position:absolute;inset:0;display:grid;place-items:center;transition:rotate .3s EXPO,opacity .2s}.ot-ld-arrow svg{width:46%;height:46%}.ot-ld-pull[data-ld-full] .ot-ld-arrow{rotate:180deg}";

pub const SPLASH: &str = ".ot-ld-splash>.ot-ld-box{gap:1.1rem}MOVE{.ot-ld-splash .ot-ld-sign{animation:ot-ld-logo 1s cubic-bezier(.3,1.4,.4,1) backwards}.ot-ld-name>span{animation:ot-ld-up .8s EXPO .35s backwards}.ot-ld-splash .ot-ld-soft{animation:ot-ld-soft .7s ease-out .8s backwards}}\
.ot-ld-name{display:block;overflow:hidden;padding-block:.08em}.ot-ld-name>span{display:block}.ot-ld-splash .ot-ld-bar{width:9rem;height:.1875rem}";
pub const SPLASH_KEY: &str = "@keyframes ot-ld-logo{0%{opacity:0;scale:.6}40%{opacity:1}}@keyframes ot-ld-up{0%{transform:translateY(110%)}}@keyframes ot-ld-soft{0%{opacity:0}}";

pub const BONES: &str = ".ot-ld-bones{position:absolute;inset:0;z-index:-1;display:flex;flex-wrap:wrap;align-content:flex-start;gap:.8rem;padding:1.25rem;overflow:hidden;border-radius:inherit;mask:radial-gradient(closest-side,rgb(0 0 0/.25),#000)}.ot-ld-bones>i{display:block;height:.8rem;border-radius:99px;background:color-mix(in srgb,currentColor 9%,transparent)}\
.ot-ld-bones>:nth-child(5n+1){width:38%}.ot-ld-bones>:nth-child(5n+2){width:54%}.ot-ld-bones>:nth-child(5n+3){width:62%}.ot-ld-bones>:nth-child(5n+4){width:28%}.ot-ld-bones>:nth-child(5n){width:94%}MOVE{.ot-ld-bones{animation:ot-ld-rest 1.4s ease-in-out infinite alternate}}";

pub const AURORA: &str = ".ot-ld[data-ld-skin=aurora]{overflow:hidden}.ot-ld[data-ld-skin=aurora]::before{content:\"\";position:absolute;inset:-40%;z-index:-1;background:radial-gradient(38% 34% at 34% 38%,rgb(16 185 129/.24),#0000),radial-gradient(34% 38% at 64% 34%,rgb(56 189 248/.24),#0000),radial-gradient(38% 34% at 58% 66%,rgb(168 85 247/.24),#0000)}MOVE{.ot-ld[data-ld-skin=aurora]::before{animation:ot-ld-drift 14s linear infinite}}";
pub const AURORA_KEY: &str = "@keyframes ot-ld-drift{to{transform:rotate(1turn)}}";
