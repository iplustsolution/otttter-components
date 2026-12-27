use crate::kit::many_css::{hex, hue};
use crate::Color;

pub const MIXES: &str = "[--cd-m:#1c1917] [--cd-p:#fff] [--cd-line:rgb(28_25_23/0.13)] [--cd-wash:rgb(28_25_23/0.05)] dark:[--cd-m:#fff] dark:[--cd-p:#1c1917] dark:[--cd-line:rgb(255_255_255/0.15)] dark:[--cd-wash:rgb(255_255_255/0.07)]";

const RING: &str = "mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)";
const SPRING: &str = "linear(0,.24 9%,.68 22%,.93 34%,1.03 44%,1.04 52%,1.01 70%,1)";
const OUT: &str = "cubic-bezier(.2,.8,.2,1)";

const BLOCKS: [(&str, &str, &str); 44] = [
    (
        "aim",
        "@property --cd-x{syntax:\"<number>\";inherits:true;initial-value:50}@property --cd-y{syntax:\"<number>\";inherits:true;initial-value:50}@property --cd-on{syntax:\"<number>\";inherits:true;initial-value:0}",
        ".ot-cd-zone{position:absolute;inset:-6px;z-index:-1;display:grid;grid-template:repeat(5,1fr)/repeat(7,1fr);user-select:none}\
[data-cd-fx]{--cd-x:50;--cd-y:50;--cd-on:0;transition:--cd-x .7s OUT,--cd-y .7s OUT,--cd-on .5s ease-out,translate .3s ease-out,scale .3s ease-out,box-shadow .3s ease-out,opacity .3s ease-out}\
[data-cd-fx]:has(.ot-cd-go:focus-visible){--cd-on:1}\
@media(hover:hover){[data-cd-fx]:hover{--cd-on:1;transition:--cd-x 0s 9999s,--cd-y 0s 9999s,--cd-on .3s ease-out,translate .3s ease-out,scale .3s ease-out,box-shadow .3s ease-out}\
[data-cd-fx]:has(.ot-cd-zone>:hover){transition:--cd-x .24s ease-out,--cd-y .24s ease-out,--cd-on .3s ease-out,translate .3s ease-out,scale .3s ease-out,box-shadow .3s ease-out}\
[data-cd-fx]:has(.ot-cd-zone>:nth-child(7n+1):hover){--cd-x:4}[data-cd-fx]:has(.ot-cd-zone>:nth-child(7n+2):hover){--cd-x:19}[data-cd-fx]:has(.ot-cd-zone>:nth-child(7n+3):hover){--cd-x:35}\
[data-cd-fx]:has(.ot-cd-zone>:nth-child(7n+5):hover){--cd-x:65}[data-cd-fx]:has(.ot-cd-zone>:nth-child(7n+6):hover){--cd-x:81}[data-cd-fx]:has(.ot-cd-zone>:nth-child(7n):hover){--cd-x:96}\
[data-cd-fx]:has(.ot-cd-zone>:nth-child(-n+7):hover){--cd-y:6}[data-cd-fx]:has(.ot-cd-zone>:nth-child(n+8):nth-child(-n+14):hover){--cd-y:28}\
[data-cd-fx]:has(.ot-cd-zone>:nth-child(n+22):nth-child(-n+28):hover){--cd-y:72}[data-cd-fx]:has(.ot-cd-zone>:nth-child(n+29):hover){--cd-y:94}}",
    ),
    (
        "lean",
        "@media(hover:hover) and (prefers-reduced-motion:no-preference){[data-cd-fx~=tilt]:not([data-cd-skin],[class*=ot-cd-stack]):hover{box-shadow:0 1px 3px rgb(12 10 9/.1),calc((50 - var(--cd-x))*.4px) calc((50 - var(--cd-y))*.4px + 26px) 48px -18px rgb(12 10 9/.42)}}",
        "@media(hover:hover) and (prefers-reduced-motion:no-preference){[data-cd-fx~=tilt]{--cd-lean:.2deg}[data-cd-fx~=magnetic]{--cd-pull:.16px}\
[data-cd-fx]{transform:perspective(1000px) translate(calc((var(--cd-x) - 50)*var(--cd-pull,0px)),calc((var(--cd-y) - 50)*var(--cd-pull,0px))) rotateY(calc((var(--cd-x) - 50)*var(--cd-lean,0deg))) rotateX(calc((50 - var(--cd-y))*var(--cd-lean,0deg)))}\
[data-cd-fx~=tilt]{--cd-dx:calc((var(--cd-x) - 50)*1px);--cd-dy:calc((var(--cd-y) - 50)*1px)}\
[data-cd-fx~=tilt] .ot-cd-pic>:is(img,svg,video),[data-cd-fx~=tilt] .ot-cd-pic>.ot-cd-art{translate:calc(var(--cd-dx)*-.14) calc(var(--cd-dy)*-.14);scale:calc(1 + var(--cd-on)*.09)}\
[data-cd-fx~=tilt] :is(.ot-cd-tile,.ot-cd-far){translate:calc(var(--cd-dx)*.18) calc(var(--cd-dy)*.18)}\
[data-cd-fx~=tilt] :is(.ot-cd-lift,.ot-cd-over-title){display:inline-block;translate:calc(var(--cd-dx)*.2) calc(var(--cd-dy)*.13)}\
[data-cd-fx~=tilt] .ot-cd-text{translate:calc(var(--cd-dx)*.1) calc(var(--cd-dy)*.07)}\
[data-cd-fx~=tilt] .ot-cd-foot>*{translate:calc(var(--cd-dx)*.06) calc(var(--cd-dy)*.06)}}",
    ),
    (
        "glare",
        "",
        ".ot-cd-glare{position:absolute;inset:0;z-index:1;border-radius:inherit;pointer-events:none;opacity:var(--cd-on);background:radial-gradient(75% 75% at calc(var(--cd-x)*1%) calc(var(--cd-y)*1%),rgb(255 255 255/.6),rgb(255 255 255/.12) 42%,transparent 68%);mix-blend-mode:overlay}\
.ot-cd-glare::after{content:\"\";position:absolute;inset:0;border-radius:inherit;background:linear-gradient(calc(105deg + var(--cd-y)*.3deg),transparent calc(var(--cd-x)*.9% - 22%),rgb(255 255 255/.5) calc(var(--cd-x)*.9%),transparent calc(var(--cd-x)*.9% + 14%))}",
    ),
    (
        "spotlight",
        "",
        ".ot-cd-spot{position:absolute;inset:0;z-index:-1;border-radius:inherit;pointer-events:none;opacity:var(--cd-on);background:radial-gradient(20rem circle at calc(var(--cd-x)*1%) calc(var(--cd-y)*1%),color-mix(in oklab,var(--cd-h) 20%,transparent),transparent 70%)}",
    ),
    (
        "halo",
        "",
        ".ot-cd-halo{position:absolute;inset:-1px;z-index:3;border-radius:inherit;pointer-events:none;opacity:var(--cd-on)}\
.ot-cd-halo::before,.ot-cd-halo::after{content:\"\";position:absolute;inset:0;padding:1.5px;border-radius:inherit;background:radial-gradient(15rem circle at calc(var(--cd-x)*1%) calc(var(--cd-y)*1%),var(--cd-h),color-mix(in oklab,var(--cd-h) 30%,transparent) 45%,transparent 72%);RING}\
.ot-cd-halo::after{inset:-2px;padding:5px;filter:blur(7px);opacity:.75}",
    ),
    ("rim", "", ".ot-cd-rim{position:absolute;inset:-1px;z-index:3;padding:1.5px;border-radius:inherit;pointer-events:none;background:linear-gradient(130deg,color-mix(in oklab,var(--cd-h) 45%,#fff),var(--cd-h) 28%,color-mix(in oklab,var(--cd-h) 18%,transparent) 52%,color-mix(in oklab,var(--cd-h) 60%,#38bdf8) 78%,var(--cd-h));RING}"),
    (
        "draw",
        "@property --cd-turn{syntax:\"<angle>\";inherits:false;initial-value:0deg}",
        ".ot-cd-draw{position:absolute;inset:-1px;z-index:3;padding:2px;border-radius:inherit;pointer-events:none;background:conic-gradient(from -45deg,var(--cd-h) var(--cd-turn),transparent 0);transition:--cd-turn .7s cubic-bezier(.6,0,.2,1);RING}\
:is(:hover,:focus-within)>.ot-cd-draw{--cd-turn:360deg}@media(prefers-reduced-motion:reduce){.ot-cd-draw{transition:none}}",
    ),
    ("neon", "", "&{border:1px solid var(--cd-h);background:radial-gradient(120% 90% at 50% 0,color-mix(in oklab,var(--cd-h) 16%,var(--cd-p)),color-mix(in oklab,var(--cd-h) 4%,var(--cd-p)) 70%);color:var(--cd-m);box-shadow:0 0 0 1px color-mix(in oklab,var(--cd-h) 25%,transparent),0 0 34px -8px var(--cd-h),inset 0 0 26px -12px var(--cd-h)}& .ot-cd-name{text-shadow:0 0 .9em color-mix(in oklab,var(--cd-h) 55%,transparent)}"),
    ("aurora", "@keyframes ot-cd-aurora{50%{background-position:100% 60%,0 100%,70% 0,0 0}}", "&{border:1px solid color-mix(in oklab,var(--cd-h) 26%,var(--cd-line));background:radial-gradient(60% 70% at 15% 10%,color-mix(in oklab,var(--cd-h) 34%,transparent),transparent),radial-gradient(55% 65% at 90% 15%,rgb(56 189 248/.26),transparent),radial-gradient(70% 60% at 60% 100%,rgb(232 121 249/.24),transparent),linear-gradient(var(--cd-p),var(--cd-p));background-size:160% 160%,170% 170%,180% 180%,auto;color:var(--cd-m);box-shadow:inset 0 1px 0 rgb(255 255 255/.35),0 24px 48px -28px var(--cd-h)}@media(prefers-reduced-motion:no-preference){&{animation:ot-cd-aurora 14s ease-in-out infinite}}"),
    ("clay", "", "&{outline:1px solid transparent;outline-offset:-1px;background:color-mix(in oklab,var(--cd-h) 17%,var(--cd-p));color:var(--cd-m);box-shadow:inset 0 3px 5px color-mix(in oklab,var(--cd-p) 55%,rgb(255 255 255/.12)),inset 0 -8px 14px color-mix(in oklab,var(--cd-h) 22%,transparent),0 14px 26px -10px color-mix(in oklab,var(--cd-h) 45%,rgb(0 0 0/.25))}"),
    ("crystal", "", "&{border:1px solid color-mix(in oklab,var(--cd-h) 30%,transparent);background:linear-gradient(118deg,transparent 30%,rgb(255 255 255/.3) 31%,transparent 47%),linear-gradient(165deg,color-mix(in oklab,var(--cd-h) 5%,var(--cd-p)),color-mix(in oklab,var(--cd-h) 24%,var(--cd-p)));color:var(--cd-m);box-shadow:inset 0 1px 0 rgb(255 255 255/.6),inset 0 0 0 4px color-mix(in oklab,var(--cd-h) 6%,transparent),0 20px 36px -22px var(--cd-h)}"),
    ("holo", "", "&{border:1px solid transparent;background:linear-gradient(calc(115deg + (var(--cd-x,50) - 50)*1deg),rgb(103 232 249/.26),rgb(240 171 252/.3) 32%,rgb(252 211 77/.26) 55%,rgb(110 231 183/.28) 76%,rgb(129 140 248/.3)) padding-box,linear-gradient(var(--cd-p),var(--cd-p)) padding-box,linear-gradient(calc(115deg + (var(--cd-x,50) - 50)*2deg),#22d3ee,#818cf8,#e879f9,#fb7185,#fbbf24,#34d399) border-box;color:var(--cd-m);box-shadow:0 22px 44px -26px #818cf8}"),
    ("terminal", "", "&{border:1px solid color-mix(in oklab,var(--cd-h) 32%,#292524);background:repeating-linear-gradient(rgb(255 255 255/.018) 0 1px,transparent 1px 3px),#0c0a09;color:color-mix(in oklab,var(--cd-h) 38%,#fff);font-family:ui-monospace,SFMono-Regular,Menlo,monospace;box-shadow:0 26px 50px -28px #000}& .ot-cd-name::before{content:\"> \";opacity:.6}"),
    ("sketch", "", "&{border:2px solid var(--cd-m);border-radius:1.6rem .5rem 1.4rem .6rem/.6rem 1.4rem .5rem 1.6rem;background:var(--cd-p);color:var(--cd-m);box-shadow:5px 6px 0 -1px color-mix(in oklab,var(--cd-h) 55%,transparent)}"),
    ("metal", "", "&{outline:1px solid transparent;outline-offset:-1px;background:linear-gradient(172deg,#fafaf9,#d6d3d1 44%,#a8a29e 52%,#e7e5e4);color:#1c1917;box-shadow:inset 0 0 0 1px #a8a29e,inset 0 2px 0 1px rgb(255 255 255/.85),0 14px 28px -16px rgb(0 0 0/.55)}"),
    ("paper", "", "&{border:1px solid #e7dfcf;background:repeating-linear-gradient(transparent 0 1.7rem,rgb(120 90 40/.1) 1.7rem calc(1.7rem + 1px)),#fdf9ef;color:#292524;box-shadow:0 1px 1px rgb(68 48 20/.12),0 10px 18px -12px rgb(68 48 20/.4)}"),
    ("noise", "", "&{border:1px solid color-mix(in oklab,var(--cd-h) 22%,var(--cd-line));background:repeating-radial-gradient(circle at 17% 32%,rgb(120 113 108/.13) 0 .00085px,transparent 0 .0017px),linear-gradient(150deg,color-mix(in oklab,var(--cd-h) 22%,var(--cd-p)),color-mix(in oklab,var(--cd-h) 5%,var(--cd-p)));color:var(--cd-m)}"),
    ("grid", "", ".ot-cd-grid{position:absolute;inset:0;z-index:-1;border-radius:inherit;pointer-events:none;background:linear-gradient(var(--cd-line) 1px,transparent 1px) 0 -1px/100% 1.75rem,linear-gradient(90deg,var(--cd-line) 1px,transparent 1px) -1px 0/1.75rem 100%;mask:radial-gradient(90% 85% at 85% 0,#000,transparent 75%)}"),
    ("dots", "", ".ot-cd-dots{position:absolute;inset:0;z-index:-1;border-radius:inherit;pointer-events:none;background:radial-gradient(circle,var(--cd-line) 1.2px,transparent 1.6px) 0 0/1rem 1rem;mask:radial-gradient(90% 85% at 85% 0,#000,transparent 75%)}"),
    ("stack", "", ".ot-cd-stack{transform-style:preserve-3d}.ot-cd-stack::before,.ot-cd-stack::after{content:\"\";position:absolute;inset:-1px;border:1px solid var(--cd-line);border-radius:inherit;background:var(--cd-p);box-shadow:0 10px 22px -16px rgb(0 0 0/.5);transform-origin:50% 100%;transition:transform .5s SPRING}\
.ot-cd-stack::before{transform:translateZ(-1px) translateY(7px) rotate(1.6deg) scale(.985)}.ot-cd-stack::after{transform:translateZ(-2px) translateY(13px) rotate(-2.2deg) scale(.965)}\
.ot-cd-stack:is(:hover,:focus-within)::before{transform:translateZ(-1px) translate(10px,5px) rotate(5deg) scale(.985)}.ot-cd-stack:is(:hover,:focus-within)::after{transform:translateZ(-2px) translate(-10px,7px) rotate(-6deg) scale(.965)}\
@media(prefers-reduced-motion:reduce){.ot-cd-stack::before,.ot-cd-stack::after{transition:none}}"),
    ("shape", "", ".ot-cd-cut{position:absolute;inset:0;z-index:-1;pointer-events:none;filter:drop-shadow(0 1px 1px rgb(28 25 23/.06)) drop-shadow(0 14px 18px rgb(28 25 23/.1))}.ot-cd-cut>i{position:absolute;inset:0}.ot-cd-cut>:first-child{--i:0px;background:var(--cd-line)}.ot-cd-cut>:last-child{--i:1px}\
@supports not (clip-path:shape(from 0 0,line to 1px 1px)){.ot-cd-cut>i{border-radius:var(--cd-c)}.ot-cd-cut>:last-child{inset:1px}}"),
    ("turn", "", ".ot-cd-shell{perspective:1400px}.ot-cd-turn{display:grid;height:100%;transform-style:preserve-3d;pointer-events:none;transition:transform .8s SPRING}.ot-cd-turn>*{grid-area:1/1;min-width:0;backface-visibility:hidden;transition:visibility 0s .26s}\
.ot-cd-turn>:last-child{transform:rotateY(180deg);visibility:hidden}.ot-cd-turn :is(a,button,input,select,textarea,label,summary,[tabindex],[popover]){pointer-events:auto}\
.ot-cd-shell:has(>.ot-cd-do>:checked)>.ot-cd-turn,.ot-cd-shell[data-cd-flip=hover]:is(:hover,:focus-within)>.ot-cd-turn{transform:rotateY(180deg)}\
.ot-cd-shell:has(>.ot-cd-do>:checked)>.ot-cd-turn>:first-child,.ot-cd-shell[data-cd-flip=hover]:is(:hover,:focus-within)>.ot-cd-turn>:first-child{visibility:hidden}\
.ot-cd-shell:has(>.ot-cd-do>:checked)>.ot-cd-turn>:last-child,.ot-cd-shell[data-cd-flip=hover]:is(:hover,:focus-within)>.ot-cd-turn>:last-child{visibility:visible}\
.ot-cd-shell[data-cd-flip=hover]>.ot-cd-turn{pointer-events:auto}.ot-cd-shell>.ot-cd-do svg{transition:rotate .8s SPRING}.ot-cd-shell>.ot-cd-do:has(:checked) svg{rotate:180deg}\
@media(prefers-reduced-motion:reduce){.ot-cd-turn,.ot-cd-turn>*,.ot-cd-shell>.ot-cd-do svg{transition:none}}"),
    ("more", "", ".ot-cd-more{display:grid;grid-template-rows:0fr;opacity:0;transition:grid-template-rows .5s OUT,opacity .35s ease-out}.ot-cd-more>*{min-height:0;overflow:hidden;visibility:hidden;transition:visibility 0s .5s}\
.ot-cd-opens:has(>.ot-cd-do>:checked)>.ot-cd-more,.ot-cd-opens:has(>.ot-cd-top .ot-cd-shut>:checked)>.ot-cd-more{grid-template-rows:1fr;opacity:1}\
.ot-cd-opens:has(>.ot-cd-do>:checked)>.ot-cd-more>*,.ot-cd-opens:has(>.ot-cd-top .ot-cd-shut>:checked)>.ot-cd-more>*{visibility:visible;transition:visibility 0s}\
.ot-cd-do>:checked~.ot-cd-less,.ot-cd-do>input:not(:checked)~.ot-cd-open{display:inline}.ot-cd-open,.ot-cd-less{display:none}\
:is(.ot-cd-do,.ot-cd-shut)>svg,:is(.ot-cd-do,.ot-cd-shut)>span>svg{transition:rotate .45s SPRING}.ot-cd-do>:checked~[data-turns] svg,.ot-cd-shut>:checked~[data-turns] svg{rotate:180deg}\
@media(prefers-reduced-motion:reduce){.ot-cd-more,.ot-cd-more>*{transition:none}}"),
    ("heart", "@keyframes ot-cd-beat{from{scale:.4}55%{scale:1.3}}@keyframes ot-cd-burst{from{scale:.2;opacity:1}to{scale:1;opacity:0}}", ".ot-cd-heart svg{fill:rgb(0 0 0/.32);stroke:#fff;transition:fill .2s,stroke .2s}.ot-cd-heart[data-flat] svg{fill:transparent;stroke:currentColor}.ot-cd-heart>:checked~span svg{fill:#f43f5e;stroke:#f43f5e}.ot-cd-heart[data-cd-kind=save]>:checked~span svg{fill:#f59e0b;stroke:#f59e0b}.ot-cd-heart .ot-cd-plus{display:none}.ot-cd-heart>:checked~.ot-cd-plus{display:inline}.ot-cd-heart>:checked~.ot-cd-was{display:none}\
.ot-cd-heart>span:first-of-type{position:relative;display:grid;place-items:center}.ot-cd-heart>span:first-of-type::after{content:\"\";position:absolute;width:4px;height:4px;border-radius:9px;opacity:0;box-shadow:0 -20px #f43f5e,14px -14px #f59e0b,20px 0 #38bdf8,14px 14px #a78bfa,0 20px #f43f5e,-14px 14px #34d399,-20px 0 #f59e0b,-14px -14px #e879f9}\
@media(prefers-reduced-motion:no-preference){.ot-cd-heart{transition:scale .2s OUT}.ot-cd-heart:hover{scale:1.1}.ot-cd-heart:active{scale:.9}.ot-cd-heart>:checked~span svg{animation:ot-cd-beat .5s SPRING}.ot-cd-heart>:checked~span:first-of-type::after{animation:ot-cd-burst .6s ease-out}}"),
    ("pick", ".ot-cd-do>:checked~.ot-cd-tick{border-color:var(--cd-h);background:color-mix(in oklab,var(--cd-h) 78%,#000)}", ".ot-cd-tick{transition:background-color .2s,border-color .2s}.ot-cd-tick path{stroke-dasharray:16;stroke-dashoffset:16;transition:stroke-dashoffset .3s .05s cubic-bezier(.6,0,.3,1)}.ot-cd-do>:checked~.ot-cd-tick path{stroke-dashoffset:0}\
.ot-cd-picks{outline:2px solid transparent;outline-offset:-1px;transition-property:outline-color,box-shadow,translate,scale}.ot-cd-picks:has(>.ot-cd-do>:checked){outline-color:var(--cd-h)}.ot-cd-picks::after{content:\"\";position:absolute;inset:0;z-index:-1;border-radius:inherit;background:var(--cd-h);opacity:0;transition:opacity .25s;pointer-events:none}.ot-cd-picks:has(>.ot-cd-do>:checked)::after{opacity:.07}\
@media(prefers-reduced-motion:reduce){.ot-cd-tick path{transition:none}}"),
    ("gone", "@keyframes ot-cd-out{40%{opacity:0;scale:.94;translate:0 0;filter:blur(3px)}99%{height:0;min-height:0;margin-block:0;padding-block:0;border-width:0;opacity:0}to{height:0;min-height:0;margin-block:0;padding-block:0;border-width:0;opacity:0;display:none}}@keyframes ot-cd-told{to{opacity:.01}}", ".ot-cd-goes{interpolate-size:allow-keywords}.ot-cd-goes:has(>.ot-cd-do[data-cd-kind=gone]>:checked){overflow:hidden;pointer-events:none;animation:ot-cd-out .42s ease-in forwards}.ot-cd-do>:checked~[data-gone]{animation:ot-cd-told .4s linear}\
@media(prefers-reduced-motion:reduce){.ot-cd-goes:has(>.ot-cd-do[data-cd-kind=gone]>:checked){animation-duration:1ms}}"),
    ("undo", ".ot-cd-sorry{display:none}.ot-cd-does:has(>.ot-cd-do[data-cd-kind=gone]>:checked)>:not(.ot-cd-do,.ot-cd-sorry,style){display:none}.ot-cd-does:has(>.ot-cd-do[data-cd-kind=gone]>:checked)>.ot-cd-sorry{display:flex}.ot-cd-do[data-cd-kind=gone]:has(:checked){position:static;order:9;width:auto;height:auto;margin:.55rem .75rem;padding:.35rem .8rem;border-radius:.6rem;background:var(--cd-wash);opacity:1;color:inherit;font-size:.875rem;font-weight:600}.ot-cd-do[data-cd-kind=gone]:has(:checked)>span{display:none}.ot-cd-do[data-cd-kind=gone]:has(:checked)::after{content:attr(data-undo)}.ot-cd-does:has(>.ot-cd-do[data-cd-kind=gone]>:checked){flex-direction:row;align-items:center;justify-content:space-between}", "@media(prefers-reduced-motion:no-preference){.ot-cd-sorry{transition:opacity .3s,translate .3s OUT;@starting-style{opacity:0;translate:0 .5rem}}}"),
    ("load", "@keyframes ot-cd-wait{to{background-position:-150% 0}}", ".ot-cd-load .ot-cd-bone{border-radius:.4em;color:transparent!important;background:linear-gradient(100deg,transparent 35%,color-mix(in oklab,var(--cd-p) 60%,transparent) 50%,transparent 65%) 150% 0/250% 100% no-repeat,var(--cd-line);-webkit-box-decoration-break:clone;box-decoration-break:clone;user-select:none}.ot-cd-load .ot-cd-bone *{visibility:hidden}\
@media(prefers-reduced-motion:no-preference){.ot-cd-load .ot-cd-bone{animation:ot-cd-wait 1.5s ease-in-out infinite}}"),
    ("snap", "@keyframes ot-cd-pill{from{left:.4rem}to{left:calc(100% - 1.4rem)}}", ".ot-cd-track{display:flex;height:100%;overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:x mandatory;scrollbar-width:none}.ot-cd-track>*{flex:none;width:100%;height:100%;scroll-snap-align:center;scroll-snap-stop:always}\
.ot-cd-pips{position:absolute;bottom:.6rem;left:50%;z-index:2;display:flex;gap:.375rem;padding:.4rem .8rem;border-radius:9rem;background:rgb(0 0 0/.34);translate:-50% 0;pointer-events:none;backdrop-filter:blur(6px)}.ot-cd-pips>i{width:.375rem;height:.375rem;border-radius:9rem;background:rgb(255 255 255/.6)}.ot-cd-pips>b{display:none;position:absolute;top:.4rem;width:1rem;height:.375rem;border-radius:9rem;background:#fff}\
.ot-cd-track::scroll-button(*){position:absolute;top:calc(50% - 1.0625rem);z-index:3;width:2.125rem;height:2.125rem;padding:0 0 .2rem;border:0;border-radius:50%;background:rgb(255 255 255/.94);color:#1c1917;font:500 1.5rem/1 ui-sans-serif,system-ui,sans-serif;box-shadow:0 2px 10px rgb(0 0 0/.28);cursor:pointer;opacity:0;transition:opacity .2s,scale .2s}\
.ot-cd-track::scroll-button(left){content:\"\\2039\" / \"Previous picture\";left:.6rem}.ot-cd-track::scroll-button(right){content:\"\\203A\" / \"Next picture\";right:.6rem}.ot-cd:is(:hover,:focus-within) .ot-cd-track::scroll-button(*),.ot-cd-track::scroll-button(*):focus-visible{opacity:1}.ot-cd-track::scroll-button(*):hover{scale:1.08}.ot-cd-track::scroll-button(*):focus-visible{outline:2px solid #fff;outline-offset:2px}.ot-cd .ot-cd-track::scroll-button(*):disabled{opacity:0;pointer-events:none}\
@media(prefers-reduced-motion:no-preference){.ot-cd-track{scroll-behavior:smooth}}\
@supports(animation-timeline:scroll()){.ot-cd-pics{timeline-scope:--ot-cd-t}.ot-cd-track{scroll-timeline:--ot-cd-t x}.ot-cd-pips>b{display:block;animation:ot-cd-pill linear both;animation-timeline:--ot-cd-t}}"),
    ("parallax", "@keyframes ot-cd-drift{from{translate:0 -7%}to{translate:0 7%}}", "@supports(animation-timeline:view()){@media(prefers-reduced-motion:no-preference){.ot-cd-drift>:is(img,video){scale:1.16;animation:ot-cd-drift linear both;animation-timeline:view()}}}"),
    ("swipe", ".ot-cd-hidden>*{height:100%}",".ot-cd-swipe{display:flex;overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:x mandatory;scrollbar-width:none}.ot-cd-swipe>*{flex:none;scroll-snap-align:end}.ot-cd-swipe>:first-child{width:100%;scroll-snap-align:start}.ot-cd-hidden{display:flex;align-items:stretch;gap:.5rem;padding-left:.5rem}"),
    ("sheet", "", ".ot-cd-opened{anchor-name:--ot-cd;anchor-scope:--ot-cd}.ot-cd-sheet{position:fixed;margin:auto;inset:0;width:min(42rem,calc(100vw - 2rem));height:max-content;max-height:calc(100dvh - 2rem);overflow:auto;opacity:0;scale:.94}.ot-cd-sheet:popover-open{opacity:1;scale:1}.ot-cd-sheet::backdrop{background:rgb(12 10 9/0)}.ot-cd-sheet:popover-open::backdrop{background:rgb(12 10 9/.55)}\
@supports(anchor-scope:all){.ot-cd-sheet{position-anchor:--ot-cd}}\
@media(prefers-reduced-motion:no-preference){.ot-cd-sheet{transform-origin:50% 60%;transition:opacity .25s ease-out,scale .45s SPRING,translate .45s OUT,overlay .3s allow-discrete,display .3s allow-discrete;translate:0 2.5rem}.ot-cd-sheet:popover-open{translate:0 0}.ot-cd-sheet::backdrop{transition:background-color .3s,overlay .3s allow-discrete,display .3s allow-discrete}@starting-style{.ot-cd-sheet:popover-open{opacity:0;scale:.86;translate:0 2.5rem}.ot-cd-sheet:popover-open::backdrop{background:rgb(12 10 9/0)}}}"),
    ("enter", "@keyframes ot-cd-rise{from{opacity:0;translate:0 1.75rem}}@keyframes ot-cd-fade{from{opacity:0}}@keyframes ot-cd-blur{from{opacity:0;filter:blur(14px)}}@keyframes ot-cd-scale{from{opacity:0;scale:.88}}@keyframes ot-cd-slide{from{opacity:0;translate:-2rem 0}}", "@media(prefers-reduced-motion:no-preference){[data-cd-enter]{animation:ot-cd-rise .7s OUT backwards}[data-cd-enter=fade]{animation-name:ot-cd-fade}[data-cd-enter=blur]{animation-name:ot-cd-blur}[data-cd-enter=scale]{animation-name:ot-cd-scale}[data-cd-enter=slide]{animation-name:ot-cd-slide}\
@supports(animation-timeline:view()){[data-cd-view]{animation-timeline:view();animation-duration:auto;animation-range:entry 5% entry 75%}}}"),
    ("flash", "@keyframes ot-cd-flash{from{opacity:.32}}", ".ot-cd-flash{position:absolute;inset:0;z-index:2;border-radius:inherit;background:var(--cd-h);opacity:0;pointer-events:none}@media(prefers-reduced-motion:no-preference){.ot-cd-flash{animation:ot-cd-flash 1s ease-out}}"),
    ("compare", "", ".ot-cd-pair{position:relative;height:100%;touch-action:pan-y}.ot-cd-pair>img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}.ot-cd-pair>img+img{clip-path:inset(0 0 0 calc(var(--cd-cut)*1%))}.ot-cd-pair>input{position:absolute;inset:0;z-index:2;width:100%;height:100%;margin:0;opacity:0;cursor:ew-resize}.ot-cd-knob{position:absolute;inset:0 auto 0 calc(var(--cd-cut)*1%);width:2px;margin-left:-1px;background:#fff;box-shadow:0 0 8px rgb(0 0 0/.4);pointer-events:none}.ot-cd-knob>span{position:absolute;top:50%;left:50%;display:grid;place-items:center;width:2.5rem;height:2.5rem;border-radius:50%;background:#fff;color:#1c1917;box-shadow:0 4px 16px rgb(0 0 0/.3);translate:-50% -50%}.ot-cd-pair>input:focus-visible~.ot-cd-knob>span{outline:2px solid var(--cd-h);outline-offset:3px}.ot-cd-pair>small{position:absolute;bottom:.7rem;z-index:1;padding:.2rem .6rem;border-radius:9rem;background:rgb(0 0 0/.6);color:#fff;font-size:.75rem;font-weight:600;pointer-events:none}.ot-cd-pair>small:first-of-type{left:.7rem}.ot-cd-pair>small:last-of-type{right:.7rem}"),
    ("set", "", ".ot-cd-list{display:grid;margin:0;padding:0;list-style:none}.ot-cd-list>li{min-width:0}.ot-cd-list>li>:not(.ot-cd-grip){height:100%}.ot-cd-list:is([data-cd-set=grid],[data-cd-set=bento],[data-cd-set=rail],[data-cd-set=list],[data-cd-set=marquee]){gap:var(--cd-gap)}.ot-cd-list[data-cd-set=grid]{grid-template-columns:repeat(auto-fit,minmax(min(100%,max(var(--cd-min),calc((100% - (var(--cd-cols,99) - 1)*var(--cd-gap))/var(--cd-cols,99)))),1fr))}"),
    ("dim", "", "@media(hover:hover){.ot-cd-dim>li{transition:opacity .3s ease-out,filter .3s ease-out,scale .4s OUT}.ot-cd-dim:has(>li:is(:hover,:focus-within))>li:not(:hover,:focus-within,.ot-cd-under){opacity:.5;filter:saturate(.55);scale:.985}}"),
    ("glide", "", ".ot-cd-glide{position:relative;isolation:isolate;anchor-scope:--ot-cd-near}.ot-cd-glide>li:is(:hover,:focus-within)>:first-child{anchor-name:--ot-cd-near}.ot-cd-under{position:absolute;z-index:-1;border-radius:1.6rem;background:color-mix(in oklab,var(--cd-h) 18%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--cd-h) 28%,transparent);opacity:0;pointer-events:none}\
@supports(anchor-scope:--a){.ot-cd-glide:has(>li:is(:hover,:focus-within))>.ot-cd-under{position-anchor:--ot-cd-near;top:calc(anchor(top) - .5rem);left:calc(anchor(left) - .5rem);right:calc(anchor(right) - .5rem);bottom:calc(anchor(bottom) - .5rem);opacity:1}\
.ot-cd-under{transition:top 0s 1s allow-discrete,left 0s 1s allow-discrete,right 0s 1s allow-discrete,bottom 0s 1s allow-discrete,opacity .3s}\
.ot-cd-glide:has(>li:is(:hover,:focus-within))>.ot-cd-under{transition:top .4s OUT,left .4s OUT,right .4s OUT,bottom .4s OUT,opacity .2s}}@media(prefers-reduced-motion:reduce){.ot-cd-glide>.ot-cd-under{transition:opacity .2s!important}}"),
    ("bento", ".ot-cd-list[data-cd-set=bento]>li>.ot-cd>.ot-cd-pic.relative{flex:1 1 7rem;min-height:7rem;aspect-ratio:auto}.ot-cd-list[data-cd-set=bento]>li>.ot-cd>.ot-cd-pic.relative+.ot-cd-main{flex:none}.ot-cd-list[data-cd-set=bento]>li>.ot-cd>.ot-cd-pic>:is(img,.ot-cd-art){position:absolute;inset:0;width:100%;height:100%;aspect-ratio:auto}.ot-cd-list[data-cd-set=bento]>li>.ot-cd{min-height:0;aspect-ratio:auto}", ".ot-cd-list[data-cd-set=bento]{grid-auto-flow:dense;grid-auto-rows:minmax(var(--cd-row,12rem),auto);grid-template-columns:minmax(0,1fr)}\
@container ot-cd (min-width:34rem){.ot-cd-list[data-cd-set=bento]{grid-template-columns:repeat(2,minmax(0,1fr))}.ot-cd-list>li:has(>:is([data-cd-span=\"2\"],[data-cd-span=\"3\"],[data-cd-span=\"4\"])){grid-column:span 2}.ot-cd-list>li:has(>[data-cd-rows=\"2\"]){grid-row:span 2}.ot-cd-list>li:has(>[data-cd-rows=\"3\"]){grid-row:span 3}}\
@container ot-cd (min-width:50rem){.ot-cd-list[data-cd-set=bento]{grid-template-columns:repeat(var(--cd-cols,4),minmax(0,1fr))}.ot-cd-list>li:has(>[data-cd-span=\"3\"]){grid-column:span 3}.ot-cd-list>li:has(>[data-cd-span=\"4\"]){grid-column:1/-1}}"),
    ("masonry", "", ".ot-cd-list[data-cd-set=masonry]{display:block;columns:var(--cd-min);column-gap:var(--cd-gap)}.ot-cd-list[data-cd-set=masonry]>li{break-inside:avoid;padding-bottom:var(--cd-gap)}"),
    ("rail", "@keyframes ot-cd-shade{from{--cd-l:0px;--cd-e:2.5rem}8%,92%{--cd-l:2.5rem;--cd-e:2.5rem}to{--cd-l:2.5rem;--cd-e:0px}}@keyframes ot-cd-far{from{scale:0 1}}@property --cd-l{syntax:\"<length>\";inherits:false;initial-value:0px}@property --cd-e{syntax:\"<length>\";inherits:false;initial-value:0px}", ".ot-cd-list:is([data-cd-set=rail],[data-cd-set=coverflow]){display:flex;overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:x mandatory;scrollbar-width:none;margin:-1.25rem;padding:1.25rem;scroll-padding-inline:1.25rem}.ot-cd-list[data-cd-set=rail]>li{flex:none;width:min(84%,var(--cd-min));scroll-snap-align:start}\
.ot-cd-list:is([data-cd-set=rail],[data-cd-set=coverflow])::scroll-button(*){position:absolute;top:calc(50% - 1.25rem);z-index:5;width:2.5rem;height:2.5rem;padding:0 0 .25rem;border:1px solid var(--cd-line);border-radius:50%;background:var(--cd-p);color:var(--cd-m);font:500 1.6rem/1 ui-sans-serif,system-ui,sans-serif;box-shadow:0 6px 20px -6px rgb(0 0 0/.4);cursor:pointer;transition:opacity .2s,scale .2s}\
.ot-cd-list::scroll-button(left){content:\"\\2039\" / \"Back\";left:-.5rem}.ot-cd-list::scroll-button(right){content:\"\\203A\" / \"Forward\";right:-.5rem}.ot-cd-list::scroll-button(*):hover{scale:1.08}.ot-cd-list::scroll-button(*):focus-visible{outline:2px solid var(--cd-h);outline-offset:2px}.ot-cd-list::scroll-button(*):disabled{opacity:0;pointer-events:none}\
.ot-cd-far-bar{display:none;height:.1875rem;margin-top:1rem;border-radius:9rem;overflow:hidden;background:var(--cd-line)}.ot-cd-far-bar>i{display:block;height:100%;border-radius:inherit;background:var(--cd-h);transform-origin:0 50%}\
@media(prefers-reduced-motion:no-preference){.ot-cd-list:is([data-cd-set=rail],[data-cd-set=coverflow]){scroll-behavior:smooth}}\
@supports(animation-timeline:scroll()){.ot-cd-rails{timeline-scope:--ot-cd-r}.ot-cd-list:is([data-cd-set=rail],[data-cd-set=coverflow]){scroll-timeline:--ot-cd-r x}.ot-cd-list[data-cd-set=rail]{mask:linear-gradient(90deg,transparent,#000 var(--cd-l),#000 calc(100% - var(--cd-e)),transparent);animation:ot-cd-shade linear both;animation-timeline:--ot-cd-r}.ot-cd-far-bar{display:block}.ot-cd-far-bar>i{animation:ot-cd-far linear both;animation-timeline:--ot-cd-r}}"),
    ("coverflow", "@keyframes ot-cd-flow{from{transform:perspective(900px) rotateY(48deg) scale(.8);z-index:0}50%{transform:perspective(900px) rotateY(0) scale(1.04);z-index:9}to{transform:perspective(900px) rotateY(-48deg) scale(.8);z-index:0}}", ".ot-cd-list[data-cd-set=coverflow]{gap:0;padding-inline:calc(50% - min(37%,var(--cd-min)/2));scroll-padding-inline:0}.ot-cd-list[data-cd-set=coverflow]>li{flex:none;position:relative;width:min(74%,var(--cd-min));padding-inline:.5rem;scroll-snap-align:center}\
@supports(animation-timeline:view(inline)){@media(prefers-reduced-motion:no-preference){.ot-cd-list[data-cd-set=coverflow]>li>*{animation:ot-cd-flow linear both;animation-timeline:view(x)}}}"),
    ("panels", "@property --cd-open{syntax:\"<number>\";inherits:true;initial-value:0}.ot-cd-list[data-cd-set=panels]>li>.ot-cd{width:100%;min-height:0;aspect-ratio:auto}.ot-cd-list[data-cd-set=panels]>li>.ot-cd>.ot-cd-main{background:none}.ot-cd-list[data-cd-set=panels] .ot-cd-pic::after{content:\"\";position:absolute;inset:0;background:linear-gradient(to top,rgb(0 0 0/.88),rgb(0 0 0/.55) 34%,transparent 72%);pointer-events:none}", ".ot-cd-list[data-cd-set=panels]{display:flex;flex-direction:column;gap:.625rem;height:max(var(--cd-tall,24rem),calc(var(--cd-count)*3.75rem + 13rem))}.ot-cd-list[data-cd-set=panels]>li{position:relative;flex:1 1 0;min-height:0;overflow:hidden;border-radius:1.5rem;--cd-open:0;flex-grow:calc(1 + var(--cd-open)*6);transition:--cd-open 0s 9999s}\
.ot-cd-list[data-cd-set=panels]>li>.ot-cd{border-radius:inherit}.ot-cd-list[data-cd-set=panels]>li[data-on]{--cd-open:1}.ot-cd-list[data-cd-set=panels]:has(>li:is(:hover,:focus-within))>li{--cd-open:0;transition:--cd-open .7s OUT}.ot-cd-list[data-cd-set=panels]:has(>li:is(:hover,:focus-within))>li:is(:hover,:focus-within){--cd-open:1}.ot-cd-list[data-cd-set=panels]:has(>li:hover)>li:focus-within:not(:hover){--cd-open:0}\
.ot-cd-list[data-cd-set=panels] .ot-cd-body{opacity:calc(var(--cd-open)*2 - 1)}.ot-cd-list[data-cd-set=panels]>li[data-cd-name]::after{content:attr(data-cd-name) / \"\";position:absolute;bottom:.6rem;left:1.25rem;line-height:1.25;z-index:3;color:#fff;font-weight:600;white-space:nowrap;text-shadow:0 1px 10px rgb(0 0 0/.8);opacity:calc(1 - var(--cd-open)*3);pointer-events:none}\
.ot-cd-list[data-cd-set=panels]>li:focus-visible{outline:3px solid var(--cd-h);outline-offset:3px}\
@container ot-cd (min-width:36rem){.ot-cd-list[data-cd-set=panels]{flex-direction:row;height:var(--cd-tall,24rem)}.ot-cd-list[data-cd-set=panels] .ot-cd-main{width:min(26rem,calc(100cqw - (var(--cd-count) - 1)*4.4rem))}.ot-cd-list[data-cd-set=panels]>li[data-cd-name]::after{left:50%;bottom:1.25rem;writing-mode:vertical-rl;rotate:180deg;translate:-50%}}\
@media(prefers-reduced-motion:reduce){.ot-cd-list[data-cd-set=panels]>li{transition:none!important}}"),
    ("pile", "@keyframes ot-cd-press{to{scale:.92;filter:brightness(.93)}}", ".ot-cd-list[data-cd-set=pile]{gap:1.5rem}.ot-cd-list[data-cd-set=pile]>li{position:sticky;top:calc(var(--cd-pin,1rem) + var(--cd-k,0)*.75rem)}@supports(animation-timeline:view()){@media(prefers-reduced-motion:no-preference){.ot-cd-list[data-cd-set=pile]>li:not(:last-of-type)>*{transform-origin:50% 0;animation:ot-cd-press linear both;animation-timeline:view();animation-range:exit-crossing 0% exit-crossing 100%}}}"),
];

