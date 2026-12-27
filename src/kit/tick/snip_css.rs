use super::badge_css::layered;
use crate::kit::ink::INK;
use crate::kit::many_css::hex;

pub const LONG: usize = 96;
const TYPED: usize = 38;

const CORE: &str = r#".ot-sn{--sn-h:#f97316;--sn-deep:color-mix(in oklab,var(--sn-h) 62%,var(--sn-mix));--sn-line:color-mix(in oklab,currentColor 11%,transparent);--sn-wash:color-mix(in oklab,currentColor 7%,transparent);--sn-dim:color-mix(in oklab,currentColor 68%,transparent);--sn-spring:linear(0,.34 8%,.86 19%,1.05 29%,1.07 36%,1.015 52%,.995 68%,1);position:relative;text-align:start}.ot-sn code{display:block;font:inherit}.ot-sn pre>code{width:max-content;min-width:100%}.ot-sn .whitespace-pre-wrap>code{width:auto}.ot-sn-p{color:var(--sn-deep)}.ot-sn-i{display:inline-grid;flex:none;place-items:center}.ot-sn-i svg{width:1.15em;height:1.15em}
"#;
const COPY: &str = r#".ot-sn-copy{position:relative;z-index:1;display:inline-grid;flex:none;grid-auto-flow:column;place-content:center;align-items:center;min-width:2rem;height:2rem;border-radius:.5rem;color:inherit;cursor:pointer;-webkit-tap-highlight-color:transparent}.ot-sn-copy>.ot-sn-rest,.ot-sn-copy>.ot-sn-ok{grid-area:1/1;font-size:.875rem}.ot-sn-copy>.ot-sn-rest{color:var(--sn-dim)}.ot-sn-copy:hover:not(:disabled){background:var(--sn-wash)}.ot-sn-copy:hover>.ot-sn-rest{color:inherit}.ot-sn-copy:disabled{cursor:not-allowed}.ot-sn-ok{display:inline-grid;place-items:center;color:var(--sn-good);opacity:0;scale:.5}.ot-sn-ok svg{width:1.25em;height:1.25em}.ot-sn-ok path{stroke-dasharray:22;stroke-dashoffset:22}[data-on=true]>.ot-sn-ok{opacity:1;scale:1}[data-on=true]>.ot-sn-ok path{stroke-dashoffset:0}[data-on=true]>.ot-sn-rest{opacity:0;scale:.5}.ot-sn-copy[data-lost]>.ot-sn-rest{color:#ef4444}
@media(prefers-reduced-motion:no-preference){.ot-sn-copy{transition:background-color .15s}.ot-sn-copy:active>.ot-sn-rest{scale:.78}.ot-sn-rest,.ot-sn-ok{transition:opacity .18s,scale .4s var(--sn-spring),color .15s}[data-on=true]>.ot-sn-ok path{transition:stroke-dashoffset .38s .06s cubic-bezier(.6,0,.2,1)}:is(.ot-sn,.ot-sn-step-code,.ot-sn-group)[data-on=true] code,.ot-sn-group[data-on=true]>.ot-sn-lines{background:linear-gradient(100deg,transparent,color-mix(in oklab,var(--sn-good) 26%,transparent),transparent) no-repeat 0 0/45% 100%;animation:ot-sn-sweep .75s cubic-bezier(.3,.5,.3,1) both}.ot-sn-steps code{animation:none;background:none}@keyframes ot-sn-sweep{from{background-position:-90% 0}to{background-position:190% 0}}}
@media(forced-colors:active){.ot-sn{border:1px solid CanvasText}.ot-sn :is(.ot-sn-slot,.ot-sn-knob){outline:1px solid CanvasText}.ot-sn-slot:focus-within{outline:3px solid Highlight}[aria-checked=true]>.ot-sn-knob{forced-color-adjust:none;background:Highlight}}@media print{.ot-sn :is(.ot-sn-copy,.ot-sn-tools,.ot-sn-run){display:none}}
"#;
const FADE: &str = r#"@property --sn-l{syntax:"<length>";inherits:false;initial-value:0px}@property --sn-r{syntax:"<length>";inherits:false;initial-value:0px}@supports(animation-timeline:scroll()){.ot-sn pre.ot-sn-edge{mask-image:linear-gradient(90deg,transparent,#000 var(--sn-l),#000 calc(100% - var(--sn-r)),transparent);animation:ot-sn-edge linear both;animation-timeline:scroll(self inline)}@keyframes ot-sn-edge{0%{--sn-l:0px;--sn-r:2.5rem}12%{--sn-l:1.5rem;--sn-r:2.5rem}88%{--sn-l:1.5rem;--sn-r:2.5rem}100%{--sn-l:1.5rem;--sn-r:0px}}}
"#;
const MOVE: &str = r#"@media(prefers-reduced-motion:no-preference){[data-way=next]>.ot-sn-now{animation:ot-sn-now .34s cubic-bezier(.2,.8,.2,1)}[data-way=prev]>.ot-sn-now{animation:ot-sn-was .34s cubic-bezier(.2,.8,.2,1)}@keyframes ot-sn-now{from{opacity:0;translate:.9rem 0;filter:blur(3px)}}@keyframes ot-sn-was{from{opacity:0;translate:-.9rem 0;filter:blur(3px)}}}
"#;
const NOTES: &str = r#".ot-sn-line[data-sort=result]{color:var(--sn-dim)}.ot-sn-void{visibility:hidden}
"#;
const WHO: &str = r#".ot-sn-who{color:var(--ik-y);font-weight:600}.ot-sn-dir{color:var(--ik-n);font-weight:600}.ot-sn-git{color:var(--ik-w)}.ot-sn-git::before{content:"on ";color:var(--sn-dim)}@container ot-sn (width<26rem){.ot-sn-who,.ot-sn-git{display:none}}
"#;
const LEAD: &str = r#".ot-sn>[data-lead],.ot-sn-body>[data-lead]{color:var(--sn-deep);font-size:1.05em}.ot-sn-swatch{flex:none;width:1.75em;height:1.75em;overflow:hidden;border-radius:.5em;box-shadow:0 0 0 1px var(--sn-line),inset 0 1px 0 rgb(255 255 255/.3)}.ot-sn-swatch svg{display:block;width:100%;height:100%}
"#;
const TOOLS: &str = r#".ot-sn-tools{display:inline-flex;flex:none;align-items:center;gap:.15rem;margin-inline-start:auto}.ot-sn-tool{position:relative;z-index:1;display:inline-grid;flex:none;place-items:center;width:2rem;height:2rem;border-radius:.5rem;color:var(--sn-dim);font-size:.875rem;cursor:pointer;-webkit-tap-highlight-color:transparent}.ot-sn-tool:hover:not(:disabled){background:var(--sn-wash);color:inherit}.ot-sn-tool:disabled{cursor:default}.ot-sn-run{color:var(--sn-good)}.ot-sn-run:hover:not(:disabled){color:var(--sn-good);background:color-mix(in oklab,var(--sn-good) 15%,transparent)}.ot-sn-spin svg{width:1.15em;height:1.15em}@media(width<30rem){.ot-sn-tool[href^="mailto:"]{display:none}}
@media(prefers-reduced-motion:no-preference){.ot-sn-tool{transition:background-color .15s,color .15s,scale .3s var(--sn-spring)}.ot-sn-tool:active{scale:.88}.ot-sn-spin svg{animation:ot-sn-spin .9s linear infinite}@keyframes ot-sn-spin{to{rotate:1turn}}}
"#;
const EYE: &str = r#".ot-sn-eye input{position:absolute;inset:0;margin:0;opacity:0;cursor:pointer}.ot-sn-eye:has(:focus-visible){outline:2px solid var(--sn-h);outline-offset:2px}.ot-sn-eye>.ot-sn-i:last-child,.ot-sn-eye:has(:checked)>.ot-sn-i:not(:last-child){display:none}.ot-sn-eye:has(:checked)>.ot-sn-i:last-child{display:inline-grid;color:var(--sn-deep)}.ot-sn:has(.ot-sn-eye :checked) :is(.ot-sn-dots,.ot-sn-hid){display:none}.ot-sn:has(.ot-sn-eye :checked) .ot-sn-bare{display:inline}
"#;
const SECRET: &str = r#".ot-sn-dots{color:var(--sn-dim);letter-spacing:.06em;user-select:none}.ot-sn-bare{display:none;color:var(--ik-s)}@media(prefers-reduced-motion:no-preference){.ot-sn-bare{animation:ot-sn-clear .35s ease-out}@keyframes ot-sn-clear{from{opacity:0;filter:blur(6px)}}}
"#;
const CUT: &str = r#".ot-sn-gap{margin-inline:.1em;color:var(--sn-dim)}
"#;
const BADGE: &str = r#".ot-sn-badge{position:relative;flex:none;padding:.15em .6em;border-radius:99px;background:color-mix(in oklab,var(--sn-h) 16%,transparent);color:var(--sn-deep);font-size:.7rem;font-weight:600;line-height:1.5}
"#;
const DOC: &str = r#".ot-sn-doc{position:relative;z-index:1;display:inline-flex;flex:none;align-items:center;gap:.2em;padding:.35em .5em;border-radius:.5em;color:var(--sn-dim);font-size:.75rem;font-weight:550;text-decoration:none}.ot-sn-doc:hover{color:inherit}@media(prefers-reduced-motion:no-preference){.ot-sn-doc>.ot-sn-i{transition:translate .3s var(--sn-spring)}.ot-sn-doc:hover>.ot-sn-i{translate:.12em -.12em}}
"#;
const SWAP: &str = r#".ot-sn-swap{display:inline-grid;overflow:clip;overflow-clip-margin:2px;text-align:center}.ot-sn-swap>*{grid-area:1/1}.ot-sn-swap>:last-child{opacity:0;translate:0 70%}[data-on=true]>.ot-sn-swap>:first-child{opacity:0;translate:0 -70%}[data-on=true]>.ot-sn-swap>:last-child{opacity:1;translate:0 0}.ot-sn-copy[data-words]{column-gap:.45em;padding-inline:.65em .8em;border:1px solid var(--sn-line);font:600 .75rem/1 ui-sans-serif,system-ui,sans-serif}
@media(prefers-reduced-motion:no-preference){.ot-sn-swap>*{transition:opacity .2s,translate .42s var(--sn-spring)}}
"#;
const BURST: &str = r#".ot-sn-burst{position:absolute;inset:50% auto auto 50%;width:4px;height:4px;margin:-2px;border-radius:50%;opacity:0;pointer-events:none}@media(prefers-reduced-motion:no-preference){[data-on=true]>.ot-sn-burst{animation:ot-sn-burst .7s cubic-bezier(.1,.8,.3,1)}@keyframes ot-sn-burst{0%{opacity:1;box-shadow:0 0 var(--sn-good),0 0 #38bdf8,0 0 #f472b6,0 0 #fbbf24,0 0 var(--sn-good),0 0 #a78bfa,0 0 #38bdf8,0 0 #fb923c}60%{opacity:1}100%{opacity:0;box-shadow:0 -1.7rem var(--sn-good),1.2rem -1.2rem #38bdf8,1.7rem 0 #f472b6,1.2rem 1.2rem #fbbf24,0 1.7rem var(--sn-good),-1.2rem 1.2rem #a78bfa,-1.7rem 0 #38bdf8,-1.2rem -1.2rem #fb923c}}}
"#;
const TIP: &str = r#".ot-sn-tip{position:absolute;z-index:3;bottom:calc(100% + .45rem);left:50%;translate:-50% .3rem;padding:.35rem .6rem;border-radius:.5rem;background:#1c1917;color:#fff;box-shadow:0 0 0 1px rgb(255 255 255/.14),0 8px 20px -8px rgb(0 0 0/.5);font-size:.75rem;font-weight:550;line-height:1;white-space:nowrap;opacity:0;scale:.9;transform-origin:50% 100%;pointer-events:none}.ot-sn-tip::after{content:"";position:absolute;top:calc(100% - .2rem);left:50%;width:.45rem;height:.45rem;margin-left:-.225rem;rotate:45deg;border-radius:.1rem;background:inherit}[data-on=true]>.ot-sn-tip{opacity:1;scale:1;translate:-50% 0}@media(prefers-reduced-motion:no-preference){.ot-sn-tip{transition:opacity .15s,scale .35s var(--sn-spring),translate .35s var(--sn-spring)}}
"#;
const FAR: &str = r#".ot-sn-all{position:absolute;z-index:1;inset:0;border-radius:inherit;cursor:pointer;-webkit-tap-highlight-color:transparent}.ot-sn[data-far]:hover .ot-sn-copy>.ot-sn-rest{color:inherit}.ot-sn-all:hover{background:color-mix(in oklab,currentColor 4%,transparent)}.ot-sn-all:hover~.ot-sn-copy,.ot-sn-all:hover~.ot-sn-body>.ot-sn-copy{background:var(--sn-wash)}@media(prefers-reduced-motion:no-preference){.ot-sn-all{transition:background-color .2s}.ot-sn-all:active{background:color-mix(in oklab,currentColor 8%,transparent)}}
"#;
const WRAP: &str = r#".ot-sn-wrap{display:grid;grid-template-columns:minmax(0,1fr);gap:.5rem;width:100%;min-width:0}.ot-sn-head{display:grid;gap:.15rem}.ot-sn-foot{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:.25rem 1rem}.ot-sn-wrap>style{display:none}.ot-sn-wrap:has(>:is([data-lay=hero],[data-lay=button],[data-lay=ticket])){width:fit-content;max-width:100%}.ot-sn-wrap:has(>[data-lay=hero]){justify-items:center}.ot-sn-wrap:has(>[data-lay=inline]){display:inline-grid;width:auto;max-width:100%;vertical-align:baseline}
"#;
const SAYS: &str = r#".ot-sn-bad,.ot-sn-good{display:flex;flex-wrap:wrap;align-items:center;gap:.4em}.ot-sn-again{padding:.1em .4em;border-radius:.4em;font-weight:600;text-decoration:underline;text-underline-offset:.2em;cursor:pointer}@media(prefers-reduced-motion:no-preference){.ot-sn-bad,.ot-sn-good{animation:ot-sn-say .3s cubic-bezier(.2,.8,.2,1)}@keyframes ot-sn-say{from{opacity:0;translate:0 -.3rem}}}
"#;
const COUNT: &str = r#".ot-sn-count{display:inline-flex;align-items:center;gap:.4em;margin-inline-start:auto;font-variant-numeric:tabular-nums}.ot-sn-num{display:inline-block}@media(prefers-reduced-motion:no-preference){.ot-sn-num{animation:ot-sn-num .45s cubic-bezier(.2,1.4,.4,1)}@keyframes ot-sn-num{from{opacity:0;translate:0 .7em}}}
"#;
const WIDE: &str = r#".ot-sn[data-wide]{container:ot-sn/inline-size}.ot-sn-body{position:relative;display:flex;align-items:flex-start;gap:.75rem;min-width:0;padding:.4rem .5rem .4rem 1rem}.ot-sn-body>pre{line-height:1.75}.ot-sn-body>[data-lead]{height:2.25rem}
"#;
const TOP: &str = r#".ot-sn-top{display:flex;align-items:center;gap:.6rem;min-width:0;min-height:2.75rem;padding:.3rem .5rem .3rem 1rem;border-bottom:1px solid var(--sn-line)}.ot-sn-title{min-width:0;overflow:hidden;color:var(--sn-dim);font-size:.75rem;font-weight:550;text-overflow:ellipsis;white-space:nowrap}
"#;
const VERB: &str = r#".ot-sn-verb{flex:none;padding:.2em .55em;border-radius:.4em;background:color-mix(in oklab,var(--sn-v,#0ea5e9) 18%,transparent);color:color-mix(in oklab,var(--sn-v,#0ea5e9) 62%,var(--sn-mix));font-size:.68rem;font-weight:700;letter-spacing:.04em}.ot-sn-verb[data-verb=post]{--sn-v:#10b981}.ot-sn-verb[data-verb=put]{--sn-v:#f59e0b}.ot-sn-verb[data-verb=patch]{--sn-v:#8b5cf6}.ot-sn-verb[data-verb=delete]{--sn-v:#ef4444}
"#;
const LAMPS: &str = r#".ot-sn-lamps{display:inline-flex;flex:none;gap:.4rem;margin-inline-end:.2rem}.ot-sn-lamps i{width:.68rem;height:.68rem;border-radius:50%;background:#fb7185;box-shadow:inset 0 1px 0 rgb(255 255 255/.35)}.ot-sn-lamps i:nth-child(2){background:#fbbf24}.ot-sn-lamps i:nth-child(3){background:#34d399}
"#;
const TABS: &str = r#".ot-sn-top:has(>.ot-sn-tabs:first-child){padding-inline-start:.45rem}.ot-sn-tabs{position:relative;isolation:isolate;display:flex;flex:0 1 auto;gap:.1rem;min-width:0;overflow-x:auto;scrollbar-width:none;anchor-scope:--ot-sn-at}.ot-sn-tab{position:relative;display:inline-flex;flex:none;align-items:center;gap:.42em;padding:.45rem .7rem;border-radius:.55rem;color:var(--sn-dim);font-size:.8125rem;font-weight:550;line-height:1.25;white-space:nowrap;cursor:pointer;outline:0;-webkit-tap-highlight-color:transparent}.ot-sn-tab:hover{color:inherit}.ot-sn-tab[aria-selected=true]{color:inherit;anchor-name:--ot-sn-at}.ot-sn-tab[aria-selected=true]>.ot-sn-i{color:var(--sn-deep)}.ot-sn-tab:focus-visible{box-shadow:inset 0 0 0 2px var(--sn-h)}.ot-sn-mark{position:absolute;z-index:-1;border-radius:.55rem;background:color-mix(in oklab,currentColor 10%,transparent);box-shadow:inset 0 0 0 1px var(--sn-line),inset 0 1px 0 rgb(255 255 255/.08);pointer-events:none;position-anchor:--ot-sn-at;top:anchor(top);right:anchor(right);bottom:anchor(bottom);left:anchor(left)}.ot-sn-mark::after{content:"";position:absolute;inset:auto 22% -1px;height:2px;border-radius:2px;background:var(--sn-h);box-shadow:0 0 12px 1px var(--sn-h)}
@supports not (anchor-name:--a){.ot-sn-mark{display:none}.ot-sn-tab[aria-selected=true]{background:color-mix(in oklab,currentColor 10%,transparent)}}@container ot-sn (width<30rem){.ot-sn-tab{padding-inline:.6rem}.ot-sn-tab>.ot-sn-i{display:none}.ot-sn-tabs{mask-image:linear-gradient(90deg,#000 calc(100% - 1.25rem),transparent);padding-inline-end:1rem}}
@media(prefers-reduced-motion:no-preference){.ot-sn-tab{transition:color .2s}.ot-sn-tab>.ot-sn-i{transition:color .2s,scale .4s var(--sn-spring)}.ot-sn-tab[aria-selected=true]>.ot-sn-i{scale:1.1}.ot-sn-mark{transition:top .5s var(--sn-spring),right .5s var(--sn-spring),bottom .5s var(--sn-spring),left .5s var(--sn-spring)}}@media(forced-colors:active){.ot-sn-tab[aria-selected=true]{text-decoration:underline}}
"#;
const SLOT: &str = r#".ot-sn-slot{position:relative;display:inline-grid;margin-block:-.15em;border-radius:.4em;background:color-mix(in oklab,var(--sn-h) 15%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--sn-h) 38%,transparent);color:var(--sn-deep);font-style:normal;vertical-align:baseline;anchor-scope:--ot}.ot-sn-ghost,.ot-sn-in,.ot-sn-door{grid-area:1/1;min-width:2.5ch;padding:.1em .5em;font:inherit;line-height:1.45;white-space:pre}.ot-sn-ghost{visibility:hidden}.ot-sn-in{width:100%;min-width:0;border:0;background:none;color:inherit;outline:0}.ot-sn-in::placeholder{color:inherit;opacity:.62}.ot-sn-in[data-hush]{-webkit-text-security:disc}.ot-sn-slot:hover{background:color-mix(in oklab,var(--sn-h) 22%,transparent)}.ot-sn-slot:focus-within{background:color-mix(in oklab,var(--sn-h) 10%,transparent);box-shadow:inset 0 0 0 1.5px var(--sn-h),0 0 0 3px color-mix(in oklab,var(--sn-h) 24%,transparent)}.ot-sn-slot[data-bad]{box-shadow:inset 0 0 0 1.5px #ef4444,0 0 0 3px rgb(239 68 68/.25)}.ot-sn-q{color:var(--ik-s)}.ot-sn-echo{color:var(--sn-deep)}.ot-sn-echo[data-empty]{opacity:.7}.ot-sn-door{display:inline-flex;align-items:center;gap:.25em;padding-inline-end:.35em;border-radius:inherit;color:inherit;cursor:pointer;outline:0;anchor-name:--ot}.ot-sn-door svg{width:1em;height:1em}
.ot-sn-pop{min-width:8rem;text-align:start;white-space:normal}.ot-sn-pop:popover-open{display:grid;gap:1px}.ot-sn-opt{display:flex;align-items:center;justify-content:space-between;gap:1rem;padding:.45rem .6rem;border-radius:.5rem;font-size:.8125rem;font-weight:500;line-height:1.3;text-align:start;cursor:pointer;outline:0}.ot-sn-opt:is(:hover,:focus){background:color-mix(in oklab,currentColor 8%,transparent)}.ot-sn-opt:focus-visible{box-shadow:inset 0 0 0 2px var(--sn-h)}.ot-sn-opt>.ot-sn-i{opacity:0;color:var(--sn-h)}.ot-sn-opt[aria-checked=true]{font-weight:650}.ot-sn-opt[aria-checked=true]>.ot-sn-i{opacity:1}
@media(pointer:coarse){.ot-sn-slot{font-size:max(1em,16px)}}@media(prefers-reduced-motion:no-preference){.ot-sn-slot{transition:background-color .15s,box-shadow .2s}.ot-sn-door svg{transition:rotate .3s var(--sn-spring)}.ot-sn-slot:has(:popover-open) .ot-sn-door svg{rotate:180deg}.ot-sn-slot[data-bad=a]{animation:ot-sn-no .4s}.ot-sn-slot[data-bad=b]{animation:ot-sn-nope .4s}@keyframes ot-sn-no{20%,60%{translate:-4px}40%,80%{translate:4px}}@keyframes ot-sn-nope{20%,60%{translate:-4px}40%,80%{translate:4px}}}
"#;
const CHIPS: &str = r#".ot-sn-chips{display:flex;flex-wrap:wrap;gap:.4rem;padding:.65rem .75rem;border-top:1px solid var(--sn-line)}.ot-sn-hang{position:relative;display:inline-flex}.ot-sn-chip{display:inline-flex;align-items:center;gap:.5em;padding:.32em .7em .32em .4em;border-radius:99px;box-shadow:inset 0 0 0 1px var(--sn-line);color:var(--sn-dim);font-size:.75rem;line-height:1.4;cursor:pointer;outline:0}.ot-sn-chip:hover{background:var(--sn-wash);color:inherit}.ot-sn-chip:focus-visible{box-shadow:inset 0 0 0 2px var(--sn-h)}.ot-sn-chip[aria-checked=true]{background:color-mix(in oklab,var(--sn-h) 14%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--sn-h) 38%,transparent);color:var(--sn-deep)}.ot-sn-knob{position:relative;flex:none;width:1.9em;height:1.1em;border-radius:99px;background:color-mix(in oklab,currentColor 24%,transparent)}.ot-sn-knob::after{content:"";position:absolute;inset:.15em auto .15em .15em;width:.8em;border-radius:99px;background:#fff;box-shadow:0 1px 2px rgb(0 0 0/.35)}[aria-checked=true]>.ot-sn-knob{background:var(--sn-h)}[aria-checked=true]>.ot-sn-knob::after{translate:.8em 0}.ot-sn-say{position:absolute;z-index:4;bottom:calc(100% + .4rem);left:0;width:max-content;max-width:min(15rem,70vw);padding:.4rem .6rem;border-radius:.5rem;background:#1c1917;color:#fff;box-shadow:0 0 0 1px rgb(255 255 255/.14),0 8px 20px -8px rgb(0 0 0/.5);font-size:.75rem;line-height:1.35;visibility:hidden;opacity:0;translate:0 .25rem;pointer-events:none}.ot-sn-hang:hover>.ot-sn-say,.ot-sn-chip:focus-visible+.ot-sn-say{visibility:visible;opacity:1;translate:0 0}
.ot-sn-flag{border-radius:.25em}@media(prefers-reduced-motion:no-preference){.ot-sn-chip,.ot-sn-knob{transition:background-color .2s,color .2s,box-shadow .2s}.ot-sn-knob::after{transition:translate .4s var(--sn-spring)}.ot-sn-say{transition:opacity .15s .1s,translate .25s .1s,visibility .15s .1s}.ot-sn-flag{animation:ot-sn-flag .6s ease-out}@keyframes ot-sn-flag{from{opacity:0;background:color-mix(in oklab,var(--sn-h) 55%,transparent);box-shadow:0 0 0 .2em color-mix(in oklab,var(--sn-h) 35%,transparent)}40%{opacity:1}}}
"#;
const OUT: &str = r#".ot-sn-out{display:grid;grid-template-rows:0fr}.ot-sn-out[data-open=true]{grid-template-rows:1fr}.ot-sn-fold{min-height:0;overflow:hidden}.ot-sn-out[data-open=true]>.ot-sn-fold{box-shadow:inset 0 1px 0 var(--sn-line)}.ot-sn-said{margin:0;padding:.8rem 1rem;overflow-x:auto;color:var(--sn-dim);font:inherit;line-height:1.7;white-space:pre;scrollbar-width:thin}.ot-sn-exit{display:inline-flex;align-items:center;gap:.4em;margin:0 1rem .9rem;color:var(--sn-good);font-size:.75rem;font-weight:600}.ot-sn-exit[data-good=false]{color:color-mix(in oklab,#ef4444 70%,var(--sn-mix))}.ot-sn-busy{display:flex;align-items:center;gap:.5em;margin:0;padding:.85rem 1rem;color:var(--sn-dim);font-size:.8125rem}
@media(prefers-reduced-motion:no-preference){.ot-sn-out{transition:grid-template-rows .4s cubic-bezier(.3,.9,.3,1)}.ot-sn-out-line{animation:ot-sn-line .35s both cubic-bezier(.2,.8,.2,1)}.ot-sn-out-line:nth-child(1){animation-delay:.08s}.ot-sn-out-line:nth-child(2){animation-delay:.18s}.ot-sn-out-line:nth-child(3){animation-delay:.28s}.ot-sn-out-line:nth-child(4){animation-delay:.38s}.ot-sn-out-line:nth-child(5){animation-delay:.48s}.ot-sn-out-line:nth-child(n+6){animation-delay:.58s}.ot-sn-exit{animation:ot-sn-line .35s .7s both}@keyframes ot-sn-line{from{opacity:0;translate:0 .4rem}}}
"#;
const STEPS: &str = r#".ot-sn-steps{display:grid;margin:0;padding:1.1rem 1rem .35rem;list-style:none}.ot-sn-step{position:relative;display:grid;grid-template-columns:1.75rem minmax(0,1fr);gap:.9rem;padding-bottom:1.15rem}.ot-sn-step:not(:last-child)::before,.ot-sn-step:not(:last-child)::after{content:"";position:absolute;inset:2.1rem auto .35rem .875rem;width:2px;margin-left:-1px;border-radius:2px;background:var(--sn-line)}.ot-sn-step:not(:last-child)::after{background:var(--sn-good);scale:1 0;transform-origin:50% 0}.ot-sn-step[data-done=true]::after{scale:1 1!important}.ot-sn-dot{display:grid;place-items:center;width:1.75rem;height:1.75rem;border-radius:50%;box-shadow:inset 0 0 0 1.5px color-mix(in oklab,currentColor 24%,transparent);font-size:.75rem;font-weight:650}.ot-sn-dot>*{grid-area:1/1}.ot-sn-step[aria-current]>.ot-sn-dot{background:color-mix(in oklab,var(--sn-h) 16%,transparent);box-shadow:inset 0 0 0 1.5px var(--sn-h);color:var(--sn-deep)}.ot-sn-step[data-done=true]>.ot-sn-dot{background:color-mix(in oklab,var(--sn-good) 18%,transparent);box-shadow:inset 0 0 0 1.5px var(--sn-good)}[data-done=true]>.ot-sn-dot>:first-child{opacity:0;scale:.5}[data-done=true]>.ot-sn-dot>.ot-sn-ok{opacity:1;scale:1}[data-done=true]>.ot-sn-dot path{stroke-dashoffset:0}.ot-sn-step-body{min-width:0;padding-top:.15rem}.ot-sn-step-title{margin:0;font-size:.875rem;font-weight:600;line-height:1.45}.ot-sn-step-note{margin:.1rem 0 0;color:var(--sn-dim);font-size:.8125rem;line-height:1.5}.ot-sn-step-code{display:flex;align-items:flex-start;gap:.5rem;margin-top:.5rem;padding:.15rem .3rem .15rem .8rem;border-radius:.65rem;background:color-mix(in oklab,currentColor 5%,transparent);box-shadow:inset 0 0 0 1px var(--sn-line)}.ot-sn-step-body>.ot-sn-step-code:first-child{margin-top:-.35rem}.ot-sn-steps~.ot-sn-kids{padding:0 1rem 1rem}
@media(prefers-reduced-motion:no-preference){.ot-sn-step::after{transition:scale .6s .15s cubic-bezier(.4,0,.2,1)}.ot-sn-dot,.ot-sn-dot>*{transition:background-color .3s,box-shadow .3s,opacity .2s,scale .45s var(--sn-spring)}[data-done=true]>.ot-sn-dot path{transition:stroke-dashoffset .4s .1s}}
"#;
const LINES: &str = r#".ot-sn-group{position:relative;display:flex;align-items:flex-start;gap:.5rem;margin-inline:-.5rem;padding-inline:.5rem .25rem;border-radius:.5rem}.ot-sn-lines{flex:1;min-width:0}.ot-sn-group:is(:hover,:focus-within){background:var(--sn-wash)}.ot-sn-copy.ot-sn-mini{position:sticky;right:0;min-width:1.6rem;height:1.6rem}@media(hover:hover){.ot-sn-group .ot-sn-mini:not([data-on=true]){opacity:0}.ot-sn-group:is(:hover,:focus-within) .ot-sn-mini{opacity:1}}
"#;
const CARET: &str = r#".ot-sn-caret{display:inline-block;width:.55em;height:1.1em;margin-inline-start:.25em;border-radius:1px;background:var(--sn-deep);vertical-align:-.18em}@media(prefers-reduced-motion:no-preference){.ot-sn-caret{animation:ot-sn-blink 1.1s steps(1) infinite}@keyframes ot-sn-blink{50%{opacity:0}}}
"#;
const CYCLE: &str = r#".ot-sn pre>.ot-sn-typed{display:flex;align-items:center}.ot-sn-beat{position:absolute;width:0;height:0;visibility:hidden;animation:ot-sn-beat calc(var(--sn-t) + var(--sn-e)) linear}@keyframes ot-sn-beat{to{opacity:0}}.ot-sn:is(:hover,:focus-within,[data-on=true]) .ot-sn-beat{animation-play-state:paused}.ot-sn-pips{position:relative;z-index:1;display:inline-flex;flex:none;align-items:center}.ot-sn-pip{display:grid;place-items:center;width:1rem;height:1.5rem;cursor:pointer;outline:0}.ot-sn-pip::before{content:"";width:.375rem;height:.375rem;border-radius:99px;background:color-mix(in oklab,currentColor 30%,transparent)}.ot-sn-pip:hover::before{background:var(--sn-dim)}.ot-sn-pip[aria-current]::before{width:.8rem;background:var(--sn-h)}.ot-sn-pip:focus-visible::before{outline:2px solid var(--sn-h);outline-offset:2px}@container (width<18rem){.ot-sn-pips{display:none}}@media(width<30rem){[data-lay=hero]>.ot-sn-pips{display:none}}
@media(prefers-reduced-motion:no-preference){.ot-sn-typed[data-type=go]>.ot-sn-line{width:max-content;overflow:clip;animation:ot-sn-type var(--sn-t) steps(var(--sn-n)) both}.ot-sn-typed[data-type=go] .ot-sn-p{position:relative}@keyframes ot-sn-type{from{max-width:3ch}to{max-width:calc(var(--sn-n)*1ch + 1.5rem)}}.ot-sn-pip::before{transition:width .35s var(--sn-spring),background-color .2s}}@media(prefers-reduced-motion:reduce){.ot-sn-beat{animation:none}}
"#;
const INLINE: &str = r#".ot-sn-in-line{display:inline-flex;align-items:center;gap:.35em;max-width:100%;padding:.08em .4em;background:color-mix(in oklab,currentColor 7%,transparent);box-shadow:inset 0 0 0 1px var(--sn-line);font-size:.9em;line-height:1.5;vertical-align:baseline}button.ot-sn-in-line{cursor:pointer}button.ot-sn-in-line:hover:not(:disabled){background:color-mix(in oklab,currentColor 11%,transparent)}.ot-sn-in-line code,.ot-sn-in-line .ot-sn-line{display:inline;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.ot-sn-in-line .ot-sn-p{margin-inline-end:.5em}.ot-sn-in-line .ot-sn-turn{font-size:.85em}
"#;
const TURN: &str = r#".ot-sn-turn{display:inline-grid;flex:none;place-items:center;color:var(--sn-dim)}.ot-sn-turn>*{grid-area:1/1}[data-on=true]>.ot-sn-turn>.ot-sn-rest{opacity:0;scale:.5}[data-on=true]>.ot-sn-turn>.ot-sn-ok{opacity:1;scale:1}[data-on=true]>.ot-sn-turn path{stroke-dashoffset:0}
"#;
const BUTTON: &str = r#".ot-sn-btn{display:inline-flex;align-items:center;justify-content:center;gap:.7em;max-width:100%;min-height:2.6em;padding:.45em 1em;font-weight:550;white-space:nowrap}button.ot-sn-btn{cursor:pointer}.ot-sn-btn [class*=ot-ik-],.ot-sn-btn .ot-sn-p,.ot-sn-btn .ot-sn-turn,.ot-sn-btn .ot-sn-ok{color:inherit}.ot-sn-btn .ot-sn-p{margin-inline-end:.6em;opacity:.65}.ot-sn-btn .ot-sn-swap{min-width:0}.ot-sn-btn code{overflow:hidden;text-overflow:ellipsis}@media(prefers-reduced-motion:no-preference){.ot-sn-btn{transition:scale .3s var(--sn-spring),background-color .2s,box-shadow .2s}.ot-sn-btn:active:not(:disabled){scale:.97}}
"#;
const HERO: &str = r#".ot-sn[data-lay=hero]{width:fit-content;max-width:100%;padding:.5rem .55rem .5rem 1.5rem;font-size:clamp(.875rem,.7rem + .9vw,1.125rem)}.ot-sn[data-lay=hero][data-dark]:not([data-skin]){background:linear-gradient(180deg,#26221f,#0f0d0c);border-color:rgb(255 255 255/.12);box-shadow:inset 0 1px 0 rgb(255 255 255/.14),0 1px 2px rgb(0 0 0/.3),0 28px 60px -24px color-mix(in oklab,var(--sn-h) 60%,transparent)}.ot-sn[data-lay=hero] .ot-sn-copy{min-width:2.5rem;height:2.5rem;border-radius:99px;background:color-mix(in oklab,currentColor 10%,transparent)}.ot-sn[data-lay=hero] .ot-sn-copy:hover{background:color-mix(in oklab,currentColor 17%,transparent)}.ot-sn[data-lay=hero][data-on=true] .ot-sn-copy{background:color-mix(in oklab,var(--sn-good) 22%,transparent)}
"#;
const TICKET: &str = r#".ot-sn[data-lay=ticket]{--sn-mix:#fff;--sn-good:#fff;--sn-cut:calc(100% - 4.1rem);--sn-shade:color-mix(in oklab,var(--sn-h) 62%,#1c0a1f);width:fit-content;max-width:100%;border-radius:1rem;background:linear-gradient(135deg,var(--sn-shade),color-mix(in oklab,var(--sn-shade) 70%,#1c0a1f));color:#fff;mask:radial-gradient(circle .6rem at var(--sn-cut) 0,#0000 98%,#000) top/100% 51% no-repeat,radial-gradient(circle .6rem at var(--sn-cut) 100%,#0000 98%,#000) bottom/100% 51% no-repeat}.ot-sn[data-lay=ticket] pre{padding:1.1rem 1.4rem;font-size:1.35em;font-weight:750;letter-spacing:.14em;line-height:1.3}.ot-sn[data-lay=ticket]>[data-lead]{padding-inline-start:1.25rem;color:#fff;font-size:1.2em}.ot-sn[data-lay=ticket]>[data-lead]+pre{padding-inline-start:.85rem}.ot-sn-worth{align-self:stretch;display:grid;place-items:center;max-width:8rem;padding:.6rem 1.1rem;background:rgb(255 255 255/.13);font-size:1.05rem;font-weight:800;line-height:1.15;text-align:center}.ot-sn-tear{position:absolute;inset:.85rem 4.1rem .85rem auto;border-inline-end:2px dashed rgb(255 255 255/.42)}.ot-sn[data-lay=ticket] .ot-sn-copy{align-self:stretch;width:4.1rem;height:auto;border-radius:0}.ot-sn[data-lay=ticket] .ot-sn-copy>:is(.ot-sn-rest,.ot-sn-ok){color:#fff;font-size:1.15rem}.ot-sn[data-lay=ticket]{min-height:4.25rem}@media(width<30rem){.ot-sn[data-lay=ticket]>[data-lead]{display:none}.ot-sn[data-lay=ticket] pre,.ot-sn[data-lay=ticket]>[data-lead]+pre{padding-inline:.9rem;font-size:1.2em;letter-spacing:.06em}.ot-sn-worth{padding-inline:.8rem;font-size:.9rem}}
"#;
const BLOCK: &str = r#".ot-sn[data-lay=block] .ot-sn-body{padding:.6rem .6rem .6rem 1.15rem}.ot-sn[data-lay=terminal] .ot-sn-body{padding:.7rem .6rem .8rem 1.15rem}.ot-sn[data-lay=terminal]:not([data-skin]){box-shadow:inset 0 1px 0 rgb(255 255 255/.12),0 1px 2px rgb(0 0 0/.2),0 30px 60px -30px rgb(0 0 0/.55)}
"#;
const STATE: &str = r#".ot-sn[data-state=disabled]{opacity:.62}.ot-sn[data-state=disabled] :is(button,label){cursor:not-allowed}.ot-sn[data-state=error]{border-color:#ef4444}.ot-sn[data-state=done]{border-color:color-mix(in oklab,var(--sn-good) 60%,transparent)}.ot-sn[data-state=loading]{cursor:progress}.ot-sn-wait{display:block;width:min(16rem,75%);height:.8em;margin-block:.55em;border-radius:99px;background:color-mix(in oklab,currentColor 13%,transparent)}@media(prefers-reduced-motion:no-preference){.ot-sn-wait{background:linear-gradient(90deg,color-mix(in oklab,currentColor 9%,transparent) 30%,color-mix(in oklab,currentColor 24%,transparent) 50%,color-mix(in oklab,currentColor 9%,transparent) 70%) 0 0/300% 100%;animation:ot-sn-wait 1.6s linear infinite}@keyframes ot-sn-wait{from{background-position:150% 0}to{background-position:-50% 0}}}
"#;
const KIDS: &str = r#".ot-sn-kids{position:relative;z-index:1;display:inline-flex;flex:none;align-items:center;gap:.4rem}
"#;

const SKINS: [(&str, &str); 10] = [
    ("beam", r#"@property --sn-a{syntax:"<angle>";inherits:false;initial-value:0deg}&::before{content:"";position:absolute;inset:-1px;padding:1.5px;border-radius:inherit;background:conic-gradient(from var(--sn-a),transparent 0 62%,var(--sn-h) 82%,#fff 92%,transparent);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);pointer-events:none}@media(prefers-reduced-motion:no-preference){&::before{animation:ot-sn-beam 4s linear infinite}@keyframes ot-sn-beam{to{--sn-a:360deg}}}"#),
    ("neon", r#"&{border:1px solid color-mix(in oklab,var(--sn-h) 75%,#fff);background:#0b0912;color:#fafaf9;box-shadow:0 0 0 3px color-mix(in oklab,var(--sn-h) 14%,transparent),0 0 26px -4px color-mix(in oklab,var(--sn-h) 70%,transparent),inset 0 0 22px -10px var(--sn-h)}& .ot-sn-p{text-shadow:0 0 10px var(--sn-h)}"#),
    ("aurora", r#"&{isolation:isolate;border:1px solid rgb(255 255 255/.16);background:#120f1c;color:#fafaf9;box-shadow:inset 0 1px 0 rgb(255 255 255/.14),0 24px 50px -28px rgb(76 29 149/.7)}&::before{content:"";position:absolute;z-index:-1;inset:0;border-radius:inherit;background:radial-gradient(60% 140% at 10% 0,rgb(139 92 246/.55),transparent 70%),radial-gradient(50% 130% at 90% 100%,rgb(20 184 166/.42),transparent 70%),radial-gradient(40% 120% at 60% 0,rgb(236 72 153/.32),transparent 70%);background-size:160% 160%}@media(prefers-reduced-motion:no-preference){&::before{animation:ot-sn-drift 14s ease-in-out infinite alternate}@keyframes ot-sn-drift{to{background-position:100% 60%}}}"#),
    ("clay", r#"&{border:0;background:color-mix(in oklab,var(--sn-h) 12%,var(--sn-paper));color:color-mix(in oklab,var(--sn-h) 18%,var(--sn-text));border-radius:1.4rem;box-shadow:inset 0 -5px 10px color-mix(in oklab,var(--sn-h) 22%,transparent),inset 0 4px 8px rgb(255 255 255/.35),0 12px 24px -12px color-mix(in oklab,var(--sn-h) 45%,transparent)}"#),
    ("crystal", r#"&{border:1px solid color-mix(in oklab,var(--sn-text) 14%,transparent);background:linear-gradient(120deg,color-mix(in oklab,var(--sn-paper) 78%,transparent),color-mix(in oklab,var(--sn-paper) 52%,transparent) 45%,color-mix(in oklab,var(--sn-paper) 82%,transparent));color:var(--sn-text);backdrop-filter:blur(14px) saturate(1.5);box-shadow:inset 0 1px 0 rgb(255 255 255/.5),inset 0 0 0 1px rgb(255 255 255/.1),0 16px 36px -20px rgb(0 0 0/.45)}"#),
    ("holo", r#"&{border:1px solid transparent;background:linear-gradient(#13111a,#13111a) padding-box,linear-gradient(110deg,#f0abfc,#7dd3fc,#86efac,#fde68a,#fda4af,#f0abfc) border-box;background-size:auto,300% 100%;color:#fafaf9;box-shadow:0 18px 40px -24px #a78bfa}@media(prefers-reduced-motion:no-preference){&{animation:ot-sn-holo 7s linear infinite}@keyframes ot-sn-holo{to{background-position:0 0,300% 0}}}"#),
    ("matrix", r#"&{border:1px solid #14532d;background:repeating-linear-gradient(0deg,rgb(34 197 94/.05) 0 1px,transparent 1px 3px),#04110a;color:#bbf7d0;box-shadow:inset 0 0 40px -14px rgb(34 197 94/.55)}& .ot-sn-p{color:#4ade80;text-shadow:0 0 8px rgb(74 222 128/.6)}"#),
    ("sketch", r#"&{border:2px solid var(--sn-text);background:var(--sn-paper);color:var(--sn-text);border-radius:1.6rem .5rem 1.4rem .6rem/.6rem 1.5rem .5rem 1.6rem;box-shadow:3px 4px 0 color-mix(in oklab,var(--sn-text) 82%,transparent)}"#),
    ("metal", r#"&{border:1px solid #a8a29e;background:linear-gradient(180deg,#fafaf9,#d6d3d1 48%,#e7e5e4 52%,#f5f5f4);color:#1c1917;box-shadow:inset 0 1px 0 #fff,inset 0 -1px 0 rgb(0 0 0/.12),0 8px 18px -10px rgb(0 0 0/.5)}"#),
    ("paper", r#"&{border:1px solid #e7dfcd;background:#fdfaf3;color:#292524;box-shadow:0 1px 1px rgb(120 90 40/.12),0 10px 20px -14px rgb(120 90 40/.5)}"#),
];

const PARTS: [(&[&str], &str); 32] = [
    (&["ot-ik-"], INK),
    (&["ot-sn"], CORE),
    (&["ot-sn-copy", "ot-sn-turn", "ot-sn-step"], COPY),
    (&["ot-sn-edge"], FADE),
    (&["ot-sn-now"], MOVE),
    (&["ot-sn-void", "data-sort"], NOTES),
    (&["ot-sn-who", "ot-sn-dir", "ot-sn-git"], WHO),
    (&["data-lead", "ot-sn-swatch"], LEAD),
    (&["ot-sn-tools", "ot-sn-tool", "ot-sn-spin"], TOOLS),
    (&["ot-sn-eye"], EYE),
    (&["ot-sn-dots"], SECRET),
    (&["ot-sn-gap"], CUT),
    (&["ot-sn-badge"], BADGE),
    (&["ot-sn-doc"], DOC),
    (&["ot-sn-swap"], SWAP),
    (&["ot-sn-burst"], BURST),
    (&["ot-sn-tip"], TIP),
    (&["data-far"], FAR),
    (&["ot-sn-wrap"], WRAP),
    (&["ot-sn-bad", "ot-sn-good", "ot-sn-again"], SAYS),
    (&["ot-sn-count"], COUNT),
    (&["data-wide"], WIDE),
    (&["ot-sn-top"], TOP),
    (&["ot-sn-verb"], VERB),
    (&["ot-sn-lamps"], LAMPS),
    (&["ot-sn-tabs"], TABS),
    (&["ot-sn-slot", "ot-sn-echo"], SLOT),
    (&["ot-sn-chips"], CHIPS),
    (&["ot-sn-out"], OUT),
    (&["ot-sn-steps"], STEPS),
    (&["ot-sn-group"], LINES),
    (&["ot-sn-caret"], CARET),
];
const LAYS: [(&[&str], &str); 8] = [
    (&["ot-sn-typed"], CYCLE),
    (&["ot-sn-turn"], TURN),
    (&["ot-sn-in-line"], INLINE),
    (&["ot-sn-btn"], BUTTON),
    (&["data-lay=hero"], HERO),
    (&["data-lay=ticket"], TICKET),
    (&["data-lay=block", "data-lay=terminal"], BLOCK),
    (&["data-state=", "ot-sn-wait"], STATE),
];

fn wanted(found: &[String], names: &[&str]) -> bool {
    names.iter().any(|name| found.iter().any(|word| if name.ends_with(['-', '=']) { word.starts_with(name) } else { word == name }))
}

pub fn sheet(found: &[String]) -> String {
    let mut css = String::new();
    for (names, text) in PARTS.iter().chain(&LAYS) {
        if wanted(found, names) {
            css.push_str(text);
        }
    }
    if wanted(found, &["ot-sn-kids"]) {
        css.push_str(KIDS);
    }
    for word in found {
        if let Some(color) = word.strip_prefix("data-hue=") {
            css.push_str(&format!(".ot-sn[data-hue={color}]{{--sn-h:{}}}", hex(color)));
        } else if let Some(name) = word.strip_prefix("data-skin=") {
            if let Some((_, text)) = SKINS.iter().find(|(known, _)| *known == name) {
                css.push_str(&text.replace('&', &format!(".ot-sn[data-skin={name}]")));
            }
        } else if let Some(wide) = word.strip_prefix("ot-sn-n").and_then(|wide| wide.parse::<usize>().ok()) {
            css.push_str(&format!(".ot-sn-n{wide}{{--sn-n:{wide};--sn-t:{}ms}}", wide * TYPED));
        } else if let Some(wide) = word.strip_prefix("ot-sn-m").and_then(|wide| wide.parse::<usize>().ok()) {
            css.push_str(&format!(".ot-sn-m{wide}{{width:calc({wide}ch + 1rem)}}"));
        } else if let Some(pace) = word.strip_prefix("ot-sn-e").and_then(|pace| pace.parse::<u32>().ok()) {
            css.push_str(&format!(".ot-sn-e{pace}{{--sn-e:{pace}s}}"));
        }
    }
    layered(&css)
}
