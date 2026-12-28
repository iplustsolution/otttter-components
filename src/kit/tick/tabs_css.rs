pub const SHEET: &str = r#"@layer theme,base,components,utilities;
@property --ix-l{syntax:"<length>";inherits:false;initial-value:0px}
@property --ix-r{syntax:"<length>";inherits:false;initial-value:0px}
@keyframes ot-ix-l{from{--ix-l:0px}to{--ix-l:1.75rem}}
@keyframes ot-ix-r{from{--ix-r:1.75rem}to{--ix-r:0px}}
@keyframes ot-ix-fade{from{opacity:0}}
@keyframes ot-ix-slide{from{opacity:0;translate:calc(1.5rem*var(--ix-way,1)) 0}}
@keyframes ot-ix-rise{from{opacity:0;translate:0 .875rem}}
@keyframes ot-ix-zoom{from{opacity:0;scale:.95}}
@keyframes ot-ix-blur{from{opacity:0;filter:blur(10px)}}
@keyframes ot-ix-flip{from{opacity:0;transform:perspective(60rem) rotateX(-14deg)}}
@keyframes ot-ix-wipe{from{clip-path:inset(0 100% 0 0)}to{clip-path:inset(0)}}
@keyframes ot-ix-news{from{scale:.3;opacity:0}60%{scale:1.2}}
@keyframes ot-ix-spin{to{rotate:1turn}}
@keyframes ot-ix-beat{from{scale:0 1}}
@keyframes ot-ix-flow{to{background-position:200% 50%}}
@layer components{
.ot-ix{--ix-ease:cubic-bezier(.22,1,.36,1);--ix-ink:#1c1917;--ix-dim:#57534e;--ix-line:rgb(28 25 23/.12);--ix-wash:rgb(28 25 23/.055);--ix-paper:#fff;--ix-card:#fff;--ix-on:#fff;--ix-d:0%;--ix-r1:.625rem;--ix-h:2.25rem;--ix-f:.875rem;--ix-x:.875rem;display:flex;flex-direction:column;gap:1rem;width:100%;min-width:0;color:var(--ix-ink)}
@media(prefers-color-scheme:dark){.ot-ix{--ix-ink:#fafaf9;--ix-dim:#a8a29e;--ix-line:rgb(255 255 255/.13);--ix-wash:rgb(255 255 255/.07);--ix-paper:#1c1917;--ix-card:rgb(255 255 255/.14);--ix-on:#1c1917;--ix-d:100%}}
.ot-ix[data-size=xs]{--ix-h:1.875rem;--ix-f:.75rem;--ix-x:.625rem}.ot-ix[data-size=sm]{--ix-h:2rem;--ix-f:.8125rem;--ix-x:.75rem}.ot-ix[data-size=lg]{--ix-h:2.75rem;--ix-f:1rem;--ix-x:1rem}.ot-ix[data-size=xl]{--ix-h:3.125rem;--ix-f:1.125rem;--ix-x:1.25rem}
.ot-ix[data-style=pills]{--ix-r1:99px}.ot-ix[data-round="0"]{--ix-r1:0px}.ot-ix[data-round=sm]{--ix-r1:.25rem}.ot-ix[data-round=md]{--ix-r1:.375rem}.ot-ix[data-round=lg]{--ix-r1:.5rem}.ot-ix[data-round=xl]{--ix-r1:.75rem}.ot-ix[data-round=full]{--ix-r1:99px}
.ot-ix[data-side=bottom]{flex-direction:column-reverse}
.ot-ix-bar{display:flex;align-items:center;gap:.5rem;min-width:0;max-width:100%}
.ot-ix-start,.ot-ix-end{flex:none;display:flex;align-items:center;gap:.5rem}.ot-ix-end{margin-inline-start:auto}
.ot-ix-row{--ix-tint:var(--o-a-ink);--ix-soft:var(--o-a-soft);--ix-hot:var(--ix-ink);--ix-fill:var(--ix-soft);position:relative;isolation:isolate;display:flex;align-items:stretch;gap:.25rem;width:fit-content;min-width:0;max-width:100%;overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:x proximity;scroll-padding-inline:2rem;scrollbar-width:none}.ot-ix-row::-webkit-scrollbar{display:none}
.ot-ix[data-align=center]>.ot-ix-bar>.ot-ix-row{margin-inline:auto}.ot-ix[data-align=end]>.ot-ix-bar>.ot-ix-row{margin-inline-start:auto}
.ot-ix[data-full]>.ot-ix-bar>.ot-ix-row{width:100%}.ot-ix[data-full]>.ot-ix-bar>.ot-ix-row>.ot-ix-t{flex:1 1 0;min-width:max-content}
.ot-ix[data-wrap]>.ot-ix-bar>.ot-ix-row{flex-wrap:wrap;overflow:visible}
.ot-ix-t{position:relative;display:inline-flex;flex:none;align-items:center;justify-content:center;gap:.5rem;min-height:var(--ix-h);padding:.375rem var(--ix-x);border-radius:var(--ix-r1);color:var(--ix-c,var(--ix-dim));font-size:var(--ix-f);font-weight:500;line-height:1.25;white-space:nowrap;text-decoration:none;cursor:pointer;user-select:none;-webkit-user-select:none;-webkit-tap-highlight-color:transparent;scroll-snap-align:start;outline:0;transition:color .2s,background .2s,scale .25s var(--ix-ease)}
.ot-ix-t:is(:has(>.ot-ix-in:checked),[aria-current=page]){--ix-c:var(--ix-hot);--ix-one:1;--ix-none:0;--ix-cols:1fr}
.ot-ix-t:is(:has(>.ot-ix-in:focus-visible),:focus-visible){outline:2px solid var(--ix-tint);outline-offset:-2px}
.ot-ix-t[data-off]{cursor:not-allowed}.ot-ix-t[data-off]>:not(.ot-ix-wait){opacity:.42}
@media(hover:hover){.ot-ix-t:not([data-off]):not(:has(>.ot-ix-in:checked)):not([aria-current=page]):hover{color:var(--ix-ink);background:var(--ix-wash)}}
.ot-ix-t:not([data-off]):active{scale:.97}
.ot-ix-in{position:absolute;inset:0;z-index:1;width:100%;height:100%;margin:0;opacity:0;cursor:inherit}
.ot-ix-i{position:relative;display:grid;flex:none;place-items:center;font-size:1.15em;line-height:1}.ot-ix-i svg{width:1.15em;height:1.15em}.ot-ix-i>span{grid-area:1/1;display:grid;place-items:center;transition:opacity .2s,scale .3s var(--ix-ease)}
.ot-ix-i>[data-rest]{opacity:var(--ix-none,1)}.ot-ix-i>[data-full]{opacity:var(--ix-one,0);scale:calc(.7 + .3*var(--ix-one,0))}
.ot-ix-first{font-size:.85em;font-weight:700}
.ot-ix-face{width:1.6em;height:1.6em;overflow:hidden;border-radius:50%;font-size:1em;font-weight:700}.ot-ix .ot-ix-face{font-size:.75em;width:2em;height:2em}.ot-ix-face img{position:absolute;inset:0;width:100%;height:100%;max-width:none;object-fit:cover}
.ot-ix-w{display:grid;min-width:0;text-align:start}.ot-ix-w>small{color:var(--ix-dim);font-size:.8em;font-weight:400}
.ot-ix-n{display:grid;flex:none;place-items:center;min-width:1.25rem;height:1.25rem;padding:0 .375rem;border-radius:99px;background:color-mix(in oklab,currentColor 14%,transparent);font-size:.6875rem;font-weight:600;line-height:1;font-variant-numeric:tabular-nums}.ot-ix-n[data-dot]{min-width:0;width:.4375rem;height:.4375rem;padding:0;background:#dc2626}
.ot-ix-x,.ot-ix-add{position:relative;z-index:2;display:grid;flex:none;place-items:center;border:0;background:none;color:inherit;cursor:pointer;border-radius:.375rem;outline:0}.ot-ix-x{width:1.5rem;height:1.5rem;margin-inline:-.125rem -.375rem;opacity:.65}.ot-ix-x svg{width:.875rem;height:.875rem}.ot-ix-add{width:2rem;height:2rem;color:var(--ix-dim)}.ot-ix-add svg{width:1.125rem;height:1.125rem}
@media(hover:hover){.ot-ix-x:hover{opacity:1;background:color-mix(in oklab,currentColor 14%,transparent)}.ot-ix-add:hover{color:var(--ix-ink);background:var(--ix-wash)}}
.ot-ix-x:focus-visible,.ot-ix-add:focus-visible{opacity:1;outline:2px solid currentColor;outline-offset:-1px}
.ot-ix-done,.ot-ix-beat{position:absolute;inset-inline:var(--ix-x);bottom:.1875rem;height:2px;overflow:hidden;border-radius:9px;pointer-events:none}.ot-ix-done{background:linear-gradient(currentColor,currentColor) 0/var(--ix-done) 100% no-repeat color-mix(in oklab,currentColor 18%,transparent);transition:background-size .4s var(--ix-ease)}.ot-ix-done:dir(rtl){background-position:100%}
.ot-ix-beat{background:currentColor;transform-origin:0 50%;opacity:.7}.ot-ix-beat:dir(rtl){transform-origin:100% 50%}
.ot-ix[data-words=stacked] .ot-ix-t{flex-direction:column;gap:.25rem;padding-block:.5rem}.ot-ix[data-words=stacked] .ot-ix-w{text-align:center}
.ot-ix[data-words=icons]>.ot-ix-bar>.ot-ix-row>.ot-ix-t{padding-inline:0;min-width:calc(var(--ix-h) + .25rem)}.ot-ix[data-words=icons]>.ot-ix-bar .ot-ix-w{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}
.ot-ix[data-words=compact]>.ot-ix-bar>.ot-ix-row>.ot-ix-t:has(>.ot-ix-i){gap:calc(.5rem*var(--ix-one,0))}.ot-ix[data-words=compact]>.ot-ix-bar>.ot-ix-row>.ot-ix-t:has(>.ot-ix-i)>.ot-ix-w{grid-template-columns:var(--ix-cols,0fr);opacity:var(--ix-one,0);transition:grid-template-columns .32s var(--ix-ease),opacity .2s}.ot-ix[data-words=compact] .ot-ix-w>*{min-width:0;overflow:hidden}
.ot-ix-m{position:absolute;z-index:-1;border-radius:var(--ix-r1);background:var(--ix-fill);pointer-events:none}
.ot-ix[data-style=line]>.ot-ix-bar>.ot-ix-row{box-shadow:inset 0 -1px var(--ix-line)}.ot-ix[data-style=line][data-side=bottom]>.ot-ix-bar>.ot-ix-row{box-shadow:inset 0 1px var(--ix-line)}
.ot-ix[data-tint]>.ot-ix-bar>.ot-ix-row{--ix-hot:var(--ix-tint)}
.ot-ix:is([data-style=boxed],[data-style=outline],[data-style=glass])>.ot-ix-bar>.ot-ix-row{padding:.25rem;border-radius:calc(var(--ix-r1) + .25rem)}
.ot-ix[data-style=boxed]>.ot-ix-bar>.ot-ix-row{--ix-fill:var(--ix-card);background:var(--ix-wash)}.ot-ix[data-style=boxed]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{box-shadow:0 1px 2px rgb(0 0 0/.12),0 2px 8px -2px rgb(0 0 0/.12)}
.ot-ix[data-style=outline]>.ot-ix-bar>.ot-ix-row{border:1px solid var(--ix-line)}.ot-ix[data-paint=dashed]>.ot-ix-bar>.ot-ix-row{border-style:dashed}
.ot-ix[data-tint]:is([data-style=boxed],[data-style=outline])>.ot-ix-bar>.ot-ix-row{--ix-fill:var(--ix-tint)}.ot-ix[data-tint][data-mark=fill]:is([data-style=boxed],[data-style=outline])>.ot-ix-bar>.ot-ix-row{--ix-hot:var(--ix-on)}
.ot-ix[data-paint=gradient]>.ot-ix-bar>.ot-ix-row{--ix-fill:linear-gradient(120deg,var(--ix-tint),color-mix(in oklab,var(--ix-tint) 72%,#db2777))}.ot-ix[data-paint=gradient][data-mark=fill]>.ot-ix-bar>.ot-ix-row{--ix-hot:var(--ix-on)}
.ot-ix[data-style=glass]>.ot-ix-bar>.ot-ix-row{--ix-fill:color-mix(in oklab,var(--ix-card) 78%,transparent);border:1px solid var(--ix-line);background:color-mix(in oklab,var(--ix-paper) 45%,transparent);-webkit-backdrop-filter:blur(1rem) saturate(1.7);backdrop-filter:blur(1rem) saturate(1.7)}.ot-ix[data-style=glass]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{box-shadow:inset 0 1px 0 rgb(255 255 255/.45),0 4px 14px -4px rgb(0 0 0/.25)}
.ot-ix[data-style=folder]{gap:0}.ot-ix[data-style=folder]>.ot-ix-bar{position:relative;z-index:1;margin-bottom:-1px}.ot-ix[data-style=folder]>.ot-ix-bar>.ot-ix-row{--ix-fill:var(--ix-paper);padding-inline:.5rem}.ot-ix[data-style=folder]>.ot-ix-bar>.ot-ix-row>.ot-ix-t{border-radius:var(--ix-r1) var(--ix-r1) 0 0}.ot-ix[data-style=folder]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{border:1px solid var(--ix-line);border-bottom-color:var(--ix-paper);border-radius:var(--ix-r1) var(--ix-r1) 0 0;box-shadow:inset 0 2px var(--ix-tint)}
.ot-ix[data-style=folder]>.ot-ix-body{padding:1.125rem;border:1px solid var(--ix-line);border-radius:.875rem;background:var(--ix-paper)}
.ot-ix[data-mark=dot]>.ot-ix-bar>.ot-ix-row>.ot-ix-t{padding-bottom:.6875rem}
@supports(anchor-scope:all){.ot-ix-row{anchor-scope:all}.ot-ix-t:is(:has(>.ot-ix-in:checked),[aria-current=page]){anchor-name:--ix-tab}
.ot-ix-m{position-anchor:--ix-tab;left:anchor(left);right:anchor(right);top:anchor(top);bottom:anchor(bottom);transition:left .38s var(--ix-ease),right .38s var(--ix-ease),top .38s var(--ix-ease),bottom .38s var(--ix-ease),background .25s}
.ot-ix:is([data-mark=line],[data-mark=beam])>.ot-ix-bar>.ot-ix-row>.ot-ix-m{top:auto;left:calc(anchor(left) + .5rem);right:calc(anchor(right) + .5rem);height:2px;border:0;border-radius:9px;background:var(--ix-tint);box-shadow:none}
.ot-ix[data-side=bottom]:is([data-mark=line],[data-mark=beam])>.ot-ix-bar>.ot-ix-row>.ot-ix-m{top:anchor(top);bottom:auto}
.ot-ix[data-mark=beam]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{box-shadow:0 -2px 14px 1px var(--ix-tint),0 -8px 26px 2px color-mix(in oklab,var(--ix-tint) 45%,transparent)}
.ot-ix[data-mark=dot]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{top:auto;right:auto;left:anchor(center);bottom:calc(anchor(bottom) + .1875rem);width:.3125rem;height:.3125rem;border:0;border-radius:50%;background:var(--ix-tint);box-shadow:none;translate:-50% 0}}
@supports not (anchor-scope:all){.ot-ix-m{display:none}.ot-ix-t:is(:has(>.ot-ix-in:checked),[aria-current=page]){background:var(--ix-fill)}.ot-ix:is([data-mark=line],[data-mark=beam],[data-mark=dot])>.ot-ix-bar>.ot-ix-row>.ot-ix-t:is(:has(>.ot-ix-in:checked),[aria-current=page]){background:none;box-shadow:inset 0 -2px var(--ix-tint)}.ot-ix[data-mark=none]>.ot-ix-bar>.ot-ix-row>.ot-ix-t{background:none}}
@supports(animation-timeline:scroll()){.ot-ix:not([data-wrap])>.ot-ix-bar>.ot-ix-row{mask-image:linear-gradient(90deg,transparent,#000 var(--ix-l),#000 calc(100% - var(--ix-r)),transparent);animation:ot-ix-l linear both,ot-ix-r linear both;animation-timeline:scroll(self inline);animation-range:0 2rem,calc(100% - 2rem) 100%}.ot-ix:not([data-wrap])>.ot-ix-bar>.ot-ix-row:dir(rtl){mask-image:linear-gradient(270deg,transparent,#000 var(--ix-l),#000 calc(100% - var(--ix-r)),transparent)}}
@supports selector(::scroll-button(*)){.ot-ix[data-arrows]>.ot-ix-bar>.ot-ix-row{scroll-behavior:smooth}.ot-ix[data-arrows]>.ot-ix-bar>.ot-ix-row::scroll-button(*){flex:none;width:2rem;height:2rem;border:1px solid var(--ix-line);border-radius:50%;background:var(--ix-paper);color:var(--ix-ink);font-size:1.125rem;line-height:1;cursor:pointer}.ot-ix[data-arrows]>.ot-ix-bar>.ot-ix-row::scroll-button(inline-start){content:"‹"/"Scroll back"}.ot-ix[data-arrows]>.ot-ix-bar>.ot-ix-row::scroll-button(inline-end){content:"›"/"Scroll on";order:1}.ot-ix[data-arrows]>.ot-ix-bar>.ot-ix-row::scroll-button(*):disabled{opacity:.3;cursor:default}.ot-ix[data-arrows]>.ot-ix-bar>.ot-ix-start{order:-1}.ot-ix[data-arrows]>.ot-ix-bar>:is(.ot-ix-add,.ot-ix-end){order:2}}
.ot-ix[data-sticky]>.ot-ix-bar{position:sticky;top:var(--ix-top,0px);z-index:20;background:color-mix(in oklab,var(--ix-paper) 86%,transparent);-webkit-backdrop-filter:blur(.75rem);backdrop-filter:blur(.75rem)}.ot-ix[data-sticky][data-side=bottom]>.ot-ix-bar{top:auto;bottom:var(--ix-bottom,0px)}
.ot-ix-body{flex:1 1 0%;min-width:0}.ot-ix-body[data-swipe]{touch-action:pan-y pinch-zoom}
.ot-ix-p{min-width:0;border-radius:.5rem;color:color-mix(in oklab,var(--ix-ink) 82%,transparent);line-height:1.75}.ot-ix-p:focus-visible{outline:2px solid var(--o-a-ink);outline-offset:4px}
.ot-ix[data-steady]>.ot-ix-body{display:grid}.ot-ix[data-steady]>.ot-ix-body>.ot-ix-p{grid-area:1/1}
.ot-ix[data-back]{--ix-way:-1}.ot-ix:dir(rtl){--ix-way:-1}.ot-ix[data-back]:dir(rtl){--ix-way:1}
@media(width>=48rem){.ot-ix:is([data-side=left],[data-side=right]){flex-direction:row;align-items:flex-start;gap:2rem}.ot-ix[data-side=right]{flex-direction:row-reverse}
.ot-ix:is([data-side=left],[data-side=right])>.ot-ix-bar{flex:none;flex-direction:column;align-items:stretch;width:14rem}.ot-ix:is([data-side=left],[data-side=right])[data-words=icons]>.ot-ix-bar{width:auto}.ot-ix:is([data-side=left],[data-side=right])>.ot-ix-bar>.ot-ix-end{margin:0}
.ot-ix:is([data-side=left],[data-side=right])>.ot-ix-bar>.ot-ix-row{flex-direction:column;width:100%;overflow:visible;mask-image:none;animation:none}.ot-ix:is([data-side=left],[data-side=right]):not([data-words=icons],[data-words=stacked])>.ot-ix-bar>.ot-ix-row>.ot-ix-t{flex:none;justify-content:flex-start}.ot-ix:is([data-side=left],[data-side=right])>.ot-ix-bar>.ot-ix-row>.ot-ix-t>.ot-ix-w{flex:1}
.ot-ix[data-style=line][data-side=left]>.ot-ix-bar>.ot-ix-row{box-shadow:inset 1px 0 var(--ix-line)}.ot-ix[data-style=line][data-side=right]>.ot-ix-bar>.ot-ix-row{box-shadow:inset -1px 0 var(--ix-line)}
.ot-ix[data-style=folder]:is([data-side=left],[data-side=right]){gap:1rem}
@supports(anchor-scope:all){.ot-ix:is([data-side=left],[data-side=right]):is([data-mark=line],[data-mark=beam])>.ot-ix-bar>.ot-ix-row>.ot-ix-m{top:calc(anchor(top) + .375rem);bottom:calc(anchor(bottom) + .375rem);left:anchor(left);right:auto;width:2px;height:auto}.ot-ix[data-side=right]:is([data-mark=line],[data-mark=beam])>.ot-ix-bar>.ot-ix-row>.ot-ix-m{left:auto;right:anchor(right)}}}
.ot-ix[data-skin=glow]>.ot-ix-bar>.ot-ix-row{--ix-fill:var(--ix-tint);--ix-hot:var(--ix-on);padding:.5rem}.ot-ix[data-skin=glow]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{box-shadow:0 0 0 1px color-mix(in oklab,var(--ix-tint) 60%,transparent),0 0 14px 1px color-mix(in oklab,var(--ix-tint) 65%,transparent)}
.ot-ix[data-skin=neon]>.ot-ix-bar>.ot-ix-row{--ix-tint:color-mix(in oklab,var(--o-a) 72%,#fff);--ix-ink:#fff;--ix-dim:#a8a29e;--ix-hot:var(--ix-tint);--ix-fill:color-mix(in oklab,var(--o-a) 16%,transparent);--ix-wash:rgb(255 255 255/.07);padding:.5rem;background:#0c0a09;box-shadow:inset 0 0 0 1px rgb(255 255 255/.12)}.ot-ix[data-skin=neon]:not([data-tint])>.ot-ix-bar>.ot-ix-row{--o-a:#22d3ee}.ot-ix[data-skin=neon]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{box-shadow:inset 0 0 0 1px var(--ix-tint),0 0 12px color-mix(in oklab,var(--ix-tint) 55%,transparent)}
.ot-ix[data-skin=aurora]>.ot-ix-bar>.ot-ix-row{--ix-hot:#fff;--ix-fill:linear-gradient(110deg,#6d28d9,#be185d,#1d4ed8,#0f766e,#6d28d9) 0 50%/200% 100%}
.ot-ix[data-skin=clay]>.ot-ix-bar>.ot-ix-row{--ix-r1:1rem;padding:.4375rem;box-shadow:inset 0 3px 7px rgb(0 0 0/.13),inset 0 -2px 4px rgb(255 255 255/.35)}.ot-ix[data-skin=clay]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{box-shadow:inset 0 -4px 7px rgb(0 0 0/.14),inset 0 3px 5px rgb(255 255 255/.5),0 3px 6px rgb(0 0 0/.18)}
.ot-ix[data-skin=raised]>.ot-ix-bar>.ot-ix-row{padding-bottom:.4375rem}.ot-ix[data-skin=raised]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{box-shadow:0 .1875rem 0 color-mix(in oklab,var(--ix-tint) 34%,var(--ix-line)),inset 0 1px 0 rgb(255 255 255/.4)}
.ot-ix[data-skin=crystal]>.ot-ix-bar>.ot-ix-row{border:1px solid var(--ix-line);background:linear-gradient(160deg,color-mix(in oklab,var(--ix-paper) 80%,transparent),color-mix(in oklab,var(--ix-paper) 40%,transparent));-webkit-backdrop-filter:blur(1.25rem) saturate(1.8);backdrop-filter:blur(1.25rem) saturate(1.8)}.ot-ix[data-skin=crystal]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{box-shadow:inset 0 1px 0 rgb(255 255 255/.6),inset 0 -8px 12px -8px color-mix(in oklab,var(--ix-tint) 40%,transparent),0 5px 14px -5px rgb(0 0 0/.3)}
.ot-ix[data-skin=terminal]>.ot-ix-bar>.ot-ix-row{--ix-r1:.125rem;--ix-tint:#4ade80;--ix-ink:#d1fae0;--ix-dim:#86b594;--ix-hot:#07130b;--ix-fill:#4ade80;--ix-wash:rgb(74 222 128/.14);border:1px solid rgb(74 222 128/.38);background:#07130b;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}.ot-ix[data-skin=terminal]>.ot-ix-bar>.ot-ix-row .ot-ix-l::before{content:"> ";opacity:var(--ix-one,.35)}
.ot-ix[data-skin]:is([data-mark=line],[data-mark=beam],[data-mark=dot],[data-mark=none])>.ot-ix-bar>.ot-ix-row{--ix-hot:var(--ix-tint)}
@media(prefers-reduced-motion:no-preference){.ot-ix-p{animation:ot-ix-fade .3s var(--ix-ease)}.ot-ix[data-move=slide]>.ot-ix-body{overflow-x:clip;overflow-clip-margin:.5rem}
.ot-ix[data-move=slide]>.ot-ix-body>.ot-ix-p{animation:ot-ix-slide .38s var(--ix-ease)}.ot-ix[data-move=rise]>.ot-ix-body>.ot-ix-p{animation:ot-ix-rise .38s var(--ix-ease)}.ot-ix[data-move=zoom]>.ot-ix-body>.ot-ix-p{animation:ot-ix-zoom .32s var(--ix-ease)}.ot-ix[data-move=blur]>.ot-ix-body>.ot-ix-p{animation:ot-ix-blur .38s ease-out}.ot-ix[data-move=flip]>.ot-ix-body>.ot-ix-p{transform-origin:50% 0;animation:ot-ix-flip .45s var(--ix-ease)}.ot-ix[data-move=wipe]>.ot-ix-body>.ot-ix-p{animation:ot-ix-wipe .42s var(--ix-ease)}.ot-ix[data-move=none]>.ot-ix-body>.ot-ix-p{animation:none}
.ot-ix-n{animation:ot-ix-news .34s var(--ix-ease)}.ot-ix[data-skin=aurora]>.ot-ix-bar>.ot-ix-row>.ot-ix-m{animation:ot-ix-flow 9s linear infinite}
.ot-ix-beat{animation:ot-ix-beat var(--ix-every,5s) linear}.ot-ix:is(:hover,:has(:focus-visible)) .ot-ix-beat{animation-play-state:paused}}
.ot-ix-wait svg{animation:ot-ix-spin .9s linear infinite}
@media(prefers-reduced-motion:reduce){.ot-ix-t,.ot-ix-t *,.ot-ix-m{transition:none!important}.ot-ix-beat{display:none}.ot-ix-wait svg{animation-duration:2.4s}}
@media(forced-colors:active){.ot-ix-m{display:none}.ot-ix-t:is(:has(>.ot-ix-in:checked),[aria-current=page]){forced-color-adjust:none;background:Highlight;color:HighlightText}}
@media print{.ot-ix-bar{display:none}}
}"#;

pub fn panels(uid: &str, count: usize, steady: bool) -> String {
    if count == 0 {
        return String::new();
    }
    let hidden = if steady { "visibility:hidden!important;animation:none!important" } else { "display:none!important" };
    let picks: Vec<String> = (0..count)
        .map(|at| format!(".ot-ix-{uid}:not(:has(>.ot-ix-bar>.ot-ix-row>[data-at=\"{at}\"]>.ot-ix-in:checked))>.ot-ix-body>[data-at=\"{at}\"]"))
        .collect();
    format!("@layer components{{{}{{{hidden}}}}}", picks.join(","))
}

pub fn tints(uid: &str, tinted: &[(usize, &str)]) -> String {
    if tinted.is_empty() {
        return String::new();
    }
    let rules: String = tinted
        .iter()
        .map(|(at, hue)| {
            format!(
                ".ot-ix-{uid}:has(>.ot-ix-bar>.ot-ix-row>[data-at=\"{at}\"]:is(:has(>.ot-ix-in:checked),[aria-current=page]))>.ot-ix-bar>.ot-ix-row{{--o-a:var(--color-{hue}-500);--o-a-ink:color-mix(in oklab,var(--color-{hue}-700),var(--color-{hue}-400) var(--ix-d));--o-a-soft:color-mix(in oklab,var(--color-{hue}-500) 16%,transparent)}}"
            )
        })
        .collect();
    format!("@layer components{{{rules}}}")
}
