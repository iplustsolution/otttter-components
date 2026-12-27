use std::ops::Range;

use crate::kit::button::Bit;
use crate::kit::entry::{verdict, Check, Flag, Tell, CHIP};
use crate::kit::field::{shell, Field, CONTROL};
use crate::kit::form::{list_look, Choice, ListLook};
use crate::kit::picks::{emoji, sift, Picks};
use crate::kit::{cx, grouped};
use crate::{Color, Num, Radius, Strs, Visual};

const BASE: &str = "\
.ot-ta-view{overflow:hidden auto;scrollbar-width:thin;scrollbar-color:rgb(120 113 108/.45) transparent;border-radius:inherit}\
.ot-ta-page{display:grid;grid-template-columns:minmax(0,1fr);min-height:100%}.ot-ta-page>*{grid-area:1/1}\
.ot-ta-mirror{white-space:pre-wrap;overflow-wrap:break-word;pointer-events:none;user-select:none;-webkit-user-select:none;color:transparent!important;background:none!important;min-height:calc(var(--ot-ta-r)*1lh + var(--ot-ta-p))}\
.ot-ta-text{display:block;width:100%;height:100%;min-height:0;resize:none;overflow:auto;scrollbar-width:none;white-space:pre-wrap;overflow-wrap:break-word}\
.ot-ta-view[data-size=grow]{max-height:calc(var(--ot-ta-m)*1lh + var(--ot-ta-p))}.ot-ta-view[data-size=set]{height:max(calc(var(--ot-ta-r)*1lh + var(--ot-ta-p) + var(--ot-ta-d)),calc(1lh + var(--ot-ta-p)))}\
.ot-ta-view[data-size=set] .ot-ta-mirror{min-height:0}\
.ot-ta-grip{position:absolute;z-index:3;inset:auto 0 -7px;margin-inline:auto;width:4.5rem;height:14px;display:grid;place-items:center;cursor:ns-resize;touch-action:none;user-select:none;-webkit-user-select:none;outline:none}\
.ot-ta-grip::before{content:\"\";width:2rem;height:4px;border-radius:9px;background:currentColor;opacity:.28;transition:opacity .2s,width .25s cubic-bezier(.3,1.4,.5,1)}\
.ot-ta-grip:is(:hover,:focus-visible,:active)::before{width:3.25rem;opacity:.75}.ot-ta-grip:focus-visible::before{outline:2px solid currentColor;outline-offset:2px}\
.ot-ta-grip:active::after{content:\"\";position:fixed;inset:-100vmax;z-index:99;cursor:ns-resize}\
@property --ot-ta-a{syntax:\"<length>\";inherits:false;initial-value:0px}@property --ot-ta-b{syntax:\"<length>\";inherits:false;initial-value:0px}\
@keyframes ot-ta-fade{0%{--ot-ta-a:0px;--ot-ta-b:1.4em}12%,88%{--ot-ta-a:1.4em;--ot-ta-b:1.4em}to{--ot-ta-a:1.4em;--ot-ta-b:0px}}\
@supports(animation-timeline:scroll()){.ot-ta-view{mask:linear-gradient(transparent,#000 var(--ot-ta-a),#000 calc(100% - var(--ot-ta-b)),transparent);animation:ot-ta-fade linear both;animation-timeline:scroll(self)}}\
@media(pointer:coarse){.ot-ta-grip{height:44px;bottom:-22px;width:6rem}}";

const RICH: &str = "@keyframes ot-ta-odd{from{margin-bottom:calc(var(--ot-ta-by)*-1lh)}}@keyframes ot-ta-even{from{margin-bottom:calc(var(--ot-ta-by)*-1lh)}}\
@keyframes ot-ta-in{from{opacity:0;translate:0 .5em}}@keyframes ot-ta-open{from{height:0;opacity:0}}@keyframes ot-ta-shine{to{background-position:-200% 0}}@keyframes ot-ta-wave{50%{scale:1 .35}}\
.ot-ta-glide{display:flow-root;overflow:clip;min-width:0;width:100%;border-radius:inherit}.ot-ta-well{position:relative;display:flex;flex:1 1 0;min-width:0;align-items:flex-start;border-radius:inherit}\
.ot-ta-over{border-radius:3px;background:rgb(239 68 68/.24);box-shadow:0 0 0 1.5px rgb(239 68 68/.24)}.ot-ta-warn{border-radius:3px;background:rgb(245 158 11/.26);box-shadow:0 0 0 1.5px rgb(245 158 11/.26)}\
.ot-ta-tag{border-radius:5px;background:color-mix(in oklab,var(--ot-ta-c,#6366f1) 18%,transparent);box-shadow:0 0 0 2px color-mix(in oklab,var(--ot-ta-c,#6366f1) 18%,transparent)}\
.ot-ta-spot{anchor-name:--ot-ta-spot}.ot-ta-pick{anchor-name:--ot-ta-pick}.ot-ta-faint{color:#78716c}\
.ot-ta-list{scrollbar-width:thin}.ot-ta-list:has(>:focus)>[aria-selected=true]:not(:focus,:hover){background:none}\
@supports(anchor-scope:all){.ot-ta{anchor-scope:--ot,--ot-ta-spot,--ot-ta-pick}.ot-ta-list{position-anchor:--ot-ta-spot;position:fixed;inset:auto;top:anchor(bottom);left:clamp(.75rem,anchor(left) - .75rem,100% - 20.75rem);width:min(20rem,calc(100vw - 1.5rem));margin:.4rem 0;position-try-fallbacks:flip-block}}\
.ot-ta-bar{display:flex;min-width:0;align-items:center;gap:.125rem}.ot-ta-bar>*{flex-shrink:0}.ot-ta-tool:focus-visible{outline:2px solid currentColor;outline-offset:-2px}.ot-ta-tools{overflow-x:auto;scrollbar-width:none;overscroll-behavior-x:contain}\
.ot-ta-head{border-bottom:1px solid rgb(120 113 108/.18)}.ot-ta-gap{flex:1 1 0!important;min-width:.25rem}\
.ot-ta-main:has(+.ot-ta-bar,+.ot-ta-later){border-bottom-left-radius:0;border-bottom-right-radius:0}.ot-ta-head~.ot-ta-main{border-top-left-radius:0;border-top-right-radius:0}\
.ot-ta-notes{flex-wrap:wrap}.ot-ta-notes>p{flex:1 1 9rem}\
@supports(animation-timeline:scroll()){.ot-ta-tools{mask:linear-gradient(90deg,transparent,#000 var(--ot-ta-a),#000 calc(100% - var(--ot-ta-b)),transparent);animation:ot-ta-fade linear both;animation-timeline:scroll(self x)}}\
.ot-ta-hover{position:absolute;z-index:40;top:-3rem;left:50%;translate:-50% 0;display:flex;max-width:100%;overflow-x:auto;scrollbar-width:none;visibility:hidden;opacity:0;scale:.92}\
.ot-box:focus-within>.ot-ta-hover[data-on=true]{visibility:visible;opacity:1;scale:1}\
@supports(anchor-scope:all){.ot-ta-hover[data-near=true]{position-anchor:--ot-ta-pick;inset:auto;bottom:calc(anchor(top) + .5rem);left:auto;justify-self:anchor-center;translate:none;max-width:100%}}\
.ot-ta-menu{display:inline-flex}@supports(anchor-scope:all){.ot-ta-menu{anchor-scope:--ot-ta-m}.ot-ta-menu>button{anchor-name:--ot-ta-m}}\
.ot-ta-shine{background:linear-gradient(100deg,#78716c 38%,#d6d3d1 50%,#78716c 62%) 0 0/200% 100%;background-clip:text;-webkit-background-clip:text;color:transparent}\
.ot-ta-hears{display:inline-flex;align-items:center;gap:2px}.ot-ta-hears>*{width:2.5px;height:.95rem;border-radius:9px;background:currentColor}\
.ot-ta-well>.ot-turns>*{align-items:flex-start;white-space:normal;padding:inherit}\
.ot-ta-press{transition:scale .25s cubic-bezier(.3,1.6,.5,1),opacity .2s,filter .2s}.ot-ta-press[data-idle=true]{opacity:.45;scale:.92;box-shadow:none}\
.ot-box[data-entry~=terminal] textarea{caret-shape:block;caret-color:#34d399}\
@keyframes ot-ta-ring{from{box-shadow:0 0 0 0 color-mix(in oklab,currentColor 45%,transparent)}to{box-shadow:0 0 0 .7em transparent}}\
@keyframes ot-ta-scan{from{left:-30%}to{left:100%}}\
@media(prefers-reduced-motion:no-preference){.ot-ta-view[data-glide=odd]{animation:ot-ta-odd .24s cubic-bezier(.3,.9,.3,1)}.ot-ta-view[data-glide=even]{animation:ot-ta-even .24s cubic-bezier(.3,.9,.3,1)}\
@supports(animation-timeline:scroll()){.ot-ta-view[data-glide=odd]{animation:ot-ta-fade linear both,ot-ta-odd .24s cubic-bezier(.3,.9,.3,1);animation-timeline:scroll(self),auto}.ot-ta-view[data-glide=even]{animation:ot-ta-fade linear both,ot-ta-even .24s cubic-bezier(.3,.9,.3,1);animation-timeline:scroll(self),auto}}\
.ot-ta-hover{transition:opacity .16s,scale .22s cubic-bezier(.3,1.5,.5,1),visibility .16s}.ot-ta-strip{interpolate-size:allow-keywords;overflow:clip;animation:ot-ta-open .26s cubic-bezier(.3,.9,.3,1)}\
.ot-ta-new{animation:ot-ta-in .3s cubic-bezier(.2,.9,.3,1) backwards}.ot-ta-new:nth-child(2){animation-delay:40ms}.ot-ta-new:nth-child(3){animation-delay:80ms}.ot-ta-new:nth-child(n+4){animation-delay:.12s}\
.ot-ta-shine{animation:ot-ta-shine 2.2s linear infinite}.ot-ta-hears>*{animation:ot-ta-wave .7s ease-in-out infinite}.ot-ta-hears>:nth-child(2){animation-delay:-.45s}.ot-ta-hears>:nth-child(3){animation-delay:-.2s}\
:not(:focus-within):has(textarea:placeholder-shown)>.ot-e-pulse{animation:ot-ta-ring 1.8s ease-out infinite}:has(textarea[aria-busy=true])>.ot-e-scan::after{animation:ot-ta-scan 1.1s ease-in-out infinite}}\
@media(pointer:coarse){.ot-ta-bar button{min-width:44px;min-height:44px}.ot-ta-chips button{min-height:44px}.ot-ta-shut{position:relative}.ot-ta-shut::after{content:\"\";position:absolute;inset:-12px}}";

const NAMES: &str = ".ot-ta-name{position:absolute;z-index:2;pointer-events:none;max-width:calc(100% - 1.5rem);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;transform-origin:0 50%}\
.ot-ta-well:not(:focus-within):has(>.ot-ta-name[data-name=float],>.ot-ta-name[data-name=notch]) textarea::placeholder{color:transparent}\
.ot-ta-well:is(:focus-within,:has(textarea:not(:placeholder-shown)))>.ot-ta-name[data-name=float],.ot-ta-name[data-name=inset]{translate:0 -1.15em;scale:.8}\
.ot-ta-well:is(:focus-within,:has(textarea:not(:placeholder-shown)))>.ot-ta-name[data-name=notch]{top:-.72em!important;scale:.82;padding-inline:.4em;margin-left:-.4em}\
@media(prefers-reduced-motion:no-preference){.ot-ta-name{transition:top .22s cubic-bezier(.3,1.3,.5,1),translate .22s cubic-bezier(.3,1.3,.5,1),scale .22s cubic-bezier(.3,1.3,.5,1),padding .2s,margin .2s}}";

const OPENS: &str = ".ot-ta[data-open=late] .ot-ta-page{position:relative}.ot-ta[data-open=late] .ot-ta-text{position:absolute;inset:0}.ot-ta[data-open=late]:not(:focus-within):has(textarea:placeholder-shown) .ot-ta-mirror{min-height:calc(1lh + var(--ot-ta-p))}.ot-ta[data-open=late]:not(:focus-within):has(textarea:placeholder-shown) .ot-ta-view[data-size=set]{height:calc(1lh + var(--ot-ta-p))}\
.ot-ta-later{display:grid;grid-template-rows:1fr}.ot-ta-later>*{overflow:clip;min-height:0}.ot-ta[data-open=late]:not(:focus-within):has(textarea:placeholder-shown) .ot-ta-later{grid-template-rows:0fr;visibility:hidden}\
@media(prefers-reduced-motion:no-preference){.ot-ta[data-open=late] .ot-ta-mirror{transition:min-height .3s cubic-bezier(.3,.9,.3,1)}.ot-ta[data-open=late] .ot-ta-view[data-size=set]{transition:height .3s cubic-bezier(.3,.9,.3,1)}.ot-ta-later{transition:grid-template-rows .3s cubic-bezier(.3,.9,.3,1),visibility .3s}}";

const CODE: &str = ".ot-ta-code{counter-reset:ot-ta-n;tab-size:var(--ot-ta-t)}.ot-ta-code+textarea{tab-size:var(--ot-ta-t)}\
.ot-ta-code>.ot-ta-line{display:block;position:relative;min-height:1lh;counter-increment:ot-ta-n}\
.ot-ta-code>.ot-ta-line::before{content:counter(ot-ta-n);position:absolute;right:100%;margin-right:1.1rem;color:#78716c;font-variant-numeric:tabular-nums}\
.ot-ta-code>.ot-ta-line::after{content:\"\";position:absolute;inset:0 -100vmax;border-radius:0;background:transparent}\
.ot-ta-code>.ot-ta-line[data-on=true]::after{background:rgb(120 113 108/.13)}.ot-ta-code>.ot-ta-line[data-on=true]::before{color:var(--ot-ta-c,#57534e)}\
.ot-ta-page:has(>.ot-ta-code){position:relative;overflow:clip}.ot-ta-page:has(>.ot-ta-code)::before{content:\"\";grid-area:1/1;width:3.1rem;border-right:1px solid rgb(120 113 108/.22);background:rgb(120 113 108/.06)}\
@media(prefers-color-scheme:dark){:root:not([data-theme=light]) .ot-ta-code>.ot-ta-line::before{color:#a8a29e}}[data-theme=dark] .ot-ta-code>.ot-ta-line::before{color:#a8a29e}\
@media(prefers-reduced-motion:no-preference){.ot-ta-code>.ot-ta-line::after{transition:background-color .15s}}";

const SHEETS: [(&str, &str, &str, &str); 4] = [
    ("paper", "text-[1.05em] leading-7", "pl-16", ".ot-ta-page[data-sheet=paper]{background:linear-gradient(90deg,transparent 3rem,rgb(239 68 68/.4) 3rem calc(3rem + 1px),transparent 0),repeating-linear-gradient(transparent 0 calc(1lh - 1px),rgb(59 130 246/.22) calc(1lh - 1px) 1lh) 0 calc(var(--ot-ta-p)/2)/100% 1lh}"),
    ("ruled", "leading-7", "", ".ot-ta-page[data-sheet=ruled]{background:linear-gradient(transparent calc(1lh - 1px),rgb(120 113 108/.26) 0) 0 calc(var(--ot-ta-p)/2)/100% 1lh}"),
    ("letter", "font-serif text-[1.12em] leading-loose", "px-7 sm:px-10", ".ot-ta-page[data-sheet=letter]{background:radial-gradient(120% 80% at 50% 0,rgb(255 255 255/.5),transparent)}@media(prefers-color-scheme:dark){:root:not([data-theme=light]) .ot-ta-page[data-sheet=letter]{background:radial-gradient(120% 80% at 50% 0,rgb(255 255 255/.06),transparent)}}[data-theme=dark] .ot-ta-page[data-sheet=letter]{background:radial-gradient(120% 80% at 50% 0,rgb(255 255 255/.06),transparent)}"),
    ("note", "", "", "@keyframes ot-ta-peel{from{rotate:-1.4deg;scale:.98}}.ot-ta-page[data-sheet=note]{background:linear-gradient(180deg,rgb(255 255 255/.35),transparent 3rem)}@media(prefers-color-scheme:dark){:root:not([data-theme=light]) .ot-ta-page[data-sheet=note]{background:linear-gradient(180deg,rgb(255 255 255/.06),transparent 3rem)}}[data-theme=dark] .ot-ta-page[data-sheet=note]{background:linear-gradient(180deg,rgb(255 255 255/.06),transparent 3rem)}@media(prefers-reduced-motion:no-preference){.ot-box:focus-within>.ot-ta-main{animation:ot-ta-peel .4s cubic-bezier(.3,1.6,.5,1)}}"),
];
const SHEET_BOX: [(&str, &str); 4] = [
    ("paper", "border-amber-900/15 bg-[#fffdf5] dark:border-white/10 dark:bg-[#1b1a17]"),
    ("ruled", ""),
    ("letter", "border-amber-900/15 bg-[#fbf7ee] shadow-[0_24px_48px_-24px_rgba(60,40,10,0.45)] dark:border-white/10 dark:bg-[#1d1a16]"),
    ("note", "rounded-sm border-transparent bg-[#fef3a5] shadow-[0_18px_28px_-16px_rgba(120,90,0,0.55)] hover:border-transparent dark:border-transparent dark:bg-[#453c12]"),
];

