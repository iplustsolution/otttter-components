pub const LINES: &str = "[--mq-line:rgb(28_25_23/0.14)] [--mq-p:#fff] [--mq-ink:#1c1917] dark:[--mq-line:rgb(255_255_255/0.16)] dark:[--mq-p:#1c1917] dark:[--mq-ink:#fafaf9]";

const STILL: &str = "@media print,(prefers-reduced-motion:reduce)";
const CALM: &str = "@media screen and (prefers-reduced-motion:no-preference)";

const BLOCKS: [(&str, &str, &str); 35] = [
    (
        "run",
        "@keyframes ot-mq-x{to{transform:translate3d(var(--mq-by),0,0)}}",
        ".ot-mq-l{position:relative;display:flex;min-width:0;width:100%;overflow-x:clip}.ot-mq-t{display:flex;flex:none;width:max-content;animation:ot-mq-x var(--mq-d) linear infinite;animation-play-state:var(--mq-play,running)}\
.ot-mq-g{display:flex;flex:1 0 auto;align-items:center;justify-content:space-around}.ot-mq-g>*{flex-shrink:0}\
.ot-mq-l:has(:focus-visible){overflow-x:auto;scrollbar-width:none}.ot-mq-l:has(:focus-visible) .ot-mq-t{animation:none;translate:none}\
STILL{.ot-mq-l{overflow-x:auto}.ot-mq-t{animation:none!important;translate:none!important}.ot-mq-g[aria-hidden]{display:none}}@media print{.ot-mq-l:not([data-mq-y]) :is(.ot-mq-t,.ot-mq-g){flex:0 1 100%!important;width:100%!important;min-inline-size:0!important}.ot-mq-l:not([data-mq-y]) .ot-mq-g{flex-wrap:wrap!important;row-gap:.75rem!important}}",
    ),
    (
        "upright",
        "@keyframes ot-mq-y{to{transform:translate3d(0,var(--mq-by),0)}}",
        ".ot-mq-l[data-mq-y]{flex-direction:column;height:100%;min-height:0;overflow:clip}.ot-mq-l[data-mq-y] .ot-mq-t{flex-direction:column;width:100%;min-width:0;height:max-content;animation-name:ot-mq-y}\
.ot-mq-l[data-mq-y] .ot-mq-g{flex-direction:column;align-items:stretch}.ot-mq-l[data-mq-y]:has(:focus-visible){overflow-y:auto}STILL{.ot-mq-l[data-mq-y]{overflow-y:auto}}",
    ),
    ("rows", "", ".ot-mq-rows{display:grid;align-content:center}"),
    ("columns", "", ".ot-mq-columns{display:grid;grid-template-rows:minmax(0,1fr);justify-content:center;overflow-x:clip}"),
    (
        "fade",
        "",
        ".ot-mq[data-mq~=fade]{--mq-e:10%;--mq-a:var(--mq-e);--mq-z:var(--mq-e);-webkit-mask:linear-gradient(to right,#0000,#000 var(--mq-a),#000 calc(100% - var(--mq-z)),#0000);mask:linear-gradient(to right,#0000,#000 var(--mq-a),#000 calc(100% - var(--mq-z)),#0000)}\
.ot-mq[data-mq-edge=left]{--mq-z:0%}.ot-mq[data-mq-edge=right]{--mq-a:0%}\
.ot-mq[data-mq~=upright][data-mq~=fade]{-webkit-mask-image:linear-gradient(to bottom,#0000,#000 var(--mq-a),#000 calc(100% - var(--mq-z)),#0000);mask-image:linear-gradient(to bottom,#0000,#000 var(--mq-a),#000 calc(100% - var(--mq-z)),#0000)}\
.ot-mq:is([data-mq~=pressed],[data-mq~=drag],[data-mq~=arrows],[data-mq~=keyed]){-webkit-mask:none;mask:none}.ot-mq[data-mq~=fade]:is([data-mq~=pressed],[data-mq~=drag],[data-mq~=arrows],[data-mq~=keyed]) .ot-mq-l{-webkit-mask:linear-gradient(to right,#0000,#000 var(--mq-a),#000 calc(100% - var(--mq-z)),#0000);mask:linear-gradient(to right,#0000,#000 var(--mq-a),#000 calc(100% - var(--mq-z)),#0000)}STILL{.ot-mq[data-mq~=fade],.ot-mq[data-mq~=fade] .ot-mq-l{-webkit-mask:none!important;mask:none!important}}",
    ),
    (
        "soften",
        "",
        ".ot-mq[data-mq~=soften]>.ot-mq-haze{position:absolute;inset-block:0;z-index:2;width:var(--mq-e,12%);pointer-events:none;-webkit-backdrop-filter:blur(6px);backdrop-filter:blur(6px)}\
.ot-mq-haze[data-side=left]{left:0;-webkit-mask:linear-gradient(to right,#000 20%,#0000);mask:linear-gradient(to right,#000 20%,#0000)}.ot-mq-haze[data-side=right]{right:0;-webkit-mask:linear-gradient(to left,#000 20%,#0000);mask:linear-gradient(to left,#000 20%,#0000)}STILL{.ot-mq-haze{display:none}}",
    ),
    ("pause", "", "@media(hover:hover){.ot-mq[data-mq~=pause]:hover{--mq-play:paused}}.ot-mq[data-mq~=pause]:focus-within{--mq-play:paused}"),
    ("off", "", ".ot-mq[data-mq~=off]{--mq-play:paused}"),
    ("lift", "", ".ot-mq-l :is(.ot-mq-g,.ot-mq-p)>:not(.ot-mq-b){transition:scale .35s cubic-bezier(.2,.8,.2,1)}@media(hover:hover){.ot-mq[data-mq~=lift] :is(.ot-mq-g,.ot-mq-p)>:not(.ot-mq-b):hover{scale:1.06;position:relative;z-index:3}}.ot-mq[data-mq~=lift] .ot-mq-g{padding-block:.6rem}"),
    ("dim", "", ".ot-mq[data-mq~=dim] .ot-mq-g>*{transition:opacity .3s}@media(hover:hover){.ot-mq[data-mq~=dim]:has(.ot-mq-g>:hover) .ot-mq-g>:not(:hover){opacity:.3}}"),
    ("gray", "", ".ot-mq[data-mq~=gray] .ot-mq-g>*{filter:grayscale(1);opacity:.7;transition:filter .35s,opacity .35s}.ot-mq[data-mq~=gray] .ot-mq-g>:is(:hover,:focus-within){filter:none;opacity:1}"),
    (
        "between",
        "",
        ".ot-mq-b{display:inline-flex;align-items:center;justify-content:center;opacity:.45}.ot-mq-b>svg{width:1em;height:1em}.ot-mq-b[data-b=line]{width:1px;height:1.4em;background:currentColor;opacity:.25}\
.ot-mq-b[data-b=dot]{width:.3em;height:.3em;border-radius:50%;background:currentColor}.ot-mq-b[data-b=diamond]{width:.36em;height:.36em;rotate:45deg;background:currentColor}.ot-mq-b[data-b=star]{width:.95em;height:.95em;opacity:.8;background:currentColor;clip-path:polygon(50% 0,58% 42%,100% 50%,58% 58%,50% 100%,42% 58%,0 50%,42% 42%)}\
[data-mq-y] .ot-mq-b[data-b=line]{width:auto;height:1px}",
    ),
    ("lines", "", ".ot-mq[data-mq~=lines]{border-block:1px solid var(--mq-line);padding-block:1rem}"),
    ("framed", "", ".ot-mq[data-mq~=framed]{padding-block:1rem;overflow:clip}"),
    ("layers", "", ".ot-mq-v{display:flex;flex:none;width:max-content;animation:ot-mq-x var(--mq-d) linear infinite;animation-play-state:var(--mq-play,running)}.ot-mq-v>*{min-width:100%}.ot-mq-v[data-off]{animation-play-state:paused}[data-mq-y] .ot-mq-v{flex-direction:column;width:100%;height:max-content;animation-name:ot-mq-y}[data-mq-y] .ot-mq-v>*{min-height:100%}\
.ot-mq-l:has(:focus-visible) .ot-mq-v{animation:none}STILL{.ot-mq-v{animation:none!important}}@media print{.ot-mq-v{flex:0 1 100%;width:100%!important;min-inline-size:0!important}}"),
    ("hover", "", ".ot-mq .ot-mq-hover{animation-play-state:paused}@media(hover:hover){.ot-mq:hover .ot-mq-hover{animation-play-state:var(--mq-play,running)}}"),
    (
        "scroll",
        "",
        "@supports(animation-timeline:view()){.ot-mq[data-mq~=scroll]{view-timeline:--mq-seen block}.ot-mq[data-mq~=scroll] .ot-mq-t{animation-duration:auto;animation-iteration-count:1;animation-fill-mode:both;animation-timeline:--mq-seen;animation-range:cover}}",
    ),
    (
        "swing",
        "@keyframes ot-mq-swing{to{transform:translate3d(min(0px,100cqw - 100%),0,0)}}@keyframes ot-mq-swing-y{to{transform:translate3d(0,min(0px,100cqh - 100%),0)}}",
        ".ot-mq[data-mq~=alternate] .ot-mq-l{container-type:inline-size}.ot-mq[data-mq~=alternate] .ot-mq-t{animation:ot-mq-swing var(--mq-d) cubic-bezier(.45,0,.55,1) infinite alternate;animation-play-state:var(--mq-play,running)}\
.ot-mq[data-mq~=alternate] .ot-mq-l[data-mq-y]{container-type:size}.ot-mq[data-mq~=alternate] [data-mq-y] .ot-mq-t{animation-name:ot-mq-swing-y}.ot-mq[data-mq~=alternate] .ot-mq-g{padding:0}",
    ),
    (
        "steps",
        "",
        ".ot-mq-one{display:grid;min-width:0;width:100%;overflow:clip}.ot-mq-one>*{grid-area:1/1;display:flex;align-items:center;justify-content:center;min-width:0;--mq-tx:0;--mq-ty:100%}.ot-mq-one[data-mq-x]>*{--mq-tx:100%;--mq-ty:0}\
CALM{.ot-mq-one>*{animation:var(--mq-step) var(--mq-d) cubic-bezier(.3,.9,.3,1) both infinite;animation-play-state:var(--mq-play,running)}.ot-mq-one:has(:focus-visible)>*{animation:none;opacity:0}.ot-mq-one>:has(:focus-visible){opacity:1}}STILL{.ot-mq-one{display:flex;flex-wrap:wrap;gap:.25rem 1rem;padding-block:.5rem}.ot-mq-one>*{width:auto}}",
    ),
    (
        "path",
        "",
        ".ot-mq-p{position:relative;width:100%;overflow-x:clip}.ot-mq-p>.ot-mq-i{position:absolute;left:50%;top:50%;width:max-content;translate:-50% -50%;will-change:translate}\
CALM{.ot-mq-p>.ot-mq-i{animation-duration:var(--mq-d);animation-timing-function:linear;animation-iteration-count:infinite;animation-delay:calc(var(--mq-d)*var(--i)/var(--mq-n)*-1);animation-play-state:var(--mq-play,running)}}\
STILL{.ot-mq-p{display:flex;flex-wrap:wrap;align-items:center;justify-content:center;gap:1rem;height:auto!important}.ot-mq-p>.ot-mq-i{position:static;translate:none;transform:none;animation:none!important}.ot-mq-p>.ot-mq-i[aria-hidden]{display:none}}",
    ),
    (
        "circle",
        "@keyframes ot-mq-orb{from{transform:rotate(0deg) translateY(calc(var(--mq-r)*-1)) rotate(0deg)}to{transform:rotate(360deg) translateY(calc(var(--mq-r)*-1)) rotate(-360deg)}}",
        ".ot-mq[data-mq~=circle]{display:grid;place-items:center;container-type:inline-size;aspect-ratio:1;height:auto;margin-inline:auto}.ot-mq[data-mq~=circle]>.ot-mq-p{grid-area:1/1;width:100%;height:100%;overflow:visible;pointer-events:none}.ot-mq[data-mq~=circle]>.ot-mq-p>.ot-mq-i{pointer-events:auto;animation-name:ot-mq-orb;transform:rotate(calc(360deg*var(--i)/var(--mq-n))) translateY(calc(var(--mq-r)*-1)) rotate(calc(-360deg*var(--i)/var(--mq-n)))}\
.ot-mq[data-mq~=circle]>.ot-mq-p::before{content:\"\";position:absolute;left:50%;top:50%;width:calc(var(--mq-r)*2);aspect-ratio:1;translate:-50% -50%;border-radius:50%;border:1px solid var(--mq-line)}.ot-mq-hub{grid-area:1/1;z-index:1}.ot-mq[data-mq~=circle]>.ot-mq-p[data-mq-back]>.ot-mq-i{animation-direction:reverse}\
STILL{.ot-mq[data-mq~=circle]>.ot-mq-p{display:block;height:100%!important}.ot-mq[data-mq~=circle]>.ot-mq-p>.ot-mq-i{position:absolute;translate:-50% -50%;transform:rotate(calc(360deg*var(--i)/var(--mq-n))) translateY(calc(var(--mq-r)*-1)) rotate(calc(-360deg*var(--i)/var(--mq-n)))}}",
    ),
    (
        "ring",
        "@keyframes ot-mq-spin{to{transform:rotateY(-360deg)}}@keyframes ot-mq-far{0%,to{opacity:1}22%,78%{opacity:.62}50%{opacity:.16}}",
        ".ot-mq[data-mq~=ring]>.ot-mq-p{perspective:1100px;overflow:clip}.ot-mq-turn{position:absolute;inset:0;transform-style:preserve-3d;transform:translate3d(0,calc(var(--mq-r)*-.07),calc(var(--mq-r)*-1)) rotateX(var(--mq-lean,-7deg))}.ot-mq-spin{position:absolute;inset:0;transform-style:preserve-3d}\
.ot-mq-spin>.ot-mq-i{position:absolute;left:50%;top:50%;width:max-content;translate:-50% -50%;transform:rotateY(calc(360deg*var(--i)/var(--mq-n))) translateZ(var(--mq-r));backface-visibility:visible}\
CALM{.ot-mq-spin{animation:ot-mq-spin var(--mq-d) linear infinite;animation-play-state:var(--mq-play,running)}.ot-mq-spin>.ot-mq-i{animation:ot-mq-far var(--mq-d) linear infinite;animation-delay:calc(var(--mq-d)*(var(--i)/var(--mq-n) - 1));animation-play-state:var(--mq-play,running)}.ot-mq-p[data-mq-back] :is(.ot-mq-spin,.ot-mq-i){animation-direction:reverse}}\
.ot-mq-spin:has(:focus-visible),.ot-mq-spin:has(:focus-visible)>.ot-mq-i{animation:none}STILL{.ot-mq[data-mq~=ring]>.ot-mq-p{flex-wrap:nowrap;justify-content:flex-start;overflow-x:auto;overflow-y:hidden}.ot-mq-turn,.ot-mq-spin{position:static;display:contents}.ot-mq-spin>.ot-mq-i{position:static;translate:none;transform:none}.ot-mq-spin>.ot-mq-i[aria-hidden]{display:none}}",
    ),
    ("tilt", "", ".ot-mq[data-mq~=tilt]{position:relative;overflow:clip;perspective:900px;--mq-e:14%;-webkit-mask:linear-gradient(to right,#0000,#000 var(--mq-e),#000 calc(100% - var(--mq-e)),#0000),linear-gradient(#0000,#000 var(--mq-e),#000 calc(100% - var(--mq-e)),#0000);-webkit-mask-composite:source-in;mask:linear-gradient(to right,#0000,#000 var(--mq-e),#000 calc(100% - var(--mq-e)),#0000) intersect,linear-gradient(#0000,#000 var(--mq-e),#000 calc(100% - var(--mq-e)),#0000)}\
.ot-mq-wall{position:absolute;left:50%;top:50%;width:max(118%,44rem);height:150%;transform:translate(-50%,-50%) rotateX(38deg) rotateZ(-22deg);transform-style:preserve-3d}STILL{.ot-mq[data-mq~=tilt]{-webkit-mask:none;mask:none}.ot-mq-wall{position:static;width:100%;height:100%;transform:none;justify-content:start;overflow-x:auto}}"),
    ("recede", "", ".ot-mq[data-mq~=recede]{container-type:inline-size;overflow:clip;padding-block:1.5rem}.ot-mq-deep{flex:none;width:var(--mq-far,212%);transform:perspective(160cqw) rotateY(var(--mq-turn,34deg));transform-origin:0 50%}.ot-mq[data-mq~=recede][data-mq~=reverse]{justify-content:flex-end}.ot-mq[data-mq~=recede][data-mq~=reverse]{--mq-turn:-34deg}.ot-mq[data-mq~=recede][data-mq~=reverse] .ot-mq-deep{transform-origin:100% 50%}STILL{.ot-mq-deep{width:100%;transform:none}}"),
    ("cross", "", ".ot-mq[data-mq~=cross]{display:grid;overflow:clip;padding-block:max(5.5%,2.5rem)}.ot-mq[data-mq~=cross]>.ot-mq-l{grid-area:1/1;align-self:center;width:112%;margin-inline:-6%;rotate:var(--mq-lean,-4deg);padding-block:.85rem;box-shadow:0 6px 14px -8px rgb(0 0 0/.6)}.ot-mq[data-mq~=cross]>.ot-mq-l:nth-of-type(2){rotate:calc(var(--mq-lean,-4deg)*-1)}@media(max-width:640px){.ot-mq[data-mq~=cross]:not([class*=ot-mq-a]){--mq-lean:-9deg;padding-block:3.25rem}}STILL{.ot-mq[data-mq~=cross]{padding-block:0;gap:.75rem}.ot-mq[data-mq~=cross]>.ot-mq-l{grid-area:auto;width:100%;margin:0;rotate:none!important}.ot-mq[data-mq~=cross]>.ot-mq-l:not(:has(>.ot-mq-t>.ot-mq-g:not([aria-hidden]))){display:none}}"),
    ("diagonal", "", ".ot-mq[data-mq~=diagonal]{overflow:clip;padding-block:max(3.2%,1.25rem)}.ot-mq[data-mq~=diagonal]>.ot-mq-l{width:108%;margin-inline:-4%;rotate:var(--mq-lean,-3deg)}.ot-mq[data-mq~=diagonal][data-mq~=framed]>.ot-mq-l{padding-block:.85rem}STILL{.ot-mq[data-mq~=diagonal]>.ot-mq-l{width:100%;margin:0;rotate:none}}"),
    ("skew", "", ".ot-mq[data-mq~=skew] .ot-mq-g>:not(.ot-mq-b){transform:skewX(var(--mq-lean,-10deg))}"),
    (
        "band",
        "",
        ".ot-mq[data-mq~=band]{container-type:inline-size;font-weight:850;font-size:var(--mq-size,4rem);line-height:1.12;letter-spacing:-.045em;white-space:nowrap}.ot-mq[data-mq~=band] .ot-mq-l{font-size:clamp(2.5rem,13cqw,var(--mq-size,9rem))}\
.ot-mq[data-mq~=band] .ot-mq-g{padding-block:.04em .1em}@media print,(forced-colors:active){.ot-mq-word[data-hollow]{filter:none!important}}",
    ),
    ("words", "", ".ot-mq-word{white-space:nowrap}"),
    (
        "ticker",
        "@keyframes ot-mq-beat{0%{box-shadow:0 0 0 0 currentColor}70%,to{box-shadow:0 0 0 .5em #0000}}",
        ".ot-mq[data-mq~=ticker]{align-items:stretch;overflow:clip;min-height:2.75rem;font-size:.875rem;line-height:1.25rem;font-variant-numeric:tabular-nums}.ot-mq[data-mq~=ticker]>:is(.ot-mq-l,.ot-mq-one){flex:1;width:auto;align-items:center}.ot-mq[data-mq~=ticker]>.ot-mq-one{align-items:stretch}.ot-mq[data-mq~=ticker]>.ot-mq-one>*{justify-content:flex-start;padding-inline:1rem}\
.ot-mq[data-mq~=ticker]>.ot-mq-l:not(:first-child){-webkit-mask:linear-gradient(to right,#0000,#000 2rem);mask:linear-gradient(to right,#0000,#000 2rem)}STILL{.ot-mq[data-mq~=ticker]>.ot-mq-l{-webkit-mask:none!important;mask:none!important;padding-left:.75rem}}\
.ot-mq-live{position:relative;z-index:1;flex:none;display:inline-flex;align-items:center;gap:.55em;padding-inline:1rem;font-weight:700;letter-spacing:.02em}.ot-mq-live>i{width:.5em;height:.5em;border-radius:50%;background:currentColor}CALM{.ot-mq-live>i{animation:ot-mq-beat 1.8s ease-out infinite}}",
    ),
    ("quotes", "", ".ot-mq-q{display:inline-flex;align-items:baseline;gap:.6em;white-space:nowrap}.ot-mq-q>b{font-weight:700}.ot-mq-q>span:last-child{display:inline-flex;align-items:center;gap:.3em;font-weight:600}.ot-mq-q i{width:.64em;height:.5em;border-top:.5em solid;clip-path:polygon(50% 0,100% 100%,0 100%)}.ot-mq-q [data-down] i{clip-path:polygon(0 0,100% 0,50% 100%)}.ot-mq-q [data-flat] i{height:.12em;border-top-width:.12em;clip-path:none}"),
    (
        "key",
        "",
        ".ot-mq[data-mq~=keyed]:not([data-mq~=ticker]){align-items:center;gap:.5rem}.ot-mq[data-mq~=keyed]>.ot-mq-l{flex:1;width:auto}.ot-mq-key{position:relative;z-index:5;flex:none;display:grid;place-items:center;width:2.25rem;height:2.25rem;border:1px solid var(--mq-line);border-radius:50%;background:var(--mq-p);color:var(--mq-ink);cursor:pointer;transition:scale .2s,background-color .2s;align-self:center}.ot-mq-key:active{scale:.92}\
.ot-mq-key>*{grid-area:1/1}.ot-mq-key svg{width:.95rem;height:.95rem;transition:scale .25s,opacity .2s}.ot-mq-key input{position:absolute;inset:-.25rem;width:auto;height:auto;margin:0;opacity:0;cursor:pointer}.ot-mq-key:has(:focus-visible){outline:2px solid currentColor;outline-offset:2px}\
.ot-mq-key:not(:has(:checked))>:last-child,.ot-mq-key:has(:checked)>:nth-child(2){scale:.4;opacity:0}.ot-mq:has(.ot-mq-key>:checked){--mq-play:paused}.ot-mq[data-mq~=ticker]>.ot-mq-key{margin-inline:.35rem;border:0;background:none}\
.ot-mq:is(.ot-mq-tall,.ot-mq-rows,.ot-mq-columns)>.ot-mq-key{position:absolute;right:.75rem;bottom:.75rem;box-shadow:0 6px 18px -8px rgb(0 0 0/.5)}STILL{.ot-mq-key{display:none}}",
    ),
    (
        "hand",
        "@property --mq-x{syntax:\"<length>\";inherits:false;initial-value:0px}",
        ".ot-mq[data-mq~=drag]{cursor:grab;touch-action:pan-y;user-select:none;-webkit-user-select:none}.ot-mq[data-mq~=drag] :is(img,a){-webkit-user-drag:none}.ot-mq[data-mq~=drag][data-mq~=upright]{touch-action:pan-x}\
.ot-mq-hand{display:flex;flex:none;width:max-content;translate:calc(mod(var(--mq-x),100%*var(--mq-f)) - 100%*var(--mq-f)) 0;transition:--mq-x 1.1s cubic-bezier(.12,.8,.24,1)}.ot-mq-hand>*{min-width:100%}[data-mq-y] .ot-mq-hand{flex-direction:column;width:100%;height:max-content;translate:0 calc(mod(var(--mq-x),100%*var(--mq-f)) - 100%*var(--mq-f))}[data-mq-y] .ot-mq-hand>*{min-height:100%}\
.ot-mq[data-mq~=pressed]{z-index:40;cursor:grabbing;--mq-play:paused}.ot-mq[data-mq~=pressed] .ot-mq-hand{transition:none}.ot-mq[data-mq~=pressed]::before{content:\"\";position:fixed;inset:0;z-index:-1}.ot-mq[data-mq~=pulled]::after{content:\"\";position:fixed;inset:0;z-index:41;cursor:grabbing}\
.ot-mq-l:has(:focus-visible) .ot-mq-hand{translate:none}STILL{.ot-mq-hand{translate:none!important}.ot-mq[data-mq~=drag]{cursor:auto;touch-action:auto}}@media print{.ot-mq-hand{flex:0 1 100%;width:100%!important;min-inline-size:0!important}}",
    ),
    (
        "arrows",
        "",
        ".ot-mq[data-mq~=arrows]{align-items:center;gap:.5rem}.ot-mq[data-mq~=arrows]>.ot-mq-l{flex:1;width:auto}.ot-mq-arrow{position:relative;z-index:5;flex:none;display:grid;place-items:center;width:2.25rem;height:2.25rem;border:1px solid var(--mq-line);border-radius:50%;background:var(--mq-p);color:var(--mq-ink);cursor:pointer;transition:scale .2s}.ot-mq-arrow:active{scale:.9}.ot-mq-arrow svg{width:1rem;height:1rem}.ot-mq-arrow:focus-visible{outline:2px solid currentColor;outline-offset:2px}\
.ot-mq:is(.ot-mq-rows,.ot-mq-columns)>.ot-mq-arrow{position:absolute;bottom:.75rem}.ot-mq:is(.ot-mq-rows,.ot-mq-columns)>.ot-mq-arrow:first-child{left:.75rem}.ot-mq:is(.ot-mq-rows,.ot-mq-columns)>.ot-mq-arrow:last-of-type{left:3.5rem}STILL{.ot-mq-arrow{display:none}}",
    ),
    ("clock", "@keyframes ot-mq-tick{to{opacity:0}}", ".ot-mq-clock{position:absolute;width:0;height:0;overflow:hidden;opacity:0;pointer-events:none;animation:ot-mq-tick var(--mq-d) linear infinite;animation-play-state:var(--mq-play,running)}"),
];

