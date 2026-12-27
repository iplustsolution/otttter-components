use crate::kit::cx;
use crate::kit::entry::{Check, Tell, PAPER};
use crate::kit::field::{shell, Field};
use crate::kit::form::{Choice, POP_MOTION, POP_SURFACE, POP_UNDER};
use crate::kit::picks::Picks;
use crate::{Color, Look, Num, Radius, Visual};

pub const MOST: usize = 12;
const CELL: f64 = 1.9;
const TEXT: [&str; 5] = ["text-base", "text-lg", "text-xl sm:text-2xl", "text-2xl sm:text-3xl", "text-3xl sm:text-4xl"];
const HERO: &str = "text-4xl sm:text-5xl";
const PRESS: [&str; 5] = ["min-h-9 text-xs", "min-h-10 text-sm", "min-h-11 text-sm", "min-h-12 text-base", "min-h-14 text-lg"];
const KEYS: [&str; 5] = ["[--tp-key:2.75rem]", "[--tp-key:3rem]", "[--tp-key:3.25rem]", "[--tp-key:3.75rem]", "[--tp-key:4.25rem]"];
const INKS: &str = "[--tp-red:#dc2626] [--tp-green:#047857] [--tp-amber:#b45309] [--tp-soft:#57534e] [--tp-ink:#1c1917] [--tp-line:rgb(28_25_23/0.14)] [--tp-key-bg:#fff] [--tp-key-edge:rgb(28_25_23/0.18)] dark:[--tp-red:#f87171] dark:[--tp-green:#34d399] dark:[--tp-amber:#fbbf24] dark:[--tp-soft:#a8a29e] dark:[--tp-ink:#fafaf9] dark:[--tp-line:rgb(255_255_255/0.16)] dark:[--tp-key-bg:#292524] dark:[--tp-key-edge:#000]";
const SKINS: [&str; 9] = ["glow", "neon", "beam", "aurora", "holo", "cyber", "clay", "crystal", "orbit"];
const MOTIONS: [&str; 9] = ["pop", "flip", "drop", "slide", "blur", "spin", "zoom", "fade", "none"];
const RUNS: [&str; 12] = ["123456789012", "987654321098", "abcdefghijkl", "2580", "0852", "1470", "0741", "3690", "0963", "1379", "1397", "7931"];