const FULL: &str = ".ot-box[popover]{display:flex;inset:auto;width:100%;height:auto;margin:0;overflow:visible;color:inherit}\
.ot-box:popover-open{position:fixed;inset:0;width:100vw;height:100dvh;max-width:none;max-height:none;border-radius:0!important;border:0!important;box-shadow:none!important;z-index:99;padding:max(.75rem,env(safe-area-inset-top)) max(.75rem,calc(50vw - 25rem)) max(.75rem,env(safe-area-inset-bottom))!important;background:#fff!important;overflow:hidden}\
@media(prefers-color-scheme:dark){:root:not([data-theme=light]) .ot-box:popover-open{background:#0c0a09!important}}:root[data-theme=dark] .ot-box:popover-open{background:#0c0a09!important}\
.ot-box:popover-open .ot-ta-main{flex:1 1 0;min-height:0}.ot-box:popover-open :is(.ot-ta-well,.ot-ta-glide){height:100%;min-height:0}.ot-box:popover-open .ot-ta-view{height:100%!important;max-height:none!important}.ot-box:popover-open .ot-ta-grip,.ot-box:popover-open>.ot-e{display:none}\
.ot-box:popover-open .ot-ta-page>:is(.ot-ta-mirror,textarea){font-size:1.125rem;line-height:1.85}.ot-ta-less,.ot-box:popover-open .ot-ta-more{display:none}.ot-box:popover-open .ot-ta-less{display:grid}\
html:has(.ot-box:popover-open){overflow:hidden}\
@keyframes ot-ta-full{from{opacity:0;scale:.97}}@media(prefers-reduced-motion:no-preference){.ot-box:popover-open{animation:ot-ta-full .32s cubic-bezier(.2,.9,.3,1)!important}}";

const SPLIT: &str = "@keyframes ot-ta-turn{from{opacity:0;translate:0 .4em}}.ot-ta-shown{flex:1 1 0;min-width:0}.ot-ta-main[data-view=preview]>.ot-ta-well,.ot-ta-main[data-view=write]>.ot-ta-shown{display:none}\
.ot-ta-main[data-view=split]>.ot-ta-shown{border-left:1px solid rgb(120 113 108/.18)}@media(max-width:40rem){.ot-ta-main[data-view=split]{flex-direction:column}.ot-ta-main[data-view=split]>:is(.ot-ta-well,.ot-ta-shown){flex:1 1 auto}.ot-ta-main[data-view=split]>.ot-ta-shown{border-left:0;border-top:1px solid rgb(120 113 108/.18)}}\
.ot-ta-shown{overflow:auto;scrollbar-width:thin;min-height:calc(var(--ot-ta-r)*1lh + var(--ot-ta-p));max-height:max(24rem,calc(var(--ot-ta-r)*1lh + var(--ot-ta-p)))}.ot-box:popover-open .ot-ta-shown{max-height:none;height:100%}\
@media(prefers-reduced-motion:no-preference){.ot-ta-main:not([data-view=write])>.ot-ta-shown{animation:ot-ta-turn .3s cubic-bezier(.2,.9,.3,1)}.ot-ta-main[data-view=write][data-turned]>.ot-ta-well{animation:ot-ta-turn .3s cubic-bezier(.2,.9,.3,1)}}";

const PAD: [(&str, &str); 5] = [("px-2.5 py-1.5", ".75rem"), ("px-3 py-2", "1rem"), ("px-3.5 py-2.5", "1.25rem"), ("px-4 py-3", "1.5rem"), ("px-5 py-3.5", "1.75rem")];
const FOOT: [&str; 5] = ["px-1.5 pb-1.5", "px-1.5 pb-1.5", "px-2 pb-2", "px-2.5 pb-2.5", "px-3 pb-3"];
const HEAD_PAD: [&str; 5] = ["px-1.5 py-1", "px-1.5 py-1", "px-2 py-1.5", "px-2.5 py-1.5", "px-3 py-2"];
const SEND: [&str; 5] = ["size-7", "size-8", "size-9", "size-10", "size-11"];
const SAY: [&str; 5] = ["h-7 px-2.5 text-xs", "h-8 px-3 text-xs", "h-9 px-3.5 text-sm", "h-10 px-4 text-sm", "h-11 px-5 text-base"];
const NAME_AT: [&str; 5] = ["left-2.5 top-1.5", "left-3 top-2", "left-3.5 top-2.5", "left-4 top-3", "left-5 top-3.5"];
const SAME: &str = "block w-full min-w-0";

pub const LIST: &str = "ot-ta-list absolute inset-x-0 top-full z-50 mt-2 max-h-72 overflow-y-auto overscroll-contain rounded-2xl border border-stone-900/10 bg-white/95 p-1.5 text-sm text-stone-800 shadow-[0_24px_60px_-16px_rgba(28,25,23,0.4)] backdrop-blur-xl transition duration-200 ease-out starting:-translate-y-2 starting:scale-[0.98] starting:opacity-0 motion-reduce:transition-none dark:border-white/10 dark:bg-stone-900/95 dark:text-stone-200 dark:shadow-[0_24px_60px_-16px_#000]";
pub const ROW: &str = "outline-none focus:bg-stone-900/[0.08] dark:focus:bg-white/10";
pub const TOOL: &str = "ot-ta-tool grid size-8 shrink-0 cursor-pointer place-items-center rounded-lg text-stone-600 transition hover:bg-stone-900/[0.07] hover:text-stone-900 active:scale-90 focus-visible:outline-2 disabled:pointer-events-none disabled:opacity-35 aria-pressed:bg-stone-900/[0.08] aria-pressed:text-stone-900 dark:text-stone-300 dark:hover:bg-white/10 dark:hover:text-white dark:aria-pressed:bg-white/15 dark:aria-pressed:text-white [&_svg]:size-4";
pub const HOVER: &str = "ot-ta-hover ot-ta-bar gap-0.5 rounded-xl border border-stone-900/10 bg-white p-1 shadow-[0_16px_40px_-12px_rgba(28,25,23,0.45)] dark:border-white/10 dark:bg-stone-800 dark:shadow-[0_16px_40px_-12px_#000]";
pub const TABS: &str = "inline-flex shrink-0 gap-0.5 rounded-lg bg-stone-900/[0.05] p-0.5 dark:bg-white/[0.07]";
pub const TAB: &str = "cursor-pointer rounded-md px-2.5 py-1 text-xs font-medium text-stone-600 transition hover:text-stone-900 focus-visible:outline-2 aria-pressed:bg-white aria-pressed:text-stone-900 aria-pressed:shadow-sm dark:text-stone-300 dark:hover:text-white dark:aria-pressed:bg-white/15 dark:aria-pressed:text-white";
pub const SHOWN: &str = "ot-ta-shown grid content-start gap-3 px-4 py-3 text-sm leading-relaxed text-stone-800 dark:text-stone-200 [&_a]:font-medium [&_a]:underline [&_a]:underline-offset-2 [&>*]:m-0 [&>*]:min-w-0";
pub const BIG: [&str; 4] = ["text-2xl font-bold tracking-tight", "text-xl font-bold tracking-tight", "text-lg font-semibold", "text-base font-semibold"];
pub const DEEP: [&str; 4] = ["", "ml-5", "ml-10", "ml-14"];
pub const CITE: &str = "grid gap-2 border-l-[3px] border-stone-900/15 pl-3.5 text-stone-600 dark:border-white/20 dark:text-stone-400";
pub const BLOCK: &str = "overflow-x-auto rounded-xl bg-stone-900 px-4 py-3 font-mono text-[0.85em] leading-6 text-stone-100 dark:bg-black/60 dark:ring-1 dark:ring-white/10";
pub const TICKS: &str = "rounded-md bg-stone-900/[0.07] px-1.5 py-0.5 font-mono text-[0.88em] dark:bg-white/10";
pub const FILE: &str = "ot-ta-new relative flex w-52 max-w-full shrink-0 items-center gap-2.5 overflow-hidden rounded-xl border border-stone-900/10 bg-stone-900/[0.03] py-1.5 pl-1.5 pr-1 text-stone-800 data-[state=failed]:border-red-500/40 data-[state=failed]:bg-red-500/[0.07] dark:border-white/10 dark:bg-white/[0.05] dark:text-stone-100";
pub const FILE_FACE: &str = "grid size-9 shrink-0 place-items-center rounded-lg bg-white text-stone-600 shadow-sm dark:bg-white/10 dark:text-stone-200 [&_svg]:size-4";
pub const IDEA: &str = "ot-ta-new inline-flex max-w-full cursor-pointer items-center gap-1.5 rounded-full border border-stone-900/12 bg-white px-3 py-1.5 text-xs font-medium text-stone-700 transition hover:-translate-y-px hover:border-stone-900/25 hover:text-stone-950 focus-visible:outline-2 disabled:opacity-50 motion-reduce:hover:translate-y-0 dark:border-white/12 dark:bg-white/[0.05] dark:text-stone-200 dark:hover:border-white/30 dark:hover:text-white [&_svg]:size-3.5";
pub const MODEL: &str = "inline-flex h-8 max-w-44 cursor-pointer items-center gap-1.5 rounded-lg px-2 text-xs font-medium text-stone-700 transition hover:bg-stone-900/[0.07] focus-visible:outline-2 disabled:opacity-50 dark:text-stone-200 dark:hover:bg-white/10 [&_svg]:size-3.5";
pub const REPLY: &str = "ot-ta-strip mx-2 mt-2 flex items-center gap-2 rounded-xl border-l-[3px] border-current bg-stone-900/[0.04] py-1.5 pl-3 pr-1 text-xs dark:bg-white/[0.06]";
pub const STRIP: &str = "ot-ta-strip flex items-center gap-2 border-b border-stone-900/10 px-3 dark:border-white/10";
pub const SMALL: &str = "text-xs tabular-nums text-stone-500 data-[state=warn]:text-amber-700 data-[state=over]:font-semibold data-[state=over]:text-red-600 data-[state=done]:text-emerald-700 dark:text-stone-400 dark:data-[state=warn]:text-amber-400 dark:data-[state=over]:text-red-400 dark:data-[state=done]:text-emerald-400";
pub const GAUGE: &str = "relative mt-0.5 block h-1 overflow-hidden rounded-full bg-stone-900/10 data-[state=warn]:text-amber-500 data-[state=over]:text-red-500 data-[state=done]:text-emerald-500 dark:bg-white/15 [&_svg]:!block [&_svg]:!h-full [&_svg]:!w-full [&_svg]:stroke-current [&_path]:transition-all [&_path]:duration-300";
pub const FACE: &str = "size-8 shrink-0 self-start rounded-full object-cover";
const MENU: &str = "ot-menu [position-anchor:--ot-ta-m] m-auto w-[min(19rem,calc(100vw-1.5rem))] max-h-[min(20rem,50dvh)] supports-[anchor-scope:all]:inset-auto supports-[anchor-scope:all]:m-0 supports-[anchor-scope:all]:my-1.5 supports-[anchor-scope:all]:[position-area:bottom_span-right] supports-[anchor-scope:all]:[position-try-fallbacks:flip-block,flip-inline,flip-block_flip-inline]";

pub const TOOLS: [(&str, &str); 12] = [
    ("bold", "Bold"),
    ("italic", "Italic"),
    ("strike", "Strikethrough"),
    ("heading", "Heading"),
    ("list", "Bulleted list"),
    ("numbers", "Numbered list"),
    ("tasks", "Task list"),
    ("quote", "Quote"),
    ("code", "Code"),
    ("link", "Link"),
    ("indent", "Indent"),
    ("outdent", "Outdent"),
];
const PLAIN_TOOLS: [&str; 10] = ["bold", "italic", "strike", "heading", "list", "numbers", "tasks", "quote", "code", "link"];
pub const TIDY: [(&str, &str); 9] = [
    ("trim", "Trim extra spaces"),
    ("blank", "Remove empty lines"),
    ("same", "Remove repeated lines"),
    ("sort", "Sort lines A to Z"),
    ("reverse", "Reverse the lines"),
    ("sentence", "Sentence case"),
    ("title", "Title Case"),
    ("upper", "UPPER CASE"),
    ("lower", "lower case"),
];

pub fn sign(name: &str) -> Visual {
    let drawn = |path: &str| Visual::Svg(format!("<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"{path}\"/></svg>"));
    match name {
        "bold" => drawn("M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8"),
        "heading" => drawn("M6 12h12M6 20V4M18 20V4"),
        "italic" => crate::icons::italic().into(),
        "strike" => crate::icons::strikethrough().into(),
        "list" => crate::icons::list().into(),
        "numbers" => crate::icons::list_ordered().into(),
        "tasks" => crate::icons::list_todo().into(),
        "quote" => crate::icons::text_quote().into(),
        "code" => crate::icons::code_xml().into(),
        "link" => crate::icons::link().into(),
        "indent" => crate::icons::list_indent_increase().into(),
        _ => crate::icons::list_indent_decrease().into(),
    }
}

