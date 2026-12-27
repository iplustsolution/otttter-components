use super::cheat::{Kit, Shape};

const PROPS: &str = "@layer theme,base,components,utilities;\n@property --kh-a{syntax:\"<number>\";inherits:false;initial-value:1}@property --kh-b{syntax:\"<number>\";inherits:false;initial-value:1}\n";

const BASE: &str = r#".ot-kh{display:contents;--kh-h:#ea580c;--kh-spring:linear(0,.34 8%,.86 19%,1.05 29%,1.07 36%,1.015 52%,.995 68%,1);--kh-in:cubic-bezier(.22,1,.36,1);--kh-out:cubic-bezier(.4,0,1,1);--kh-deep:color-mix(in oklab,var(--kh-h) var(--kh-part),var(--kh-mix));--kh-tint:color-mix(in oklab,var(--kh-h) 10%,transparent);--kh-u:1.5rem;--kh-row:2.6rem;--kh-r:20px}
.ot-kh[data-hue=ink]{--kh-deep:var(--kh-m);--kh-tint:color-mix(in oklab,var(--kh-m) 7%,transparent)}
.ot-kh-box{position:relative;display:flex;flex-direction:column;box-sizing:border-box;width:100%;min-width:0;min-height:0;container:ot-kh/inline-size;border:1px solid var(--kh-line);border-radius:var(--kh-r);background:var(--kh-p);color:var(--kh-m);font-size:.875rem;line-height:1.4;text-align:start;overflow:clip;box-shadow:inset 0 1px 0 var(--kh-top),0 1px 2px rgb(28 25 23/.05)}
.ot-kh :where(h1,h2,h3,h4,h5,h6,p,ul,ol,li,dl){margin:0;padding:0;font-weight:inherit;font-size:inherit;list-style:none}
.ot-kh :where(button){margin:0;padding:0;border:0;background:none;color:inherit;font:inherit;text-align:inherit;cursor:pointer;-webkit-tap-highlight-color:transparent}
.ot-kh :where(input,textarea){margin:0;border:0;background:none;color:inherit;font:inherit}
.ot-kh-i{display:inline-flex;flex:none}.ot-kh-i>svg{width:1em;height:1em}
.ot-kh-head{display:flex;flex:none;align-items:center;gap:.5rem;padding:1.1rem 1.1rem .9rem 1.25rem}
.ot-kh-badge{display:grid;flex:none;place-items:center;width:2.25rem;height:2.25rem;margin-inline-end:.35rem;border-radius:.7rem;background:linear-gradient(var(--kh-c1),var(--kh-c2));box-shadow:0 0 0 1px var(--kh-line),inset 0 1px 0 var(--kh-top),0 2px 4px -2px rgb(28 25 23/.2);color:var(--kh-ct)}.ot-kh-badge>svg{width:1.1rem;height:1.1rem}
.ot-kh-words{flex:1;min-width:0}.ot-kh-title{color:var(--kh-m);font-size:1rem;font-weight:620;letter-spacing:-.014em;line-height:1.3;text-wrap:balance}.ot-kh-text{margin-top:.15rem;color:var(--kh-dim);font-size:.8125rem;line-height:1.45}
.ot-kh-btn{position:relative;display:inline-flex;flex:none;align-items:center;justify-content:center;gap:.4em;height:2rem;border-radius:.6rem;font-size:.8125rem;font-weight:550;white-space:nowrap;transition:background-color .15s,color .15s,scale .25s var(--kh-spring),opacity .15s}.ot-kh-btn:active{scale:.96}
.ot-kh :is(.ot-kh-btn,.ot-kh-line,.ot-kh-pick,.ot-kh-bit-go,.ot-kh-area):focus-visible{outline:2px solid var(--kh-h);outline-offset:2px}.ot-kh .ot-kh-line:focus-visible{outline-offset:-2px}
.ot-kh-btn:disabled{opacity:.45;cursor:default}
.ot-kh .ot-kh-soft{padding:0 .7rem;background:var(--kh-wash);box-shadow:inset 0 0 0 1px var(--kh-line)}.ot-kh .ot-kh-soft:hover{background:var(--kh-line)}.ot-kh .ot-kh-soft[data-on],.ot-kh .ot-kh-main{background:var(--kh-m);color:var(--kh-p);box-shadow:none}.ot-kh .ot-kh-main:hover,.ot-kh .ot-kh-soft[data-on]:hover{background:color-mix(in oklab,var(--kh-m) 86%,var(--kh-p))}
.ot-kh .ot-kh-plain{padding:0 .7rem;color:var(--kh-dim)}.ot-kh .ot-kh-plain:hover{background:var(--kh-wash);color:var(--kh-m)}
.ot-kh .ot-kh-icon{width:2rem;color:var(--kh-dim);font-size:1rem}.ot-kh .ot-kh-icon:hover{background:var(--kh-wash);color:var(--kh-m)}.ot-kh .ot-kh-small{width:1.75rem;height:1.75rem;font-size:.875rem}
.ot-kh-body{flex:1 1 auto;min-width:0;min-height:0;padding:.35rem 1.25rem 1.25rem;overflow-y:auto;overscroll-behavior:contain;scrollbar-width:thin;scrollbar-color:var(--kh-line) transparent}.ot-kh-body:focus{outline:none}.ot-kh-body:focus-visible{box-shadow:inset 0 2px 0 -1px color-mix(in oklab,var(--kh-m) 34%,transparent)}
.ot-kh-groups{margin-bottom:-1.15rem;columns:1;column-gap:2.25rem}
.ot-kh-group{break-inside:avoid;padding-bottom:1.15rem}.ot-kh-group[data-long]{break-inside:auto}
.ot-kh-group-name{display:flex;align-items:center;gap:.5rem;padding:0 .6rem .3rem;color:var(--kh-dim);font-size:.75rem;font-weight:600;letter-spacing:.005em;break-after:avoid}
.ot-kh-here{display:inline-flex;align-items:center;gap:.35em;padding:.1em .55em;border-radius:99px;background:var(--kh-tint);color:var(--kh-deep);font-size:.6875rem;font-weight:600}.ot-kh-here::before{content:"";width:.4em;height:.4em;border-radius:50%;background:var(--kh-h)}
.ot-kh-row{position:relative;break-inside:avoid;border-radius:10px;scroll-margin:3rem 0}
.ot-kh-line{display:flex;align-items:center;gap:.75rem;box-sizing:border-box;width:100%;min-height:var(--kh-row);padding:.3rem .6rem;border-radius:10px;transition:background-color .12s}
.ot-kh .ot-kh-go:hover{background:var(--kh-wash)}.ot-kh .ot-kh-go:active{background:var(--kh-line)}
.ot-kh-tile{display:inline-grid;flex:none;place-items:center;width:1rem;height:1rem;color:var(--kh-dim)}.ot-kh-tile>svg{width:1rem;height:1rem}
.ot-kh-what{flex:1;min-width:0;overflow-wrap:anywhere}.ot-kh-line-1{display:flex;flex-wrap:wrap;align-items:center;gap:.1rem .45rem;color:var(--kh-m)}.ot-kh-hint{display:block;color:var(--kh-dim);font-size:.75rem;line-height:1.4}
.ot-kh .ot-kh-mark{background:none;color:var(--kh-deep);font-weight:650}.ot-kh-new{padding:.05em .5em;border-radius:99px;background:var(--kh-tint);color:var(--kh-deep);font-size:.6875rem;font-weight:600}
.ot-kh-set{display:inline-flex;flex:none;flex-wrap:wrap;align-items:center;justify-content:flex-end;gap:.3rem;max-width:62%}.ot-kh-chord{display:inline-flex;direction:ltr;gap:.2rem;transition:translate .25s var(--kh-spring)}
.ot-kh-mid{color:var(--kh-dim);font-size:.75rem;font-weight:450}.ot-kh-unset{flex:none;color:var(--kh-dim);font-size:.75rem}
.ot-kh-cap{position:relative;display:inline-flex;align-items:center;justify-content:center;box-sizing:border-box;min-width:var(--kh-u);height:var(--kh-u);padding:0 .4em;border:1px solid var(--kh-cl);border-radius:.42em;background:linear-gradient(var(--kh-c1),var(--kh-c2));box-shadow:inset 0 1px 0 var(--kh-top),0 1.5px 0 -.5px var(--kh-cd),0 2px 3px -1px rgb(28 25 23/.14);color:var(--kh-ct);font-family:ui-sans-serif,system-ui,sans-serif;font-size:calc(var(--kh-u)*.5);font-weight:600;line-height:1;white-space:nowrap;transition:translate .22s var(--kh-spring),background-color .2s,border-color .2s,color .2s,box-shadow .2s}
.ot-kh-cap .ot-kh-i>svg{width:1.08em;height:1.08em}
.ot-kh-chord[data-done]>.ot-kh-cap,.ot-kh-row[data-lit] .ot-kh-cap,.ot-kh-bit[data-lit] .ot-kh-cap{translate:0 1px;border-color:var(--kh-h);background:color-mix(in oklab,var(--kh-h) 16%,var(--kh-p));box-shadow:0 0 0 2.5px color-mix(in oklab,var(--kh-h) 20%,transparent);color:var(--kh-deep)}
.ot-kh-row::before{content:"";position:absolute;inset:0;border-radius:inherit;background:var(--kh-tint);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--kh-h) 26%,transparent);opacity:0;scale:.985;pointer-events:none;transition:opacity .35s,scale .35s var(--kh-in)}.ot-kh-row[data-lit]::before{opacity:1;scale:1;transition-duration:.09s,.3s}
.ot-kh-row[data-off]>.ot-kh-line,.ot-kh-bit[data-off]{opacity:.5}.ot-kh-row[data-off] .ot-kh-cap{box-shadow:none}
.ot-kh-os{display:inline-flex;align-items:center;overflow:hidden;font-family:Zapfino,"Times New Roman",serif;white-space:nowrap}.ot-kh-os>*{font-family:ui-sans-serif,system-ui,sans-serif}
.ot-kh-os[data-os=a]{max-width:clamp(0px,calc((1ch - .85em)*999),9em)}.ot-kh-os[data-os=b]{max-width:clamp(0px,calc((.85em - 1ch)*999),9em)}
@supports(-webkit-touch-callout:none){.ot-kh-os[data-os=a]{max-width:9em}.ot-kh-os[data-os=b]{max-width:0}}
.ot-kh[data-os=a] .ot-kh-os[data-os=a],.ot-kh[data-os=b] .ot-kh-os[data-os=b]{max-width:9em}.ot-kh[data-os=a] .ot-kh-os[data-os=b],.ot-kh[data-os=b] .ot-kh-os[data-os=a]{max-width:0}
.ot-kh-foot{display:flex;flex:none;flex-wrap:wrap;align-items:center;gap:.4rem;padding:.6rem .85rem;border-top:1px solid var(--kh-line);background:var(--kh-wash);color:var(--kh-dim);font-size:.8125rem}.ot-kh-lead{flex:1 1 8rem;min-width:0;padding-inline-start:.4rem}
.ot-kh-none{display:grid;justify-items:center;gap:.8rem;padding:2.25rem 1rem;color:var(--kh-dim);text-align:center}.ot-kh-none .ot-kh-badge{margin:0}
.ot-kh[data-size=xs]{--kh-u:1.25rem;--kh-row:2rem}.ot-kh[data-size=sm]{--kh-u:1.375rem;--kh-row:2.25rem}.ot-kh[data-size=xl]{--kh-u:1.625rem;--kh-row:2.8rem}
.ot-kh.ot-kh.ot-kh.ot-kh[data-dense]{--kh-row:1.95rem;--kh-u:1.3rem}.ot-kh[data-dense] .ot-kh-group{padding-bottom:.75rem}.ot-kh[data-dense] .ot-kh-groups{margin-bottom:-.75rem}
.ot-kh[data-divided] .ot-kh-row+.ot-kh-row{border-top:1px solid var(--kh-line)}.ot-kh[data-divided] :is(.ot-kh-row,.ot-kh-line){border-radius:0}
.ot-kh[data-bare] .ot-kh-box{border-color:transparent;background:none;box-shadow:none;border-radius:0;overflow:visible}.ot-kh[data-bare] .ot-kh-head{padding-inline:.6rem}.ot-kh[data-bare] .ot-kh-body{padding-inline:0;overflow:visible}
@container ot-kh (min-width:33rem){.ot-kh-groups:not([data-few]){columns:2}.ot-kh .ot-kh-groups[data-cols="1"]{columns:1}}
@container ot-kh (min-width:58rem){.ot-kh .ot-kh-groups:is([data-cols="3"],[data-cols="4"]){columns:3}}
@container ot-kh (min-width:76rem){.ot-kh .ot-kh-groups[data-cols="4"]{columns:4}}
@container ot-kh (max-width:27rem){.ot-kh-name{display:none}.ot-kh .ot-kh-soft:has(>.ot-kh-name){width:2rem;padding:0;font-size:1rem}.ot-kh-head{padding-inline:1rem .8rem}.ot-kh-body{padding-inline:.55rem}.ot-kh-badge{margin-inline-end:.15rem}}
@media(pointer:coarse){.ot-kh.ot-kh.ot-kh:not([data-dense]){--kh-row:2.75rem}}
@media(forced-colors:active){.ot-kh :is(.ot-kh-cap,.ot-kh-soft,.ot-kh-pick){border:1px solid ButtonText}.ot-kh-row[data-lit]{outline:2px solid Highlight}}
"#;

