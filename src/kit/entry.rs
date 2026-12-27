use std::rc::Rc;

use crate::kit::button::Bit;
use crate::kit::field::{shell, Field, CONTROL};
use crate::kit::form::Choice;
use crate::kit::picks::{abroad, country, is_sum, sift, sum, swatch, tidy, Picks};
use crate::kit::{cx, fx};
use crate::{Color, Maybe, Strs, Visual};

pub type Check = Rc<dyn Fn(&str) -> Option<String>>;
pub type Tell = Rc<dyn Fn(String)>;
pub type Flag = Rc<dyn Fn(bool)>;

pub fn checker<R: Maybe>(check: impl Fn(&str) -> R + 'static) -> Check {
    Rc::new(move |text| check(text).maybe())
}

#[inline(never)]
pub fn stage<R>(draw: impl FnOnce() -> R) -> R {
    draw()
}

pub fn teller(tell: impl Fn(String) + 'static) -> Tell {
    Rc::new(tell)
}

const MAILS: [&str; 6] = ["gmail.com", "outlook.com", "icloud.com", "yahoo.com", "hotmail.com", "proton.me"];
const MASKS: [(&str, &str, &str); 8] = [
    ("card", "9999 9999 9999 9999", "0000 0000 0000 0000"),
    ("expiry", "99/99", "MM/YY"),
    ("date", "99/99/9999", "MM/DD/YYYY"),
    ("time", "99:99", "HH:MM"),
    ("phone", "(999) 999-9999", "(000) 000-0000"),
    ("ssn", "999-99-9999", "000-00-0000"),
    ("iban", "aa99 **** **** **** **** **** **** ****", "GB00 0000 0000 0000"),
    ("hex", "#******", "#000000"),
];
const AMEX: &str = "9999 999999 99999";

const BASE: &str = ".ot-well{position:relative;display:flex;flex:1;min-width:0;align-self:stretch;align-items:center}\
.ot-box:focus-within{z-index:20}.ot-box[data-state=good]{border-color:#10b981}.ot-box[data-state=warn]{border-color:#f59e0b}\
:where(.ot-e){position:absolute;inset:0;border-radius:inherit;pointer-events:none;z-index:-1}\
.ot-ghost{position:absolute;inset:0;display:flex;align-items:center;overflow:hidden;white-space:pre;pointer-events:none}.ot-ghost>:first-child{visibility:hidden}\
@keyframes ot-e-bad{from{opacity:0;translate:-.4em 0}}@keyframes ot-e-good{from{opacity:0;translate:0 .4em}}@keyframes ot-e-hint{from{opacity:0}}\
@keyframes ot-e-odd{20%,60%{translate:-5px 0}40%,80%{translate:5px 0}}@keyframes ot-e-even{20%,60%{translate:-5px 0}40%,80%{translate:5px 0}}\
@keyframes ot-e-pop{from{scale:.3;opacity:0}60%{scale:1.2}}@keyframes ot-e-draw{from{stroke-dasharray:40;stroke-dashoffset:40}to{stroke-dasharray:40;stroke-dashoffset:0}}\
@keyframes ot-e-open{from{height:0}}@keyframes ot-e-row{from{opacity:0;translate:0 -.4em}}@keyframes ot-e-bone{50%{opacity:.35}}\
.ot-unit{transition:background-color .2s,color .2s}.ot-unit>:last-child{transition:rotate .3s cubic-bezier(.3,1.4,.5,1)}.ot-unit:has(+:popover-open){box-shadow:0 0 0 2px color-mix(in oklab,currentColor 18%,transparent)}.ot-unit:has(+:popover-open)>:last-child{rotate:180deg}\
.ot-level{position:absolute;inset:auto .9rem 0;height:3px;border-radius:9px;overflow:hidden}.ot-level svg{display:block!important;width:100%!important;height:100%!important;stroke:currentColor}.ot-level path{transition:stroke-dashoffset .4s cubic-bezier(.3,.9,.3,1)}\
.ot-drag{position:absolute;inset:auto .9rem -8px;width:calc(100% - 1.8rem);height:18px;margin:0;appearance:none;background:none;cursor:grab;outline:none}.ot-drag:active{cursor:grabbing}\
.ot-drag::-webkit-slider-thumb{appearance:none;width:16px;height:16px;border-radius:50%;background:#fff;border:4px solid currentColor;box-shadow:0 2px 8px -1px rgb(0 0 0/.35);transition:scale .2s cubic-bezier(.3,1.6,.5,1)}.ot-drag:is(:hover,:focus-visible)::-webkit-slider-thumb{scale:1.25}\
.ot-drag::-moz-range-thumb{width:8px;height:8px;border-radius:50%;background:#fff;border:4px solid currentColor}\
.ot-box[data-entry~=prompt]>.ot-well{flex:1 0 100%;order:-1}.ot-box[data-entry~=prompt]>.ot-press{margin-left:auto}.ot-box[data-entry~=chips]>.ot-well{flex-wrap:wrap;gap:.375rem}\
@media(prefers-reduced-motion:no-preference){.ot-menu:popover-open button[role=option]{animation:ot-e-row .3s cubic-bezier(.2,.9,.3,1) backwards}.ot-menu button[role=option]:nth-child(2){animation-delay:25ms}.ot-menu button[role=option]:nth-child(3){animation-delay:50ms}.ot-menu button[role=option]:nth-child(4){animation-delay:75ms}.ot-menu button[role=option]:nth-child(n+5){animation-delay:.1s}\
.ot-row{animation:ot-e-row .22s ease-out backwards}.ot-bone{animation:ot-e-bone 1.2s ease-in-out infinite}\
.ot-notes{interpolate-size:allow-keywords;animation:ot-e-open .28s cubic-bezier(.3,.9,.3,1)}.ot-say[data-tone=bad]{animation:ot-e-bad .25s ease-out}.ot-say[data-tone=good]{animation:ot-e-good .25s ease-out}.ot-say[data-tone=warn]{animation:ot-e-good .25s ease-out}.ot-say[data-tone=hint]{animation:ot-e-hint .25s}\
.ot-box[data-shake=odd]{animation:ot-e-odd .4s}.ot-box[data-shake=even]{animation:ot-e-even .4s}\
.ot-tool{animation:ot-e-pop .25s ease-out}.ot-tick{animation:ot-e-pop .35s ease-out}.ot-tick svg *{animation:ot-e-draw .5s ease-out}}";
const NAMES: &str = ".ot-name{position:absolute;left:0;top:50%;max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;translate:0 -50%;transform-origin:0 50%;pointer-events:none}\
.ot-well:not(:focus-within):has(>.ot-name:not([data-up])) input::placeholder{color:transparent}\
.ot-well:is(:focus-within,:has(input:not(:placeholder-shown)))>.ot-name[data-name=float],.ot-name[data-name=inset]{top:.95rem;scale:.8}\
.ot-well:is(:focus-within,:has(input:not(:placeholder-shown)))>.ot-name[data-name=notch]{top:0;scale:.82;padding-inline:.4em;margin-left:-.4em}\
@media(prefers-reduced-motion:no-preference){.ot-name{transition:top .22s cubic-bezier(.3,1.3,.5,1),scale .22s cubic-bezier(.3,1.3,.5,1),padding .2s,margin .2s,color .2s}}";
const LISTEN: &str = "@keyframes ot-e-hear{50%{box-shadow:0 0 0 .35em rgb(220 38 38/.25)}}.ot-hears{color:#dc2626!important}@media(prefers-reduced-motion:no-preference){.ot-hears{animation:ot-e-hear 1.2s ease-in-out infinite}}";