props! {
    Textbox [
        "grow", "fixed", "required", "disabled", "readonly", "underline", "autofocus", "loading",
        "float", "notch", "inset", "hide_label", "optional", "beside", "center", "mono", "big",
        "counter", "counter_ring", "counter_bar", "soft_max", "checklist", "tick", "live",
        "markdown", "preview", "fullscreen", "tidy", "clear", "copy", "paste", "undo", "emoji", "voice",
        "send", "prompt", "chat", "empties", "expand", "code", "paper", "ruled", "letter", "note",
        "online", "haptic", "sound",
        "glow", "neon", "beam", "aurora", "trace", "liquid", "sweep", "corners", "scan", "pulse", "lift", "appear",
        "raised", "terminal", "edit", "holo", "cyber", "clay", "crystal", "orbit",
    ] {
        label: String,
        loading: bool,
        placeholder: String,
        hint: String,
        error: String,
        name: String,
        value: String,
        max: Num,
        rows: Num,
        most: Num,
        input_class: String,
        box_class: String,
        label_class: String,
        placeholders: Strs,
        corner: String,
        tip: String,
        good: String,
        warn: String,
        rules: Strs,
        check: Check,
        valid: Flag,
        enter: Tell,
        settle: Tell,
        wait: Num,
        stop: Tell,
        pick: Tell,
        counts: Strs,
        warn_at: Num,
        goal: Num,
        tokens: Num,
        tools: Strs,
        toolbar: String,
        view: String,
        tab: Num,
        mentions: Picks,
        hashtags: Picks,
        commands: Picks,
        templates: Picks,
        suggest: Picks,
        empty: String,
        files: Picks,
        attach: Tell,
        detach: Tell,
        models: Picks,
        model: String,
        onmodel: Tell,
        ideas: Picks,
        thinking: String,
        button: String,
        button_icon: Visual,
        picture: String,
        reply_to: String,
        unreply: Tell,
        status: String,
        remember: String,
        hotkey: String,
        language: String,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mind {
    pub touched: bool,
    pub typed: bool,
    pub open: bool,
    pub fresh: bool,
    pub own: bool,
    pub lost: bool,
    pub caret: Option<usize>,
    pub picked: String,
    pub shakes: u32,
    pub hears: bool,
    pub linking: bool,
    pub address: String,
    pub says: Option<String>,
    pub view: Option<&'static str>,
    pub glides: u32,
    pub by: i64,
    pub back: Vec<String>,
    pub front: Vec<String>,
    pub draft: Option<&'static str>,
    pub offline: bool,
}

impl Mind {
    pub fn lands(&mut self, caret: Option<usize>, typed: bool) {
        self.typed = true;
        self.fresh = typed;
        self.own = !typed;
        self.open = typed;
        self.caret = caret;
        self.lost = caret.is_none();
        self.picked.clear();
        self.says = None;
        self.draft = None;
    }

    pub fn strays(&mut self) {
        self.caret = None;
        self.lost = true;
        self.picked.clear();
        self.open = false;
        self.fresh = false;
    }

    pub fn remembers(&mut self, old: &str, step: bool) {
        if step || !self.fresh || self.back.is_empty() {
            self.back.push(old.to_string());
            if self.back.len() > 100 {
                self.back.remove(0);
            }
        }
        self.front.clear();
    }

    pub fn undo(&mut self, now: &str) -> Option<String> {
        while let Some(old) = self.back.pop() {
            if old != now {
                self.front.push(now.to_string());
                return Some(old);
            }
        }
        None
    }

    pub fn redo(&mut self, now: &str) -> Option<String> {
        let new = self.front.pop()?;
        self.back.push(now.to_string());
        Some(new)
    }

    pub fn glide(&mut self, old: &str, new: &str, most: usize) {
        let lines = |text: &str| text.matches('\n').count().min(most.saturating_sub(1)) as i64;
        let by = lines(new) - lines(old);
        if by != 0 {
            self.by = by;
            self.glides += 1;
        }
    }

    pub fn glide_name(&self) -> Option<&'static str> {
        (self.glides > 0).then_some(if self.glides % 2 == 0 { "even" } else { "odd" })
    }

    pub fn shake_name(&self) -> Option<&'static str> {
        (self.shakes > 0).then_some(if self.shakes % 2 == 0 { "even" } else { "odd" })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub mark: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub on: bool,
    pub pieces: Vec<Piece>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tally {
    pub words: String,
    pub level: f64,
    pub state: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chunk {
    pub kind: Kind,
    pub inks: Vec<Ink>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Head(usize),
    Para,
    Item { deep: usize, mark: String, done: Option<bool> },
    Cite,
    Code,
    Rule,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ink {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub link: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    At(usize, usize),
    Twice,
    Lost,
}

pub fn change(old: &str, new: &str) -> Range<usize> {
    let start: usize = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    let end: usize = old[start..].chars().rev().zip(new[start..].chars().rev()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    start..new.len() - end
}

pub fn aim(text: &str, mind: &Mind) -> Aim {
    if !mind.picked.is_empty() {
        let mut found = text.match_indices(mind.picked.as_str());
        match (found.next(), found.next()) {
            (Some((at, _)), None) => return Aim::At(at, at + mind.picked.len()),
            (Some(_), Some(_)) => return Aim::Twice,
            _ => {}
        }
    }
    match mind.caret.filter(|at| text.is_char_boundary(*at)) {
        Some(at) => Aim::At(at, at),
        None if mind.lost && !text.is_empty() => Aim::Lost,
        None => Aim::At(text.len(), text.len()),
    }
}

pub fn stepped(text: &str, caret: Option<usize>, key: &str) -> Option<usize> {
    let at = caret.filter(|at| text.is_char_boundary(*at))?;
    let near = if key == "ArrowLeft" { text[..at].chars().next_back() } else { text[at..].chars().next() };
    match near {
        None => Some(at),
        Some(c) if c.is_ascii() => Some(if key == "ArrowLeft" { at - 1 } else { at + 1 }),
        Some(_) => None,
    }
}

fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |at| at + 1)
}

fn line_end(text: &str, at: usize) -> usize {
    text[at..].find('\n').map_or(text.len(), |end| at + end)
}

fn word_at(text: &str, at: usize) -> Range<usize> {
    let from = text[..at].char_indices().rev().take_while(|(_, c)| !c.is_whitespace()).last().map_or(at, |(from, _)| from);
    let to = text[at..].find(char::is_whitespace).map_or(text.len(), |end| at + end);
    from..to
}

fn swap(text: &str, range: Range<usize>, new: &str) -> String {
    format!("{}{new}{}", &text[..range.start], &text[range.end..])
}

fn wrapped(text: &str, from: usize, to: usize, mark: &str) -> Result<String, String> {
    let range = if from == to { word_at(text, from) } else { from..to };
    let part = &text[range.clone()];
    let (lead, tail) = (part.len() - part.trim_start().len(), part.len() - part.trim_end().len());
    if part.trim().is_empty() {
        return Err("Select the words first, or put the cursor on a word".into());
    }
    let range = range.start + lead..range.end - tail;
    let part = &text[range.clone()];
    let size = mark.len();
    let lone = |inside: &str| mark != "*" || !inside.starts_with('*') || inside.starts_with("***");
    if part.len() > size * 2 && part.starts_with(mark) && part.ends_with(mark) && lone(part) {
        return Ok(swap(text, range, &part[size..part.len() - size]));
    }
    if text[..range.start].ends_with(mark) && text[range.end..].starts_with(mark) && (mark != "*" || !text[..range.start].ends_with("**") || text[..range.start].ends_with("***")) {
        return Ok(swap(text, range.start - size..range.end + size, part));
    }
    let new: Vec<String> = part.split('\n').map(|line| if line.trim().is_empty() { line.to_string() } else { format!("{mark}{line}{mark}") }).collect();
    Ok(swap(text, range, &new.join("\n")))
}

fn bare_line(line: &str) -> (&str, &str, &str) {
    let rest = line.trim_start_matches([' ', '\t']);
    let gap = &line[..line.len() - rest.len()];
    for mark in ["- [ ] ", "- [x] ", "- [X] ", "- ", "* ", "+ ", "> ", "###### ", "##### ", "#### ", "### ", "## ", "# "] {
        if let Some(words) = rest.strip_prefix(mark) {
            return (gap, &rest[..mark.len()], words);
        }
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=6).contains(&digits) && rest[digits..].starts_with(". ") {
        return (gap, &rest[..digits + 2], &rest[digits + 2..]);
    }
    (gap, "", rest)
}

fn lined(text: &str, from: usize, to: usize, name: &str, tab: &str) -> String {
    let range = line_start(text, from)..line_end(text, to);
    let lines: Vec<&str> = text[range.clone()].split('\n').collect();
    let single = lines.len() == 1;
    let fits = |mark: &str| match name {
        "list" => matches!(mark, "- " | "* " | "+ "),
        "numbers" => mark.starts_with(|c: char| c.is_ascii_digit()),
        "tasks" => mark.starts_with("- ["),
        _ => mark == "> ",
    };
    let undo = lines.iter().filter(|line| single || !line.trim().is_empty()).all(|line| fits(bare_line(line).1));
    let mut count = 0;
    let new: Vec<String> = lines
        .iter()
        .map(|line| {
            if name == "indent" {
                return if line.is_empty() && !single { String::new() } else { format!("{tab}{line}") };
            }
            if name == "outdent" {
                let most = if line.starts_with('\t') { 1 } else { tab.len() };
                let gone = line.bytes().take(most).take_while(|byte| matches!(byte, b' ' | b'\t')).count();
                return line[gone..].to_string();
            }
            if line.trim().is_empty() && !single {
                return line.to_string();
            }
            let (gap, mark, words) = bare_line(line);
            count += 1;
            match name {
                "heading" => match mark {
                    "# " => format!("{gap}## {words}"),
                    "## " => format!("{gap}### {words}"),
                    _ if mark.starts_with("##") => format!("{gap}{words}"),
                    _ => format!("{gap}# {words}"),
                },
                _ if undo => format!("{gap}{words}"),
                "list" => format!("{gap}- {words}"),
                "numbers" => format!("{gap}{count}. {words}"),
                "tasks" => format!("{gap}- [ ] {words}"),
                _ => format!("{gap}> {words}"),
            }
        })
        .collect();
    swap(text, range, &new.join("\n"))
}

pub fn work(name: &str, text: &str, aim: Aim, tab: &str) -> Result<String, String> {
    let (from, to) = match aim {
        Aim::At(from, to) => (from, to),
        Aim::Twice => return Err("Those words are in the text more than once. Select a longer part".into()),
        Aim::Lost if !text.contains('\n') && !matches!(name, "bold" | "italic" | "strike" | "code" | "link") => (0, 0),
        Aim::Lost => return Err("Select the words you want to change first".into()),
    };
    match name {
        "bold" => wrapped(text, from, to, "**"),
        "italic" => wrapped(text, from, to, "*"),
        "strike" => wrapped(text, from, to, "~~"),
        "code" if text[from..to].contains('\n') => {
            let range = line_start(text, from)..line_end(text, to);
            Ok(swap(text, range.clone(), &format!("```\n{}\n```", &text[range])))
        }
        "code" => wrapped(text, from, to, "`"),
        _ => Ok(lined(text, from, to, name, tab)),
    }
}

pub fn linked(text: &str, aim: Aim, address: &str) -> Result<String, String> {
    let address: String = address.trim().chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | '<' | '>')).collect();
    let address = if address.contains(':') || address.starts_with(['/', '#']) { address } else { format!("https://{address}") };
    if safe(&address).is_none() || address == "https://" {
        return Err("Type a web address, like example.com".into());
    }
    let Aim::At(from, to) = aim else { return work("link", text, aim, "").and(Err(String::new())) };
    let range = if from == to { word_at(text, from) } else { from..to };
    let part = text[range.clone()].trim();
    let words = if part.is_empty() { address.split_once("://").map_or(address.as_str(), |(_, rest)| rest) } else { part };
    let (lead, tail) = (text[range.clone()].starts_with(char::is_whitespace), text[range.clone()].ends_with(char::is_whitespace));
    let new = format!("{}[{}]({address}){}", if lead { " " } else { "" }, words.replace(['[', ']'], ""), if tail { " " } else { "" });
    Ok(swap(text, range, &new))
}

pub fn safe(address: &str) -> Option<String> {
    let low = address.to_ascii_lowercase();
    let known = ["https://", "http://", "mailto:", "tel:"].iter().any(|start| low.starts_with(start)) || ((low.starts_with('/') && !low.starts_with("//") && !low.starts_with("/\\")) || low.starts_with('#'));
    (known && !address.contains(|c: char| c.is_whitespace() || c.is_control())).then(|| address.to_string())
}

fn cased(text: &str, every: bool) -> String {
    let mut fresh = true;
    let mut out = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() {
            if fresh {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            fresh = false;
        } else {
            out.push(c);
            fresh = if every { fresh || c.is_whitespace() || matches!(c, '-' | '(' | '"') } else { fresh || matches!(c, '.' | '!' | '?' | '\n') };
        }
    }
    out
}

pub fn tidied(name: &str, text: &str) -> String {
    let lines = || text.split('\n');
    match name {
        "trim" => {
            let mut out: Vec<String> = Vec::new();
            for line in lines().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")) {
                if !(line.is_empty() && out.last().map_or(true, String::is_empty)) {
                    out.push(line);
                }
            }
            out.join("\n").trim_end().to_string()
        }
        "blank" => lines().filter(|line| !line.trim().is_empty()).collect::<Vec<_>>().join("\n"),
        "same" => {
            let mut seen = std::collections::HashSet::new();
            lines().filter(|line| line.trim().is_empty() || seen.insert(line.trim())).collect::<Vec<_>>().join("\n")
        }
        "sort" => {
            let mut all: Vec<&str> = lines().filter(|line| !line.trim().is_empty()).collect();
            all.sort_by_key(|line| line.to_lowercase());
            all.join("\n")
        }
        "reverse" => lines().rev().collect::<Vec<_>>().join("\n"),
        "sentence" => cased(text, false),
        "title" => cased(text, true),
        "upper" => text.to_uppercase(),
        "lower" => text.to_lowercase(),
        _ => text.to_string(),
    }
}

pub fn measure(kind: &str, text: &str) -> usize {
    match kind {
        "words" => text.split_whitespace().filter(|word| word.chars().any(char::is_alphanumeric)).count(),
        "lines" => text.split('\n').count(),
        "sentences" => text.split(['.', '!', '?', '\n']).filter(|part| part.chars().any(char::is_alphanumeric)).count(),
        "tokens" => text.chars().count().div_ceil(4),
        _ => text.chars().count(),
    }
}

fn spoken(kind: &str, text: &str) -> String {
    if kind == "time" {
        let words = measure("words", text);
        return if words < 200 { "Under 1 min read".into() } else { format!("{} min read", (words + 100) / 200) };
    }
    let count = measure(kind, text);
    let name = match kind {
        "words" | "lines" | "sentences" | "tokens" => &kind[..kind.len() - 1],
        _ => "character",
    };
    format!("{} {name}{}", grouped(count as f64), if count == 1 { "" } else { "s" })
}

fn inks(text: &str) -> Vec<Ink> {
    let mut out: Vec<Ink> = Vec::new();
    let mut now = Ink { text: String::new(), bold: false, italic: false, strike: false, code: false, link: None };
    let mut rest = text;
    let flush = |now: &mut Ink, out: &mut Vec<Ink>| {
        if !now.text.is_empty() {
            out.push(now.clone());
            now.text.clear();
        }
    };
    while let Some(c) = rest.chars().next() {
        let opens = |mark: &str, on: bool| on || (rest[mark.len()..].find(mark).is_some_and(|at| at > 0) && !rest[mark.len()..].starts_with(char::is_whitespace));
        if c == '\\' && rest[1..].starts_with(|next: char| next.is_ascii_punctuation()) {
            now.text.push_str(&rest[1..2]);
            rest = &rest[2..];
        } else if c == '`' && rest[1..].contains('`') && !rest[1..].starts_with('`') {
            flush(&mut now, &mut out);
            let end = rest[1..].find('`').unwrap_or_default();
            out.push(Ink { text: rest[1..=end].to_string(), code: true, ..now.clone() });
            rest = &rest[end + 2..];
        } else if rest.starts_with("**") && opens("**", now.bold) {
            flush(&mut now, &mut out);
            now.bold = !now.bold;
            rest = &rest[2..];
        } else if rest.starts_with("~~") && opens("~~", now.strike) {
            flush(&mut now, &mut out);
            now.strike = !now.strike;
            rest = &rest[2..];
        } else if (c == '*' || (c == '_' && !now.text.ends_with(char::is_alphanumeric)) || (c == '_' && now.italic)) && opens(&rest[..1], now.italic) {
            flush(&mut now, &mut out);
            now.italic = !now.italic;
            rest = &rest[1..];
        } else if let Some((words, address, end)) = (c == '[').then(|| link_at(rest)).flatten() {
            flush(&mut now, &mut out);
            out.push(Ink { text: words.to_string(), link: safe(address), ..now.clone() });
            rest = &rest[end..];
        } else if (rest.starts_with("https://") || rest.starts_with("http://")) && now.link.is_none() {
            flush(&mut now, &mut out);
            let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | ')')).unwrap_or(rest.len());
            let address = rest[..end].trim_end_matches(['.', ',', '!', '?', ';', ':', '*', '_']);
            out.push(Ink { text: address.to_string(), link: safe(address), ..now.clone() });
            rest = &rest[address.len()..];
        } else {
            now.text.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    flush(&mut now, &mut out);
    out
}

fn link_at(text: &str) -> Option<(&str, &str, usize)> {
    let middle = text.find("](")?;
    let words = &text[1..middle];
    let end = text[middle + 2..].find(')')?;
    let address = &text[middle + 2..middle + 2 + end];
    (!words.is_empty() && !words.contains(['[', '\n']) && !address.is_empty()).then_some((words, address, middle + end + 3))
}

pub fn read(text: &str) -> Vec<Chunk> {
    let mut out: Vec<Chunk> = Vec::new();
    let mut fence: Option<Vec<&str>> = None;
    let mut fresh = true;
    let plain = |text: String| Ink { text, bold: false, italic: false, strike: false, code: false, link: None };
    for line in text.split('\n') {
        let start = line.trim_start();
        if start.starts_with("```") {
            match fence.take() {
                Some(lines) => out.push(Chunk { kind: Kind::Code, inks: vec![plain(lines.join("\n"))] }),
                None => fence = Some(Vec::new()),
            }
            fresh = true;
            continue;
        }
        if let Some(lines) = &mut fence {
            lines.push(line);
            continue;
        }
        if start.is_empty() {
            fresh = true;
            continue;
        }
        let mark: String = start.trim_end().chars().filter(|c| !c.is_whitespace()).collect();
        if mark.len() >= 3 && ["-", "*", "_"].iter().any(|one| mark.replace(one, "").is_empty()) {
            out.push(Chunk { kind: Kind::Rule, inks: Vec::new() });
            fresh = true;
            continue;
        }
        let (gap, mark, words) = bare_line(line);
        let kind = match mark {
            "" => Kind::Para,
            "> " => Kind::Cite,
            _ if mark.starts_with('#') => Kind::Head(mark.len() - 1),
            _ => Kind::Item {
                deep: (gap.replace('\t', "  ").len() / 2).min(DEEP.len() - 1),
                mark: if mark.starts_with(|c: char| c.is_ascii_digit()) { mark.trim_end().to_string() } else { "•".into() },
                done: mark.starts_with("- [").then(|| !mark.contains("[ ]")),
            },
        };
        let joins = !fresh && matches!(kind, Kind::Para | Kind::Cite);
        fresh = !matches!(kind, Kind::Para | Kind::Cite);
        match out.last_mut().filter(|last| joins && last.kind == kind) {
            Some(last) => {
                last.inks.push(plain("\n".into()));
                last.inks.extend(inks(words));
            }
            None => out.push(Chunk { kind, inks: inks(words) }),
        }
    }
    if let Some(lines) = fence {
        out.push(Chunk { kind: Kind::Code, inks: vec![plain(lines.join("\n"))] });
    }
    out
}

pub fn waking(text: &str, step: u8) -> String {
    if step == 1 { format!("{text}\r") } else { text.to_string() }
}

pub fn landing(old: &str, new: &str, aim: Aim) -> Option<usize> {
    match aim {
        Aim::At(_, to) => (new.len() + to).checked_sub(old.len()).filter(|at| new.is_char_boundary(*at)),
        _ => None,
    }
}

pub fn moves(key: &str) -> bool {
    matches!(key, "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Home" | "End" | "PageUp" | "PageDown")
}

pub fn ends_word(old: &str, new: &str) -> bool {
    new.len() < old.len() || new.get(change(old, new)).is_some_and(|made| made.chars().count() != 1 || made.contains(char::is_whitespace))
}

#[derive(Clone, Default)]
pub struct Desk {
    mentions: Vec<Choice>,
    hashtags: Vec<Choice>,
    commands: Vec<Choice>,
    templates: Vec<Choice>,
    suggest: Vec<Choice>,
    emoji: bool,
    lists: bool,
    code: bool,
    tab: String,
    max: Option<usize>,
    soft: bool,
    warn_at: Option<usize>,
    required: bool,
    rules: Vec<String>,
    check: Option<Check>,
}

impl Desk {
    pub fn tab(&self) -> &str {
        &self.tab
    }

    pub fn enters(&self, old: &str, new: &str) -> Option<(String, usize)> {
        let made = change(old, new);
        if !(self.lists || self.code) || new.get(made.clone()) != Some("\n") || new.len() <= old.len() {
            return None;
        }
        let from = line_start(new, made.start);
        let line = &new[from..made.start];
        let (gap, mark, words) = bare_line(line);
        if self.lists && !mark.is_empty() && !mark.starts_with('#') {
            if words.trim().is_empty() {
                return Some((swap(new, from..made.end, ""), from));
            }
            let next = match mark.trim_end().trim_end_matches('.').parse::<u32>() {
                Ok(count) => format!("{}. ", count.saturating_add(1)),
                Err(_) if mark.starts_with("- [") => "- [ ] ".into(),
                Err(_) => mark.to_string(),
            };
            let add = format!("{gap}{next}");
            return Some((swap(new, made.end..made.end, &add), made.end + add.len()));
        }
        if self.code {
            let deeper = if line.trim_end().ends_with(['{', '(', '[', ':']) { self.tab.as_str() } else { "" };
            let add = format!("{gap}{deeper}");
            return (!add.is_empty()).then(|| (swap(new, made.end..made.end, &add), made.end + add.len()));
        }
        None
    }