pub fn sheet(names: &[&str]) -> String {
    let mut outside = String::new();
    let mut inside = String::new();
    for (name, keys, css) in BLOCKS.iter().filter(|(name, ..)| names.contains(name)) {
        outside.push_str(keys);
        if css.starts_with('&') {
            inside.push_str(&css.replace('&', &format!("[data-cd-skin={name}]")));
        } else {
            inside.push_str(css);
        }
    }
    let text = if inside.is_empty() { outside } else { format!("{outside}@layer components{{{inside}}}") };
    text.replace("SPRING", SPRING).replace("RING", RING).replace(" OUT", &format!(" {OUT}"))
}

pub fn hues(color: Color) -> String {
    let name = hue(color);
    format!("@layer components{{[data-cd-hue={name}]{{--cd-h:{}}}}}", hex(name))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Round,
    Square,
    Scoop,
    Fold,
    Notch,
}

pub const PLAIN: [Edge; 4] = [Edge::Round; 4];

fn at(corner: usize, u: &str, v: &str) -> String {
    let far = |side: &str| format!("calc(100% - ({side}))");
    match corner {
        0 => format!("{v} {u}"),
        1 => format!("{} {v}", far(u)),
        2 => format!("{} {}", far(v), far(u)),
        _ => format!("{u} {}", far(v)),
    }
}