const FOCUS: [(&str, &str); 19] = [
    ("holo", "@keyframes ot-e-holo{to{background-position:0 0,300% 0}}@keyframes ot-e-sheen{from{translate:-120% 0}to{translate:320% 0}}\
.ot-box[data-entry~=holo]{border:1.5px solid transparent;background:linear-gradient(var(--ot-p),var(--ot-p)) padding-box,linear-gradient(110deg,#67e8f9,#a5b4fc,#f0abfc,#fda4af,#fcd34d,#86efac,#67e8f9) 0 0/300% 100% border-box;box-shadow:0 14px 34px -16px rgb(167 139 250/.7)}\
.ot-e-holo{overflow:hidden;background:linear-gradient(110deg,rgb(103 232 249/.14),rgb(240 171 252/.16) 45%,rgb(252 211 77/.12))}.ot-e-holo::after{content:\"\";position:absolute;inset:0 auto 0 0;width:35%;translate:-120% 0;background:linear-gradient(105deg,transparent,rgb(255 255 255/var(--ot-g,.55)),transparent)}\
@media(prefers-reduced-motion:no-preference){.ot-box[data-entry~=holo]:not([data-shake]){animation:ot-e-holo 8s linear infinite}.ot-e-holo::after{animation:ot-e-sheen 5s ease-in-out infinite}}"),
    ("cyber", "@keyframes ot-e-run{from{background-position:-40% 0,0 0}to{background-position:140% 0,0 0}}\
.ot-box[data-entry~=cyber]{border-color:transparent;background:none;box-shadow:none}\
.ot-e-cyber{--ot-cut:polygon(0 0,calc(100% - 14px) 0,100% 14px,100% 100%,14px 100%,0 calc(100% - 14px));border-radius:0;clip-path:var(--ot-cut);background:color-mix(in oklab,currentColor 45%,transparent);transition:background-color .3s}\
.ot-e-cyber::before{content:\"\";position:absolute;inset:1.5px;clip-path:var(--ot-cut);background:repeating-linear-gradient(0deg,transparent 0 3px,color-mix(in oklab,currentColor 7%,transparent) 3px 4px),linear-gradient(100deg,color-mix(in oklab,currentColor 16%,var(--ot-p)),var(--ot-p) 60%)}\
.ot-e-cyber::after{content:\"\";position:absolute;inset:auto 0 0;height:2px;background:linear-gradient(90deg,transparent,currentColor,transparent) -40% 0/40% 100% no-repeat,linear-gradient(currentColor,currentColor) 0 0/28px 100% no-repeat}\
:focus-within>.ot-e-cyber{background:currentColor}@media(prefers-reduced-motion:no-preference){.ot-e-cyber::after{animation:ot-e-run 2.8s ease-in-out infinite}}"),
    ("clay", ".ot-box[data-entry~=clay]{border-color:transparent;border-radius:1.35em}\
.ot-e-clay{inset:0;border-radius:inherit;background:linear-gradient(180deg,color-mix(in oklab,currentColor 10%,var(--ot-p)),color-mix(in oklab,currentColor 22%,var(--ot-p)));box-shadow:inset 0 3px 5px rgb(255 255 255/var(--ot-g,.9)),inset 0 -5px 9px color-mix(in oklab,currentColor 28%,transparent),0 12px 22px -10px color-mix(in oklab,currentColor 55%,transparent)}\
@media(prefers-reduced-motion:no-preference){.ot-box[data-entry~=clay]:not([data-shake]){transition:scale .35s cubic-bezier(.3,1.8,.5,1)}.ot-box[data-entry~=clay]:not([data-shake]):focus-within{scale:1.015}}"),
    ("crystal", ".ot-box[data-entry~=crystal]{border-color:rgb(255 255 255/.45);background:linear-gradient(160deg,rgb(255 255 255/var(--ot-g,.6)),rgb(255 255 255/calc(var(--ot-g,.6)*.35)));backdrop-filter:blur(18px) saturate(1.7);box-shadow:inset 0 1px 0 rgb(255 255 255/.8),inset 0 -1px 0 rgb(255 255 255/.2),0 18px 36px -18px rgb(0 0 0/.45)}\
.ot-box[data-entry~=crystal] :is(.ot-well>:is(input,textarea),.ot-icon,.ot-tool){color:inherit}.ot-box[data-entry~=crystal] .ot-well>:is(input,textarea)::placeholder{color:inherit;opacity:.85}.ot-e-crystal{overflow:hidden}.ot-e-crystal::after{content:\"\";position:absolute;inset:0 0 50%;background:linear-gradient(rgb(255 255 255/calc(var(--ot-g,.6)*.7)),transparent)}"),
    ("orbit", "@keyframes ot-e-orbit{to{background-position:300% 0}}.ot-box[data-entry~=orbit]{border-color:transparent}\
.ot-e-orbit::before,.ot-e-orbit::after{content:\"\";position:absolute;border-radius:inherit}.ot-e-orbit::before{inset:-3px;background:linear-gradient(100deg,#6366f1,#d946ef,#fb923c,#22d3ee,#6366f1) 0 0/300% 100%;filter:blur(12px);opacity:.38;transition:opacity .4s,inset .4s}.ot-e-orbit::after{inset:0;background:linear-gradient(var(--ot-p),var(--ot-p)) padding-box,linear-gradient(100deg,#6366f1,#d946ef,#fb923c,#22d3ee,#6366f1) border-box;border:1px solid transparent}\
:focus-within>.ot-e-orbit::before{opacity:.75;inset:-6px}@media(prefers-reduced-motion:no-preference){.ot-e-orbit::before{animation:ot-e-orbit 9s linear infinite}}"),
    ("glow", ".ot-e-glow{inset:-1px;opacity:0;box-shadow:0 0 0 4px color-mix(in oklab,currentColor 16%,transparent),0 10px 34px -10px currentColor;transition:opacity .35s}:focus-within>.ot-e-glow{opacity:1}"),
    ("neon", ".ot-e-neon{inset:-1px;border:1px solid currentColor;box-shadow:0 0 .6em color-mix(in oklab,currentColor 55%,transparent),inset 0 0 .6em color-mix(in oklab,currentColor 25%,transparent);transition:box-shadow .3s}:focus-within>.ot-e-neon{box-shadow:0 0 1.5em color-mix(in oklab,currentColor 75%,transparent),inset 0 0 1em color-mix(in oklab,currentColor 35%,transparent)}"),
    ("beam", "@property --ot-ea{syntax:\"<angle>\";inherits:false;initial-value:0deg}@keyframes ot-e-turn{to{--ot-ea:360deg}}.ot-e-beam{inset:-1px;padding:2px;z-index:0;opacity:0;background:conic-gradient(from var(--ot-ea),transparent 55%,#38bdf8,#a78bfa,#f472b6,#fb923c,transparent);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);transition:opacity .3s}:focus-within>.ot-e-beam{opacity:1}@media(prefers-reduced-motion:no-preference){.ot-e-beam{animation:ot-e-turn 2.6s linear infinite}}"),
    ("aurora", "@keyframes ot-e-flow{to{background-position:300% 0}}.ot-e-aurora{inset:-1px;padding:2px;z-index:0;background:linear-gradient(100deg,#fb923c,#f472b6,#a78bfa,#38bdf8,#fb923c) 0 0/300% 100%;mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}@media(prefers-reduced-motion:no-preference){.ot-e-aurora{animation:ot-e-flow 9s linear infinite}:focus-within>.ot-e-aurora{animation-duration:3s}}"),
    ("trace", ".ot-e-trace{overflow:hidden}.ot-e-trace::after{content:\"\";position:absolute;inset:auto 0 0;height:2px;background:currentColor;scale:0 1;transition:scale .4s cubic-bezier(.3,.9,.3,1)}:focus-within>.ot-e-trace::after{scale:1 1}@media(prefers-reduced-motion:reduce){.ot-e-trace::after{transition:none}}"),
    ("liquid", ".ot-e-liquid{background:color-mix(in oklab,currentColor 10%,transparent);clip-path:inset(0 100% 0 0);transition:clip-path .55s cubic-bezier(.3,.9,.3,1)}:focus-within>.ot-e-liquid{clip-path:inset(0)}@media(prefers-reduced-motion:reduce){.ot-e-liquid{transition:none}}"),
    ("sweep", "@keyframes ot-e-sweep{from{background-position:150% 0}to{background-position:-50% 0}}.ot-e-sweep{background:linear-gradient(105deg,transparent 40%,color-mix(in oklab,currentColor 28%,transparent) 50%,transparent 60%) 150% 0/250% 100% no-repeat}@media(prefers-reduced-motion:no-preference){:focus-within>.ot-e-sweep{animation:ot-e-sweep .8s ease-out}}"),
    ("corners", ".ot-e-corners{inset:-6px;border:2px solid currentColor;border-radius:4px;opacity:0;mask:linear-gradient(#000 0 0) 0 0/12px 12px,linear-gradient(#000 0 0) 100% 0/12px 12px,linear-gradient(#000 0 0) 0 100%/12px 12px,linear-gradient(#000 0 0) 100% 100%/12px 12px;mask-repeat:no-repeat}:focus-within>.ot-e-corners{opacity:1}@media(prefers-reduced-motion:no-preference){.ot-e-corners{scale:1.05 1.4;transition:scale .35s cubic-bezier(.3,1.4,.5,1),opacity .2s}:focus-within>.ot-e-corners{scale:1}}"),
    ("scan", "@keyframes ot-e-scan{from{left:-30%}to{left:100%}}.ot-e-scan{overflow:hidden}.ot-e-scan::after{content:\"\";position:absolute;bottom:0;left:-30%;width:30%;height:2px;background:linear-gradient(90deg,transparent,currentColor,transparent)}:has(input[aria-busy=true])>.ot-e-scan::after{animation:ot-e-scan 1.1s ease-in-out infinite}@media(prefers-reduced-motion:reduce){.ot-e-scan::after{animation-duration:4s!important}}"),
    ("pulse", "@keyframes ot-e-ring{from{box-shadow:0 0 0 0 color-mix(in oklab,currentColor 45%,transparent)}to{box-shadow:0 0 0 .7em transparent}}@media(prefers-reduced-motion:no-preference){:not(:focus-within):has(input:placeholder-shown)>.ot-e-pulse{animation:ot-e-ring 1.8s ease-out infinite}}"),
    ("lift", "@media(prefers-reduced-motion:no-preference){.ot-box[data-entry~=lift]{transition:translate .3s cubic-bezier(.3,1.4,.5,1),box-shadow .3s}.ot-box[data-entry~=lift]:focus-within{translate:0 -3px;box-shadow:0 16px 30px -16px rgb(0 0 0/.45)}}"),
    ("appear", "@keyframes ot-e-in{from{opacity:0;translate:0 .8em;scale:.97}}@media(prefers-reduced-motion:no-preference){.ot-box[data-entry~=appear]:not([data-shake]){animation:ot-e-in .5s cubic-bezier(.3,1.2,.5,1) backwards}}"),
    ("expand", ".ot-box[data-entry~=expand]{max-width:13rem}.ot-box[data-entry~=expand]:is(:focus-within,:has(input:not(:placeholder-shown))){max-width:100%}@media(prefers-reduced-motion:no-preference){.ot-box[data-entry~=expand]{transition:max-width .45s cubic-bezier(.3,.9,.3,1)}}"),
    ("terminal", ".ot-box[data-entry~=terminal] input{caret-shape:block;caret-color:#34d399}"),
];

const TALL: [&str; 5] = ["h-11", "h-12", "h-14", "h-16", "h-[4.5rem]"];
const FIRST: [&str; 5] = ["-ml-2.5 px-2.5", "-ml-3 px-3", "-ml-3.5 px-3.5", "-ml-4 px-4", "-ml-5 px-5"];
const LAST: [&str; 5] = ["-mr-2.5 px-2.5", "-mr-3 px-3", "-mr-3.5 px-3.5", "-mr-4 px-4", "-mr-5 px-5"];
const PART: &str = "flex shrink-0 items-center self-stretch border-current/10 bg-stone-900/[0.04] text-stone-600 dark:bg-white/[0.06] dark:text-stone-300";
const PRESS: [&str; 5] = ["h-6 -mr-1.5 px-2 text-xs", "h-7 -mr-2 px-2.5 text-xs", "h-8 -mr-2 px-3 text-sm", "h-9 -mr-2.5 px-3.5 text-sm", "h-10 -mr-3 px-4 text-base"];
const ROUND: [&str; 5] = ["size-6 -mr-1.5", "size-7 -mr-2", "size-8 -mr-2", "size-9 -mr-2.5", "size-10 -mr-3"];
const TERMINAL: &str = "border-stone-800 bg-stone-950 font-mono shadow-lg hover:border-stone-700 dark:border-white/15 dark:bg-black";
pub const RAISED: &str = "border-white/60 bg-stone-100 shadow-[inset_2px_2px_5px_rgba(0,0,0,0.12),inset_-2px_-2px_5px_rgba(255,255,255,0.9)] dark:border-white/5 dark:bg-stone-900 dark:shadow-[inset_2px_2px_6px_rgba(0,0,0,0.7),inset_-1px_-1px_3px_rgba(255,255,255,0.08)]";
const EDIT: &str = "border-transparent bg-transparent shadow-none hover:bg-stone-900/[0.04] focus-within:bg-white dark:border-transparent dark:bg-transparent dark:hover:bg-white/[0.06] dark:focus-within:bg-stone-950";

pub const PAPER: &str ="[--ot-p:#fff] dark:[--ot-p:#0c0a09] dark:[--ot-g:0.12]";
const ROOM: [&str; 5] = ["h-auto min-h-8 py-1", "h-auto min-h-9 py-1", "h-auto min-h-11 py-1.5", "h-auto min-h-12 py-2", "h-auto min-h-14 py-2.5"];
const PROMPT: &str = "h-auto flex-wrap gap-y-2 pb-2.5 pt-3.5";
pub const CHIP: &str = "ot-tool inline-flex max-w-full items-center gap-0.5 rounded-lg bg-stone-900/[0.06] py-0.5 pl-2.5 pr-0.5 text-[0.92em] font-medium text-stone-800 ring-1 ring-inset ring-stone-900/10 data-[ok=false]:bg-red-500/10 data-[ok=false]:text-red-700 data-[ok=false]:ring-red-500/30 dark:bg-white/10 dark:text-stone-100 dark:ring-white/15 dark:data-[ok=false]:text-red-300";
pub const STATUS: &str = "ot-tool inline-flex shrink-0 items-center gap-1.5 text-xs font-medium text-stone-600 data-[state=saved]:text-emerald-700 data-[state=failed]:text-red-600 dark:text-stone-300 dark:data-[state=saved]:text-emerald-400 dark:data-[state=failed]:text-red-400 [&_svg]:size-4";
pub const LIST: &str = "absolute inset-x-0 top-full z-50 mt-2 max-h-80 overflow-y-auto overscroll-contain rounded-2xl border border-stone-900/10 bg-white/95 p-1.5 text-sm text-stone-800 shadow-[0_24px_60px_-16px_rgba(28,25,23,0.4)] backdrop-blur-xl transition duration-200 ease-out [scrollbar-width:thin] starting:-translate-y-2 starting:scale-[0.98] starting:opacity-0 motion-reduce:transition-none dark:border-white/10 dark:bg-stone-900/95 dark:text-stone-200 dark:shadow-[0_24px_60px_-16px_#000]";
pub const ROW: &str = "ot-row flex w-full min-w-0 cursor-pointer items-center gap-3 rounded-xl px-3 py-2 text-left transition-colors duration-100 hover:bg-stone-900/[0.05] aria-selected:bg-stone-900/[0.08] dark:hover:bg-white/[0.06] dark:aria-selected:bg-white/10";
pub const FACE: &str = "grid size-8 shrink-0 place-items-center overflow-hidden rounded-lg bg-stone-900/[0.05] text-base text-stone-600 dark:bg-white/[0.08] dark:text-stone-300 [&_svg]:size-4";
pub const HEAD: &str = "px-3 pb-1 pt-2 text-[0.7rem] font-semibold uppercase tracking-wider text-stone-500 dark:text-stone-400";
pub const NONE: &str = "ot-row px-3 py-5 text-center text-sm text-stone-500 dark:text-stone-400";
pub const BONE: &str = "ot-bone m-1.5 h-9 rounded-xl bg-stone-900/[0.07] dark:bg-white/10";
pub const TOOL: &str = "ot-tool grid size-7 shrink-0 cursor-pointer place-items-center rounded-lg text-stone-500 transition hover:bg-stone-900/10 hover:text-stone-800 active:scale-90 focus-visible:outline-2 dark:text-stone-400 dark:hover:bg-white/10 dark:hover:text-white [&_svg]:size-4";
pub const UNIT: &str = "ot-unit inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-lg bg-stone-900/[0.05] px-2 py-1 font-semibold tabular-nums text-stone-800 outline-none hover:bg-stone-900/10 focus-visible:outline-2 disabled:cursor-not-allowed dark:bg-white/[0.08] dark:text-stone-100 dark:hover:bg-white/15 [&>:last-child_svg]:size-3.5";
pub const COUNT: &str = "ml-auto flex shrink-0 items-center gap-1.5 text-xs leading-5 tabular-nums text-stone-500 data-[over=true]:font-semibold data-[over=true]:text-red-600 dark:text-stone-400 dark:data-[over=true]:text-red-400 [&_svg]:size-4 [&_svg]:stroke-current";
pub const ASIDE: &str = "ml-auto text-xs font-normal text-stone-500 dark:text-stone-400";
pub const PICTURE: &str = "size-[1.75em] shrink-0 rounded-full object-cover";
pub const BRAND: &str = "ot-tool shrink-0 rounded-md bg-stone-900/[0.06] px-1.5 py-0.5 text-[0.7em] font-bold uppercase tracking-wide text-stone-700 dark:bg-white/10 dark:text-stone-200";

#[derive(Clone, Default)]
pub struct Mood {
    pub touched: bool,
    pub typed: bool,
    pub open: bool,
    pub fresh: bool,
    pub at: Option<usize>,
    pub shakes: u32,
    pub shown: bool,
    pub unlocked: bool,
    pub hears: bool,
    pub caps: bool,
}

#[derive(Clone, Default)]
pub struct Plan {
    phone: Option<String>,
    mentions: Vec<Choice>,
    commands: Vec<Choice>,
    words: Vec<&'static str>,
    mask: Vec<char>,
    rest: Option<Vec<char>>,
    card: bool,
    only: Option<String>,
    decimals: Option<usize>,
    numeric: bool,
    from: Option<f64>,
    to: Option<f64>,
    step: f64,
    max: Option<usize>,
    required: bool,
    rules: Vec<String>,
    check: Option<Check>,
    suggest: Vec<Choice>,
    domains: Vec<String>,
}