    pub fn fits(&self, old: &str, new: &str) -> bool {
        self.max.filter(|_| !self.soft).map_or(true, |max| new.chars().count() <= max.max(old.chars().count()))
    }

    pub fn over(&self, text: &str) -> usize {
        self.max.map_or(0, |max| text.chars().count().saturating_sub(max))
    }

    fn token<'a>(&self, text: &'a str, mind: &Mind) -> Option<(usize, usize, &'a str)> {
        let at = mind.caret.or((!mind.lost).then_some(text.len())).filter(|at| text.is_char_boundary(*at))?;
        let from = text[..at].char_indices().rev().take_while(|(_, c)| !c.is_whitespace()).last().map_or(at, |(from, _)| from);
        Some((from, at, &text[from..at]))
    }

    pub fn seek(&self, text: &str, mind: &Mind) -> String {
        self.token(text, mind).map(|(.., word)| word.trim_start_matches(['@', '#', '/', ':']).to_string()).unwrap_or_default()
    }

    pub fn offers(&self, text: &str, mind: &Mind) -> Vec<Choice> {
        let Some((from, _, word)) = self.token(text, mind) else { return Vec::new() };
        let few = |all: Vec<Choice>, typed: &str| sift(all, typed).into_iter().take(8).collect::<Vec<Choice>>();
        for (sign, all) in [('@', &self.mentions), ('#', &self.hashtags)] {
            if let Some(typed) = word.strip_prefix(sign).filter(|_| !all.is_empty()) {
                return few(all.clone(), typed).into_iter().map(|one| Choice { value: format!("{sign}{} ", one.value), ..one }).collect();
            }
        }
        if let Some(typed) = word.strip_prefix('/').filter(|_| from == line_start(text, from)) {
            let words = self.commands.iter().cloned().map(|one| Choice { value: format!("/{} ", one.value), ..one });
            let ready = self.templates.iter().cloned().map(|one| Choice { value: one.hint.clone().unwrap_or_else(|| one.text.clone()), icon: one.icon.clone().or_else(|| Some(crate::icons::file_text().into())), ..one });
            return few(words.chain(ready).collect(), typed);
        }
        if let Some(typed) = word.strip_prefix(':').filter(|typed| self.emoji && typed.chars().count() > 1 && typed.chars().all(char::is_alphabetic)) {
            return few(emoji(), typed).into_iter().map(|one| Choice { text: one.hint.unwrap_or_default(), icon: Some(one.value.as_str().into()), hint: None, group: None, value: one.value }).collect();
        }
        Vec::new()
    }

    pub fn waits(&self, text: &str, mind: &Mind) -> bool {
        self.token(text, mind).is_some_and(|(from, _, word)| {
            (word.starts_with('@') && !self.mentions.is_empty()) || (word.starts_with('#') && !self.hashtags.is_empty()) || (word.starts_with('/') && from == line_start(text, from) && !(self.commands.is_empty() && self.templates.is_empty()))
        })
    }

    pub fn place(&self, text: &str, mind: &Mind, new: &str) -> (String, usize) {
        match self.token(text, mind) {
            Some((from, to, _)) => (swap(text, from..to, new), from + new.len()),
            None => self.put_in(text, mind, new),
        }
    }

    pub fn put_in(&self, text: &str, mind: &Mind, new: &str) -> (String, usize) {
        match aim(text, mind) {
            Aim::At(from, to) => (swap(text, from..to, new), from + new.len()),
            _ => (format!("{text}{new}"), text.len() + new.len()),
        }
    }

    pub fn ghost(&self, text: &str, mind: &Mind) -> Option<String> {
        if !mind.fresh || mind.caret != Some(text.len()) {
            return None;
        }
        let from = text.rfind(['\n', '.', '!', '?']).map_or(0, |at| at + 1);
        let draft = text[from..].trim_start();
        let same = |one: &Choice| {
            let rest = one.value.get(draft.len()..)?;
            (draft.chars().count() > 1 && one.value.is_char_boundary(draft.len()) && one.value[..draft.len()].eq_ignore_ascii_case(draft) && !rest.is_empty()).then(|| rest.to_string())
        };
        self.suggest.iter().find_map(same)
    }

    pub fn lines(&self, text: &str, mind: &Mind) -> Vec<Line> {
        let place = |count: Option<usize>| count.and_then(|count| text.char_indices().nth(count)).map(|(at, _)| at);
        let over = place(self.max).unwrap_or(text.len());
        let warn = place(self.warn_at).unwrap_or(text.len()).min(over);
        let spot = self.token(text, mind).map(|(from, ..)| from).filter(|_| mind.open);
        let picked = match aim(text, mind) {
            Aim::At(from, to) if from < to => from..to,
            _ => 0..0,
        };
        let caret = mind.caret.or((!mind.lost && self.code).then_some(text.len()));
        let mut tags: Vec<Range<usize>> = Vec::new();
        for (sign, all) in [('@', &self.mentions), ('#', &self.hashtags)] {
            for (at, _) in text.match_indices(sign).filter(|(at, _)| !all.is_empty() && !text[..*at].ends_with(|c: char| c.is_alphanumeric())) {
                let hit = all.iter().filter(|one| text[at + 1..].starts_with(one.value.as_str())).map(|one| one.value.len()).max();
                tags.extend(hit.map(|size| at..at + 1 + size));
            }
        }
        let mut out = Vec::new();
        let mut from = 0;
        for line in if self.code { text.split('\n').collect() } else { vec![text] } {
            let to = from + line.len();
            let mut cuts: Vec<usize> = vec![from, to, over, warn, picked.start, picked.end];
            cuts.extend(spot);
            cuts.extend(tags.iter().flat_map(|tag| [tag.start, tag.end]));
            cuts.retain(|cut| (from..=to).contains(cut));
            cuts.sort_unstable();
            cuts.dedup();
            let mut pieces: Vec<Piece> = Vec::new();
            for (at, start) in cuts.iter().enumerate() {
                if spot == Some(*start) {
                    pieces.push(Piece { text: String::new(), mark: "ot-ta-spot" });
                }
                let Some(end) = cuts.get(at + 1) else { break };
                let mark = if *start >= over {
                    "ot-ta-over"
                } else if *start >= warn {
                    "ot-ta-warn"
                } else if picked.contains(start) {
                    "ot-ta-pick"
                } else if tags.iter().any(|tag| tag.contains(start)) {
                    "ot-ta-tag"
                } else {
                    ""
                };
                pieces.push(Piece { text: text[*start..*end].to_string(), mark });
            }
            out.push(Line { on: self.code && caret.is_some_and(|at| (from..=to).contains(&at)), pieces });
            from = to + 1;
        }
        out
    }

    fn rule(&self, rule: &str, text: &str) -> (bool, String) {
        let (bare, own) = rule.split_once(": ").map_or((rule, None), |(rule, own)| (rule, Some(own)));
        let (name, rest) = bare.trim().split_once(' ').unwrap_or((bare.trim(), ""));
        let count = rest.parse::<usize>().unwrap_or_default();
        let (ok, says) = match name {
            "min_words" => (measure("words", text) >= count, format!("At least {rest} words")),
            "max_words" => (measure("words", text) <= count, format!("At most {rest} words")),
            "max_lines" => (measure("lines", text) <= count, format!("At most {rest} lines")),
            "no_links" => (!text.contains("://") && !text.contains("www."), "Leave out links".into()),
            _ => return verdict(rule, text),
        };
        (ok, own.map_or(says, str::to_string))
    }

    pub fn list(&self, text: &str) -> Vec<(bool, String)> {
        self.rules.iter().map(|rule| self.rule(rule, text)).collect()
    }

    pub fn problem(&self, text: &str) -> Option<String> {
        if text.trim().is_empty() {
            return self.required.then(|| "Fill this in".to_string());
        }
        if self.over(text) > 0 {
            return Some(format!("{} too many", self.over(text)));
        }
        self.list(text).into_iter().find(|(ok, _)| !ok).map(|(_, says)| says).or_else(|| self.check.as_ref().and_then(|check| check(text)))
    }
}

pub fn dragged(rows: f64, from: f64, moved: f64) -> f64 {
    (from + moved).clamp(-20.0 * (rows - 1.0).max(0.0), 900.0)
}

pub fn ready(all: Picks) -> Vec<Choice> {
    all.0.into_iter().map(|one| Choice { value: one.hint.clone().unwrap_or_else(|| one.text.clone()), ..one }).collect()
}

pub fn tidies() -> Vec<Choice> {
    TIDY.iter().map(|(name, title)| Choice { value: (*name).into(), text: (*title).into(), hint: None, icon: None, group: None }).collect()
}

pub fn share(hint: Option<&str>) -> (Option<f64>, &'static str) {
    let level = hint.and_then(|hint| hint.trim().strip_suffix('%')).and_then(|level| level.trim().parse::<f64>().ok());
    (level.map(|level| level.clamp(0.0, 100.0)), if hint == Some("failed") { "failed" } else { "" })
}

pub fn status(name: &str) -> (Option<Visual>, String) {
    match name {
        "saving" => (None, "Saving…".into()),
        "saved" => (Some(crate::icons::cloud_check().into()), "Saved".into()),
        "failed" => (Some(crate::icons::cloud_off().into()), "Not saved".into()),
        "offline" => (Some(crate::icons::wifi_off().into()), "Offline".into()),
        "restored" => (Some(crate::icons::rotate_ccw().into()), "Draft restored".into()),
        _ => (None, name.to_string()),
    }
}

impl<N> Textbox<N> {
    fn twin(&self) -> Field<()> {
        let mut look = self.look.clone();
        look.words.retain(|word| !matches!(*word, "float" | "notch" | "inset" | "prompt" | "chips" | "big" | "expand" | "pulse" | "scan" | "terminal" | "voice"));
        if look.radius.is_none() && (self.look.has("prompt") || self.look.has("chat")) {
            look.radius = Some(Radius::Xl);
        }
        if self.look.has("terminal") {
            look.words.push("terminal");
        }
        Field { look, placeholders: self.placeholders.clone(), ..Field::default() }
    }

    pub fn most(&self) -> Option<usize> {
        self.max.map(|most| most.get().max(0.0) as usize)
    }

    pub fn lines(&self) -> usize {
        self.rows.map_or(if self.look.has("chat") || self.look.has("prompt") { 1 } else { 4 }, |rows| rows.get().max(1.0) as usize)
    }

    pub fn tallest(&self) -> usize {
        self.most.map_or(if self.look.has("chat") { 6 } else if self.look.has("prompt") { 10 } else { 400 }, |most| most.get().max(1.0) as usize).max(self.lines())
    }

    pub fn grows(&self) -> bool {
        self.look.has("grow") || self.look.has("chat") || self.look.has("prompt") || self.most.is_some()
    }

    pub fn has_grip(&self) -> bool {
        !self.grows() && !self.look.has("fixed") && !self.look.has("disabled")
    }