pub fn outline(edges: [Edge; 4]) -> String {
    let i = "var(--i)";
    let mut steps: Vec<String> = Vec::new();
    for (corner, edge) in edges.into_iter().enumerate() {
        let mut line = |u: &str, v: &str| steps.push(format!("line to {}", at(corner, u, v)));
        let arc = |u: &str, v: &str, r: &str, way: &str| format!("arc to {} of max(0px,{r}) {way}", at(corner, u, v));
        match edge {
            Edge::Square => line(i, i),
            Edge::Round => {
                line("var(--cd-c)", i);
                steps.push(arc(i, "var(--cd-c)", "var(--cd-c) - var(--i)", "cw"));
            }
            Edge::Scoop => {
                let far = "calc(var(--cd-o) + var(--i))";
                line(far, i);
                steps.push(arc(i, far, "var(--cd-o) + var(--i)", "ccw"));
            }
            Edge::Fold => {
                let far = "calc(var(--cd-f) + var(--i)*.414)";
                line(far, i);
                line(i, far);
            }
            Edge::Notch => {
                let (deep, wide, inner) = ("calc(var(--cd-s) + var(--i))", "calc(var(--cd-s) + var(--cd-r))", "calc(var(--cd-s) - var(--cd-q))");
                line(wide, i);
                steps.push(arc(deep, "var(--cd-r)", "var(--cd-r) - var(--i)", "cw"));
                steps.push(format!("line to {}", at(corner, deep, inner)));
                steps.push(arc(inner, deep, "var(--cd-q) + var(--i)", "ccw"));
                steps.push(format!("line to {}", at(corner, "var(--cd-r)", deep)));
                steps.push(arc(i, wide, "var(--cd-r) - var(--i)", "cw"));
            }
        }
    }
    let first = steps.remove(0);
    format!("shape(from {},{},close)", first.trim_start_matches("line to "), steps.join(","))
}