fn fits(slot: char, c: char) -> bool {
    match slot {
        '9' => c.is_ascii_digit(),
        'a' => c.is_alphabetic(),
        _ => c.is_alphanumeric(),
    }
}

pub fn masked(pattern: &[char], typed: &str) -> String {
    let mut left = typed.chars().peekable();
    let mut out = String::new();
    let mut waiting = String::new();
    for &slot in pattern {
        if !matches!(slot, '9' | 'a' | '*') {
            waiting.push(slot);
            if left.peek() == Some(&slot) {
                left.next();
                out.push_str(&waiting);
                waiting.clear();
            }
            continue;
        }
        match left.by_ref().find(|c| fits(slot, *c)) {
            Some(c) => {
                out.push_str(&waiting);
                waiting.clear();
                out.push(c);
            }
            None => break,
        }
    }
    out
}

pub fn amount(typed: &str, decimals: Option<usize>, groups: bool, minus: bool) -> String {
    let kept: String = typed.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    let (whole, part) = kept.split_once('.').map_or((kept.as_str(), None), |(whole, part)| (whole, Some(part.replace('.', ""))));
    let trimmed = whole.trim_start_matches('0');
    let whole = if trimmed.is_empty() && !whole.is_empty() { "0" } else { trimmed };
    let mut out = String::from(if minus && typed.trim_start().starts_with('-') { "-" } else { "" });
    for (at, c) in whole.chars().enumerate() {
        if groups && at > 0 && (whole.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(part) = part.filter(|_| decimals != Some(0)) {
        out.push('.');
        out.extend(part.chars().take(decimals.unwrap_or(usize::MAX)));
    }
    out
}

fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.to_lowercase().chars() {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out
}

fn titled(text: &str) -> String {
    let mut fresh = true;
    let mut out = String::new();
    for c in text.chars() {
        if fresh {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        fresh = c.is_whitespace();
    }
    out
}

fn number(text: &str) -> Option<f64> {
    text.replace(',', "").trim().parse::<f64>().ok().filter(|value| value.is_finite())
}

fn digits(text: &str) -> Vec<u32> {
    text.chars().filter_map(|c| c.to_digit(10)).collect()
}

fn luhn(text: &str) -> bool {
    let all = digits(text);
    let sum: u32 = all.iter().rev().enumerate().map(|(at, &digit)| if at % 2 == 1 { let twice = digit * 2; if twice > 9 { twice - 9 } else { twice } } else { digit }).sum();
    all.len() >= 12 && sum % 10 == 0
}

fn iban(text: &str) -> bool {
    let all: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    if all.len() < 15 || !all.iter().all(char::is_ascii_alphanumeric) {
        return false;
    }
    all[4..].iter().chain(&all[..4]).filter_map(|c| c.to_digit(36)).fold(0, |rest, value| (rest * if value > 9 { 100 } else { 10 } + value) % 97) == 1
}

fn host(text: &str) -> bool {
    text.contains('.') && text.split('.').all(|part| !part.is_empty() && part.chars().all(|c| c.is_alphanumeric() || c == '-'))
}

fn email(text: &str) -> bool {
    text.split_once('@').is_some_and(|(name, place)| !name.is_empty() && !name.contains(char::is_whitespace) && host(place))
}

fn url(text: &str) -> bool {
    let rest = text.strip_prefix("https://").or_else(|| text.strip_prefix("http://")).unwrap_or(text);
    let place = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !text.contains(char::is_whitespace) && host(place.split(':').next().unwrap_or_default())
}

fn date(text: &str, order: &str) -> bool {
    let parts: Vec<u32> = text.split(['/', '-', '.']).filter_map(|part| part.parse().ok()).collect();
    let (Some(&a), Some(&b), Some(&c)) = (parts.first(), parts.get(1), parts.get(2)) else { return false };
    let (year, month, day) = match order {
        "dmy" => (c, b, a),
        "ymd" => (a, b, c),
        _ => (c, a, b),
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let most = match month {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    parts.len() == 3 && year >= 1000 && (1..=most).contains(&day)
}

fn pair(text: &str, sign: char) -> Option<(u32, u32)> {
    let (a, b) = text.split_once(sign)?;
    (a.len() == 2 && b.len() == 2).then_some(())?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

pub fn verdict(rule: &str, text: &str) -> (bool, String) {
    let (rule, own) = rule.split_once(": ").map_or((rule, None), |(rule, own)| (rule, Some(own)));
    let (name, rest) = rule.trim().split_once(' ').unwrap_or((rule.trim(), ""));
    let size = text.chars().count();
    let count = rest.parse::<usize>().unwrap_or_default();
    let limit = number(rest).unwrap_or_default();
    let some = |test: fn(char) -> bool| text.chars().any(test);
    let every = |test: fn(char) -> bool| text.chars().all(test);
    let (ok, says) = match name {
        "email" => (email(text), "Type a full email, like name@example.com".into()),
        "url" => (url(text), "Type a full address, like example.com".into()),
        "phone" => ((7..=15).contains(&digits(text).len()) && every(|c| c.is_ascii_digit() || " +-().".contains(c)), "Type a full phone number".into()),
        "number" => (number(text).is_some(), "Type a number".into()),
        "whole" => (text.replace(',', "").parse::<i64>().is_ok(), "Type a whole number".into()),
        "letters" => (every(|c| c.is_alphabetic() || c == ' '), "Use letters only".into()),
        "digits" => (every(|c| c.is_ascii_digit()), "Use digits only".into()),
        "username" => (size >= 3 && every(|c| c.is_ascii_alphanumeric() || "_.-".contains(c)), "Use 3 or more letters, numbers, dots or dashes".into()),
        "slug" => (every(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "Use small letters, numbers and dashes".into()),
        "card" => (luhn(text), "Check the card number".into()),
        "iban" => (iban(text), "Check the IBAN".into()),
        "hex" => (text.strip_prefix('#').is_some_and(|code| matches!(code.len(), 3 | 6 | 8) && code.chars().all(|c| c.is_ascii_hexdigit())), "Type a color, like #ff8800".into()),
        "ip" => (text.parse::<std::net::IpAddr>().is_ok(), "Type an IP address".into()),
        "date" => (date(text, rest), "Type a real date".into()),
        "time" => (pair(text, ':').is_some_and(|(hour, minute)| hour < 24 && minute < 60), "Type a time, like 09:30".into()),
        "expiry" => (pair(text, '/').is_some_and(|(month, _)| (1..=12).contains(&month)), "Type the month and year, like 08/29".into()),
        "min" => (size >= count, format!("At least {rest} characters")),
        "max" => (size <= count, format!("At most {rest} characters")),
        "from" => (number(text).is_some_and(|value| value >= limit), format!("{rest} or more")),
        "to" => (number(text).is_some_and(|value| value <= limit), format!("{rest} or less")),
        "starts" => (text.starts_with(rest), format!("Start with {rest}")),
        "ends" => (text.ends_with(rest), format!("End with {rest}")),
        "has" => (text.contains(rest), format!("Include {rest}")),
        "not" => (!text.contains(rest), format!("Leave out {rest}")),
        "is" => (rest.split('|').any(|one| one == text), format!("Use one of: {}", rest.replace('|', ", "))),
        "upper" => (some(char::is_uppercase), "One capital letter".into()),
        "lower" => (some(char::is_lowercase), "One small letter".into()),
        "digit" => (some(|c| c.is_ascii_digit()), "One number".into()),
        "symbol" => (some(|c| !c.is_alphanumeric() && !c.is_whitespace()), "One symbol".into()),
        "no_spaces" => (!some(char::is_whitespace), "No spaces".into()),
        _ => return (false, format!("Unknown rule \"{rule}\"")),
    };
    (ok, own.map_or(says, str::to_string))
}

pub fn brand(text: &str) -> Option<&'static str> {
    let all: String = text.chars().filter(char::is_ascii_digit).collect();
    let two = all.get(..2).and_then(|start| start.parse::<u32>().ok()).unwrap_or_default();
    let four = all.get(..4).and_then(|start| start.parse::<u32>().ok()).unwrap_or_default();
    Some(match two {
        _ if all.starts_with('4') => "Visa",
        51..=55 => "Mastercard",
        _ if (2221..=2720).contains(&four) => "Mastercard",
        34 | 37 => "Amex",
        65 => "Discover",
        _ if four == 6011 => "Discover",
        35 => "JCB",
        36 | 38 => "Diners",
        62 => "UnionPay",
        _ => return None,
    })
}

pub fn strength(text: &str) -> (usize, &'static str) {
    let size = text.chars().count();
    let kinds: [fn(char) -> bool; 4] = [char::is_lowercase, char::is_uppercase, |c| c.is_ascii_digit(), |c| !c.is_alphanumeric()];
    let mix = kinds.iter().filter(|kind| text.chars().any(**kind)).count();
    let mut seen: Vec<char> = text.chars().collect();
    seen.sort_unstable();
    seen.dedup();
    match (size, mix) {
        (0, _) => (0, ""),
        (1..=7, _) => (1, "Too short"),
        _ if seen.len() < 5 => (1, "Too simple"),
        (8..=9, 1..=2) | (_, 1) if size < 16 => (2, "Weak"),
        (8..=11, _) => (3, "Good"),
        _ => (4, "Strong"),
    }
}

pub fn secret(bytes: &[u8]) -> String {
    const ALL: &[u8; 64] = b"abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789!@#$%&*+";
    let ends: [&[u8]; 4] = [b"abcdefgh", b"ABCDEFGH", b"23456789", b"!@#$%&*+"];
    bytes.iter().enumerate().map(|(at, byte)| char::from(match at.checked_sub(bytes.len().saturating_sub(4)) {
        Some(end) => ends[end][usize::from(byte & 7)],
        None => ALL[usize::from(byte & 63)],
    })).collect()
}

fn alike(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

fn find(text: &str, part: &str) -> Option<usize> {
    let (text, part): (Vec<char>, Vec<char>) = (text.chars().collect(), part.chars().collect());
    if part.is_empty() {
        return None;
    }
    text.windows(part.len()).position(|here| here.iter().zip(&part).all(|(a, b)| alike(*a, *b)))
}

pub fn lit(option: &str, text: &str) -> [String; 3] {
    let Some(at) = find(option, text) else { return [option.to_string(), String::new(), String::new()] };
    let size = text.chars().count();
    [option.chars().take(at).collect(), option.chars().skip(at).take(size).collect(), option.chars().skip(at + size).collect()]
}

pub fn recall(past: &[String], text: &str) -> Vec<String> {
    std::iter::once(text.to_string()).chain(past.iter().filter(|one| *one != text).cloned()).take(6).collect()
}

impl Plan {
    fn has(&self, word: &str) -> bool {
        self.words.contains(&word)
    }

    fn pattern(&self, typed: &str) -> Vec<char> {
        if self.card && matches!(digits(typed).get(..2), Some([3, 4 | 7])) { AMEX.chars().collect() } else { self.mask.clone() }
    }

    pub fn is_chips(&self) -> bool {
        self.has("chips")
    }

    pub fn draft<'a>(&self, shown: &'a str) -> &'a str {
        if self.is_chips() { shown.rsplit(',').next().unwrap_or_default() } else { shown }
    }

    pub fn head<'a>(&self, shown: &'a str) -> &'a str {
        &shown[..shown.len() - self.draft(shown).len()]
    }

    pub fn stuck(&self, shown: &str) -> Vec<String> {
        self.head(shown).split(',').filter(|one| !one.is_empty()).map(str::to_string).collect()
    }

    pub fn without(&self, shown: &str, at: usize) -> String {
        let kept: String = self.stuck(shown).iter().enumerate().filter(|(place, _)| *place != at).map(|(_, one)| format!("{one},")).collect();
        kept + self.draft(shown)
    }

    fn tagged(&self, typed: &str) -> String {
        let (done, draft) = typed.rsplit_once([',', '\n']).unwrap_or(("", typed));
        let mut kept: Vec<&str> = Vec::new();
        for one in done.split([',', '\n']).map(str::trim).filter(|one| !one.is_empty()) {
            if !kept.contains(&one) {
                kept.push(one);
            }
        }
        let most = self.max.unwrap_or(usize::MAX);
        kept.truncate(most);
        let head: String = kept.iter().map(|one| format!("{one},")).collect();
        if kept.len() < most { head + draft.trim_start() } else { head }
    }

    pub fn accept(&self, text: &str) -> String {
        if self.is_chips() && !text.is_empty() { self.tagged(&format!("{text},")) } else { self.dress(text) }
    }

    pub fn moved(&self, typed: &str) -> Option<Plan> {
        let (there, _) = abroad(typed, self.phone.as_deref()?)?;
        Some(Plan { phone: Some(there.code.into()), ..self.clone() })
    }

    pub fn home(&self) -> Option<&String> {
        self.phone.as_ref()
    }

    pub fn sample(&self) -> Option<String> {
        self.phone.as_deref().map(|home| country(home).shape.replace('9', "0"))
    }

    pub fn seek<'a>(&self, shown: &'a str) -> &'a str {
        let draft = self.draft(shown);
        let word = draft.rsplit(char::is_whitespace).next().unwrap_or_default();
        let rest = [('@', &self.mentions), ('/', &self.commands)].into_iter().find_map(|(sign, all)| word.strip_prefix(sign).filter(|_| !all.is_empty()));
        rest.unwrap_or(draft)
    }

    fn works(&self, text: &str) -> bool {
        self.has("math") && is_sum(text)
    }

    pub fn answer(&self, shown: &str) -> Option<String> {
        self.works(shown).then(|| sum(shown)).flatten().map(|value| self.spell(value))
    }

    pub fn finish(&self, shown: &str) -> Option<String> {
        if self.is_chips() && !self.draft(shown).trim().is_empty() { Some(format!("{shown},")) } else { self.answer(shown) }
    }

    fn spell(&self, value: f64) -> String {
        let places = self.decimals.unwrap_or(6);
        let text = format!("{value:.places$}");
        let text = if self.decimals.is_none() && text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
        amount(text, self.decimals, self.has("money") || self.has("grouped"), true)
    }

    pub fn dress(&self, typed: &str) -> String {
        if self.is_chips() {
            return self.tagged(typed);
        }
        if let Some(home) = self.phone.as_deref() {
            let shape = |land: &str| country(land).shape.chars().collect::<Vec<char>>();
            return match abroad(typed, home) {
                Some((there, rest)) => masked(&shape(there.code), &rest),
                None if typed.trim_start().starts_with('+') => std::iter::once('+').chain(typed.chars().filter(char::is_ascii_digit)).take(4).collect(),
                None => masked(&shape(home), typed),
            };
        }
        if self.works(typed) {
            return tidy(typed);
        }
        if self.numeric {
            return amount(typed, self.decimals, self.has("money") || self.has("grouped"), self.from.map_or(true, |from| from < 0.0));
        }
        let mut text = if self.mask.is_empty() { typed.to_string() } else { masked(&self.pattern(typed), typed) };
        if self.has("digits") {
            text.retain(|c| c.is_ascii_digit());
        }
        if self.has("letters") {
            text.retain(|c| c.is_alphabetic() || c == ' ');
        }
        if self.has("no_spaces") {
            text.retain(|c| !c.is_whitespace());
        }
        if let Some(only) = &self.only {
            text.retain(|c| only.contains(c));
        }
        if self.has("slug") {
            text = slug(&text);
        }
        if self.has("upper") {
            text = text.to_uppercase();
        } else if self.has("lower") {
            text = text.to_lowercase();
        } else if self.has("titled") {
            text = titled(&text);
        }
        match self.max.filter(|_| !self.has("soft_max")) {
            Some(max) => text.chars().take(max).collect(),
            None => text,
        }
    }

    pub fn bare(&self, shown: &str) -> String {
        if self.is_chips() {
            self.stuck(shown).join(",")
        } else if let Some(home) = &self.phone {
            let digits: String = shown.chars().filter(char::is_ascii_digit).collect();
            if digits.is_empty() || shown.starts_with('+') { String::new() } else { format!("+{}{digits}", country(home).dial) }
        } else if self.numeric {
            self.answer(shown).unwrap_or_else(|| shown.to_string()).replace(',', "")
        } else if self.has("bare") {
            shown.chars().filter(|c| c.is_alphanumeric()).collect()
        } else {
            shown.to_string()
        }
    }

    pub fn leave(&self, shown: &str) -> Option<String> {
        if let Some(done) = self.finish(shown) {
            return Some(done);
        }
        let kept = if self.has("trim") { shown.trim() } else { shown };
        let kept = if self.has("slug") { kept.trim_end_matches('-') } else { kept };
        (kept != shown).then(|| kept.to_string())
    }

    pub fn over(&self, shown: &str) -> usize {
        self.max.filter(|_| !self.is_chips()).map_or(0, |max| shown.chars().count().saturating_sub(max))
    }

    fn broken(&self, text: &str) -> Option<String> {
        self.rules.iter().map(|rule| verdict(rule, text)).find(|(ok, _)| !ok).map(|(_, says)| says).or_else(|| self.check.as_ref().and_then(|check| check(&if self.is_chips() { text.to_string() } else { self.bare(text) })))
    }

    pub fn fits(&self, one: &str) -> bool {
        self.broken(one).is_none()
    }

    pub fn problem(&self, shown: &str) -> Option<String> {
        if shown.trim().is_empty() {
            return self.required.then(|| "Fill this in".to_string());
        }
        if self.is_chips() {
            return self.stuck(shown).iter().find_map(|one| self.broken(one).map(|says| format!("{one}: {says}")));
        }
        if self.phone.as_deref().is_some_and(|home| digits(shown).len() + 3 < country(home).shape.matches('9').count()) {
            return Some("Finish typing the number".into());
        }
        let size = shown.chars().count();
        if !self.mask.is_empty() && !self.mask.contains(&'*') && size < self.pattern(shown).len() {
            return Some("Finish typing this".into());
        }
        if self.over(shown) > 0 {
            return Some(format!("{} too many", self.over(shown)));
        }
        if self.numeric {
            let Some(value) = number(&self.bare(shown)) else { return Some("Type a number".into()) };
            if let Some(from) = self.from.filter(|from| value < *from) {
                return Some(format!("{} or more", crate::kit::number(from)));
            }
            if let Some(to) = self.to.filter(|to| value > *to) {
                return Some(format!("{} or less", crate::kit::number(to)));
            }
        }
        self.broken(shown)
    }

    pub fn list(&self, shown: &str) -> Vec<(bool, String)> {
        self.rules.iter().map(|rule| verdict(rule, shown)).collect()
    }

    pub fn nudge(&self, shown: &str, up: bool) -> String {
        let now = number(shown).unwrap_or_else(|| self.from.unwrap_or_default().max(0.0) - if up { self.step } else { 0.0 });
        let next = now + if up { self.step } else { -self.step };
        self.spell(next.min(self.to.unwrap_or(f64::MAX)).max(self.from.unwrap_or(f64::MIN)))
    }

    pub fn level(&self, shown: &str) -> f64 {
        let (from, to) = (self.from.unwrap_or(0.0), self.to.unwrap_or(100.0));
        ((number(&self.bare(shown)).unwrap_or(from) - from) / (to - from).max(f64::EPSILON) * 100.0).clamp(0.0, 100.0)
    }

    pub fn track(&self, shown: &str) -> [String; 4] {
        let (from, to) = (self.from.unwrap_or(0.0), self.to.unwrap_or(100.0));
        [from, to, self.step, number(&self.bare(shown)).unwrap_or(from)].map(|value| value.to_string())
    }

    pub fn offers(&self, shown: &str, past: &[String]) -> Vec<Choice> {
        let (draft, head) = (self.draft(shown), self.head(shown));
        let at = draft.char_indices().rev().find(|(_, c)| c.is_whitespace()).map_or(0, |(at, c)| at + c.len_utf8());
        let (before, word) = draft.split_at(at);
        for (sign, all) in [('@', &self.mentions), ('/', &self.commands)] {
            if let Some(typed) = word.strip_prefix(sign).filter(|_| !all.is_empty() && (sign == '@' || at == 0)) {
                return sift(all.clone(), typed).into_iter().take(8).map(|one| Choice { value: format!("{head}{before}{sign}{} ", one.value), ..one }).collect();
            }
        }
        let whole = |text: String| Choice { value: text.clone(), text, hint: None, icon: None, group: None };
        if let Some((name, place)) = draft.split_once('@').filter(|(name, _)| !name.is_empty() && !self.domains.is_empty()) {
            return self.domains.iter().filter(|one| one.starts_with(place) && *one != place).map(|one| whole(format!("{name}@{one}"))).collect();
        }
        let stuck = self.stuck(shown);
        let all = past.iter().cloned().map(whole).chain(self.suggest.iter().filter(|one| !past.contains(&one.value)).cloned());
        let all = all.filter(|one| !stuck.contains(&one.value) && (one.value != draft || draft.is_empty())).collect();
        let end = if self.is_chips() { "," } else { "" };
        sift(all, draft).into_iter().take(8).map(|one| Choice { value: format!("{head}{}{end}", one.value), ..one }).collect()
    }

    pub fn known(&self, shown: &str) -> bool {
        self.suggest.iter().any(|one| one.value == shown)
    }

    pub fn ghost(&self, shown: &str, offers: &[Choice]) -> Option<String> {
        if let Some(answer) = self.answer(shown) {
            return Some(format!("  = {answer}"));
        }
        if shown.is_empty() || !self.has("complete") || self.is_chips() {
            return None;
        }
        offers.iter().find(|one| find(&one.value, shown) == Some(0)).map(|one| one.value.chars().skip(shown.chars().count()).collect())
    }

    pub fn remains(&self, shown: &str) -> Option<String> {
        let rest = self.rest.as_ref()?;
        Some(rest.iter().skip(shown.chars().count()).collect())
    }
}

impl<N> Field<N> {
    pub fn first_unit(&self, bound: Option<&String>) -> String {
        let start = self.unit.clone().or_else(|| self.country.clone());
        if self.look.has("phone") {
            let start = start.unwrap_or_else(|| "US".into());
            return bound.or(self.value.as_ref()).and_then(|text| abroad(text, &start)).map_or(start, |(there, _)| there.code.into());
        }
        start.or_else(|| self.units.as_ref().and_then(|all| all.0.first()).map(|one| one.value.clone())).unwrap_or_default()
    }

    pub fn unit_now(&self, own: String, outside: Option<&String>) -> String {
        if self.look.has("phone") {
            return outside.and_then(|text| abroad(text, &own)).map_or(own, |(there, _)| there.code.into());
        }
        self.unit.clone().filter(|_| self.onunit.is_some()).unwrap_or(own)
    }

    fn searches(&self) -> bool {
        self.enter_key.as_deref() == Some("search")
    }

    pub fn unit_name(&self) -> &'static str {
        if self.searches() { "Search in" } else { "Unit" }
    }

    pub fn press_name(&self) -> &'static str {
        if self.searches() { "Search" } else { "Send" }
    }

    pub fn is_tall(&self) -> bool {
        self.look.has("prompt")
    }

    pub fn sign(&self, shown: &str) -> Option<Visual> {
        self.look.has("palette").then(|| swatch(shown)).flatten()
    }

    pub fn plan(&mut self, home: &str) -> Plan {
        let preset = self.mask.as_deref().and_then(|name| MASKS.iter().find(|(known, ..)| *known == name));
        let mask: Vec<char> = preset.map(|(_, pattern, _)| *pattern).or(self.mask.as_deref()).unwrap_or_default().chars().collect();
        let rest = self.guide.take().map(|text| text.chars().collect()).or_else(|| {
            self.look.has("guide").then(|| match preset {
                Some((.., rest)) => rest.chars().collect(),
                None => mask.iter().map(|slot| if matches!(slot, '9' | 'a' | '*') { '_' } else { *slot }).collect(),
            })
        });
        let mut words = self.look.words.clone();
        if self.mask.as_deref() == Some("iban") {
            words.push("upper");
        }
        let domains = self.domains.take().map(|list| list.0).or_else(|| self.look.has("domains").then(|| MAILS.map(String::from).to_vec())).unwrap_or_default();
        let list = |picks: Option<Picks>| picks.unwrap_or_default().0;
        Plan {
            phone: self.look.has("phone").then(|| home.to_string()),
            mentions: list(self.mentions.take()),
            commands: list(self.commands.take()),
            mask,
            rest,
            card: self.mask.as_deref() == Some("card"),
            only: self.only.take(),
            decimals: self.decimals.map(|places| places.get().max(0.0) as usize).or_else(|| self.look.has("money").then_some(2)),
            numeric: self.step.is_some() || self.decimals.is_some() || self.from.is_some() || self.to.is_some() || ["money", "grouped", "steps", "math", "slider"].iter().any(|word| self.look.has(word)),
            from: self.from.map(|value| value.get()),
            to: self.to.map(|value| value.get()),
            step: self.step.map_or(1.0, |value| value.get()),
            max: self.max.map(|most| most.get().max(0.0) as usize),
            required: self.required_now(),
            rules: self.rules.take().unwrap_or_default().0,
            check: self.check.take(),
            suggest: list(self.suggest.take()),
            domains,
            words,
        }
    }

    pub fn steps(&self) -> bool {
        self.look.has("steps") || self.step.is_some()
    }

    pub fn lists(&self) -> bool {
        self.suggest.is_some() || self.mentions.is_some() || self.commands.is_some() || self.recent.is_some() || self.domains.is_some() || self.look.has("domains")
    }

    pub fn keyboard_attr(&self, plan: &Plan) -> Option<String> {
        self.keyboard.clone().or_else(|| {
            let name = if plan.has("math") {
                return None;
            } else if plan.phone.is_some() {
                "tel"
            } else if plan.numeric {
                if plan.decimals == Some(0) { "numeric" } else { "decimal" }
            } else if self.mask.as_deref() == Some("phone") {
                "tel"
            } else if self.look.has("digits") || (!plan.mask.is_empty() && !plan.mask.iter().any(|slot| matches!(slot, 'a' | '*'))) {
                "numeric"
            } else if plan.rules.iter().any(|rule| rule.starts_with("email")) {
                "email"
            } else {
                return None;
            };
            Some(name.into())
        })
    }

    pub fn enter_attr(&self) -> Option<String> {
        self.enter_key.clone().or_else(|| self.look.has("send").then(|| "send".into())).or_else(|| self.enter.is_some().then(|| "go".into()))
    }

    pub fn long_attr(&self) -> Option<String> {
        self.max.filter(|_| !self.look.has("soft_max") && !self.look.has("chips") && self.mask.is_none()).map(|most| most.to_string())
    }

    pub fn name_place(&self) -> Option<&'static str> {
        ["float", "notch", "inset"].into_iter().find(|word| self.look.has(word))
    }

    pub fn name_class(&self) -> String {
        let patch = if self.look.has("notch") { "bg-linear-to-b from-transparent from-45% to-white to-45% dark:to-stone-900" } else { "" };
        crate::tw(&cx(&["ot-name font-medium text-stone-500 dark:text-stone-400", patch]), self.label_class.as_deref())
    }

    pub fn whole_class(&self) -> String {
        let beside = if self.look.has("beside") { "sm:grid-cols-[minmax(6rem,10rem)_minmax(0,1fr)] sm:items-start sm:gap-x-4 sm:[&>*]:col-start-2 sm:[&>:first-child]:col-start-1 sm:[&>:first-child]:row-start-1 sm:[&>:first-child]:pt-3" } else { "" };
        self.look.finish(&cx(&["grid w-full min-w-0 grid-cols-[minmax(0,1fr)] content-start gap-1.5 [anchor-scope:--ot]", beside]))
    }

    pub fn room_class(&self) -> String {
        let look = &self.look;
        let extra = cx(&[
            if look.radius.is_none() && look.has("prompt") { "rounded-3xl" } else { "" },
            if ["holo", "cyber", "clay", "crystal", "orbit"].iter().any(|word| look.has(word)) { PAPER } else { "" },
            if matches!(self.name_place(), Some("float" | "inset")) { look.pick(TALL) } else { "" },
            if look.has("prompt") { PROMPT } else if look.has("chips") { look.pick(ROOM) } else { "" },
            if look.has("terminal") { TERMINAL } else if look.has("raised") { RAISED } else if look.has("edit") { EDIT } else { "" },
            if look.has("big") { "h-auto py-2 text-2xl font-semibold sm:text-3xl" } else { "" },
        ]);
        let base = crate::tw(&cx(&["ot-box isolate [anchor-name:--ot]", &shell(look)]), Some(&extra));
        crate::tw(&base, self.box_class.as_deref())
    }

    pub fn text_class(&self) -> String {
        let look = &self.look;
        let extra = cx(&[
            if look.has("terminal") { "font-mono text-emerald-300 placeholder:text-stone-400 dark:text-emerald-300" } else { "" },
            if look.has("prompt") { "block max-h-60 w-full resize-none overflow-y-auto text-[1.05em] leading-relaxed [field-sizing:content]" } else if look.has("chips") { "min-w-24 py-1" } else { "" },
            if look.has("mono") || look.has("cyber") { "font-mono tracking-wide" } else { "" },
            if look.has("center") { "text-center" } else { "" },
            if matches!(self.name_place(), Some("float" | "inset")) { "pt-4" } else { "" },
        ]);
        crate::tw(&crate::tw(CONTROL, Some(&extra)), self.input_class.as_deref())
    }

    pub fn ghost_class(&self) -> String {
        cx(&["ot-ghost bg-transparent text-stone-500 dark:text-stone-400", if self.look.has("mono") || self.look.has("terminal") { "font-mono" } else { "" }, if self.look.has("mono") { "tracking-wide" } else { "" }, if matches!(self.name_place(), Some("float" | "inset")) { "pt-4" } else { "" }])
    }

    pub fn part_class(&self, first: bool) -> String {
        if self.look.has("underline") {
            return "flex shrink-0 items-center text-stone-600 dark:text-stone-300".into();
        }
        let part = if self.look.has("terminal") { crate::tw(PART, Some("border-white/15 bg-white/[0.08] text-stone-300")) } else { PART.into() };
        if first {
            cx(&[&part, "rounded-l-[inherit] border-r", self.look.pick(FIRST)])
        } else {
            cx(&[&part, "rounded-r-[inherit] border-l", self.look.pick(LAST)])
        }
    }

    pub fn press_class(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        let icon = self.button.is_none();
        let place = if self.look.has("joined") {
            cx(&["self-stretch rounded-r-[inherit] text-sm", self.look.pick(LAST)])
        } else if icon {
            cx(&["place-items-center px-0", self.look.pick(ROUND), if self.look.has("prompt") || self.look.radius == Some(crate::Radius::Full) { "rounded-full" } else { "rounded-lg" }])
        } else {
            cx(&[self.look.pick(PRESS), if self.look.radius == Some(crate::Radius::Full) { "rounded-full" } else { "rounded-lg" }])
        };
        cx(&["ot-press inline-flex shrink-0 cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap font-semibold shadow-[inset_0_1px_0_rgba(255,255,255,0.25),0_6px_14px_-8px_rgba(0,0,0,0.6)] transition duration-200 hover:brightness-110 active:scale-95 focus-visible:outline-2 focus-visible:outline-offset-2 aria-disabled:cursor-not-allowed aria-disabled:opacity-60", tone.solid, &place])
    }

    pub fn marks(&self) -> Option<String> {
        let names: Vec<&str> = FOCUS.iter().map(|(name, _)| *name).chain(["prompt", "chips"]).filter(|name| self.look.has(name)).collect();
        (!names.is_empty()).then(|| names.join(" "))
    }

    pub fn motion_name(&self) -> Option<&'static str> {
        fx::motion(self.motion.as_deref()?, false).map(|(name, _)| name)
    }

    pub fn layers(&self) -> Vec<Bit> {
        let tone = self.look.tone_or(Color::Primary);
        FOCUS.iter().map(|(name, _)| *name).filter(|name| self.look.has(name) && !matches!(*name, "lift" | "appear" | "expand" | "terminal")).map(|name| Bit::hidden(format!("ot-e ot-e-{name} {}", tone.text))).collect()
    }

    pub fn sheet(&self) -> String {
        let mut all = String::from(BASE);
        if self.name_place().is_some() {
            all.push_str(NAMES);
        }
        if self.look.has("voice") {
            all.push_str(LISTEN);
        }
        FOCUS.iter().filter(|(name, _)| self.look.has(name)).for_each(|(_, css)| all.push_str(css));
        if let Some((_, css)) = self.motion.as_deref().and_then(|name| fx::motion(name, false)) {
            all.push_str(&css.replace(":is(:hover,:focus-visible)>.ot-icon", ":focus-within>.ot-icon"));
        }
        all.push_str(&turns(self.placeholders.as_ref().map_or(0, Strs::len)));
        all
    }

    pub fn says(&self, plan: &Plan, shown: &str, mood: &Mood, problem: Option<&String>) -> Option<(&'static str, String)> {
        if let Some(error) = &self.error {
            return Some(("bad", error.clone()));
        }
        let loud = mood.touched || plan.over(shown) > 0 || (self.look.has("live") && !shown.is_empty());
        match problem {
            Some(problem) if loud => return Some(("bad", problem.clone())),
            None if !shown.is_empty() && self.good.is_some() => return self.good.clone().map(|good| ("good", good)),
            _ => {}
        }
        if mood.caps && self.look.has("eye") {
            return Some(("warn", "Caps Lock is on".into()));
        }
        self.warn.clone().map(|warn| ("warn", warn)).or_else(|| self.hint.clone().map(|hint| ("hint", hint)))
    }

    pub fn counts(&self, shown: &str) -> Option<(String, f64, bool)> {
        ["counter", "counter_ring", "counter_bar"].iter().any(|word| self.look.has(word)).then(|| {
            let size = if self.look.has("chips") { shown.matches(',').count() } else { shown.chars().count() };
            let Some(max) = self.max.map(|max| max.get().max(1.0)) else { return (size.to_string(), 0.0, false) };
            (if self.look.has("counter_ring") { format!("{}", max - size as f64) } else { format!("{size}/{max}") }, (size as f64 / max * 100.0).min(100.0), size as f64 > max)
        })
    }
}

