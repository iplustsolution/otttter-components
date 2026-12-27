use std::collections::BTreeSet;

const HEAD: &str = "@layer theme,base,components,utilities;@layer components{@layer ts-base,ts-hue,ts-part,ts-look,ts-own;@layer ts-base{";

const KEYS: &str = "@property --ts-a{syntax:\"<angle>\";inherits:false;initial-value:0deg}\
@property --ts-g{syntax:\"<number>\";inherits:true;initial-value:0}\
@keyframes ot-ts-draw{from{stroke-dashoffset:13}}\
@keyframes ot-ts-pop{from{scale:.3;opacity:0}}\
@keyframes ot-ts-star{from{scale:0;rotate:-120deg}}\
@keyframes ot-ts-turn{to{rotate:360deg}}\
@keyframes ot-ts-angle{to{--ts-a:360deg}}\
@keyframes ot-ts-run{from{scale:1 1}to{scale:0 1}}\
@keyframes ot-ts-ring{from{stroke-dashoffset:0}to{stroke-dashoffset:81.7}}\
@keyframes ot-ts-out{from{--ts-a:360deg}to{--ts-a:0deg}}\
@keyframes ot-ts-ping{from{scale:.8;opacity:.5}to{scale:1.62;opacity:0}}\
@keyframes ot-ts-shake{20%{translate:-4px 0}42%{translate:3.5px 0}62%{translate:-2.5px 0}82%{translate:1.5px 0}}\
@keyframes ot-ts-nod{35%{scale:1.022}}\
@keyframes ot-ts-nods{35%{scale:1.022}}\
@keyframes ot-ts-tick{from{translate:0 .7em;opacity:0;filter:blur(2px)}}\
@keyframes ot-ts-beat{0%,to{scale:1 .28}30%{scale:1 1}55%{scale:1 .45}78%{scale:1 .85}}\
@keyframes ot-ts-shine{to{background-position:-60% 0}}\
@keyframes ot-ts-drift{50%{translate:14% 10%;scale:1.18}}\
@keyframes ot-ts-caret{50%{opacity:0}}\
@keyframes ot-ts-ringing{0%,60%,to{rotate:0deg}8%,24%,40%{rotate:-14deg}16%,32%,48%{rotate:14deg}}\
@keyframes ot-ts-fly{from{translate:0 0;rotate:0deg;opacity:1}60%{opacity:1}to{translate:var(--x) var(--y);rotate:var(--r);opacity:0}}\
@keyframes ot-ts-slide{from{translate:-110% 0}to{translate:290% 0}}";