pub fn cut(target: &str, edges: [Edge; 4]) -> String {
    format!("@layer components{{{target}{{clip-path:{}}}}}", outline(edges))
}

pub fn lined(body: usize) -> String {
    let all = body + 2;
    let last = all + 1;
    let foot = body + 1;
    format!(
        ".ot-cd-list[data-cd-lined]{{row-gap:0;margin-bottom:calc(var(--cd-gap)*-1)}}\
.ot-cd-list[data-cd-lined]>li:not(.ot-cd-under){{display:grid;grid-row:span {all};grid-template-rows:subgrid;grid-template-columns:minmax(0,1fr);padding-bottom:var(--cd-gap)}}\
.ot-cd-list[data-cd-lined]>li>.ot-cd{{display:grid;grid-row:1/-1;grid-template-rows:subgrid;grid-template-columns:minmax(0,1fr)}}\
.ot-cd-list[data-cd-lined]>li>.ot-cd>.ot-cd-pic{{grid-row:1}}\
.ot-cd-list[data-cd-lined]>li>.ot-cd>.ot-cd-main{{display:grid;grid-row:2/{last};grid-template-rows:subgrid;grid-template-columns:minmax(0,1fr)}}\
.ot-cd-list[data-cd-lined]>li>.ot-cd>.ot-cd-main>.ot-cd-body{{display:grid;grid-row:1/{foot};grid-template-rows:subgrid;grid-template-columns:minmax(0,1fr);row-gap:0;align-content:start}}\
.ot-cd-list[data-cd-lined]>li>.ot-cd>.ot-cd-main>.ot-cd-foot{{grid-row:{foot}}}\
.ot-cd-list[data-cd-lined] .ot-cd-body>*{{grid-column:1;align-self:start}}.ot-cd-list[data-cd-lined] .ot-cd-body>.ot-cd-head{{grid-row:1}}.ot-cd-list[data-cd-lined] .ot-cd-body>.ot-cd-text{{grid-row:2}}.ot-cd-list[data-cd-lined] .ot-cd-body>.ot-cd-ends{{grid-row:{body};align-self:end}}\
.ot-cd-list[data-cd-lined] .ot-cd-body:not(:has(>.ot-cd-text))::after{{content:\"\";grid-row:2;grid-column:1}}\
.ot-cd-list[data-cd-lined] .ot-cd-body>*+*{{margin-top:1rem}}\
.ot-cd-list[data-cd-lined]:has(>li>.ot-cd>.ot-cd-pic)>li>.ot-cd:not(:has(>.ot-cd-pic))>.ot-cd-main{{display:flex;grid-row:1/{last}}}.ot-cd-list[data-cd-lined]:has(>li>.ot-cd>.ot-cd-pic)>li>.ot-cd:not(:has(>.ot-cd-pic))>.ot-cd-main>.ot-cd-body{{display:flex}}\
@supports not (grid-template-rows:subgrid){{.ot-cd-list[data-cd-lined]{{row-gap:var(--cd-gap);margin-bottom:0}}.ot-cd-list[data-cd-lined]>li{{display:block;padding-bottom:0}}.ot-cd-list[data-cd-lined]>li>.ot-cd{{display:flex}}.ot-cd-list[data-cd-lined]>li>.ot-cd>.ot-cd-main,.ot-cd-list[data-cd-lined]>li>.ot-cd>.ot-cd-main>.ot-cd-body{{display:flex}}}}"
    )
}