const FADE: &str = r#"@supports(animation-timeline:scroll()){.ot-kh:not([data-bare]) .ot-kh-veil .ot-kh-body{animation:ot-kh-a linear both,ot-kh-b linear both;animation-timeline:scroll(self);animation-range:0 1.5rem,calc(100% - 1.5rem) 100%;mask-image:linear-gradient(rgb(0 0 0/var(--kh-a)),#000 1.5rem calc(100% - 1.5rem),rgb(0 0 0/var(--kh-b)))}}
@keyframes ot-kh-a{from{--kh-a:1}to{--kh-a:0}}@keyframes ot-kh-b{from{--kh-b:0}to{--kh-b:1}}
"#;

const VEIL: &str = r#".ot-kh-veil{position:fixed;inset:0;z-index:2147483000;box-sizing:border-box;width:100%;height:100%;max-width:none;max-height:none;margin:0;padding:1rem;border:0;background:none;color:inherit;font-size:.875rem;font-weight:400;letter-spacing:normal;text-align:start;white-space:normal;overflow:hidden;overscroll-behavior:contain;place-items:center;grid-template-columns:minmax(0,1fr);grid-template-rows:minmax(0,1fr)}
.ot-kh-veil::backdrop{background:none}
.ot-kh-shade{position:absolute;inset:0;width:100%;height:100%;background:var(--kh-veil);opacity:0;transition:opacity .17s var(--kh-out);cursor:default;outline:none}.ot-kh[data-blur] .ot-kh-shade{backdrop-filter:blur(6px)}
.ot-kh-veilOPEN .ot-kh-shade{opacity:1;transition:opacity .26s}
.ot-kh-veil>.ot-kh-box{max-height:min(46rem,100%);box-shadow:inset 0 1px 0 var(--kh-top),0 1px 1px rgb(28 25 23/.06),0 12px 24px -12px var(--kh-far),0 48px 80px -32px var(--kh-far);opacity:0;scale:.965;translate:0 10px;transition:opacity .15s var(--kh-out),scale .17s var(--kh-out),translate .17s var(--kh-out)}
.ot-kh-veilOPEN>.ot-kh-box{opacity:1;scale:1;translate:0;transition:opacity .2s,scale .26s var(--kh-in),translate .26s var(--kh-in)}
.ot-kh[data-size=xs] .ot-kh-veil>.ot-kh-box{max-width:24rem}.ot-kh[data-size=sm] .ot-kh-veil>.ot-kh-box{max-width:28rem}.ot-kh[data-size=md] .ot-kh-veil>.ot-kh-box{max-width:34rem}.ot-kh[data-size=lg] .ot-kh-veil>.ot-kh-box{max-width:46rem}.ot-kh[data-size=xl] .ot-kh-veil>.ot-kh-box{max-width:64rem}
.ot-kh[data-top] .ot-kh-veil{align-items:start;padding-top:8vh}@media(min-width:640px){.ot-kh[data-shape=dialog][data-find]:not([data-center]) .ot-kh-veil{align-items:start;padding-top:max(1rem,min(12vh,50vh - 16rem))}}
html:has(.ot-kh-veilOPEN:not([data-peek])){overflow:hidden;scrollbar-gutter:stable}
@media(prefers-reduced-motion:reduce){.ot-kh-veil>.ot-kh-box{scale:1!important;translate:0!important;transition:opacity .15s!important}}
@media(max-width:639.9px){.ot-kh:not([data-center]) .ot-kh-veil{padding:2.5rem 0 0;align-items:end}.ot-kh:not([data-center]) .ot-kh-veil>.ot-kh-box{max-width:none!important;max-height:100%;border-width:1px 0 0;border-radius:var(--kh-r) var(--kh-r) 0 0;padding-bottom:env(safe-area-inset-bottom);opacity:1;scale:1;translate:0 100%;transition:translate .22s var(--kh-out)}.ot-kh:not([data-center]) .ot-kh-veilOPEN>.ot-kh-box{translate:0;transition:translate .38s var(--kh-in)}
@media(prefers-reduced-motion:reduce){.ot-kh:not([data-center]) .ot-kh-veil>.ot-kh-box{opacity:0;transition:opacity .15s!important}.ot-kh:not([data-center]) .ot-kh-veilOPEN>.ot-kh-box{opacity:1}}}
"#;