const BASE: &str = ".ot-tp{position:relative;display:grid;grid-template-columns:minmax(0,1fr);width:max-content;max-width:100%;min-width:min(100%,15rem);gap:.625rem}.ot-tp>*{min-width:0}.ot-tp[data-center]{justify-items:center}\
.ot-tp-line{display:flex;align-items:center;gap:.4rem;width:0;min-width:100%;min-height:1.25rem;font-size:.8125rem;line-height:1.25rem;color:var(--tp-soft)}.ot-tp-line svg{width:1rem;height:1rem;flex:none}\
.ot-tp[data-center] .ot-tp-line{justify-content:center;text-align:center}.ot-tp-line[data-tone=bad]{color:var(--tp-red);font-weight:500}.ot-tp-line[data-tone=good]{color:var(--tp-green);font-weight:500}.ot-tp-line[data-tone=warn]{color:var(--tp-amber);font-weight:500}\
.ot-tp-top{display:flex;align-items:center;gap:.75rem;width:0;min-width:100%}.ot-tp[data-center] .ot-tp-top{justify-content:center}\
.ot-tp-sent{display:flex;flex-wrap:wrap;align-items:center;gap:.15rem .45rem;width:0;min-width:100%;font-size:.8125rem;line-height:1.35rem;color:var(--tp-soft)}.ot-tp[data-center] .ot-tp-sent{justify-content:center}.ot-tp-sent b{color:var(--tp-ink);font-weight:600;overflow-wrap:anywhere}.ot-tp-sent svg{width:1rem;height:1rem}\
.ot-tp-link{position:relative;display:inline-flex;align-items:center;gap:.4rem;min-height:1.75rem;border-radius:.5rem;padding:0 .4rem;margin:0 -.4rem;font-size:.8125rem;font-weight:600;color:var(--tp-ink);cursor:pointer;transition:background-color .2s,color .2s,scale .2s}.ot-tp-link:hover{background:color-mix(in oklab,var(--tp-ink) 8%,transparent)}.ot-tp-link:active{scale:.96}.ot-tp-link:focus-visible{outline:2px solid currentColor;outline-offset:1px}\
.ot-tp-link:disabled{cursor:default;color:var(--tp-soft);font-weight:500;background:none;scale:1}.ot-tp-link svg{width:1rem;height:1rem;flex:none}@media(pointer:coarse){.ot-tp-link::after{content:\"\";position:absolute;inset:-.5rem 0}}\
.ot-tp-case{position:relative;display:flex;align-items:center;gap:.4em;max-width:100%}.ot-tp-case>.ot-tp-row{flex:0 1 auto;min-width:0}\
.ot-tp-fix{flex:none;font-weight:600;color:var(--tp-soft)}.ot-tp-tools{display:flex;flex:none;gap:.125rem;font-size:1rem}\
.ot-tp-row{container-type:inline-size;position:relative;font-variant-numeric:tabular-nums}\
.ot-tp-input{position:absolute;inset:-.25rem 0;z-index:1;width:100%;border:0;background:transparent;color:transparent;-webkit-text-fill-color:transparent;caret-color:transparent;font-size:16px;text-indent:-100vw;outline:none;cursor:text}.ot-tp-input::selection{background:transparent}.ot-tp-input:autofill{transition:background-color 1s 99999s}.ot-tp-input:disabled{cursor:not-allowed}\
.ot-tp-cells,.ot-tp-group{display:flex;min-width:0}.ot-tp-cells{position:relative;z-index:2;pointer-events:none}.ot-tp-group{position:relative}\
.ot-tp-cell{position:relative;isolation:isolate;display:grid;flex:1 1 0;min-width:0;place-items:center;line-height:1;font-weight:600;transition:border-color .2s,background-color .2s,box-shadow .2s}.ot-tp-cell[data-filled=true]{pointer-events:auto;cursor:text}\
.ot-tp-cell>*{grid-area:1/1}.ot-tp-char,.ot-tp-out,.ot-tp-hold{font-style:normal;font-weight:inherit}.ot-tp-hold{color:var(--tp-soft);opacity:.55;font-weight:500}.ot-tp-out{opacity:0}\
.ot-tp-disc{width:.42em;height:.42em;border-radius:50%;background:currentColor}\
.ot-tp-caret{display:none;width:2px;height:52%;border-radius:2px;background:currentColor}.ot-tp-row:focus-within .ot-tp-caret,.ot-tp[data-pad] .ot-tp-caret{display:block}:is(.ot-tp-row:focus-within,.ot-tp[data-pad]) [data-on=true]>.ot-tp-hold{opacity:0}\
.ot-tp-split{display:grid;place-items:center;min-width:0;color:var(--tp-soft)}.ot-tp-split[data-plain]::after{content:\"\";width:46%;height:2px;border-radius:2px;background:currentColor;opacity:.6}\
.ot-tp-frame{position:absolute;inset-block:0;z-index:3;border:2px solid currentColor;pointer-events:none;opacity:0;background:color-mix(in oklab,currentColor 5%,transparent);box-shadow:0 0 0 .2rem color-mix(in oklab,currentColor 18%,transparent)}.ot-tp-row:focus-within>.ot-tp-frame,.ot-tp[data-pad] .ot-tp-frame{opacity:1}\
.ot-tp:is([data-phase=checking],[data-phase=good],[data-phase=locked],[data-phase=expired],[data-off]) :is(.ot-tp-frame,.ot-tp-caret){opacity:0!important}\
.ot-tp:is([data-phase=wrong],[data-bad]) .ot-box{border-color:var(--tp-red)}.ot-tp:is([data-phase=wrong],[data-bad]) .ot-tp-frame{color:var(--tp-red)}.ot-tp[data-phase=wrong] .ot-tp-char{color:var(--tp-red)}\
.ot-tp[data-phase=good] .ot-box{border-color:var(--tp-green)}.ot-tp[data-phase=good] .ot-tp-char{color:var(--tp-green)}.ot-tp[data-phase=good] .ot-box{background-image:linear-gradient(color-mix(in oklab,var(--tp-green) 9%,transparent),color-mix(in oklab,var(--tp-green) 16%,transparent))}.ot-tp[data-phase=wrong] .ot-box{background-image:linear-gradient(color-mix(in oklab,var(--tp-red) 5%,transparent),color-mix(in oklab,var(--tp-red) 10%,transparent))}.ot-tp[data-phase=good] :is(.ot-tp-ring,.ot-tp-bar){opacity:0}\
.ot-tp:is([data-phase=locked],[data-phase=expired],[data-off]) .ot-tp-case{opacity:.5}\
.ot-tp-lit{position:absolute;inset:0;border-radius:inherit;pointer-events:none;opacity:0;background:color-mix(in oklab,currentColor 20%,transparent);box-shadow:inset 0 0 0 2px currentColor,0 .35em 1em -.35em currentColor}\
.ot-tp-scan{position:absolute;inset:-.35rem auto -.35rem 0;z-index:3;width:18%;pointer-events:none;border-right:2px solid currentColor;background:linear-gradient(90deg,transparent,color-mix(in oklab,currentColor 32%,transparent));filter:drop-shadow(0 0 .35rem currentColor)}\
.ot-tp-ring{position:relative;display:inline-flex;flex:none;align-items:center;gap:.35rem;margin-left:auto;font-size:.8125rem;font-weight:600;font-variant-numeric:tabular-nums;color:var(--tp-soft)}.ot-tp[data-center] .ot-tp-ring{margin-left:0}.ot-tp-ring[data-low]{color:var(--tp-red)}.ot-tp-ring svg,.ot-tp-link .ot-tp-dial{width:1.125rem;height:1.125rem;rotate:-90deg}\
.ot-tp-dial circle{fill:none;stroke:currentColor;stroke-width:4}.ot-tp-dial circle:first-child{opacity:.2}.ot-tp-dial circle:last-child{stroke-dasharray:100}\
.ot-tp-bar{height:3px;width:100%;border-radius:9px;overflow:hidden;background:var(--tp-line)}.ot-tp-bar>i{display:block;height:100%;border-radius:inherit;background:currentColor;transform-origin:0 50%}\
.ot-tp-foot{display:flex;flex-wrap:wrap;align-items:center;gap:.25rem 1.25rem;width:0;min-width:100%}.ot-tp[data-center] .ot-tp-foot{justify-content:center}\
.ot-tp-go{display:inline-flex;align-items:center;justify-content:center;gap:.5rem;width:100%;padding:0 1.25rem;font-weight:600;cursor:pointer;transition:scale .2s,filter .2s,opacity .2s,background-color .2s;box-shadow:inset 0 1px 0 rgb(255 255 255/.25),0 .5rem 1.1rem -.6rem rgb(0 0 0/.6)}.ot-tp-go:hover{filter:brightness(1.08)}.ot-tp-go:active{scale:.98}.ot-tp-go:focus-visible{outline:2px solid;outline-offset:2px}.ot-tp-go[aria-disabled=true]{opacity:.55;cursor:not-allowed}.ot-tp-go svg{width:1.15em;height:1.15em}\
.ot-tp-steps{display:inline-flex;gap:.3rem;margin-left:auto}.ot-tp-steps>i{width:.5rem;height:.4rem;border-radius:9px;background:var(--tp-line);transition:width .3s,background-color .3s}.ot-tp-steps>[data-on=true]{width:1.4rem;background:currentColor}\
@keyframes ot-tp-blink{50%{opacity:0}}@keyframes ot-tp-pop{from{scale:.2;opacity:0}55%{scale:1.22}}@keyframes ot-tp-flip{from{transform:perspective(6em) rotateX(-100deg);opacity:0}60%{transform:perspective(6em) rotateX(16deg)}}@keyframes ot-tp-drop{from{translate:0 -75%;opacity:0}55%{translate:0 9%}}@keyframes ot-tp-slide{from{translate:55% 0;opacity:0}}@keyframes ot-tp-blur{from{filter:blur(.35em);scale:1.6;opacity:0}}@keyframes ot-tp-spin{from{rotate:-160deg;scale:.3;opacity:0}}@keyframes ot-tp-zoom{from{scale:2.4;opacity:0}}@keyframes ot-tp-fade{from{opacity:0}}\
@keyframes ot-tp-out{from{opacity:.9}to{opacity:0;scale:.35;translate:0 45%;filter:blur(.1em)}}@keyframes ot-tp-lit{0%,55%,to{opacity:0}18%{opacity:1}}@keyframes ot-tp-scan{from{left:-18%}to{left:100%}}@keyframes ot-tp-wave{40%{translate:0 -16%}}\
@keyframes ot-tp-odd{15%,55%{translate:-.4rem 0}35%,75%{translate:.4rem 0}}@keyframes ot-tp-even{15%,55%{translate:-.4rem 0}35%,75%{translate:.4rem 0}}@keyframes ot-tp-drain{to{stroke-dashoffset:100}}@keyframes ot-tp-thin{to{transform:scaleX(0)}}@keyframes ot-tp-say{from{opacity:0;translate:0 -.3rem}}@keyframes ot-tp-tick{from{stroke-dasharray:40;stroke-dashoffset:40}to{stroke-dasharray:40;stroke-dashoffset:0}}\
@media(prefers-reduced-motion:no-preference){.ot-tp-caret{animation:ot-tp-blink 1.1s steps(1) infinite}.ot-tp-frame{transition:left .34s cubic-bezier(.3,1.35,.4,1),width .34s cubic-bezier(.3,1.35,.4,1),opacity .2s,color .2s}\
.ot-tp-char[data-new]{animation:ot-tp-pop .32s cubic-bezier(.3,1.2,.4,1) backwards}.ot-tp-out{animation:ot-tp-out .3s ease-in}.ot-tp-cells[data-burst=true] .ot-tp-char{animation-delay:calc(var(--i)*55ms)}\
.ot-tp-cells[data-motion=flip] .ot-tp-char[data-new]{animation-name:ot-tp-flip;animation-duration:.45s}.ot-tp-cells[data-motion=drop] .ot-tp-char[data-new]{animation-name:ot-tp-drop;animation-duration:.38s}.ot-tp-cells[data-motion=slide] .ot-tp-char[data-new]{animation-name:ot-tp-slide}.ot-tp-cells[data-motion=blur] .ot-tp-char[data-new]{animation-name:ot-tp-blur;animation-duration:.4s}.ot-tp-cells[data-motion=spin] .ot-tp-char[data-new]{animation-name:ot-tp-spin;animation-duration:.42s}.ot-tp-cells[data-motion=zoom] .ot-tp-char[data-new]{animation-name:ot-tp-zoom}.ot-tp-cells[data-motion=fade] .ot-tp-char[data-new]{animation-name:ot-tp-fade}.ot-tp-cells[data-motion=none] :is(.ot-tp-char[data-new],.ot-tp-out){animation:none}\
.ot-tp-cells[data-burst=true] .ot-tp-cell[data-filled=true],.ot-tp[data-phase=good]:not([data-morph]) .ot-tp-cell{animation:ot-tp-wave .5s calc(var(--i)*55ms) ease-out}.ot-tp-lit{animation:ot-tp-lit 1.3s calc(var(--i)*95ms) ease-in-out infinite}.ot-tp-scan{animation:ot-tp-scan 1.15s cubic-bezier(.5,.1,.5,.9) infinite alternate}\
.ot-tp-case[data-shake=odd]{animation:ot-tp-odd .42s ease-out}.ot-tp-case[data-shake=even]{animation:ot-tp-even .42s ease-out}.ot-tp-line>*{animation:ot-tp-say .25s ease-out}.ot-tp-mark svg *{animation:ot-tp-tick .5s ease-out}}\
@media(prefers-reduced-motion:reduce){.ot-tp-lit{opacity:.6}.ot-tp-scan{left:41%}}\
.ot-tp-dial circle:last-child{animation:ot-tp-drain var(--tp-for,60s) linear both}.ot-tp-bar>i{animation:ot-tp-thin var(--tp-for,60s) linear both}.ot-tp:is([data-phase=good],[data-phase=checking]) :is(.ot-tp-ring circle,.ot-tp-bar>i){animation-play-state:paused}";
const DOTS: &str = ".ot-tp-cells[data-layout=dots] .ot-tp-cell::before{content:\"\";grid-area:1/1;width:.5em;height:.5em;border-radius:50%;box-shadow:inset 0 0 0 2px var(--tp-soft);opacity:.55;transition:opacity .2s,scale .2s}.ot-tp-cells[data-layout=dots] .ot-tp-cell[data-filled=true]::before{opacity:0;scale:1.6}.ot-tp .ot-tp-cells[data-layout=dots] :is(.ot-tp-caret,.ot-tp-hold){display:none}.ot-tp-cells[data-layout=dots] .ot-tp-disc{width:.62em;height:.62em}.ot-tp-cells[data-layout=dots]~.ot-tp-frame{border:0;background:none;box-shadow:none}.ot-tp-cells[data-layout=dots]~.ot-tp-frame::after{content:\"\";position:absolute;inset:auto 34% 4%;height:3px;border-radius:9px;background:currentColor}";
const LINES: &str = ".ot-tp-cells:is([data-layout=ticket],[data-layout=serial],[data-layout=capsule]) .ot-tp-cell::after{content:\"\";position:absolute;inset:auto 22% 13%;height:2px;border-radius:9px;background:currentColor;opacity:.22;transition:opacity .2s,scale .2s}.ot-tp-cells .ot-tp-cell[data-filled=true]::after{opacity:0;scale:0 1}";
const CAPSULE: &str = ".ot-tp-case[data-whole]{padding:.18em .5em}.ot-tp-case[data-whole] .ot-tp-frame{inset-block:.12em}";
const TICKET: &str = ".ot-tp .ot-tp-case[data-whole=ticket]{padding:.42em .95em;border:0;border-radius:.42em;background:none;box-shadow:none;filter:drop-shadow(0 .3em .5em rgb(0 0 0/.16))}.ot-tp-paper{position:absolute;inset:0;z-index:-1;border-radius:inherit;background:repeating-linear-gradient(115deg,transparent 0 7px,color-mix(in oklab,currentColor 5%,transparent) 7px 8px),linear-gradient(120deg,color-mix(in oklab,currentColor 20%,var(--ot-p)),color-mix(in oklab,currentColor 7%,var(--ot-p)));mask:radial-gradient(circle at 0 50%,transparent .38em,#000 .4em) 0 0/51% 100% no-repeat,radial-gradient(circle at 100% 50%,transparent .38em,#000 .4em) 100% 0/51% 100% no-repeat}.ot-tp-case[data-whole=ticket] .ot-tp-split::after{content:\"\";width:0;height:108%;border:0;border-left:2px dashed var(--tp-soft);border-radius:0;background:none;opacity:.6}";
const CLAY: &str = ".ot-tp :is(.ot-tp-cell,.ot-tp-group)[data-entry~=clay]{border-radius:.62em}.ot-tp-row>.ot-tp-frame{border-radius:calc(100cqw*var(--tp-f)*.62)}";
const SERIAL: &str = ".ot-tp-cells[data-layout=serial] .ot-tp-group{border-radius:.28em;border-color:var(--tp-line);background:linear-gradient(180deg,color-mix(in oklab,var(--tp-ink) 14%,var(--ot-p)),color-mix(in oklab,var(--tp-ink) 5%,var(--ot-p)) 45%,color-mix(in oklab,var(--tp-ink) 16%,var(--ot-p)));box-shadow:inset 0 1px 0 rgb(255 255 255/var(--ot-g,.9)),inset 0 -2px 4px rgb(0 0 0/.12),0 .3em .7em -.35em rgb(0 0 0/.5)}.ot-tp-cells[data-layout=serial] :is(.ot-tp-char,.ot-tp-hold){text-shadow:0 1px 0 rgb(255 255 255/var(--ot-g,.9)),0 -1px 0 rgb(0 0 0/.18)}";
const JOINED: &str = ".ot-tp-cells[data-layout=joined] .ot-tp-cell+.ot-tp-cell::before{content:\"\";position:absolute;inset:0 auto 0 0;width:1px;background:var(--tp-line)}";
const MORPH: &str = ".ot-tp-disk{position:absolute;inset:0;z-index:4;display:grid;place-items:center;pointer-events:none}.ot-tp-disk>span{display:grid;height:100%;aspect-ratio:1;place-items:center;border-radius:50%;color:#fff;background:linear-gradient(160deg,#10b981,#047857);box-shadow:inset 0 1px 0 rgb(255 255 255/.4),0 .6rem 1.4rem -.5rem #059669}.ot-tp-disk svg{width:55%;height:55%;stroke-width:3}\
.ot-tp[data-phase=good][data-morph] :is(.ot-tp-cell,.ot-tp-split,.ot-tp-fix,.ot-tp-paper){opacity:0}.ot-tp[data-phase=good][data-morph] :is(.ot-tp-group,.ot-tp-case[data-whole]){border-color:transparent;background:none;box-shadow:none}.ot-tp[data-phase=good][data-morph] .ot-tp-group>.ot-e{opacity:0}\
@keyframes ot-tp-fold{45%{translate:var(--c) 0;scale:.8;opacity:1}to{translate:var(--c) 0;scale:.3;opacity:0}}@keyframes ot-tp-disk{from{scale:0;box-shadow:0 0 0 0 #10b981}60%{scale:1.12}to{box-shadow:0 0 0 1.4rem transparent}}\
@media(prefers-reduced-motion:no-preference){.ot-tp[data-phase=good][data-morph] .ot-tp-cell{animation:ot-tp-fold .6s cubic-bezier(.5,0,.3,1)}.ot-tp-disk>span{animation:ot-tp-disk .6s .42s cubic-bezier(.3,1.3,.5,1) backwards}.ot-tp-disk svg *{animation:ot-tp-tick .45s .75s ease-out backwards}}";
const PAD: &str = ".ot-tp-pad{display:grid;gap:.6rem;justify-content:center;width:100%;padding-top:.35rem}.ot-tp-pad[data-cols='3']{grid-template-columns:repeat(3,minmax(0,calc(var(--tp-key)*1.45)))}.ot-tp-pad[data-cols='4']{grid-template-columns:repeat(4,minmax(0,calc(var(--tp-key)*1.2)))}.ot-tp-pad[data-cols='7']{gap:.35rem;grid-template-columns:repeat(7,minmax(0,var(--tp-key)))}\
.ot-tp-key{position:relative;display:grid;place-content:center;justify-items:center;height:var(--tp-key);border-radius:1rem;font-size:calc(var(--tp-key)*.42);font-weight:600;line-height:1;color:var(--tp-ink);background:var(--tp-key-bg);border:1px solid var(--tp-line);box-shadow:inset 0 1px 0 rgb(255 255 255/.12),0 3px 0 var(--tp-key-edge),0 .6rem 1rem -.6rem rgb(0 0 0/.35);cursor:pointer;user-select:none;touch-action:manipulation;overflow:hidden}\
.ot-tp-pad[data-cols='7'] .ot-tp-key{height:max(2.75rem,calc(var(--tp-key)*.85));border-radius:.7rem;font-size:1.05rem}.ot-tp-key small{margin-top:.25rem;font-size:.5625rem;font-weight:600;letter-spacing:.14em;color:var(--tp-soft)}.ot-tp-key svg{width:1.35rem;height:1.35rem}.ot-tp-key[data-plain]{background:none;border-color:transparent;box-shadow:none;color:var(--tp-soft)}.ot-tp-key[data-plain]:hover{color:var(--tp-ink)}.ot-tp-key:last-child{grid-column-end:-1}\
.ot-tp-key::after{content:\"\";position:absolute;inset:0;background:radial-gradient(circle,color-mix(in oklab,var(--tp-ink) 26%,transparent),transparent 70%);opacity:0;scale:.4}.ot-tp-key:hover:not(:disabled){border-color:color-mix(in oklab,var(--tp-ink) 30%,transparent)}.ot-tp-key[data-plain]:hover:not(:disabled){border-color:transparent}.ot-tp-key:active:not(:disabled){translate:0 3px;box-shadow:inset 0 1px 0 rgb(255 255 255/.12),0 0 0 var(--tp-key-edge)}.ot-tp-key[data-plain]:active:not(:disabled){box-shadow:none}.ot-tp-key:active:not(:disabled)::after{opacity:1;scale:1.3;transition:none}.ot-tp-key:focus-visible{outline:2px solid var(--tp-ink);outline-offset:2px}.ot-tp-key:disabled{opacity:.4;cursor:not-allowed}\
@keyframes ot-tp-deal{from{opacity:0;scale:.6;rotate:-8deg}}@media(prefers-reduced-motion:no-preference){.ot-tp-key{transition:translate .12s,box-shadow .12s,border-color .2s,color .2s}.ot-tp-key::after{transition:opacity .45s,scale .45s}.ot-tp-pad[data-dealt] .ot-tp-key:not([data-plain]){animation:ot-tp-deal .32s cubic-bezier(.3,1.3,.5,1) backwards}.ot-tp-pad[data-dealt] .ot-tp-key:nth-child(3n+2){animation-delay:40ms}.ot-tp-pad[data-dealt] .ot-tp-key:nth-child(3n){animation-delay:80ms}}";