pub fn stagger(count: usize) -> String {
    let late: String = (2..=count.min(24)).map(|at| format!(".ot-cd-wave>:nth-child({at}){{animation-delay:{}ms}}", (at - 1) * 60)).collect();
    format!("@keyframes ot-cd-come{{from{{opacity:0;translate:0 1.5rem;scale:.97}}}}@media(prefers-reduced-motion:no-preference){{.ot-cd-wave>li{{animation:ot-cd-come .65s {OUT} backwards}}{late}}}")
}

pub fn fan(count: usize) -> String {
    let middle = (count.saturating_sub(1)) as f64 / 2.0;
    let gaps = count.saturating_sub(1).max(1);
    let turns: String = (0..count).map(|at| format!(".ot-cd-list[data-cd-n=\"{count}\"]>:nth-child({}){{--k:{:.1}}}", at + 1, at as f64 - middle)).collect();
    format!(
        "@layer components{{.ot-cd-list[data-cd-set=fan]{{display:flex;justify-content:center;padding:3rem 0 2rem;--fan:1}}.ot-cd-list[data-cd-set=fan]>li{{--w:min(var(--cd-min),42cqw);flex:none;width:var(--w);margin-inline:calc((min(var(--w)*.38,(84cqw - var(--w))/var(--gaps)) - var(--w))/2);transform-origin:50% 130%;transform:translateY(calc(var(--k)*var(--k)*.35rem)) rotate(calc(var(--k)*7deg*var(--fan))) translateX(calc(var(--k)*(var(--fan) - 1)*4rem));transition:transform .55s {SPRING}}}\
.ot-cd-list[data-cd-set=fan]:is(:hover,:focus-within){{--fan:1.25}}.ot-cd-list[data-cd-set=fan]>li:is(:hover,:focus-within){{z-index:9;transform:translateX(calc(var(--k)*(var(--fan) - 1)*4rem)) translateY(-1.5rem) scale(1.05)}}@media(prefers-reduced-motion:reduce){{.ot-cd-list[data-cd-set=fan]>li{{transition:none}}}}.ot-cd-list[data-cd-n=\"{count}\"]{{--gaps:{gaps}}}{turns}}}"
    )
}