const VEIL_STATE: &str = ".ot-kh-veil:not([popover]){display:grid;visibility:hidden;pointer-events:none;transition:visibility 0s .22s}.ot-kh-veil.ot-kh-veil[data-open]{visibility:visible;pointer-events:auto;transition:none}.ot-kh-veil.ot-kh-veil[data-peek]{pointer-events:none}.ot-kh-veil.ot-kh-veil[data-peek] .ot-kh-shade{opacity:.45}\n";

const VEIL_POP: &str = r#".ot-kh-veil[popover]{display:none;transition:overlay .23s allow-discrete,display .23s allow-discrete}.ot-kh-veil[popover]:popover-open{display:grid}
@starting-style{.ot-kh-veil:popover-open .ot-kh-shade{opacity:0}.ot-kh-veil:popover-open>.ot-kh-box{opacity:0;scale:.965;translate:0 10px}}
@media(max-width:639.9px){@starting-style{.ot-kh:not([data-center]) .ot-kh-veil:popover-open>.ot-kh-box{opacity:1;scale:1;translate:0 100%}}}
"#;

const DRAWER: &str = r#".ot-kh.ot-kh[data-shape=drawer]{--kh-r:18px}.ot-kh.ot-kh[data-shape=drawer] .ot-kh-veil{padding:.6rem;place-items:stretch end}.ot-kh.ot-kh[data-shape=drawer][data-left] .ot-kh-veil{justify-items:start}
.ot-kh.ot-kh[data-shape=drawer] .ot-kh-veil>.ot-kh-box{max-width:27rem;max-height:100%;opacity:1;scale:1;translate:calc(100% + 1rem);transition:translate .22s var(--kh-out)}.ot-kh.ot-kh[data-shape=drawer][data-left] .ot-kh-veil>.ot-kh-box{translate:calc(-100% - 1rem)}.ot-kh.ot-kh[data-shape=drawer][data-size=sm] .ot-kh-veil>.ot-kh-box{max-width:22rem}.ot-kh.ot-kh[data-shape=drawer][data-size=lg] .ot-kh-veil>.ot-kh-box{max-width:36rem}.ot-kh.ot-kh[data-shape=drawer][data-size=xl] .ot-kh-veil>.ot-kh-box{max-width:48rem}
.ot-kh.ot-kh[data-shape=drawer] .ot-kh-veilOPEN>.ot-kh-box,.ot-kh.ot-kh[data-shape=drawer][data-left] .ot-kh-veilOPEN>.ot-kh-box{translate:0;transition:translate .38s var(--kh-in)}
@media(max-width:639.9px){.ot-kh.ot-kh[data-shape=drawer]:not([data-center]) .ot-kh-veil{padding:2.5rem 0 0}.ot-kh.ot-kh[data-shape=drawer]:not([data-center]) .ot-kh-veil>.ot-kh-box{align-self:end;translate:0 100%}.ot-kh.ot-kh[data-shape=drawer]:not([data-center]) .ot-kh-veilOPEN>.ot-kh-box{translate:0}}
"#;
const DRAWER_POP: &str = "@starting-style{.ot-kh.ot-kh[data-shape=drawer] .ot-kh-veil:popover-open>.ot-kh-box{opacity:1;scale:1;translate:calc(100% + 1rem)}.ot-kh.ot-kh[data-shape=drawer][data-left] .ot-kh-veil:popover-open>.ot-kh-box{translate:calc(-100% - 1rem)}}\n";