props! {
    Otp [
        "letters", "mask", "disabled", "underline", "autofocus", "required",
        "digits", "alpha", "hex", "cased",
        "joined", "circles", "dots", "capsule", "ticket", "serial", "big", "center",
        "glow", "neon", "beam", "aurora", "holo", "cyber", "clay", "crystal", "orbit",
        "peek", "clear", "paste", "scan", "morph", "keep", "keypad", "shuffle", "confirm", "strength", "strong",
        "readonly", "loading", "submit", "haptic", "sound",
    ] {
        length: Num,
        label: String,
        hint: String,
        error: String,
        value: String,
        name: String,
        input_class: String,
        box_class: String,
        label_class: String,
        groups: String,
        separator: String,
        only: String,
        placeholder: String,
        prefix: String,
        mask_after: Num,
        motion: String,
        check: Check,
        done: Tell,
        wait: Num,
        loading: bool,
        status: String,
        good: String,
        attempts: Num,
        lock: Num,
        expires: Num,
        timer: String,
        expired: Tell,
        resend: Tell,
        resend_after: Num,
        channels: Picks,
        channel: String,
        onchannel: Tell,
        sent_to: String,
        edit: Tell,
        button: String,
        unlock: Tell,
        unlock_icon: Visual,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Digits,
    Both,
    Alpha,
    Hex,
    Only(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Apart,
    Joined,
    Dots,
    Capsule,
    Ticket,
    Serial,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Again,
    Checking,
    Good,
    Wrong,
    Locked,
    Expired,
}

impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Phase::Idle | Phase::Again => "idle",
            Phase::Checking => "checking",
            Phase::Good => "good",
            Phase::Wrong => "wrong",
            Phase::Locked => "locked",
            Phase::Expired => "expired",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub length: usize,
    pub kind: Kind,
    pub cased: bool,
    pub prefix: String,
    pub confirm: bool,
    pub strong: bool,
    pub checks: bool,
    pub attempts: usize,
    pub lock: f64,
    pub expires: f64,
    pub again: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edit {
    pub text: String,
    pub at: Option<usize>,
    pub burst: bool,
    pub back: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub at: Option<usize>,
    pub all: bool,
    pub burst: bool,
    pub strokes: u32,
    pub turns: [u32; MOST],
    pub gone: Vec<(usize, char)>,
    pub seen: Option<usize>,
    pub peek: bool,
    pub phase: Phase,
    pub why: Option<String>,
    pub falls: u32,
    pub nudges: u32,
    pub tries: usize,
    pub dones: u32,
    pub first: Option<String>,
    pub clock: f64,
    pub ends: Option<f64>,
    pub frees: Option<f64>,
    pub again: Option<f64>,
    pub sent: u32,
    pub thanks: bool,
    pub fresh: bool,
    pub keys: Vec<char>,
    pub channel: String,
    pub said: String,
}

fn plain_digit(c: char) -> char {
    let base = match c {
        '\u{0660}'..='\u{0669}' => 0x0660,
        '\u{06F0}'..='\u{06F9}' => 0x06F0,
        '\u{0966}'..='\u{096F}' => 0x0966,
        '\u{FF10}'..='\u{FF19}' => 0xFF10,
        _ => return c,
    };
    char::from_digit(c as u32 - base, 10).unwrap_or(c)
}

impl Plan {
    pub fn takes(&self, c: char) -> Option<char> {
        let c = plain_digit(c);
        let sized = |c: char| if self.cased { c } else { c.to_ascii_uppercase() };
        match &self.kind {
            Kind::Digits => c.is_ascii_digit().then_some(c),
            Kind::Both => c.is_ascii_alphanumeric().then(|| sized(c)),
            Kind::Alpha => c.is_ascii_alphabetic().then(|| sized(c)),
            Kind::Hex => c.is_ascii_hexdigit().then(|| sized(c)),
            Kind::Only(set) => [c, c.to_ascii_uppercase(), c.to_ascii_lowercase()].into_iter().find(|c| set.contains(*c)),
        }
    }

    pub fn clean(&self, typed: &str) -> String {
        typed.chars().filter_map(|c| self.takes(c)).take(self.length).collect()
    }

    fn worded(&self) -> bool {
        match &self.kind {
            Kind::Digits => false,
            Kind::Only(set) => set.chars().any(char::is_alphabetic),
            _ => true,
        }
    }

    fn bare<'a>(&self, word: &'a str) -> &'a str {
        let head = word.get(..self.prefix.len()).unwrap_or_default();
        if !self.prefix.is_empty() && head.eq_ignore_ascii_case(&self.prefix) {
            &word[head.len()..]
        } else {
            word
        }
    }

    pub fn paste(&self, text: &str) -> String {
        let words: Vec<Option<(String, bool)>> = text
            .split_whitespace()
            .map(|word| {
                let word = self.bare(word.trim_start_matches(|c: char| !c.is_alphanumeric()));
                let loose: Vec<char> = word.chars().filter(|c| c.is_alphanumeric()).collect();
                let kept: String = loose.iter().filter_map(|c| self.takes(*c)).collect();
                (kept.chars().count() == loose.len() && !loose.is_empty()).then(|| (kept, !loose.iter().any(|c| c.is_lowercase())))
            })
            .collect();
        let worded = self.worded();
        let mut best: Option<((bool, bool, bool), String)> = None;
        for start in 0..words.len() {
            let (mut whole, mut loud) = (String::new(), true);
            for (count, word) in words[start..].iter().enumerate() {
                let Some((kept, upper)) = word else { break };
                whole.push_str(kept);
                loud &= upper;
                let size = whole.chars().count();
                if size > self.length {
                    break;
                }
                if size == self.length {
                    let rank = (worded && whole.chars().any(|c| c.is_ascii_digit()), worded && loud, count == 0);
                    if best.as_ref().map_or(true, |(top, _)| rank > *top || (worded && rank == *top)) {
                        best = Some((rank, whole.clone()));
                    }
                    break;
                }
            }
        }
        best.map_or_else(|| self.clean(self.bare(text.trim())), |(_, whole)| whole)
    }

    fn put(&self, now: &str, at: Option<usize>, fresh: &str) -> Edit {
        let mut all: Vec<char> = now.chars().collect();
        let mut spot = at.unwrap_or(all.len());
        let count = fresh.chars().count();
        for c in fresh.chars() {
            if spot >= self.length {
                break;
            }
            if spot < all.len() {
                all[spot] = c;
            } else {
                all.push(c);
            }
            spot += 1;
        }
        Edit { at: (spot < all.len()).then_some(spot), text: all.into_iter().collect(), burst: count > 1, back: false }
    }

    pub fn back(&self, now: &str, at: Option<usize>, ahead: bool) -> Edit {
        let mut all: Vec<char> = now.chars().collect();
        let spot = at.filter(|at| *at < all.len());
        match spot {
            Some(spot) => {
                all.remove(spot);
            }
            None if !ahead => {
                all.pop();
            }
            None => {}
        }
        let next = spot.map(|spot| if ahead { spot } else { spot.saturating_sub(1) }).filter(|next| *next < all.len());
        Edit { text: all.into_iter().collect(), at: next, burst: false, back: true }
    }

    pub fn press(&self, now: &str, at: Option<usize>, c: char) -> Edit {
        self.takes(c).map_or_else(|| Edit { text: now.to_string(), at, ..Edit::default() }, |c| self.put(now, at, &c.to_string()))
    }

    pub fn drop_in(&self, now: &str, at: Option<usize>, text: &str) -> Edit {
        let found = self.paste(text);
        let whole = found.chars().count() == self.length || (at.is_none() && now.chars().count() == self.length);
        if found.is_empty() {
            Edit { text: now.to_string(), at, ..Edit::default() }
        } else if whole {
            Edit { text: found, at: None, burst: true, back: false }
        } else {
            self.put(now, at, &found)
        }
    }

    pub fn edit(&self, now: &str, run: (Option<usize>, bool), was: &str, native: &str) -> Edit {
        let (at, all) = run;
        let (old, new): (Vec<char>, Vec<char>) = (was.chars().collect(), native.chars().collect());
        let same = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
        let tail = old[same..].iter().rev().zip(new[same..].iter().rev()).take_while(|(a, b)| a == b).count();
        let removed = old.len() - same - tail;
        let added: String = new[same..new.len() - tail].iter().collect();
        let count = added.chars().count();
        if all || removed > 1 || (removed == 1 && count > 0) {
            let text = self.paste(native);
            return Edit { at: None, burst: text.chars().count() > 1, back: text.is_empty(), text };
        }
        match (removed, count) {
            (1, _) => self.back(now, at, false),
            (_, 1) => added.chars().next().map_or_else(Edit::default, |c| self.press(now, at, c)),
            (_, 0) => Edit { text: now.to_string(), at, ..Edit::default() },
            _ => self.drop_in(now, at, &added),
        }
    }

    pub fn step(&self, now: &str, at: Option<usize>, key: &str) -> Option<usize> {
        let size = now.chars().count();
        let spot = at.unwrap_or_else(|| size.min(self.length - 1));
        match key {
            "ArrowLeft" => Some(spot.saturating_sub(1)),
            "ArrowRight" => Some(spot + 1),
            "Home" | "ArrowUp" => Some(0),
            _ => None,
        }
        .filter(|next| *next < size)
    }

    pub fn active(&self, now: &str, at: Option<usize>) -> usize {
        at.unwrap_or_else(|| now.chars().count()).min(self.length - 1)
    }

    pub fn full(&self, now: &str) -> bool {
        now.chars().count() == self.length
    }

    pub fn pad(&self) -> Vec<char> {
        match &self.kind {
            Kind::Digits => "1234567890".chars().collect(),
            Kind::Hex => "123456789ABCDEF0".chars().collect(),
            Kind::Alpha => ('A'..='Z').collect(),
            Kind::Both => ('0'..='9').chain('A'..='Z').collect(),
            Kind::Only(set) => set.chars().collect(),
        }
    }

    pub fn columns(&self) -> usize {
        match self.pad().len() {
            0..=10 => 3,
            11..=16 => 4,
            _ => 7,
        }
    }
}