pub fn marquee(seconds: f64) -> String {
    let id = format!("{seconds}").replace('.', "-");
    format!(
        "@keyframes ot-cd-run{{to{{translate:calc(-100% - var(--cd-gap)) 0}}}}@layer components{{.ot-cd-belt{{display:flex;gap:var(--cd-gap);overflow:hidden;padding-block:1rem 2rem;mask:linear-gradient(90deg,transparent,#000 8%,#000 92%,transparent)}}.ot-cd-list[data-cd-set=marquee]{{display:flex;flex:none;align-items:stretch}}.ot-cd-list[data-cd-set=marquee]>li{{flex:none;width:min(78cqw,var(--cd-min))}}\
@media(prefers-reduced-motion:no-preference){{.ot-cd-belt[data-cd-pace=\"{id}\"]>ul{{animation:ot-cd-run {seconds}s linear infinite}}.ot-cd-belt[data-cd-back]>ul{{animation-direction:reverse}}.ot-cd-belt:is(:hover,:focus-within)>ul{{animation-play-state:paused}}}}@media(prefers-reduced-motion:reduce){{.ot-cd-belt{{overflow-x:auto}}.ot-cd-belt>ul+ul{{display:none}}}}}}"
    )
}

pub fn columns(count: usize, min: f64, gap: f64, most: usize) -> String {
    let mut out = format!(
        "@layer components{{.ot-cd-list[data-cd-set=moves]{{position:relative;grid-template-columns:minmax(0,1fr);gap:var(--cd-gap)}}.ot-cd-list[data-cd-set=moves]>li{{grid-area:1/1;width:calc((100% - (var(--c) - 1)*var(--cd-gap))/var(--c));translate:calc(var(--x)*(100% + var(--cd-gap))) calc(var(--y)*(100% + var(--cd-gap)))}}\
@media(prefers-reduced-motion:no-preference){{.ot-cd-list[data-cd-set=moves]>li{{transition:translate .55s {SPRING},opacity .3s ease-out,scale .4s {OUT};@starting-style{{opacity:0;scale:.86}}}}}}"
    );
    for columns in 1..=most.max(1) {
        let rows = count.max(1).div_ceil(columns);
        let places: String = (0..count).map(|at| format!("[data-cd-n=\"{count}\"]>[data-at=\"{at}\"]{{--x:{};--y:{}}}", at % columns, at / columns)).collect();
        let rules = format!("[data-cd-n=\"{count}\"]{{--c:{columns};grid-template-rows:repeat({rows},1fr)}}{places}");
        if columns == 1 {
            out.push_str(&rules);
        } else {
            let wide = min * columns as f64 + gap * (columns - 1) as f64;
            out.push_str(&format!("@container ot-cd (min-width:{wide}rem){{{rules}}}"));
        }
    }
    out.push('}');
    out
}