    pub fn size_name(&self) -> &'static str {
        if self.grows() { "grow" } else { "set" }
    }

    pub fn counter(&self, text: &str) -> Option<(String, bool)> {
        self.most().map(|most| {
            let used = text.chars().count();
            (format!("{used}/{most}"), used >= most)
        })
    }

    pub fn sends(&self) -> bool {
        self.look.has("send") || self.look.has("prompt") || self.look.has("chat")
    }

    fn pad(&self) -> String {
        let (pad, _) = self.look.pick(PAD);
        crate::tw(pad, Some(if self.look.has("underline") { "px-0" } else if self.look.has("chat") { "px-2" } else { "" }))
    }

    fn same(&self) -> String {
        let look = &self.look;
        let sheet = SHEETS.iter().find(|(name, ..)| look.has(name)).map_or("", |(.., class, _)| class);
        let extra = cx(&[sheet, if look.has("code") { "pl-[3.85rem]" } else { "" }, if look.has("center") { "text-center" } else { "" }]);
        crate::tw(&cx(&[SAME, &self.pad()]), Some(&extra))
    }

    pub fn view_class(&self) -> String {
        let look = &self.look;
        let sheet = SHEETS.iter().find(|(name, ..)| look.has(name)).map_or("", |(_, class, ..)| class);
        let extra = cx(&[
            sheet,
            if look.has("code") { "font-mono text-[0.92em] leading-6 tracking-normal" } else if look.has("mono") || look.has("cyber") || look.has("terminal") { "font-mono" } else { "" },
            if look.has("big") { "text-xl font-medium sm:text-2xl" } else { "" },
        ]);
        crate::tw("ot-ta-view min-w-0 flex-1 leading-relaxed", Some(&extra))
    }

    pub fn gauge_class(&self, state: &str) -> String {
        cx(&[GAUGE, if state.is_empty() { self.tint() } else { "" }])
    }

    pub fn input_classes(&self) -> String {
        let ink = if self.look.has("crystal") {
            "ot-ta-text text-inherit placeholder:text-inherit placeholder:opacity-85 dark:text-inherit"
        } else if self.look.has("terminal") {
            "ot-ta-text text-emerald-300 placeholder:text-stone-400 dark:text-emerald-300"
        } else {
            "ot-ta-text"
        };
        crate::tw(&crate::tw(&cx(&[CONTROL, &self.same()]), Some(ink)), self.input_class.as_deref())
    }

    pub fn mirror_class(&self) -> String {
        crate::tw(&cx(&["ot-ta-mirror", if self.look.has("code") { "ot-ta-code" } else { "" }, &self.same()]), self.input_class.as_deref())
    }

    pub fn room_class(&self) -> String {
        let look = &self.look;
        let sheet = SHEET_BOX.iter().find(|(name, _)| look.has(name)).map_or("", |(_, class)| class);
        let awake = if look.has("disabled") { "" } else { "has-[:disabled]:cursor-auto has-[:disabled]:opacity-100" };
        let base = crate::tw(&self.twin().room_class(), Some(&cx(&["h-auto flex-col items-stretch gap-0 px-0", awake, sheet])));
        crate::tw(&base, self.box_class.as_deref())
    }

    pub fn box_class(&self) -> String {
        crate::tw(&crate::tw(&shell(&self.look), Some("h-auto flex-col items-stretch gap-0 px-0")), self.box_class.as_deref())
    }

    pub fn wrap_class(&self) -> String {
        let beside = if self.look.has("beside") { "sm:grid-cols-[minmax(6rem,10rem)_minmax(0,1fr)] sm:gap-x-4 sm:[&>*]:col-start-2 sm:[&>:first-child]:col-start-1 sm:[&>:first-child]:row-start-1 sm:[&>:first-child]:pt-2.5" } else { "" };
        self.look.finish(&cx(&["ot-ta grid w-full min-w-0 grid-cols-[minmax(0,1fr)] content-start gap-1.5", beside]))
    }

    pub fn name_place(&self) -> Option<&'static str> {
        ["float", "notch", "inset"].into_iter().find(|word| self.look.has(word))
    }

    pub fn name_class(&self) -> String {
        let patch = if self.look.has("notch") { "bg-linear-to-b from-transparent from-45% to-white to-45% dark:to-stone-900" } else { "" };
        crate::tw(&cx(&["ot-ta-name font-medium text-stone-500 dark:text-stone-400", self.look.pick(NAME_AT), if self.look.has("underline") { "left-0" } else { "" }, patch]), self.label_class.as_deref())
    }

    pub fn well_class(&self) -> &'static str {
        if matches!(self.name_place(), Some("float" | "inset")) { "ot-well ot-ta-well pt-4 [&>.ot-ta-name]:mt-4" } else { "ot-well ot-ta-well" }
    }

    pub fn turns_class(&self) -> String {
        cx(&["ot-turns text-stone-500 dark:text-stone-400", &self.pad(), if matches!(self.name_place(), Some("float" | "inset")) { "mt-4" } else { "" }])
    }

    pub fn head_class(&self) -> String {
        cx(&["ot-ta-bar ot-ta-head", self.look.pick(HEAD_PAD)])
    }

    pub fn foot_class(&self) -> String {
        cx(&["ot-ta-bar", self.look.pick(FOOT)])
    }

    pub fn chat_class(&self) -> &'static str {
        "ot-ta-bar shrink-0 self-end px-1.5 pb-[0.3rem]"
    }

    pub fn press_class(&self) -> String {
        let tone = self.look.tone_or(Color::Primary);
        let place = if self.button.is_some() { cx(&[self.look.pick(SAY), "rounded-lg"]) } else { cx(&[self.look.pick(SEND), "rounded-full"]) };
        cx(&["ot-ta-press ml-1 inline-flex shrink-0 cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap font-semibold shadow-[inset_0_1px_0_rgba(255,255,255,0.25),0_6px_14px_-8px_rgba(0,0,0,0.6)] hover:brightness-110 active:scale-90 focus-visible:outline-2 focus-visible:outline-offset-2 aria-disabled:cursor-not-allowed [&_svg]:size-4", tone.solid, &place])
    }

    pub fn tint(&self) -> &'static str {
        self.look.tone_or(Color::Primary).text
    }

    pub fn sheet_name(&self) -> Option<&'static str> {
        SHEETS.iter().map(|(name, ..)| *name).find(|name| self.look.has(name))
    }

    pub fn marks(&self) -> Option<String> {
        let own: Vec<&str> = ["pulse", "scan"].into_iter().filter(|word| self.look.has(word)).collect();
        let all = cx(&[&self.twin().marks().unwrap_or_default(), &own.join(" ")]);
        (!all.is_empty()).then_some(all)
    }

    pub fn layers(&self) -> Vec<Bit> {
        let mut twin = self.twin();
        twin.look.words.extend(["pulse", "scan"].into_iter().filter(|word| self.look.has(word)));
        twin.layers()
    }

    pub fn plain_sheet(&self) -> &'static str {
        BASE
    }

    pub fn sheet(&self) -> String {
        let mut twin = self.twin();
        twin.look.words.extend(["scan"].into_iter().filter(|word| self.look.has(word)));
        let mut all = cx(&[&twin.sheet(), BASE, RICH]);
        let has = |word: &str| self.look.has(word);
        for (on, css) in [(self.name_place().is_some(), NAMES), (has("expand"), OPENS), (has("code"), CODE), (has("fullscreen"), FULL), (has("preview") || self.view.is_some(), SPLIT)] {
            if on {
                all.push_str(css);
            }
        }
        SHEETS.iter().filter(|(name, ..)| has(name)).for_each(|(.., css)| all.push_str(css));
        all
    }

    pub fn numbers(&self, mark: &str, drag: f64, by: i64) -> String {
        let (_, pad) = self.look.pick(PAD);
        let tab = self.tab.map_or(4.0, |tab| tab.get().clamp(1.0, 12.0)) as usize;
        format!("[data-ta=\"{mark}\"]{{--ot-ta-r:{};--ot-ta-m:{};--ot-ta-p:{pad};--ot-ta-d:{drag:.0}px;--ot-ta-by:{by};--ot-ta-t:{tab}}}", self.lines(), self.tallest())
    }

    pub fn desk(&mut self) -> Desk {
        let list = |picks: Option<Picks>| picks.unwrap_or_default().0;
        let size = |count: Option<Num>| count.map(|count| count.get().max(0.0) as usize);
        Desk {
            mentions: list(self.mentions.take()),
            hashtags: list(self.hashtags.take()),
            commands: list(self.commands.take()),
            templates: list(self.templates.clone()),
            suggest: list(self.suggest.take()),
            emoji: self.look.has("emoji"),
            lists: self.look.has("markdown") || self.tools.is_some(),
            code: self.look.has("code"),
            tab: " ".repeat(self.tab.map_or(4.0, |tab| tab.get().clamp(1.0, 12.0)) as usize),
            max: self.most(),
            soft: self.look.has("soft_max"),
            warn_at: size(self.warn_at),
            required: self.look.has("required"),
            rules: self.rules.take().unwrap_or_default().0,
            check: self.check.take(),
        }
    }

    pub fn long_attr(&self) -> Option<String> {
        self.most().filter(|_| !self.look.has("soft_max")).map(|most| most.to_string())
    }

    pub fn lists(&self) -> bool {
        self.mentions.is_some() || self.hashtags.is_some() || self.commands.is_some() || self.templates.is_some() || self.look.has("emoji")
    }

    pub fn tool_names(&self) -> Vec<(&'static str, &'static str)> {
        match &self.tools {
            Some(own) => own.iter().filter_map(|name| TOOLS.iter().find(|(known, _)| known == name).copied()).collect(),
            None if self.look.has("markdown") => TOOLS.iter().filter(|(name, _)| PLAIN_TOOLS.contains(name)).copied().collect(),
            None => Vec::new(),
        }
    }

    pub fn toolbar_place(&self) -> &'static str {
        match self.toolbar.as_deref() {
            Some("bottom") => "bottom",
            Some("floating") => "floating",
            _ => "top",
        }
    }

    pub fn first_view(&self) -> &'static str {
        match self.view.as_deref() {
            Some("preview") => "preview",
            Some("split") => "split",
            _ => "write",
        }
    }

    pub fn menu_look(&self, grid: bool) -> ListLook {
        let look = crate::Look { size: self.look.size, color: self.look.color, ..Default::default() };
        let base = list_look(&look, MENU, None, None);
        if !grid {
            return base;
        }
        ListLook { panel: base.panel, ..crate::kit::picks::menu_look(&look, true) }
    }

    pub fn samples(&self) -> String {
        let list = self.menu_look(false);
        cx(&[LIST, HOVER, STRIP, REPLY, FILE, FILE_FACE, IDEA, SHOWN, CITE, BLOCK, TICKS, CHIP, SMALL, GAUGE, TOOL, &BIG.join(" "), &DEEP.join(" "), &list.sample(), &self.press_class()])
    }

    pub fn says(&self, desk: &Desk, text: &str, mind: &Mind, problem: Option<&String>) -> Option<(&'static str, String)> {
        if let Some(error) = &self.error {
            return Some(("bad", error.clone()));
        }
        if let Some(says) = &mind.says {
            return Some(("warn", says.clone()));
        }
        let loud = mind.touched || desk.over(text) > 0 || (self.look.has("live") && !text.is_empty());
        match problem {
            Some(problem) if loud => return Some(("bad", problem.clone())),
            None if !text.is_empty() && self.good.is_some() => return self.good.clone().map(|good| ("good", good)),
            _ => {}
        }
        self.warn.clone().map(|warn| ("warn", warn)).or_else(|| self.hint.clone().map(|hint| ("hint", hint)))
    }

    pub fn tally(&self, text: &str) -> Option<Tally> {
        if let Some(goal) = self.goal.map(|goal| goal.get().max(1.0)) {
            let have = measure("words", text) as f64;
            let words = if have >= goal { format!("{} words, goal reached", grouped(have)) } else { format!("{} of {} words", grouped(have), grouped(goal)) };
            return Some(Tally { words, level: (have / goal * 100.0).min(100.0), state: if have >= goal { "done" } else { "" } });
        }
        let used = text.chars().count();
        let shows = self.max.is_some() || ["counter", "counter_ring", "counter_bar"].iter().any(|word| self.look.has(word));
        if !shows || (self.counts.is_some() && self.max.is_none()) {
            return None;
        }
        let warns = self.warn_at.is_some_and(|warn| used as f64 > warn.get());
        let Some(max) = self.most() else {
            return Some(Tally { words: grouped(used as f64), level: 0.0, state: if warns { "warn" } else { "" } });
        };
        let full = if self.look.has("soft_max") { used > max } else { used >= max };
        let words = if self.look.has("counter_ring") { grouped(max as f64 - used as f64) } else { format!("{used}/{max}") };
        Some(Tally { words, level: (used as f64 / max.max(1) as f64 * 100.0).min(100.0), state: if full { "over" } else if warns { "warn" } else { "" } })
    }

    pub fn facts(&self, text: &str) -> Option<String> {
        self.counts.as_ref().map(|all| all.iter().map(|kind| spoken(kind, text)).collect::<Vec<_>>().join(" · "))
    }

    pub fn token_words(&self, text: &str) -> Option<(String, &'static str)> {
        let most = self.tokens?.get().max(1.0);
        let used = measure("tokens", text) as f64;
        Some((format!("~{} / {}", grouped(used), grouped(most)), if used > most { "over" } else if used > most * 0.8 { "warn" } else { "" }))
    }
}