const POPOVER: &str = r#".ot-kh.ot-kh[data-shape=popover]{display:inline-block;position:relative;anchor-scope:--ot-kh;--kh-r:14px;--kh-row:2.125rem;--kh-u:1.375rem}.ot-kh-spot{display:inline-flex;anchor-name:--ot-kh}
.ot-kh.ot-kh[data-shape=popover] .ot-kh-head{padding:.8rem .6rem .5rem .95rem}.ot-kh.ot-kh[data-shape=popover] .ot-kh-title{font-size:.875rem}.ot-kh.ot-kh[data-shape=popover] .ot-kh-body{padding:.35rem .4rem .5rem}
@media(min-width:640px){.ot-kh.ot-kh[data-shape=popover] .ot-kh-shade{background:none}.ot-kh.ot-kh[data-shape=popover] .ot-kh-veil>.ot-kh-box{max-width:min(21rem,100vw - 1rem)}
@supports(anchor-scope:all) and (position-area:bottom){.ot-kh.ot-kh[data-shape=popover] .ot-kh-veil>.ot-kh-box{position:fixed;position-anchor:--ot-kh;position-area:bottom span-right;position-try-fallbacks:flip-inline,flip-block,flip-block flip-inline;width:21rem;max-height:min(28rem,100%);margin:6px 0;transform-origin:0 0;scale:.97;translate:0 -5px;transition:opacity .11s var(--kh-out),scale .11s var(--kh-out),translate .11s var(--kh-out)}.ot-kh.ot-kh[data-shape=popover] .ot-kh-veilOPEN>.ot-kh-box{scale:1;translate:0;transition:opacity .14s,scale .18s var(--kh-in),translate .18s var(--kh-in)}
@starting-style{.ot-kh.ot-kh[data-shape=popover] .ot-kh-veil:popover-open>.ot-kh-box{opacity:0;scale:.97;translate:0 -5px}}}
html:has(.ot-kh.ot-kh[data-shape=popover] .ot-kh-veilOPEN){overflow:visible;scrollbar-gutter:auto}}
"#;

const TOOLS: &str = r#".ot-kh-tools{display:flex;flex:none;flex-wrap:wrap;align-items:center;gap:.6rem;padding:0 1.25rem .75rem}
.ot-kh-find{position:relative;display:flex;flex:1 1 12rem;align-items:center;gap:.5rem;min-width:0;height:2.35rem;padding:0 .3rem 0 .75rem;border-radius:.7rem;background:var(--kh-wash);box-shadow:inset 0 0 0 1px var(--kh-line);transition:box-shadow .15s,background-color .15s}.ot-kh-find>.ot-kh-i{color:var(--kh-dim)}
.ot-kh-find:focus-within,.ot-kh-find[data-listen]{background:var(--kh-p);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--kh-h) 70%,transparent),0 0 0 3px color-mix(in oklab,var(--kh-h) 16%,transparent)}
.ot-kh .ot-kh-input{flex:1;min-width:0;height:100%;padding:0;outline:none;font-size:.875rem}.ot-kh-input::placeholder{color:var(--kh-dim);opacity:1}.ot-kh-heard{display:flex;flex:1;align-items:center;min-width:0}.ot-kh .ot-kh-ear[aria-pressed=true]{background:var(--kh-tint);color:var(--kh-deep)}
.ot-kh-ask{color:var(--kh-deep);font-size:.8125rem;font-weight:550;animation:ot-kh-ask 1.6s ease-in-out infinite}@keyframes ot-kh-ask{50%{opacity:.55}}
.ot-kh-segs{position:relative;display:inline-flex;flex:none;gap:2px;padding:3px;border-radius:.7rem;background:var(--kh-wash);box-shadow:inset 0 0 0 1px var(--kh-line)}.ot-kh-seg{position:relative;display:inline-flex;align-items:center;gap:.4em;height:1.78rem;padding:0 .7rem;border-radius:.5rem;color:var(--kh-dim);font-size:.75rem;font-weight:550;cursor:pointer;transition:color .15s}.ot-kh-seg>*{position:relative}.ot-kh-seg>.ot-kh-pill{position:absolute;inset:0;width:100%;border-radius:inherit;background:var(--kh-p);box-shadow:0 0 0 1px var(--kh-line),0 1px 3px rgb(28 25 23/.14);opacity:0;transition:opacity .18s}.ot-kh-seg:has(:focus-visible){outline:2px solid var(--kh-h);outline-offset:1px}
.ot-kh .ot-kh-seg:has(:checked){color:var(--kh-m)}.ot-kh .ot-kh-seg:has(:checked)>.ot-kh-pill{opacity:1}
.ot-kh[data-os=a] .ot-kh-segs:not(:has(:checked))>[data-os=a],.ot-kh[data-os=b] .ot-kh-segs:not(:has(:checked))>[data-os=b]{color:var(--kh-m)}.ot-kh[data-os=a] .ot-kh-segs:not(:has(:checked))>[data-os=a]>.ot-kh-pill,.ot-kh[data-os=b] .ot-kh-segs:not(:has(:checked))>[data-os=b]>.ot-kh-pill{opacity:1}
.ot-kh:not([data-os]) .ot-kh-segs:not(:has(:checked)) .ot-kh-pill{opacity:1;clip-path:inset(-5px 0);font-family:Zapfino,"Times New Roman",serif}.ot-kh:not([data-os]) .ot-kh-segs:not(:has(:checked))>[data-os=a]>.ot-kh-pill{max-width:clamp(0px,calc((1ch - .85em)*999),100%)}.ot-kh:not([data-os]) .ot-kh-segs:not(:has(:checked))>[data-os=b]>.ot-kh-pill{max-width:clamp(0px,calc((.85em - 1ch)*999),100%)}
.ot-kh.ot-kh:has(.ot-kh-sys input[value=a]:checked) .ot-kh-cap>.ot-kh-os[data-os=a],.ot-kh.ot-kh:has(.ot-kh-sys input[value=b]:checked) .ot-kh-cap>.ot-kh-os[data-os=b]{max-width:9em}.ot-kh.ot-kh:has(.ot-kh-sys input[value=a]:checked) .ot-kh-cap>.ot-kh-os[data-os=b],.ot-kh.ot-kh:has(.ot-kh-sys input[value=b]:checked) .ot-kh-cap>.ot-kh-os[data-os=a]{max-width:0}
@container ot-kh (max-width:27rem){.ot-kh-tools{padding-inline:1rem}}
@media(max-width:639.9px){.ot-kh .ot-kh-input{font-size:1rem}}
@media(prefers-reduced-motion:reduce){.ot-kh-ask{animation:none}}
"#;