pub const MOVES: &str = ".ot-ck.ot-cd-moves{display:grid;gap:1.25rem}.ot-cd-moves .ot-cd-room{container:ot-cd/inline-size}.ot-cd-moves [data-out]{opacity:0;scale:.86;pointer-events:none}.ot-cd-moves [data-held]{z-index:5;scale:1.03;filter:drop-shadow(0 22px 24px rgb(0 0 0/.28))}.ot-cd-moves [data-grab]>li{touch-action:manipulation}\
.ot-cd-grip{position:absolute;top:.6rem;right:.6rem;z-index:5;display:grid;place-items:center;width:2rem;height:2rem;border-radius:.6rem;background:color-mix(in oklab,var(--ck-p) 88%,transparent);box-shadow:0 0 0 1px var(--ck-line);color:var(--ck-dim);cursor:grab;touch-action:none;transition:color .2s,background-color .2s}.ot-cd-grip:hover{color:var(--ck-ink)}.ot-cd-grip:active{cursor:grabbing}.ot-cd-grip:focus-visible{outline:2px solid var(--ck-h);outline-offset:2px}.ot-cd-grip svg{width:1.05rem;height:1.05rem}\
.ot-cd-tabs{position:relative;display:flex;flex-wrap:wrap;gap:.25rem;justify-self:start;padding:.25rem;border-radius:.875rem;background:var(--ck-wash);anchor-scope:--ot-cd-tab}.ot-cd-tabs>button{position:relative;z-index:1;display:inline-flex;align-items:center;gap:.45rem;padding:.4rem .85rem;border-radius:.65rem;color:var(--ck-dim);font-size:.875rem;font-weight:600;cursor:pointer;transition:color .2s}.ot-cd-tabs>button:hover,.ot-cd-tabs>[aria-pressed=true]{color:var(--ck-ink)}.ot-cd-tabs>button:focus-visible{outline:2px solid var(--ck-h);outline-offset:1px}.ot-cd-tabs small{color:var(--ck-dim);font-size:.75rem;font-weight:500;font-variant-numeric:tabular-nums}.ot-cd-tabs>[aria-pressed=true]{anchor-name:--ot-cd-tab;background:var(--ck-p);box-shadow:0 1px 3px rgb(0 0 0/.16),0 0 0 1px var(--ck-line)}\
@supports(anchor-scope:--a){.ot-cd-tabs>[aria-pressed=true]{background:none;box-shadow:none}.ot-cd-tabs>i{position:absolute;top:anchor(--ot-cd-tab top);left:anchor(--ot-cd-tab left);right:anchor(--ot-cd-tab right);bottom:anchor(--ot-cd-tab bottom);border-radius:.65rem;background:var(--ck-p);box-shadow:0 1px 3px rgb(0 0 0/.16),0 0 0 1px var(--ck-line);transition:top .4s cubic-bezier(.2,.8,.2,1),left .4s cubic-bezier(.2,.8,.2,1),right .4s cubic-bezier(.2,.8,.2,1),bottom .4s cubic-bezier(.2,.8,.2,1)}}\
.ot-cd-none{padding:2.5rem 1rem;border:1.5px dashed var(--ck-line);border-radius:1.25rem;color:var(--ck-dim);font-size:.9375rem;text-align:center}@media(prefers-reduced-motion:reduce){.ot-cd-tabs>i{transition:none!important}}";