pub fn dealt(mut keys: Vec<char>, bytes: &[u8]) -> Vec<char> {
    for (at, four) in (1..keys.len()).rev().zip(bytes.chunks_exact(4)) {
        let roll = four.iter().fold(0usize, |sum, byte| (sum << 8 | usize::from(*byte)) & 0xFFFF_FFFF);
        keys.swap(at, roll % (at + 1));
    }
    keys
}

pub fn under(key: char) -> Option<&'static str> {
    let at = key.to_digit(10)?.checked_sub(2)? as usize;
    ["ABC", "DEF", "GHI", "JKL", "MNO", "PQRS", "TUV", "WXYZ"].get(at).copied()
}

pub fn weak(text: &str) -> Option<&'static str> {
    let low = text.to_ascii_lowercase();
    let all: Vec<char> = low.chars().collect();
    let size = all.len();
    if size < 3 {
        return None;
    }
    if all.iter().all(|c| *c == all[0]) {
        return Some("The same character again and again is easy to guess");
    }
    if RUNS.iter().any(|run| run.contains(&low)) {
        return Some("Characters in a row are easy to guess");
    }
    if size >= 4 && (1..=size / 2).any(|part| size % part == 0 && all.chunks(part).all(|chunk| *chunk == all[..part])) {
        return Some("A repeating pattern is easy to guess");
    }
    if size == 4 && (low.starts_with("19") || low.starts_with("20")) {
        return Some("A year is easy to guess");
    }
    all.windows(3).any(|three| three[0] == three[1] && three[1] == three[2]).then_some("Three of the same in a row are easy to guess")
}

pub fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn spoken(seconds: f64) -> String {
    let seconds = seconds.max(0.0).round() as u64;
    let named = |count: u64, name: &str| format!("{count} {name}{}", if count == 1 { "" } else { "s" });
    match (seconds / 60, seconds % 60) {
        (0, rest) => named(rest, "second"),
        (minutes, 0) => named(minutes, "minute"),
        (minutes, rest) => format!("{} {}", named(minutes, "minute"), named(rest, "second")),
    }
}

pub fn channel(value: &str) -> Option<(Visual, &'static str, &'static str)> {
    Some(match value.to_ascii_lowercase().as_str() {
        "sms" | "text" => (crate::icons::message_square().into(), "Text message", "Code sent by text message to"),
        "email" | "mail" => (crate::icons::mail().into(), "Email", "Code sent by email to"),
        "call" | "phone" => (crate::icons::phone().into(), "Phone call", "We are calling"),
        "whatsapp" => (crate::icons::message_circle().into(), "WhatsApp", "Code sent on WhatsApp to"),
        "app" | "authenticator" => (crate::icons::smartphone().into(), "Authenticator app", "Open your authenticator app"),
        _ => return None,
    })
}

pub fn dressed(picks: &Picks) -> Vec<Choice> {
    let dress = |one: &Choice| match channel(&one.value) {
        Some((icon, title, _)) => Choice {
            icon: one.icon.clone().or(Some(icon)),
            text: if one.text == one.value { title.to_string() } else { one.text.clone() },
            ..one.clone()
        },
        None => one.clone(),
    };
    picks.0.iter().map(dress).collect()
}

fn whole(num: Option<Num>) -> usize {
    num.map_or(0, |num| num.get().clamp(0.0, 1e6) as usize)
}

fn seconds(num: Option<Num>) -> f64 {
    num.map_or(0.0, |num| num.get().clamp(0.0, 1e7))
}

impl Run {
    pub fn start(plan: &Plan, channel: String) -> Run {
        Run { keys: plan.pad(), channel, ..Run::default() }
    }

    pub fn left(&self, until: Option<f64>) -> u64 {
        until.map_or(0, |until| ((until - self.clock) / 1000.0).ceil().max(0.0) as u64)
    }

    pub fn wind(&mut self, plan: &Plan, now: f64) {
        let after = |seconds: f64| (seconds > 0.0).then_some(now + seconds * 1000.0);
        self.clock = now;
        self.ends = after(plan.expires);
        self.again = after(plan.again);
    }

    pub fn ticking(&self) -> bool {
        [self.ends.filter(|_| self.phase != Phase::Good), self.frees, self.again].into_iter().flatten().any(|until| until > self.clock)
    }

    pub fn tick(&self, now: f64) -> Option<Run> {
        let next = Run { clock: now, ..self.clone() };
        let seen = |run: &Run| [run.ends, run.frees, run.again].map(|until| run.left(until));
        (seen(&next) != seen(self)).then(|| next.freed())
    }

    fn freed(mut self) -> Run {
        if self.phase == Phase::Locked && self.frees.is_some_and(|until| until <= self.clock) {
            self.phase = Phase::Idle;
            self.frees = None;
            self.tries = 0;
            self.why = None;
        }
        self
    }

    pub fn take(&mut self, old: &str, edit: &Edit) {
        let (was, now): (Vec<char>, Vec<char>) = (old.chars().collect(), edit.text.chars().collect());
        self.at = edit.at;
        self.all = false;
        self.burst = edit.burst;
        self.strokes = self.strokes.wrapping_add(1);
        self.gone = if now.len() < was.len() && was.starts_with(&now) { was.iter().copied().enumerate().skip(now.len()).collect() } else { Vec::new() };
        if !edit.back {
            for (at, c) in now.iter().enumerate().filter(|(at, c)| was.get(*at) != Some(*c)) {
                self.turns[at] = self.turns[at].wrapping_add(1);
                self.seen = (!edit.burst && !c.is_whitespace()).then_some(at);
            }
        }
        if old != edit.text {
            self.fresh = true;
            self.why = None;
            if matches!(self.phase, Phase::Wrong | Phase::Good) {
                self.phase = Phase::Idle;
            }
        }
    }

    pub fn wipe(&mut self, old: &str) {
        let (why, phase, fresh) = (self.why.take(), self.phase, self.fresh);
        self.take(old, &Edit { back: true, ..Edit::default() });
        self.why = why;
        self.phase = phase;
        self.fresh = fresh;
    }

    pub fn fall(&mut self, plan: &Plan, why: Option<String>, counts: bool, now: f64) {
        self.falls = self.falls.wrapping_add(1);
        self.phase = Phase::Wrong;
        self.why = why;
        self.fresh = false;
        self.at = None;
        if counts {
            self.tries += 1;
            if plan.attempts > 0 && self.tries >= plan.attempts {
                self.phase = Phase::Locked;
                self.clock = now;
                self.frees = (plan.lock > 0.0).then_some(now + plan.lock * 1000.0);
            }
        }
    }

    pub fn finish(&mut self, plan: &Plan, text: &str, now: f64) -> bool {
        if plan.strong && self.first.is_none() {
            if let Some(why) = weak(text) {
                self.fall(plan, Some(why.to_string()), false, now);
                return false;
            }
        }
        if plan.confirm {
            match self.first.take() {
                None => {
                    self.phase = Phase::Again;
                    return false;
                }
                Some(first) if first != text => {
                    self.fall(plan, Some("The two do not match. Start again".to_string()), false, now);
                    return false;
                }
                Some(_) => {}
            }
        }
        if plan.checks {
            self.phase = Phase::Checking;
            return false;
        }
        if plan.confirm {
            self.phase = Phase::Good;
        }
        self.fresh = false;
        self.dones = self.dones.wrapping_add(1);
        true
    }

    pub fn nudge(&mut self, plan: &Plan) {
        self.nudges = self.nudges.wrapping_add(1);
        self.why = Some(format!("Enter all {} characters", plan.length));
    }

    pub fn resend(&mut self, plan: &Plan, now: f64) {
        self.wind(plan, now);
        self.sent = self.sent.wrapping_add(1);
        self.thanks = true;
        self.phase = Phase::Idle;
        self.why = None;
        self.first = None;
        self.frees = None;
        self.tries = 0;
        self.fresh = true;
    }

    pub fn shake(&self) -> Option<&'static str> {
        match self.falls.wrapping_add(self.nudges) {
            0 => None,
            count if count % 2 == 1 => Some("odd"),
            _ => Some("even"),
        }
    }
}

fn split_up(pattern: &str) -> Vec<usize> {
    pattern.split(|c: char| !c.is_ascii_digit()).filter_map(|part| part.parse::<usize>().ok()).filter(|part| *part > 0).collect()
}

pub struct Spots {
    pub groups: Vec<usize>,
    pub gap: f64,
    pub split: f64,
}

impl Spots {
    pub fn total(&self) -> f64 {
        let cells: usize = self.groups.iter().sum();
        cells as f64 + (cells - self.groups.len()) as f64 * self.gap + (self.groups.len() - 1) as f64 * self.split
    }

    pub fn wide(&self, group: usize) -> f64 {
        group as f64 + (group - 1) as f64 * self.gap
    }

    pub fn lefts(&self) -> Vec<f64> {
        let mut left = 0.0;
        let mut all = Vec::new();
        for group in &self.groups {
            for at in 0..*group {
                all.push(left);
                left += 1.0 + if at + 1 < *group { self.gap } else { self.split };
            }
        }
        all
    }
}

impl<N> Otp<N> {
    pub fn size(&self) -> usize {
        let grouped: usize = self.groups.as_deref().map(|pattern| split_up(pattern).iter().sum()).unwrap_or_default();
        self.length.map_or(if grouped > 0 { grouped.min(MOST) } else { 6 }, |length| length.get().clamp(1.0, MOST as f64) as usize)
    }

    pub fn clean(letters: bool, length: usize, typed: &str) -> String {
        Otp::<()> { look: Look { words: if letters { vec!["letters"] } else { Vec::new() }, ..Look::default() }, length: Some(length.into()), ..Otp::default() }.plan().clean(typed)
    }

    pub fn plan(&self) -> Plan {
        let look = &self.look;
        let kind = match &self.only {
            Some(only) => Kind::Only(only.chars().filter(|c| !c.is_whitespace()).collect()),
            None if look.has("letters") => Kind::Both,
            None if look.has("alpha") => Kind::Alpha,
            None if look.has("hex") => Kind::Hex,
            None => Kind::Digits,
        };
        Plan {
            length: self.size(),
            kind,
            cased: look.has("cased"),
            prefix: self.prefix.clone().unwrap_or_default(),
            confirm: look.has("confirm"),
            strong: look.has("strong"),
            checks: self.check.is_some(),
            attempts: whole(self.attempts),
            lock: seconds(self.lock),
            expires: seconds(self.expires),
            again: if self.resend.is_some() { seconds(self.resend_after) } else { 0.0 },
        }
    }

    pub fn layout(&self) -> Layout {
        [("ticket", Layout::Ticket), ("serial", Layout::Serial), ("capsule", Layout::Capsule), ("dots", Layout::Dots), ("joined", Layout::Joined)]
            .into_iter()
            .find(|(word, _)| self.look.has(word))
            .map_or(Layout::Apart, |(_, layout)| layout)
    }