pub fn sheet(names: &[&str], rules: &[String]) -> String {
    let (mut outside, mut inside) = (String::new(), String::new());
    for (_, keys, css) in BLOCKS.iter().filter(|(name, ..)| names.contains(name)) {
        outside.push_str(keys);
        inside.push_str(css);
    }
    let (keys, own): (Vec<&String>, Vec<&String>) = rules.iter().partition(|rule| rule.starts_with('@'));
    for rule in keys {
        outside.push_str(rule);
    }
    for rule in own {
        inside.push_str(rule);
    }
    format!("{outside}@layer components{{{inside}}}").replace("STILL", STILL).replace("CALM", CALM)
}

pub fn named(value: f64) -> String {
    format!("{}", (value * 10.0).round() as i64).replace('-', "m")
}

pub fn pace(seconds: f64) -> String {
    format!(".ot-mq-d{}{{--mq-d:{}s}}", named(seconds), (seconds * 10.0).round() / 10.0)
}

pub fn copies(count: usize, spare: usize, tall: bool) -> String {
    let by = 100.0 / count as f64;
    let min = 100.0 * count as f64 / count.saturating_sub(spare).max(1) as f64;
    let side = if tall { "height" } else { "width" };
    let turned = if tall { String::new() } else { format!(".{0}:dir(rtl){{--mq-by:{by:.4}%}}", counted(count, spare, tall)) };
    format!(".{}{{--mq-by:-{by:.4}%;--mq-f:{:.6};min-{side}:{min:.3}%}}{turned}", counted(count, spare, tall), by / 100.0)
}