const TABS: &str = r#".ot-kh-tabs{position:relative;display:flex;flex:none;gap:.15rem;margin:0 1.25rem .5rem;padding-bottom:.5rem;border-bottom:1px solid var(--kh-line);overflow-x:auto;scrollbar-width:none;anchor-scope:--ot-kh-tab}.ot-kh-tab{position:relative;z-index:1;display:inline-flex;flex:none;align-items:center;gap:.4rem;height:1.9rem;padding:0 .7rem;border-radius:.55rem;color:var(--kh-dim);font-size:.8125rem;font-weight:550;white-space:nowrap;cursor:pointer;transition:color .15s,background-color .15s}.ot-kh-tab:hover{color:var(--kh-m)}
.ot-kh .ot-kh-tab:has(:checked){background:var(--kh-line);color:var(--kh-m);anchor-name:--ot-kh-tab}.ot-kh-tab:has(:focus-visible){outline:2px solid var(--kh-h);outline-offset:-2px}.ot-kh-count{color:var(--kh-dim);font-size:.6875rem;font-variant-numeric:tabular-nums}
@supports(anchor-scope:all){.ot-kh .ot-kh-tab:has(:checked){background:none}.ot-kh-tabs::before{content:"";position:absolute;position-anchor:--ot-kh-tab;top:anchor(top);right:anchor(right);bottom:anchor(bottom);left:anchor(left);border-radius:.55rem;background:var(--kh-line);transition:left .3s var(--kh-in),right .3s var(--kh-in)}}
@container ot-kh (max-width:27rem){.ot-kh-tabs{margin-inline:1rem}}
"#;

