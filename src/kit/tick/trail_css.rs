const BASE: &str = r#".ot-bc{--bc-ink:#1c1917;--bc-now:var(--o-a-ink);--bc-dim:#57534e;--bc-mark:#a8a29e;--bc-line:rgb(28 25 23/.12);--bc-wash:rgb(28 25 23/.065);--bc-p:#fff;--bc-lit:rgb(255 255 255/.9);--bc-r:.75rem;--bc-in:.5rem;position:relative;display:block;min-width:0;max-width:100%;font-size:.875rem;line-height:1.5;color:var(--bc-dim)}
.ot-bc[data-size=xs]{font-size:.75rem}.ot-bc[data-size=lg]{font-size:1rem}.ot-bc[data-size=xl]{font-size:1.125rem}
.ot-bc[data-round=none]{--bc-r:0px;--bc-in:0px}.ot-bc[data-round=sm]{--bc-r:.375rem;--bc-in:.25rem}.ot-bc[data-round=md]{--bc-r:.5rem;--bc-in:.375rem}.ot-bc[data-round=xl]{--bc-r:1rem;--bc-in:.75rem}.ot-bc[data-round=full]{--bc-r:99px;--bc-in:99px}
.ot-bc[data-row]{display:flex;align-items:center;gap:.5em}.ot-bc[data-full]{width:100%}.ot-bc[data-row]>.ot-bc-l{flex:0 1 auto}.ot-bc[data-full]>.ot-bc-l{flex:1 1 auto}
.ot-bc-l{display:flex;flex-wrap:wrap;align-items:center;gap:.2em .1em;min-width:0;margin:0;padding:0;list-style:none}.ot-bc[data-flow=line]>.ot-bc-l{flex-wrap:nowrap}
.ot-bc-i,.ot-bc-m{display:inline-flex;align-items:center;gap:.1em;min-width:0;max-width:100%;transition:opacity .2s}.ot-bc[data-flow=line]>.ot-bc-l>.ot-bc-i{flex:0 4 auto}.ot-bc[data-flow=line]>.ot-bc-l>:is(.ot-bc-i[data-last],.ot-bc-i:first-child){flex-shrink:1}.ot-bc-m{flex:none}
.ot-bc-a{position:relative;display:inline-flex;align-items:center;gap:.4em;min-width:0;max-width:100%;margin:0;padding:.14em .4em;border:0;border-radius:var(--bc-in);background:none;color:inherit;font:inherit;text-align:start;text-decoration:none;transition:color .16s,background-color .16s,box-shadow .16s}
.ot-bc-l>.ot-bc-i:first-child>.ot-bc-a{margin-inline-start:-.4em}.ot-bc:is([data-shape],[data-paint],[data-box],[data-skin])>.ot-bc-l>.ot-bc-i:first-child>.ot-bc-a{margin-inline-start:0}
:is(a,button).ot-bc-a{cursor:pointer}:is(a,button).ot-bc-a:hover{color:var(--bc-ink);background:var(--bc-wash)}:is(a,button).ot-bc-a:active{background:var(--bc-line)}
.ot-bc :is(.ot-bc-a,.ot-bc-v,.ot-bc-k,.ot-bc-u,.ot-bc-r):focus-visible{outline:2px solid var(--bc-focus,var(--o-a));outline-offset:1px}
.ot-bc-n{color:var(--bc-now);font-weight:600}.ot-bc-a[data-off]{opacity:.55;cursor:not-allowed}
.ot-bc-t{display:inline-flex;min-width:0;white-space:nowrap}.ot-bc-h{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:pre}.ot-bc-z{flex:none;white-space:pre}
.ot-bc :is(.ot-bc-a,.ot-bc-r,.ot-bc-u,.ot-bc-k,.ot-bc-v,.ot-bc-g) svg{display:block;flex:none;width:1.1em;height:1.1em}.ot-bc-g{display:inline-flex;flex:none}
.ot-bc-f{display:inline-grid;place-items:center;flex:none;width:1.45em;height:1.45em;border-radius:.4em;object-fit:cover;background:var(--o-a-soft);color:var(--o-a-ink);font-size:1em;font-weight:650;line-height:1}span.ot-bc-f>b{font-size:.62em;font-weight:inherit}
.ot-bc-d{flex:none;width:.55em;height:.55em;border-radius:99px;background:var(--o-a);box-shadow:0 0 0 .2em var(--o-a-soft)}
.ot-bc-b{flex:none;padding:.05em .5em;border-radius:99px;background:var(--o-a-soft);color:var(--o-a-ink);font-size:.78em;font-weight:600;line-height:1.5}
.ot-bc-s{display:inline-flex;flex:none;align-items:center;justify-content:center;min-width:1em;color:var(--bc-mark);user-select:none;transition:translate .2s cubic-bezier(.22,1,.36,1),color .2s}.ot-bc-s svg{width:1em;height:1em}.ot-bc-s:dir(rtl) svg{scale:-1 1}
.ot-bc-v,.ot-bc-k{position:relative;display:inline-grid;place-items:center;flex:none;width:1.7em;height:1.7em;margin:0;padding:0;border:0;border-radius:var(--bc-in);background:none;color:inherit;font:inherit;cursor:pointer;transition:color .16s,background-color .16s,scale .16s}.ot-bc-v{margin-inline-start:-.3em}
:is(.ot-bc-v,.ot-bc-k,.ot-bc-u):hover{color:var(--bc-ink);background:var(--bc-wash)}:is(.ot-bc-v,.ot-bc-k):active{scale:.92}.ot-bc-v svg,.ot-bc-c svg{transition:rotate .2s cubic-bezier(.22,1,.36,1)}.ot-bc-c{display:inline-flex;opacity:.65}
li:has(>.ot-bc-p:popover-open)>.ot-bc-o{color:var(--bc-ink);background:var(--bc-wash)}.ot-bc-i:has(>.ot-bc-p:popover-open)>.ot-bc-v svg,.ot-bc-i:has(>.ot-bc-p:popover-open)>.ot-bc-a>.ot-bc-c svg{rotate:180deg}
.ot-bc-m>.ot-bc-v{margin-inline-start:0}.ot-bc-x{display:inline-flex;flex:none;align-items:center;gap:.4em}.ot-bc-w{display:inline-flex;flex:none;align-items:center;gap:.1em;margin-inline-start:auto}
.ot-bc-k[data-copied=true]{color:#047857}.ot-bc-u{display:inline-flex;align-items:center;gap:.25em;min-width:0;max-width:100%;margin:0 0 0 -.3em;padding:.2em .55em .2em .3em;border:0;border-radius:var(--bc-in);background:none;color:inherit;font:inherit;font-weight:500;text-decoration:none;cursor:pointer}.ot-bc-u .ot-bc-g{transition:translate .2s cubic-bezier(.22,1,.36,1)}.ot-bc-u:dir(rtl) .ot-bc-g svg{scale:-1 1}
.ot-bc-e{flex:1 1 auto;min-width:0;width:100%;margin:0;padding:.14em .4em;border:0;border-radius:var(--bc-in);background:var(--bc-wash);color:var(--bc-ink);font:inherit;outline:2px solid var(--bc-focus,var(--o-a));outline-offset:0}
.ot-bc-q{display:block;width:4.5em;height:.8em;margin:.35em .4em;border-radius:99px;background:var(--bc-line)}.ot-bc-i:nth-child(2) .ot-bc-q{width:6.5em}.ot-bc-i:nth-child(3) .ot-bc-q{width:5.5em}
@media(hover:hover){.ot-bc-l:has(>.ot-bc-i>:is(a,button).ot-bc-a:hover)>.ot-bc-i:has(>:is(a,button).ot-bc-a:hover)~.ot-bc-i{opacity:.5}.ot-bc-i:has(>:is(a,button).ot-bc-a:hover)>.ot-bc-s{color:var(--o-a)}}
@media(prefers-reduced-motion:no-preference){.ot-bc-i{transition:opacity .28s cubic-bezier(.22,1,.36,1),translate .28s cubic-bezier(.22,1,.36,1)}@starting-style{.ot-bc-i{opacity:0;translate:-.5em 0}}
@media(hover:hover){.ot-bc-i:has(>:is(a,button).ot-bc-a:hover)>.ot-bc-s{translate:.12em 0}.ot-bc-u:hover .ot-bc-g{translate:-.15em 0}}
.ot-bc-k[data-copied=true] svg{animation:ot-bc-pop .3s cubic-bezier(.34,1.56,.64,1)}@keyframes ot-bc-pop{from{scale:.3;opacity:0}}.ot-bc-q{animation:ot-bc-wait 1.4s ease-in-out infinite alternate}@keyframes ot-bc-wait{to{opacity:.45}}}
@media(prefers-reduced-motion:reduce){.ot-bc *{transition-duration:.01s!important}}
@media(pointer:coarse){.ot-bc-i>:is(a,button)::after,.ot-bc-m>button::after,.ot-bc-k::after{content:"";position:absolute;inset:-.55em -.05em}}
@media(prefers-color-scheme:dark){.ot-bc{--bc-ink:#fff;--bc-dim:#a8a29e;--bc-mark:#78716c;--bc-line:rgb(255 255 255/.14);--bc-wash:rgb(255 255 255/.09);--bc-p:#1f1c1a;--bc-lit:rgb(255 255 255/.06)}.ot-bc-k[data-copied=true]{color:#34d399}}
@media(forced-colors:active){.ot-bc-d{background:CanvasText}.ot-bc-n{text-decoration:underline}}
@media print{.ot-bc :is(.ot-bc-m,.ot-bc-v,.ot-bc-c,.ot-bc-w,.ot-bc-u){display:none!important}.ot-bc .ot-bc-i{display:inline-flex!important;opacity:1}}"#;

const NARROW: &str = r#".ot-bc-m[data-only]{display:none}@N{.ot-bc-m[data-only]{display:inline-flex}.ot-bc-l>.ot-bc-i[data-mid]{display:none}.ot-bc-l:has(>[data-mid]){flex-wrap:nowrap}}@W{.ot-bc-p li[data-wide]{display:none}}"#;

const BACK: &str = r#".ot-bc-u[data-only]{display:none}@N{.ot-bc-u[data-only]{display:inline-flex}.ot-bc-u[data-only]~.ot-bc-l{display:none}}"#;

const FIT: &str = ".ot-bc[data-fit]{width:100%;container:ot-bc/inline-size}";

const PANEL: &str = r#".ot-bc-p{position:fixed;inset:auto .5rem max(.5rem,env(safe-area-inset-bottom));box-sizing:border-box;width:auto;max-width:26rem;max-height:min(24rem,70dvh);margin:0 auto;padding:.375rem;overflow:hidden auto;overscroll-behavior:contain;scrollbar-width:thin;border:1px solid rgb(28 25 23/.08);border-radius:1.25rem;background:var(--bc-pop,#fff);color:var(--bc-pop-ink,#292524);font-size:.875rem;font-weight:400;line-height:1.4;box-shadow:inset 0 1px 0 rgb(255 255 255/.8),0 1px 2px -1px rgb(28 25 23/.14),0 14px 28px -14px rgb(28 25 23/.2),0 40px 72px -32px rgb(28 25 23/.28);opacity:0;translate:0 1.5rem;transition:opacity .11s cubic-bezier(.4,0,1,1),scale .11s cubic-bezier(.4,0,1,1),translate .11s cubic-bezier(.4,0,1,1),display .11s allow-discrete,overlay .11s allow-discrete}
.ot-bc-p:popover-open{opacity:1;translate:none;scale:none;transition-duration:.2s;transition-timing-function:cubic-bezier(.22,1,.36,1)}@starting-style{.ot-bc-p:popover-open{opacity:0;translate:0 1.5rem}}
.ot-bc-p::backdrop{background:rgb(12 10 9/.45);opacity:0;transition:opacity .2s,display .2s allow-discrete,overlay .2s allow-discrete}.ot-bc-p:popover-open::backdrop{opacity:1}@starting-style{.ot-bc-p:popover-open::backdrop{opacity:0}}
.ot-bc-p ul{display:grid;gap:1px;margin:0;padding:0;list-style:none}.ot-bc-r{display:flex;align-items:center;gap:.625rem;box-sizing:border-box;width:100%;min-height:2.5rem;margin:0;padding:.35rem .625rem;border:0;border-radius:.5rem;background:none;color:inherit;font:inherit;text-align:start;text-decoration:none}
:is(a,button).ot-bc-r{cursor:pointer;transition:background-color .12s}:is(a,button).ot-bc-r:is(:hover,:focus-visible){background:var(--bc-hot,rgb(28 25 23/.065))}.ot-bc .ot-bc-r:focus-visible{outline-offset:-2px}.ot-bc-r[data-off]{opacity:.5;cursor:not-allowed}.ot-bc-r[aria-current]{font-weight:600}
.ot-bc-r>.ot-bc-j{display:grid;flex:1 1 auto;min-width:0}.ot-bc-j>*{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.ot-bc-j>small{font-size:.86em;font-weight:400;opacity:.72}.ot-bc-r>.ot-bc-g{opacity:.8}.ot-bc-y{color:var(--bc-tick,var(--o-a-ink))}
@supports(anchor-scope:all){@media(min-width:40rem){.ot-bc-i,.ot-bc-m{anchor-scope:--ot-bc}.ot-bc-o{anchor-name:--ot-bc}.ot-bc-p{inset:auto;min-width:12rem;max-width:min(22rem,calc(100vw - 1rem));margin:6px 0;border-radius:.875rem;position-anchor:--ot-bc;position-area:block-end span-inline-end;position-try-fallbacks:flip-block,flip-inline,flip-block flip-inline;scale:.97;translate:0 -5px;transform-origin:0 0}.ot-bc-p:popover-open{scale:none;translate:none}@starting-style{.ot-bc-p:popover-open{scale:.97;translate:0 -5px}}.ot-bc-p::backdrop{display:none}}}
@media(hover:hover) and (min-width:40rem){.ot-bc-r{min-height:2.125rem}}
@media(prefers-reduced-motion:reduce){.ot-bc-p,.ot-bc-p:popover-open{scale:none;translate:none}@starting-style{.ot-bc-p:popover-open{scale:none;translate:none}}}
@media(prefers-color-scheme:dark){.ot-bc-p{border-color:rgb(255 255 255/.1);background:var(--bc-pop,#1f1c1a);color:var(--bc-pop-ink,#e7e5e4);box-shadow:inset 0 1px 0 rgb(255 255 255/.06),0 14px 28px -14px #000,0 40px 72px -32px #000}.ot-bc-p::backdrop{background:rgb(12 10 9/.62)}:is(a,button).ot-bc-r:is(:hover,:focus-visible){background:var(--bc-hot,rgb(255 255 255/.09))}}"#;

const PAINT: &str = r#".ot-bc:is([data-paint],[data-box],[data-skin]){display:inline-flex;align-items:center;padding:.4em .6em;border:1px solid transparent;border-radius:var(--bc-r)}.ot-bc[data-full]:is([data-paint],[data-box],[data-skin]){display:flex}
.ot-bc:is([data-paint=solid],[data-paint=gradient],[data-skin=neon],[data-skin=terminal]) .ot-bc-a>:is(.ot-bc-b,.ot-bc-f),.ot-bc:is([data-skin=neon],[data-skin=terminal]) .ot-bc-r>:is(.ot-bc-b,.ot-bc-f){background-color:var(--bc-wash);color:inherit}.ot-bc:is([data-paint=solid],[data-paint=gradient],[data-skin=neon],[data-skin=terminal]) .ot-bc-k[data-copied=true]{color:var(--bc-now)}
.ot-bc[data-box]{border-color:rgb(28 25 23/.1);background:rgb(28 25 23/.03)}.ot-bc[data-paint=soft]{background:var(--o-a-soft)}.ot-bc[data-paint=outline]{border-color:color-mix(in oklab,var(--o-a) 42%,transparent)}.ot-bc[data-paint=dashed]{border:1px dashed color-mix(in oklab,var(--o-a) 55%,transparent)}
.ot-bc:is([data-paint=solid],[data-paint=gradient]){--bc-fill:color-mix(in oklab,var(--o-a) 62%,#000);--bc-ink:#fff;--bc-now:#fff;--bc-dim:rgb(255 255 255/.84);--bc-mark:rgb(255 255 255/.5);--bc-line:rgb(255 255 255/.26);--bc-wash:rgb(255 255 255/.16);--bc-focus:#fff;background:var(--bc-fill);box-shadow:inset 0 1px 0 rgb(255 255 255/.16)}.ot-bc[data-ink]:is([data-paint=solid],[data-paint=gradient]){--bc-fill:#292524}.ot-bc[data-paint=gradient]{background:linear-gradient(100deg,var(--bc-fill),color-mix(in oklab,var(--bc-fill) 45%,#4c1d95))}
.ot-bc[data-paint=glow]{border-color:color-mix(in oklab,var(--o-a) 45%,transparent);background:var(--bc-p);box-shadow:0 0 0 3px var(--o-a-soft),0 8px 28px -8px color-mix(in oklab,var(--o-a) 60%,transparent)}
.ot-bc[data-paint=glass]{border-color:var(--bc-line);background:color-mix(in oklab,var(--bc-p) 66%,transparent);box-shadow:inset 0 1px 0 var(--bc-lit),0 10px 24px -16px rgb(28 25 23/.35);-webkit-backdrop-filter:blur(16px) saturate(1.6);backdrop-filter:blur(16px) saturate(1.6)}
.ot-bc[data-paint=raised]{border-color:var(--bc-line);background:var(--bc-p);box-shadow:inset 0 1px 0 var(--bc-lit),inset 0 -2px 0 rgb(28 25 23/.08),0 2px 3px -1px rgb(28 25 23/.16)}.ot-bc[data-paint=shadow]{border-color:var(--bc-line);background:var(--bc-p);box-shadow:0 1px 2px -1px rgb(28 25 23/.14),0 14px 28px -14px rgb(28 25 23/.3)}
@media(prefers-color-scheme:dark){.ot-bc[data-box]{border-color:rgb(255 255 255/.1);background:rgb(255 255 255/.04)}}"#;

const STICKY: &str = r#".ot-bc[data-sticky]{position:sticky;top:0;z-index:20;padding-block:.6em;background:color-mix(in oklab,var(--bc-p) 82%,transparent);-webkit-backdrop-filter:blur(14px) saturate(1.5);backdrop-filter:blur(14px) saturate(1.5);box-shadow:0 1px 0 var(--bc-line)}"#;

const SCROLL: &str = r#".ot-bc[data-flow=scroll]>.ot-bc-l{flex-wrap:nowrap;overflow:auto hidden;overscroll-behavior-x:contain;scrollbar-width:none;scroll-padding-inline:1.5rem;padding-block:.2em}.ot-bc[data-flow=scroll]>.ot-bc-l>*{flex:none;max-width:none}.ot-bc[data-flow=scroll]>.ot-bc-l>[data-last]{scroll-initial-target:nearest}.ot-bc[data-flow=scroll] .ot-bc-l :is(.ot-bc-a,.ot-bc-v):focus-visible{outline-offset:-2px}.ot-bc[data-flow=scroll]>.ot-bc-l>.ot-bc-i:first-child>.ot-bc-a{margin-inline-start:0}
@supports(animation-timeline:scroll()){@property --bc-m1{syntax:"<length>";inherits:false;initial-value:0px}@property --bc-m2{syntax:"<length>";inherits:false;initial-value:0px}.ot-bc[data-flow=scroll]>.ot-bc-l{mask:linear-gradient(90deg,transparent,#000 var(--bc-m1),#000 calc(100% - var(--bc-m2)),transparent);animation:ot-bc-edge linear both;animation-timeline:scroll(self inline)}@keyframes ot-bc-edge{0%{--bc-m1:0px;--bc-m2:28px}10%{--bc-m1:28px}90%{--bc-m2:28px}100%{--bc-m1:28px;--bc-m2:0px}}}"#;

const PILLS: &str = r#".ot-bc[data-shape=pills]{--bc-in:99px}.ot-bc[data-shape=pills] .ot-bc-l{gap:.35em .2em}.ot-bc[data-shape=pills] .ot-bc-l>li>.ot-bc-a{padding:.28em .8em;background:var(--bc-wash)}.ot-bc[data-shape=pills] .ot-bc-l>li>:is(a,button).ot-bc-a:hover{background:var(--bc-line)}.ot-bc[data-shape=pills] .ot-bc-l>li>.ot-bc-n{background:var(--o-a-soft);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--o-a) 28%,transparent)}.ot-bc[data-shape=pills] .ot-bc-v{margin-inline-start:0}"#;

const RIBBON: &str = r#".ot-bc[data-shape=ribbon] .ot-bc-l{gap:0}.ot-bc[data-shape=ribbon] .ot-bc-l>li{--bc-cut:polygon(0 0,calc(100% - .8em) 0,100% 50%,calc(100% - .8em) 100%,0 100%,.8em 50%);min-height:2.3em;padding-inline:1.15em .95em;background:var(--bc-wash);clip-path:var(--bc-cut)}.ot-bc[data-shape=ribbon] .ot-bc-l>li:dir(rtl){--bc-cut:polygon(100% 0,.8em 0,0 50%,.8em 100%,100% 100%,calc(100% - .8em) 50%)}.ot-bc[data-shape=ribbon] .ot-bc-l>li+li{margin-inline-start:-.5em}
.ot-bc[data-shape=ribbon] .ot-bc-l>li:first-child{--bc-cut:polygon(0 0,calc(100% - .8em) 0,100% 50%,calc(100% - .8em) 100%,0 100%);padding-inline-start:.6em;border-start-start-radius:var(--bc-in);border-end-start-radius:var(--bc-in)}.ot-bc[data-shape=ribbon] .ot-bc-l>li:first-child:dir(rtl){--bc-cut:polygon(100% 0,.8em 0,0 50%,.8em 100%,100% 100%)}
.ot-bc[data-shape=ribbon] .ot-bc-l>li:has(>:is(a,button):hover){background:var(--bc-line)}.ot-bc[data-shape=ribbon] .ot-bc-l>li>:is(a,button):hover{background:none}.ot-bc[data-shape=ribbon] .ot-bc-l>li>:focus-visible{outline-offset:-2px}
.ot-bc[data-shape=ribbon] .ot-bc-l>[data-last]{--bc-focus:#fff;background:color-mix(in oklab,var(--o-a) 62%,#000)}.ot-bc[data-shape=ribbon][data-ink] .ot-bc-l>[data-last]{background:#292524}.ot-bc[data-shape=ribbon] .ot-bc-l>[data-last]>:is(.ot-bc-n,.ot-bc-v){color:#fff}.ot-bc[data-shape=ribbon] .ot-bc-l>[data-last]>.ot-bc-a>:is(.ot-bc-b,.ot-bc-f){background-color:rgb(255 255 255/.2);color:inherit}.ot-bc[data-shape=ribbon] .ot-bc-l>[data-last]:has(>button:hover){background:color-mix(in oklab,var(--o-a) 52%,#000)}.ot-bc[data-shape=ribbon][data-ink] .ot-bc-l>[data-last]:has(>button:hover){background:#44403c}
@media(prefers-color-scheme:dark){.ot-bc[data-shape=ribbon][data-ink] .ot-bc-l>[data-last]{background:#57534e}}"#;

const METRO: &str = r#".ot-bc[data-shape=metro] .ot-bc-l>.ot-bc-i>.ot-bc-a::before{content:"";flex:none;width:.6em;height:.6em;border:.15em solid var(--o-a);border-radius:99px;background:var(--bc-p);transition:scale .2s cubic-bezier(.34,1.56,.64,1),background-color .2s}.ot-bc[data-shape=metro] .ot-bc-l>.ot-bc-i>:is(a,button).ot-bc-a:hover::before{scale:1.25;background:var(--o-a)}
.ot-bc[data-shape=metro] .ot-bc-s{width:1.8em;height:.15em;border-radius:99px;background:var(--o-a);opacity:.55;translate:none!important}.ot-bc[data-shape=metro] .ot-bc-l>.ot-bc-i>.ot-bc-n::before{background:var(--o-a);box-shadow:0 0 0 .25em var(--o-a-soft)}
@media(prefers-reduced-motion:no-preference){.ot-bc[data-shape=metro] .ot-bc-l>.ot-bc-i>.ot-bc-n::before{animation:ot-bc-ring 2.4s ease-in-out infinite}@keyframes ot-bc-ring{50%{box-shadow:0 0 0 .42em var(--o-a-soft)}}}"#;

const BAR: &str = r#".ot-bc[data-shape=bar]{display:flex;align-items:center;box-sizing:border-box;width:100%;min-height:2.75em;padding:.3em .45em;border:1px solid var(--bc-line);border-radius:var(--bc-r);background:var(--bc-p);box-shadow:inset 0 1px 2px rgb(28 25 23/.06);transition:border-color .16s,box-shadow .16s}.ot-bc[data-shape=bar]:has(.ot-bc-e){border-color:var(--o-a);box-shadow:0 0 0 3px var(--o-a-soft)}.ot-bc[data-shape=bar] .ot-bc-e{background:none;outline:0}.ot-bc[data-shape=bar]>.ot-bc-l{flex:1 1 auto}.ot-bc[data-shape=bar] .ot-bc-a{padding-block:.25em}"#;

const SKINS: [(&str, &str); 5] = [
    ("neon", r#".ot-bc[data-skin=neon]{--bc-ink:#fff;--bc-now:#f5d0fe;--bc-dim:#d8b4fe;--bc-mark:#a855f7;--bc-line:rgb(217 70 239/.4);--bc-wash:rgb(217 70 239/.18);--bc-p:#0b0716;--bc-focus:#f0abfc;--bc-pop:#0b0716;--bc-pop-ink:#f5e8ff;--bc-hot:rgb(217 70 239/.24);--bc-tick:#f0abfc;border-color:rgb(217 70 239/.55);background:#0b0716;box-shadow:0 0 0 1px rgb(217 70 239/.15),0 0 30px -6px rgb(217 70 239/.6)}.ot-bc[data-skin=neon] .ot-bc-n{text-shadow:0 0 .7em rgb(232 121 249/.9)}"#),
    ("terminal", r#".ot-bc[data-skin=terminal]{--bc-in:2px;--bc-ink:#dcfce7;--bc-now:#86efac;--bc-dim:#a7f3c0;--bc-mark:#4ade80;--bc-line:rgb(74 222 128/.35);--bc-wash:rgb(74 222 128/.18);--bc-p:#07130b;--bc-focus:#4ade80;--bc-pop:#07130b;--bc-pop-ink:#a7f3c0;--bc-hot:rgb(74 222 128/.18);--bc-tick:#4ade80;border-color:rgb(74 222 128/.35);background:#07130b;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}.ot-bc[data-skin=terminal]>.ot-bc-l::before{content:"$"/"";margin-inline-end:.4em;color:#4ade80}.ot-bc[data-skin=terminal] .ot-bc-l>[data-last]::after{content:"";width:.55em;height:1.15em;background:#4ade80}@media(prefers-reduced-motion:no-preference){.ot-bc[data-skin=terminal] .ot-bc-l>[data-last]::after{animation:ot-bc-blink 1.1s steps(1) infinite}@keyframes ot-bc-blink{50%{opacity:0}}}"#),
    ("aurora", r#".ot-bc[data-skin=aurora]{border-color:var(--bc-line);background:radial-gradient(60% 180% at 0 0,rgb(56 189 248/.28),transparent),radial-gradient(55% 200% at 55% 120%,rgb(52 211 153/.24),transparent),radial-gradient(60% 180% at 100% 0,rgb(168 85 247/.28),transparent),var(--bc-p);box-shadow:inset 0 1px 0 var(--bc-lit),0 12px 28px -18px rgb(99 102 241/.6)}@media(prefers-color-scheme:light){.ot-bc[data-skin=aurora]{--bc-dim:#44403c}}@media(prefers-color-scheme:dark){.ot-bc[data-skin=aurora]{--bc-dim:#d6d3d1}}"#),
    ("clay", r#".ot-bc[data-skin=clay]{--bc-ink:#431407;--bc-now:#9a3412;--bc-dim:#7c3f1d;--bc-mark:#c2794f;--bc-line:rgb(234 88 12/.24);--bc-wash:rgb(234 88 12/.13);--bc-p:#fff4ec;--bc-focus:#c2410c;--bc-pop:#fff4ec;--bc-pop-ink:#5b2c12;--bc-hot:rgb(234 88 12/.13);--bc-tick:#9a3412;padding:.55em .9em;border-radius:99px;background:#fff4ec;box-shadow:inset 0 2px 3px #fff,inset 0 -4px 8px rgb(194 65 12/.14),0 14px 26px -14px rgb(124 45 18/.5)}"#),
    ("crystal", r#".ot-bc[data-skin=crystal]{border-color:rgb(255 255 255/.7);background:linear-gradient(160deg,rgb(255 255 255/.92),rgb(224 242 254/.72) 48%,rgb(237 233 254/.82));box-shadow:inset 0 1px 0 #fff,inset 0 -1px 0 rgb(125 211 252/.4),0 0 0 1px rgb(28 25 23/.07),0 12px 24px -16px rgb(14 116 144/.5);-webkit-backdrop-filter:blur(14px);backdrop-filter:blur(14px)}@media(prefers-color-scheme:light){.ot-bc[data-skin=crystal]{--bc-dim:#44403c}}@media(prefers-color-scheme:dark){.ot-bc[data-skin=crystal]{--bc-dim:#d6d3d1;border-color:rgb(255 255 255/.18);background:linear-gradient(160deg,rgb(255 255 255/.14),rgb(56 189 248/.12) 48%,rgb(167 139 250/.16)),#1c1917;box-shadow:inset 0 1px 0 rgb(255 255 255/.25),0 12px 24px -16px #000}}"#),
];

pub const SKIN_NAMES: [&str; 5] = ["neon", "terminal", "aurora", "clay", "crystal"];
pub const SHAPES: [&str; 4] = ["pills", "ribbon", "metro", "bar"];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Needs {
    pub panel: bool,
    pub narrow: bool,
    pub back: bool,
    pub fit: bool,
    pub paint: bool,
    pub sticky: bool,
    pub scroll: bool,
    pub shape: Option<&'static str>,
    pub skin: Option<&'static str>,
}

pub fn sheet(needs: &Needs) -> String {
    let some = |on: bool, css: &'static str| if on { css } else { "" };
    let (narrow, wide) = if needs.fit { ("container ot-bc (max-width:36rem)", "container ot-bc (min-width:36.01rem)") } else { ("media(max-width:39.99rem)", "media(min-width:40rem)") };
    let turns = [some(needs.narrow, NARROW), some(needs.back, BACK)].concat().replace("@N", &format!("@{narrow}")).replace("@W", &format!("@{wide}"));
    let shape = match needs.shape {
        Some("pills") => PILLS,
        Some("ribbon") => RIBBON,
        Some("metro") => METRO,
        Some("bar") => BAR,
        _ => "",
    };
    let skin = SKINS.iter().find(|(name, _)| Some(*name) == needs.skin).map_or("", |(_, css)| css);
    crate::kit::tick::themed(
        &[
            "@layer theme,base,components,utilities;@layer components{",
            BASE,
            some(needs.panel, PANEL),
            some(needs.paint || needs.skin.is_some(), PAINT),
            some(needs.scroll, SCROLL),
            shape,
            some(needs.sticky, STICKY),
            skin,
            some(needs.fit, FIT),
            &turns,
            "}",
        ]
        .concat(),
    )
}