    pub fn spots(&self) -> Spots {
        let size = self.size();
        let mut left = size;
        let mut groups: Vec<usize> = split_up(self.groups.as_deref().unwrap_or_default())
            .into_iter()
            .map(|group| {
                let group = group.min(left);
                left -= group;
                group
            })
            .filter(|group| *group > 0)
            .collect();
        if left > 0 {
            groups.push(left);
        }
        let gap = match self.layout() {
            Layout::Joined | Layout::Serial => 0.0,
            Layout::Capsule | Layout::Ticket => 0.08,
            Layout::Dots => 0.02,
            Layout::Apart if size > 8 => 0.1,
            Layout::Apart => 0.2,
        };
        Spots { groups, gap, split: if size > 8 { 0.42 } else { 0.62 } }
    }

    pub fn phase(&self, run: &Run) -> Phase {
        if run.phase == Phase::Locked {
            return Phase::Locked;
        }
        if crate::kit::field::waits(self.loading, &self.look) == Some(true) || run.phase == Phase::Checking {
            return Phase::Checking;
        }
        let told = match self.status.as_deref().unwrap_or_default() {
            "checking" => Phase::Checking,
            "good" => Phase::Good,
            "wrong" if !run.fresh => Phase::Wrong,
            "locked" => Phase::Locked,
            "expired" => Phase::Expired,
            _ => run.phase,
        };
        if matches!(told, Phase::Idle | Phase::Again | Phase::Wrong) && run.ends.is_some_and(|until| until <= run.clock) {
            return Phase::Expired;
        }
        told
    }

    pub fn off(&self) -> bool {
        self.look.has("disabled")
    }

    pub fn frozen(&self, phase: Phase) -> bool {
        self.off() || self.look.has("readonly") || !matches!(phase, Phase::Idle | Phase::Wrong)
    }

    pub fn eases(&self) -> bool {
        self.look.has("mask") || self.mask_after.is_some()
    }

    pub fn shows(&self, run: &Run, at: usize) -> bool {
        !self.eases() || run.peek || (self.mask_after.is_some() && run.seen == Some(at))
    }

    pub fn hold(&self, at: usize) -> Option<String> {
        let all: Vec<char> = self.placeholder.as_deref()?.chars().collect();
        all.get(at).or_else(|| if all.len() == 1 { all.first() } else { None }).filter(|c| !c.is_whitespace()).map(char::to_string)
    }

    pub fn motion_name(&self) -> &'static str {
        MOTIONS.into_iter().find(|name| Some(*name) == self.motion.as_deref()).unwrap_or("pop")
    }

    pub fn root_class(&self) -> String {
        let look = &self.look;
        cx(&["ot-tp [anchor-scope:--ot]", INKS, PAPER, look.pick(KEYS), if look.has("crystal") { "[--tp-soft:currentColor] dark:[--tp-soft:currentColor] [--tp-ink:currentColor] dark:[--tp-ink:currentColor]" } else { "" }])
    }

    fn mold(&self) -> Look {
        let mut look = self.look.clone();
        if look.has("circles") {
            look.radius = Some(Radius::Full);
        }
        look
    }

    fn panel(&self, extra: &str) -> String {
        crate::tw(&shell(&self.mold()), Some(&cx(&["ot-box isolate h-auto w-auto min-w-0 gap-0 px-0", extra])))
    }

    pub fn case_class(&self) -> String {
        let look = &self.look;
        let text = if look.has("big") { HERO } else { look.pick(TEXT) };
        let ink = if look.has("crystal") { "text-inherit" } else { "text-stone-900 dark:text-white" };
        match self.layout() {
            Layout::Capsule | Layout::Ticket => cx(&["ot-tp-case font-mono", ink, &crate::tw(&self.panel(if look.radius.is_none() { "rounded-full" } else { "" }), Some(text))]),
            _ => cx(&["ot-tp-case font-mono", ink, text]),
        }
    }

    pub fn row_class(&self) -> String {
        self.look.finish("ot-tp-row group/otp")
    }

    pub fn input_classes(&self) -> String {
        crate::tw(&cx(&["ot-tp-input", if self.eases() { "[-webkit-text-security:disc]" } else { "" }]), self.input_class.as_deref())
    }

    pub fn group_class(&self) -> String {
        match self.layout() {
            Layout::Joined | Layout::Serial => cx(&["ot-tp-group", &self.panel("")]),
            _ => "ot-tp-group".to_string(),
        }
    }

    pub fn box_classes(&self) -> String {
        let size = "h-[calc(100cqw*var(--tp-h))] text-[length:calc(100cqw*var(--tp-f))]";
        let base = if self.layout() == Layout::Apart { crate::tw(&self.panel(""), Some(size)) } else { size.to_string() };
        cx(&["ot-tp-cell", &crate::tw(&base, self.box_class.as_deref())])
    }

    pub fn frame_class(&self) -> String {
        let look = self.mold();
        let radius = if look.has("underline") {
            "!border-x-0 !border-t-0 !bg-transparent !shadow-none"
        } else if look.has("cyber") {
            "!rounded-none !border-0 !bg-transparent !shadow-[0_0.3em_1em_-0.3em_currentColor]"
        } else {
            match self.layout() {
                Layout::Capsule | Layout::Ticket => look.radius_or(Radius::Lg).class(),
                Layout::Joined | Layout::Serial if look.radius == Some(Radius::Full) => "rounded-xl",
                _ => look.radius_or(Radius::Lg).class(),
            }
        };
        cx(&["ot-tp-frame", radius, self.tint()])
    }

    pub fn tint(&self) -> &'static str {
        if self.look.has("crystal") && self.look.color.is_none() {
            return "text-inherit";
        }
        self.look.tone_or(Color::Primary).text
    }

    fn field(&self) -> Field<()> {
        let mut look = self.mold();
        look.words.retain(|word| SKINS.contains(word));
        Field { look, ..Field::default() }
    }

    pub fn marks(&self) -> Option<String> {
        self.field().marks()
    }

    pub fn skins(&self) -> Vec<String> {
        self.field().layers().into_iter().map(|bit| bit.class).collect()
    }

    pub fn sheet(&self, uid: &str) -> String {
        let spots = self.spots();
        let (total, lefts) = (spots.total(), spots.lefts());
        let layout = self.layout();
        let tall = if self.look.has("circles") || layout == Layout::Dots { 1.0 } else { 1.16 };
        let me = format!(".ot-tp-{uid}");
        let mut all = String::from(BASE);
        let marks = self.marks();
        if marks.is_some() {
            all.push_str(&self.field().sheet().replace(":focus-within>.ot-e", ":is(:focus-within,.ot-tp-row:focus-within [data-on=true])>.ot-e"));
        }
        for (wanted, css) in [
            (layout == Layout::Dots, DOTS),
            (matches!(layout, Layout::Capsule | Layout::Ticket), CAPSULE),
            (matches!(layout, Layout::Capsule | Layout::Ticket | Layout::Serial), LINES),
            (layout == Layout::Ticket, TICKET),
            (layout == Layout::Serial, SERIAL),
            (layout == Layout::Joined, JOINED),
            (self.look.has("clay"), CLAY),
            (self.look.has("morph"), MORPH),
            (self.look.has("keypad"), PAD),
        ] {
            if wanted {
                all.push_str(css);
            }
        }
        all.push_str(&format!("{me} .ot-tp-row{{width:{:.3}em;--tp-h:{:.4};--tp-f:{:.4}}}", total * CELL, tall / total, 0.56 / total));
        all.push_str(&format!("{me} .ot-tp-gap{{flex:{} 1 0}}{me} .ot-tp-split{{flex:{} 1 0}}", spots.gap, spots.split));
        for (at, group) in spots.groups.iter().enumerate() {
            all.push_str(&format!("{me} [data-group=\"{at}\"]{{flex:{:.3} 1 0}}", spots.wide(*group)));
        }
        for (at, left) in lefts.iter().enumerate() {
            all.push_str(&format!(
                "{me} [data-i=\"{at}\"]{{--i:{at};--c:{:.1}%}}{me} [data-at=\"{at}\"]{{left:{:.3}%;width:{:.3}%}}",
                (total / 2.0 - left - 0.5) * 100.0,
                left / total * 100.0,
                100.0 / total,
            ));
        }
        all.push_str(&format!("{me} [data-at=all]{{left:0;width:100%}}{me} .ot-tp-ring,{me} .ot-tp-bar{{--tp-for:{}s}}{me} .ot-tp-link{{--tp-for:{}s}}", seconds(self.expires), seconds(self.resend_after)));
        all
    }

    pub fn whole_name(&self) -> Option<&'static str> {
        match self.layout() {
            Layout::Capsule => Some("capsule"),
            Layout::Ticket => Some("ticket"),
            _ => None,
        }
    }

    pub fn layout_name(&self) -> &'static str {
        match self.layout() {
            Layout::Apart => "apart",
            Layout::Joined => "joined",
            Layout::Dots => "dots",
            Layout::Capsule => "capsule",
            Layout::Ticket => "ticket",
            Layout::Serial => "serial",
        }
    }

    pub fn go_class(&self) -> String {
        let look = &self.look;
        cx(&["ot-tp-go", look.pick(PRESS), look.radius_or(Radius::Lg).class(), look.tone_or(Color::Primary).solid])
    }

    pub fn menu_class(&self) -> String {
        crate::tw(&cx(&[POP_UNDER, POP_MOTION, POP_SURFACE]), Some("text-sm supports-[anchor-scope:all]:min-w-64"))
    }

    pub fn keyboard(&self, plan: &Plan) -> &'static str {
        if self.look.has("keypad") {
            "none"
        } else if plan.worded() {
            "text"
        } else {
            "numeric"
        }
    }

    pub fn pattern(&self, plan: &Plan) -> Option<&'static str> {
        match plan.kind {
            Kind::Digits => Some("[0-9]*"),
            Kind::Both => Some("[A-Za-z0-9]*"),
            Kind::Alpha => Some("[A-Za-z]*"),
            Kind::Hex => Some("[A-Fa-f0-9]*"),
            Kind::Only(_) => None,
        }
    }

    pub fn title(&self, run: &Run) -> Option<String> {
        match (&self.label, run.first.is_some()) {
            (Some(label), true) => Some(format!("{label}: once more")),
            (label, _) => label.clone(),
        }
    }

    pub fn says(&self, plan: &Plan, run: &Run, phase: Phase, text: &str) -> Option<(&'static str, String)> {
        if let Some(error) = &self.error {
            return Some(("bad", error.clone()));
        }
        let left = plan.attempts.saturating_sub(run.tries);
        match phase {
            Phase::Checking => return Some(("hint", "Checking the code…".into())),
            Phase::Good => return Some(("good", self.good.clone().unwrap_or_else(|| if plan.confirm { "All set".into() } else { "Code accepted".into() }))),
            Phase::Expired => return Some(("warn", "This code has expired".into())),
            Phase::Locked => {
                return Some(("bad", match run.frees {
                    Some(_) => format!("Too many tries. Wait {}", clock(run.left(run.frees))),
                    None => "Too many tries. This code is locked".into(),
                }))
            }
            Phase::Wrong => {
                let why = run.why.clone().unwrap_or_else(|| "That code is not right".into());
                let more = if plan.attempts > 0 && run.tries > 0 { format!(". {left} {} left", if left == 1 { "try" } else { "tries" }) } else { String::new() };
                return Some(("bad", format!("{why}{more}")));
            }
            Phase::Idle | Phase::Again => {}
        }
        if let Some(why) = &run.why {
            return Some(("warn", why.clone()));
        }
        if self.look.has("strength") && run.first.is_none() && !text.is_empty() {
            if let Some(why) = weak(text) {
                return Some(("warn", why.into()));
            }
            if plan.full(text) {
                return Some(("good", "No simple pattern found".into()));
            }
        }
        if run.first.is_some() {
            return Some(("hint", "Enter it once more to confirm".into()));
        }
        self.hint.clone().map(|hint| ("hint", hint))
    }

    pub fn sign(&self, phase: Phase, tone: &str) -> Option<Visual> {
        match (phase, tone) {
            (Phase::Locked, _) => Some(crate::icons::lock_keyhole().into()),
            (Phase::Expired, _) => Some(crate::icons::timer().into()),
            (_, "good") => Some(crate::icons::check().into()),
            _ => None,
        }
    }

    pub fn talks(&self) -> bool {
        self.check.is_some() || self.status.is_some() || self.loading.is_some() || self.button.is_some() || self.expires.is_some() || ["confirm", "strength", "strong"].iter().any(|word| self.look.has(word))
    }

    pub fn speech(&self, plan: &Plan, run: &Run, phase: Phase) -> Option<String> {
        match phase {
            Phase::Locked if run.frees.is_some() => Some(format!("Too many tries. Wait {}", spoken(plan.lock))),
            Phase::Idle | Phase::Again => run.first.as_ref().map(|_| "Enter it once more to confirm".to_string()),
            _ => self.says(plan, run, phase, "").map(|(_, words)| words),
        }
    }

    pub fn route(&self, run: &Run) -> Option<(Visual, String, Option<String>)> {
        let known = channel(&run.channel);
        if self.sent_to.is_none() && known.is_none() {
            return None;
        }
        let (icon, _, words) = known.unwrap_or_else(|| (crate::icons::send().into(), "", "Code sent to"));
        let to = self.sent_to.clone().filter(|_| !matches!(run.channel.as_str(), "app" | "authenticator"));
        Some((icon, words.to_string(), to))
    }
}

