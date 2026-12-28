use crate::kit::many_css::hex;

const BASE: &str = r#".ot-pn{--pn-h:var(--ck-ink);--pn-fill:var(--ck-ink);--pn-on:var(--ck-p);--pn-deep:var(--ck-ink);--pn-tint:color-mix(in oklab,var(--ck-ink) 9%,transparent);--pn-b:var(--pn-fill);--pn-t:var(--pn-on);--pn-s:inset 0 1px 0 rgb(255 255 255/.2),0 1px 2px rgb(0 0 0/.14),0 6px 14px -7px var(--pn-h);--pn-rest:color-mix(in oklab,var(--ck-ink) 4%,transparent);--pn-over:color-mix(in oklab,var(--ck-ink) 9%,transparent);--pn-edge:0 0 #0000;--pn-u:2.25rem;--pn-f:.875rem;--pn-r:.5rem;--pn-w:1;--pn-e:cubic-bezier(.22,1,.36,1);--pn-spring:var(--pn-e);position:relative;display:flex;flex-wrap:wrap;align-items:center;gap:.5rem .875rem;min-width:0;max-width:100%;color:var(--ck-ink);font-size:var(--pn-f);line-height:1.4;font-variant-numeric:tabular-nums}
@supports(transition-timing-function:linear(0,1)){.ot-pn{--pn-spring:linear(0,.36 9%,.87 21%,1.04 32%,1.055 40%,1.01 58%,.997 74%,1)}}
.ot-pn[data-hue]:not([data-hue=ink]){--pn-fill:color-mix(in oklab,var(--pn-h) 88%,#000);--pn-on:#fff;--pn-deep:color-mix(in oklab,var(--pn-h) 62%,var(--ck-mix));--pn-tint:color-mix(in oklab,var(--pn-h) 13%,transparent)}
.ot-pn[data-size=xs]{--pn-u:2rem;--pn-f:.75rem}.ot-pn[data-size=sm]{--pn-u:2rem;--pn-f:.8125rem}.ot-pn[data-size=lg]{--pn-u:2.75rem;--pn-f:1rem}.ot-pn[data-size=xl]{--pn-u:3rem;--pn-f:1.125rem}
.ot-pn[data-round=none]{--pn-r:0px}.ot-pn[data-round=sm]{--pn-r:.25rem}.ot-pn[data-round=lg]{--pn-r:.625rem}.ot-pn[data-round=xl]{--pn-r:.875rem}.ot-pn[data-round=full]{--pn-r:99px}
.ot-pn[data-wide="3"]{--pn-w:1.3}.ot-pn[data-wide="4"]{--pn-w:1.55}.ot-pn[data-wide="5"]{--pn-w:1.8}.ot-pn[data-wide="6"]{--pn-w:2.1}.ot-pn[data-wide="7"]{--pn-w:2.4}
.ot-pn[data-full]{width:100%}.ot-pn[data-split]{width:100%;justify-content:space-between}.ot-pn[data-off]{opacity:.5}
.ot-pn-row{position:relative;isolation:isolate;display:flex;align-items:center;gap:.25rem;min-width:0;max-width:100%;anchor-scope:--pn-lit}.ot-pn[data-spaced] :is(.ot-pn-row,.ot-pn-nums){gap:.5rem}
.ot-pn-i{position:relative;display:inline-flex;flex:none;align-items:center;justify-content:center;gap:.35em;min-width:calc(var(--pn-u)*var(--pn-w));height:var(--pn-u);padding:0 .5em;border-radius:var(--pn-r);background:var(--pn-rest);box-shadow:var(--pn-edge);color:color-mix(in oklab,var(--ck-ink) 82%,transparent);font-weight:500;text-decoration:none;white-space:nowrap;cursor:pointer;-webkit-user-select:none;user-select:none;-webkit-tap-highlight-color:transparent}
.ot-pn-i:hover{background:var(--pn-over);color:var(--ck-ink)}.ot-pn-i:focus-visible{z-index:1;outline:2px solid var(--pn-h);outline-offset:2px}.ot-pn-i[aria-disabled]{opacity:.4;cursor:default}.ot-pn-i[aria-disabled]:hover{background:var(--pn-rest);color:color-mix(in oklab,var(--ck-ink) 82%,transparent)}
.ot-pn-i[aria-current]{background:var(--pn-b);box-shadow:var(--pn-s);color:var(--pn-t);font-weight:600}.ot-pn-icon{display:inline-grid;flex:none;place-items:center}.ot-pn-icon svg{width:1.15em;height:1.15em}[dir=rtl] .ot-pn-flip svg{scale:-1 1}
.ot-pn-arrow{min-width:var(--pn-u)}.ot-pn-say{padding-inline:.15em}.ot-pn-t{display:inline-block}
.ot-pn-where{padding:0 .5em;color:var(--ck-dim);white-space:nowrap}.ot-pn-where b{color:var(--ck-ink);font-weight:600}.ot-pn-sum{color:var(--ck-dim);min-width:0}.ot-pn-tools{display:flex;flex-wrap:wrap;align-items:center;gap:.5rem .75rem;min-width:0}
.ot-pn-note{flex-basis:100%;margin:0;color:color-mix(in oklab,#dc2626 74%,var(--ck-mix));font-size:.8125rem;font-weight:500}
.ot-pn-spin{display:inline-block;width:1.05em;height:1.05em;flex:none;border:2px solid color-mix(in oklab,currentColor 28%,transparent);border-top-color:currentColor;border-radius:99px}
.ot-pn[aria-busy=true] .ot-pn-i[aria-current]::after{content:"";position:absolute;inset:-3px;border-radius:calc(var(--pn-r) + 3px);border:2px solid var(--pn-h);opacity:.45}
.ot-pn[data-paint=soft]{--pn-rest:transparent;--pn-b:var(--pn-tint);--pn-t:var(--pn-deep);--pn-s:0 0 #0000}.ot-pn[data-paint=ghost]{--pn-rest:transparent;--pn-b:transparent;--pn-t:var(--pn-deep);--pn-s:inset 0 -2px 0 var(--pn-h)}
.ot-pn[data-paint=outline]{--pn-rest:var(--ck-p);--pn-edge:inset 0 0 0 1px var(--ck-line),0 1px 2px rgb(0 0 0/.04)}.ot-pn[data-paint=dashed] .ot-pn-i:not([aria-current]){background:none;border:1px dashed var(--ck-line)}
.ot-pn[data-paint=glass]{--pn-rest:color-mix(in oklab,var(--ck-p) 42%,transparent);--pn-edge:inset 0 0 0 1px color-mix(in oklab,var(--ck-p) 45%,var(--ck-line)),inset 0 1px 0 rgb(255 255 255/.35)}.ot-pn[data-paint=glass] .ot-pn-i{-webkit-backdrop-filter:blur(12px) saturate(1.5);backdrop-filter:blur(12px) saturate(1.5)}
.ot-pn[data-paint=gradient]{--pn-b:linear-gradient(135deg,color-mix(in oklab,var(--pn-fill) 82%,#fff),var(--pn-fill) 45%,color-mix(in oklab,var(--pn-fill) 78%,#000))}.ot-pn[data-paint=shadow]{--pn-s:0 10px 22px -8px color-mix(in oklab,var(--pn-h) 75%,transparent),0 2px 4px rgb(0 0 0/.16)}
@media(pointer:coarse){.ot-pn:is([data-size=xs],[data-size=sm],[data-size=md]){--pn-u:2.5rem}}
@media(forced-colors:active){.ot-pn-i{border:1px solid ButtonText}.ot-pn-i[aria-current]{border-color:Highlight;background:Highlight;color:HighlightText;forced-color-adjust:none}}
@media print{.ot-pn{display:none}}
@keyframes ot-pn-turn{to{rotate:360deg}}@keyframes ot-pn-rise{from{opacity:0;translate:0 .4rem}}@keyframes ot-pn-odd{20%,60%{translate:-4px 0}40%,80%{translate:4px 0}}@keyframes ot-pn-even{20%,60%{translate:-4px 0}40%,80%{translate:4px 0}}@keyframes ot-pn-breathe{50%{opacity:1;scale:1.06}}
@media(prefers-reduced-motion:no-preference){.ot-pn-i{transition:background-color .18s,color .18s,box-shadow .22s,scale .22s var(--pn-spring),opacity .18s}.ot-pn-i:active:not([aria-disabled]){scale:.93}.ot-pn-flip svg{transition:translate .28s var(--pn-spring)}.ot-pn-i:not([aria-disabled]):hover>.ot-pn-ahead svg{translate:.14em 0}.ot-pn-i:not([aria-disabled]):hover>.ot-pn-behind svg{translate:-.14em 0}[dir=rtl] .ot-pn-i:not([aria-disabled]):hover>.ot-pn-ahead svg{translate:-.14em 0}[dir=rtl] .ot-pn-i:not([aria-disabled]):hover>.ot-pn-behind svg{translate:.14em 0}
.ot-pn-t{transition:opacity .22s,translate .3s var(--pn-e)}@starting-style{.ot-pn-t{opacity:.2;translate:var(--pn-way,0) 0}}.ot-pn[data-way=next]{--pn-way:.6em}.ot-pn[data-way=back]{--pn-way:-.6em}.ot-pn-spin{animation:ot-pn-turn .75s linear infinite}.ot-pn-note{animation:ot-pn-rise .24s var(--pn-e)}.ot-pn[aria-busy=true] .ot-pn-i[aria-current]::after{animation:ot-pn-breathe 1.1s ease-in-out infinite}}
"#;

const NUMS: &str = r#".ot-pn-nums{display:none;align-items:center;gap:.25rem;margin:0;padding:0;list-style:none;min-width:0}.ot-pn-nums>li{display:inline-flex}.ot-pn-gap{display:inline-flex;align-items:center;justify-content:center;min-width:calc(var(--pn-u)*.8);height:var(--pn-u);color:var(--ck-dim);letter-spacing:.1em}.ot-pn-mark{position:absolute;inset:auto auto .22em 50%;width:.3em;height:.3em;margin-inline-start:-.15em;border-radius:99px;background:currentColor;opacity:.75}
.ot-pn-badge{padding:0 .45em;border-radius:99px;background:var(--pn-tint);color:var(--pn-deep);font-size:.72em;font-weight:650;line-height:1.7}[aria-current]>.ot-pn-badge{background:color-mix(in oklab,var(--pn-t) 22%,transparent);color:inherit}
.ot-pn-leap{background:none;box-shadow:none;color:var(--ck-dim)}.ot-pn-leap>*{grid-area:1/1}.ot-pn-leap{display:inline-grid;place-items:center}.ot-pn-leap>.ot-pn-icon{opacity:0;color:var(--pn-deep)}.ot-pn-leap:is(:hover,:focus-visible)>.ot-pn-icon{opacity:1}.ot-pn-leap:is(:hover,:focus-visible)>.ot-pn-dash{opacity:0}
@media(min-width:40rem){.ot-pn-nums{display:flex}.ot-pn-where[data-small]{position:absolute;width:1px;height:1px;padding:0;overflow:hidden;clip-path:inset(50%)}}.ot-pn[data-named] .ot-pn-row{flex-wrap:wrap}.ot-pn[data-named] .ot-pn-nums{display:flex;flex-wrap:wrap}.ot-pn[data-named] .ot-pn-where[data-small]{position:absolute;width:1px;height:1px;padding:0;overflow:hidden;clip-path:inset(50%)}.ot-pn[data-named] .ot-pn-nums .ot-pn-i{padding-inline:.75em}
@media(max-width:39.99rem){.ot-pn-wide{display:none}}
"#;

const GLIDE: &str = r#".ot-pn-glide{display:none}@supports(anchor-scope:all){.ot-pn-row:has(>.ot-pn-glide) .ot-pn-i[aria-current]{anchor-name:--pn-lit;background:none;box-shadow:none}.ot-pn-glide{position:absolute;z-index:-1;position-anchor:--pn-lit;inset:anchor(top) anchor(right) anchor(bottom) anchor(left);border-radius:var(--pn-r);background:var(--pn-b);box-shadow:var(--pn-s);pointer-events:none}@media(min-width:40rem){.ot-pn-glide{display:block}}.ot-pn[data-named] .ot-pn-glide{display:block}@media(prefers-reduced-motion:no-preference){.ot-pn-glide{transition:inset .42s var(--pn-spring)}}}
@media(forced-colors:active){.ot-pn-glide{display:none}}
"#;

const DOTS: &str = r#".ot-pn-dots{display:flex;align-items:center;margin:0;padding:0;list-style:none}.ot-pn-dots>li{display:inline-flex}.ot-pn-d{display:inline-grid;place-items:center;min-width:1.5rem;height:var(--pn-u);padding:0 .25rem;border-radius:99px;cursor:pointer;-webkit-tap-highlight-color:transparent}.ot-pn-d::before{content:"";width:.5rem;height:.5rem;border-radius:99px;background:color-mix(in oklab,var(--ck-ink) 24%,transparent)}.ot-pn-d:hover::before{background:color-mix(in oklab,var(--pn-h) 60%,transparent)}.ot-pn-d[aria-current]::before{width:1.75rem;background:var(--pn-b);box-shadow:var(--pn-s)}.ot-pn-d[data-far]::before{scale:.55}.ot-pn-d:focus-visible{outline:2px solid var(--pn-h);outline-offset:-4px}.ot-pn-d[aria-disabled]{opacity:.35;cursor:default}
.ot-pn[data-size=lg] .ot-pn-d::before{height:.625rem;width:.625rem}.ot-pn[data-size=xl] .ot-pn-d::before{height:.75rem;width:.75rem}.ot-pn:is([data-size=lg],[data-size=xl]) .ot-pn-d[aria-current]::before{width:2.25rem}
@media(prefers-reduced-motion:no-preference){.ot-pn-d::before{transition:width .42s var(--pn-spring),background-color .2s,scale .3s var(--pn-spring)}}
"#;

const PROGRESS: &str = r#".ot-pn[data-form=progress]>.ot-pn-row{flex:1 1 16rem;gap:.625rem}.ot-pn-segs{display:flex;flex:1;gap:.3rem;min-width:0;margin:0;padding:0;list-style:none}.ot-pn-segs>li{display:flex;flex:1;min-width:.5rem}.ot-pn-s{display:flex;flex:1;align-items:center;height:var(--pn-u);cursor:pointer;-webkit-tap-highlight-color:transparent}.ot-pn-s::before{content:"";flex:1;height:.375rem;border-radius:99px;background:linear-gradient(var(--pn-fill),var(--pn-fill)) 0/0 100% no-repeat color-mix(in oklab,var(--ck-ink) 12%,transparent)}[dir=rtl] .ot-pn-s::before{background-position:100% 0}.ot-pn-s[data-done]::before{background-size:100% 100%}.ot-pn-s:hover::before{height:.5rem}.ot-pn-s[aria-current]::before{box-shadow:0 0 0 3px var(--pn-tint)}.ot-pn-s:focus-visible{outline:2px solid var(--pn-h);border-radius:.375rem}.ot-pn-s[aria-disabled]{cursor:default}
.ot-pn-bar{position:relative;flex:1;min-width:4rem;height:.5rem;overflow:hidden;border-radius:99px;background:color-mix(in oklab,var(--ck-ink) 10%,transparent)}.ot-pn-bar>i{position:absolute;inset-block:0;inset-inline-start:0;width:var(--pn-at,0%);border-radius:inherit;background:var(--pn-b);box-shadow:inset 0 1px 0 rgb(255 255 255/.25)}
@media(prefers-reduced-motion:no-preference){.ot-pn-s::before{transition:background-size .45s var(--pn-e),height .2s,box-shadow .25s}.ot-pn-bar>i{transition:width .55s var(--pn-e)}}
"#;

const MORE: &str = r#".ot-pn[data-form=more]{justify-content:center}.ot-pn-more{display:grid;justify-items:center;gap:.75rem;width:100%;min-width:0}.ot-pn-more>.ot-pn-bar{flex:none;width:min(14rem,100%);height:.3125rem}.ot-pn-big{min-height:calc(var(--pn-u)*1.15);height:auto;padding:.4em 1.35em;background:var(--pn-b);box-shadow:var(--pn-s);color:var(--pn-t);font-weight:600}.ot-pn-big:hover{background:var(--pn-b);color:var(--pn-t);filter:brightness(1.08)}.ot-pn-big[aria-disabled]:hover{background:var(--pn-b);color:var(--pn-t);filter:none}.ot-pn[data-paint=outline] .ot-pn-big,.ot-pn[data-paint=ghost] .ot-pn-big{background:var(--pn-rest);box-shadow:var(--pn-edge);color:var(--ck-ink)}
.ot-pn-end{display:inline-flex;align-items:center;gap:.5em;color:var(--ck-dim)}.ot-pn-end svg{color:var(--ck-ok);width:1.2em;height:1.2em}
@media(prefers-reduced-motion:no-preference){.ot-pn-end,.ot-pn-big{animation:ot-pn-rise .32s var(--pn-e)}}
"#;

const SCRUB: &str = r#".ot-pn[data-form=scrub]>.ot-pn-row{flex:1 1 18rem;gap:.625rem;padding-top:1.9rem}.ot-pn-scrub{position:relative;display:grid;flex:1;align-items:center;min-width:6rem;height:var(--pn-u)}.ot-pn-scrub>*{grid-area:1/1}.ot-pn-rail{height:.375rem;border-radius:99px;background:linear-gradient(90deg,var(--pn-fill) var(--pn-at,0%),color-mix(in oklab,var(--ck-ink) 12%,transparent) 0)}[dir=rtl] .ot-pn-rail{background:linear-gradient(270deg,var(--pn-fill) var(--pn-at,0%),color-mix(in oklab,var(--ck-ink) 12%,transparent) 0)}
.ot-pn-range{appearance:none;-webkit-appearance:none;width:100%;height:100%;margin:0;background:none;cursor:grab;outline:none}.ot-pn-range:active{cursor:grabbing}.ot-pn-range::-webkit-slider-thumb{-webkit-appearance:none;width:1.25rem;height:1.25rem;border:0;border-radius:99px;background:#fff;box-shadow:0 0 0 1px rgb(0 0 0/.12),0 2px 6px rgb(0 0 0/.24),inset 0 0 0 4px #fff,inset 0 0 0 99px var(--pn-fill)}.ot-pn-range::-moz-range-thumb{width:1.25rem;height:1.25rem;border:0;border-radius:99px;background:#fff;box-shadow:0 0 0 1px rgb(0 0 0/.12),0 2px 6px rgb(0 0 0/.24),inset 0 0 0 4px #fff,inset 0 0 0 99px var(--pn-fill)}.ot-pn-range:focus-visible::-webkit-slider-thumb{outline:2px solid var(--pn-h);outline-offset:3px}.ot-pn-range:focus-visible::-moz-range-thumb{outline:2px solid var(--pn-h);outline-offset:3px}
.ot-pn-bubble{position:absolute;bottom:calc(100% - .2rem);inset-inline-start:calc(.625rem + (100% - 1.25rem)*var(--pn-part,0));translate:-50% 0;max-width:14rem;padding:.25rem .55rem;overflow:hidden;border-radius:.5rem;background:var(--ck-ink);color:var(--ck-p);font-size:.75rem;font-weight:600;text-overflow:ellipsis;white-space:nowrap;pointer-events:none}[dir=rtl] .ot-pn-bubble{translate:50% 0}
@media(prefers-reduced-motion:no-preference){.ot-pn-bubble{transition:scale .25s var(--pn-spring);transform-origin:50% 100%}.ot-pn-scrub:has(:active)>.ot-pn-bubble{scale:1.12}}
"#;

const CARDS: &str = r#".ot-pn-cards{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.75rem;width:100%}.ot-pn-card{display:grid;grid-template-columns:auto minmax(0,1fr);align-items:center;gap:.15rem .875rem;width:100%;padding:.95em 1.1em;border-radius:max(var(--pn-r),0px);background:var(--ck-p);box-shadow:inset 0 0 0 1px var(--ck-line),0 1px 2px rgb(0 0 0/.04);color:var(--ck-ink);text-align:start;text-decoration:none;cursor:pointer}.ot-pn[data-form=cards]:not([data-round]){--pn-r:1rem}.ot-pn-card>.ot-pn-icon{grid-row:1/span 2;color:var(--ck-dim)}.ot-pn-card[data-end]{grid-template-columns:minmax(0,1fr) auto;text-align:end}.ot-pn-card[data-end]>.ot-pn-icon{grid-column:2}.ot-pn-card[data-end]>:not(.ot-pn-icon){grid-column:1}.ot-pn-kind{color:var(--ck-dim);font-size:.8em;font-weight:500}.ot-pn-name{overflow-wrap:anywhere;font-weight:600}.ot-pn-about{grid-column:2;color:var(--ck-dim);font-size:.88em}
.ot-pn-card:has(>.ot-pn-about)>.ot-pn-icon{grid-row:1/span 3}.ot-pn-card:hover{box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--pn-h) 45%,var(--ck-line)),0 14px 30px -18px color-mix(in oklab,var(--pn-h) 60%,var(--ck-shade))}.ot-pn-card:hover :is(.ot-pn-icon,.ot-pn-name){color:var(--pn-deep)}.ot-pn-card:focus-visible{outline:2px solid var(--pn-h);outline-offset:2px}.ot-pn[data-paint=soft] .ot-pn-card{background:var(--pn-tint);box-shadow:none}.ot-pn[data-paint=ghost] .ot-pn-card{background:none;box-shadow:none}.ot-pn[data-paint=ghost] .ot-pn-card:hover{background:var(--pn-over)}
@media(max-width:29.99rem){.ot-pn-cards{grid-template-columns:minmax(0,1fr)}.ot-pn-cards>.ot-pn-none{display:none}}
@media(prefers-reduced-motion:no-preference){.ot-pn-card{transition:box-shadow .3s,background-color .2s,translate .3s var(--pn-spring)}.ot-pn-card:hover{translate:0 -2px}.ot-pn-card:active{translate:0}.ot-pn-card>.ot-pn-icon,.ot-pn-name{transition:color .2s}}
"#;

const JUMP: &str = r#".ot-pn-jump{display:inline-flex;align-items:center;gap:.5em;margin:0;color:var(--ck-dim);white-space:nowrap}.ot-pn-box{position:relative;display:inline-flex;align-items:center;height:var(--pn-u);border-radius:var(--pn-r);background:var(--ck-p);box-shadow:inset 0 0 0 1px var(--ck-line)}.ot-pn-box:focus-within{box-shadow:inset 0 0 0 1.5px var(--pn-h),0 0 0 4px var(--pn-tint)}.ot-pn-box[data-bad]{box-shadow:inset 0 0 0 1.5px #ef4444,0 0 0 4px rgb(239 68 68/.14)}.ot-pn-in{width:calc(2.4em + 1.1ch*var(--pn-d,2));height:100%;padding:0 .6em;border:0;border-radius:inherit;background:none;color:var(--ck-ink);font:inherit;font-weight:550;text-align:center;outline:none}.ot-pn-in::placeholder{color:color-mix(in oklab,var(--ck-ink) 48%,transparent)}
.ot-pn-go{display:inline-grid;place-items:center;height:calc(100% - .375rem);min-width:calc(var(--pn-u) - .375rem);margin-inline-end:.1875rem;padding:0 .5em;border-radius:max(0px,var(--pn-r) - .1875rem);background:var(--pn-fill);color:var(--pn-on);font-size:.92em;font-weight:600;cursor:pointer}.ot-pn-go:focus-visible{outline:2px solid var(--pn-h);outline-offset:2px}
.ot-pn[data-wide="3"]{--pn-d:3}.ot-pn[data-wide="4"]{--pn-d:4}.ot-pn[data-wide="5"]{--pn-d:5}.ot-pn[data-wide="6"]{--pn-d:6}.ot-pn[data-wide="7"]{--pn-d:9}
@media(pointer:coarse){.ot-pn-in{font-size:1rem}}@media(prefers-reduced-motion:no-preference){.ot-pn-box{transition:box-shadow .2s}.ot-pn-box[data-bad=odd]{animation:ot-pn-odd .34s}.ot-pn-box[data-bad=even]{animation:ot-pn-even .34s}.ot-pn-go{animation:ot-pn-rise .2s var(--pn-e)}}
"#;

const POP: &str = r#".ot-pn-hold{display:inline-flex;min-width:0;anchor-scope:--pn-pop}.ot-pn-hold>:first-child{anchor-name:--pn-pop}.ot-pn-open{padding-inline:.8em .6em;background:var(--ck-p);box-shadow:inset 0 0 0 1px var(--ck-line);color:var(--ck-ink)}.ot-pn-open:has(+:popover-open){box-shadow:inset 0 0 0 1.5px var(--pn-h),0 0 0 4px var(--pn-tint)}
.ot-pn-pop{position:fixed;inset:0;margin:auto;width:max-content;min-width:9rem;max-width:min(20rem,calc(100vw - 1.5rem));height:max-content;max-height:min(19rem,60vh);overflow:auto;overscroll-behavior:contain;scrollbar-width:thin;padding:.375rem;border:0;border-radius:.875rem;background:var(--ck-p);box-shadow:inset 0 0 0 1px var(--ck-line),0 1px 2px rgb(0 0 0/.06),0 10px 18px -8px rgb(0 0 0/.14),0 28px 56px -20px rgb(0 0 0/.34);color:var(--ck-ink);font-size:.875rem}
@supports(anchor-scope:all){.ot-pn-pop{position-anchor:--pn-pop;position-area:bottom span-right;position-try-fallbacks:top span-right,bottom span-left,top span-left;inset:auto;margin:.4rem 0;min-width:max(9rem,anchor-size(width))}}
.ot-pn-o{display:flex;width:100%;min-height:2.125rem;align-items:center;gap:.625rem;padding:.25rem .625rem;border-radius:.5rem;color:var(--ck-ink);text-align:start;text-decoration:none;cursor:pointer}.ot-pn-o:is(:hover,:focus){background:var(--ck-wash);outline:none}.ot-pn-o:focus-visible{outline:2px solid var(--pn-h);outline-offset:-2px}.ot-pn-o[data-on=true]{color:var(--pn-deep);font-weight:600}.ot-pn-o[aria-disabled]{opacity:.4;cursor:default}.ot-pn-o>span:first-child{flex:1;min-width:0;overflow-wrap:anywhere}.ot-pn-o svg{width:1rem;height:1rem}@media(pointer:coarse){.ot-pn-o{min-height:2.5rem}}
@media(prefers-reduced-motion:no-preference){.ot-pn-open>.ot-pn-icon svg{transition:rotate .25s var(--pn-e)}.ot-pn-open:has(+:popover-open)>.ot-pn-icon svg{rotate:180deg}.ot-pn-pop{opacity:0;scale:.97;translate:0 -5px;transform-origin:0 0;transition:opacity .11s,scale .11s,translate .11s,display .11s allow-discrete,overlay .11s allow-discrete}.ot-pn-pop:popover-open{opacity:1;scale:1;translate:0 0;transition:opacity .16s,scale .2s var(--pn-e),translate .2s var(--pn-e),display .2s allow-discrete,overlay .2s allow-discrete}@starting-style{.ot-pn-pop:popover-open{opacity:0;scale:.97;translate:0 -5px}}}
"#;

const BACK: &str = r#".ot-pn-back{padding-inline:.7em .9em;border-radius:99px;background:var(--pn-tint);box-shadow:none;color:var(--pn-deep);font-size:.92em;font-weight:600}.ot-pn-back:hover{background:color-mix(in oklab,var(--pn-h) 20%,transparent);color:var(--pn-deep)}@media(prefers-reduced-motion:no-preference){.ot-pn-back{animation:ot-pn-rise .3s var(--pn-e)}}
"#;

const STICKY: &str = r#".ot-pn[data-sticky]{position:sticky;bottom:max(1rem,env(safe-area-inset-bottom));z-index:20;width:max-content;margin-inline:auto;padding:.375rem;border-radius:calc(var(--pn-r) + .375rem);background:color-mix(in oklab,var(--ck-p) 94%,transparent);-webkit-backdrop-filter:blur(16px) saturate(1.6);backdrop-filter:blur(16px) saturate(1.6);box-shadow:inset 0 0 0 1px var(--ck-line),inset 0 1px 0 rgb(255 255 255/.12),0 1px 2px rgb(0 0 0/.06),0 12px 24px -10px rgb(0 0 0/.18),0 36px 64px -24px rgb(0 0 0/.4)}.ot-pn[data-sticky]>.ot-pn-sum{padding-inline-start:.6em}
"#;

const EYES: &str = r#"@keyframes ot-pn-see{to{outline-color:transparent}}.ot-pn-eye{position:absolute;inset:auto auto 0 0;width:1px;height:1px;opacity:0;pointer-events:none;animation:ot-pn-see 1ms}.ot-pn-near{animation:none}@supports(animation-timeline:view()){.ot-pn-near{animation:ot-pn-see linear both;animation-timeline:view(block -20rem)}}
html:not(:has(FIELD)):not(:has(COVER)) .ot-pn-eye[data-eye=busy],html:has(FIELD) .ot-pn-eye[data-eye=free],html:has(COVER) .ot-pn-eye[data-eye=free]{animation:none}
"#;

const FIELD: &str = ":is(input,textarea,select,video,audio,iframe,[contenteditable]:not([contenteditable=false]),[role=tab],[role=slider],[role=spinbutton],[role=radio],[role=option],[role=combobox],[role=listbox],[role=menuitem],[role=menuitemradio],[role=menuitemcheckbox],[role=treeitem],[role=gridcell],[role=application]):focus";
const COVER: &str = ":is(dialog[open],[popover]:popover-open)";

const SKINS: [(&str, &str); 10] = [
    ("glow", ".ot-pn[data-skin~=glow]{--pn-s:inset 0 1px 0 rgb(255 255 255/.3),0 0 0 4px color-mix(in oklab,var(--pn-h) 16%,transparent),0 0 24px 1px color-mix(in oklab,var(--pn-h) 62%,transparent)}\n"),
    ("neon", ".ot-pn[data-skin~=neon]{--pn-rest:transparent;--pn-edge:inset 0 0 0 1px color-mix(in oklab,var(--pn-h) 34%,var(--ck-line));--pn-b:color-mix(in oklab,var(--pn-h) 14%,transparent);--pn-t:var(--pn-deep);--pn-s:inset 0 0 0 1.5px var(--pn-h),inset 0 0 12px color-mix(in oklab,var(--pn-h) 34%,transparent),0 0 18px color-mix(in oklab,var(--pn-h) 52%,transparent)}.ot-pn[data-skin~=neon] .ot-pn-i[aria-current]{text-shadow:0 0 .7em var(--pn-h)}\n"),
    ("aurora", "@keyframes ot-pn-aurora{to{background-position:300% 0}}.ot-pn[data-skin~=aurora]{--pn-b:linear-gradient(110deg,#c2410c,#be185d,#6d28d9,#0369a1,#047857,#c2410c) 0 0/300% 100%;--pn-t:#fff;--pn-s:inset 0 1px 0 rgb(255 255 255/.28),0 8px 22px -8px #9333ea}@media(prefers-reduced-motion:no-preference){.ot-pn[data-skin~=aurora] :is(.ot-pn-glide,.ot-pn-i[aria-current],.ot-pn-big,.ot-pn-bar>i){animation:ot-pn-aurora 9s linear infinite}}\n"),
    ("holo", "@keyframes ot-pn-holo{to{background-position:300% 0}}.ot-pn[data-skin~=holo]{--pn-b:linear-gradient(110deg,#67e8f9,#a5b4fc,#f0abfc,#fda4af,#fcd34d,#86efac,#67e8f9) 0 0/300% 100%;--pn-t:#1c1917;--pn-s:inset 0 1px 0 rgb(255 255 255/.7),0 8px 20px -9px #a78bfa}@media(prefers-reduced-motion:no-preference){.ot-pn[data-skin~=holo] :is(.ot-pn-glide,.ot-pn-i[aria-current],.ot-pn-big,.ot-pn-bar>i){animation:ot-pn-holo 7s linear infinite}}\n"),
    ("clay", ".ot-pn[data-skin~=clay]:not([data-round]){--pn-r:.9rem}.ot-pn[data-skin~=clay]{--pn-rest:color-mix(in oklab,var(--pn-h) 11%,var(--ck-p));--pn-over:color-mix(in oklab,var(--pn-h) 18%,var(--ck-p));--pn-edge:inset 0 -3px 5px color-mix(in oklab,var(--pn-h) 20%,transparent),inset 0 3px 5px rgb(255 255 255/.3),0 5px 10px -5px color-mix(in oklab,var(--pn-h) 45%,transparent);--pn-s:inset 0 -4px 6px rgb(0 0 0/.22),inset 0 3px 5px rgb(255 255 255/.35),0 9px 16px -7px var(--pn-h)}\n"),
    ("raised", ".ot-pn[data-skin~=raised]{--pn-rest:var(--ck-p);--pn-edge:inset 0 0 0 1px var(--ck-line),0 3px 0 color-mix(in oklab,var(--ck-ink) 20%,var(--ck-p)),0 5px 8px -3px rgb(0 0 0/.24);--pn-s:inset 0 2px 5px rgb(0 0 0/.34),0 1px 0 color-mix(in oklab,var(--pn-h) 60%,#000)}.ot-pn[data-skin~=raised] .ot-pn-i:active{translate:0 2px}\n"),
    ("cyber", ".ot-pn[data-skin~=cyber]{--pn-r:0px;--pn-rest:color-mix(in oklab,var(--pn-h) 9%,var(--ck-p));--pn-over:color-mix(in oklab,var(--pn-h) 20%,var(--ck-p));font-family:ui-monospace,SFMono-Regular,Menlo,monospace}.ot-pn[data-skin~=cyber] :is(.ot-pn-i,.ot-pn-glide){clip-path:polygon(.55em 0,100% 0,100% calc(100% - .55em),calc(100% - .55em) 100%,0 100%,0 .55em)}.ot-pn[data-skin~=cyber] .ot-pn-i:focus-visible{outline-offset:-3px}\n"),
    ("crystal", ".ot-pn[data-skin~=crystal]{--pn-rest:linear-gradient(160deg,rgb(255 255 255/.4),transparent 46%),color-mix(in oklab,var(--pn-h) 9%,var(--ck-p));--pn-edge:inset 0 0 0 1px color-mix(in oklab,var(--pn-h) 26%,transparent),inset 0 1px 1px rgb(255 255 255/.5);--pn-b:linear-gradient(160deg,rgb(255 255 255/.34),transparent 44%),var(--pn-fill);--pn-s:inset 0 0 0 1px rgb(255 255 255/.25),inset 0 1px 1px rgb(255 255 255/.7),0 12px 22px -10px var(--pn-h)}\n"),
    ("terminal", ".ot-pn[data-skin~=terminal]{--pn-r:.2rem;--pn-rest:transparent;--pn-b:var(--ck-ok);--pn-t:var(--ck-p);--pn-s:0 0 #0000;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}.ot-pn[data-skin~=terminal] .ot-pn-nums .ot-pn-i:not([aria-current],.ot-pn-leap)>.ot-pn-t::before{content:\"[\"}.ot-pn[data-skin~=terminal] .ot-pn-nums .ot-pn-i:not([aria-current],.ot-pn-leap)>.ot-pn-t::after{content:\"]\"}\n"),
    ("sketch", ".ot-pn[data-skin~=sketch]{--pn-r:255px 25px 225px 25px/25px 225px 25px 255px;--pn-rest:transparent;--pn-edge:inset 0 0 0 1.5px color-mix(in oklab,var(--ck-ink) 40%,transparent);--pn-b:var(--pn-tint);--pn-t:var(--pn-deep);--pn-s:inset 0 0 0 2px var(--pn-deep)}\n"),
];

const PARTS: [(&str, &str); 12] = [
    ("nums", NUMS),
    ("glide", GLIDE),
    ("dots", DOTS),
    ("progress", PROGRESS),
    ("more", MORE),
    ("scrub", SCRUB),
    ("cards", CARDS),
    ("jump", JUMP),
    ("pop", POP),
    ("back", BACK),
    ("sticky", STICKY),
    ("eyes", EYES),
];

pub fn skin(name: &str) -> bool {
    SKINS.iter().any(|(known, _)| *known == name)
}

pub fn sheet(hue: &str, skins: &[&str], parts: &[&str], more: &str) -> String {
    let mut out = format!("@layer theme,base,components,utilities;@layer components{{{BASE}");
    if hue != "ink" {
        out.push_str(&format!(".ot-pn[data-hue={hue}]{{--pn-h:{}}}", hex(hue)));
    }
    for (_, css) in PARTS.iter().filter(|(name, _)| parts.contains(name)) {
        out.push_str(css);
    }
    for (_, css) in SKINS.iter().filter(|(name, _)| skins.contains(name)) {
        out.push_str(css);
    }
    out = out.replace("FIELD", FIELD).replace("COVER", COVER);
    out.push_str(more);
    out.push('}');
    out
}