const EDIT: &str = r#".ot-kh-edit{display:inline-flex;flex:none;align-items:center;gap:.25rem;max-width:66%}.ot-kh-pick{display:inline-flex;align-items:center;gap:.5rem;min-height:2rem;padding:.15rem .3rem .15rem .5rem;border-radius:.6rem;box-shadow:inset 0 0 0 1px transparent;transition:background-color .15s,box-shadow .15s}.ot-kh-pick .ot-kh-set{max-width:none}.ot-kh .ot-kh-pick:hover{background:var(--kh-wash);box-shadow:inset 0 0 0 1px var(--kh-line)}.ot-kh-pen{color:var(--kh-dim);font-size:.8125rem;opacity:.6;transition:opacity .15s}.ot-kh-pick:hover .ot-kh-pen{opacity:1}
.ot-kh-take{display:inline-flex;flex:none;align-items:center;gap:.5rem;min-height:2rem;padding:0 .65rem;border-radius:.6rem;background:var(--kh-p);box-shadow:inset 0 0 0 1.5px var(--kh-h),0 0 0 4px color-mix(in oklab,var(--kh-h) 16%,transparent);animation:ot-kh-take .3s var(--kh-spring)}@keyframes ot-kh-take{from{scale:.94;opacity:.4}}.ot-kh-take[data-bad]{box-shadow:inset 0 0 0 1.5px var(--kh-bad),0 0 0 4px color-mix(in oklab,var(--kh-bad) 14%,transparent);animation:ot-kh-no .34s}.ot-kh-take[data-bad] .ot-kh-dot{display:none}@keyframes ot-kh-no{25%{translate:-4px}50%{translate:4px}75%{translate:-2px}}
.ot-kh-dot{width:.5rem;height:.5rem;border-radius:50%;background:#dc2626;animation:ot-kh-ask 1.2s ease-in-out infinite}
.ot-kh-row[data-take]{background:var(--kh-wash)}.ot-kh-take .ot-kh-set{max-width:none;flex-wrap:nowrap}
.ot-kh-maps{display:inline-flex;gap:.3rem}.ot-kh-area{box-sizing:border-box;width:100%;padding:.7rem .85rem;border-radius:.75rem;background:var(--kh-wash);box-shadow:inset 0 0 0 1px var(--kh-line);font:.8125rem/1.6 ui-monospace,monospace;resize:vertical}.ot-kh-import{display:grid;gap:.6rem;padding:.2rem .1rem 1.25rem}.ot-kh-import>.ot-kh-acts{justify-content:end}
@media(prefers-reduced-motion:reduce){.ot-kh :is(.ot-kh-take,.ot-kh-dot){animation:none}}
"#;

const MORE: &str = r#".ot-kh .ot-kh-mini{height:1.75rem;padding:0 .6rem;border-radius:.5rem;background:var(--kh-p);box-shadow:inset 0 0 0 1px var(--kh-line);color:var(--kh-m);font-size:.75rem}.ot-kh .ot-kh-mini:hover{background:color-mix(in oklab,var(--kh-m) 6%,var(--kh-p))}.ot-kh .ot-kh-sure{background:var(--kh-m);color:var(--kh-p)}.ot-kh .ot-kh-sure:hover{background:color-mix(in oklab,var(--kh-m) 86%,var(--kh-p))}
.ot-kh-acts{display:flex;flex-wrap:wrap;align-items:center;gap:.5rem}
.ot-kh-warn{position:relative;display:flex;flex-wrap:wrap;align-items:center;gap:.4rem;padding:.15rem .6rem .5rem;color:var(--kh-warn);font-size:.75rem;line-height:1.4;animation:ot-kh-rise .22s var(--kh-in)}.ot-kh-warn[data-bad]{color:var(--kh-bad)}.ot-kh-say{flex:1 1 0;min-width:min(9rem,70%)}.ot-kh-pair{display:inline-flex;flex:none;gap:.35rem;margin-inline-start:auto}@keyframes ot-kh-rise{from{opacity:0;translate:0 -4px}}
.ot-kh-note{display:inline-flex;flex-wrap:wrap;align-items:center;gap:.5rem;font-weight:550;animation:ot-kh-rise .22s var(--kh-in)}.ot-kh-note[data-as=good]{color:var(--kh-good)}.ot-kh-note[data-as=bad]{color:var(--kh-bad)}
.ot-kh-used{color:var(--kh-dim);font-size:.6875rem;font-variant-numeric:tabular-nums}.ot-kh-known{display:inline-flex;color:var(--kh-good)}.ot-kh-known>svg{width:.85rem;height:.85rem}
.ot-kh-tip{display:flex;flex-wrap:wrap;align-items:center;gap:.4rem .55rem;margin-bottom:1rem!important;padding:.6rem .8rem!important;border-radius:.8rem;background:var(--kh-tint);color:var(--kh-m);font-size:.8125rem}.ot-kh-tip>.ot-kh-i{color:var(--kh-deep)}
@media(prefers-reduced-motion:reduce){.ot-kh :is(.ot-kh-warn,.ot-kh-note){animation:none}}
"#;

const QUIZ: &str = r#".ot-kh-quiz{display:grid;justify-items:center;gap:.9rem;padding:.75rem .5rem 1rem;text-align:center}.ot-kh-steps{display:flex;gap:4px;width:min(20rem,100%);padding-bottom:.9rem}.ot-kh-steps>i{flex:1;height:4px;border-radius:9px;background:var(--kh-line);transition:background-color .3s}.ot-kh-steps>[data-as=done]{background:var(--kh-good)}.ot-kh-steps>[data-as=weak]{background:var(--kh-warn)}.ot-kh-steps>[data-as=now]{background:color-mix(in oklab,var(--kh-m) 45%,transparent)}
.ot-kh-eyebrow{color:var(--kh-dim);font-size:.8125rem}.ot-kh .ot-kh-quiz-title{margin-top:-.7rem;font-size:1.375rem;font-weight:640;letter-spacing:-.022em;line-height:1.25;text-wrap:balance;animation:ot-kh-next .32s var(--kh-in)}@keyframes ot-kh-next{from{opacity:0;translate:0 8px}}
.ot-kh-big{--kh-u:2.9rem;justify-content:center;gap:.6rem;max-width:100%;padding:.6rem 0}.ot-kh-big .ot-kh-chord{gap:.45rem}.ot-kh-big .ot-kh-cap{font-size:1.05rem;border-radius:.7rem}.ot-kh-blank{border-style:dashed;background:none;box-shadow:none}.ot-kh-quiz[data-flash=bad] .ot-kh-big{animation:ot-kh-no2 .34s}@keyframes ot-kh-no2{25%{translate:-6px}50%{translate:6px}75%{translate:-3px}}
.ot-kh-quiz .ot-kh-chord[data-done]>.ot-kh-cap{border-color:var(--kh-good);background:color-mix(in oklab,var(--kh-good) 14%,var(--kh-p));box-shadow:0 0 0 3px color-mix(in oklab,var(--kh-good) 18%,transparent);color:var(--kh-good)}
.ot-kh-verdict{display:inline-flex;align-items:center;gap:.4em;min-height:1.4rem;color:var(--kh-dim);font-size:.8125rem;font-weight:550;font-variant-numeric:tabular-nums}.ot-kh-verdict[data-as=good]{color:var(--kh-good)}.ot-kh-verdict[data-as=bad]{color:var(--kh-bad)}
.ot-kh-score{position:relative;display:grid;place-items:center;width:6.5rem;height:6.5rem}.ot-kh-score svg{position:absolute;inset:0;width:100%;height:100%;rotate:-90deg;fill:none;stroke:var(--kh-line);stroke-width:7}.ot-kh-arc{stroke:var(--kh-good);stroke-linecap:round;animation:ot-kh-arc .9s var(--kh-in)}@keyframes ot-kh-arc{from{stroke-dasharray:0 214}}.ot-kh-num{font-size:1.75rem;font-weight:680;letter-spacing:-.03em;font-variant-numeric:tabular-nums}.ot-kh-num>span{color:var(--kh-dim);font-size:.95rem;font-weight:550}.ot-kh .ot-kh-score+.ot-kh-quiz-title{margin-top:0;font-size:1.05rem}
.ot-kh-weak{width:min(24rem,100%);text-align:start}
@media(prefers-reduced-motion:reduce){.ot-kh :is(.ot-kh-quiz-title,.ot-kh-big,.ot-kh-arc){animation:none!important}}
"#;

const BOARD: &str = r#".ot-kh-board{display:grid;gap:.85rem;padding:.15rem 0 1.35rem}.ot-kh-layers{display:flex;flex-wrap:wrap;justify-content:center;gap:.35rem}.ot-kh .ot-kh-layer{--kh-u:1.25rem;height:2rem;padding:0 .6rem;color:var(--kh-dim);font-size:.75rem}.ot-kh .ot-kh-layer:hover{background:var(--kh-wash)}.ot-kh .ot-kh-layer[aria-pressed=true]{background:var(--kh-line);color:var(--kh-m)}.ot-kh-layer .ot-kh-set{max-width:none}
.ot-kh-board .ot-kc-c.ot-kc-noted[data-lit]:hover{z-index:4}
.ot-kh .ot-kh-board .ot-kc-c[data-lit]:not([data-on]){color:var(--kh-deep)}.ot-kh .ot-kh-board .ot-kc-c[data-lit]:not([data-on])::after{opacity:.24}
@media(max-width:639.9px){.ot-kh-board{padding-inline:.4rem}}
"#;

const BAR: &str = r#".ot-kh-strip{position:relative;display:flex;align-items:center;gap:.75rem;box-sizing:border-box;width:100%;min-width:0;padding:.4rem .55rem;border:1px solid var(--kh-line);border-radius:14px;background:var(--kh-p);box-shadow:inset 0 1px 0 var(--kh-top),0 1px 2px rgb(28 25 23/.05);color:var(--kh-dim);font-size:.8125rem;line-height:1.3}.ot-kh{--kh-bar:2rem}
.ot-kh-bits{display:flex;flex:1;flex-wrap:wrap;gap:0 .15rem;min-width:0;height:var(--kh-bar);overflow:hidden}.ot-kh-bit{display:flex;align-items:center;gap:.5rem;height:var(--kh-bar);padding:0 .55rem;border-radius:9px;white-space:nowrap;transition:background-color .2s,color .2s}.ot-kh-bit>.ot-kh-set,.ot-kh-bit-go>.ot-kh-set{max-width:none;flex-wrap:nowrap}.ot-kh-bit[data-lit]{background:var(--kh-tint);color:var(--kh-m)}.ot-kh-bit[data-scope]{color:var(--kh-m);animation:ot-kh-bit .28s var(--kh-in)}@keyframes ot-kh-bit{from{opacity:0;translate:0 6px}}
.ot-kh-bit:has(.ot-kh-bit-go){padding:0}.ot-kh-bit-go{display:flex;align-items:center;gap:.5rem;height:100%;padding:0 .55rem!important;border-radius:9px;transition:background-color .15s,color .15s}.ot-kh .ot-kh-bit-go:hover{background:var(--kh-wash);color:var(--kh-m)}.ot-kh .ot-kh-bit-go:focus-visible{outline-offset:-2px}
.ot-kh[data-float] .ot-kh-strip{position:fixed;bottom:max(1rem,env(safe-area-inset-bottom));left:50%;z-index:60;width:max-content;max-width:calc(100% - 2rem);translate:-50%;box-shadow:inset 0 1px 0 var(--kh-top),0 1px 1px rgb(28 25 23/.06),0 10px 20px -10px var(--kh-far),0 30px 56px -24px var(--kh-far)}
@media(prefers-reduced-motion:reduce){.ot-kh .ot-kh-bit{animation:none}}
"#;

const GUIDE: &str = r#".ot-kh-guide{position:fixed;bottom:max(1.25rem,env(safe-area-inset-bottom));left:50%;z-index:2147483000;box-sizing:border-box;width:max-content;max-width:min(40rem,calc(100% - 2rem));padding:.8rem 1rem .9rem;border:1px solid var(--kh-line);border-radius:16px;background:var(--kh-p);box-shadow:inset 0 1px 0 var(--kh-top),0 1px 1px rgb(28 25 23/.06),0 12px 24px -12px var(--kh-far),0 40px 72px -28px var(--kh-far);color:var(--kh-m);font-size:.8125rem;translate:-50%;overflow:hidden;animation:ot-kh-guide .2s var(--kh-in)}@keyframes ot-kh-guide{from{opacity:0;translate:-50% 8px;scale:.98}}
.ot-kh-guide-head{display:flex;align-items:center;gap:.45rem;padding-bottom:.6rem}.ot-kh-guide ul{display:grid;grid-template-columns:repeat(auto-fit,minmax(9.5rem,1fr));gap:.35rem 1.25rem;min-width:min(20rem,70vw)}.ot-kh-guide li{display:flex;align-items:center;gap:.6rem;min-height:1.75rem}.ot-kh-guide .ot-kh-set{max-width:none;flex-wrap:nowrap}
.ot-kh-time{position:absolute;right:0;bottom:0;left:0;height:2px;background:var(--kh-h);transform-origin:0 50%;animation:ot-kh-time var(--kh-wait,1.5s) linear forwards}@keyframes ot-kh-time{to{scale:0 1}}
@media(prefers-reduced-motion:reduce){.ot-kh .ot-kh-guide{animation:none}}
"#;

const HINTS: &str = r#".ot-kh-bubble{position:fixed;z-index:2147483000;display:none;padding:.22rem;border-radius:.6rem;background:var(--kh-p);box-shadow:0 0 0 1px var(--kh-line),0 6px 16px -4px var(--kh-far);pointer-events:none;animation:ot-kh-pop .24s var(--kh-spring)}.ot-kh-bubble .ot-kh-set{max-width:none;flex-wrap:nowrap}@keyframes ot-kh-pop{from{opacity:0;scale:.7}}
@supports(position-area:bottom){.ot-kh-bubble{display:block;position-area:bottom;margin-top:-.55rem;position-try-fallbacks:flip-block;position-visibility:anchors-visible}}
@media(prefers-reduced-motion:reduce){.ot-kh-bubble{animation:none}}
"#;

const PRINT: &str = r#"@media print{html:has(.ot-kh-veilOPEN){overflow:visible;scrollbar-gutter:auto}html:has(.ot-kh-veilOPEN) body *:not(:has(.ot-kh-veilOPEN),.ot-kh-veilOPEN,.ot-kh-veilOPEN *){display:none!important}html body *:has(.ot-kh-veilOPEN){position:static!important;display:block!important;max-width:none!important;margin:0!important;padding:0!important;border:0!important;background:none!important;overflow:visible!important}.ot-kh .ot-kh-veilOPEN{position:static;display:block;height:auto;padding:0;overflow:visible}
.ot-kh.ot-kh:has(.ot-kh-veilOPEN){--kh-p:#fff!important;--kh-m:#1c1917!important;--kh-dim:#57534e!important;--kh-mix:#1c1917!important;--kh-part:58%!important;--kh-line:rgb(28 25 23/.14)!important;--kh-c1:#fff!important;--kh-c2:#fff!important;--kh-cl:#a8a29e!important;--kh-ct:#1c1917!important}.ot-kh .ot-kh-veilOPEN>.ot-kh-box{position:static;width:100%;max-width:none!important;max-height:none;border:0;box-shadow:none}
.ot-kh :is(.ot-kh-shade,.ot-kh-tools,.ot-kh-tabs,.ot-kh-btn,.ot-kh-foot,.ot-kh-tip,.ot-kh-guide){display:none!important}.ot-kh.ot-kh .ot-kh-veil .ot-kh-body{overflow:visible;mask:none;animation:none}.ot-kh .ot-kh-groups{columns:2}.ot-kh .ot-kh-cap{print-color-adjust:exact;box-shadow:none}.ot-kh .ot-kh-row{min-height:0}}
"#;

const FIELD: &str = ":is(input:not([type=button],[type=submit],[type=reset],[type=image],[type=checkbox],[type=radio],[type=range],[type=color],[type=file]),textarea,select,[contenteditable]:not([contenteditable=false]),[role=textbox]):focus";
const CODE: &str = "input:is([type=password],[autocomplete*=password],[autocomplete=one-time-code],[autocomplete^=cc-]):focus";
const PUSH: &str = ":is(a[href],button,summary,input,[role=button],[role=menuitem],[role=option],[role=tab],[role=slider]):focus";
const BUSY: &str = ":focus-visible:not(.ot-kh-catch,[id^=kbdhelp-][id$=-go])";
const COVER: &str = ":is(dialog:modal,:popover-open:not([popover=manual]):is([role=dialog],[role=alertdialog],[role=menu],[role=listbox]),:popover-open:not([popover=manual]) :is([role=dialog],[role=alertdialog],[role=menu],[role=listbox]),[data-open]:not([data-peek])>[aria-modal=true],:is([aria-modal=true],[role=menu],[role=menubar],[role=listbox],[role=tree]):focus-within)";
const WITHIN: &str = ":is(dialog,[role=dialog],[role=alertdialog],[role=menu],[popover]) *";

fn eyes() -> String {
    let mut css = String::from("@keyframes ot-kh-see{to{outline-color:transparent}}.ot-kh-eye{position:fixed;top:0;left:0;width:1px;height:1px;opacity:0;pointer-events:none;animation:ot-kh-see 1ms!important}.ot-kh-catch{position:fixed;top:50%;left:50%;width:1px;height:1px;opacity:0;outline:none;pointer-events:none}\n");
    for (name, wanted) in [("type", FIELD), ("code", CODE), ("push", PUSH), ("busy", BUSY)] {
        css.push_str(&format!("html:not(:has({wanted})) .ot-kh-eye[data-eye={name}1],html:has({wanted}) .ot-kh-eye[data-eye={name}0]{{animation:none!important}}\n"));
    }
    css.push_str(&format!("html:not(:has({COVER})) .ot-kh-eye[data-eye=veil1],.ot-kh-eye[data-eye=veil1]:is({WITHIN}),html:has({COVER}) .ot-kh-eye:is([data-eye=veil0],[data-eye=free]):not({WITHIN}),html:has({FIELD}) .ot-kh-eye[data-eye=free],html:not(:has({FIELD})):not(:has({COVER})) .ot-kh-eye[data-eye=shut],html:not(:has({FIELD})) .ot-kh-eye[data-eye=shut]:is({WITHIN}){{animation:none!important}}\n"));
    css
}

fn skin(name: &str) -> &'static str {
    match name {
        "glass" => ".ot-kh[data-skin=glass] :is(.ot-kh-box,.ot-kh-strip,.ot-kh-guide){background:color-mix(in oklab,var(--kh-p) 78%,transparent);backdrop-filter:blur(28px) saturate(1.7);box-shadow:inset 0 1px 0 color-mix(in oklab,#fff 34%,transparent),inset 0 0 0 1px rgb(255 255 255/.12),0 24px 60px -24px var(--kh-far)}.ot-kh[data-skin=glass]{--kh-dim:color-mix(in oklab,var(--kh-m) 78%,transparent)}\n",
        "terminal" => ".ot-kh.ot-kh[data-skin=terminal]{--kh-p:#0a0f0b;--kh-m:#d1fadf;--kh-dim:#86c79a;--kh-mix:#fff;--kh-part:56%;--kh-h:#22c55e;--kh-line:rgb(74 222 128/.2);--kh-wash:rgb(74 222 128/.07);--kh-c1:#0f1a12;--kh-c2:#0f1a12;--kh-cl:#2f7d4a;--kh-cd:#14532d;--kh-ct:#86efac;--kh-top:transparent;--kh-far:rgb(0 0 0/.8);--kh-good:#4ade80;--kh-bad:#fca5a5;--kh-warn:#fcd34d;--kh-r:8px}.ot-kh[data-skin=terminal] :is(.ot-kh-box,.ot-kh-strip,.ot-kh-guide,.ot-kh-cap,.ot-kh-cap :not(.ot-kh-os),input){font-family:ui-monospace,SFMono-Regular,Menlo,monospace}.ot-kh[data-skin=terminal] .ot-kh-group-name>:first-child::before{content:\"# \"}.ot-kh[data-skin=terminal] .ot-kh-cap{border-radius:3px;box-shadow:none}\n",
        "neon" => ".ot-kh.ot-kh[data-skin=neon]{--kh-p:#0d0a16;--kh-m:#faf8ff;--kh-dim:#b3a9cf;--kh-mix:#fff;--kh-part:56%;--kh-line:rgb(255 255 255/.12);--kh-wash:rgb(255 255 255/.05);--kh-c1:#1a1429;--kh-c2:#140f20;--kh-cl:color-mix(in oklab,var(--kh-h) 62%,#fff 6%);--kh-cd:transparent;--kh-ct:#fff;--kh-top:rgb(255 255 255/.06);--kh-far:rgb(0 0 0/.8);--kh-good:#34d399;--kh-bad:#fca5a5;--kh-warn:#fcd34d}.ot-kh[data-skin=neon] .ot-kh-cap{box-shadow:0 0 10px -3px var(--kh-h),inset 0 0 8px -5px var(--kh-h)}.ot-kh[data-skin=neon] :is(.ot-kh-box,.ot-kh-strip,.ot-kh-guide){border-color:color-mix(in oklab,var(--kh-h) 45%,transparent);box-shadow:0 0 0 1px color-mix(in oklab,var(--kh-h) 18%,transparent),0 24px 80px -30px var(--kh-h)}\n",
        "paper" => ".ot-kh.ot-kh[data-skin=paper]{--kh-p:#fbf7ec;--kh-m:#292118;--kh-dim:#665a48;--kh-mix:#1c1917;--kh-part:58%;--kh-line:rgb(68 50 24/.16);--kh-wash:rgb(68 50 24/.05);--kh-c1:#fffdf6;--kh-c2:#f3ecdb;--kh-cl:#c9bb9d;--kh-cd:#b8a886;--kh-ct:#3d3323;--kh-top:rgb(255 255 255/.8);--kh-far:rgb(68 50 24/.4);--kh-good:#166534;--kh-bad:#991b1b;--kh-warn:#854d0e;--kh-r:6px}.ot-kh[data-skin=paper] :is(.ot-kh-title,.ot-kh-group-name){font-family:ui-serif,Georgia,serif}.ot-kh[data-skin=paper] .ot-kh-group-name{font-size:.875rem;font-style:italic}.ot-kh[data-skin=paper] .ot-kh-row+.ot-kh-row{border-top:1px dashed var(--kh-line)}.ot-kh[data-skin=paper] :is(.ot-kh-row,.ot-kh-line){border-radius:0}\n",
        "mech" => ".ot-kh[data-skin=mech] .ot-kh-cap{height:calc(var(--kh-u)*1.12);padding-bottom:.18em;border:0;border-radius:.4em;box-shadow:inset 0 -.24em 0 color-mix(in oklab,var(--kh-cd) 80%,#000 12%),inset 0 0 0 1px var(--kh-cl),0 2px 4px -1px rgb(28 25 23/.3)}.ot-kh[data-skin=mech] .ot-kh-chord>.ot-kh-cap:last-child{background:var(--kh-h);color:#fff;box-shadow:inset 0 -.24em 0 rgb(0 0 0/.24),0 2px 4px -1px rgb(28 25 23/.3);--kh-h:#c2410c}.ot-kh[data-skin=mech] :is(.ot-kh-chord[data-done],.ot-kh-row[data-lit])>.ot-kh-cap{translate:0 2px}\n",
        "clay" => ".ot-kh[data-skin=clay] .ot-kh-cap{border:0;border-radius:.7em;background:color-mix(in oklab,var(--kh-h) 15%,var(--kh-p));color:var(--kh-deep);box-shadow:inset 0 -3px 5px color-mix(in oklab,var(--kh-h) 22%,transparent),inset 0 2px 3px var(--kh-top),0 3px 6px -3px color-mix(in oklab,var(--kh-h) 50%,transparent)}.ot-kh[data-skin=clay]{--kh-r:28px}.ot-kh[data-skin=clay] :is(.ot-kh-row,.ot-kh-line){border-radius:16px}\n",
        _ => "",
    }
}