pub fn counted(count: usize, spare: usize, tall: bool) -> String {
    format!("ot-mq-{}{count}-{spare}", if tall { "h" } else { "c" })
}

pub fn step(count: usize, hold: f64, slide: f64) -> String {
    let whole = count as f64 * (hold + slide);
    let share = |seconds: f64| seconds / whole * 100.0;
    let (come, stay, gone) = (share(slide), share(slide + hold), share(slide * 2.0 + hold));
    format!(
        "@keyframes ot-mq-s{count}-{}{{0%{{translate:var(--mq-tx) var(--mq-ty);opacity:0}}{come:.3}%,{stay:.3}%{{translate:0 0;opacity:1}}{gone:.3}%,to{{translate:calc(var(--mq-tx)*-1) calc(var(--mq-ty)*-1);opacity:0}}}}",
        named(hold)
    )
}

pub fn line(long: f64) -> String {
    let half = long / 2.0;
    format!("@keyframes ot-mq-go{0:.0}{{from{{translate:calc(-50% + {half:.0}px) -50%}}to{{translate:calc(-50% - {half:.0}px) -50%}}}}", long)
}

pub fn focus(long: f64) -> String {
    let far = (300.0 / long * 100.0).min(49.0);
    format!(
        "@keyframes ot-mq-near{long:.0}{{0%,{:.2}%,{:.2}%,to{{scale:.76;opacity:.38;filter:blur(2px);animation-timing-function:ease-in-out}}50%{{scale:1.14;opacity:1;filter:blur(0);animation-timing-function:ease-in-out}}}}",
        50.0 - far,
        50.0 + far
    )
}