pub const DIAL: &str = "<svg class=\"ot-tp-dial\" viewBox=\"0 0 36 36\" aria-hidden=\"true\"><circle cx=\"18\" cy=\"18\" r=\"15.9155\"/><circle cx=\"18\" cy=\"18\" r=\"15.9155\"/></svg>";

#[macro_export]
macro_rules! otp {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __code = $b;
        $crate::__otp!($p __code [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __code = state($p.value.take().unwrap_or_default());
        $crate::__otp!($p __code [$($a)*])
    }};
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start otp Otp; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start otp Otp; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __otp {
    ($p:ident $code:ident []) => {{
        #[allow(unused_mut)]
        fn __draw(mut __p: $crate::kit::Otp<Node>, __code: State<::std::string::String>) -> Node {
            $crate::__otp!(@draw __p __code [])
        }
        __draw($p, $code)
    }};
    ($p:ident $code:ident $a:tt) => { $crate::__otp!(@draw $p $code $a) };
    (@draw $p:ident $code:ident [$($a:tt)*]) => {$crate::kit::entry::stage(|| {
        let __uid = uid();
        let __id = $p.look.id_with("otp", &__uid);
        let __hint_id = ::std::format!("{__id}-hint");
        let __plan = ::std::rc::Rc::new($p.plan());
        let __run: State<$crate::kit::code::Run> = state($crate::kit::code::Run::start(&__plan, $p.channel.clone().unwrap_or_default()));
        let __raw: State<::core::option::Option<::std::string::String>> = state(::core::option::Option::None);
        let __native = keep(::std::string::String::new());
        let __text = __plan.clean(&$code.get());
        let __now = __run.get();
        let __phase = $p.phase(&__now);
        let (__off, __frozen) = ($p.off(), $p.frozen(__phase));
        let __finish: ::std::rc::Rc<dyn Fn(&str)> = {
            let (__plan, __done) = (::std::rc::Rc::clone(&__plan), $p.done.clone());
            ::std::rc::Rc::new(move |__text: &str| {
                let mut __next = __run.get();
                let __passed = __next.finish(&__plan, __text, time::now());
                __run.set(__next);
                if let ::core::option::Option::Some(__done) = __done.as_ref().filter(|_| __passed) {
                    __done(__text.to_string());
                }
            })
        };
        let __put: ::std::rc::Rc<dyn Fn($crate::kit::code::Edit)> = {
            let (__plan, __finish) = (::std::rc::Rc::clone(&__plan), ::std::rc::Rc::clone(&__finish));
            let (__waits, __haptic, __sound) = ($p.button.is_some(), $p.look.has("haptic"), $p.look.has("sound"));
            ::std::rc::Rc::new(move |__edit: $crate::kit::code::Edit| {
                let __old = __plan.clean(&$code.get());
                __run.update(|__run| __run.take(&__old, &__edit));
                if __edit.text == __old {
                    return;
                }
                $code.set(__edit.text.clone());
                if __haptic {
                    vibrate::pulse(10);
                }
                if __sound {
                    audio::play(&audio::Tone { frequency: if __edit.back { 320.0 } else { 620.0 }, milliseconds: 35, volume: 0.06, ..::core::default::Default::default() });
                }
                if !__waits && !__edit.back && __plan.full(&__edit.text) {
                    __finish(&__edit.text);
                }
            })
        };
        $crate::__tp_life!($p $code __id __plan __run __raw __now __phase __text);
        let __sheet = $p.sheet(&__uid);
        let __tint = $p.tint();
        let __top: ::std::vec::Vec<Node> = $crate::kit::entry::stage(|| $crate::__tp_top!($p __id __plan __run __now __tint));
        let __says = $p.says(&__plan, &__now, __phase, &__text);
        let __bad = __says.as_ref().is_some_and(|(__tone, _)| *__tone == "bad");
        let __case: Node = $crate::kit::entry::stage(|| $crate::__tp_case!($p $code __id __plan __run __raw __native __now __phase __text __frozen __bad __put __finish __tint (__says.is_some().then(|| __hint_id.clone())) [$($a)*]));
        let __quiet = $p.error.is_none();
        let __line = (__says.is_some() || $p.talks()).then(|| p![
            class: "ot-tp-line", id: __hint_id.clone(), data-tone: __says.as_ref().map(|(__tone, _)| *__tone), role: (!__quiet).then_some("alert"),
            __says.map(|(__tone, __words)| ::std::vec![
                span![class: "ot-tp-mark inline-flex empty:hidden", aria-hidden: "true", $p.sign(__phase, __tone).map(|__icon| $crate::__vis!(__icon))],
                span![__words],
            ]),
        ]);
        let __pad: ::core::option::Option<Node> = $p.look.has("keypad").then(|| $crate::kit::entry::stage(|| $crate::__tp_pad!($p $code __id __plan __run __now __text __frozen __put)));
        let __foot: ::std::vec::Vec<Node> = $crate::kit::entry::stage(|| $crate::__tp_foot!($p $code __id __plan __run __now __phase __text __off __finish));
        div![class: "grid w-full min-w-0 grid-cols-[minmax(0,1fr)] justify-items-start data-[center=true]:justify-items-center", data-center: $p.look.has("center").then_some("true"),
            tag!("style", __sheet),
            div![
                class: ::std::format!("ot-tp-{__uid} {}", $p.root_class()), data-phase: __phase.name(), data-center: $p.look.has("center").then_some("true"), data-morph: $p.look.has("morph").then_some("true"),
                data-pad: $p.look.has("keypad").then_some("true"), data-off: __off.then_some("true"), data-bad: (__bad && !__quiet).then_some("true"),
                __top, __case, __line, __pad, __foot,
                span![class: "sr-only", role: "status", __now.said.clone()],
            ],
        ]
    }) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tp_life {
    ($p:ident $code:ident $id:ident $plan:ident $run:ident $raw:ident $now:ident $phase:ident $text:ident) => {
        effect($raw.get(), move || match $raw.get() {
            ::core::option::Option::Some(__held) if __held.is_empty() => drop(timer::after(0, move || $raw.set(::core::option::Option::None))),
            ::core::option::Option::Some(_) => $raw.set(::core::option::Option::None),
            ::core::option::Option::None => {}
        });
        {
            let __plan = ::std::rc::Rc::clone(&$plan);
            let (__shuffle, __keys) = ($p.look.has("shuffle"), $now.falls.wrapping_add($now.dones).wrapping_add($now.sent));
            effect((__plan.expires.to_bits(), __plan.again.to_bits()), move || $run.update(|__run| __run.wind(&__plan, time::now())));
            let __plan = ::std::rc::Rc::clone(&$plan);
            effect((__shuffle, __keys), move || if __shuffle {
                let __keys = $crate::kit::code::dealt(__plan.pad(), &crypto::random_bytes(160));
                $run.update(|__run| __run.keys = __keys);
            });
        }
        effect_with_cleanup($now.ticking(), {
            let __on = $now.ticking();
            move || {
                let __watch = __on.then(|| timer::every(250, move || {
                    let __time = time::now();
                    if let ::core::option::Option::Some(__next) = $run.with(|__run| __run.tick(__time)) {
                        $run.set(__next);
                    }
                }));
                move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
            }
        });
        {
            let __ears = $p.expired.clone();
            let __over = $phase == $crate::kit::code::Phase::Expired;
            effect(__over, move || if let ::core::option::Option::Some(__ears) = __ears.filter(|_| __over) { __ears(::std::string::String::new()) });
            let (__plan, __told, __mounted) = (::std::rc::Rc::clone(&$plan), $p.status.clone(), keep(false));
            effect((__told.clone(), $now.dones), move || {
                if __mounted.get() && __told.as_deref() == ::core::option::Option::Some("wrong") {
                    $run.update(|__run| __run.fall(&__plan, ::core::option::Option::None, true, time::now()));
                }
                __mounted.set(true);
            });
        }
        {
            let (__step, __plan, __check, __done, __id) = ($now.phase, ::std::rc::Rc::clone(&$plan), $p.check.clone(), $p.done.clone(), $id.clone());
            let __wait = match __step {
                $crate::kit::code::Phase::Again => ::core::option::Option::Some(420),
                $crate::kit::code::Phase::Checking => ::core::option::Option::Some($p.wait.map_or(500, |__wait| __wait.get().clamp(0.0, 60000.0) as u32)),
                $crate::kit::code::Phase::Wrong | $crate::kit::code::Phase::Locked if !$p.look.has("keep") => ::core::option::Option::Some(800),
                _ => ::core::option::Option::None,
            };
            let __refocus = !$p.look.has("keypad") && __step != $crate::kit::code::Phase::Locked;
            effect_with_cleanup((__step, $now.falls), move || {
                let __watch = __wait.map(|__wait| timer::after(__wait, move || {
                    let __text = __plan.clean(&$code.get());
                    if __step == $crate::kit::code::Phase::Checking {
                        let __why = __check.as_ref().and_then(|__check| __check(&__text));
                        let __fine = __why.is_none();
                        $run.update(|__run| if __fine {
                            __run.phase = $crate::kit::code::Phase::Good;
                            __run.dones = __run.dones.wrapping_add(1);
                        } else {
                            __run.fall(&__plan, __why, true, time::now());
                        });
                        if let ::core::option::Option::Some(__done) = __done.as_ref().filter(|_| __fine) {
                            __done(__text);
                        }
                        return;
                    }
                    if __text.is_empty() || $run.with(|__run| __run.fresh && __run.phase == $crate::kit::code::Phase::Wrong) {
                        return;
                    }
                    $run.update(|__run| {
                        __run.wipe(&__text);
                        if __step == $crate::kit::code::Phase::Again {
                            __run.first = ::core::option::Option::Some(__text);
                            __run.phase = $crate::kit::code::Phase::Idle;
                        }
                    });
                    $code.set(::std::string::String::new());
                    if __refocus {
                        page::focus(&__id);
                    }
                }));
                move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
            });
        }
        {
            let __later = $p.mask_after.map(|__wait| __wait.get().clamp(0.0, 60000.0) as u32);
            effect_with_cleanup($now.strokes, move || {
                let __gone = timer::after(400, move || if $run.with(|__run| !__run.gone.is_empty()) { $run.update(|__run| __run.gone.clear()) });
                let __hide = __later.map(|__wait| timer::after(__wait, move || if $run.with(|__run| __run.seen.is_some()) { $run.update(|__run| __run.seen = ::core::option::Option::None) }));
                move || {
                    __gone.stop();
                    if let ::core::option::Option::Some(__hide) = __hide {
                        __hide.stop();
                    }
                }
            });
            effect_with_cleanup($now.sent, move || {
                let __thanks = timer::after(2600, move || if $run.with(|__run| __run.thanks) { $run.update(|__run| __run.thanks = false) });
                move || __thanks.stop()
            });
        }
        {
            let (__speech, __size, __length) = ($p.speech(&$plan, &$now, $phase), $text.chars().count(), $plan.length);
            let __mounted = keep(false);
            effect(($phase, $now.falls, $now.first.is_some()), move || {
                if __mounted.get() {
                    $run.update(|__run| __run.said = __speech.unwrap_or_default());
                }
                __mounted.set(true);
            });
            let __calm = $phase == $crate::kit::code::Phase::Idle && $now.strokes > 0 && __size > 0;
            effect_with_cleanup((__size, __calm), move || {
                let __words = if __size == __length { "All characters entered".to_string() } else { ::std::format!("{__size} of {__length} entered") };
                let __watch = __calm.then(|| timer::after(1500, move || $run.update(|__run| __run.said = __words)));
                move || if let ::core::option::Option::Some(__watch) = __watch { __watch.stop() }
            });
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tp_top {
    ($p:ident $id:ident $plan:ident $run:ident $now:ident $tint:ident) => {{
        let mut __all: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        let __left = if $now.ends.is_some() { $now.left($now.ends) } else { $plan.expires as u64 };
        let __low = __left <= 10;
        let __style = $p.timer.take().unwrap_or_else(|| "ring".into());
        let __turn = u64::from($now.sent) * 2 + u64::from($now.ends.is_some());
        let __timer = ($plan.expires > 0.0).then(|| span![
            class: "ot-tp-ring", data-low: __low.then_some("true"), role: "timer", aria-live: "off", aria-label: "Time left for this code",
            (__style == "ring").then(|| keyed(__turn, span![class: $crate::kit::cx(&["inline-flex", $tint]), aria-hidden: "true", markup($crate::kit::code::DIAL)])),
            $crate::kit::code::clock(__left),
        ]);
        let __steps = $p.look.has("confirm").then(|| span![class: $crate::kit::cx(&["ot-tp-steps", $tint]), aria-hidden: "true", i![data-on: "true"], i![data-on: $now.first.is_some().to_string()]]);
        let __title = $p.title(&$now);
        if __title.is_some() || __timer.is_some() || __steps.is_some() {
            __all.push(div![class: "ot-tp-top",
                __title.map(|__title| label![class: $crate::kit::form::label_classes(&$p.look, $p.label_class.as_deref()), "for": $id.clone(), __title, $p.look.has("required").then(|| span![class: "text-red-500", aria-hidden: "true", "*"])]),
                __steps, __timer,
            ]);
        }
        if __style == "bar" && $plan.expires > 0.0 {
            __all.push(div![class: $crate::kit::cx(&["ot-tp-bar", $tint]), aria-hidden: "true", keyed(__turn, i![])]);
        }
        if let ::core::option::Option::Some((__icon, __words, __to)) = $p.route(&$now) {
            let __edit = $p.edit.take();
            __all.push(div![class: "ot-tp-sent",
                $crate::__icon!(::core::option::Option::Some(__icon), "inline-flex"),
                span![__words, " ", __to.map(|__to| b![__to])],
                __edit.map(|__edit| button![class: "ot-tp-link", "type": "button", onclick: move |_| __edit(::std::string::String::new()), markup($crate::icons::pencil().to_string()), "Change"]),
            ]);
        }
        __all
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tp_case {
    ($p:ident $code:ident $id:ident $plan:ident $run:ident $raw:ident $native:ident $now:ident $phase:ident $text:ident $frozen:ident $bad:ident $put:ident $finish:ident $tint:ident ($hint:expr) [$($a:tt)*]) => {{
        let __active = $plan.active(&$text, $now.at);
        let __chars: ::std::vec::Vec<char> = $text.chars().collect();
        let __spots = $p.spots();
        let (__marks, __skins) = ($p.marks(), $p.skins());
        let __apart = $p.layout() == $crate::kit::code::Layout::Apart;
        let __grouped = ::core::matches!($p.layout(), $crate::kit::code::Layout::Joined | $crate::kit::code::Layout::Serial);
        let __layers = || __skins.iter().map(|__class| span![class: __class.clone(), aria-hidden: "true"]).collect::<::std::vec::Vec<Node>>();
        let (__cell, __group_class) = ($p.box_classes(), $p.group_class());
        let __lit = $phase == $crate::kit::code::Phase::Checking && !$p.look.has("scan");
        let __draw = |__at: usize| -> Node {
            let (__filled, __shows, __id) = (__chars.get(__at).copied(), $p.shows(&$now, __at), $id.clone());
            let __turn = $now.turns[__at];
            let __face = if __shows { "ot-tp-char" } else { "ot-tp-char ot-tp-disc" };
            let __inside: ::core::option::Option<Node> = match __filled {
                ::core::option::Option::Some(__c) => ::core::option::Option::Some(keyed((__turn, __shows), b![class: __face, data-new: (__turn > 0).then_some("true"), __shows.then(|| __c.to_string())])),
                ::core::option::Option::None => $p.hold(__at).filter(|_| __at != __active || $phase != $crate::kit::code::Phase::Idle || !$p.look.has("autofocus")).map(|__hold| i![class: "ot-tp-hold", __hold]),
            };
            let __out = $now.gone.iter().find(|(__spot, _)| *__spot == __at && __filled.is_none()).map(|(_, __c)| i![class: if __shows { "ot-tp-out" } else { "ot-tp-out ot-tp-disc" }, __shows.then(|| __c.to_string())]);
            span![
                class: __cell.clone(), data-i: __at.to_string(), data-on: (__at == __active).to_string(), data-filled: __filled.is_some().to_string(), data-entry: __marks.clone().filter(|_| __apart),
                onclick: move |_| if __filled.is_some() && !$frozen {
                    $run.update(|__run| {
                        __run.at = ::core::option::Option::Some(__at);
                        __run.all = false;
                    });
                    page::focus(&__id);
                },
                __apart.then(&__layers), __inside, __out,
                (__at == __active && __filled.is_none()).then(|| i![class: $crate::kit::cx(&["ot-tp-caret", $tint])]),
                __lit.then(|| i![class: $crate::kit::cx(&["ot-tp-lit", $tint])]),
            ]
        };
        let mut __first = 0;
        let __separator = $p.separator.clone();
        let mut __cells: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for (__group, __count) in __spots.groups.iter().copied().enumerate() {
            if __group > 0 {
                __cells.push(span![class: "ot-tp-split", data-plain: __separator.is_none().then_some("true"), __separator.clone()]);
            }
            let mut __row: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
            for __at in __first..__first + __count {
                if __at > __first && __spots.gap > 0.0 {
                    __row.push(span![class: "ot-tp-gap"]);
                }
                __row.push(__draw(__at));
            }
            let __here = (__first..__first + __count).contains(&__active);
            __cells.push(div![class: __group_class.clone(), data-group: __group.to_string(), data-on: __grouped.then(|| __here.to_string()), data-entry: __marks.clone().filter(|_| __grouped), __grouped.then(&__layers), __row]);
            __first += __count;
        }
        let __drawn = $raw.get().unwrap_or_else(|| $text.clone());
        $native.set(__drawn.clone());
        let __input = {
            let (__plan_in, __plan_keys, __put_in, __put_keys, __finish) = (::std::rc::Rc::clone(&$plan), ::std::rc::Rc::clone(&$plan), ::std::rc::Rc::clone(&$put), ::std::rc::Rc::clone(&$put), ::std::rc::Rc::clone(&$finish));
            let (__waits, __own) = ($p.button.is_some() && !$p.look.has("submit"), $id.clone());
            $crate::__join!(input![
                class: $p.input_classes(), id: $id.clone(), "type": "text", "inputmode": $p.keyboard(&$plan),
                "autocomplete": "one-time-code", "pattern": $p.pattern(&$plan), "minlength": $plan.length.to_string(),
                "spellcheck": "false", "autocapitalize": if $plan.cased { "none" } else { "characters" }, "autocorrect": "off", name: $p.name.take(), value: __drawn,
                disabled: $p.off(), readonly: $frozen, required: $p.look.has("required"), autofocus: $p.look.has("autofocus"),
                aria-invalid: $bad.then_some("true"), aria-describedby: $hint, aria-busy: ($phase == $crate::kit::code::Phase::Checking).then_some("true"),
                aria-label: if $p.label.is_none() { ::core::option::Option::Some("One-time code") } else { ::core::option::Option::None },
                oninput: move |__e: Event| {
                    let __was = $native.get();
                    $native.set(__e.value.clone());
                    let __old = __plan_in.clean(&$code.get());
                    if $frozen {
                        return $raw.set(::core::option::Option::Some(__e.value));
                    }
                    let __edit = __plan_in.edit(&__old, $run.with(|__run| (__run.at, __run.all)), &__was, &__e.value);
                    if __edit.text != __e.value {
                        $raw.set(::core::option::Option::Some(__e.value));
                    }
                    __put_in(__edit);
                },
                onclick: move |_| if $run.with(|__run| __run.at.is_some() || __run.all) {
                    $run.update(|__run| {
                        __run.at = ::core::option::Option::None;
                        __run.all = false;
                    });
                },
                onblur: move |_| if $run.with(|__run| __run.at.is_some() || __run.all) {
                    $run.update(|__run| {
                        __run.at = ::core::option::Option::None;
                        __run.all = false;
                    });
                },
                onkeydown: move |__e: Event| {
                    let __now = __plan_keys.clean(&$code.get());
                    let __far = __e.ctrl || __e.meta || __e.alt;
                    match __e.key.as_str() {
                        "a" | "A" if (__e.ctrl || __e.meta) && !__now.is_empty() => {
                            $run.update(|__run| __run.all = true);
                            page::select(&__own);
                        }
                        "Enter" if __waits && !$frozen => if __plan_keys.full(&__now) { __finish(&__now) } else { $run.update(|__run| __run.nudge(&__plan_keys)) },
                        "Delete" if !$frozen && !$run.with(|__run| __run.all) => __put_keys(__plan_keys.back(&__now, $run.with(|__run| __run.at), true)),
                        __key @ ("ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End") => {
                            let __key = match (__key, __far) { ("ArrowLeft", true) => "Home", ("ArrowRight", true) => "End", _ => __key };
                            $run.update(|__run| {
                                __run.at = __plan_keys.step(&__now, __run.at, __key);
                                __run.all = false;
                            });
                            timer::after(0, move || $raw.set(::core::option::Option::Some(::std::string::String::new())));
                        }
                        _ => {}
                    }
                },
            ]; $($a)*)
        };
        let __tool = |__name: &'static str, __icon: ::std::string::String, __run_it: ::std::rc::Rc<dyn Fn()>| -> Node {
            button![class: $crate::kit::entry::TOOL, "type": "button", aria-label: __name, "title": __name, disabled: $p.off(), onclick: move |_| __run_it(), markup(__icon)]
        };
        let mut __tools: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        if $p.look.has("peek") && $p.eases() {
            __tools.push(__tool(if $now.peek { "Hide the code" } else { "Show the code" }, if $now.peek { $crate::icons::eye_off().to_string() } else { $crate::icons::eye().to_string() }, ::std::rc::Rc::new(move || $run.update(|__run| __run.peek = !__run.peek))));
        }
        if $p.look.has("clear") {
            let (__put, __id) = (::std::rc::Rc::clone(&$put), $id.clone());
            let __blank = $text.is_empty() || $frozen;
            __tools.push($crate::__join!(__tool("Clear the code", $crate::icons::x().to_string(), ::std::rc::Rc::new(move || {
                __put($crate::kit::code::Edit { back: true, ..::core::default::Default::default() });
                page::focus(&__id);
            })); disabled: __blank));
        }
        if $p.look.has("paste") {
            let (__put, __plan) = (::std::rc::Rc::clone(&$put), ::std::rc::Rc::clone(&$plan));
            __tools.push($crate::__join!(__tool("Paste the code", $crate::icons::clipboard_paste().to_string(), ::std::rc::Rc::new(move || {
                let (__put, __plan) = (::std::rc::Rc::clone(&__put), ::std::rc::Rc::clone(&__plan));
                clipboard::pasted(move |__read| __put(__plan.drop_in("", ::core::option::Option::None, &__read)));
            })); disabled: $frozen));
        }
        let __whole = $p.whole_name();
        div![class: $p.case_class(), data-whole: __whole, data-entry: __marks.clone().filter(|_| __whole.is_some()), data-shake: $now.shake(),
            __whole.map(|_| __layers()),
            (__whole == ::core::option::Option::Some("ticket")).then(|| span![class: $crate::kit::cx(&["ot-tp-paper", $tint]), aria-hidden: "true"]),
            (!$plan.prefix.is_empty()).then(|| span![class: "ot-tp-fix", aria-hidden: "true", $plan.prefix.clone()]),
            div![class: $p.row_class(),
                __input,
                div![class: "ot-tp-cells", aria-hidden: "true", data-layout: $p.layout_name(), data-motion: $p.motion_name(), data-burst: $now.burst.to_string(), __cells],
                span![class: $p.frame_class(), aria-hidden: "true", data-at: if $now.all { "all".to_string() } else { __active.to_string() }],
                ($phase == $crate::kit::code::Phase::Checking && $p.look.has("scan")).then(|| span![class: $crate::kit::cx(&["ot-tp-scan", $tint]), aria-hidden: "true"]),
                ($phase == $crate::kit::code::Phase::Good && $p.look.has("morph")).then(|| span![class: "ot-tp-disk", aria-hidden: "true", span![markup($crate::icons::check().to_string())]]),
            ],
            (!__tools.is_empty()).then(|| span![class: "ot-tp-tools", __tools]),
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tp_pad {
    ($p:ident $code:ident $id:ident $plan:ident $run:ident $now:ident $text:ident $frozen:ident $put:ident) => {{
        let __columns = $plan.columns();
        let __plain = !$p.look.has("shuffle");
        let __key = |__c: char| -> Node {
            let (__put, __plan) = (::std::rc::Rc::clone(&$put), ::std::rc::Rc::clone(&$plan));
            button![class: "ot-tp-key", "type": "button", disabled: $frozen, aria-label: __c.to_string(),
                onclick: move |_| {
                    let __now = __plan.clean(&$code.get());
                    __put(__plan.press(&__now, $run.with(|__run| __run.at), __c));
                },
                __c.to_string(),
                (__columns == 3 && __plain).then(|| $crate::kit::code::under(__c)).flatten().map(|__small| small![aria-hidden: "true", __small]),
            ]
        };
        let mut __keys: ::std::vec::Vec<Node> = $now.keys.iter().copied().map(|__c| keyed(__c, __key(__c))).collect();
        let __corner = match $p.unlock.take() {
            ::core::option::Option::Some(__unlock) => {
                let __icon = $p.unlock_icon.take().unwrap_or_else(|| $crate::icons::fingerprint_pattern().into());
                button![class: "ot-tp-key", data-plain: "true", "type": "button", disabled: $frozen, aria-label: "Unlock with this device", "title": "Unlock with this device", onclick: move |_| __unlock(::std::string::String::new()), $crate::__vis!(__icon)]
            }
            ::core::option::Option::None => {
                let __put = ::std::rc::Rc::clone(&$put);
                button![class: "ot-tp-key", data-plain: "true", "type": "button", disabled: $frozen || $text.is_empty(), aria-label: "Clear the code", "title": "Clear the code", onclick: move |_| __put($crate::kit::code::Edit { back: true, ..::core::default::Default::default() }), markup($crate::icons::x().to_string())]
            }
        };
        let __spot = if __columns == 3 && __keys.len() == 10 { 9 } else { __keys.len() };
        __keys.insert(__spot, __corner);
        let (__put, __plan) = (::std::rc::Rc::clone(&$put), ::std::rc::Rc::clone(&$plan));
        __keys.push(button![class: "ot-tp-key", data-plain: "true", "type": "button", disabled: $frozen || $text.is_empty(), aria-label: "Delete the last character", "title": "Delete",
            onclick: move |_| {
                let __now = __plan.clean(&$code.get());
                __put(__plan.back(&__now, $run.with(|__run| __run.at), false));
            },
            markup($crate::icons::delete().to_string())]);
        div![class: "ot-tp-pad", role: "group", aria-label: "Keypad", data-cols: __columns.to_string(), data-dealt: (!__plain).then_some("true"), __keys]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tp_foot {
    ($p:ident $code:ident $id:ident $plan:ident $run:ident $now:ident $phase:ident $text:ident $off:ident $finish:ident) => {{
        let mut __all: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        if let ::core::option::Option::Some(__words) = $p.button.take() {
            let (__finish, __plan, __id, __sends) = (::std::rc::Rc::clone(&$finish), ::std::rc::Rc::clone(&$plan), $id.clone(), $p.look.has("submit"));
            let __busy = $phase == $crate::kit::code::Phase::Checking;
            let __good = $phase == $crate::kit::code::Phase::Good;
            let __still = __busy || __good || $p.frozen($phase);
            __all.push(button![
                class: $p.go_class(), "type": if __sends { "submit" } else { "button" }, aria-disabled: (__still || !$plan.full(&$text)).then_some("true"),
                onclick: move |_| {
                    let __now = __plan.clean(&$code.get());
                    if __still {
                        return;
                    }
                    if __plan.full(&__now) {
                        __finish(&__now);
                    } else {
                        $run.update(|__run| __run.nudge(&__plan));
                        page::focus(&__id);
                    }
                },
                __busy.then(|| span![class: $crate::kit::button::SPINNER, aria-hidden: "true"]),
                __good.then(|| span![class: "ot-tp-mark inline-flex", aria-hidden: "true", markup($crate::icons::check().to_string())]),
                __words,
            ]);
        }
        let mut __links: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        if let ::core::option::Option::Some(__resend) = $p.resend.take() {
            let (__plan, __id, __pad) = (::std::rc::Rc::clone(&$plan), $id.clone(), $p.look.has("keypad"));
            let __left = if $now.again.is_some() { $now.left($now.again) } else { $plan.again as u64 };
            let __held = $phase == $crate::kit::code::Phase::Locked && $now.frees.is_some();
            let __wait = __left > 0 || __held || $off || $phase == $crate::kit::code::Phase::Good;
            let __words = if $now.thanks { "Sent".to_string() } else if __left > 0 { ::std::format!("Send again in {}", $crate::kit::code::clock(__left)) } else { "Send a new code".to_string() };
            let __icon: ::std::string::String = if $now.thanks { $crate::icons::check().to_string() } else if __left > 0 { $crate::kit::code::DIAL.to_string() } else { $crate::icons::refresh_cw().to_string() };
            let __turn = u64::from($now.sent) * 8 + u64::from($now.again.is_some()) * 4 + u64::from($now.thanks) * 2 + u64::from(__left > 0);
            __links.push(button![class: "ot-tp-link", "type": "button", disabled: __wait,
                onclick: move |_| {
                    let __old = __plan.clean(&$code.get());
                    $run.update(|__run| {
                        __run.wipe(&__old);
                        __run.resend(&__plan, time::now());
                        __run.said = "New code requested".to_string();
                    });
                    $code.set(::std::string::String::new());
                    __resend($run.with(|__run| __run.channel.clone()));
                    if !__pad {
                        page::focus(&__id);
                    }
                },
                keyed(__turn, span![class: if $now.thanks { "ot-tp-mark inline-flex" } else { "inline-flex" }, aria-hidden: "true", markup(__icon)]),
                __words,
            ]);
        }
        if let ::core::option::Option::Some(__picks) = $p.channels.take() {
            let __menu = ::std::format!("{}-ways", $id);
            let __onchannel = $p.onchannel.take();
            let __ways = $crate::kit::code::dressed(&__picks);
            let __last = __ways.len().saturating_sub(1);
            let __rows: ::std::vec::Vec<Node> = __ways.into_iter().enumerate().map(|(__at, __one)| {
                let (__value, __tell, __list) = (__one.value.clone(), __onchannel.clone(), __menu.clone());
                let __mine = __one.value == $now.channel;
                button![
                    class: $crate::kit::entry::ROW, id: ::std::format!("{__menu}-{__at}"), "type": "button", "popovertarget": __menu.clone(), "popovertargetaction": "hide", aria-current: __mine.then_some("true"),
                    onclick: move |_| {
                        $run.update(|__run| __run.channel = __value.clone());
                        if let ::core::option::Option::Some(__tell) = &__tell {
                            __tell(__value.clone());
                        }
                    },
                    onkeydown: move |__e: Event| match __e.key.as_str() {
                        "ArrowDown" => page::focus(&::std::format!("{__list}-{}", if __at == __last { 0 } else { __at + 1 })),
                        "ArrowUp" => page::focus(&::std::format!("{__list}-{}", if __at == 0 { __last } else { __at - 1 })),
                        _ => {}
                    },
                    $crate::__icon!(__one.icon, $crate::kit::entry::FACE),
                    span![class: "grid min-w-0 flex-1", span![class: "truncate font-medium", __one.text], __one.hint.map(|__hint| span![class: "truncate text-xs text-stone-500 dark:text-stone-400", __hint])],
                    span![class: "ml-auto inline-flex [&_svg]:size-4", aria-hidden: "true", __mine.then(|| markup($crate::icons::check().to_string()))],
                ]
            }).collect();
            let __start = ::std::format!("{__menu}-0");
            __links.push(button![
                class: "ot-tp-link [anchor-name:--ot]", "type": "button", "popovertarget": __menu.clone(), aria-haspopup: "dialog", disabled: $off,
                onkeydown: move |__e: Event| if __e.key == "ArrowDown" { page::focus(&__start) },
                "Try another way", span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::chevron_down().to_string())],
            ]);
            __links.push(div![id: __menu, "popover": "auto", role: "dialog", aria-label: "Ways to get a code", class: $p.menu_class(), __rows]);
        }
        if !__links.is_empty() {
            __all.push(div![class: "ot-tp-foot", __links]);
        }
        __all
    }};
}