pub fn sheet(kit: &Kit) -> String {
    let p = &kit.p;
    let open = if kit.rich { "[data-open]" } else { ":popover-open" };
    let hangs = kit.shape.hangs();
    let mut css = String::from(BASE);
    if hangs {
        css.push_str(FADE);
        css.push_str(VEIL);
        css.push_str(if kit.rich { VEIL_STATE } else { VEIL_POP });
        css.push_str(PRINT);
    }
    if kit.shape == Shape::Drawer {
        css.push_str(DRAWER);
        if !kit.rich {
            css.push_str(DRAWER_POP);
        }
    }
    if kit.shape == Shape::Popover {
        css.push_str(POPOVER);
    }
    if kit.shape == Shape::Bar {
        css.push_str(BAR);
    }
    if p.searches() || p.has("systems") || p.has("edit") {
        css.push_str(TOOLS);
    }
    if kit.has_tabs() {
        css.push_str(TABS);
        for at in (1..=kit.names().len().min(24)).filter(|_| !kit.rich) {
            css.push_str(&format!(".ot-kh:has(.ot-kh-tab>input[data-t=\"{at}\"]:checked) .ot-kh-group:not([data-t=\"{at}\"]){{display:none}}"));
        }
        css.push('\n');
    }
    if p.has("edit") {
        css.push_str(EDIT);
    }
    if kit.rich {
        css.push_str(MORE);
    }
    if p.has("practice") {
        css.push_str(QUIZ);
    }
    if p.board_name().is_some() {
        css.push_str(BOARD);
    }
    if p.has("guide") {
        css.push_str(GUIDE);
    }
    if p.has("hints") {
        css.push_str(HINTS);
    }
    let mut colors = "";
    if let Some(name) = super::cheat::SKINS.into_iter().find(|name| p.has(name)) {
        let (own, rest) = skin(name).split_at(if skin(name).starts_with(".ot-kh.ot-kh") { skin(name).find('}').map_or(0, |end| end + 1) } else { 0 });
        colors = own;
        css.push_str(rest);
    }
    let eyes = if kit.rich { eyes() } else { String::new() };
    format!("{PROPS}@layer components{{{}}}\n{colors}\n{eyes}", css.replace("OPEN", open))
}