pub fn arc(long: f64, bowl: bool) -> String {
    let round = (long * 0.62).max(900.0);
    let sag = |x: f64| round - (round * round - x * x).sqrt();
    let lift = sag(420.0) / 2.0;
    let points: String = (0..=24)
        .map(|at| {
            let x = long / 2.0 - long * f64::from(at) / 24.0;
            let (down, turn) = (sag(x) - lift, (x / round).asin().to_degrees());
            let (down, turn) = if bowl { (-down, -turn) } else { (down, turn) };
            format!("{:.2}%{{transform:translateY({down:.1}px) rotate({turn:.2}deg)}}", f64::from(at) / 24.0 * 100.0)
        })
        .collect();
    format!("@keyframes ot-mq-{}{long:.0}{{{points}}}", if bowl { "bowl" } else { "arc" })
}

pub fn far(turn: f64) -> f64 {
    let turn = turn.abs().min(48.0).to_radians();
    1.6 / (1.6 * turn.cos() - turn.sin())
}

pub const WAVE: &str = "@keyframes ot-mq-bob{from{transform:translateY(calc(var(--mq-high,22px)*-1))}to{transform:translateY(var(--mq-high,22px))}}@keyframes ot-mq-sway{from{rotate:-5deg}to{rotate:5deg}}";