const CORE: &str = r#"
.ot-ts-card{--ts-p:color-mix(in oklab,#fff,#232120 var(--ts-d));--ts-ink:color-mix(in oklab,#1c1917,#fafaf9 var(--ts-d));--ts-dim:color-mix(in oklab,#5f5953,#b7b0a9 var(--ts-d));--ts-line:color-mix(in oklab,rgb(28 25 23/.08),rgb(255 255 255/.1) var(--ts-d));--ts-wash:color-mix(in oklab,rgb(28 25 23/.055),rgb(255 255 255/.09) var(--ts-d));--ts-top:color-mix(in oklab,rgb(255 255 255/.95),rgb(255 255 255/.08) var(--ts-d));--ts-s1:color-mix(in oklab,rgb(41 37 36/.06),rgb(0 0 0/.3) var(--ts-d));--ts-s2:color-mix(in oklab,rgb(41 37 36/.08),rgb(0 0 0/.34) var(--ts-d));--ts-s3:color-mix(in oklab,rgb(41 37 36/.15),rgb(0 0 0/.5) var(--ts-d));
--ts-shade:0 0 0 1px var(--ts-line),0 1px 2px var(--ts-s1),0 4px 8px -2px var(--ts-s2),0 12px 22px -8px var(--ts-s2),0 26px 44px -18px var(--ts-s3),inset 0 1px 0 var(--ts-top);--ts-glide:cubic-bezier(.22,1,.36,1);--ts-spring:cubic-bezier(.22,1,.36,1);--ts-b:var(--ts-ink);--ts-bo:var(--ts-p);
position:relative;isolation:isolate;display:flex;align-items:flex-start;gap:.625rem;box-sizing:border-box;width:100%;min-width:0;padding:.875rem .75rem .875rem 1rem;border:0;border-radius:var(--ts-r,.875rem);background:var(--ts-p);color:var(--ts-ink);box-shadow:var(--ts-shade);font-size:.8125rem;line-height:1.25rem;font-weight:400;letter-spacing:-.003em;text-align:start;overflow-wrap:anywhere;-webkit-tap-highlight-color:transparent}
@supports(transition-timing-function:linear(0,1)){.ot-ts-card{--ts-spring:linear(0,.24 8%,.68 20%,.94 32%,1.035 42%,1.045 50%,1.012 68%,1)}}
.ot-ts-card p,.ot-ts-card dl,.ot-ts-card dd,.ot-ts-card ul,.ot-ts-card li{margin:0;padding:0;list-style:none}
.ot-ts-card :is(button,a,input){font:inherit;letter-spacing:inherit;-webkit-user-drag:none}
.ot-ts-card :is(button,a):focus-visible,.ot-ts-card:focus-visible{outline:2px solid var(--ts-t,currentColor);outline-offset:2px}
.ot-ts-card:focus{outline-offset:2px}.ot-ts-card:focus:not(:focus-visible){outline:none}
.ot-ts-sr{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
.ot-ts-main{position:relative;flex:1 1 0;min-width:0}
.ot-ts-mark{position:relative;flex:none;display:grid;place-items:center;width:1.25rem;height:1.25rem;color:var(--ts-m)}.ot-ts-mark>*{grid-area:1/1}
.ot-ts-mark svg{display:block;width:1.25rem;height:1.25rem}.ot-ts-pop{display:grid;place-items:center}
.ot-ts-shape{overflow:visible}.ot-ts-bg{fill:var(--ts-m)}.ot-ts-ink{stroke:var(--ts-on);stroke-width:2;stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:13 26}.ot-ts-star{fill:var(--ts-on);transform-box:fill-box;transform-origin:center}
.ot-ts-own svg{width:1.125rem;height:1.125rem;color:var(--ts-t)}.ot-ts-emoji{font-size:1.0625rem;line-height:1}
.ot-ts-arc{width:1.125rem;height:1.125rem;border-radius:50%;--ts-a:360deg;background:conic-gradient(from 0deg,var(--ts-m) var(--ts-a),transparent 0);mask:radial-gradient(farthest-side,transparent calc(100% - 2.25px),#000 calc(100% - 1.75px));opacity:0;transition:--ts-a .3s ease-out,opacity .25s .2s}
.ot-ts-mark[data-busy]>.ot-ts-arc{opacity:1;--ts-a:270deg;background:conic-gradient(from 0deg,transparent 12%,var(--ts-m) var(--ts-a),transparent 0);transition:none}
.ot-ts-mark[data-busy]::before{content:"";grid-area:1/1;width:1.125rem;height:1.125rem;border-radius:50%;box-shadow:inset 0 0 0 2px var(--ts-wash)}
.ot-ts-title{display:grid;grid-template-columns:minmax(0,1fr);align-items:baseline;gap:0 .375rem;min-height:1.25rem}.ot-ts-title:has(>.ot-ts-badge,>.ot-ts-count){grid-template-columns:auto auto minmax(0,1fr);justify-items:start}
.ot-ts-now{grid-area:1/1;font-weight:550;letter-spacing:-.008em;text-wrap:pretty}.ot-ts-was{opacity:0;pointer-events:none;white-space:nowrap;overflow:hidden}
.ot-ts-text{color:var(--ts-dim);text-wrap:pretty;white-space:pre-line}
.ot-ts-badge{display:inline-flex;align-items:center;height:1.125rem;padding:0 .4rem;border-radius:99px;background:color-mix(in oklab,var(--ts-m) 13%,transparent);color:var(--ts-t);font-size:.6875rem;font-weight:600;line-height:1;white-space:nowrap}
.ot-ts-count{display:inline-block;color:var(--ts-dim);font-size:.75rem;line-height:1rem;font-weight:550;font-variant-numeric:tabular-nums}
.ot-ts-app{display:flex;justify-content:space-between;gap:.5rem;margin-bottom:.125rem;color:var(--ts-dim);font-size:.6875rem;line-height:1rem;font-weight:500}.ot-ts-stamp{flex:none;opacity:.86;font-variant-numeric:tabular-nums}
.ot-ts-fold{display:grid;grid-template-rows:1fr;grid-template-columns:minmax(0,1fr)}.ot-ts-in{min-height:0;min-width:0}
.ot-ts-side{display:flex;flex:none;align-items:center;gap:.375rem;margin-block:-.25rem;margin-inline-start:.125rem}
.ot-ts-actions{display:flex;flex-wrap:wrap;gap:.375rem;padding-top:.625rem}
.ot-ts-press{display:inline-flex;align-items:center;justify-content:center;box-sizing:border-box;height:1.75rem;padding:0 .65rem;border:0;border-radius:calc(var(--ts-r,.875rem)*.58);background:var(--ts-wash);color:var(--ts-ink);font-size:.75rem!important;font-weight:550!important;line-height:1;white-space:nowrap;text-decoration:none;cursor:pointer;touch-action:manipulation;user-select:none;transition:background-color .15s,scale .12s,filter .15s}
.ot-ts-first{background:var(--ts-b);color:var(--ts-bo);box-shadow:inset 0 1px 0 color-mix(in oklab,var(--ts-bo) 16%,transparent),0 1px 2px var(--ts-s1)}
.ot-ts-first:hover{background:color-mix(in oklab,var(--ts-b) 86%,var(--ts-bo))}.ot-ts-card[data-kind=busy] .ot-ts-press{background:var(--ts-wash);color:var(--ts-ink);box-shadow:none}.ot-ts-card .ot-ts-press:not(.ot-ts-first):hover,.ot-ts-card[data-kind=busy] .ot-ts-press:hover{background:color-mix(in oklab,var(--ts-ink) 12%,transparent)}.ot-ts-press:active{scale:.96}
.ot-ts-x{flex:none;display:grid;place-items:center;width:1.5rem;height:1.5rem;margin:-.125rem -.125rem -.125rem -.125rem;padding:0;border:0;border-radius:.45rem;background:none;color:var(--ts-dim);opacity:.72;cursor:pointer;touch-action:manipulation;transition:opacity .15s,background-color .15s,scale .12s}
.ot-ts-x svg{width:.875rem;height:.875rem}.ot-ts-x:hover,.ot-ts-x:focus-visible,.ot-ts-x:has(:focus-visible){opacity:1;background:var(--ts-wash);color:var(--ts-ink)}.ot-ts-x:active{scale:.9}.ot-ts-x:has(:focus-visible){outline:2px solid var(--ts-t,currentColor)}
.ot-ts-x::after{content:"";position:absolute;width:2.5rem;height:2.5rem}
.ot-ts-kids{padding-top:.5rem}
.ot-ts-card:has(>.ot-ts-x):not(:has(>.ot-ts-side),[data-look~=island],[data-look~=music],[data-look~=achievement],[data-look~=pill],[data-look~=strip]) .ot-ts-fold:not([data-part=app],[data-part=text],[data-part=amount],[data-part=code]){margin-inline-end:-1.625rem}
.ot-ts-card[data-whole]{display:block;padding:0;background:none;box-shadow:none}
@media(prefers-reduced-motion:no-preference){
.ot-ts-pop{animation:ot-ts-pop .42s var(--ts-spring) backwards}.ot-ts-ink{animation:ot-ts-draw .34s .16s ease-out backwards}.ot-ts-ink+.ot-ts-ink{animation-delay:.3s}.ot-ts-star{animation:ot-ts-star .6s .1s var(--ts-spring) backwards}
.ot-ts-mark[data-busy]>.ot-ts-arc{animation:ot-ts-turn .8s linear infinite}
.ot-ts-count>span:first-child{display:inline-block;animation:ot-ts-tick .3s var(--ts-glide)}
.ot-ts-card[data-kind=bad][data-told]{animation:ot-ts-shake .42s ease-out}
.ot-ts-card[data-nod=odd]{animation:ot-ts-nod .36s var(--ts-glide)}.ot-ts-card[data-nod=even]{animation:ot-ts-nods .36s var(--ts-glide)}
.ot-ts-was{animation:ot-ts-gone .26s ease-out}
.ot-ts-card[data-told] .ot-ts-now:not(.ot-ts-was){animation:ot-ts-come .34s var(--ts-glide)}
.ot-ts-fold{transition:grid-template-rows .36s var(--ts-glide),opacity .26s}
.ot-ts-fold[data-gone]{grid-template-rows:0fr;opacity:0}.ot-ts-fold[data-gone]>.ot-ts-in{overflow:hidden}
.ot-ts-card[data-told] .ot-ts-fold{@starting-style{grid-template-rows:0fr;opacity:0}}}
@keyframes ot-ts-gone{from{opacity:1;filter:none}to{opacity:0;filter:blur(4px)}}
@keyframes ot-ts-come{from{opacity:0;filter:blur(4px);translate:0 .25rem}}
@media(prefers-reduced-motion:reduce){.ot-ts-mark[data-busy]>.ot-ts-arc{animation:ot-ts-turn 2.4s linear infinite}.ot-ts-fold[data-gone]{display:none}}
@media(pointer:coarse){.ot-ts-press{height:2.125rem;padding-inline:.8rem;font-size:.8125rem!important}.ot-ts-x{opacity:.8}}
@media(forced-colors:active){.ot-ts-card{border:1px solid}.ot-ts-press{border:1px solid}.ot-ts-bg{fill:CanvasText}.ot-ts-ink{stroke:Canvas}}
"#;

const LONE: &str = r#"
.ot-ts-lone[data-rest=true] .ot-ts-clock,.ot-ts-lone[data-rest=true] .ot-ts-clock *,.ot-ts-lone[data-rest=true] .ot-ts-clock::after{animation-play-state:paused}
@media(prefers-reduced-motion:no-preference){.ot-ts-lone{transition:opacity .32s,translate .42s var(--ts-spring),scale .42s var(--ts-spring),display .32s allow-discrete,overlay .32s allow-discrete;@starting-style{opacity:0;translate:0 .625rem;scale:.95}}.ot-ts-lone:is([hidden],:not(:popover-open)[popover],:has(>label>[data-close]:checked)){transition-duration:.18s;transition-timing-function:ease-in}}
@media(prefers-reduced-motion:reduce){.ot-ts-lone{transition:opacity .18s,display .18s allow-discrete,overlay .18s allow-discrete;@starting-style{opacity:0}}}
"#;

const CLOCK: &str = r#"
.ot-ts-clock{pointer-events:none;position:absolute;inset:0;z-index:1;border-radius:inherit;overflow:hidden}
.ot-ts-clock[data-kind=line]::after{content:"";position:absolute;inset:auto 0 0;height:2px;background:color-mix(in oklab,var(--ts-m) 62%,transparent);transform-origin:0 50%;animation:ot-ts-run var(--ts-time,5s) var(--ts-from,0s) linear both}
[dir=rtl] .ot-ts-clock[data-kind=line]::after{transform-origin:100% 50%}
.ot-ts-clock[data-kind=border]{padding:1.5px;background:conic-gradient(from 0deg,var(--ts-m) var(--ts-a),transparent 0);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);animation:ot-ts-out var(--ts-time,5s) var(--ts-from,0s) linear both}
.ot-ts-mark>.ot-ts-clock{inset:-.28rem;overflow:visible}.ot-ts-mark>.ot-ts-clock svg{width:100%;height:100%;rotate:-90deg}.ot-ts-clock circle{stroke:var(--ts-m);stroke-width:1.8;stroke-linecap:round;stroke-dasharray:81.7 100;opacity:.6;animation:ot-ts-ring var(--ts-time,5s) var(--ts-from,0s) linear both}
.ot-ts-lane[data-rest] .ot-ts-clock,.ot-ts-lane[data-rest] .ot-ts-clock *,.ot-ts-lane[data-rest] .ot-ts-clock::after{animation-play-state:paused}
.ot-ts-row[data-gone] .ot-ts-clock{opacity:0}
@media(prefers-reduced-motion:reduce){.ot-ts-clock{display:none}}
"#;

const EXTRA: [(&str, &str); 12] = [
    ("face", r#"
.ot-ts-face{width:2.25rem;height:2.25rem;margin-block:.125rem}.ot-ts-head{display:grid;place-items:center;width:100%;height:100%;border-radius:50%;overflow:hidden;background:linear-gradient(145deg,color-mix(in oklab,var(--ts-f) 78%,#fff),var(--ts-f));color:var(--ts-fo);font-size:.75rem;font-weight:650;box-shadow:inset 0 0 0 1px rgb(255 255 255/.14)}.ot-ts-img{display:block;width:100%;height:100%;object-fit:cover;-webkit-user-drag:none;pointer-events:none}
.ot-ts-small{align-self:end;justify-self:end;display:grid;place-items:center;margin:-.2rem;border-radius:50%;background:var(--ts-p);padding:2px}.ot-ts-small svg{width:.875rem;height:.875rem}
"#),
    ("date", r#"
.ot-ts-date{grid-template-rows:.875rem 1fr;width:2.25rem;height:2.375rem;margin-block:.0625rem;border-radius:.6rem;overflow:hidden;background:var(--ts-p);box-shadow:0 0 0 1px var(--ts-line),0 1px 2px var(--ts-s1);line-height:1}.ot-ts-date>:first-child{grid-area:1/1;display:grid;place-items:center;width:100%;height:100%;background:var(--ts-f);color:var(--ts-fo);font-size:.5625rem;font-weight:700;letter-spacing:.04em;text-transform:uppercase}.ot-ts-date>:last-child{grid-area:2/1;color:var(--ts-ink);font-size:1.0625rem;font-weight:650;font-variant-numeric:tabular-nums;letter-spacing:-.02em}
"#),
    ("bar", r#"
.ot-ts-bar{position:relative;height:.25rem;border-radius:9px;background:var(--ts-wash);overflow:hidden}.ot-ts-bar>i{display:block;height:100%;min-width:.25rem;border-radius:inherit;background:linear-gradient(90deg,color-mix(in oklab,var(--ts-m) 72%,transparent),var(--ts-m));transition:width .5s var(--ts-glide),background-color .3s}
.ot-ts-going{display:flex;align-items:center;gap:.625rem;padding-top:.5rem}.ot-ts-going>.ot-ts-bar{flex:1}.ot-ts-number{min-width:2.1rem;text-align:end;color:var(--ts-dim);font-size:.6875rem;font-weight:550;line-height:1;font-variant-numeric:tabular-nums}
"#),
    ("steps", r#"
.ot-ts-steps{display:flex;gap:.25rem;padding-top:.625rem;padding-bottom:.125rem}.ot-ts-steps>i{position:relative;flex:1;height:.25rem;border-radius:9px;background:var(--ts-wash);overflow:hidden;transition:background-color .4s}.ot-ts-steps>i[data-on=past]{background:var(--ts-m)}.ot-ts-steps>i[data-on=now]{background:color-mix(in oklab,var(--ts-m) 30%,transparent)}.ot-ts-steps>i[data-on=now]::after{content:"";position:absolute;inset:0;width:45%;border-radius:inherit;background:var(--ts-m)}
@media(prefers-reduced-motion:no-preference){.ot-ts-steps>i[data-on=now]::after{animation:ot-ts-slide 1.6s ease-in-out infinite}}
"#),
    ("files", r#"
.ot-ts-files{display:grid;gap:.625rem;padding-top:.625rem!important}.ot-ts-file{display:grid;grid-template-columns:minmax(0,1fr) auto 2.1rem;align-items:center;gap:.3rem .5rem;font-size:.75rem;line-height:1rem}.ot-ts-name{font-weight:500;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.ot-ts-size,.ot-ts-end{color:var(--ts-dim);font-size:.6875rem;font-variant-numeric:tabular-nums;white-space:nowrap}.ot-ts-end{justify-self:end}.ot-ts-end svg{display:block;width:.875rem;height:.875rem}.ot-ts-file>.ot-ts-bar{grid-column:1/-1;height:.1875rem;transition:opacity .3s,height .3s .4s}
.ot-ts-file[data-state=good]{--ts-m:color-mix(in oklab,#059669,#34d399 var(--ts-d));--ts-on:color-mix(in oklab,#fff,#1c1917 var(--ts-d))}.ot-ts-file[data-state=bad]{--ts-m:color-mix(in oklab,#dc2626,#f87171 var(--ts-d));--ts-on:color-mix(in oklab,#fff,#1c1917 var(--ts-d))}.ot-ts-file[data-state=good]>.ot-ts-bar{opacity:.45}
"#),
    ("rows", r#"
.ot-ts-rows{display:grid;gap:.1875rem;margin-top:.5rem!important;padding-top:.5rem!important;border-top:1px dashed var(--ts-line);font-size:.75rem;line-height:1.125rem}.ot-ts-rows>div{display:flex;justify-content:space-between;gap:1rem}.ot-ts-rows dt{color:var(--ts-dim)}.ot-ts-rows dd{font-weight:500;text-align:end;font-variant-numeric:tabular-nums}
"#),
    ("code", r#"
.ot-ts-code{display:inline-flex;align-items:center;gap:.375rem;max-width:100%;margin-top:.5rem;padding:.1875rem .5rem;border:0;border-radius:.45rem;background:var(--ts-wash);color:var(--ts-dim);font:500 .6875rem/1.125rem ui-monospace,SFMono-Regular,Menlo,monospace!important;cursor:pointer;transition:color .15s}.ot-ts-code>:first-child{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.ot-ts-code:hover{color:var(--ts-ink)}.ot-ts-code svg{display:block;width:.75rem;height:.75rem}
@media(prefers-reduced-motion:no-preference){.ot-ts-copy{animation:ot-ts-pop .3s var(--ts-spring)}}
"#),
    ("choices", r#"
.ot-ts-choices{display:flex;flex-wrap:wrap;gap:.375rem;padding-top:.625rem}.ot-ts-choice{height:1.875rem;padding:0 .75rem;border:0;border-radius:99px;background:var(--ts-wash);color:var(--ts-ink);font-size:.75rem!important;font-weight:550!important;cursor:pointer;touch-action:manipulation;transition:background-color .15s,color .15s,scale .12s}.ot-ts-choice:hover{background:color-mix(in oklab,var(--ts-ink) 12%,transparent)}.ot-ts-choice:active{scale:.95;background:var(--ts-b);color:var(--ts-bo)}@media(pointer:coarse){.ot-ts-choice{height:2.25rem}}
"#),
    ("field", r#"
.ot-ts-field{display:flex;align-items:center;gap:.25rem;margin-top:.625rem;padding:.1875rem .1875rem .1875rem .75rem;border-radius:99px;background:var(--ts-wash);box-shadow:inset 0 0 0 1px var(--ts-line);transition:box-shadow .15s}.ot-ts-field:focus-within{box-shadow:inset 0 0 0 1.5px var(--ts-t)}.ot-ts-input{flex:1;min-width:0;height:1.625rem;padding:0;border:0;outline:0;background:none;color:var(--ts-ink)}.ot-ts-input::placeholder{color:var(--ts-dim);opacity:1}.ot-ts-send{flex:none;display:grid;place-items:center;width:1.625rem;height:1.625rem;padding:0;border:0;border-radius:50%;background:var(--ts-b);color:var(--ts-bo);cursor:pointer;transition:scale .15s,opacity .15s}.ot-ts-send:active{scale:.9}.ot-ts-send svg{display:block;width:.875rem;height:.875rem}.ot-ts-field:has(:placeholder-shown)>.ot-ts-send{opacity:.38;scale:.92}@media(pointer:coarse){.ot-ts-input{font-size:1rem!important}}
"#),
    ("pic", r#"
.ot-ts-pic{margin-top:.625rem;aspect-ratio:16/9;border-radius:calc(var(--ts-r,.875rem)*.68);overflow:hidden;background:var(--ts-wash);box-shadow:0 0 0 1px var(--ts-line)}.ot-ts-pic>.ot-ts-img{display:block;width:100%;height:100%;object-fit:cover;pointer-events:none}
"#),
    ("amount", r#"
.ot-ts-amount{padding-top:.125rem!important;font-size:1.5rem;line-height:1.875rem;font-weight:650;letter-spacing:-.03em;font-variant-numeric:tabular-nums}@media(prefers-reduced-motion:no-preference){.ot-ts-amount{animation:ot-ts-come .5s .08s var(--ts-glide) backwards}}
"#),
    ("music", r#"
.ot-ts-cover{width:2.75rem;height:2.75rem;margin-block:-.125rem;border-radius:.55rem;overflow:hidden;box-shadow:0 2px 6px var(--ts-s2)}.ot-ts-cover>.ot-ts-img{display:block;width:100%;height:100%;object-fit:cover;pointer-events:none}.ot-ts-eq{display:flex;align-items:center;justify-content:center;gap:2px;width:100%;height:100%;background:rgb(0 0 0/.38)}.ot-ts-eq>i{width:2.5px;height:.8rem;border-radius:9px;background:#fff;scale:1 .5}@media(prefers-reduced-motion:no-preference){.ot-ts-eq>i{animation:ot-ts-beat 1.1s ease-in-out infinite}.ot-ts-eq>i:nth-child(2){animation-delay:-.35s}.ot-ts-eq>i:nth-child(3){animation-delay:-.7s}.ot-ts-eq>i:nth-child(4){animation-delay:-.2s}}
"#),
];

const LOOKS: [(&str, &str); 25] = [
    ("soft", ".ot-ts-card[data-look~=soft]{background:linear-gradient(color-mix(in oklab,var(--ts-m) 9%,transparent) 0 0),var(--ts-p);--ts-line:color-mix(in oklab,var(--ts-m) 26%,transparent);--ts-dim:color-mix(in oklab,var(--ts-ink) 78%,var(--ts-t))}"),
    ("solid", ".ot-ts-card[data-look~=solid]{--ts-p:var(--ts-f);--ts-ink:var(--ts-fo);--ts-dim:color-mix(in oklab,var(--ts-fo) 92%,var(--ts-f));--ts-m:var(--ts-fo);--ts-on:var(--ts-f);--ts-t:var(--ts-fo);--ts-b:var(--ts-fo);--ts-bo:var(--ts-f);--ts-line:rgb(0 0 0/.07);--ts-top:rgb(255 255 255/.24);--ts-wash:color-mix(in oklab,var(--ts-fo) 16%,transparent)}"),
    ("outline", ".ot-ts-card[data-look~=outline]{--ts-line:color-mix(in oklab,var(--ts-m) 62%,transparent);--ts-shade:0 0 0 1.5px var(--ts-line),0 10px 20px -12px var(--ts-s2)}"),
    ("gradient", ".ot-ts-card[data-look~=gradient]{--ts-ink:#fff;--ts-dim:rgb(255 255 255/.94);--ts-m:#fff;--ts-on:var(--ts-f2);--ts-t:#fff;--ts-b:#fff;--ts-bo:var(--ts-f2);--ts-line:rgb(0 0 0/.07);--ts-top:rgb(255 255 255/.3);--ts-wash:rgb(255 255 255/.18);background:linear-gradient(105deg,var(--ts-f1),var(--ts-f2))}"),
    ("rim", ".ot-ts-card[data-look~=rim]{--ts-line:transparent}.ot-ts-card[data-look~=rim]::after{content:\"\";position:absolute;inset:-1.5px;z-index:-1;border-radius:calc(var(--ts-r,.875rem) + 1.5px);padding:1.5px;background:conic-gradient(from var(--ts-a),#38bdf8,#818cf8,#c084fc,#f472b6,#fb923c,#facc15,#38bdf8);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}@media(prefers-reduced-motion:no-preference){.ot-ts-card[data-look~=rim]::after{animation:ot-ts-angle 7s linear infinite}}"),
    ("glass", ".ot-ts-card[data-look~=glass]{background:color-mix(in oklab,var(--ts-p) 68%,transparent);backdrop-filter:blur(20px) saturate(1.8);--ts-line:color-mix(in oklab,rgb(255 255 255/.75),rgb(255 255 255/.16) var(--ts-d));--ts-dim:color-mix(in oklab,var(--ts-ink) 88%,transparent);--ts-shade:0 0 0 1px var(--ts-line),0 0 0 1.5px rgb(0 0 0/.05),0 18px 40px -14px var(--ts-s3),inset 0 1px 0 rgb(255 255 255/.4)}"),
    ("aurora", ".ot-ts-card[data-look~=aurora]{--ts-line:color-mix(in oklab,rgb(124 58 237/.22),rgb(196 181 253/.24) var(--ts-d));--ts-m:color-mix(in oklab,#7c3aed,#c4b5fd var(--ts-d));--ts-t:color-mix(in oklab,#6d28d9,#ddd6fe var(--ts-d));--ts-on:color-mix(in oklab,#fff,#1c1917 var(--ts-d))}.ot-ts-card[data-look~=aurora]::before{content:\"\";position:absolute;inset:0;z-index:-1;border-radius:inherit;opacity:.2;background:radial-gradient(60% 120% at 8% 0,#38bdf8,transparent 70%),radial-gradient(60% 130% at 92% 10%,#f472b6,transparent 70%),radial-gradient(70% 120% at 50% 120%,#a78bfa,transparent 70%)}@media(prefers-reduced-motion:no-preference){.ot-ts-card[data-look~=aurora]::before{background-size:180% 180%;animation:ot-ts-flow 9s ease-in-out infinite alternate}}@keyframes ot-ts-flow{to{background-position:100% 60%}}"),
    ("neon", ".ot-ts-card[data-look~=neon]{--ts-p:#0b0a10;--ts-ink:#f5f3ff;--ts-dim:#c9c4d6;--ts-line:var(--ts-n);--ts-n:var(--ts-k);--ts-m:var(--ts-n);--ts-on:#0b0a10;--ts-t:var(--ts-n);--ts-wash:rgb(255 255 255/.1);--ts-shade:0 0 0 1.25px var(--ts-n),0 0 14px color-mix(in oklab,var(--ts-n) 45%,transparent),0 0 44px color-mix(in oklab,var(--ts-n) 28%,transparent),inset 0 0 22px color-mix(in oklab,var(--ts-n) 14%,transparent)}.ot-ts-card[data-look~=neon] .ot-ts-now{text-shadow:0 0 14px color-mix(in oklab,var(--ts-n) 70%,transparent)}"),
    ("clay", ".ot-ts-card[data-look~=clay]{--ts-r:1.5rem;--ts-p:color-mix(in oklab,color-mix(in oklab,var(--ts-f) 14%,#fff),color-mix(in oklab,var(--ts-f) 26%,#232120) var(--ts-d));--ts-shade:0 14px 28px -10px var(--ts-s3),0 2px 5px var(--ts-s1),inset 0 -5px 9px color-mix(in oklab,var(--ts-f) 20%,transparent),inset 0 4px 6px color-mix(in oklab,rgb(255 255 255/.9),rgb(255 255 255/.14) var(--ts-d));--ts-dim:color-mix(in oklab,var(--ts-ink) 80%,var(--ts-p))}.ot-ts-card[data-look~=clay] .ot-ts-press{border-radius:99px}"),
    ("crystal", ".ot-ts-card[data-look~=crystal]{background:linear-gradient(135deg,color-mix(in oklab,var(--ts-p) 88%,transparent),color-mix(in oklab,var(--ts-p) 70%,transparent) 46%,color-mix(in oklab,var(--ts-p) 86%,transparent));backdrop-filter:blur(16px) saturate(1.9);--ts-dim:color-mix(in oklab,var(--ts-ink) 84%,transparent);--ts-shade:0 0 0 1px color-mix(in oklab,rgb(255 255 255/.8),rgb(255 255 255/.24) var(--ts-d)),0 20px 40px -16px var(--ts-s3),inset 1px 1px 0 rgb(255 255 255/.7),inset -1px -1px 0 color-mix(in oklab,var(--ts-m) 34%,transparent)}.ot-ts-card[data-look~=crystal]::before{content:\"\";position:absolute;inset:0;z-index:-1;border-radius:inherit;background:linear-gradient(112deg,transparent 30%,rgb(255 255 255/.34) 38%,transparent 47% 58%,rgb(255 255 255/.18) 63%,transparent 69%)}"),
    ("holo", ".ot-ts-card[data-look~=holo]{--ts-p:#fff;--ts-ink:#1c1917;--ts-dim:#44403c;--ts-m:#1c1917;--ts-on:#fff;--ts-t:#1c1917;--ts-wash:rgb(28 25 23/.1);--ts-line:rgb(255 255 255/.8);--ts-top:#fff;background:linear-gradient(115deg,#fbcfe8,#ddd6fe 22%,#bae6fd 44%,#bbf7d0 64%,#fef08a 82%,#fbcfe8) 0 0/220% 220%}@media(prefers-reduced-motion:no-preference){.ot-ts-card[data-look~=holo]{transition:background-position .6s}.ot-ts-card[data-look~=holo]:hover{background-position:90% 60%}}"),
    ("terminal", ".ot-ts-card[data-look~=terminal]{--ts-r:.5rem;--ts-p:#0c0f0d;--ts-ink:#e7f5ec;--ts-dim:#9fb5a7;--ts-g1:var(--ts-k);--ts-m:var(--ts-g1);--ts-on:#0c0f0d;--ts-t:var(--ts-g1);--ts-line:rgb(255 255 255/.14);--ts-top:rgb(255 255 255/.08);--ts-wash:rgb(255 255 255/.1);font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:.75rem;letter-spacing:0;padding-top:2.125rem}.ot-ts-card[data-look~=terminal]::before{content:\"\";position:absolute;inset:0 0 auto;height:1.5rem;border-radius:.5rem .5rem 0 0;border-bottom:1px solid rgb(255 255 255/.09);background:radial-gradient(circle,#ff5f57 3.5px,transparent 4px) .3rem 0/1rem 1.5rem no-repeat,radial-gradient(circle,#febc2e 3.5px,transparent 4px) 1.15rem 0/1rem 1.5rem no-repeat,radial-gradient(circle,#28c840 3.5px,transparent 4px) 2rem 0/1rem 1.5rem no-repeat,rgb(255 255 255/.04)}.ot-ts-card[data-look~=terminal]>.ot-ts-x{position:absolute;inset:.0625rem .375rem auto auto;margin:0}.ot-ts-card[data-look~=terminal] .ot-ts-now{font-weight:500;letter-spacing:0}.ot-ts-card[data-look~=terminal] .ot-ts-now::before{content:\"$ \";color:var(--ts-g1)}.ot-ts-card[data-look~=terminal] .ot-ts-now::after{content:\"\";display:inline-block;width:.45rem;height:.85rem;margin-inline-start:.3rem;vertical-align:-.12rem;background:var(--ts-g1)}.ot-ts-card[data-look~=terminal] .ot-ts-press{border-radius:.25rem}@media(prefers-reduced-motion:no-preference){.ot-ts-card[data-look~=terminal] .ot-ts-now::after{animation:ot-ts-caret 1.1s steps(1) infinite}}"),
    ("paper", ".ot-ts-card[data-look~=paper]{--ts-r:.2rem;--ts-p:color-mix(in oklab,#fdf8ec,#33302a var(--ts-d));--ts-shade:0 0 0 1px color-mix(in oklab,rgb(120 93 40/.16),rgb(255 255 255/.08) var(--ts-d)),0 1px 1px var(--ts-s1),0 14px 22px -14px var(--ts-s3);font-family:ui-serif,Georgia,serif;font-size:.875rem;background:repeating-linear-gradient(transparent 0 1.1875rem,color-mix(in oklab,rgb(56 120 180/.13),rgb(255 255 255/.05) var(--ts-d)) 1.1875rem 1.25rem) 0 .875rem,var(--ts-p)}.ot-ts-card[data-look~=paper]::after{content:\"\";position:absolute;inset:-.45rem auto auto 50%;width:4.5rem;height:.95rem;translate:-50% 0;rotate:-1.5deg;background:color-mix(in oklab,rgb(250 204 21/.42),rgb(250 204 21/.28) var(--ts-d));box-shadow:0 1px 2px rgb(0 0 0/.09)}"),
    ("metal", ".ot-ts-card[data-look~=metal]{--ts-ink:#1c1917;--ts-dim:#3f3a36;--ts-m:#292524;--ts-on:#fff;--ts-t:#1c1917;--ts-b:#1c1917;--ts-bo:#fff;--ts-wash:rgb(28 25 23/.12);--ts-line:rgb(68 64 60/.42);--ts-top:rgb(255 255 255/.95);background:linear-gradient(100deg,rgb(255 255 255/0) 30%,rgb(255 255 255/.75) 44%,rgb(255 255 255/0) 58%) 130% 0/250% 100% no-repeat,repeating-linear-gradient(90deg,rgb(0 0 0/.028) 0 1px,transparent 1px 3px),linear-gradient(#eceae8,#c9c5c1 55%,#dedbd8)}@media(prefers-reduced-motion:no-preference){.ot-ts-card[data-look~=metal]{animation:ot-ts-shine 1.5s .35s ease-out both}}"),
    ("pill", ".ot-ts-card[data-look~=pill]{--ts-r:99px;align-items:center;align-self:center;width:fit-content;max-width:100%;margin-inline:auto;gap:.5rem;padding:.5rem .5rem .5rem .75rem}.ot-ts-card[data-look~=pill]:not(:has(>.ot-ts-x,>.ot-ts-side,>label)){padding-inline-end:1rem}.ot-ts-card[data-look~=pill] .ot-ts-main{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 .4rem;flex:0 1 auto}.ot-ts-card[data-look~=pill] .ot-ts-press{height:1.625rem;border-radius:99px;margin-block:-.125rem}.ot-ts-card[data-look~=pill]>.ot-ts-side{margin-block:0}.ot-ts-card[data-look~=pill]>.ot-ts-x{margin:0;border-radius:50%}.ot-ts-lane[data-x=end] .ot-ts-card[data-look~=pill]{margin-inline:auto 0}"),
    ("call", ".ot-ts-card[data-look~=call]{align-items:center}.ot-ts-card[data-look~=call] .ot-ts-face{width:2.75rem;height:2.75rem;margin-block:-.125rem}.ot-ts-card[data-look~=call] .ot-ts-now{font-size:.9375rem;font-weight:600}.ot-ts-wave{width:100%;height:100%;border-radius:50%;z-index:-1;background:var(--ts-m);opacity:0}.ot-ts-card[data-look~=call] .ot-ts-press{width:2.375rem;height:2.375rem;padding:0;border-radius:50%;background:#dc2626;color:#fff;box-shadow:0 4px 12px -3px rgb(220 38 38/.6)}.ot-ts-card[data-look~=call] .ot-ts-press svg{display:block;width:1.0625rem;height:1.0625rem;rotate:135deg}.ot-ts-card[data-look~=call] .ot-ts-first{background:#15803d;box-shadow:0 4px 12px -3px rgb(22 163 74/.7)}.ot-ts-card[data-look~=call] .ot-ts-first svg{rotate:0deg}.ot-ts-card[data-look~=call]>.ot-ts-side{gap:.625rem;margin-block:0}.ot-ts-card[data-look~=call]>.ot-ts-x{position:absolute;inset:-.5rem auto auto -.5rem;margin:0;border-radius:50%;background:var(--ts-p);box-shadow:0 0 0 1px var(--ts-line),0 2px 4px var(--ts-s1);opacity:0}.ot-ts-card[data-look~=call]:hover>.ot-ts-x,.ot-ts-card[data-look~=call]>.ot-ts-x:focus-visible{opacity:1}@media(pointer:coarse){.ot-ts-card[data-look~=call]>.ot-ts-x{opacity:1}.ot-ts-card[data-look~=call] .ot-ts-press{width:2.75rem;height:2.75rem}}@media(prefers-reduced-motion:no-preference){.ot-ts-wave{animation:ot-ts-ping 2.2s ease-out infinite}.ot-ts-wave+.ot-ts-wave{animation-delay:1.1s}.ot-ts-card[data-look~=call] .ot-ts-first svg{animation:ot-ts-ringing 1.8s ease-in-out infinite}}"),
    ("chat", ".ot-ts-card[data-look~=chat] .ot-ts-text{color:var(--ts-ink)}.ot-ts-card[data-look~=chat] .ot-ts-face{margin-block:-.0625rem}"),
    ("music", ".ot-ts-card[data-look~=music]{align-items:center}.ot-ts-card[data-look~=music]>.ot-ts-side{margin-block:0}"),
    ("achievement", ".ot-ts-card[data-look~=achievement]{align-items:center;overflow:visible;--ts-m:color-mix(in oklab,#b45309,#fcd34d var(--ts-d));--ts-line:color-mix(in oklab,rgb(217 119 6/.32),rgb(252 211 77/.3) var(--ts-d));background:linear-gradient(100deg,transparent 35%,color-mix(in oklab,rgb(255 255 255/.85),rgb(255 255 255/.12) var(--ts-d)) 50%,transparent 65%) 160% 0/250% 100% no-repeat,linear-gradient(120deg,color-mix(in oklab,#fef3c7,#3a2f17 var(--ts-d)),var(--ts-p) 62%)}.ot-ts-card[data-look~=achievement]>.ot-ts-mark{width:2.5rem;height:2.5rem;margin-block:-.125rem}.ot-ts-card[data-look~=achievement]>.ot-ts-mark>.ot-ts-pop{width:2.5rem;height:2.5rem;border-radius:50%;background:radial-gradient(circle at 32% 26%,#fff7d6,#fbbf24 42%,#b45309);box-shadow:inset 0 0 0 2.5px rgb(255 255 255/.45),inset 0 0 0 3.5px rgb(146 64 14/.28),0 4px 10px -3px rgb(180 83 9/.65)}.ot-ts-card[data-look~=achievement]>.ot-ts-mark svg{width:1.1875rem;height:1.1875rem;color:#5b2606}.ot-ts-party{position:absolute;inset:50% auto auto 50%;pointer-events:none}.ot-ts-party>i{position:absolute;width:.34rem;height:.52rem;border-radius:1px;opacity:0;background:var(--c)}PARTY@media(prefers-reduced-motion:no-preference){.ot-ts-card[data-look~=achievement]{animation:ot-ts-shine 1.4s .5s ease-out both}.ot-ts-party>i{animation:ot-ts-fly 1.15s .22s cubic-bezier(.12,.7,.35,1) both}}"),
    ("ask", ".ot-ts-card[data-look~=ask]{flex-wrap:wrap}"),
    ("compact", ".ot-ts-card[data-look~=compact]{--ts-r:.7rem;padding:.5rem .5rem .5rem .75rem;gap:.5rem}"),
    ("roomy", ".ot-ts-card[data-look~=roomy]{--ts-r:1.125rem;padding:1.125rem 1rem 1.125rem 1.25rem;gap:.875rem;font-size:.875rem;line-height:1.375rem}.ot-ts-card[data-look~=roomy] .ot-ts-mark:not(.ot-ts-face,.ot-ts-cover,.ot-ts-date){height:1.375rem}"),
    ("square", ".ot-ts-card[data-look~=square]{--ts-r:0px}"),
    ("round", ".ot-ts-card[data-look~=round]{--ts-r:1.5rem}"),
    ("strip", ".ot-ts-card[data-look~=strip]{--ts-r:0px;align-items:center;justify-content:center;padding:.625rem 1rem;--ts-shade:0 0 0 1px var(--ts-line),0 8px 24px -12px var(--ts-s3)}.ot-ts-card[data-look~=strip] .ot-ts-main{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 .5rem;flex:0 1 auto}.ot-ts-card[data-look~=strip] .ot-ts-press{border-radius:99px}.ot-ts-card[data-look~=strip]>.ot-ts-side{margin-block:0}"),
];

const PARTY: [(&str, i32, i32, i32); 14] = [
    ("#f43f5e", -58, -44, 200), ("#f59e0b", -34, -62, -160), ("#22c55e", -8, -70, 240), ("#3b82f6", 22, -64, -220), ("#a855f7", 50, -48, 180), ("#ec4899", 68, -22, -260), ("#14b8a6", 72, 10, 210),
    ("#eab308", 54, 36, -180), ("#6366f1", 26, 52, 260), ("#f97316", -6, 56, -200), ("#10b981", -36, 46, 190), ("#0ea5e9", -60, 26, -240), ("#d946ef", -74, -4, 220), ("#facc15", -70, -26, -170),
];

const HOST: &str = r#"
.ot-ts{--ts-w:22.25rem;--ts-edge:1.5rem;--ts-gap:.75rem;--ts-peek:.75rem;position:fixed;inset:0;z-index:100;box-sizing:border-box;display:flex;flex-direction:column-reverse;justify-content:flex-start;align-items:flex-end;margin:0;padding:calc(var(--ts-edge) + env(safe-area-inset-top)) calc(var(--ts-edge) + env(safe-area-inset-right)) calc(var(--ts-edge) + env(safe-area-inset-bottom)) calc(var(--ts-edge) + env(safe-area-inset-left));border:0;background:none;width:auto;height:auto;max-width:none;max-height:none;overflow:visible;color:inherit;pointer-events:none;font-family:inherit}
.ot-ts[data-y=top]{flex-direction:column}.ot-ts[data-x=center]{align-items:center}.ot-ts[data-x=left]{align-items:flex-start}
[dir=rtl] .ot-ts[data-x=left],.ot-ts[data-x=left]:dir(rtl){align-items:flex-end}[dir=rtl] .ot-ts[data-x=right],.ot-ts[data-x=right]:dir(rtl){align-items:flex-start}
.ot-ts[data-in=framed]{position:absolute;overflow:clip;overflow-clip-margin:var(--ts-clip,0px);border-radius:inherit}.ot-ts[data-in=inline]{--ts-w:100%;--ts-edge:0px;position:relative;inset:auto;z-index:1;width:100%;padding:0}.ot-ts[data-in=inline]:has(.ot-ts-row[data-at="1"]){padding-top:calc(var(--ts-peek)*2)}.ot-ts[data-in=inline][data-y=top]:has(.ot-ts-row[data-at="1"]){padding:0 0 calc(var(--ts-peek)*2)}
.ot-ts-lane{position:relative;flex:none;display:flex;flex-direction:column-reverse;width:min(var(--ts-w),100%);margin:0;padding:0;list-style:none;outline:none}.ot-ts[data-y=top] .ot-ts-lane{flex-direction:column}.ot-ts-lane:has(>.ot-ts-row){pointer-events:auto}
.ot-ts-row{position:relative;z-index:1;display:grid;grid-template-rows:1fr;grid-template-columns:minmax(0,1fr);margin:0;padding:0;list-style:none;transform-origin:50% 0}.ot-ts[data-y=top] .ot-ts-row{transform-origin:50% 100%}
.ot-ts-lay{display:flex;flex-direction:column;min-width:0;min-height:0}.ot-ts[data-y=top] .ot-ts-lay{justify-content:flex-end}.ot-ts-lay>.ot-ts-card{flex:none;touch-action:none;user-select:none;-webkit-user-select:none;translate:var(--ts-x,0px) var(--ts-y,0px)}
.ot-ts-row[data-at="0"]{z-index:9}.ot-ts-row[data-at="1"]{z-index:8}.ot-ts-row[data-at="2"]{z-index:7}.ot-ts-row[data-at="3"]{z-index:6}.ot-ts-row[data-at="4"]{z-index:5}.ot-ts-row[data-gone]{z-index:10}.ot-ts-row[data-gone=again]{z-index:4}
.ot-ts-lane[data-open]>.ot-ts-row[data-back]:not([data-gone]){margin-bottom:var(--ts-gap)}.ot-ts[data-y=top] .ot-ts-lane[data-open]>.ot-ts-row[data-back]:not([data-gone]){margin:var(--ts-gap) 0 0}
.ot-ts-lane:not([data-open])>.ot-ts-row[data-back]{--ts-b1:calc(100% - 3rem);grid-template-rows:0fr;translate:0 calc(var(--ts-peek)*var(--at)*-1);scale:calc(1 - .055*var(--at))}.ot-ts[data-y=top] .ot-ts-lane:not([data-open])>.ot-ts-row[data-back]{translate:0 calc(var(--ts-peek)*var(--at))}
.ot-ts-lane[data-open][data-many] .ot-ts-card{--ts-s3:transparent}
.ot-ts-row[data-back="1"]{--at:1}.ot-ts-row[data-back="2"]{--at:2}.ot-ts-row[data-back="3"]{--at:3}.ot-ts-row[data-back="4"]{--at:4}
.ot-ts-lane:not([data-open])>.ot-ts-row[data-back] .ot-ts-card>*{opacity:0}
.ot-ts-lay>.ot-ts-card{clip-path:inset(-5rem -5rem -5rem -5rem)}.ot-ts-lane:not([data-open])>.ot-ts-row[data-back] .ot-ts-card{clip-path:inset(-5rem -5rem var(--ts-b1) -5rem)}.ot-ts[data-y=top] .ot-ts-lane:not([data-open])>.ot-ts-row[data-back] .ot-ts-card{clip-path:inset(var(--ts-b1) -5rem -5rem -5rem)}
.ot-ts-lane:not([data-open])>.ot-ts-row[data-deep]{opacity:0;pointer-events:none}
.ot-ts-row[data-gone]{grid-template-rows:0fr}.ot-ts-row[data-gone] .ot-ts-card{opacity:0;scale:.96;translate:0 calc(100% + var(--ts-edge))}.ot-ts[data-y=top] .ot-ts-row[data-gone] .ot-ts-card{translate:0 calc(-100% - var(--ts-edge))}
.ot-ts-row[data-gone=again]{pointer-events:none}.ot-ts-row[data-gone]:is([data-gone=again],[data-back]) .ot-ts-card,.ot-ts[data-y=top] .ot-ts-row[data-gone]:is([data-gone=again],[data-back]) .ot-ts-card{translate:0 0;scale:.96}.ot-ts-lane>.ot-ts-row[data-gone][data-back]{z-index:0}
.ot-ts .ot-ts-row[data-gone=right] .ot-ts-card{translate:calc(100% + var(--ts-edge)) 0;scale:1}.ot-ts .ot-ts-row[data-gone=left] .ot-ts-card{translate:calc(-100% - var(--ts-edge)) 0;scale:1}.ot-ts .ot-ts-row[data-gone=down] .ot-ts-card{translate:0 calc(100% + var(--ts-edge));scale:1}.ot-ts .ot-ts-row[data-gone=up] .ot-ts-card{translate:0 calc(-100% - var(--ts-edge));scale:1}
.ot-ts-row[data-pull]{z-index:11}.ot-ts-row[data-pull] .ot-ts-card :is(a,button,input){pointer-events:none}.ot-ts-row[data-pull] .ot-ts-card{cursor:grabbing}
.ot-ts-hold{position:fixed;inset:0;pointer-events:auto;cursor:grabbing}.ot-ts[data-in=framed] .ot-ts-hold{position:absolute}
.ot-ts-lane[data-long][data-open]>.ot-ts-row .ot-ts-card{touch-action:pan-y}.ot-ts:has(>.ot-ts-lane[data-long][data-open]){overflow-y:auto;overscroll-behavior:contain;scrollbar-width:none;pointer-events:auto}
.ot-ts-tools{pointer-events:none;flex:none;display:flex;justify-content:flex-end;align-items:center;gap:.375rem;width:min(var(--ts-w),100%);height:0;opacity:0;visibility:hidden}.ot-ts-lane[data-open][data-many]~.ot-ts-tools{height:2.25rem;opacity:1;visibility:visible;pointer-events:auto}
.ot-ts-chip{--ts-p:color-mix(in oklab,#fff,#2b2826 var(--ts-d));display:inline-flex;align-items:center;gap:.3rem;height:1.625rem;padding:0 .7rem;border:0;border-radius:99px;background:var(--ts-p);color:color-mix(in oklab,#1c1917,#fafaf9 var(--ts-d));box-shadow:0 0 0 1px color-mix(in oklab,rgb(28 25 23/.09),rgb(255 255 255/.12) var(--ts-d)),0 4px 10px -3px color-mix(in oklab,rgb(28 25 23/.16),rgb(0 0 0/.6) var(--ts-d));font-family:inherit;font-size:.75rem;font-weight:550;line-height:1;cursor:pointer;white-space:nowrap;transition:background-color .15s,scale .12s}.ot-ts-chip:hover{background:color-mix(in oklab,var(--ts-p) 92%,#78716c)}.ot-ts-chip:active{scale:.95}.ot-ts-chip:focus-visible{outline:2px solid color-mix(in oklab,#1c1917,#fafaf9 var(--ts-d));outline-offset:2px}
.ot-ts-new{position:absolute;inset:auto auto -.8125rem 50%;z-index:12;translate:-50% 0;background:color-mix(in oklab,#1c1917,#fafaf9 var(--ts-d));color:color-mix(in oklab,#fff,#1c1917 var(--ts-d))}.ot-ts-new:hover{background:color-mix(in oklab,#44403c,#e7e5e4 var(--ts-d))}.ot-ts[data-y=top] .ot-ts-new{inset:-.8125rem auto auto 50%}
@media(prefers-reduced-motion:no-preference){
.ot-ts-row{transition:grid-template-rows .44s var(--ts-ease),margin .44s var(--ts-ease),translate .44s var(--ts-ease),scale .44s var(--ts-ease),opacity .3s}
.ot-ts-lay>.ot-ts-card{transition:translate .44s var(--ts-soft),scale .44s var(--ts-soft),opacity .3s,clip-path .44s var(--ts-ease),background-color .3s,box-shadow .3s}.ot-ts-lay>.ot-ts-card>*{transition:opacity .28s}
.ot-ts-row:not([data-still]){@starting-style{grid-template-rows:0fr;opacity:1}}.ot-ts-row:not([data-still]) .ot-ts-card{@starting-style{opacity:0;scale:.94;translate:0 1rem}}.ot-ts[data-y=top] .ot-ts-row:not([data-still]) .ot-ts-card{@starting-style{opacity:0;scale:.94;translate:0 -1rem}}
.ot-ts-row[data-gone]{transition:grid-template-rows .4s var(--ts-ease),margin .4s var(--ts-ease)}.ot-ts-row[data-gone] .ot-ts-card{transition:translate .26s cubic-bezier(.5,0,.9,.5),scale .26s ease-in,opacity .22s ease-in}.ot-ts-row[data-gone][data-back] .ot-ts-card{transition:scale .2s ease-in,opacity .15s ease-in}.ot-ts-row:is([data-gone=left],[data-gone=right],[data-gone=up],[data-gone=down]) .ot-ts-card{transition:translate .26s cubic-bezier(.2,.6,.4,1),opacity .24s ease-out}
.ot-ts-row[data-pull] .ot-ts-card{transition:background-color .3s,box-shadow .3s}
.ot-ts-tools{transition:height .4s var(--ts-ease),opacity .24s,visibility .24s}.ot-ts-new{transition:scale .3s var(--ts-soft),opacity .2s,background-color .15s;@starting-style{scale:.6;opacity:0}}}
@media(prefers-reduced-motion:reduce){.ot-ts-row .ot-ts-card{transition:opacity .2s;@starting-style{opacity:0}}.ot-ts-row[data-gone] .ot-ts-card{translate:0 0!important;scale:1}}
.ot-ts{--ts-ease:cubic-bezier(.22,1,.36,1);--ts-soft:cubic-bezier(.22,1,.36,1)}@supports(transition-timing-function:linear(0,1)){.ot-ts{--ts-soft:linear(0,.24 8%,.68 20%,.94 32%,1.03 42%,1.036 50%,1.01 68%,1)}}
@media(max-width:600px){.ot-ts:not([data-in]){--ts-w:100%;--ts-edge:1rem}}
@media print{.ot-ts:not([data-in=inline]){display:none}}
:root:has(dialog:modal .ot-ts:not([data-in]),[popover]:popover-open .ot-ts:not([data-in])) .ot-ts:not([data-in],dialog:modal .ot-ts,[popover]:popover-open .ot-ts){visibility:hidden}
"#;

const ISLAND: &str = r#"
.ot-ts-card[data-look~=island]{--ts-p:#0a0a0a;--ts-ink:#fff;--ts-dim:#b8b4b0;--ts-line:rgb(255 255 255/.12);--ts-top:rgb(255 255 255/.06);--ts-wash:rgb(255 255 255/.16);--ts-b:rgb(255 255 255/.2);--ts-bo:#fff;--ts-m:var(--ts-i);--ts-t:var(--ts-i);--ts-on:#0a0a0a;--ts-i:var(--ts-k);--ts-r:1.6rem;width:var(--ts-iw,19rem);max-width:100%;margin-inline:auto;align-items:center;padding:.75rem .75rem .75rem .875rem;box-shadow:0 0 0 1px var(--ts-line),0 18px 40px -14px rgb(0 0 0/.55)}
.ot-ts-card[data-hue=ink][data-look~=island]{--ts-i:#fff}.ot-ts-card[data-look~=island] .ot-ts-press{border-radius:99px}.ot-ts-card[data-look~=island]>.ot-ts-x{opacity:0;width:0;margin:0;overflow:hidden}.ot-ts-card[data-look~=island]:is(:hover,:focus-within)>.ot-ts-x{opacity:1;width:1.5rem}
.ot-ts-card[data-look~=island][data-size=s]{--ts-iw:12rem}.ot-ts-card[data-look~=island][data-size=s]{justify-content:center}.ot-ts-card[data-look~=island][data-size=s]>.ot-ts-main{flex:0 1 auto}.ot-ts-card[data-look~=island][data-size=m]{--ts-iw:17rem}.ot-ts-card[data-look~=island][data-size=l]{--ts-iw:21.5rem}.ot-ts-card[data-look~=island][data-size=x]{--ts-iw:23rem;--ts-r:2rem;padding:1rem;align-items:flex-start}
.ot-ts-card[data-look~=island]:has(>.ot-ts-clock){overflow:hidden}
@media(prefers-reduced-motion:no-preference){.ot-ts-card[data-look~=island]{transition:width .55s var(--ts-soft,ease),padding .4s var(--ts-ease,ease),border-radius .5s var(--ts-ease,ease),translate .5s var(--ts-soft,ease),scale .5s var(--ts-soft,ease),opacity .25s}.ot-ts-row:not([data-still]) .ot-ts-card[data-look~=island]{@starting-style{width:5rem;scale:.5;opacity:0}}.ot-ts-row[data-gone] .ot-ts-card[data-look~=island]{width:6rem;scale:.4;translate:0 -1.5rem;transition:width .28s ease-in,scale .28s ease-in,translate .28s ease-in,opacity .2s .08s}}
"#;

pub fn sheet(wants: &BTreeSet<&str>, hues: &str, own: &str) -> String {
    let mut out = String::with_capacity(16_000);
    out.push_str(HEAD);
    out.push_str(KEYS);
    out.push_str(CORE);
    out.push_str("}@layer ts-hue{");
    out.push_str(hues);
    out.push_str("}@layer ts-part{");
    out.push_str(if wants.contains("host") { HOST } else { LONE });
    if ["line", "ring", "border"].iter().any(|clock| wants.contains(clock)) {
        out.push_str(CLOCK);
    }
    for (_, css) in EXTRA.iter().filter(|(name, _)| wants.contains(name)) {
        out.push_str(css);
    }
    out.push_str("}@layer ts-look{");
    for (name, css) in LOOKS.iter().filter(|(name, _)| wants.contains(name)) {
        if *name == "achievement" {
            out.push_str(&css.replace("PARTY", &party()));
        } else {
            out.push_str(css);
        }
    }
    if wants.contains("island") {
        out.push_str(ISLAND);
    }
    out.push_str("}@layer ts-own{");
    out.push_str(own);
    out.push_str("}}");
    out
}

fn party() -> String {
    PARTY
        .iter()
        .enumerate()
        .map(|(at, (color, x, y, turn))| format!(".ot-ts-party>i:nth-child({}){{--c:{color};--x:{x}px;--y:{y}px;--r:{turn}deg}}", at + 1))
        .collect()
}

pub fn looks() -> impl Iterator<Item = &'static str> {
    LOOKS.iter().map(|(name, _)| *name).chain(["island", "update"])
}