fn turns(count: usize) -> String {
    if count == 0 {
        return String::new();
    }
    let (each, share) = (3.0, 100.0 / count as f64);
    let mut css = format!(
        ".ot-turns{{position:absolute;inset:0;pointer-events:none;overflow:hidden}}.ot-turns>*{{position:absolute;inset:0;display:flex;align-items:center;white-space:nowrap;clip-path:inset(0 100% 0 0)}}.ot-turns>:first-child{{clip-path:none}}\
.ot-well:not(:has(:placeholder-shown))>.ot-turns{{display:none}}\
@keyframes ot-e-type{{0%{{clip-path:inset(0 100% 0 0)}}{:.2}%,{:.2}%{{clip-path:inset(0)}}{:.2}%,to{{clip-path:inset(0 100% 0 0)}}}}@media(prefers-reduced-motion:no-preference){{.ot-turns>*,.ot-turns>:first-child{{clip-path:inset(0 100% 0 0);animation:ot-e-type {:.1}s linear infinite}}",
        share * 0.35,
        share * 0.8,
        share * 0.98,
        each * count as f64,
    );
    for at in 1..count {
        css.push_str(&format!(".ot-turns>:nth-child({}){{animation-delay:{:.1}s}}", at + 1, each * at as f64));
    }
    css.push('}');
    css
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh_field {
    ([] $($n:tt)*) => { $crate::__light_field!($($n)*) };
    ([label $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([loading $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([placeholder $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([hint $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([icon $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([end $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([kind $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([name $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([value $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([max $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([keys $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([autocomplete $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([input_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([box_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([label_class $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([($(clear)? $(required)? $(disabled)? $(readonly)? $(underline)? $(autofocus)? $(eye)? $(loading)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(gradient)? $(glass)? $(dashed)? $(shadow)? $(flat)? $(bordered)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $($n:tt)*) => { $crate::__weigh_field!([$($o)*] $($n)*) };
    ([$rich:tt $($o:tt)*] $($n:tt)*) => { $crate::__menu_field!([$rich $($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __menu_field {
    ([] $($n:tt)*) => { $crate::__rich_field!([] $($n)*) };
    ([units $($o:tt)*] $($n:tt)*) => { $crate::__rich_field!([menu] $($n)*) };
    ([(phone) $($o:tt)*] $($n:tt)*) => { $crate::__rich_field!([menu] $($n)*) };
    ([(emoji) $($o:tt)*] $($n:tt)*) => { $crate::__rich_field!([menu] $($n)*) };
    ([(palette) $($o:tt)*] $($n:tt)*) => { $crate::__rich_field!([menu] $($n)*) };
    ([$other:tt $($o:tt)*] $($n:tt)*) => { $crate::__menu_field!([$($o)*] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __menus {
    ([] $($n:tt)*) => { (::core::option::Option::<::std::vec::Vec<Node>>::None, ::std::vec::Vec::<Node>::new()) };
    ([menu] $p:ident $id:ident $frozen:ident $put:ident $unit:ident $now:ident $shown:ident) => {{
        let __frame = $crate::Look { size: $p.look.size, color: $p.look.color, ..::core::default::Default::default() };
        let __menu = |__name: &'static str, __key: &'static str, __items: ::std::vec::Vec<$crate::kit::form::Choice>, __picked: &str, __grid: bool, __class: ::std::string::String, __face: Node, __choose: ::std::rc::Rc<dyn Fn(::std::string::String)>| -> ::std::vec::Vec<Node> {
            let __open: State<$crate::kit::picks::Menu> = state($crate::kit::picks::Menu::default());
            let __now = __open.get();
            let __opening = keep(false);
            effect(__now.shut, move || if __open.with(|__menu| __menu.shut) {
                timer::after(80, move || __open.set($crate::kit::picks::Menu::default()));
            });
            let __list = ::std::format!("{}-{}", $id, __key);
            let __search = ::std::format!("{__list}-search");
            let __many = __items.len() > 7;
            let __items = if __many && !__now.on { ::std::vec::Vec::new() } else { $crate::kit::picks::sift(__items, &__now.typed) };
            let __start = ::std::format!("{}-{}", __list, __items.iter().position(|__one| __one.value == __picked).unwrap_or(0));
            let (__none, __best) = (__now.on && __items.is_empty(), __items.first().map(|__one| __one.value.clone()));
            let __ll = $crate::kit::picks::menu_look(&__frame, __grid);
            let __row_pick = ::std::rc::Rc::clone(&__choose);
            let (__rows, _) = $crate::__pk_options!(
                __list.clone(), __items, |__one: &str| __one == __picked, move |__one: ::std::string::String| __row_pick(__one), "", !__many, __many.then(|| __search.clone()), || {}, &__ll,
                ["popovertarget": __list.clone(), "popovertargetaction": "hide",], ::core::option::Option::None
            );
            let __down = __start.clone();
            ::std::vec![
                button![
                    class: __class, "type": "button", "popovertarget": __list.clone(), aria-haspopup: "dialog", aria-controls: __list.clone(),
                    aria-label: if __picked.is_empty() { __name.to_string() } else { ::std::format!("{__name}: {__picked}") }, "title": __name, disabled: $frozen,
                    onkeydown: move |__e: Event| if __e.key == "ArrowDown" { page::focus(&__start) },
                    __face,
                ],
                div![
                    id: __list.clone(), "popover": if __now.shut { "manual" } else { "auto" }, role: "dialog", class: __ll.panel.clone(), aria-label: __name,
                    ontoggle: move || if __opening.get() {
                        __opening.set(false);
                    } else {
                        __open.set($crate::kit::picks::Menu::default());
                    },
                    __many.then(|| div![class: "sticky -top-1 z-10 -mx-1 -mt-1 mb-1 rounded-t-xl bg-inherit p-2", div![class: $crate::kit::form::box_classes(&__frame, "", ::core::option::Option::None),
                        span![class: $crate::kit::field::SLOT, aria-hidden: "true", markup($crate::icons::search().to_string())],
                        input![class: $crate::kit::field::CONTROL, id: __search, "type": "text", "form": "", value: __now.typed.clone(), autofocus: true, "autocomplete": "off", "spellcheck": "false", placeholder: "Search…", aria-label: "Search the list",
                            onfocus: move |_| if !__open.with(|__menu| __menu.on) {
                                __opening.set(true);
                                __open.update(|__menu| __menu.on = true);
                            },
                            oninput: move |__e: Event| __open.update(|__menu| __menu.typed = __e.value),
                            onkeydown: move |__e: Event| match __e.key.as_str() {
                                "ArrowDown" => page::focus(&__down),
                                "Enter" => if let ::core::option::Option::Some(__best) = __best.clone() {
                                    __choose(__best);
                                    __open.update(|__menu| __menu.shut = true);
                                },
                                _ => {}
                            }],
                    ]]),
                    div![role: "listbox", aria-label: __name, class: __grid.then_some("flex flex-wrap gap-1 p-1.5"), __rows],
                    __none.then(|| p![class: __ll.empty, role: "status", "Nothing found"]),
                    span![hidden: true, aria-hidden: "true", span![class: __ll.sample()], span![class: __ll.empty]],
                ],
            ]
        };
        let __phone = $p.look.has("phone");
        let __choices = if __phone { ::core::option::Option::Some($crate::kit::picks::countries()) } else { $p.units.take().map(|__units| __units.0) };
        let __units = __choices.map(|__choices| {
            let __one = __choices.iter().find(|__one| __one.value == $now).cloned();
            let __words = if __phone { __one.as_ref().and_then(|__one| __one.hint.clone()) } else { __one.as_ref().map(|__one| __one.text.clone()) };
            let __face = Node::from(::std::vec![
                $crate::__icon!(__one.and_then(|__one| __one.icon), "inline-flex text-[1.2em] leading-none").unwrap_or_else(|| Node::from(::std::vec::Vec::<Node>::new())),
                span![__words],
                span![class: "inline-flex opacity-60", aria-hidden: "true", markup($crate::icons::chevron_down().to_string())],
            ]);
            let (__onunit, __put, __shown) = ($p.onunit.take(), ::std::rc::Rc::clone(&$put), $shown.clone());
            __menu(if __phone { "Country" } else { $p.unit_name() }, "unit", __choices, &$now, false, $crate::kit::cx(&[$crate::kit::entry::UNIT, if __phone || $p.look.has("units_first") { "-ml-1.5" } else { "-mr-1.5" }]), __face, ::std::rc::Rc::new(move |__new: ::std::string::String| {
                if __phone && !__shown.is_empty() {
                    __put(::std::format!("+{}{__shown}", $crate::kit::picks::country(&__new).dial), false);
                }
                $unit.set(__new.clone());
                if let ::core::option::Option::Some(__onunit) = &__onunit {
                    __onunit(__new);
                }
            }))
        });
        let mut __extras: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        for (__word, __name, __icon) in [("emoji", "Add an emoji", $crate::icons::smile().to_string()), ("palette", "Pick a color", $crate::icons::palette().to_string())] {
            if $p.look.has(__word) {
                let (__put, __shown, __adds, __id) = (::std::rc::Rc::clone(&$put), $shown.clone(), __word == "emoji", $id.clone());
                let __items = if __adds { $crate::kit::picks::emoji() } else { $crate::kit::picks::palette() };
                __extras.extend(__menu(__name, __word, __items, if __adds { "" } else { &$shown }, true, $crate::kit::entry::TOOL.into(), markup(__icon), ::std::rc::Rc::new(move |__new: ::std::string::String| {
                    __put(if __adds { ::std::format!("{__shown}{__new}") } else { __new }, false);
                    let __id = __id.clone();
                    timer::after(60, move || page::focus(&__id));
                })));
            }
        }
        (__units, __extras)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __rich_field {
    ($menu:tt $p:ident $a:tt $b:tt search) => { $crate::__sr_stage!($menu $p $a $b) };
    ($menu:tt $p:ident $a:tt [$b:expr]) => {{
        let __read: ::std::rc::Rc<dyn Fn() -> ::core::option::Option<::std::string::String>> = ::std::rc::Rc::new(move || ::core::option::Option::Some($b.get().to_string()));
        let __tell: ::std::rc::Rc<dyn Fn(&str)> = ::std::rc::Rc::new(move |__text: &str| if let ::core::result::Result::Ok(__new) = __text.parse() { $b.set(__new) });
        $crate::__entry!($menu $p $a __read __tell)
    }};
    ($menu:tt $p:ident $a:tt []) => {{
        let __read: ::std::rc::Rc<dyn Fn() -> ::core::option::Option<::std::string::String>> = ::std::rc::Rc::new(|| ::core::option::Option::None);
        let __tell: ::std::rc::Rc<dyn Fn(&str)> = ::std::rc::Rc::new(|_: &str| {});
        $crate::__entry!($menu $p $a __read __tell)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __entry {
    ($menu:tt $p:ident [] $read:ident $tell:ident) => {{
        #[allow(unused_mut)]
        fn __draw(mut __p: $crate::kit::Field<Node>, __read: ::std::rc::Rc<dyn Fn() -> ::core::option::Option<::std::string::String>>, __tell: ::std::rc::Rc<dyn Fn(&str)>) -> Node {
            $crate::__entry!(@draw $menu __p [] __read __tell)
        }
        __draw($p, $read, $tell)
    }};
    ($menu:tt $p:ident $a:tt $read:ident $tell:ident) => { $crate::__entry!(@draw $menu $p $a $read $tell) };
    (@draw $menu:tt $p:ident [$($a:tt)*] $read:ident $tell:ident) => {$crate::kit::entry::stage(|| {
        let __uid = uid();
        let __id = $p.id(&__uid);
        let __lists = $p.lists();
        let __sheet = $p.sheet();
        let __bound = $read();
        let __sent = keep(__bound.clone());
        let __outside = __bound != __sent.get();
        let __unit: State<::std::string::String> = state($p.first_unit(__bound.as_ref()));
        let __unit_now = $p.unit_now(__unit.get(), __bound.as_ref().filter(|_| __outside));
        let __plan = ::std::rc::Rc::new($p.plan(&__unit_now));
        let (__chips, __tall) = (__plan.is_chips(), $p.is_tall());
        let __first = __plan.accept(&__bound.clone().or_else(|| $p.value.take()).unwrap_or_default());
        let __swallow = keep(false);
        let __origin = keep(__first.clone());
        let __raw: State<::std::string::String> = state(__first);
        let __mood: State<$crate::kit::entry::Mood> = state($crate::kit::entry::Mood::default());
        let (__start,__ticks, __holding, __composing) = (keep(::std::string::String::new()), keep(0u32), keep(false), keep(false));
        let __past: State<::std::vec::Vec<::std::string::String>> = state(::std::vec::Vec::new());
        let __hearing = keep(::core::option::Option::<::std::rc::Rc<dyn Fn()>>::None);
        let __copier = copier();
        let __text = if __outside { __plan.accept(&__bound.unwrap_or_default()) } else { __raw.get() };
        let __shown = if __composing.get() { __text.clone() } else { __plan.dress(&__text) };
        {
            let __plan = ::std::rc::Rc::clone(&__plan);
            effect(__raw.get(), move || {
                let __now = __raw.get();
                let __clean = __plan.dress(&__now);
                if __clean != __now && !__composing.get() {
                    __raw.set(__clean);
                }
            });
        }
        let __put: ::std::rc::Rc<dyn Fn(::std::string::String, bool)> = {
            let (__plan, __settle) = (::std::rc::Rc::clone(&__plan), $p.settle.take());
            let __wait = $p.wait.map_or(400, |__wait| __wait.get().max(0.0) as u32);
            ::std::rc::Rc::new(move |__new: ::std::string::String, __typed: bool| {
                let __moved = __plan.moved(&__new).map(::std::rc::Rc::new);
                let __plan = __moved.as_ref().unwrap_or(&__plan);
                if let ::core::option::Option::Some(__home) = __plan.home() {
                    __unit.set(__home.clone());
                }
                let __clean = if __composing.get() { __new.clone() } else { __plan.dress(&__new) };
                let __bare = __plan.bare(&__clean);
                __raw.set(if __typed { __new } else { __clean });
                $tell(&__bare);
                __sent.set($read());
                __mood.update(|__mood| {
                    __mood.typed = true;
                    __mood.fresh = __typed;
                    __mood.open = __typed;
                    __mood.at = ::core::option::Option::None;
                });
                if let ::core::option::Option::Some(__settle) = __settle.clone() {
                    let __mine = __ticks.get().wrapping_add(1);
                    __ticks.set(__mine);
                    timer::after(__wait, move || if __ticks.get() == __mine { __settle(__bare) });
                }
            })
        };
        if let ::core::option::Option::Some(__name) = $p.remember.take() {
            let (__read, __put, __now) = (keep(false), ::std::rc::Rc::clone(&__put), __shown.clone());
            effect(__shown.clone(), move || {
                if __read.get() {
                    return storage::local::set(&__name, &__now);
                }
                __read.set(true);
                if let ::core::option::Option::Some(__kept) = storage::local::get(&__name).filter(|__kept| *__kept != __now) {
                    __put(__kept, false);
                }
            });
        }
        let __recent = $p.recent.take();
        if let ::core::option::Option::Some(__name) = __recent.clone() {
            effect((), move || if let ::core::option::Option::Some(__kept) = storage::local::get(&__name) {
                __past.set(__kept.lines().map(::std::string::ToString::to_string).collect());
            });
        }
        if let ::core::option::Option::Some(__keys) = $p.hotkey.take() {
            let __id = __id.clone();
            hotkey(&__keys, move || page::focus(&__id));
        }
        let __now = __mood.get();
        let __problem = __plan.problem(&__shown);
        if let ::core::option::Option::Some(__valid) = $p.valid.take() {
            let __fine = __problem.is_none();
            effect(__fine, move || __valid(__fine));
        }
        let (__off, __still) = ($p.disabled_now(), $p.look.has("readonly") || ($p.look.has("lock") && !__now.unlocked));
        let __frozen = __off || __still;
        let __offers = if __lists && !__frozen && __now.open { __plan.offers(&__shown, &__past.get()) } else { ::std::vec::Vec::new() };
        let __seek = __plan.seek(&__shown).to_string();
        let __ghost = if __now.fresh { __plan.ghost(&__shown, &__offers) } else { ::core::option::Option::None };
        let __remains = __plan.remains(&__shown);
        let __says = $p.says(&__plan, &__shown, &__now, __problem.as_ref());
        let __tone = __says.as_ref().map(|(__tone, _)| *__tone);
        let __bad = __tone == ::core::option::Option::Some("bad");
        let __ticked = $p.look.has("tick") && !__bad && __problem.is_none() && !__shown.is_empty();
        let __busy = $crate::kit::field::waits($p.loading, &$p.look) == ::core::option::Option::Some(true);
        let __hint_id = __says.is_some().then(|| ::std::format!("{__id}-hint"));
        let __list_id = ::std::format!("{__id}-list");
        let __label = $p.label.take();
        let (__haptic, __sound, __edit) = ($p.look.has("haptic"), $p.look.has("sound"), $p.look.has("edit"));
        let __go: ::std::rc::Rc<dyn Fn()> = {
            let (__plan, __put, __enter, __id) = (::std::rc::Rc::clone(&__plan), ::std::rc::Rc::clone(&__put), $p.enter.clone(), __id.clone());
            let (__shown, __problem, __empties) = (__shown.clone(), __problem.is_some(), $p.look.has("empties"));
            ::std::rc::Rc::new(move || {
                if __busy || __frozen {
                    return;
                }
                __mood.update(|__mood| {
                    __mood.touched = true;
                    __mood.open = false;
                    __mood.shakes += u32::from(__problem);
                });
                if __haptic {
                    vibrate::pulse(if __problem { 40 } else { 12 });
                }
                if __sound {
                    audio::play(&audio::Tone { frequency: if __problem { 220.0 } else { 660.0 }, milliseconds: 60, volume: 0.08, ..::core::default::Default::default() });
                }
                if __problem {
                    return page::focus(&__id);
                }
                if let ::core::option::Option::Some(__name) = __recent.as_ref().filter(|_| !__shown.is_empty()) {
                    let __all = $crate::kit::entry::recall(&__past.get(), &__shown);
                    storage::local::set(__name, &__all.join("\n"));
                    __past.set(__all);
                }
                if let ::core::option::Option::Some(__enter) = &__enter {
                    __enter(__plan.bare(&__shown));
                }
                if __empties {
                    __put(::std::string::String::new(), false);
                    __mood.update(|__mood| __mood.touched = false);
                }
                if __edit {
                    __start.set(__shown.clone());
                    page::blur(&__id);
                }
            })
        };
        let __pick: ::std::rc::Rc<dyn Fn(::std::string::String)> = {
            let (__put, __id) = (::std::rc::Rc::clone(&__put), __id.clone());
            ::std::rc::Rc::new(move |__new| {
                __put(__new, false);
                __holding.set(false);
                page::focus(&__id);
                __mood.update(|__mood| __mood.open = false);
            })
        };
        let __steps = $p.steps();
        let __shut = ($p.look.has("eye") && !__now.shown).then(|| ::std::string::String::from("password"));
        let __kind = if $p.look.has("eye") { __shut.unwrap_or_else(|| "text".into()) } else { $p.kind.take().filter(|__kind| __kind != "number").unwrap_or_else(|| "text".into()) };
        let __open = !__offers.is_empty();
        let __input = {
            let (__typing, __keyed, __left) = (::std::rc::Rc::clone(&__put), ::std::rc::Rc::clone(&__put), ::std::rc::Rc::clone(&__put));
            let (__plan_keys, __plan_left, __go, __pick) = (::std::rc::Rc::clone(&__plan), ::std::rc::Rc::clone(&__plan), ::std::rc::Rc::clone(&__go), ::std::rc::Rc::clone(&__pick));
            let (__offers, __ghost) = (__offers.clone(), __ghost.clone());
            let (__at_keys, __at_focus, __at_left) = (__shown.clone(), __shown.clone(), __shown.clone());
            let (__head, __draft) = (__plan.head(&__shown).to_string(), __plan.draft(&__text).to_string());
            let __hint_text = $p.placeholder.clone().or_else(|| __plan.sample()).filter(|_| __remains.is_none() && __head.is_empty());
            let (__id_focus, __all, __restores) = (__id.clone(), $p.look.has("select_all"), __edit || $p.look.has("undo"));
            let (__more, __eye) = (__now.clone(), $p.look.has("eye"));
            let mut __line = $crate::__join!(input![
                value: __draft, class: $p.text_class(), id: __id.clone(), "type": (!__tall).then_some(__kind), "rows": __tall.then_some("1"), name: $p.name.take().filter(|_| !__chips && !$p.look.has("phone")),
                placeholder: __hint_text.unwrap_or_else(|| " ".into()),
                required: $p.required_now(), disabled: __off, readonly: __still, autofocus: $p.look.has("autofocus"), "maxlength": $p.long_attr(),
                "autocomplete": $p.autocomplete.take().or_else(|| __lists.then(|| "off".into())), "inputmode": $p.keyboard_attr(&__plan), "enterkeyhint": $p.enter_attr(),
                aria-invalid: __bad.then_some("true"), aria-describedby: __hint_id.clone(), aria-busy: __busy.then_some("true"),
                aria-label: if __label.is_none() { $p.placeholder.clone().or_else(|| $p.placeholders.as_ref().and_then(|__all| __all.get(0).map(::std::string::ToString::to_string))) } else { ::core::option::Option::None },
                role: __lists.then_some("combobox"), aria-autocomplete: __lists.then_some("list"), aria-expanded: __lists.then(|| __open.to_string()),
                aria-controls: __open.then(|| __list_id.clone()), aria-activedescendant: __now.at.filter(|_| __open).map(|__at| ::std::format!("{__list_id}-{__at}")),
                oninput: move |__e: Event| {
                    if __swallow.get() {
                        __swallow.set(false);
                        let __kept = __raw.get();
                        __raw.set(__e.value);
                        timer::after(0, move || __raw.set(__kept));
                        return;
                    }
                    __typing(::std::format!("{__head}{}", __e.value), true);
                },
                oncompositionstart: move |_| __composing.set(true),
                oncompositionend: move |_| {
                    __composing.set(false);
                    __raw.update(|_| {});
                },
                onfocus: move |_| {
                    __start.set(__at_focus.clone());
                    __mood.update(|__mood| __mood.open = true);
                    if __all {
                        page::select(&__id_focus);
                    }
                },
                onblur: move |_| {
                    if __holding.get() {
                        timer::after(1500, move || if __holding.get() {
                            __holding.set(false);
                            __mood.update(|__mood| __mood.open = false);
                        });
                        return;
                    }
                    if let ::core::option::Option::Some(__kept) = __plan_left.leave(&__at_left) {
                        __left(__kept, false);
                    }
                    __mood.update(|__mood| {
                        __mood.open = false;
                        __mood.fresh = false;
                        __mood.touched |= __mood.typed || !__at_left.is_empty();
                    });
                },
                onkeydown: move |__e: Event| {
                    let __loud = $crate::kit::form::one_letter(&__e.key) && __e.key.chars().all(char::is_uppercase) && !__e.shift;
                    if __eye && (__loud || $crate::kit::form::one_letter(&__e.key)) && __more.caps != __loud {
                        __mood.update(|__mood| __mood.caps = __loud);
                    }
                    match __e.key.as_str() {
                    "Enter" if __tall && __e.shift => {}
                    "Backspace" if __chips && !__frozen && __plan_keys.draft(&__at_keys).is_empty() && !__at_keys.is_empty() => __keyed(__plan_keys.without(&__at_keys, __plan_keys.stuck(&__at_keys).len() - 1), false),
                    __key @ ("ArrowDown" | "ArrowUp") if __open => {
                        let (__down, __count) = (__key == "ArrowDown", __offers.len());
                        let __next = match __more.at {
                            ::core::option::Option::None => if __down { 0 } else { __count - 1 },
                            ::core::option::Option::Some(__at) => (__at + if __down { 1 } else { __count - 1 }) % __count,
                        };
                        __mood.update(|__mood| __mood.at = ::core::option::Option::Some(__next));
                    }
                    __key @ ("ArrowDown" | "ArrowUp") if __steps && !__frozen => __keyed(__plan_keys.nudge(&__at_keys, __key == "ArrowUp"), false),
                    "ArrowDown" => __mood.update(|__mood| __mood.open = true),
                    "Enter" if !__composing.get() => {
                        __swallow.set(__tall);
                        match (__more.at.and_then(|__at| __offers.get(__at)).filter(|_| __open), __plan_keys.finish(&__at_keys)) {
                            (::core::option::Option::Some(__one), _) => __pick(__one.value.clone()),
                            (::core::option::Option::None, ::core::option::Option::Some(__done)) => __keyed(__done, false),
                            _ => __go(),
                        }
                    }
                    "ArrowRight" | "End" => if let ::core::option::Option::Some(__rest) = &__ghost {
                        __keyed(__plan_keys.answer(&__at_keys).unwrap_or_else(|| ::std::format!("{__at_keys}{__rest}")), false);
                    },
                    "ArrowLeft" | "Home" => __mood.update(|__mood| __mood.fresh = false),
                    "Escape" if __open => __mood.update(|__mood| __mood.open = false),
                    "Escape" if __restores && !__frozen => __keyed(__start.get(), false),
                    _ => {}
                    }
                },
            ]; $($a)*);
            if let Node::Element { tag, .. } = &mut __line {
                if __tall {
                    *tag = "textarea";
                }
            }
            __line
        };
        let __tool = |__name: &'static str, __icon: ::std::string::String, __run: ::std::rc::Rc<dyn Fn()>| -> Node {
            button![class: $crate::kit::entry::TOOL, "type": "button", aria-label: __name, "title": __name, disabled: __off, onclick: move |_| __run(), markup(__icon)]
        };
        let __set = |__make: ::std::rc::Rc<dyn Fn() -> ::std::string::String>| -> ::std::rc::Rc<dyn Fn()> {
            let __put = ::std::rc::Rc::clone(&__put);
            ::std::rc::Rc::new(move || __put(__make(), false))
        };
        let __empty = __shown.is_empty();
        let mut __tools: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        if $p.look.has("clear") && !__empty && !__frozen {
            let __pick = ::std::rc::Rc::clone(&__pick);
            __tools.push(__tool("Clear", $crate::icons::x().to_string(), ::std::rc::Rc::new(move || __pick(::std::string::String::new()))));
        }
        if $p.look.has("undo") && !__frozen && __now.typed && __origin.get() != __shown {
            __tools.push(__tool("Undo", $crate::icons::undo().to_string(), __set(::std::rc::Rc::new(move || __origin.get()))));
        }
        if $p.look.has("generate") && !__frozen {
            __tools.push(__tool("Make a strong password", $crate::icons::sparkles().to_string(), {
                let __put = ::std::rc::Rc::clone(&__put);
                ::std::rc::Rc::new(move || {
                    __put($crate::kit::entry::secret(&crypto::random_bytes(20)), false);
                    __mood.update(|__mood| __mood.shown = true);
                })
            }));
        }
        if $p.look.has("voice") && !__frozen {
            let (__put, __language, __base) = (::std::rc::Rc::clone(&__put), $p.language.take().unwrap_or_default(), __shown.clone());
            __tools.push(button![
                class: $crate::kit::cx(&[$crate::kit::entry::TOOL, if __now.hears { "ot-hears" } else { "" }]), "type": "button", aria-label: "Speak instead of typing", "title": "Speak instead of typing", aria-pressed: __now.hears.to_string(),
                onclick: move |_| {
                    let __stop = move || {
                        if let ::core::option::Option::Some(__end) = __hearing.get() {
                            __end();
                        }
                        __hearing.set(::core::option::Option::None);
                        __mood.update(|__mood| __mood.hears = false);
                    };
                    if __hearing.get().is_some() {
                        return __stop();
                    }
                    let (__put, __base) = (::std::rc::Rc::clone(&__put), __base.clone());
                    __mood.update(|__mood| __mood.hears = true);
                    let __watch = speech::listen(&__language, move |__heard| match __heard {
                        ::core::result::Result::Ok(__said) => {
                            __put(::std::format!("{__base} {}", __said.text.trim()).trim_start().to_string(), false);
                            if __said.finished {
                                __stop();
                            }
                        }
                        ::core::result::Result::Err(_) => __stop(),
                    });
                    __hearing.set(::core::option::Option::Some(::std::rc::Rc::new(move || __watch.stop())));
                },
                markup($crate::icons::mic().to_string()),
            ]);
        }
        if $p.look.has("paste") && !__frozen {
            let __put = ::std::rc::Rc::clone(&__put);
            __tools.push(__tool("Paste", $crate::icons::clipboard().to_string(), ::std::rc::Rc::new(move || {
                let __put = ::std::rc::Rc::clone(&__put);
                clipboard::read(move |__read| if let ::core::result::Result::Ok(__read) = __read { __put(__read.lines().collect::<::std::vec::Vec<_>>().join(" "), false) });
            })));
        }
        if $p.look.has("copy") && !__empty {
            let (__clip, __done) = (__shown.clone(), __copier.copied());
            __tools.push(__tool(if __done { "Copied" } else { "Copy" }, if __done { $crate::icons::check().to_string() } else { $crate::icons::copy().to_string() }, ::std::rc::Rc::new(move || __copier.copy(&__clip))));
        }
        if $p.look.has("eye") {
            __tools.push(__tool(if __now.shown { "Hide password" } else { "Show password" }, if __now.shown { $crate::icons::eye_off().to_string() } else { $crate::icons::eye().to_string() }, ::std::rc::Rc::new(move || __mood.update(|__mood| __mood.shown = !__mood.shown))));
        }
        if $p.look.has("lock") {
            let __id = __id.clone();
            __tools.push(__tool(if __now.unlocked { "Lock" } else { "Unlock" }, if __now.unlocked { $crate::icons::lock_open().to_string() } else { $crate::icons::lock().to_string() }, ::std::rc::Rc::new(move || {
                __mood.update(|__mood| __mood.unlocked = !__mood.unlocked);
                page::focus(&__id);
            })));
        }
        if __steps && !__frozen {
            for (__name, __icon, __up) in [("Less", $crate::icons::minus().to_string(), false), ("More", $crate::icons::plus().to_string(), true)] {
                let (__plan, __shown) = (::std::rc::Rc::clone(&__plan), __shown.clone());
                __tools.push(__tool(__name, __icon, __set(::std::rc::Rc::new(move || __plan.nudge(&__shown, __up)))));
            }
        }
        let __press: ::core::option::Option<Node> = ($p.button.is_some() || $p.button_icon.is_some() || $p.look.has("send")).then(|| {
            let (__class, __go, __words) = ($p.press_class(), ::std::rc::Rc::clone(&__go), $p.button.take());
            let __icon = $p.button_icon.take().or_else(|| $p.look.has("send").then(|| $crate::icons::arrow_right().into()));
            button![
                class: __class, "type": "button", aria-label: __words.is_none().then(|| $p.press_name()), aria-disabled: (__busy || __frozen).then_some("true"), onclick: move |_| __go(),
                __words,
                if __busy { ::core::option::Option::Some(span![class: $crate::kit::button::SPINNER, aria-hidden: "true"]) } else { $crate::__icon!(__icon, "inline-flex") },
            ]
        });
        let __press = match $p.stop.take().filter(|_| __busy) {
            ::core::option::Option::Some(__stop) => {
                let __words = __shown.clone();
                ::core::option::Option::Some(button![class: $p.press_class(), "type": "button", aria-label: "Stop", onclick: move |_| __stop(__words.clone()), span![class: "ot-tool size-[0.8em] rounded-[3px] bg-current", aria-hidden: "true"]])
            }
            ::core::option::Option::None => __press,
        };
        let (__units, __pickers) = $crate::__menus!($menu $p __id __frozen __put __unit __unit_now __shown);
        let (__units_start, __units_end) = if $p.look.has("units_first") || $p.look.has("phone") { (__units, ::core::option::Option::None) } else { (::core::option::Option::None, __units) };
        let __tip: ::core::option::Option<Node> = $p.tip.take().map(|__tip| button![
            class: "group/button relative inline-grid size-5 shrink-0 cursor-help place-items-center rounded-full text-stone-500 focus-visible:outline-2 dark:text-stone-400 [&_svg]:size-3.5", "type": "button", aria-label: __tip.clone(),
            markup($crate::icons::info().to_string()), span![class: $crate::kit::button::TIP, aria-hidden: "true", __tip],
        ]);
        let __place = $p.name_place();
        let __star = $p.required_now().then(|| span![class: "text-red-500", aria-hidden: "true", "*"]);
        let __corner = $p.corner.take().or_else(|| $p.look.has("optional").then(|| "Optional".into()));
        let (__head, __inner, __tip): (::core::option::Option<Node>, ::core::option::Option<Node>, ::core::option::Option<Node>) = match (__label, __place) {
            (::core::option::Option::Some(__label), ::core::option::Option::Some(__place)) => (
                ::core::option::Option::None,
                ::core::option::Option::Some(label![class: $p.name_class(), "for": __id.clone(), data-name: __place, data-up: (__place == "inset").then_some("true"), __label, __star]),
                __tip,
            ),
            (::core::option::Option::Some(__label), ::core::option::Option::None) => (
                ::core::option::Option::Some(div![class: if $p.look.has("hide_label") { "sr-only" } else { "flex min-w-0 items-center gap-1.5" }, label![class: $p.label_classes(), "for": __id.clone(), __label, __star], __tip, __corner.map(|__corner| span![class: $crate::kit::entry::ASIDE, __corner])]),
                ::core::option::Option::None, ::core::option::Option::None,
            ),
            _ => (::core::option::Option::None, ::core::option::Option::None, __tip),
        };
        let mut __rows: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        let mut __group = ::core::option::Option::<::std::string::String>::None;
        for (__at, __one) in __offers.into_iter().enumerate() {
            if __one.group != __group {
                __group = __one.group.clone();
                __rows.extend(__group.clone().map(|__name| div![class: $crate::kit::entry::HEAD, role: "presentation", __name]));
            }
            let ([__before, __hit, __after], __pick, __value) = ($crate::kit::entry::lit(&__one.text, &__seek), ::std::rc::Rc::clone(&__pick), __one.value);
            __rows.push(div![
                class: $crate::kit::entry::ROW, id: ::std::format!("{__list_id}-{__at}"), role: "option", aria-selected: (__now.at == ::core::option::Option::Some(__at)).to_string(), onclick: move |_| __pick(__value.clone()),
                $crate::__icon!(__one.icon, $crate::kit::entry::FACE),
                span![class: "grid min-w-0 flex-1", span![class: "truncate", __before, b![__hit], __after], __one.hint.map(|__hint| span![class: "truncate text-xs text-stone-500 dark:text-stone-400", __hint])],
            ]);
        }
        let __waiting = __lists && __now.open && __now.typed && !__frozen && !__open && !__shown.is_empty() && !__plan.known(&__shown);
        let __nothing: ::core::option::Option<Node> = if __waiting && __busy {
            ::core::option::Option::Some(div![class: $crate::kit::entry::LIST, aria-hidden: "true", (0..3).map(|_| div![class: $crate::kit::entry::BONE]).collect::<::std::vec::Vec<Node>>()])
        } else {
            $p.empty.take().filter(|_| __waiting).map(|__empty| div![class: $crate::kit::entry::LIST, p![class: $crate::kit::entry::NONE, role: "status", __empty]])
        };
        let __list = __open.then(|| div![class: $crate::kit::entry::LIST, id: __list_id.clone(), role: "listbox", aria-label: "Suggestions", onpointerdown: move |_| __holding.set(true), __rows]).or(__nothing);
        let __tags: ::std::vec::Vec<Node> = __plan.stuck(&__shown).into_iter().enumerate().filter(|_| __chips).map(|(__at, __one)| {
            let (__kept, __put) = (__plan.without(&__shown, __at), ::std::rc::Rc::clone(&__put));
            span![class: $crate::kit::entry::CHIP, data-ok: __plan.fits(&__one).to_string(), span![class: "truncate", __one.clone()],
                button![class: $crate::kit::form::CHIP_X_CLASS, "type": "button", aria-label: ::std::format!("Remove {__one}"), disabled: __frozen, onclick: move |_| __put(__kept.clone(), false), markup($crate::icons::x().to_string())]]
        }).collect();
        let __secret = $p.name.take().map(|__name| input!["type": "hidden", name: __name, value: __plan.bare(&__shown)]);
        let __tint = $p.look.tone_or($crate::Color::Primary).text;
        let __level = $p.progress.map(|__level| __level.get().clamp(0.0, 100.0)).or_else(|| $p.look.has("slider").then(|| __plan.level(&__shown)));
        let __gauge = __level.map(|__level| span![class: $crate::kit::cx(&["ot-level bg-stone-900/10 dark:bg-white/15", __tint]), aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(__level))]);
        let __slide = $p.look.has("slider").then(|| {
            let ([__from, __to, __step, __value], __put) = (__plan.track(&__shown), ::std::rc::Rc::clone(&__put));
            input![class: $crate::kit::cx(&["ot-drag", __tint]), "type": "range", "min": __from, "max": __to, "step": __step, value: __value, disabled: __frozen, aria-label: "Slide to change", oninput: move |__e: Event| __put(__e.value, false)]
        });
        let __status = $p.status.take().map(|__status| {
            let __mark: Node = match __status.as_str() {
                "saving" => span![class: $crate::kit::button::SPINNER, aria-hidden: "true"],
                "saved" => span![class: "ot-tick inline-flex", aria-hidden: "true", markup($crate::icons::cloud_check().to_string())],
                "failed" => span![class: "inline-flex", aria-hidden: "true", markup($crate::icons::cloud_off().to_string())],
                _ => span![class: "size-1.5 rounded-full bg-current", aria-hidden: "true"],
            };
            let __words = match __status.as_str() { "saving" => "Saving…".to_string(), "saved" => "Saved".to_string(), "failed" => "Not saved".to_string(), _ => __status.clone() };
            span![class: $crate::kit::entry::STATUS, data-state: __status, role: "status", __mark, __words]
        });
        let __counted = $p.counts(&__shown);
        let __bar = __counted.as_ref().filter(|_| $p.look.has("counter_bar")).map(|(_, __level, _)| span![class: "absolute inset-x-3 bottom-0 h-0.5 overflow-hidden rounded-full [&_svg]:!block [&_svg]:!h-full [&_svg]:!w-full [&_svg]:stroke-current [&_path]:transition-all [&_path]:duration-300", aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(*__level))]);
        let __count = __counted.map(|(__words, __level, __over)| span![class: $crate::kit::entry::COUNT, data-over: __over.to_string(), $p.look.has("counter_ring").then(|| span![aria-hidden: "true", $crate::__vis!($crate::kit::fx::ring(__level))]), __words]);
        let __message = __says.map(|(__tone, __words)| p![
            class: match __tone { "bad" => $crate::kit::field::ERROR, "good" => "text-xs font-medium leading-5 text-emerald-700 dark:text-emerald-400", "warn" => "text-xs font-medium leading-5 text-amber-700 dark:text-amber-400", _ => $crate::kit::field::MESSAGE },
            id: __hint_id.clone(), role: match __tone { "bad" => ::core::option::Option::Some("alert"), "good" | "warn" => ::core::option::Option::Some("status"), _ => ::core::option::Option::None },
            span![class: "ot-say inline-block", data-tone: __tone, __words],
        ]);
        let __meter = $p.look.has("meter").then(|| {
            let (__level, __words) = $crate::kit::entry::strength(&__shown);
            let __bars: ::std::vec::Vec<Node> = (1..=4).map(|__at| span![class: "h-1 flex-1 rounded-full bg-stone-900/10 transition-colors duration-300 data-[level='1']:bg-red-500 data-[level='2']:bg-amber-500 data-[level='3']:bg-lime-500 data-[level='4']:bg-emerald-500 dark:bg-white/15", data-level: if __at <= __level { __level.to_string() } else { "0".to_string() }]).collect();
            div![class: "flex items-center gap-3", span![class: "flex flex-1 gap-1", aria-hidden: "true", __bars], span![class: "min-w-16 text-right text-xs font-medium text-stone-600 dark:text-stone-300", role: "status", __words]]
        });
        let __checks = $p.look.has("checklist").then(|| {
            let __lines: ::std::vec::Vec<Node> = __plan.list(&__shown).into_iter().map(|(__ok, __words)| li![
                class: "flex items-center gap-2 transition-colors duration-300 data-[ok=true]:text-emerald-700 dark:data-[ok=true]:text-emerald-400 [&_svg]:size-3.5", data-ok: __ok.to_string(),
                span![class: "grid size-4 shrink-0 place-items-center", aria-hidden: "true", if __ok { span![class: "ot-tick inline-flex", markup($crate::icons::check().to_string())] } else { span![class: "size-1.5 rounded-full bg-current opacity-50"] }],
                __words, __ok.then(|| span![class: "sr-only", " (done)"]),
            ]).collect();
            ul![class: "m-0 grid list-none gap-1 p-0 text-xs text-stone-600 dark:text-stone-400 sm:grid-cols-2", __lines]
        });
        let __turning: ::core::option::Option<Node> = $p.placeholders.take().map(|__all| {
            let __lines: ::std::vec::Vec<Node> = __all.0.into_iter().map(|__one| span![__one]).collect();
            span![class: "ot-turns text-stone-500 dark:text-stone-400", aria-hidden: "true", __lines]
        });
        let __faint = __ghost.or(__remains).map(|__rest| span![class: $p.ghost_class(), aria-hidden: "true", span![__shown.clone()], span![__rest]]);
        let __sign = $p.icon.take().or_else(|| $p.sign(&__shown));
        let __brand = ($p.mask.as_deref() == ::core::option::Option::Some("card")).then(|| $crate::kit::entry::brand(&__shown)).flatten();
        let __extra = ::std::mem::take(&mut $p.kids);
        div![class: $p.whole_class(),
            __head,
            div![
                class: $p.room_class(), data-entry: $p.marks(), data-motion: $p.motion_name(), data-state: if __ticked { ::core::option::Option::Some("good") } else { __tone.filter(|__tone| ::core::matches!(*__tone, "good" | "warn")) },
                data-shake: (__now.shakes > 0).then(|| if __now.shakes % 2 == 0 { "even" } else { "odd" }),
                tag!("style", __sheet), $crate::__bits!($p.layers()),
                __units_start,
                $p.prefix.take().map(|__prefix| span![class: $p.part_class(true), __prefix]),
                $p.picture.take().map(|__src| img![class: $crate::kit::entry::PICTURE, src: __src, alt: ""]),
                $crate::__icon!(__sign, $crate::kit::cx(&["ot-icon", $crate::kit::field::SLOT])),
                div![class: "ot-well", __faint, __turning, __tags, __input, __inner],
                __secret,
                __status,
                $crate::__wait!($p, if __press.is_some() { "hidden" } else { "" }),
                __brand.map(|__brand| span![class: $crate::kit::entry::BRAND, __brand]),
                __ticked.then(|| span![class: "ot-tick inline-flex shrink-0 text-emerald-600 dark:text-emerald-400", aria-hidden: "true", markup($crate::icons::check().to_string())]),
                __pickers,
                __tools,
                __tip,
                $crate::__icon!($p.end.take(), $crate::kit::field::SLOT),
                __extra,
                $p.keys.take().map(|__keys| kbd![class: "hidden shrink-0 rounded-md border border-stone-900/10 bg-stone-900/[0.04] px-1.5 py-0.5 font-mono text-[0.7em] font-medium text-stone-600 sm:inline-block dark:border-white/10 dark:bg-white/[0.06] dark:text-stone-400", __keys]),
                __units_end,
                $p.suffix.take().map(|__suffix| span![class: $p.part_class(false), __suffix]),
                __press,
                __gauge,
                __slide,
                __bar,
                __list,
            ],
            __meter,
            (__message.is_some() || __count.is_some()).then(|| div![class: $crate::kit::cx(&["flex items-start gap-3", if __bad { "ot-notes" } else { "" }]), __message, __count]),
            __checks,
        ]
    }) };
}