#[macro_export]
macro_rules! textbox {
    (@view $p:ident $a:tt $b:tt $o:tt) => { $crate::__ta_weigh!($o $p $a $b) };
    ($l:literal $(, $($t:tt)*)?) => { $crate::__go!(@start textbox Textbox; label: $l $(, $($t)*)?) };
    ($($t:tt)*) => { $crate::__go!(@start textbox Textbox; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_weigh {
    ([] $($n:tt)*) => { $crate::__ta_light!($($n)*) };
    ([label $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([loading $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([placeholder $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([hint $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([name $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([value $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([max $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([rows $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([most $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([input_class $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([box_class $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([label_class $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([($(grow)? $(fixed)? $(required)? $(disabled)? $(readonly)? $(underline)? $(autofocus)? $(loading)?
        $(xs)? $(sm)? $(md)? $(lg)? $(xl)? $(square)? $(sharp)? $(rounded)? $(pill)? $(round)?
        $(solid)? $(soft)? $(outline)? $(ghost)? $(link)? $(gradient)? $(glass)? $(dashed)? $(shadow)? $(flat)? $(bordered)?
        $(default)? $(ink)? $(primary)? $(brand)? $(secondary)? $(success)? $(warning)? $(danger)? $(error)? $(info)?
        $(slate)? $(gray)? $(grey)? $(zinc)? $(neutral)? $(stone)? $(red)? $(orange)? $(amber)? $(yellow)? $(lime)? $(green)?
        $(emerald)? $(teal)? $(cyan)? $(sky)? $(blue)? $(indigo)? $(violet)? $(purple)? $(fuchsia)? $(pink)? $(rose)? $(accent)?
    ) $($o:tt)*] $($n:tt)*) => { $crate::__ta_weigh!([$($o)*] $($n)*) };
    ([$rich:tt $($o:tt)*] $($n:tt)*) => { $crate::__ta_gate!([$rich $($o)*] [no] [no] $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_gate {
    ([] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_rich!($m $k $($n)*) };
    ([(markdown) $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] $m [yes] $($n)*) };
    ([(preview) $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] $m [yes] $($n)*) };
    ([tools $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] $m [yes] $($n)*) };
    ([view $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] $m [yes] $($n)*) };
    ([(emoji) $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] [yes] $k $($n)*) };
    ([(tidy) $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] [yes] $k $($n)*) };
    ([templates $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] [yes] $k $($n)*) };
    ([models $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] [yes] $k $($n)*) };
    ([$other:tt $($o:tt)*] $m:tt $k:tt $($n:tt)*) => { $crate::__ta_gate!([$($o)*] $m $k $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_grip {
    ($p:ident $drag:ident) => {{
        let __from = keep(::core::option::Option::<(f64, f64)>::None);
        let __rows = $p.lines() as f64;
        $p.has_grip().then(|| div![
            class: if $p.look.has("terminal") { "ot-ta-grip text-stone-300" } else { "ot-ta-grip text-stone-600 dark:text-stone-300" }, role: "slider", "tabindex": "0", "title": "Drag to resize", aria-label: "Height of the box", aria-orientation: "vertical",
            aria-valuemin: ::std::format!("{:.0}", $crate::kit::area::dragged(__rows, 0.0, -9999.0)), aria-valuemax: "900", aria-valuenow: ::std::format!("{:.0}", $drag.get()),
            onpointerdown: move |__e: Event| __from.set(::core::option::Option::Some((__e.y, $drag.get()))),
            onpointermove: move |__e: Event| if let ::core::option::Option::Some((__y, __start)) = __from.get().filter(|_| __e.buttons > 0) {
                $drag.set($crate::kit::area::dragged(__rows, __start, __e.y - __y));
            },
            onpointerup: move |_| __from.set(::core::option::Option::None),
            ondblclick: move |_| $drag.set(0.0),
            onkeydown: move |__e: Event| match __e.key.as_str() {
                "ArrowDown" => $drag.set($crate::kit::area::dragged(__rows, $drag.get(), 24.0)),
                "ArrowUp" => $drag.set($crate::kit::area::dragged(__rows, $drag.get(), -24.0)),
                "Home" => $drag.set(0.0),
                _ => {}
            },
        ])
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_light {
    ($p:ident $a:tt [$b:expr]) => {{
        let __text = $b;
        $crate::__ta_plain!($p __text $a)
    }};
    ($p:ident $a:tt []) => {{
        let __text = state($p.value.take().unwrap_or_default());
        $crate::__ta_plain!($p __text $a)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_plain {
    ($p:ident $text:ident [$($a:tt)*]) => { $crate::kit::entry::stage(|| {
        let __uid = uid();
        let __id = $p.look.id_with("textbox", &__uid);
        let __drag: State<f64> = state(0.0);
        let __hint_id = $crate::kit::form::hint_id(&__id, &$p.hint, &$p.error);
        let __label = $p.label.take();
        let __required = $p.look.has("required");
        let __now = $text.get().to_string();
        let __count = $p.counter(&__now);
        let __area = $crate::__join!(textarea![
            class: $p.input_classes(), id: __id.clone(), "rows": $p.lines().to_string(),
            name: $p.name.take(), placeholder: $p.placeholder.take(), required: __required, disabled: $p.look.has("disabled"),
            readonly: $p.look.has("readonly"), autofocus: $p.look.has("autofocus"), "maxlength": $p.long_attr(), aria-busy: $crate::__busy!($p),
            aria-invalid: $p.error.is_some().then_some("true"), aria-describedby: __hint_id.clone(),
            aria-label: if __label.is_none() { $p.placeholder.clone() } else { ::core::option::Option::None },
            bind: $text,
        ]; $($a)*);
        let __message = $crate::__message!($p, __hint_id.clone(), $crate::kit::field::MESSAGE);
        let __mirror = $p.grows().then(|| div![class: $p.mirror_class(), aria-hidden: "true", __now, "\u{200b}"]);
        div![class: $p.wrap_class(), "data-ta": __uid.clone(),
            __label.map(|text| label![class: $crate::kit::form::label_classes(&$p.look, $p.label_class.as_deref()), "for": __id.clone(), text,
                __required.then(|| span![class: "text-red-500", aria-hidden: "true", "*"])]),
            div![class: $p.box_class(),
                tag!("style", $p.plain_sheet()), tag!("style", $p.numbers(&__uid, __drag.get(), 0)),
                div![class: "flex w-full min-w-0 items-stretch rounded-[inherit]",
                    div![class: $p.view_class(), data-size: $p.size_name(), div![class: "ot-ta-page", __mirror, __area]],
                    $crate::__wait!($p, "self-start py-3.5 pr-3.5"), ::std::mem::take(&mut $p.kids),
                ],
                $crate::__ta_grip!($p __drag),
            ],
            (__message.is_some() || __count.is_some()).then(|| div![class: "flex min-w-0 items-start justify-between gap-3",
                div![class: "min-w-0", __message],
                __count.map(|(count, full)| span![
                    class: "ml-auto shrink-0 text-xs tabular-nums leading-5 text-stone-500 data-[full=true]:font-medium data-[full=true]:text-red-600 dark:text-stone-400 dark:data-[full=true]:text-red-400",
                    data-full: full.to_string(), aria-live: "polite", count,
                ]),
            ]),
        ]
    }) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_rich {
    ($m:tt $k:tt $p:ident $a:tt [$b:expr]) => {{
        let __read: ::std::rc::Rc<dyn Fn() -> ::core::option::Option<::std::string::String>> = ::std::rc::Rc::new(move || ::core::option::Option::Some($b.get().to_string()));
        let __tell: ::std::rc::Rc<dyn Fn(&str)> = ::std::rc::Rc::new(move |__text: &str| if let ::core::result::Result::Ok(__new) = __text.parse() { $b.set(__new) });
        $crate::__ta_desk!($m $k $p $a __read __tell)
    }};
    ($m:tt $k:tt $p:ident $a:tt []) => {{
        let __read: ::std::rc::Rc<dyn Fn() -> ::core::option::Option<::std::string::String>> = ::std::rc::Rc::new(|| ::core::option::Option::None);
        let __tell: ::std::rc::Rc<dyn Fn(&str)> = ::std::rc::Rc::new(|_: &str| {});
        $crate::__ta_desk!($m $k $p $a __read __tell)
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_menu {
    ($p:ident $name:expr, $id:expr, $items:expr, $now:expr, $grid:expr, $class:expr, $face:expr, $off:expr, $choose:expr) => {{
        let __on: State<bool> = state(!$grid);
        let __list: ::std::string::String = $id;
        let __ll = $p.menu_look($grid);
        let __now: ::std::string::String = $now;
        let __choose: ::std::rc::Rc<dyn Fn(::std::string::String)> = $choose;
        let __items: ::std::vec::Vec<$crate::kit::form::Choice> = if __on.get() { $items } else { ::std::vec::Vec::new() };
        let (__rows, _) = $crate::__pk_options!(
            __list.clone(), __items, |__one: &str| __one == __now, move |__one: ::std::string::String| __choose(__one), "", true, ::core::option::Option::None, || {}, &__ll,
            ["popovertarget": __list.clone(), "popovertargetaction": "hide",]
        );
        let (__first, __down) = (::std::format!("{__list}-0"), ::std::format!("{__list}-0"));
        span![class: "ot-ta-menu",
            button![
                class: $class, "type": "button", "popovertarget": __list.clone(), aria-haspopup: "dialog", aria-controls: __list.clone(), "title": $name, disabled: $off,
                aria-label: if __now.is_empty() { $name.to_string() } else { ::std::format!("{}: {}", $name, __now) },
                onkeydown: move |__e: Event| if __e.key == "ArrowDown" { page::focus(&__down) },
                $face,
            ],
            div![
                id: __list, "popover": "auto", role: "dialog", class: __ll.panel.clone(), aria-label: $name,
                ontoggle: move || if !__on.get() {
                    __on.set(true);
                    let __first = __first.clone();
                    timer::after(20, move || page::focus(&__first));
                },
                div![role: "listbox", aria-label: $name, class: $grid.then_some("flex flex-wrap gap-1 p-1.5"), __rows],
            ],
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_menus {
    ([no] $($n:tt)*) => { ::std::vec::Vec::<Node>::new() };
    ([yes] $p:ident $id:ident $off:ident $insert:ident $change:ident $text:ident) => { $crate::kit::entry::stage(|| {
        let mut __menus: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        if let ::core::option::Option::Some(__models) = $p.models.take() {
            let __first = $p.model.take().or_else(|| __models.0.first().map(|__one| __one.value.clone())).unwrap_or_default();
            let (__own, __onmodel) = (state(__first.clone()), $p.onmodel.take());
            let __now = if __onmodel.is_some() { __first } else { __own.get() };
            let __one = __models.0.iter().find(|__one| __one.value == __now).cloned();
            let __face = Node::from(::std::vec![
                $crate::__icon!(__one.as_ref().and_then(|__one| __one.icon.clone()).or_else(|| ::core::option::Option::Some($crate::icons::sparkles().into())), "inline-flex text-[1.1em] leading-none"),
                ::core::option::Option::Some(span![class: "truncate", __one.map(|__one| __one.text)]),
                ::core::option::Option::Some(span![class: "inline-flex opacity-60", aria-hidden: "true", markup($crate::icons::chevron_down().to_string())]),
            ].into_iter().flatten().collect::<::std::vec::Vec<Node>>());
            __menus.push($crate::__ta_menu!($p "Model", ::std::format!("{}-models", $id), __models.0, __now, false, $crate::kit::area::MODEL, __face, $off, ::std::rc::Rc::new(move |__new: ::std::string::String| {
                __own.set(__new.clone());
                if let ::core::option::Option::Some(__onmodel) = &__onmodel {
                    __onmodel(__new);
                }
            })));
        }
        if $p.look.has("emoji") {
            let __insert = ::std::rc::Rc::clone(&$insert);
            __menus.push($crate::__ta_menu!($p "Add an emoji", ::std::format!("{}-emoji", $id), $crate::kit::picks::emoji(), ::std::string::String::new(), true, $crate::kit::area::TOOL, markup($crate::icons::smile().to_string()), $off, ::std::rc::Rc::new(move |__new: ::std::string::String| __insert(__new))));
        }
        if let ::core::option::Option::Some(__ready) = $p.templates.clone() {
            let __insert = ::std::rc::Rc::clone(&$insert);
            __menus.push($crate::__ta_menu!($p "Ready texts", ::std::format!("{}-ready", $id), $crate::kit::area::ready(__ready), ::std::string::String::new(), false, $crate::kit::area::TOOL, markup($crate::icons::file_text().to_string()), $off, ::std::rc::Rc::new(move |__new: ::std::string::String| __insert(__new))));
        }
        if $p.look.has("tidy") {
            let (__change, __text) = (::std::rc::Rc::clone(&$change), $text.clone());
            __menus.push($crate::__ta_menu!($p "Tidy the text", ::std::format!("{}-tidy", $id), $crate::kit::area::tidies(), ::std::string::String::new(), false, $crate::kit::area::TOOL, markup($crate::icons::wand_sparkles().to_string()), $off, ::std::rc::Rc::new(move |__new: ::std::string::String| __change($crate::kit::area::tidied(&__new, &__text)))));
        }
        __menus
    }) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_shown {
    ([no] $($n:tt)*) => { (::std::vec::Vec::<Node>::new(), ::core::option::Option::<Node>::None, ::core::option::Option::<Node>::None) };
    ([yes] $p:ident $id:ident $view:ident $frozen:ident $mind:ident $now:ident $text:ident $run:ident $join:ident) => { $crate::kit::entry::stage(|| {
        let __names = $p.tool_names();
        let __buttons: ::std::vec::Vec<Node> = __names.into_iter().map(|(__name, __title)| {
            let (__run, __shut, __field) = (::std::rc::Rc::clone(&$run), $now.linking, ::std::format!("{}-link", $id));
            button![
                class: $crate::kit::area::TOOL, "type": "button", aria-label: __title, "title": __title, disabled: $frozen || $view == "preview", aria-expanded: (__name == "link").then(|| __shut.to_string()),
                onclick: move |_| if __name == "link" {
                    let __field = __field.clone();
                    $mind.update(|__mind| __mind.linking = !__shut);
                    timer::after(30, move || page::focus(&__field));
                } else {
                    __run(__name);
                },
                $crate::__vis!($crate::kit::area::sign(__name)),
            ]
        }).collect();
        let __strip = $now.linking.then(|| {
            let (__enter, __add) = (::std::rc::Rc::clone(&$join), ::std::rc::Rc::clone(&$join));
            div![class: $crate::kit::area::STRIP,
                span![class: $crate::kit::field::SLOT, aria-hidden: "true", markup($crate::icons::link().to_string())],
                input![class: $crate::kit::cx(&[$crate::kit::field::CONTROL, "h-11 text-sm"]), "type": "text", "form": "", "inputmode": "url", "autocomplete": "off", autofocus: true, id: ::std::format!("{}-link", $id), value: $now.address.clone(), placeholder: "example.com", aria-label: "Web address",
                    oninput: move |__e: Event| $mind.update(|__mind| __mind.address = __e.value),
                    onkeydown: move |__e: Event| match __e.key.as_str() {
                        "Enter" => {
                            let __enter = ::std::rc::Rc::clone(&__enter);
                            timer::after(30, move || __enter());
                        }
                        "Escape" => $mind.update(|__mind| __mind.linking = false),
                        _ => {}
                    }],
                button![class: $crate::kit::area::IDEA, "type": "button", onclick: move |_| __add(), "Add link"],
            ]
        });
        let __paper = (($p.look.has("preview") || $p.view.is_some()) && $view != "write").then(|| {
            let __blocks: ::std::vec::Vec<Node> = $crate::kit::area::read(&$text).into_iter().map(|__chunk| {
                let __inks: ::std::vec::Vec<Node> = __chunk.inks.into_iter().map(|__ink| {
                    let __class = $crate::kit::cx(&[if __ink.bold { "font-semibold" } else { "" }, if __ink.italic { "italic" } else { "" }, if __ink.strike { "line-through opacity-70" } else { "" }, if __ink.code { $crate::kit::area::TICKS } else { "" }]);
                    match __ink.link {
                        ::core::option::Option::Some(__address) => a![class: __class, href: __address, "target": "_blank", "rel": "noopener noreferrer nofollow", __ink.text],
                        ::core::option::Option::None if __class.is_empty() => Node::from(__ink.text),
                        ::core::option::Option::None => span![class: __class, __ink.text],
                    }
                }).collect();
                match __chunk.kind {
                    $crate::kit::area::Kind::Head(__level) => p![class: $crate::kit::area::BIG[__level.min(4) - 1], role: "heading", aria-level: (__level + 2).min(6).to_string(), __inks],
                    $crate::kit::area::Kind::Para => p![class: "whitespace-pre-wrap break-words", __inks],
                    $crate::kit::area::Kind::Cite => blockquote![class: $crate::kit::cx(&[$crate::kit::area::CITE, "block whitespace-pre-wrap"]), __inks],
                    $crate::kit::area::Kind::Code => pre![class: $crate::kit::area::BLOCK, code![__inks]],
                    $crate::kit::area::Kind::Rule => hr![class: "border-stone-900/15 dark:border-white/15"],
                    $crate::kit::area::Kind::Item { deep, mark, done } => div![class: $crate::kit::cx(&["flex gap-2.5 [&+&]:-mt-1.5!",$crate::kit::area::DEEP[deep]]),
                        match done {
                            ::core::option::Option::Some(__done) => span![class: "mt-[0.28em] grid size-4 shrink-0 place-items-center rounded border border-stone-900/25 data-[on=true]:border-transparent data-[on=true]:bg-emerald-600 data-[on=true]:text-white dark:border-white/30 [&_svg]:size-3", data-on: __done.to_string(), role: "img", aria-label: if __done { "Done" } else { "Not done" }, __done.then(|| markup($crate::icons::check().to_string()))],
                            ::core::option::Option::None => span![class: "min-w-3 shrink-0 text-right tabular-nums text-stone-500 dark:text-stone-400", mark],
                        },
                        span![class: "min-w-0 flex-1 break-words", __inks],
                    ],
                }
            }).collect();
            let __blank = __blocks.is_empty();
            div![class: $crate::kit::area::SHOWN, role: "region", aria-label: "Preview", "tabindex": "0", __blocks, __blank.then(|| p![class: "text-stone-500 dark:text-stone-400", "Nothing to show yet"])]
        });
        (__buttons, __strip, __paper)
    }) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_desk {
    ($m:tt $k:tt $p:ident [] $read:ident $tell:ident) => {{
        #[allow(unused_mut)]
        fn __draw(mut __p: $crate::kit::Textbox<Node>, __read: ::std::rc::Rc<dyn Fn() -> ::core::option::Option<::std::string::String>>, __tell: ::std::rc::Rc<dyn Fn(&str)>) -> Node {
            $crate::__ta_desk!(@draw $m $k __p [] __read __tell)
        }
        __draw($p, $read, $tell)
    }};
    ($m:tt $k:tt $p:ident $a:tt $read:ident $tell:ident) => { $crate::__ta_desk!(@draw $m $k $p $a $read $tell) };
    (@draw $m:tt $k:tt $p:ident [$($a:tt)*] $read:ident $tell:ident) => {$crate::kit::entry::stage(|| {
        let __uid = uid();
        let __id = $p.look.id_with("textbox", &__uid);
        let __lists = $p.lists();
        let __sheet = $p.sheet();
        let __desk = ::std::rc::Rc::new($p.desk());
        let __bound = $read();
        let __sent = keep(__bound.clone());
        let __outside = __bound != __sent.get();
        let __raw: State<::std::string::String> = state(__bound.clone().or_else(|| $p.value.take()).unwrap_or_default());
        let __mind: State<$crate::kit::area::Mind> = state($crate::kit::area::Mind::default());
        let __drag: State<f64> = state(0.0);
        let (__ticks, __holding, __composing, __swallow, __capped, __clicked) = (keep(0u32), keep(false), keep(false), keep(false), keep(false), keep(false));
        let __hearing = keep(::core::option::Option::<::std::rc::Rc<dyn Fn()>>::None);
        let __copier = copier();
        let __text = if __outside { __bound.unwrap_or_default() } else { __raw.get() };
        let __last = keep(__text.clone());
        __last.set(__text.clone());
        let __now = __mind.get();
        let __wake: State<u8> = state(0);
        effect(__wake.get(), move || if __wake.get() < 2 { __wake.set(__wake.get() + 1) });
        let __tallest = if $p.grows() { $p.tallest() } else { 1 };
        let __show: ::std::rc::Rc<dyn Fn(::std::string::String)> = {
            let __settle = $p.settle.take();
            let __wait = $p.wait.map_or(600, |__wait| __wait.get().max(0.0) as u32);
            ::std::rc::Rc::new(move |__new: ::std::string::String| {
                let __old = __last.get();
                if !__capped.get() {
                    __mind.update(|__mind| __mind.glide(&__old, &__new, __tallest));
                }
                if __new.is_empty() {
                    __capped.set(false);
                }
                __last.set(__new.clone());
                __raw.set(__new.clone());
                $tell(&__new);
                __sent.set($read());
                if let ::core::option::Option::Some(__settle) = __settle.clone() {
                    let __mine = __ticks.get().wrapping_add(1);
                    __ticks.set(__mine);
                    timer::after(__wait, move || if __ticks.get() == __mine { __settle(__new) });
                }
            })
        };
        let __write: ::std::rc::Rc<dyn Fn(::std::string::String, ::core::option::Option<usize>, bool)> = {
            let __show = ::std::rc::Rc::clone(&__show);
            ::std::rc::Rc::new(move |__new: ::std::string::String, __caret: ::core::option::Option<usize>, __typed: bool| {
                let __old = __last.get();
                if __old == __new {
                    return;
                }
                __mind.update(|__mind| {
                    __mind.remembers(&__old, !__typed || $crate::kit::area::ends_word(&__old, &__new));
                    __mind.lands(__caret, __typed);
                });
                __show(__new);
            })
        };
        if let ::core::option::Option::Some(__name) = $p.remember.take() {
            let (__read, __show, __now) = (keep(false), ::std::rc::Rc::clone(&__show), __text.clone());
            effect(__text.clone(), move || {
                if __read.get() {
                    return storage::local::set(&__name, &__now);
                }
                __read.set(true);
                if let ::core::option::Option::Some(__kept) = storage::local::get(&__name).filter(|__kept| !__kept.is_empty() && *__kept != __now) {
                    __show(__kept);
                    __mind.update(|__mind| __mind.draft = ::core::option::Option::Some("restored"));
                }
            });
        }
        if let ::core::option::Option::Some(__keys) = $p.hotkey.take() {
            let __id = __id.clone();
            hotkey(&__keys, move || page::focus(&__id));
        }
        if $p.look.has("online") {
            effect_with_cleanup((), move || {
                __mind.update(|__mind| __mind.offline = !network::online());
                let __watch = network::watch(move |__on| __mind.update(|__mind| __mind.offline = !__on));
                move || __watch.stop()
            });
        }
        let __problem = __desk.problem(&__text);
        if let ::core::option::Option::Some(__valid) = $p.valid.take() {
            let __fine = __problem.is_none();
            effect(__fine, move || __valid(__fine));
        }
        let (__off, __still) = ($p.look.has("disabled"), $p.look.has("readonly"));
        let __frozen = __off || __still;
        let __busy = $crate::kit::field::waits($p.loading, &$p.look) == ::core::option::Option::Some(true);
        let __offers = if __lists && !__frozen && __now.open { __desk.offers(&__text, &__now) } else { ::std::vec::Vec::new() };
        let __ghost = if __frozen { ::core::option::Option::None } else { __desk.ghost(&__text, &__now) };
        let __says = $p.says(&__desk, &__text, &__now, __problem.as_ref());
        let __tone = __says.as_ref().map(|(__tone, _)| *__tone);
        let __bad = __tone == ::core::option::Option::Some("bad");
        let __ticked = $p.look.has("tick") && !__bad && __problem.is_none() && !__text.is_empty();
        let (__hint_id, __list_id) = (__says.is_some().then(|| ::std::format!("{__id}-hint")), ::std::format!("{__id}-list"));
        let __label = $p.label.take();
        let __required = $p.look.has("required");
        let __later: ::std::rc::Rc<dyn Fn(::std::string::String, ::core::option::Option<usize>)> = {
            let (__write, __id) = (::std::rc::Rc::clone(&__write), __id.clone());
            ::std::rc::Rc::new(move |__new, __caret| {
                __holding.set(false);
                page::focus(&__id);
                let __write = ::std::rc::Rc::clone(&__write);
                timer::after(30, move || __write(__new, __caret, false));
            })
        };
        let __pick: ::std::rc::Rc<dyn Fn(::std::string::String, bool)> = {
            let (__desk, __later, __write, __tells) = (::std::rc::Rc::clone(&__desk), ::std::rc::Rc::clone(&__later), ::std::rc::Rc::clone(&__write), $p.pick.clone());
            ::std::rc::Rc::new(move |__one, __here| {
                let __old = __last.get();
                let (__new, __caret) = __mind.with(|__mind| __desk.place(&__old, __mind, &__one));
                if !__desk.fits(&__old, &__new) {
                    return __mind.update(|__mind| __mind.says = ::core::option::Option::Some("There is no room left for that".into()));
                }
                if __here { __write(__new, ::core::option::Option::Some(__caret), false) } else { __later(__new, ::core::option::Option::Some(__caret)) }
                if let ::core::option::Option::Some(__tells) = &__tells {
                    __tells(__one.trim().to_string());
                }
            })
        };
        let __insert: ::std::rc::Rc<dyn Fn(::std::string::String)> = {
            let (__desk, __later, __tells) = (::std::rc::Rc::clone(&__desk), ::std::rc::Rc::clone(&__later), $p.pick.take());
            ::std::rc::Rc::new(move |__one| {
                let __old = __last.get();
                let (__new, __caret) = __mind.with(|__mind| __desk.put_in(&__old, __mind, &__one));
                if !__desk.fits(&__old, &__new) {
                    return __mind.update(|__mind| __mind.says = ::core::option::Option::Some("There is no room left for that".into()));
                }
                __later(__new, ::core::option::Option::Some(__caret));
                if let ::core::option::Option::Some(__tells) = &__tells {
                    __tells(__one);
                }
            })
        };
        let __change: ::std::rc::Rc<dyn Fn(::std::string::String)> = {
            let __later = ::std::rc::Rc::clone(&__later);
            ::std::rc::Rc::new(move |__new| {
                let __caret = __new.len();
                __later(__new, ::core::option::Option::Some(__caret));
            })
        };
        let __finish: ::std::rc::Rc<dyn Fn(::core::result::Result<::std::string::String, ::std::string::String>, $crate::kit::area::Aim, bool)> = {
            let (__desk, __later, __write) = (::std::rc::Rc::clone(&__desk), ::std::rc::Rc::clone(&__later), ::std::rc::Rc::clone(&__write));
            ::std::rc::Rc::new(move |__made, __aim, __here| {
                let __old = __last.get();
                let __made = __made.and_then(|__new| if __desk.fits(&__old, &__new) { ::core::result::Result::Ok(__new) } else { ::core::result::Result::Err("There is no room left for that".into()) });
                match __made {
                    ::core::result::Result::Ok(__new) => {
                        let __caret = $crate::kit::area::landing(&__old, &__new, __aim);
                        if __here { __write(__new, __caret, false) } else { __later(__new, __caret) }
                    }
                    ::core::result::Result::Err(__words) => __mind.update(|__mind| __mind.says = ::core::option::Option::Some(__words)),
                }
            })
        };
        let __run: ::std::rc::Rc<dyn Fn(&'static str)> = {
            let (__desk, __finish) = (::std::rc::Rc::clone(&__desk), ::std::rc::Rc::clone(&__finish));
            ::std::rc::Rc::new(move |__name| {
                let __old = __last.get();
                let __aim = __mind.with(|__mind| $crate::kit::area::aim(&__old, __mind));
                __finish($crate::kit::area::work(__name, &__old, __aim, __desk.tab()), __aim, false);
            })
        };
        let __join: ::std::rc::Rc<dyn Fn()> = {
            let __finish = ::std::rc::Rc::clone(&__finish);
            ::std::rc::Rc::new(move || {
                let __old = __last.get();
                let (__aim, __address) = __mind.with(|__mind| ($crate::kit::area::aim(&__old, __mind), __mind.address.clone()));
                let __made = $crate::kit::area::linked(&__old, __aim, &__address);
                if __made.is_ok() {
                    __mind.update(|__mind| {
                        __mind.linking = false;
                        __mind.address.clear();
                    });
                }
                __finish(__made, __aim, false);
            })
        };
        let __turn: ::std::rc::Rc<dyn Fn(bool)> = {
            let (__show, __id) = (::std::rc::Rc::clone(&__show), __id.clone());
            ::std::rc::Rc::new(move |__back| {
                let __old = __last.get();
                let mut __mine = __mind.get();
                let __new = if __back { __mine.undo(&__old) } else { __mine.redo(&__old) };
                if let ::core::option::Option::Some(__new) = __new {
                    let __caret = __mine.caret.and_then(|__at| $crate::kit::area::landing(&__old, &__new, $crate::kit::area::Aim::At(__at, __at)));
                    __mine.lands(__caret, false);
                    __mind.set(__mine);
                    page::focus(&__id);
                    let __show = ::std::rc::Rc::clone(&__show);
                    timer::after(30, move || __show(__new));
                }
            })
        };
        let (__haptic, __sound, __empties) = ($p.look.has("haptic"), $p.look.has("sound"), $p.look.has("empties"));
        let __go: ::std::rc::Rc<dyn Fn()> = {
            let (__show, __enter, __id, __desk) = (::std::rc::Rc::clone(&__show), $p.enter.take(), __id.clone(), ::std::rc::Rc::clone(&__desk));
            ::std::rc::Rc::new(move || {
                let __words = __last.get();
                if __busy || __frozen || __words.trim().is_empty() && __enter.is_none() {
                    return;
                }
                let __problem = __words.trim().is_empty() || __desk.problem(&__words).is_some();
                __mind.update(|__mind| {
                    __mind.touched = !__words.trim().is_empty() || __required;
                    __mind.open = false;
                    __mind.shakes += u32::from(__problem);
                });
                if __haptic {
                    vibrate::pulse(if __problem { 40 } else { 12 });
                }
                if __sound {
                    audio::play(&audio::Tone { frequency: if __problem { 220.0 } else { 660.0 }, milliseconds: 60, volume: 0.08, ..::core::default::Default::default() });
                }
                page::focus(&__id);
                if __problem {
                    return;
                }
                if let ::core::option::Option::Some(__enter) = &__enter {
                    __enter(__words);
                }
                if __empties {
                    __show(::std::string::String::new());
                    __mind.update(|__mind| *__mind = $crate::kit::area::Mind { glides: __mind.glides, by: __mind.by, view: __mind.view, offline: __mind.offline, ..::core::default::Default::default() });
                }
            })
        };
        let __view = __now.view.unwrap_or($p.first_view());
        let __place = $p.name_place();
        let __area = {
            let (__plan, __writing, __picking, __going, __running) = (::std::rc::Rc::clone(&__desk), ::std::rc::Rc::clone(&__write), ::std::rc::Rc::clone(&__pick), ::std::rc::Rc::clone(&__go), ::std::rc::Rc::clone(&__finish));
            let __back = ::std::rc::Rc::clone(&__turn);
            let (__typing, __types) = (::std::rc::Rc::clone(&__desk), ::std::rc::Rc::clone(&__write));
            let (__first, __rest, __sends, __marks) = (__offers.first().map(|__one| __one.value.clone()), __ghost.clone(), $p.sends(), !$p.tool_names().is_empty());
            let (__option, __open) = (::std::format!("{__list_id}-0"), !__offers.is_empty());
            let __faint = $p.placeholder.clone().unwrap_or_else(|| " ".into());
            $crate::__join!(textarea![
                value: $crate::kit::area::waking(&__text, __wake.get()), class: $p.input_classes(), id: __id.clone(), "rows": $p.lines().to_string(), name: $p.name.take(), placeholder: __faint,
                required: __required, disabled: __off, readonly: __still, autofocus: $p.look.has("autofocus"), "maxlength": $p.long_attr(), "enterkeyhint": __sends.then_some("send"), "spellcheck": $p.look.has("code").then_some("false"),
                "autocapitalize": $p.look.has("code").then_some("off"),
                aria-invalid: __bad.then_some("true"), aria-describedby: __hint_id.clone(), aria-busy: __busy.then_some("true"),
                aria-label: if __label.is_none() { $p.placeholder.clone().or_else(|| $p.placeholders.as_ref().and_then(|__all| __all.get(0).map(::std::string::ToString::to_string))) } else { ::core::option::Option::None },
                role: __lists.then_some("combobox"), aria-multiline: __lists.then_some("true"), aria-autocomplete: __lists.then_some("list"), aria-expanded: __lists.then(|| __open.to_string()), aria-controls: __open.then(|| __list_id.clone()), aria-activedescendant: __open.then(|| __option.clone()),
                oninput: move |__e: Event| {
                    let __eats = __swallow.get() && __e.value.contains('\n');
                    __swallow.set(false);
                    if __eats {
                        let __kept = __raw.get();
                        __raw.set(__e.value);
                        timer::after(0, move || __raw.set(__kept));
                        return;
                    }
                    let __old = __last.get();
                    if let ::core::option::Option::Some((__new, __caret)) = __typing.enters(&__old, &__e.value).filter(|(__new, _)| !__composing.get() && __typing.fits(&__old, __new)) {
                        return __types(__new, ::core::option::Option::Some(__caret), true);
                    }
                    let __caret = $crate::kit::area::change(&__old, &__e.value).end;
                    __types(__e.value, ::core::option::Option::Some(__caret), true);
                },
                onselect: move |_| {
                    let __words = page::selection();
                    if !__words.is_empty() {
                        __mind.update(|__mind| {
                            __mind.strays();
                            __mind.picked = __words;
                        });
                    }
                },
                onpointerdown: move |_| {
                    __clicked.set(true);
                    __mind.update(|__mind| __mind.strays());
                },
                oncompositionstart: move |_| __composing.set(true),
                oncompositionend: move |_| __composing.set(false),
                onblur: move |_| {
                    timer::after(180, move || if !__holding.get() {
                        __mind.update(|__mind| __mind.open = false);
                    });
                    __mind.update(|__mind| __mind.touched |= __mind.typed);
                },
                onkeydown: move |__e: Event| {
                    let __command = __e.ctrl || __e.meta;
                    let __old = __last.get();
                    match __e.key.as_str() {
                        "Enter" if __composing.get() => {}
                        "Enter" if __open && !__command && !__e.shift => if let ::core::option::Option::Some(__one) = __first.clone() {
                            __swallow.set(true);
                            timer::after(40, move || __swallow.set(false));
                            __picking(__one, true);
                        },
                        "Enter" if __command || (__sends && !__e.shift) => {
                            __swallow.set(true);
                            timer::after(40, move || __swallow.set(false));
                            __going();
                        }
                        "ArrowDown" if __open => {
                            __holding.set(true);
                            page::focus(&__option);
                        }
                        "Escape" if __open => __mind.update(|__mind| __mind.open = false),
                        "ArrowRight" | "End" if __rest.is_some() && !__e.shift => {
                            let __new = ::std::format!("{__old}{}", __rest.as_deref().unwrap_or_default());
                            let __caret = __new.len();
                            if __plan.fits(&__old, &__new) {
                                __writing(__new, ::core::option::Option::Some(__caret), false);
                            }
                        }
                        "b" | "B" | "i" | "I" if __command && __marks && !__frozen => {
                            let __aim = __mind.with(|__mind| $crate::kit::area::aim(&__old, __mind));
                            let __name = if __e.key.eq_ignore_ascii_case("b") { "bold" } else { "italic" };
                            __running($crate::kit::area::work(__name, &__old, __aim, __plan.tab()), __aim, true);
                        }
                        "z" | "Z" if __command && !__frozen && __mind.with(|__mind| __mind.own) => __back(!__e.shift),
                        __key if $crate::kit::area::moves(__key) && !__e.shift => __mind.update(|__mind| {
                            let __step = if __command || __e.alt || !__mind.picked.is_empty() { ::core::option::Option::None } else { ::core::option::Option::Some(__key).filter(|__key| ::core::matches!(*__key, "ArrowLeft" | "ArrowRight")).and_then(|__key| $crate::kit::area::stepped(&__old, __mind.caret, __key)) };
                            __mind.strays();
                            __mind.caret = __step;
                            __mind.lost = __step.is_none();
                        }),
                        _ => {}
                    }
                },
            ]; $($a)*)
        };
        let (__buttons, __strip, __paper) = $crate::__ta_shown!($k $p __id __view __frozen __mind __now __text __run __join);
        let __menus = $crate::__ta_menus!($m $p __id __frozen __insert __change __text);
        $crate::__ta_draw!($p __uid __id __text __now __mind __drag __view __place __area __buttons __strip __paper __menus __desk __offers __ghost __says __tone __bad __ticked __hint_id __list_id __label __required __frozen __off __busy __sheet __pick __insert __change __turn __go __later __holding __hearing __copier __capped __last)
    }) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ta_draw {
    ($p:ident $uid:ident $id:ident $text:ident $now:ident $mind:ident $drag:ident $view:ident $place:ident $area:ident $buttons:ident $strip:ident $paper:ident $menus:ident $desk:ident $offers:ident $ghost:ident $says:ident $tone:ident $bad:ident $ticked:ident $hint_id:ident $list_id:ident $label:ident $required:ident $frozen:ident $off:ident $busy:ident $sheet:ident $pick:ident $insert:ident $change:ident $turn:ident $go:ident $later:ident $holding:ident $hearing:ident $copier:ident $capped:ident $last:ident) => {{
        let __tool = |__name: &'static str, __icon: ::std::string::String, __stop: bool, __run: ::std::rc::Rc<dyn Fn()>| -> Node {
            button![class: $crate::kit::area::TOOL, "type": "button", aria-label: __name, "title": __name, disabled: __stop, onclick: move |_| __run(), markup(__icon)]
        };
        let __empty = $text.is_empty();
        let __chat = $p.look.has("chat");
        let __tint = $p.tint();
        let mut __tools: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        if $p.look.has("undo") {
            for (__name, __icon, __stop, __back) in [("Undo", $crate::icons::undo_2().to_string(), $now.back.is_empty(), true), ("Redo", $crate::icons::redo_2().to_string(), $now.front.is_empty(), false)] {
                let __turn = ::std::rc::Rc::clone(&$turn);
                __tools.push(__tool(__name, __icon, __stop || $frozen, ::std::rc::Rc::new(move || __turn(__back))));
            }
        }
        if $p.look.has("paste") {
            let (__insert, __stop) = (::std::rc::Rc::clone(&$insert), $frozen);
            __tools.push(__tool("Paste", $crate::icons::clipboard().to_string(), __stop, ::std::rc::Rc::new(move || {
                let __insert = ::std::rc::Rc::clone(&__insert);
                clipboard::read(move |__read| if let ::core::result::Result::Ok(__read) = __read { __insert(__read) });
            })));
        }
        if $p.look.has("copy") {
            let __done = $copier.copied();
            __tools.push(__tool(if __done { "Copied" } else { "Copy" }, if __done { $crate::icons::check().to_string() } else { $crate::icons::copy().to_string() }, __empty, ::std::rc::Rc::new(move || $copier.copy(&$last.get()))));
        }
        if $p.look.has("clear") {
            let __change = ::std::rc::Rc::clone(&$change);
            __tools.push(__tool("Clear", $crate::icons::eraser().to_string(), __empty || $frozen, ::std::rc::Rc::new(move || __change(::std::string::String::new()))));
        }
        let __full = $p.look.has("fullscreen").then(|| {
            let __box = ::std::format!("{}-box", $id);
            let (__more, __less) = ($id.clone(), $id.clone());
            [
                button![class: $crate::kit::cx(&["ot-ta-more", $crate::kit::area::TOOL]), "type": "button", "popovertarget": __box.clone(), "title": "Write on the full screen", aria-label: "Write on the full screen", onclick: move |_| {
                    let __id = __more.clone();
                    timer::after(60, move || page::focus(&__id));
                }, markup($crate::icons::maximize().to_string())],
                button![class: $crate::kit::cx(&["ot-ta-less", $crate::kit::area::TOOL]), "type": "button", "popovertarget": __box, "popovertargetaction": "hide", "title": "Leave the full screen", aria-label: "Leave the full screen", onclick: move |_| {
                    let __id = __less.clone();
                    timer::after(60, move || page::focus(&__id));
                }, markup($crate::icons::minimize().to_string())],
            ].into_iter().collect::<::std::vec::Vec<Node>>()
        });
        let __voice = $p.look.has("voice").then(|| {
            let (__write, __language) = (::std::rc::Rc::clone(&$change), $p.language.take().unwrap_or_default());
            button![
                class: $crate::kit::cx(&[$crate::kit::area::TOOL, if $now.hears { "text-red-600 dark:text-red-400" } else { "" }]), "type": "button", aria-label: "Speak instead of typing", "title": "Speak instead of typing", aria-pressed: $now.hears.to_string(), disabled: $frozen,
                onclick: move |_| {
                    let __stop = move || {
                        if let ::core::option::Option::Some(__end) = $hearing.get() {
                            __end();
                        }
                        $hearing.set(::core::option::Option::None);
                        $mind.update(|__mind| __mind.hears = false);
                    };
                    if $hearing.get().is_some() {
                        return __stop();
                    }
                    let (__write, __base) = (::std::rc::Rc::clone(&__write), $last.get());
                    $mind.update(|__mind| __mind.hears = true);
                    let __watch = speech::listen(&__language, move |__heard| match __heard {
                        ::core::result::Result::Ok(__said) => {
                            __write(::std::format!("{__base} {}", __said.text.trim()).trim_start().to_string());
                            if __said.finished {
                                __stop();
                            }
                        }
                        ::core::result::Result::Err(_) => {
                            __stop();
                            $mind.update(|__mind| __mind.says = ::core::option::Option::Some("The microphone is not available here".into()));
                        }
                    });
                    $hearing.set(::core::option::Option::Some(::std::rc::Rc::new(move || __watch.stop())));
                },
                if $now.hears { span![class: "ot-ta-hears", aria-hidden: "true", span![], span![], span![]] } else { markup($crate::icons::mic().to_string()) },
            ]
        });
        let __attach = $p.attach.take().map(|__attach| button![class: $crate::kit::area::TOOL, "type": "button", aria-label: "Attach a file", "title": "Attach a file", disabled: $frozen, onclick: move |_| __attach($last.get()), markup(if __chat || $p.look.has("prompt") { $crate::icons::plus().to_string() } else { $crate::icons::paperclip().to_string() })]);
        let __detach = $p.detach.take();
        let __files: ::std::vec::Vec<Node> = $p.files.take().unwrap_or_default().0.into_iter().map(|__one| {
            let (__level, __state) = $crate::kit::area::share(__one.hint.as_deref());
            let (__detach, __value, __title) = (__detach.clone(), __one.value.clone(), ::std::format!("Remove {}", __one.text));
            div![class: $crate::kit::area::FILE, data-state: (!__state.is_empty()).then_some(__state),
                span![class: $crate::kit::area::FILE_FACE, aria-hidden: "true", $crate::__vis!(__one.icon.unwrap_or_else(|| $crate::icons::file_text().into()))],
                span![class: "grid min-w-0 flex-1 leading-tight", span![class: "truncate text-xs font-medium", __one.text], __one.hint.map(|__hint| span![class: "truncate text-[0.7rem] tabular-nums text-stone-500 dark:text-stone-400", if __hint == "failed" { "Did not upload".to_string() } else { __hint }])],
                __detach.map(|__detach| button![class: $crate::kit::cx(&[$crate::kit::form::CHIP_X_CLASS, "ot-ta-shut"]), "type": "button", aria-label: __title, onclick: move |_| __detach(__value.clone()), markup($crate::icons::x().to_string())]),
                __level.filter(|__level| *__level < 100.0).map(|__level| span![class: $crate::kit::cx(&["ot-level bg-stone-900/10 dark:bg-white/15", __tint]), aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(__level))]),
            ]
        }).collect();
        let __halted = $id.clone();
        let __press: ::core::option::Option<Node> = match $p.stop.take().filter(|_| $busy) {
            ::core::option::Option::Some(__stop) => ::core::option::Option::Some(button![class: $p.press_class(), "type": "button", aria-label: "Stop", onclick: move |_| {
                __stop($last.get());
                page::focus(&__halted);
            }, span![class: "ot-tool size-[0.8em] rounded-[3px] bg-current", aria-hidden: "true"]]),
            ::core::option::Option::None => ($p.button.is_some() || $p.button_icon.is_some() || $p.sends()).then(|| {
                let (__class, __go, __words) = ($p.press_class(), ::std::rc::Rc::clone(&$go), $p.button.take());
                let __icon = $p.button_icon.take().or_else(|| __words.is_none().then(|| $crate::icons::arrow_up().into()));
                button![
                    class: __class, "type": "button", aria-label: __words.is_none().then_some("Send"), aria-disabled: ($busy || $frozen).then_some("true"), data-idle: $text.trim().is_empty().to_string(), onclick: move |_| __go(),
                    if $busy { ::core::option::Option::Some(span![class: $crate::kit::button::SPINNER, aria-hidden: "true"]) } else { $crate::__icon!(__icon, "inline-flex") },
                    __words,
                ]
            }),
        };
        let __status = $p.status.take().filter(|_| !$now.offline).or_else(|| $now.offline.then(|| "offline".into())).or_else(|| $now.draft.map(::std::string::ToString::to_string)).map(|__name| {
            let (__icon, __words) = $crate::kit::area::status(&__name);
            span![class: $crate::kit::cx(&[$crate::kit::entry::STATUS, "px-1.5"]), data-state: __name.clone(), role: "status",
                if __name == "saving" { span![class: $crate::kit::button::SPINNER, aria-hidden: "true"] } else { span![class: "ot-tick inline-flex", aria-hidden: "true", $crate::__icon!(__icon, "inline-flex")] },
                __words]
        });
        let __budget = $p.token_words(&$text).map(|(__words, __state)| span![class: $crate::kit::cx(&[$crate::kit::area::SMALL, "whitespace-nowrap px-1.5"]), data-state: __state, "title": "About this many tokens", __words, span![class: "sr-only", " tokens"]]);
        let __tabs = ($p.look.has("preview") || $p.view.is_some()).then(|| {
            let __all: ::std::vec::Vec<Node> = [("write", "Write"), ("preview", "Preview"), ("split", "Split")].into_iter().map(|(__name, __title)| button![
                class: $crate::kit::area::TAB, "type": "button", aria-pressed: ($view == __name).to_string(), onclick: move |_| $mind.update(|__mind| __mind.view = ::core::option::Option::Some(__name)), __title,
            ]).collect();
            div![class: $crate::kit::area::TABS, role: "group", aria-label: "View", __all]
        });
        let __floats = $p.toolbar_place() == "floating" && !$buttons.is_empty();
        let __low = $p.toolbar_place() == "bottom";
        let (__top_tools, __low_tools, __hover) = match (__floats, __low) {
            (true, _) => (::std::vec::Vec::new(), ::std::vec::Vec::new(), ::core::option::Option::Some($buttons)),
            (_, true) => (::std::vec::Vec::new(), $buttons, ::core::option::Option::None),
            _ => ($buttons, ::std::vec::Vec::new(), ::core::option::Option::None),
        };
        let __hover = __hover.map(|__buttons| {
            let __near = ::core::matches!($crate::kit::area::aim(&$text, &$now), $crate::kit::area::Aim::At(..)) && !$now.picked.is_empty();
            div![class: $crate::kit::area::HOVER, role: "toolbar", aria-label: "Formatting", data-on: (!$now.picked.is_empty() && !$frozen).to_string(), data-near: __near.to_string(), __buttons]
        });
        let __headed = !__top_tools.is_empty() || __tabs.is_some();
        let (__head_full, __foot_full) = if __headed { (__full, ::core::option::Option::None) } else { (::core::option::Option::None, __full) };
        let __head = __headed.then(|| div![class: $crate::kit::cx(&[&$p.head_class(), "flex-wrap"]),
            __tabs,
            (!__top_tools.is_empty()).then(|| div![class: "ot-ta-bar ot-ta-tools min-w-0 flex-[1_1_12rem]", role: "toolbar", aria-label: "Formatting", __top_tools]),
            span![class: "ot-ta-gap"],
            __head_full,
        ]);
        let __kids = ::std::mem::take(&mut $p.kids);
        let __waits = if __press.is_some() { ::core::option::Option::None } else { $crate::__wait!($p, "px-1.5") };
        let __lead: ::std::vec::Vec<Node> = __attach.into_iter().chain($menus).collect();
        let __tail: ::std::vec::Vec<Node> = __budget.into_iter().chain(__waits).chain(__status).chain(__tools).chain(__foot_full.into_iter().flatten()).chain(__voice).chain(__kids).chain(__press).collect();
        let __low_bar = (!__low_tools.is_empty()).then(|| div![class: "ot-ta-bar ot-ta-tools min-w-0 flex-[0_1_auto]", role: "toolbar", aria-label: "Formatting", __low_tools]);
        let __has_foot = !__chat && (!__lead.is_empty() || !__tail.is_empty() || __low_bar.is_some());
        let (__chat_lead, __chat_tail, __foot): (::core::option::Option<Node>, ::core::option::Option<Node>, ::core::option::Option<Node>) = if __chat {
            (
                (!__lead.is_empty()).then(|| div![class: $p.chat_class(), __lead]),
                (!__tail.is_empty() || __low_bar.is_some()).then(|| div![class: $p.chat_class(), __low_bar, __tail]),
                ::core::option::Option::None,
            )
        } else {
            (::core::option::Option::None, ::core::option::Option::None, __has_foot.then(|| {
                let __bar = div![class: $crate::kit::cx(&[&$p.foot_class(), "flex-wrap"]), __lead, __low_bar, (!__tail.is_empty()).then(|| div![class: "ot-ta-bar ml-auto max-w-full flex-wrap justify-end", __tail])];
                if $p.look.has("expand") { div![class: "ot-ta-later", div![__bar]] } else { __bar }
            }))
        };
        let __reply = $p.reply_to.take().filter(|__words| !__words.is_empty()).map(|__words| {
            let __unreply = $p.unreply.take();
            div![class: $crate::kit::cx(&[$crate::kit::area::REPLY, __tint]), span![class: "inline-flex shrink-0 [&_svg]:size-3.5", aria-hidden: "true", markup($crate::icons::reply().to_string())],
                span![class: "min-w-0 flex-1 truncate text-stone-700 dark:text-stone-200", span![class: "sr-only", "Replying to "], __words],
                __unreply.map(|__unreply| button![class: $crate::kit::cx(&[$crate::kit::form::CHIP_X_CLASS, "ot-ta-shut"]), "type": "button", aria-label: "Stop replying", onclick: move |_| __unreply($last.get()), markup($crate::icons::x().to_string())])]
        });
        let __thinking = $p.thinking.take().filter(|_| $busy).map(|__words| div![class: "ot-ta-strip flex items-center gap-2 px-4 pt-3 text-sm font-medium", role: "status", span![class: $crate::kit::cx(&["inline-flex [&_svg]:size-4", __tint]), aria-hidden: "true", markup($crate::icons::sparkles().to_string())], span![class: "ot-ta-shine", __words]]);
        let __mirror = {
            let __code = $p.look.has("code");
            let __lines: ::std::vec::Vec<Node> = $desk.lines(&$text, &$now).into_iter().map(|__line| {
                let __pieces: ::std::vec::Vec<Node> = __line.pieces.into_iter().map(|__piece| if __piece.mark.is_empty() { Node::from(__piece.text) } else { span![class: __piece.mark, __piece.text] }).collect();
                if __code { span![class: "ot-ta-line", data-on: __line.on.then_some("true"), __pieces] } else { Node::from(__pieces) }
            }).collect();
            div![class: $p.mirror_class(), aria-hidden: "true", __lines, $ghost.clone().map(|__rest| span![class: "ot-ta-faint dark:text-stone-400", __rest]), "\u{200b}"]
        };
        let __turning: ::core::option::Option<Node> = $p.placeholders.take().map(|__all| {
            let __lines: ::std::vec::Vec<Node> = __all.0.into_iter().map(|__one| span![__one]).collect();
            span![class: $p.turns_class(), aria-hidden: "true", __lines]
        });
        let __star = $required.then(|| span![class: "text-red-500", aria-hidden: "true", "*"]);
        let __corner = $p.corner.take().or_else(|| $p.look.has("optional").then(|| "Optional".into()));
        let __tip: ::core::option::Option<Node> = $p.tip.take().map(|__tip| button![
            class: "group/button relative inline-grid size-5 shrink-0 cursor-help place-items-center rounded-full text-stone-500 focus-visible:outline-2 dark:text-stone-400 [&_svg]:size-3.5", "type": "button", aria-label: __tip.clone(),
            markup($crate::icons::info().to_string()), span![class: $crate::kit::button::TIP, aria-hidden: "true", __tip],
        ]);
        let (__title, __inner): (::core::option::Option<Node>, ::core::option::Option<Node>) = match ($label, $place) {
            (::core::option::Option::Some(__label), ::core::option::Option::Some(__place)) => (::core::option::Option::None, ::core::option::Option::Some(label![class: $p.name_class(), "for": $id.clone(), data-name: __place, __label, __star])),
            (::core::option::Option::Some(__label), ::core::option::Option::None) => (
                ::core::option::Option::Some(div![class: if $p.look.has("hide_label") { "sr-only" } else { "flex min-w-0 items-center gap-1.5" }, label![class: $crate::kit::form::label_classes(&$p.look, $p.label_class.as_deref()), "for": $id.clone(), __label, __star], __tip, __corner.map(|__corner| span![class: $crate::kit::entry::ASIDE, __corner])]),
                ::core::option::Option::None,
            ),
            _ => (::core::option::Option::None, ::core::option::Option::None),
        };
        let __seek = $desk.seek(&$text, &$now);
        let __open = !$offers.is_empty();
        let __looking = $now.open && !__open && !__seek.is_empty() && $desk.waits(&$text, &$now);
        let mut __rows: ::std::vec::Vec<Node> = ::std::vec::Vec::new();
        let mut __group = ::core::option::Option::<::std::string::String>::None;
        let __total = $offers.len();
        for (__at, __one) in $offers.into_iter().enumerate() {
            if __one.group != __group {
                __group = __one.group.clone();
                __rows.extend(__group.clone().map(|__name| div![class: $crate::kit::entry::HEAD, role: "presentation", __name]));
            }
            let ([__before, __hit, __after], __pick, __value) = ($crate::kit::entry::lit(&__one.text, &__seek), ::std::rc::Rc::clone(&$pick), __one.value);
            let (__back, __list) = ($id.clone(), $list_id.clone());
            __rows.push(button![
                class: $crate::kit::cx(&[$crate::kit::entry::ROW, $crate::kit::area::ROW]), "type": "button", "tabindex": "-1", id: ::std::format!("{}-{__at}", $list_id), role: "option", aria-selected: (__at == 0).to_string(),
                onclick: move |_| __pick(__value.clone(), false),
                onkeydown: move |__e: Event| match __e.key.as_str() {
                    "ArrowDown" => page::focus(&::std::format!("{__list}-{}", (__at + 1) % __total)),
                    "ArrowUp" if __at == 0 => page::focus(&__back),
                    "ArrowUp" => page::focus(&::std::format!("{__list}-{}", __at - 1)),
                    "Escape" => {
                        $holding.set(false);
                        $mind.update(|__mind| __mind.open = false);
                        page::focus(&__back);
                    }
                    "Backspace" => page::focus(&__back),
                    __key if $crate::kit::form::one_letter(__key) && __key != " " => page::focus(&__back),
                    _ => {}
                },
                $crate::__icon!(__one.icon, $crate::kit::entry::FACE),
                span![class: "grid min-w-0 flex-1", span![class: "truncate", __before, b![__hit], __after], __one.hint.map(|__hint| span![class: "truncate text-xs text-stone-500 dark:text-stone-400", __hint])],
            ]);
        }
        let __list = if __open {
            ::core::option::Option::Some(div![class: $crate::kit::area::LIST, id: $list_id.clone(), role: "listbox", aria-label: "Suggestions", onpointerdown: move |_| $holding.set(true), __rows])
        } else {
            $p.empty.take().filter(|_| __looking).map(|__words| div![class: $crate::kit::area::LIST, p![class: $crate::kit::entry::NONE, role: "status", __words]])
        };
        let __tally = $p.tally(&$text);
        let __gauge = __tally.as_ref().filter(|_| $p.look.has("counter_bar") || $p.goal.is_some() && !$p.look.has("counter_ring")).map(|__tally| span![class: $p.gauge_class(__tally.state), data-state: __tally.state, aria-hidden: "true", $crate::__vis!($crate::kit::fx::fill(__tally.level))]);
        let __facts = $p.facts(&$text);
        let __near_end = __tally.as_ref().filter(|__tally| !__tally.state.is_empty()).map(|__tally| __tally.words.clone());
        let __counts = (__tally.is_some() || __facts.is_some()).then(|| div![class: "ml-auto flex min-w-0 max-w-full flex-wrap items-center justify-end gap-x-2.5 gap-y-0.5 text-right leading-5",
            __facts.map(|__facts| span![class: $crate::kit::area::SMALL, __facts]),
            __tally.map(|__tally| span![class: $crate::kit::cx(&[$crate::kit::area::SMALL, "inline-flex items-center gap-1.5 [&_svg]:size-4 [&_svg]:stroke-current [&_circle]:transition-all [&_circle]:duration-300"]), data-state: __tally.state, $p.look.has("counter_ring").then(|| span![class: "inline-flex", aria-hidden: "true", $crate::__vis!($crate::kit::fx::ring(__tally.level))]), __tally.words]),
            span![class: "sr-only", role: "status", __near_end],
        ]);
        let __message = $says.map(|(__tone, __words)| p![
            class: $crate::kit::cx(&["min-w-0", match __tone { "bad" => $crate::kit::field::ERROR, "good" => "text-xs font-medium leading-5 text-emerald-700 dark:text-emerald-400", "warn" => "text-xs font-medium leading-5 text-amber-700 dark:text-amber-400", _ => $crate::kit::field::MESSAGE }]),
            id: $hint_id.clone(), role: match __tone { "bad" => ::core::option::Option::Some("alert"), "good" | "warn" => ::core::option::Option::Some("status"), _ => ::core::option::Option::None },
            span![class: "ot-say inline-block", data-tone: __tone, __words],
        ]);
        let __checks = $p.look.has("checklist").then(|| {
            let __lines: ::std::vec::Vec<Node> = $desk.list(&$text).into_iter().map(|(__ok, __words)| li![
                class: "flex items-center gap-2 transition-colors duration-300 data-[ok=true]:text-emerald-700 dark:data-[ok=true]:text-emerald-400 [&_svg]:size-3.5", data-ok: __ok.to_string(),
                span![class: "grid size-4 shrink-0 place-items-center", aria-hidden: "true", if __ok { span![class: "ot-tick inline-flex", markup($crate::icons::check().to_string())] } else { span![class: "size-1.5 rounded-full bg-current opacity-50"] }],
                __words, __ok.then(|| span![class: "sr-only", " (done)"]),
            ]).collect();
            ul![class: "m-0 grid list-none gap-1 p-0 text-xs text-stone-600 dark:text-stone-400 sm:grid-cols-2", __lines]
        });
        let __ideas = $p.ideas.take().map(|__all| {
            let __chips: ::std::vec::Vec<Node> = __all.0.into_iter().map(|__one| {
                let (__later, __words) = (::std::rc::Rc::clone(&$later), __one.hint.clone().unwrap_or_else(|| __one.value.clone()));
                button![class: $crate::kit::area::IDEA, "type": "button", disabled: $frozen, onclick: move |_| {
                    let __old = $last.get();
                    let __new = if __old.trim().is_empty() { __words.clone() } else { ::std::format!("{} {__words}", __old.trim_end()) };
                    let __end = __new.len();
                    __later(__new, ::core::option::Option::Some(__end));
                }, $crate::__icon!(__one.icon, "inline-flex"), span![class: "truncate", __one.text]]
            }).collect();
            div![class: "ot-ta-chips flex min-w-0 flex-wrap gap-2 pt-1", role: "group", aria-label: "Ideas", __chips]
        });
        let __picture = $p.picture.take().map(|__src| img![class: $crate::kit::cx(&[$crate::kit::area::FACE, "ml-3 mt-1.5"]), src: __src, alt: ""]);
        div![class: $p.wrap_class(), "data-ta": $uid.clone(), data-open: $p.look.has("expand").then_some("late"),
            __title,
            div![
                class: $p.room_class(), id: ::std::format!("{}-box", $id), "popover": $p.look.has("fullscreen").then_some("auto"), data-entry: $p.marks(),
                data-state: if $ticked { ::core::option::Option::Some("good") } else { $tone.filter(|__tone| ::core::matches!(*__tone, "good" | "warn")) }, data-shake: $now.shake_name(),
                tag!("style", $sheet), tag!("style", $p.numbers(&$uid, $drag.get(), $now.by)), $crate::__bits!($p.layers()),
                __head,
                $strip,
                __reply,
                __thinking,
                (!__files.is_empty()).then(|| div![class: "ot-ta-strip flex min-w-0 gap-2 overflow-x-auto px-3 pt-3 [scrollbar-width:none]", role: "group", aria-label: "Files", __files]),
                div![class: "ot-ta-main relative flex w-full min-w-0 items-stretch rounded-[inherit]", data-view: $view, data-turned: $now.view.is_some().then_some("true"),
                    __chat_lead,
                    __picture,
                    div![class: $p.well_class(),
                        __turning,
                        div![class: "ot-ta-glide", div![class: $p.view_class(), data-size: $p.size_name(), data-glide: $now.glide_name(), onscroll: move |__e: Event| $capped.set(__e.scroll_top > 0.0), div![class: "ot-ta-page", data-sheet: $p.sheet_name(), __mirror, $area]]],
                        __inner,
                    ],
                    $paper,
                    $ticked.then(|| span![class: "ot-tick pointer-events-none absolute right-3 top-3 inline-flex text-emerald-600 dark:text-emerald-400 [&_svg]:size-5", aria-hidden: "true", markup($crate::icons::check().to_string())]),
                    __chat_tail,
                ],
                __foot,
                __hover,
                __list,
                $crate::__ta_grip!($p $drag),
                span![hidden: true, aria-hidden: "true", span![class: $p.samples()]],
            ],
            (__message.is_some() || __counts.is_some()).then(|| div![class: $crate::kit::cx(&["ot-ta-notes flex items-start gap-x-3", if $bad { "ot-notes" } else { "" }]), __message, __counts]),
            __gauge,
            __checks,
            __ideas,
        ]
    }};
}
