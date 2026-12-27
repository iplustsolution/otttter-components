pub const PAN_CSS: &str = "@keyframes ot-pan{from{background-position:0% 50%}to{background-position:100% 50%}}";
pub const BASE: &str = ":where(.ot-gr){background:var(--gr);-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;-webkit-box-decoration-break:clone;box-decoration-break:clone;padding:.06em .05em .12em;margin:0 -.05em}\
@media print{.ot-gr{background:none!important;-webkit-text-fill-color:currentColor!important}}";

pub const WHOLE: &str = ".ot-gr-whole{display:inline-block;max-width:100%}";
pub const STILL: &str = "@media(prefers-reduced-motion:reduce){.ot-gr,.ot-gr-halo::before{animation:none!important;transition:none!important}}";

pub const FLOW: (&str, &str) = (
    "@keyframes ot-gr-flow{to{background-position:200% 0}}",
    ".ot-gr-flow{background-size:200% 100%;animation:ot-gr-flow var(--gr-s,7s) linear infinite}.ot-gr-flow:hover,:focus-visible>.ot-gr-flow{animation-play-state:paused}.ot-gr-halo:has(>.ot-gr-flow)::before{background-size:200% 100%;animation:ot-gr-flow var(--gr-s,7s) linear infinite}.ot-gr-halo:hover::before{animation-play-state:paused}",
);
pub const SWAY: (&str, &str) = (
    "@keyframes ot-gr-sway{to{background-position:100% 50%}}",
    ".ot-gr-sway{background-size:200% 100%;animation:ot-gr-sway var(--gr-s,3s) ease-in-out infinite alternate}",
);
pub const DRIFT: (&str, &str) = (
    "@keyframes ot-gr-drift{33%{background-position:90% 20%,10% 80%,70% 100%,0 0}66%{background-position:30% 100%,80% 10%,0 40%,0 0}}",
    ".ot-gr-drift{animation:ot-gr-drift var(--gr-s,12s) ease-in-out infinite}.ot-gr-drift:hover{animation-play-state:paused}",
);
pub const MESH: &str = ".ot-gr-mesh{background-size:170% 220%,190% 200%,160% 240%,100% 100%;background-position:0 0,100% 20%,40% 100%,0 0}";
pub const SPIN: (&str, &str) = (
    "@property --gr-w{syntax:\"<angle>\";inherits:true;initial-value:0deg}@keyframes ot-gr-spin{to{--gr-w:360deg}}",
    ".ot-gr-spin{animation:ot-gr-spin var(--gr-s,8s) linear infinite}.ot-gr-spin:hover{animation-play-state:paused}",
);
pub const SHIMMER: (&str, &str) = (
    "@keyframes ot-gr-pass{from{background-position:112% 0,0 0}85%,to{background-position:-12% 0,0 0}}",
    ".ot-gr-pass{background:linear-gradient(105deg,transparent 38%,var(--gr-z) 50%,transparent 62%) 112% 0/250% 100% no-repeat,var(--gr);-webkit-background-clip:text;background-clip:text;animation:ot-gr-pass var(--gr-s,2.6s) cubic-bezier(.35,.1,.65,.9) infinite}\
@media print{.ot-gr-pass{background:none}}",
);
pub const FILL: &str = ".ot-gr-fill{background:var(--gr) 0 0/var(--gr-n,100%) 100% no-repeat,linear-gradient(currentColor,currentColor);-webkit-background-clip:text;background-clip:text;-webkit-box-decoration-break:slice;box-decoration-break:slice}\
@media print{.ot-gr-fill{background:none}}";
pub const HOVER: &str = "@media(hover:hover){.ot-gr-fill.ot-gr-hover{background-size:0 100%,auto;transition:background-size .6s cubic-bezier(.3,.8,.3,1)}:is(a,button,summary,label,.group,:focus-visible):is(:hover,:focus-visible) .ot-gr-fill.ot-gr-hover,.ot-gr-fill.ot-gr-hover:hover{background-size:100% 100%,auto}}";
pub const REVEAL: (&str, &str) = (
    "@keyframes ot-gr-fill{from{background-size:0 100%,auto}to{background-size:100% 100%,auto}}",
    ".ot-gr-reveal{animation:ot-gr-fill var(--gr-s,1.4s) cubic-bezier(.4,0,.2,1) .25s backwards}",
);
pub const SCROLL: &str = "@supports(animation-timeline:view()){.ot-gr-scroll{animation:ot-gr-fill linear both;animation-timeline:view();animation-range:cover 12% cover 55%}}";
pub const HALO: &str = ".ot-gr-halo{position:relative;isolation:isolate;display:inline-block;max-width:100%}.ot-gr-halo::before{content:attr(data-gr);content:attr(data-gr)/\"\";position:absolute;inset:0;z-index:-1;padding:.06em 0 .12em;background:var(--gr);-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;filter:blur(.32em) saturate(1.5);opacity:.75;pointer-events:none;user-select:none}\
@media print{.ot-gr-halo::before{content:none}}@media(forced-colors:active){.ot-gr-halo::before{content:none}}";
pub const PULSE: (&str, &str) = ("@keyframes ot-gr-pulse{50%{opacity:.35}}", ".ot-gr-pulse::before{animation:ot-gr-pulse 3.2s ease-in-out infinite}@media(prefers-reduced-motion:reduce){.ot-gr-pulse::before{animation:none}}");
pub const LINE: &str = ".ot-gr-line{background:var(--gr),var(--gr) 0 100%/100% .075em no-repeat;-webkit-background-clip:text,padding-box;background-clip:text,padding-box;background-origin:padding-box}@media print{.ot-gr-line{background:none;text-decoration:underline}}";
pub const FRAME: &str = ".ot-gr-frame{position:relative;display:inline-block;max-width:100%;padding:.28em .85em .32em;border-radius:99em;background:color-mix(in oklab,currentColor 4%,transparent)}.ot-gr-frame::after{content:\"\";position:absolute;inset:0;padding:1.5px;border-radius:inherit;background:var(--gr);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);pointer-events:none}";
pub const ICON: &str = ".ot-gr-icon{display:inline-block;width:1.05em;height:1.05em;margin-inline-end:.34em;vertical-align:-.16em;background:var(--gr);mask:var(--gr-m) center/contain no-repeat}@media print{.ot-gr-icon{background:currentColor}}@media(forced-colors:active){.ot-gr-icon{background:CanvasText;forced-color-adjust:none}}";
pub const DEEP: &str = ".ot-gr-deep{filter:drop-shadow(0 .018em 0 var(--gr-e)) drop-shadow(0 .018em 0 var(--gr-e)) drop-shadow(0 .018em 0 var(--gr-e)) drop-shadow(0 .06em .05em rgb(0 0 0/.35))}@media print{.ot-gr-deep{filter:none}}";
pub const CAST: &str = ".ot-gr-cast{filter:drop-shadow(0 .08em .12em color-mix(in oklab,var(--gr-e) 45%,transparent))}@media print{.ot-gr-cast{filter:none}}";
pub const PICTURE: &str = ".ot-gr-pic{background:var(--gr) center/cover,currentColor;background-color:currentColor;-webkit-background-clip:text;background-clip:text}@media print{.ot-gr-pic{background:none}}";
pub const PAN: (&str, &str) = ("@keyframes ot-gr-pan{to{background-position:100% 100%}}", ".ot-gr-pan{background-size:170% auto;background-position:0 0;animation:ot-gr-pan var(--gr-s,14s) ease-in-out infinite alternate}");
pub const GRAIN: &str = ".ot-gr-grain{background:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='160'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.85' numOctaves='2'/%3E%3CfeColorMatrix values='0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 .9 -.35'/%3E%3C/filter%3E%3Crect width='160' height='160' filter='url(%23n)'/%3E%3C/svg%3E\"),var(--gr);-webkit-background-clip:text;background-clip:text}";
pub const POINT: (&str, &str) = ("@property --gr-x{syntax:\"<percentage>\";inherits:true;initial-value:50%}", ".ot-gr-point{position:relative;display:inline-block;max-width:100%;transition:--gr-x .5s cubic-bezier(.2,.8,.3,1)}.ot-gr-point>i{position:absolute;inset:-.2em 0;display:grid;grid-template-columns:repeat(8,1fr)}\
.ot-gr-point:has(>i>:nth-child(1):hover){--gr-x:3%}.ot-gr-point:has(>i>:nth-child(2):hover){--gr-x:18%}.ot-gr-point:has(>i>:nth-child(3):hover){--gr-x:31%}.ot-gr-point:has(>i>:nth-child(4):hover){--gr-x:44%}.ot-gr-point:has(>i>:nth-child(5):hover){--gr-x:56%}.ot-gr-point:has(>i>:nth-child(6):hover){--gr-x:69%}.ot-gr-point:has(>i>:nth-child(7):hover){--gr-x:82%}.ot-gr-point:has(>i>:nth-child(8):hover){--gr-x:97%}\
@media(prefers-reduced-motion:reduce){.ot-gr-point{transition:none}}");
pub const PIECES: &str = ".ot-gr-cut b{font-weight:inherit;white-space:nowrap}.ot-gr-cut i{font-style:inherit}.ot-gr-said{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap;user-select:none}.ot-gr-cut{position:relative}";
pub const HOLLOW: &str = ".ot-gr-hollow i{-webkit-text-fill-color:color-mix(in srgb,#000 var(--gr-d),#fff);-webkit-text-stroke:calc(var(--gr-o,.022em)*2) currentColor;paint-order:stroke fill}@media print{.ot-gr-hollow i{-webkit-text-fill-color:#fff}}@media(forced-colors:active){.ot-gr-hollow{mix-blend-mode:normal!important}.ot-gr-hollow i{-webkit-text-fill-color:Canvas}}";
pub const WAVE: (&str, &str) = (
    "@keyframes ot-gr-wave{0%,40%,to{translate:0 0}20%{translate:0 -.18em}}",
    ".ot-gr-wave i{display:inline-block;white-space:pre;animation:ot-gr-wave var(--gr-s,2.4s) ease-in-out infinite}.ot-gr-wave:hover i{animation-play-state:paused}",
);