pub const DECK: &str = ".ot-ck.ot-cd-deck{display:grid;gap:1.25rem;justify-items:center;width:100%;outline:none}.ot-cd-deck .ot-cd-room{position:relative;display:grid;width:min(100%,var(--cd-min));margin-bottom:1.75rem;border-radius:1.5rem;cursor:grab;touch-action:pan-y;user-select:none;outline:none}.ot-cd-deck .ot-cd-room:focus-visible{outline:2px solid var(--ck-h);outline-offset:6px}\
.ot-cd-deck .ot-cd-card{position:relative;grid-area:1/1;display:grid;min-width:0;transform-origin:50% 100%;translate:0 calc(var(--d)*.95rem);scale:calc(1 - var(--d)*.055);opacity:0;visibility:hidden}.ot-cd-deck .ot-cd-card>*{min-width:0}.ot-cd-deck .ot-cd-card :is(a,img){-webkit-user-drag:none}\
.ot-cd-deck [data-d=\"0\"]{--d:0;z-index:5;opacity:1;visibility:visible}.ot-cd-deck [data-d=\"1\"]{--d:1;z-index:4;opacity:1;visibility:visible}.ot-cd-deck [data-d=\"2\"]{--d:2;z-index:3;opacity:1;visibility:visible}.ot-cd-deck [data-d=\"3\"]{--d:3;z-index:2}\
.ot-cd-deck .ot-cd-card:not([data-d=\"0\"])>*{pointer-events:none}.ot-cd-deck .ot-cd-card::after{content:\"\";position:absolute;inset:0;border-radius:1rem;background:#0c0a09;opacity:calc(var(--d,0)*.07);pointer-events:none}\
.ot-cd-deck [data-out=left]{--d:0;z-index:6;translate:-135% 1rem;rotate:-16deg}.ot-cd-deck [data-out=right]{--d:0;z-index:6;translate:135% 1rem;rotate:16deg}\
.ot-cd-deck [data-press]{position:relative;z-index:40}.ot-cd-deck [data-press]::before{content:\"\";position:fixed;inset:0;z-index:-1}.ot-cd-deck [data-hold]{cursor:grabbing}.ot-cd-deck [data-hold]::after{content:\"\";position:fixed;inset:0;z-index:40;cursor:grabbing}\
.ot-cd-mark{position:absolute;top:1.1rem;z-index:6;padding:.3rem .8rem;border:3px solid currentColor;border-radius:.7rem;background:rgb(255 255 255/.92);font-size:1.125rem;font-weight:800;letter-spacing:.06em;text-transform:uppercase;opacity:0;pointer-events:none}.ot-cd-mark[data-way=right]{left:1.1rem;color:#047857;rotate:-12deg}.ot-cd-mark[data-way=left]{right:1.1rem;color:#be123c;rotate:12deg}\
.ot-cd-keys{display:flex;align-items:center;gap:.75rem}.ot-cd-key{display:grid;place-items:center;width:3rem;height:3rem;border-radius:50%;background:var(--ck-p);box-shadow:0 0 0 1px var(--ck-line),0 8px 20px -10px rgb(0 0 0/.4);color:var(--ck-ink);cursor:pointer;transition:scale .25s cubic-bezier(.34,1.56,.64,1),opacity .2s,color .2s}.ot-cd-key:hover{scale:1.08}.ot-cd-key:active{scale:.92}.ot-cd-key:focus-visible{outline:2px solid var(--ck-h);outline-offset:3px}.ot-cd-key[aria-disabled=true]{opacity:.35;cursor:not-allowed;scale:1}.ot-cd-key svg{width:1.3rem;height:1.3rem}.ot-cd-key[data-way=right]{width:3.5rem;height:3.5rem;color:#047857}.ot-cd-key[data-way=left]{width:3.5rem;height:3.5rem;color:#be123c}:root.dark .ot-cd-key[data-way=right]{color:#34d399}:root.dark .ot-cd-key[data-way=left]{color:#fb7185}@media(prefers-color-scheme:dark){:root:not([data-theme=light]) .ot-cd-key[data-way=right]{color:#34d399}:root:not([data-theme=light]) .ot-cd-key[data-way=left]{color:#fb7185}}\
.ot-cd-tell{min-width:3.75rem;color:var(--ck-dim);font-size:.875rem;font-weight:500;font-variant-numeric:tabular-nums;text-align:center}\
.ot-cd-over{grid-area:1/1;display:grid;place-content:center;justify-items:center;gap:1rem;min-height:16rem;padding:2rem;border:1.5px dashed var(--ck-line);border-radius:1.5rem;color:var(--ck-dim);text-align:center}.ot-cd-over>button{padding:.5rem 1.1rem;border-radius:.75rem;background:var(--ck-ink);color:var(--ck-p);font-size:.875rem;font-weight:600;cursor:pointer}.ot-cd-over>button:focus-visible{outline:2px solid var(--ck-h);outline-offset:2px}\
@media(prefers-reduced-motion:no-preference){.ot-cd-deck .ot-cd-card{transition:translate .55s linear(0,.24 9%,.68 22%,.93 34%,1.03 44%,1.04 52%,1.01 70%,1),scale .5s cubic-bezier(.2,.8,.2,1),rotate .55s cubic-bezier(.2,.8,.2,1),opacity .35s ease-out,visibility 0s .5s}.ot-cd-deck .ot-cd-card:is([data-d=\"0\"],[data-d=\"1\"],[data-d=\"2\"]){transition-delay:0s}.ot-cd-deck .ot-cd-card::after{transition:opacity .4s}.ot-cd-mark{transition:opacity .12s}}";
