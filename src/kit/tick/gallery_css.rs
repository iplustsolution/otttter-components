pub const SPRING: &str = "linear(0,.34 8%,.86 19%,1.04 29%,1.05 36%,1.01 52%,.998 68%,1)";

const PICTURE: &str = r#".ot-gl-img{display:block;width:100%;height:auto;min-height:100%;max-height:100%;object-fit:cover;color:transparent;font-size:0}
.ot-gl-img::after{content:"";position:absolute;inset:0;background:MISS center/min(2.5rem,40%) no-repeat,linear-gradient(135deg,rgb(120 113 108/.08),rgb(120 113 108/.26)),var(--gl-miss,#f5f5f4)}
"#;

const MISS: &str = "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%2378716c' stroke-width='1.5' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M3 3l18 18M10.4 10.5a2 2 0 1 1-2.9-2.9M13.5 13.5L6 21M18 12l3 3M3.6 3.6A2 2 0 0 0 3 5v14a2 2 0 0 0 2 2h14c.6 0 1-.2 1.4-.6M21 15V5a2 2 0 0 0-2-2H9'/%3E%3C/svg%3E\")";

const TILE: &str = r#".ot-gl{--gl-spring:SPRING;position:relative;width:100%;min-width:0;color:var(--gl-ink);-webkit-tap-highlight-color:transparent}
.ot-gl-room{container:ot-gl/inline-size;contain-intrinsic-inline-size:min(36rem,70vw);min-width:0}
.ot-gl-list{position:relative;list-style:none;margin:0;padding:0;min-width:0}
.ot-gl-tile{position:relative;min-width:0}
.ot-gl-hit{position:relative;display:flex;flex-direction:column;width:100%;height:100%;padding:0;border:0;background:none;color:inherit;font:inherit;text-align:start;text-decoration:none;border-radius:var(--gl-r);outline:none}
button.ot-gl-hit{cursor:zoom-in}
.ot-gl-hit:focus-visible{outline:2px solid var(--gl-h);outline-offset:3px}
.ot-gl-pic{position:relative;isolation:isolate;display:block;flex:1 1 auto;min-height:0;width:100%;overflow:hidden;border-radius:var(--gl-r);background:var(--gl-wash);box-shadow:inset 0 0 0 1px var(--gl-line)}
.ot-gl-pic>.ot-gl-img{position:absolute;inset:0;transition:scale .6s cubic-bezier(.2,.8,.2,1),filter .4s,opacity .4s}
.ot-gl-pic::after{content:"";position:absolute;inset:0;border-radius:inherit;box-shadow:inset 0 0 0 1px var(--gl-line);pointer-events:none}
.ot-gl-low{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;filter:blur(14px);scale:1.12;color:transparent;font-size:0}
.ot-gl-cap{display:block;min-width:0;padding:.6rem .15rem 0;font-size:.875rem;line-height:1.3}
.ot-gl-cap b{display:block;font-weight:600;letter-spacing:-.01em;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.ot-gl-cap small{display:block;margin-top:.1rem;font-size:.78rem;color:var(--gl-dim);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.ot-gl-by{display:flex;align-items:center;gap:.4rem}
.ot-gl-by img,.ot-gl-by i{flex:none;width:1.25rem;height:1.25rem;border-radius:50%;object-fit:cover;font-style:normal;display:grid;place-items:center;font-size:.6rem;font-weight:700;background:var(--gl-h);color:#fff}
.ot-gl-in{position:absolute;inset:auto 0 0;z-index:2;padding:2.6rem .9rem .8rem;color:#fff;background:linear-gradient(transparent,rgb(0 0 0/.5) 45%,rgb(0 0 0/.78));font-size:.9rem;line-height:1.3;text-shadow:0 1px 2px rgb(0 0 0/.4)}
.ot-gl-in b{display:block;font-weight:600;letter-spacing:-.01em;text-wrap:balance}
.ot-gl-in small{display:block;margin-top:.15rem;font-size:.78rem;color:rgb(255 255 255/.88)}
.ot-gl-badge,.ot-gl-play,.ot-gl-price{position:absolute;z-index:3;display:inline-flex;align-items:center;gap:.3rem;padding:.22rem .55rem;border-radius:99px;font-size:.72rem;font-weight:600;line-height:1.2;pointer-events:none;color:#fff;background:rgb(12 10 9/.66);backdrop-filter:blur(10px) saturate(1.5);box-shadow:inset 0 0 0 1px rgb(255 255 255/.16)}
.ot-gl-badge{left:.6rem;top:.6rem}
.ot-gl-price{right:.6rem;bottom:.6rem}
.ot-gl-play{left:.6rem;bottom:.6rem}
.ot-gl-play svg,.ot-gl-badge svg{width:.8rem;height:.8rem}
.ot-gl-big{position:absolute;inset:0;margin:auto;z-index:2;width:3.4rem;height:3.4rem;display:grid;place-items:center;border-radius:50%;color:#fff;background:rgb(12 10 9/.5);backdrop-filter:blur(10px);box-shadow:inset 0 0 0 1px rgb(255 255 255/.3),0 10px 30px -10px #000;transition:scale .4s var(--gl-spring);pointer-events:none}
.ot-gl-big svg{width:1.4rem;height:1.4rem;fill:currentColor}
.ot-gl-more{position:absolute;inset:0;z-index:2;display:grid;place-items:center;color:#fff;font-size:clamp(1rem,9cqw,1.6rem);font-weight:600;letter-spacing:-.02em;background:rgb(12 10 9/.55);backdrop-filter:blur(3px);transition:background .3s}
.ot-gl-muted{opacity:.45}
.ot-gl-none{display:grid;justify-items:center;gap:.75rem;padding:3rem 1rem;text-align:center;border-radius:1.25rem;border:1.5px dashed var(--gl-edge);color:var(--gl-dim);font-size:.9rem}
.ot-gl-none>svg,.ot-gl-none>span>svg{width:1.8rem;height:1.8rem}
.ot-gl-head{display:flex;flex-wrap:wrap;align-items:flex-end;gap:.75rem 1.5rem;margin-bottom:1rem}
.ot-gl-head>div{flex:1 1 14rem;min-width:0}
.ot-gl-head h1,.ot-gl-head h2,.ot-gl-head h3,.ot-gl-head h4,.ot-gl-head h5,.ot-gl-head h6{margin:0;font-size:1.25rem;font-weight:650;letter-spacing:-.02em;line-height:1.2}
.ot-gl-head p{margin:.3rem 0 0;font-size:.9rem;color:var(--gl-dim);text-wrap:pretty}
.ot-gl-kids{margin-top:1rem}
@media(hover:hover){.ot-gl-hit:hover>.ot-gl-pic>.ot-gl-big{scale:1.12}.ot-gl-hit:hover .ot-gl-more{background:rgb(12 10 9/.4)}}
@media(prefers-reduced-motion:reduce){.ot-gl *,.ot-gl{transition-duration:.01s!important;animation-duration:.01s!important;animation-iteration-count:1!important}.ot-gl .ot-gl-pace>i,.ot-gl .ot-gl-bars i{animation-duration:var(--gl-turn,4s)!important}}
@media(forced-colors:active){.ot-gl-pic{border:1px solid CanvasText}}
@media print{.ot-gl-list{break-inside:auto}.ot-gl-tile{break-inside:avoid}}
"#;

const PLACED: &str = r#".ot-gl-list[data-placed]>.ot-gl-tile{position:absolute;left:0;top:0;transition:translate .55s var(--gl-spring),width .5s cubic-bezier(.2,.8,.2,1),height .5s cubic-bezier(.2,.8,.2,1),opacity .3s,scale .35s cubic-bezier(.2,.8,.2,1)}
.ot-gl-list[data-placed]{transition:height .5s cubic-bezier(.2,.8,.2,1)}
.ot-gl-tile[data-out]{opacity:0;scale:.7;pointer-events:none;visibility:hidden;transition-property:translate,opacity,scale,visibility!important}
"#;

const FLOW: &str = r#".ot-gl-list[data-flow]{display:grid;gap:var(--gl-gap);grid-template-columns:repeat(auto-fill,minmax(max(min(100%,var(--gl-min)),calc((100% - (var(--gl-cols) - 1)*var(--gl-gap))/var(--gl-cols))),1fr))}
.ot-gl-list[data-flow]>.ot-gl-tile>.ot-gl-hit>.ot-gl-pic{aspect-ratio:var(--gl-ratio);flex:none}
.ot-gl-list[data-flow]>.ot-gl-tile[data-out]{display:none}
"#;

const RAIL: &str = r#".ot-gl-list[data-rail]{display:flex;gap:var(--gl-gap);overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:x mandatory;scrollbar-width:none;padding:6px 6px 12px;margin:-6px;border-radius:calc(var(--gl-r) + 6px);outline:none}
.ot-gl-list[data-rail]:focus-visible{outline:2px solid var(--gl-h)}
.ot-gl-list[data-rail]>.ot-gl-tile{flex:none;scroll-snap-align:center}
.ot-gl-room[data-roll]>.ot-gl-list>.ot-gl-tile{scroll-snap-stop:always}
.ot-gl-list[data-rail]>.ot-gl-tile>.ot-gl-hit>.ot-gl-pic{height:var(--gl-row);flex:none}
.ot-gl-list[data-rail]>.ot-gl-tile .ot-gl-pic>.ot-gl-img{position:static;width:auto;height:100%;min-height:0;max-width:none}
@supports(scroll-marker-group:after){.ot-gl-room[data-roll]{padding-bottom:2.6rem;position:relative}
.ot-gl-room[data-roll]>.ot-gl-list{scroll-marker-group:after}
.ot-gl-room[data-roll]>.ot-gl-list::scroll-marker-group{position:absolute;inset:auto 0 0;display:flex;justify-content:center;gap:.45rem;padding:.7rem 4rem;overflow:hidden}
.ot-gl-room[data-roll]>.ot-gl-list>.ot-gl-tile::scroll-marker{content:"" / attr(data-name);width:.5rem;height:.5rem;border-radius:9px;background:var(--gl-edge);transition:width .35s var(--gl-spring),background .25s}
.ot-gl-room[data-roll]>.ot-gl-list>.ot-gl-tile::scroll-marker:target-current{width:1.5rem;background:var(--gl-ink)}
.ot-gl-room[data-roll]>.ot-gl-list::scroll-button(*){position:absolute;bottom:0;z-index:4;width:2.3rem;height:2.3rem;border:0;border-radius:50%;cursor:pointer;color:var(--gl-ink);background:var(--gl-wash);font-size:1.15rem;line-height:1;transition:scale .25s,opacity .25s,background .25s}
.ot-gl-room[data-roll]>.ot-gl-list::scroll-button(left){content:"\2190" / "Back";left:0}
.ot-gl-room[data-roll]>.ot-gl-list::scroll-button(right){content:"\2192" / "Next";right:0}
.ot-gl-room[data-roll]>.ot-gl-list::scroll-button(*):hover{scale:1.08;background:var(--gl-line)}
.ot-gl-room[data-roll]>.ot-gl-list::scroll-button(*):disabled{opacity:.3;cursor:default}
.ot-gl-room[data-roll]>.ot-gl-list::scroll-button(*):focus-visible{outline:2px solid var(--gl-h);outline-offset:2px}}
"#;

const CAROUSEL: &str = r#"[data-lay=carousel]>.ot-gl-room>.ot-gl-list>.ot-gl-tile{width:min(86cqw,var(--gl-wide,44rem))}
[data-lay=carousel]>.ot-gl-room>.ot-gl-list>.ot-gl-tile>.ot-gl-hit>.ot-gl-pic{height:auto;aspect-ratio:var(--gl-ratio)}
[data-lay=carousel]>.ot-gl-room>.ot-gl-list>.ot-gl-tile .ot-gl-pic>.ot-gl-img{position:absolute;width:100%;height:auto;min-height:100%}
@supports(animation-timeline:view()){@media(prefers-reduced-motion:no-preference){[data-lay=carousel]>.ot-gl-room>.ot-gl-list>.ot-gl-tile{animation:ot-gl-focus linear both;animation-timeline:view(inline)}}}
@keyframes ot-gl-focus{0%,100%{scale:.88;opacity:.55}38%,62%{scale:1;opacity:1}}
"#;

const COVERFLOW: &str = r#"[data-lay=coverflow]>.ot-gl-room{overflow:hidden}
[data-lay=coverflow]>.ot-gl-room>.ot-gl-list{gap:0;perspective:1100px;padding:1.5rem calc(50% - var(--gl-cover)/2) 4.6rem;margin:0}
[data-lay=coverflow]>.ot-gl-room>.ot-gl-list>.ot-gl-tile{width:var(--gl-cover);--gl-cover:min(56cqw,var(--gl-wide,19rem));perspective:900px}
[data-lay=coverflow]>.ot-gl-room>.ot-gl-list{--gl-cover:min(56cqw,var(--gl-wide,19rem))}
[data-lay=coverflow]>.ot-gl-room>.ot-gl-list>.ot-gl-tile>.ot-gl-hit{-webkit-box-reflect:below 5px linear-gradient(transparent 74%,rgb(0 0 0/.24))}
[data-lay=coverflow]>.ot-gl-room>.ot-gl-list>.ot-gl-tile>.ot-gl-hit>.ot-gl-pic{height:auto;aspect-ratio:var(--gl-ratio);box-shadow:0 24px 50px -24px rgb(0 0 0/.55)}
[data-lay=coverflow]>.ot-gl-room>.ot-gl-list>.ot-gl-tile .ot-gl-pic>.ot-gl-img{position:absolute;width:100%;height:auto;min-height:100%}
@supports(animation-timeline:view()){[data-lay=coverflow]>.ot-gl-room>.ot-gl-list>.ot-gl-tile{view-timeline:--gl-cover inline;animation:ot-gl-order linear both;animation-timeline:--gl-cover}
[data-lay=coverflow]>.ot-gl-room>.ot-gl-list>.ot-gl-tile>.ot-gl-hit{animation:ot-gl-cover linear both;animation-timeline:--gl-cover}}
@keyframes ot-gl-order{0%,100%{z-index:0}50%{z-index:20}}
@keyframes ot-gl-cover{0%{transform:translateX(-62%) rotateY(-54deg) translateZ(-60px)}24%{transform:translateX(-30%) rotateY(-50deg) translateZ(-40px)}44%,56%{transform:none}76%{transform:translateX(30%) rotateY(50deg) translateZ(-40px)}100%{transform:translateX(62%) rotateY(54deg) translateZ(-60px)}}
"#;

const STRIP: &str = r#"[data-lay=strip]>.ot-gl-room{border-radius:var(--gl-r);background:#0c0a09;overflow:hidden}
[data-lay=strip]>.ot-gl-room>.ot-gl-list{margin:0;padding:1.7rem .8rem;gap:.6rem;scroll-snap-type:x proximity;width:max-content;min-width:100%;background:radial-gradient(circle at center,transparent 0,transparent 0) 0 0,repeating-linear-gradient(90deg,transparent 0 10px,#f5f5f4 10px 24px,transparent 24px 34px) 0 .5rem/100% .62rem no-repeat,repeating-linear-gradient(90deg,transparent 0 10px,#f5f5f4 10px 24px,transparent 24px 34px) 0 calc(100% - .5rem)/100% .62rem no-repeat}
[data-lay=strip]>.ot-gl-room{overflow-x:auto;scrollbar-width:none}
[data-lay=strip]>.ot-gl-room>.ot-gl-list>.ot-gl-tile>.ot-gl-hit>.ot-gl-pic{border-radius:4px;background:#e7e5e4}
"#;

const MARQUEE: &str = r#"[data-lay=marquee]>.ot-gl-room{display:grid;gap:var(--gl-gap);overflow:hidden;mask:linear-gradient(90deg,transparent,#000 7%,#000 93%,transparent)}
.ot-gl-belt{display:flex;width:max-content;animation:ot-gl-run var(--gl-pace,40s) linear infinite}
.ot-gl-belt:nth-child(even){animation-direction:reverse}
.ot-gl-belt>.ot-gl-list{display:flex;gap:var(--gl-gap);padding-right:var(--gl-gap);flex:none}
.ot-gl-belt .ot-gl-pic{height:var(--gl-row);flex:none}
.ot-gl-belt .ot-gl-pic>.ot-gl-img{position:static;width:auto;height:100%;min-height:0;max-width:none}
.ot-gl-room:hover>.ot-gl-belt,.ot-gl-room:focus-within>.ot-gl-belt{animation-play-state:paused}
@keyframes ot-gl-run{to{translate:-50% 0}}
@media(prefers-reduced-motion:reduce){[data-lay=marquee]>.ot-gl-room{overflow-x:auto;mask:none}.ot-gl-belt{animation:none!important}.ot-gl-belt>[aria-hidden]{display:none}}
"#;

const ACCORDION: &str = r#"[data-lay=accordion]>.ot-gl-room>.ot-gl-list{display:flex;gap:var(--gl-gap);height:var(--gl-row)}
[data-lay=accordion]>.ot-gl-room>.ot-gl-list>.ot-gl-tile{flex:1 1 0;min-width:0;transition:flex-grow .65s cubic-bezier(.2,.8,.2,1)}
[data-lay=accordion] .ot-gl-tile:is(:hover,:focus-within),[data-lay=accordion] .ot-gl-list:not(:has(>.ot-gl-tile:is(:hover,:focus-within)))>.ot-gl-tile:first-child{flex-grow:6}
[data-lay=accordion] .ot-gl-pic{border-radius:max(var(--gl-r),1.25rem)}
[data-lay=accordion] .ot-gl-in{min-width:14rem;opacity:0;translate:0 .6rem;transition:opacity .3s,translate .5s var(--gl-spring)}
[data-lay=accordion] .ot-gl-tile:is(:hover,:focus-within) .ot-gl-in,[data-lay=accordion] .ot-gl-list:not(:has(>.ot-gl-tile:is(:hover,:focus-within)))>.ot-gl-tile:first-child .ot-gl-in{opacity:1;translate:0;transition-delay:.18s}
@container ot-gl (max-width:520px){[data-lay=accordion]>.ot-gl-room>.ot-gl-list{flex-direction:column;height:calc(var(--gl-row)*1.35)}[data-lay=accordion]>.ot-gl-room>.ot-gl-list>.ot-gl-tile{min-height:0}}
"#;

const HONEYCOMB: &str = r#"[data-lay=honeycomb] .ot-gl-hit{clip-path:polygon(50% 0,100% 25%,100% 75%,50% 100%,0 75%,0 25%);border-radius:0;transition:scale .45s var(--gl-spring)}
[data-lay=honeycomb] .ot-gl-pic{border-radius:0;box-shadow:none}
[data-lay=honeycomb] .ot-gl-pic::after{display:none}
[data-lay=honeycomb] .ot-gl-hit:focus-visible{outline:none}
[data-lay=honeycomb] .ot-gl-hit:focus-visible .ot-gl-pic{box-shadow:inset 0 0 0 99rem var(--gl-h)}[data-lay=honeycomb] .ot-gl-hit:focus-visible .ot-gl-img{scale:.86;clip-path:inherit}
[data-lay=honeycomb] .ot-gl-in{padding:0 18% 30%;text-align:center}
@media(hover:hover){[data-lay=honeycomb] .ot-gl-hit:hover{scale:1.06}}
"#;

const POLAROID: &str = r#"[data-lay=polaroid] .ot-gl-hit{padding:.65rem .65rem 0;border-radius:4px;background:#fdfcf9;color:#292524;box-shadow:0 1px 2px rgb(0 0 0/.16),0 14px 30px -14px rgb(0 0 0/.4);rotate:var(--gl-a,0deg);translate:var(--gl-jx,0) var(--gl-jy,0);transition:rotate .5s var(--gl-spring),translate .5s var(--gl-spring),scale .5s var(--gl-spring),box-shadow .3s}
[data-lay=polaroid] .ot-gl-pic{border-radius:2px}
[data-lay=polaroid] .ot-gl-cap{flex:none;height:2.9rem;display:grid;align-content:center;padding:0 .2rem;text-align:center;font-family:"Bradley Hand","Segoe Print","Comic Sans MS",cursive;font-size:.95rem}
[data-lay=polaroid] .ot-gl-cap b{font-weight:500}
[data-lay=polaroid] .ot-gl-cap small{color:#57534e}
[data-lay=polaroid] .ot-gl-tile:nth-child(5n+1){--gl-a:-4.5deg;--gl-jy:.4rem}[data-lay=polaroid] .ot-gl-tile:nth-child(5n+2){--gl-a:2.6deg;--gl-jy:-.3rem}[data-lay=polaroid] .ot-gl-tile:nth-child(5n+3){--gl-a:-1.6deg;--gl-jx:.3rem}[data-lay=polaroid] .ot-gl-tile:nth-child(5n+4){--gl-a:5deg;--gl-jy:.5rem}[data-lay=polaroid] .ot-gl-tile:nth-child(5n){--gl-a:-2.8deg;--gl-jx:-.3rem}
[data-lay=polaroid] .ot-gl-tile:has(:focus-visible){z-index:5}
@media(hover:hover){[data-lay=polaroid] .ot-gl-tile:hover{z-index:5}[data-lay=polaroid] .ot-gl-hit:hover{rotate:0deg;translate:0 -.4rem;scale:1.07;box-shadow:0 2px 4px rgb(0 0 0/.14),0 34px 50px -20px rgb(0 0 0/.5)}}
"#;

const ORBIT: &str = r#"[data-lay=orbit]>.ot-gl-room{display:grid;place-items:center}
[data-lay=orbit]>.ot-gl-room>.ot-gl-list{width:min(100cqw,34rem);aspect-ratio:1;border-radius:50%}
[data-lay=orbit]>.ot-gl-room>.ot-gl-list::before,[data-lay=orbit]>.ot-gl-room>.ot-gl-list::after{content:"";position:absolute;inset:9%;border-radius:50%;border:1.5px dashed var(--gl-edge);opacity:.6}
[data-lay=orbit]>.ot-gl-room>.ot-gl-list::after{inset:0;border:0;background:radial-gradient(closest-side,color-mix(in oklab,var(--gl-h) 18%,transparent),transparent 72%);z-index:-1}
[data-lay=orbit] .ot-gl-tile{position:absolute;inset:0;margin:auto;width:18%;height:18%}
[data-lay=orbit] .ot-gl-tile:first-child{width:44%;height:44%;z-index:2}
[data-lay=orbit] .ot-gl-tile:not(:first-child){offset-path:circle(41cqmin at 50% 50%);inset:auto;left:0;top:0;offset-anchor:center;offset-rotate:0deg;offset-distance:var(--gl-o);animation:ot-gl-orbit var(--gl-pace,60s) linear infinite}
[data-lay=orbit]>.ot-gl-room>.ot-gl-list{container-type:size}
[data-lay=orbit] .ot-gl-hit,[data-lay=orbit] .ot-gl-pic{border-radius:50%}
[data-lay=orbit] .ot-gl-pic{box-shadow:0 18px 40px -18px rgb(0 0 0/.55),0 0 0 3px var(--gl-p)}
[data-lay=orbit] .ot-gl-hit{transition:scale .4s var(--gl-spring)}
[data-lay=orbit] .ot-gl-list:is(:hover,:focus-within) .ot-gl-tile{animation-play-state:paused}
@media(hover:hover){[data-lay=orbit] .ot-gl-tile:hover{z-index:3}[data-lay=orbit] .ot-gl-hit:hover{scale:1.14}}
@keyframes ot-gl-orbit{to{offset-distance:calc(var(--gl-o) + 100%)}}
@media(prefers-reduced-motion:reduce){[data-lay=orbit] .ot-gl-tile{animation:none!important}}
"#;

const PARALLAX: &str = r#"@supports(animation-timeline:view()){@media(prefers-reduced-motion:no-preference){[data-lay=parallax]>.ot-gl-room{height:min(34rem,150cqw);overflow:hidden;mask:linear-gradient(transparent,#000 9%,#000 91%,transparent);border-radius:var(--gl-r)}
[data-lay=parallax]>.ot-gl-room>.ot-gl-list{view-timeline:--gl-par block}
[data-lay=parallax] .ot-gl-tile{animation:ot-gl-par linear both;animation-timeline:--gl-par}}}
@keyframes ot-gl-par{from{transform:translateY(calc(var(--gl-drift,1)*4rem))}to{transform:translateY(calc(var(--gl-drift,1)*-15rem - 2rem))}}
"#;

const DAYS: &str = r#".ot-gl-days{display:grid;gap:1.75rem}
.ot-gl-day{min-width:0;position:relative}
.ot-gl-when{position:sticky;top:var(--gl-top,0px);z-index:6;display:flex;align-items:baseline;gap:.6rem;width:fit-content;margin:0 0 .6rem -.2rem;padding:.35rem .85rem;border-radius:99px;font-size:.95rem;font-weight:650;letter-spacing:-.01em;background:color-mix(in oklab,var(--gl-p) 82%,transparent);backdrop-filter:blur(14px) saturate(1.6);box-shadow:inset 0 0 0 1px var(--gl-line)}
.ot-gl-when small{font-size:.8rem;font-weight:500;color:var(--gl-dim)}
"#;

const MAP: &str = r#".ot-gl-map{position:relative;border-radius:var(--gl-r);background:var(--gl-wash)}
.ot-gl-map>.ot-gl-land{display:block;width:100%;height:auto;border-radius:inherit;aspect-ratio:var(--gl-ratio);object-fit:cover;color:transparent;font-size:0}
.ot-gl-map>.ot-gl-list{position:absolute;inset:0}
.ot-gl-map .ot-gl-tile{position:absolute;width:3.1rem;height:3.1rem;margin:-3.7rem 0 0 -1.55rem;transition:scale .45s var(--gl-spring);transform-origin:50% 118%}
.ot-gl-map .ot-gl-hit{border-radius:50%;overflow:visible}
.ot-gl-map .ot-gl-pic{border-radius:50%;overflow:hidden;box-shadow:0 0 0 3px #fff,0 10px 24px -6px rgb(0 0 0/.6)}
.ot-gl-map .ot-gl-hit::before{content:"";position:absolute;left:50%;bottom:-.68rem;width:.9rem;height:.9rem;margin-left:-.45rem;rotate:45deg;background:#fff;border-radius:2px}
.ot-gl-map .ot-gl-tile::after{content:"";position:absolute;left:50%;top:calc(100% + .45rem);width:.7rem;height:.35rem;margin-left:-.35rem;border-radius:50%;background:rgb(0 0 0/.45);filter:blur(2px)}
.ot-gl-map .ot-gl-cap{position:absolute;left:50%;bottom:calc(100% + .7rem);translate:-50% .4rem;opacity:0;pointer-events:none;width:max-content;max-width:12rem;padding:.45rem .7rem;border-radius:.7rem;color:#fff;background:rgb(12 10 9/.86);backdrop-filter:blur(10px);text-align:center;transition:opacity .2s,translate .35s var(--gl-spring)}
.ot-gl-map .ot-gl-cap small{color:rgb(255 255 255/.8)}
.ot-gl-map .ot-gl-tile:is(:hover,:focus-within){z-index:5;scale:1.22}
.ot-gl-map .ot-gl-tile:is(:hover,:focus-within) .ot-gl-cap{opacity:1;translate:-50% 0}
"#;

const COMPARE: &str = r#".ot-gl-duo{position:relative;overflow:hidden;border-radius:var(--gl-r);aspect-ratio:var(--gl-ratio);background:var(--gl-wash);--gl-cut:50%;touch-action:pan-y;user-select:none}
.ot-gl-duo>.ot-gl-side{position:absolute;inset:0;overflow:hidden}
.ot-gl-duo>.ot-gl-side+.ot-gl-side{clip-path:inset(0 0 0 var(--gl-cut))}
.ot-gl-duo .ot-gl-img{position:absolute;inset:0}
.ot-gl-duo .ot-gl-tag{position:absolute;bottom:.8rem;padding:.28rem .7rem;border-radius:99px;font-size:.78rem;font-weight:600;color:#fff;background:rgb(12 10 9/.6);backdrop-filter:blur(10px)}
.ot-gl-side .ot-gl-tag{left:.8rem}.ot-gl-side+.ot-gl-side .ot-gl-tag{left:auto;right:.8rem}
.ot-gl-duo>input{position:absolute;inset:0;z-index:3;width:100%;height:100%;margin:0;opacity:0;cursor:ew-resize;touch-action:pan-y;appearance:none;background:none}
.ot-gl-duo>input::-webkit-slider-thumb{appearance:none;width:44px;height:200vh}
.ot-gl-bar{position:absolute;inset:0 auto 0 var(--gl-cut);z-index:2;width:3px;margin-left:-1.5px;background:#fff;box-shadow:0 0 14px rgb(0 0 0/.45);pointer-events:none}
.ot-gl-bar::after{content:"";position:absolute;left:50%;top:50%;width:2.9rem;height:2.9rem;margin:-1.45rem;border-radius:50%;background:#fff url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%231c1917' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M9 7l-5 5 5 5M15 7l5 5-5 5'/%3E%3C/svg%3E") center/1.4rem no-repeat;box-shadow:0 8px 24px -4px rgb(0 0 0/.5);transition:scale .3s var(--gl-spring)}
.ot-gl-duo:hover .ot-gl-bar::after{scale:1.08}.ot-gl-duo:active .ot-gl-bar::after{scale:.92}
.ot-gl-duo>input:focus-visible~.ot-gl-bar::after{outline:3px solid var(--gl-h);outline-offset:3px}
"#;

const PILE: &str = r#".ot-gl-pile{position:relative;list-style:none;margin:0 auto;padding:0;width:min(100%,var(--gl-wide,22rem));aspect-ratio:var(--gl-ratio);cursor:grab;touch-action:pan-y;user-select:none;outline:none;border-radius:var(--gl-r)}
.ot-gl-pile:focus-visible{outline:2px solid var(--gl-h);outline-offset:1.4rem}
.ot-gl-pile>.ot-gl-tile{position:absolute;inset:0;opacity:0;visibility:hidden;scale:.86;transition:translate .5s var(--gl-spring),rotate .5s var(--gl-spring),scale .5s var(--gl-spring),opacity .3s,visibility .3s}
.ot-gl-pile>[data-d="0"]{opacity:1;visibility:visible;scale:1;z-index:5}
.ot-gl-pile>[data-d="1"]{opacity:1;visibility:visible;scale:.965;rotate:3.5deg;translate:.6rem .3rem;z-index:4}
.ot-gl-pile>[data-d="2"]{opacity:1;visibility:visible;scale:.93;rotate:-4deg;translate:-.7rem .5rem;z-index:3}
.ot-gl-pile>[data-d="3"]{opacity:1;visibility:visible;scale:.9;rotate:7deg;translate:.9rem .8rem;z-index:2}
.ot-gl-pile .ot-gl-hit{cursor:inherit}
.ot-gl-pile .ot-gl-pic{background:linear-gradient(var(--gl-wash),var(--gl-wash)),var(--gl-p);box-shadow:0 22px 44px -22px rgb(0 0 0/.6),0 0 0 5px var(--gl-p)}
.ot-gl-pile[data-hold]{cursor:grabbing}
.ot-gl-pile[data-hold]::before{content:"";position:fixed;inset:0;z-index:1}
.ot-gl-pile>[data-fly]{z-index:9;visibility:visible;animation:ot-gl-fly-a .5s cubic-bezier(.3,.6,.4,1) both}
.ot-gl-pile>[data-fly="1"]{animation-name:ot-gl-fly-b}
@keyframes ot-gl-fly-a{from{opacity:1;scale:1;translate:var(--gl-fx) 0;rotate:calc(var(--gl-fx)*0)}60%{opacity:1}to{opacity:0;scale:.9;translate:calc(var(--gl-side)*130%) 2rem;rotate:calc(var(--gl-side)*16deg)}}
@keyframes ot-gl-fly-b{from{opacity:1;scale:1;translate:var(--gl-fx) 0}60%{opacity:1}to{opacity:0;scale:.9;translate:calc(var(--gl-side)*130%) 2rem;rotate:calc(var(--gl-side)*16deg)}}
.ot-gl-deal{display:flex;align-items:center;justify-content:center;gap:1rem;margin-top:1.8rem;font-size:.85rem;font-variant-numeric:tabular-nums;color:var(--gl-dim)}
"#;

const HOVER: &str = r#"@media(hover:hover){.ot-gl[data-hover~=zoom] .ot-gl-hit:hover>.ot-gl-pic>.ot-gl-img{scale:1.07}
.ot-gl[data-hover~=lift] .ot-gl-hit{transition:translate .4s var(--gl-spring)}.ot-gl[data-hover~=lift] .ot-gl-pic{transition:box-shadow .35s}.ot-gl[data-hover~=lift] .ot-gl-hit:hover{translate:0 -.35rem}.ot-gl[data-hover~=lift] .ot-gl-hit:hover>.ot-gl-pic{box-shadow:0 26px 44px -22px rgb(0 0 0/.5)}
.ot-gl[data-hover~=color] .ot-gl-pic>.ot-gl-img{filter:grayscale(1) contrast(1.05)}.ot-gl[data-hover~=color] .ot-gl-hit:is(:hover,:focus-visible)>.ot-gl-pic>.ot-gl-img{filter:none}
.ot-gl[data-hover~=dim] .ot-gl-list:has(>.ot-gl-tile:hover)>.ot-gl-tile:not(:hover) .ot-gl-img{filter:blur(3px) brightness(.72) saturate(.7)}
.ot-gl[data-hover~=shine] .ot-gl-pic::before{content:"";position:absolute;inset:0;z-index:1;pointer-events:none;background:linear-gradient(110deg,transparent 38%,rgb(255 255 255/.5) 50%,transparent 62%) 160% 0/260% 100% no-repeat}.ot-gl[data-hover~=shine] .ot-gl-hit:hover>.ot-gl-pic::before{background-position:-60% 0;transition:background-position .85s ease-out}
.ot-gl[data-hover~=frame] .ot-gl-pic::after{transition:inset .4s var(--gl-spring),box-shadow .3s;z-index:2}.ot-gl[data-hover~=frame] .ot-gl-hit:hover>.ot-gl-pic::after{inset:.7rem;border-radius:calc(var(--gl-r)*.6);box-shadow:inset 0 0 0 2px rgb(255 255 255/.92)}
.ot-gl[data-hover~=reveal] .ot-gl-pic>.ot-gl-img{clip-path:inset(7% round var(--gl-r));transition:clip-path .5s cubic-bezier(.2,.8,.2,1),scale .6s}.ot-gl[data-hover~=reveal] .ot-gl-hit:hover>.ot-gl-pic>.ot-gl-img{clip-path:inset(0 round var(--gl-r))}
.ot-gl[data-hover~=glow] .ot-gl-hit::before{content:"";position:absolute;inset:-3px;z-index:-1;border-radius:calc(var(--gl-r) + 3px);background:conic-gradient(#fb923c,#f472b6,#a78bfa,#38bdf8,#fb923c);filter:blur(14px);opacity:0;transition:opacity .35s}.ot-gl[data-hover~=glow] .ot-gl-hit:hover::before{opacity:.75}
.ot-gl[data-hover~=glow] .ot-gl-tile:hover{z-index:2}
@media(prefers-reduced-motion:no-preference){.ot-gl[data-hover~=burns] .ot-gl-hit:hover>.ot-gl-pic>.ot-gl-img{animation:ot-gl-burns 7s ease-in-out infinite alternate}}}
@keyframes ot-gl-burns{to{scale:1.24;translate:-3.5% 2.5%}}
"#;

const CAPS: &str = r#".ot-gl:is([data-cap=hover],[data-cap=slide]) .ot-gl-in{opacity:0;transition:opacity .28s,translate .45s var(--gl-spring)}
.ot-gl[data-cap=slide] .ot-gl-in{translate:0 100%;opacity:1}
.ot-gl[data-cap=slide] .ot-gl-hit:is(:hover,:focus-visible) .ot-gl-in{translate:0}
.ot-gl[data-cap=hover] .ot-gl-hit:is(:hover,:focus-visible) .ot-gl-in{opacity:1}
@media(hover:none){.ot-gl:is([data-cap=hover],[data-cap=slide]) .ot-gl-in{opacity:1;translate:0}}
.ot-gl[data-cap=bar] .ot-gl-in{inset:auto .5rem .5rem;padding:.55rem .75rem;border-radius:calc(var(--gl-r)*.75);background:rgb(12 10 9/.5);backdrop-filter:blur(16px) saturate(1.7);box-shadow:inset 0 0 0 1px rgb(255 255 255/.16)}
.ot-gl[data-cap=card] .ot-gl-hit{background:var(--gl-p);box-shadow:0 0 0 1px var(--gl-line),0 16px 30px -24px rgb(0 0 0/.4)}
.ot-gl[data-cap=card] .ot-gl-pic{border-bottom-left-radius:0;border-bottom-right-radius:0}
.ot-gl[data-cap=card] .ot-gl-cap{padding:.65rem .85rem .75rem}
"#;

const FRAMES: &str = r#".ot-gl[data-frame=mat] .ot-gl-pic{padding:0;border-radius:2px;border:clamp(8px,4cqw,16px) solid #fbfaf7;outline:1px solid #d6d3d1;box-shadow:0 18px 34px -20px rgb(0 0 0/.5)}
.ot-gl[data-frame=black] .ot-gl-pic{border-radius:2px;border:9px solid #171412;outline:1px solid #000;box-shadow:inset 0 0 0 1px #44403c,0 20px 36px -18px rgb(0 0 0/.65)}
.ot-gl[data-frame=wood] .ot-gl-pic{border-radius:3px;border:11px solid;border-color:#a16b3f #8a5730 #7c4c28 #96613a;outline:1px solid #6b4021;box-shadow:0 20px 34px -18px rgb(0 0 0/.6)}
.ot-gl[data-frame=gold] .ot-gl-pic{border-radius:3px;border:11px solid;border-color:#e9c877 #c99a3c #b5862b #dcb65c;outline:1px solid #a67820;box-shadow:0 20px 34px -18px rgb(0 0 0/.55)}
.ot-gl[data-frame=tape] .ot-gl-hit::after{content:"";position:absolute;z-index:4;left:50%;top:-.55rem;width:4.4rem;height:1.25rem;margin-left:-2.2rem;rotate:-3deg;background:rgb(250 240 200/.78);box-shadow:0 1px 3px rgb(0 0 0/.2);backdrop-filter:blur(2px)}
"#;

const SHAPES: &str = r#"[data-shape] .ot-gl-hit,[data-shape] .ot-gl-pic{border-radius:0}
[data-shape] .ot-gl-pic{box-shadow:none}[data-shape] .ot-gl-pic::after{display:none}
[data-shape=circle] .ot-gl-pic,[data-shape=circle] .ot-gl-hit{border-radius:50%}
[data-shape=arch] .ot-gl-pic{border-radius:999px 999px var(--gl-r) var(--gl-r)}
[data-shape=leaf] .ot-gl-pic{border-radius:0 46% 0 46%}
[data-shape=pill] .ot-gl-pic{border-radius:999px;margin-inline:14%;width:72%}
[data-shape=blob] .ot-gl-pic{border-radius:63% 37% 54% 46%/55% 48% 52% 45%;transition:border-radius .9s cubic-bezier(.3,.7,.3,1)}
[data-shape=hexagon] .ot-gl-pic{clip-path:polygon(50% 0,94% 25%,94% 75%,50% 100%,6% 75%,6% 25%)}
[data-shape=diamond] .ot-gl-pic{clip-path:polygon(50% 0,100% 50%,50% 100%,0 50%)}
[data-shape=star] .ot-gl-pic{clip-path:polygon(50% 0,63% 15%,82% 10%,85% 29%,100% 41%,90% 57%,96% 76%,77% 81%,69% 99%,50% 91%,31% 99%,23% 81%,4% 76%,10% 57%,0 41%,15% 29%,18% 10%,37% 15%)}
[data-shape=squircle] .ot-gl-pic{border-radius:32%}
@media(hover:hover){[data-shape=blob] .ot-gl-hit:hover .ot-gl-pic{border-radius:40% 60% 42% 58%/46% 58% 42% 54%}}
"#;

const SKINS: [(&str, &str); 9] = [
    ("neon", r#"[data-skin=neon] .ot-gl-pic{box-shadow:0 0 0 1.5px var(--gl-h),0 0 22px -2px var(--gl-h);background:#0c0a12}[data-skin=neon] .ot-gl-img{filter:saturate(1.25) contrast(1.05)}
@media(hover:hover){[data-skin=neon] .ot-gl-hit:hover>.ot-gl-pic{box-shadow:0 0 0 2px var(--gl-h),0 0 40px 2px var(--gl-h)}}[data-skin=neon] .ot-gl-pic{transition:box-shadow .3s}
"#),
    ("aurora", r#"[data-skin=aurora] .ot-gl-hit{padding:3px;background:linear-gradient(90deg,#fb923c,#f472b6,#a78bfa,#38bdf8,#fb923c) 0 0/300% 100%;border-radius:calc(var(--gl-r) + 3px);animation:ot-gl-flow 9s linear infinite}[data-skin=aurora] .ot-gl-pic{background:#f5f5f4}[data-skin=aurora] .ot-gl-cap{color:#fff;padding:.5rem .7rem .55rem;background:rgb(12 10 9/.72);border-radius:0 0 var(--gl-r) var(--gl-r)}[data-skin=aurora] .ot-gl-cap small{color:rgb(255 255 255/.85)}@keyframes ot-gl-flow{to{background-position:150% 0}}
"#),
    ("clay", r#"[data-skin=clay] .ot-gl-hit{padding:.55rem;border-radius:calc(var(--gl-r) + .9rem);background:color-mix(in oklab,var(--gl-h) 16%,var(--gl-p));box-shadow:inset 0 -6px 12px rgb(0 0 0/.08),inset 0 6px 12px rgb(255 255 255/.5),0 14px 26px -12px color-mix(in oklab,var(--gl-h) 45%,transparent)}[data-skin=clay] .ot-gl-pic{border-radius:calc(var(--gl-r) + .4rem)}[data-skin=clay] .ot-gl-cap{padding:.55rem .5rem .2rem}
"#),
    ("crystal", r#"[data-skin=crystal] .ot-gl-hit{padding:.5rem;border-radius:calc(var(--gl-r) + .5rem);background:linear-gradient(135deg,rgb(255 255 255/.55),rgb(255 255 255/.12));backdrop-filter:blur(14px) saturate(1.6);box-shadow:inset 0 0 0 1px rgb(255 255 255/.5),inset 0 1px 0 #fff,0 18px 34px -20px rgb(0 0 0/.45)}[data-skin=crystal] .ot-gl-cap{padding:.5rem .4rem .15rem}
"#),
    ("holo", r#"[data-skin=holo] .ot-gl-pic::before{content:"";position:absolute;inset:0;z-index:1;pointer-events:none;mix-blend-mode:color-dodge;opacity:.42;background:repeating-linear-gradient(115deg,#f0f 0,#0ff 8%,#ff0 16%,#f0f 24%) 0 0/320% 320%;transition:background-position 1.1s ease-out,opacity .4s}
@media(hover:hover){[data-skin=holo] .ot-gl-hit:hover .ot-gl-pic::before{background-position:100% 100%;opacity:.62}}
"#),
    ("terminal", r#"[data-skin=terminal] .ot-gl-pic{border-radius:3px;box-shadow:0 0 0 1px #22c55e,0 0 20px -6px #22c55e;background:#07130c}[data-skin=terminal] .ot-gl-img{filter:grayscale(1) contrast(1.15) brightness(.85) sepia(1) hue-rotate(72deg) saturate(3.2)}[data-skin=terminal] .ot-gl-pic::before{content:"";position:absolute;inset:0;z-index:1;pointer-events:none;background:repeating-linear-gradient(rgb(0 0 0/.28) 0 1px,transparent 1px 3px)}[data-skin=terminal] .ot-gl-cap{font-family:ui-monospace,monospace}
@media(hover:hover){[data-skin=terminal] .ot-gl-hit:hover .ot-gl-img{filter:none}}
"#),
    ("sketch", r#"[data-skin=sketch] .ot-gl-hit{padding:.4rem;border:2px solid var(--gl-ink);border-radius:255px 18px 225px 18px/18px 225px 18px 255px;background:var(--gl-p)}[data-skin=sketch] .ot-gl-pic{border-radius:235px 16px 205px 16px/16px 205px 16px 235px}[data-skin=sketch] .ot-gl-cap{padding:.4rem .8rem .3rem;font-family:"Bradley Hand","Segoe Print",cursive}
"#),
    ("metal", r#"[data-skin=metal] .ot-gl-hit{padding:.55rem;border-radius:calc(var(--gl-r) + .3rem);background:linear-gradient(145deg,#fafaf9,#a8a29e 28%,#e7e5e4 46%,#8a837d 74%,#d6d3d1);box-shadow:inset 0 1px 0 #fff,0 16px 30px -16px rgb(0 0 0/.5);color:#1c1917}[data-skin=metal] .ot-gl-pic{box-shadow:0 0 0 1px rgb(0 0 0/.45),inset 0 2px 6px #000}[data-skin=metal] .ot-gl-cap{padding:.5rem .3rem .1rem}[data-skin=metal] .ot-gl-cap small{color:#292524}
"#),
    ("paper", r#"[data-skin=paper] .ot-gl-hit{padding:.7rem;border-radius:2px;color:#292524;background:#fdfaf3;box-shadow:0 1px 2px rgb(0 0 0/.14),0 12px 24px -14px rgb(0 0 0/.35)}[data-skin=paper] .ot-gl-pic{border-radius:1px;box-shadow:none}[data-skin=paper] .ot-gl-img{filter:sepia(.22) contrast(.96)}[data-skin=paper] .ot-gl-cap{font-family:ui-serif,Georgia,serif}[data-skin=paper] .ot-gl-cap small{color:#57534e}
"#),
];

const WAVE: &str = r#"@media(prefers-reduced-motion:no-preference){.ot-gl[data-wave] .ot-gl-hit{animation:ot-gl-in .6s cubic-bezier(.2,.8,.2,1) backwards}.ot-gl[data-wave] .ot-gl-tile:nth-child(6n+2) .ot-gl-hit{animation-delay:.06s}.ot-gl[data-wave] .ot-gl-tile:nth-child(6n+3) .ot-gl-hit{animation-delay:.12s}.ot-gl[data-wave] .ot-gl-tile:nth-child(6n+4) .ot-gl-hit{animation-delay:.18s}.ot-gl[data-wave] .ot-gl-tile:nth-child(6n+5) .ot-gl-hit{animation-delay:.24s}.ot-gl[data-wave] .ot-gl-tile:nth-child(6n) .ot-gl-hit{animation-delay:.3s}}
@keyframes ot-gl-in{from{opacity:0;translate:0 1.4rem;scale:.95}}
"#;

const ARRIVE: &str = r#"@supports(animation-timeline:view()){@media(prefers-reduced-motion:no-preference){.ot-gl[data-arrive] .ot-gl-hit{animation:ot-gl-arrive linear both;animation-timeline:view();animation-range:entry 0% cover 42%}}}
@keyframes ot-gl-arrive{from{opacity:.2;scale:.76}}
"#;

const BONES: &str = r#".ot-gl-bone .ot-gl-pic{background:linear-gradient(100deg,var(--gl-wash) 32%,var(--gl-line) 50%,var(--gl-wash) 68%) 0 0/300% 100%;animation:ot-gl-shim 1.6s linear infinite}
.ot-gl-bone .ot-gl-line{display:block;height:.7rem;margin-top:.7rem;border-radius:9px;width:62%;background:var(--gl-wash)}
@keyframes ot-gl-shim{from{background-position:150% 0}to{background-position:0 0}}
"#;

const TOOLS: &str = r#".ot-gl-tools{display:flex;flex-wrap:wrap;align-items:center;gap:.6rem;margin-bottom:1rem}
.ot-gl-seek{position:relative;flex:1 1 12rem;max-width:22rem;display:flex;align-items:center}
.ot-gl-seek>span{position:absolute;left:.75rem;display:flex;color:var(--gl-dim);pointer-events:none}
.ot-gl-seek svg{width:1rem;height:1rem}
.ot-gl-seek>input{width:100%;height:2.4rem;padding:0 2.3rem;border:1px solid var(--gl-line);border-radius:99px;background:var(--gl-p);color:inherit;font-size:.875rem;outline:none;transition:border-color .2s,box-shadow .2s}
.ot-gl-seek>input::placeholder{color:var(--gl-dim)}
.ot-gl-seek>input:focus{border-color:var(--gl-h);box-shadow:0 0 0 3px color-mix(in oklab,var(--gl-h) 22%,transparent)}
.ot-gl-seek>button{position:absolute;right:.35rem;width:1.8rem;height:1.8rem;display:grid;place-items:center;border:0;border-radius:50%;background:none;color:var(--gl-dim);cursor:pointer}
.ot-gl-seek>button:hover{background:var(--gl-wash)}
.ot-gl-chips{display:flex;flex-wrap:wrap;gap:.4rem}
.ot-gl-chip{display:inline-flex;align-items:center;gap:.4rem;height:2.1rem;padding:0 .85rem;border:1px solid var(--gl-line);border-radius:99px;background:var(--gl-p);color:inherit;font-size:.83rem;font-weight:550;cursor:pointer;transition:background .25s,color .25s,scale .25s var(--gl-spring),border-color .25s}
.ot-gl-chip small{font-size:.74rem;font-weight:500;color:var(--gl-dim);font-variant-numeric:tabular-nums;transition:color .25s}
.ot-gl-chip svg{width:.95rem;height:.95rem}
.ot-gl-chip:hover{border-color:var(--gl-edge)}.ot-gl-chip:active{scale:.94}
.ot-gl-chip[aria-pressed=true]{background:var(--gl-ink);border-color:var(--gl-ink);color:var(--gl-p)}.ot-gl-chip[aria-pressed=true] small{color:inherit;opacity:.75}
.ot-gl-chip:focus-visible,.ot-gl-key:focus-visible,.ot-gl-seek>button:focus-visible{outline:2px solid var(--gl-h);outline-offset:2px}
.ot-gl-sort{display:inline-flex;gap:2px;padding:3px;border-radius:99px;background:var(--gl-wash)}
.ot-gl-sort>button{height:1.85rem;padding:0 .75rem;border:0;border-radius:99px;background:none;color:var(--gl-dim);font-size:.8rem;font-weight:550;cursor:pointer;transition:background .25s,color .25s,box-shadow .25s}
.ot-gl-sort>button[aria-pressed=true]{background:var(--gl-up);color:var(--gl-ink);box-shadow:0 1px 3px rgb(0 0 0/.16)}
.ot-gl-sort>button:focus-visible{outline:2px solid var(--gl-h)}
.ot-gl-key{display:inline-flex;align-items:center;justify-content:center;gap:.45rem;min-width:2.4rem;height:2.4rem;padding:0 .7rem;border:1px solid var(--gl-line);border-radius:99px;background:var(--gl-p);color:var(--gl-ink);font-size:.85rem;font-weight:600;cursor:pointer;transition:scale .25s var(--gl-spring),background .25s,border-color .25s}
.ot-gl-key svg{width:1.05rem;height:1.05rem}
.ot-gl-key:hover{border-color:var(--gl-edge)}.ot-gl-key:active{scale:.94}
.ot-gl-foot{display:flex;flex-direction:column;align-items:center;gap:.5rem;margin-top:1.4rem;font-size:.82rem;color:var(--gl-dim)}
.ot-gl-spy{display:block;width:1px;height:1px}
.ot-gl-spy>i{display:block}
@supports(animation-timeline:view()){.ot-gl-spy{animation:ot-gl-spy linear;animation-timeline:view()}@container style(--gl-near:1){.ot-gl .ot-gl-spy>i{animation:ot-gl-tick .4s linear infinite!important}}}
@keyframes ot-gl-spy{from,to{--gl-near:1}}
@keyframes ot-gl-tick{from{opacity:0}to{opacity:.01}}
.ot-gl-bad{display:flex;flex-wrap:wrap;align-items:center;gap:.6rem 1rem;margin-bottom:1rem;padding:.75rem 1rem;border-radius:.9rem;font-size:.875rem;color:var(--gl-bad);background:color-mix(in oklab,var(--gl-bad) 9%,transparent)}
.ot-gl-bad>p{margin:0;flex:1}
"#;

const HANDS: &str = r#".ot-gl-act{position:absolute;z-index:4;width:2.1rem;height:2.1rem;display:grid;place-items:center;border:0;border-radius:50%;color:#fff;background:rgb(12 10 9/.5);backdrop-filter:blur(10px) saturate(1.5);box-shadow:inset 0 0 0 1px rgb(255 255 255/.2);cursor:pointer;transition:opacity .2s,scale .3s var(--gl-spring),background .2s}
.ot-gl-act::before{content:"";position:absolute;inset:-5px}
.ot-gl-act svg{width:1.05rem;height:1.05rem}
.ot-gl-act:hover{scale:1.1;background:rgb(12 10 9/.72)}.ot-gl-act:active{scale:.88}
.ot-gl-act:focus-visible{outline:2px solid #fff;outline-offset:2px}
.ot-gl-act[data-do=like]{right:.5rem;top:.5rem}
.ot-gl-act[data-do=like][aria-pressed=true]{color:#fb7185}.ot-gl-act[data-do=like][aria-pressed=true] svg{fill:currentColor;animation:ot-gl-beat .5s var(--gl-spring)}
.ot-gl-act[data-do=pick]{left:.5rem;top:.5rem}
.ot-gl-act[data-do=pick]{background:rgb(12 10 9/.28);box-shadow:inset 0 0 0 2px rgb(255 255 255/.92),0 1px 5px rgb(0 0 0/.3)}.ot-gl-act[data-do=pick][aria-pressed=true]{background:var(--gl-h)}
.ot-gl-act[data-do=pick] svg{opacity:.0;transition:opacity .15s,scale .35s var(--gl-spring);scale:.3}.ot-gl-act[data-do=pick][aria-pressed=true] svg{opacity:1;scale:1}
.ot-gl-act[data-do=grip]{right:.5rem;bottom:.5rem;cursor:grab;touch-action:none}
.ot-gl-act[data-do=kill]{left:.5rem;bottom:.5rem}
.ot-gl-act[data-do=kill]:hover{background:#dc2626}
.ot-gl-act[data-do=cover]{left:.5rem;bottom:.5rem}.ot-gl-act[data-do=kill]~.ot-gl-act[data-do=cover]{left:3rem}
.ot-gl-act[data-do=cover][aria-pressed=true] svg{fill:#facc15;color:#facc15}
.ot-gl[data-pickable] .ot-gl-badge{left:3rem;top:.7rem}
@media(hover:hover){.ot-gl-tile:not(:hover,:focus-within)>.ot-gl-act:not([aria-pressed=true]){opacity:0}.ot-gl[data-choosing] .ot-gl-act[data-do=pick]{opacity:1!important}}
.ot-gl-tile .ot-gl-pic{transition:scale .35s var(--gl-spring),box-shadow .3s}
.ot-gl-tile[data-picked] .ot-gl-pic{scale:.92;box-shadow:0 0 0 3px var(--gl-p),0 0 0 6px var(--gl-h)}
.ot-gl-list[data-placed]>.ot-gl-tile[data-held]{z-index:9;transition:transform .45s var(--gl-spring),translate .45s var(--gl-spring);scale:1.04}
.ot-gl-list[data-drag]>.ot-gl-tile[data-held]{transition:none;cursor:grabbing}
.ot-gl-tile[data-held] .ot-gl-pic{box-shadow:0 34px 60px -20px rgb(0 0 0/.65),0 0 0 3px var(--gl-h)}
.ot-gl-list[data-drag]{user-select:none}
.ot-gl-list[data-drag]::before{content:"";position:fixed;inset:0;z-index:8;cursor:grabbing}
.ot-gl-list[data-drag] .ot-gl-hit,.ot-gl-list[data-drag] .ot-gl-act{cursor:grabbing}
.ot-gl-edge{width:0;margin-left:100cqw}.ot-gl-edge>.ot-gl-list{width:100cqw;margin-left:-100cqw}
.ot-gl-dock{position:sticky;bottom:1rem;z-index:20;display:flex;flex-wrap:wrap;align-items:center;gap:.35rem;width:fit-content;max-width:100%;margin:1rem auto 0;padding:.4rem .45rem .4rem 1rem;border-radius:1.4rem;color:#fff;background:rgb(28 25 23/.9);backdrop-filter:blur(18px) saturate(1.6);box-shadow:inset 0 0 0 1px rgb(255 255 255/.14),0 24px 50px -18px rgb(0 0 0/.6);font-size:.85rem;font-weight:550;transition:translate .5s var(--gl-spring),opacity .25s}
@starting-style{.ot-gl-dock{translate:0 2rem;opacity:0}}
.ot-gl-dock>span{margin-right:.5rem;font-variant-numeric:tabular-nums}
.ot-gl-dock button{display:inline-flex;align-items:center;gap:.4rem;height:2.1rem;padding:0 .75rem;border:0;border-radius:99px;background:none;color:inherit;font:inherit;cursor:pointer;transition:background .2s}
.ot-gl-dock button:hover{background:rgb(255 255 255/.14)}.ot-gl-dock button:focus-visible{outline:2px solid #fff}
.ot-gl-dock button[data-bad]{color:#fda4af}
.ot-gl-dock svg{width:1rem;height:1rem}
@keyframes ot-gl-beat{0%{scale:.6}45%{scale:1.35}100%{scale:1}}
"#;

const VIEWER: [&str; 5] = ["view", "stage", "head", "run", "rest"];

const VIEW: &str = r#".ot-gl-view{--gl-spring:SPRING;--gl-miss:#292524;--gl-t:3.9rem;--gl-b:7.6rem;--gl-s:.5rem;color:#fff;font-size:.9rem;line-height:1.4;-webkit-tap-highlight-color:transparent}
.ot-gl-pop{position:fixed;inset:0;width:100%;height:100%;max-width:none;max-height:none;margin:0;padding:0;border:0;overflow:hidden;overscroll-behavior:contain;background:rgb(12 10 9/var(--gl-shade,1));opacity:0;transition:opacity .32s,overlay .4s allow-discrete,display .4s allow-discrete}
.ot-gl-pop:popover-open{opacity:1}
@starting-style{.ot-gl-pop:popover-open{opacity:0}}
.ot-gl-pop::backdrop{background:none}
html:has(.ot-gl-pop:popover-open){overflow:hidden;scrollbar-gutter:stable}
.ot-gl-view:focus,.ot-gl-stage:focus{outline:none}
.ot-gl-amb{position:absolute;inset:0;overflow:hidden;pointer-events:none;opacity:var(--gl-shade,1)}
.ot-gl-amb>img{position:absolute;inset:-10%;width:120%;height:120%;object-fit:cover;filter:blur(70px) saturate(1.7) brightness(.62);opacity:.55;transition:opacity .7s;color:transparent;font-size:0}
@starting-style{.ot-gl-amb>img{opacity:0}}
.ot-gl-amb::after{content:"";position:absolute;inset:0;background:radial-gradient(transparent 30%,rgb(12 10 9/.72))}
.ot-gl-amb[data-tint]{background:var(--gl-tint)}
.ot-gl-pop:is(:has(>.ot-gl-amb[data-tint]),:has([data-near])) :is(.ot-gl-count,.ot-gl-tool:not([aria-pressed=true])){background:rgb(12 10 9/.62)}
"#;

const STAGE: &str = r#".ot-gl-stage{position:absolute;inset:0;overflow:clip;touch-action:none;user-select:none;-webkit-user-select:none;cursor:default}
.ot-gl-grab{position:absolute;inset:var(--gl-t) var(--gl-s) var(--gl-b);container:ot-gl-grab/size;transition:top .45s cubic-bezier(.2,.8,.2,1),left .45s cubic-bezier(.2,.8,.2,1),right .45s cubic-bezier(.2,.8,.2,1),bottom .45s cubic-bezier(.2,.8,.2,1)}
.ot-gl-mid{position:absolute;left:50%;top:50%;width:100%;height:100%}
.ot-gl-slide{position:absolute;left:-50%;top:-50%;width:100%;height:100%;display:grid;place-items:center;translate:calc(var(--d)*(100% + 5rem) + var(--gl-x,0px)) 0;transition:translate .42s cubic-bezier(.22,.8,.24,1),opacity .3s,scale .4s,width .4s,left .4s}
@starting-style{.ot-gl-slide[data-d="0"]{opacity:0;scale:.96}}
.ot-gl-slide[data-d="0"]{--d:0;z-index:2}.ot-gl-slide[data-d="1"]{--d:1}.ot-gl-slide[data-d="-1"]{--d:-1}
.ot-gl-slide[data-d=out]{--d:0;opacity:0;pointer-events:none}
.ot-gl-stage[data-hold] .ot-gl-slide,.ot-gl-stage[data-hold] .ot-gl-seen{transition:none}
.ot-gl-stage[data-roll] .ot-gl-seen{transition-duration:.12s}
.ot-gl-seen{display:grid;place-items:center;width:100%;height:100%;transition:translate .38s cubic-bezier(.2,.8,.2,1),scale .38s cubic-bezier(.2,.8,.2,1)}
.ot-gl-turn{display:grid;place-items:center;transition:rotate .45s var(--gl-spring),transform .45s cubic-bezier(.2,.8,.2,1)}
.ot-gl-frame{position:relative;display:grid;max-width:100cqw;max-height:100cqh;cursor:zoom-in;transition:width .4s cubic-bezier(.2,.8,.2,1),height .4s cubic-bezier(.2,.8,.2,1)}
.ot-gl-frame:has(>.ot-gl-img){background:#e7e5e4;border-radius:.6rem}.ot-gl-inline .ot-gl-frame:has(>.ot-gl-img){border-radius:0}.ot-gl-frame>.ot-gl-img{border-radius:inherit}
.ot-gl-frame>*{grid-area:1/1}
.ot-gl-frame>.ot-gl-img{position:static;width:auto;height:auto;min-height:0;max-width:100cqw;max-height:100cqh;object-fit:contain;box-shadow:0 40px 100px -30px rgb(0 0 0/.8)}
.ot-gl-frame>.ot-gl-img::after{display:none}
.ot-gl-frame[data-r]{width:min(100cqw,calc(100cqh*var(--r)),var(--w));aspect-ratio:var(--r);max-width:none;max-height:none}
.ot-gl-frame[data-r]>.ot-gl-img{width:100%;height:auto;min-height:100%;max-width:none;max-height:100%}
.ot-gl-turn[data-odd]>.ot-gl-frame{max-width:100cqh;max-height:100cqw}
.ot-gl-turn[data-odd]>.ot-gl-frame>.ot-gl-img{max-width:100cqh;max-height:100cqw}
.ot-gl-turn[data-odd]>.ot-gl-frame[data-r]{width:min(100cqh,calc(100cqw*var(--r)),var(--w));max-width:none;max-height:none}
.ot-gl-turn[data-odd]>.ot-gl-frame[data-r]>.ot-gl-img{max-width:none;max-height:100%}
.ot-gl-view[data-fill] .ot-gl-frame[data-r]{width:max(100cqw,calc(100cqh*var(--r)))}
.ot-gl-view[data-fill] .ot-gl-frame:not([data-r]){width:100cqw;height:100cqh}.ot-gl-view[data-fill] .ot-gl-frame:not([data-r])>.ot-gl-img{width:100%;height:100%;object-fit:cover}
.ot-gl-under{width:100%;height:100%;object-fit:cover;filter:blur(12px);color:transparent;font-size:0;clip-path:inset(0)}
.ot-gl-lost{display:grid;place-items:center;align-content:center;gap:.8rem;min-width:min(20rem,80cqw);min-height:14rem;padding:2rem;border-radius:1rem;text-align:center;color:rgb(255 255 255/.8);background:repeating-linear-gradient(135deg,rgb(255 255 255/.05) 0 12px,transparent 12px 24px),rgb(255 255 255/.05);box-shadow:inset 0 0 0 1px rgb(255 255 255/.12)}
.ot-gl-lost svg{width:2rem;height:2rem}
.ot-gl-frame[data-film]{width:min(100cqw,100cqh*var(--r,1.7778),78rem);align-content:center;cursor:default}
.ot-gl-stage[data-near]{cursor:grab}.ot-gl-stage[data-near] .ot-gl-frame{cursor:grab}
.ot-gl-stage[data-press],.ot-gl-stage[data-press] .ot-gl-frame{cursor:grabbing}
.ot-gl-stage[data-press]::after{content:"";position:absolute;inset:0;z-index:4}
.ot-gl-pin{position:absolute;z-index:3;width:1.9rem;height:1.9rem;margin:-.95rem;display:grid;place-items:center;border:0;border-radius:50%;padding:0;background:rgb(255 255 255/.28);backdrop-filter:blur(6px);cursor:pointer;transition:scale .3s var(--gl-spring);color:#fff;text-decoration:none}
.ot-gl-pin::before{content:"";width:.72rem;height:.72rem;border-radius:50%;background:#fff;box-shadow:0 2px 8px rgb(0 0 0/.5)}
.ot-gl-pin::after{content:"";position:absolute;inset:0;border-radius:50%;box-shadow:0 0 0 1.5px #fff;animation:ot-gl-ping 2.4s ease-out infinite}
.ot-gl-pin:is(:hover,:focus-visible){scale:1.15;z-index:6;outline:none}
.ot-gl-pin>span{position:absolute;left:50%;bottom:calc(100% + .55rem);translate:-50% .4rem;width:max-content;max-width:13rem;padding:.5rem .8rem;border-radius:.8rem;background:#fff;color:#1c1917;font-size:.8rem;font-weight:600;line-height:1.3;text-align:center;box-shadow:0 16px 40px -12px rgb(0 0 0/.6);opacity:0;pointer-events:none;transition:opacity .2s,translate .35s var(--gl-spring)}
.ot-gl-pin>span small{display:block;font-weight:500;color:#57534e}
.ot-gl-pin:is(:hover,:focus,:focus-visible)>span{opacity:1;translate:-50% 0}
@keyframes ot-gl-ping{to{inset:-.6rem;opacity:0}}
"#;

const HEAD: &str = r#".ot-gl-hud{position:absolute;inset:0;z-index:6;container:ot-gl-hud/inline-size;pointer-events:none;transition:opacity .3s}
.ot-gl-hud :is(button,a){pointer-events:auto}
.ot-gl-top{position:absolute;inset:0 0 auto;display:flex;align-items:center;justify-content:flex-end;gap:.35rem;padding:.65rem .75rem;padding-top:max(.65rem,env(safe-area-inset-top));background:linear-gradient(rgb(0 0 0/.42),transparent);transition:translate .4s cubic-bezier(.2,.8,.2,1),opacity .3s}
.ot-gl-count{margin-inline-end:auto;padding:.3rem .75rem;border-radius:99px;font-size:.78rem;font-weight:600;font-variant-numeric:tabular-nums;background:rgb(255 255 255/.12);box-shadow:inset 0 0 0 1px rgb(255 255 255/.14);backdrop-filter:blur(14px);white-space:nowrap}
.ot-gl-tool{position:relative;flex:none;display:inline-grid;place-items:center;width:2.6rem;height:2.6rem;border:0;border-radius:50%;padding:0;color:#fff;background:rgb(255 255 255/.1);box-shadow:inset 0 0 0 1px rgb(255 255 255/.13);backdrop-filter:blur(14px) saturate(1.5);cursor:pointer;text-decoration:none;transition:background .2s,scale .3s var(--gl-spring),opacity .2s,color .2s}
.ot-gl-tool svg{width:1.15rem;height:1.15rem}
.ot-gl-tool:hover{background:rgb(255 255 255/.24)}.ot-gl-tool:active{scale:.9}
.ot-gl-tool:focus-visible{outline:2px solid #fff;outline-offset:2px}
.ot-gl-tool[aria-disabled=true]{opacity:.35;cursor:default}
.ot-gl-tool[aria-pressed=true]{background:#fff;color:#1c1917}
.ot-gl-tool[data-do=like][aria-pressed=true]{background:rgb(251 113 133/.24);color:#fb7185}.ot-gl-tool[data-do=like][aria-pressed=true] svg{fill:currentColor;animation:ot-gl-pop .5s var(--gl-spring)}
@keyframes ot-gl-pop{0%{scale:.6}45%{scale:1.35}100%{scale:1}}
.ot-gl-tip{position:absolute;right:50%;top:calc(100% + .45rem);translate:50% -.25rem;padding:.25rem .55rem;border-radius:.5rem;font-size:.72rem;font-weight:550;white-space:nowrap;color:#fff;background:rgb(12 10 9/.9);box-shadow:inset 0 0 0 1px rgb(255 255 255/.14);opacity:0;pointer-events:none;transition:opacity .15s .1s,translate .25s .1s}
@media(hover:hover){.ot-gl-tool:hover>.ot-gl-tip{opacity:1;translate:50% 0}}
.ot-gl-tool:last-child>.ot-gl-tip{right:0;translate:0}
.ot-gl-way{position:absolute;top:calc(var(--gl-t) + (100% - var(--gl-t) - var(--gl-b))/2);margin-top:-1.5rem;width:3rem;height:3rem}
.ot-gl-way[data-way=back]{left:.9rem}.ot-gl-way[data-way=next]{right:.9rem}
.ot-gl-low-bar{position:absolute;inset:auto 0 0;display:grid;justify-items:center;gap:.7rem;padding:1.6rem .75rem max(.8rem,env(safe-area-inset-bottom));background:linear-gradient(transparent,rgb(0 0 0/.5));transition:translate .4s cubic-bezier(.2,.8,.2,1),opacity .3s}
.ot-gl-words{max-width:42rem;margin:0;padding:0 1rem;text-align:center;text-shadow:0 1px 3px rgb(0 0 0/.6);transition:opacity .3s,translate .4s var(--gl-spring)}
@starting-style{.ot-gl-words{opacity:0;translate:0 .4rem}}
.ot-gl-words b{display:block;font-size:.95rem;font-weight:600;letter-spacing:-.01em}
.ot-gl-words span{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;color:rgb(255 255 255/.86);font-size:.84rem}
"#;

const RUN: &str = r#".ot-gl-strip{position:relative;width:min(100%,46rem);height:3.4rem;overflow:clip;mask:linear-gradient(90deg,transparent,#000 14%,#000 86%,transparent)}
.ot-gl-run{--gl-u:3.45rem;position:absolute;left:50%;top:.2rem;height:3rem;translate:calc(var(--n)*var(--gl-u)*-1) 0;transition:translate .45s cubic-bezier(.2,.8,.2,1)}
.ot-gl-thumb{position:absolute;top:0;left:calc(var(--n)*var(--gl-u));width:3rem;height:3rem;margin-left:-1.5rem;padding:0;border:0;border-radius:.6rem;overflow:hidden;cursor:pointer;opacity:.5;background:rgb(255 255 255/.12);transition:opacity .25s,scale .35s var(--gl-spring),box-shadow .25s}
.ot-gl-thumb:hover{opacity:.85}
.ot-gl-thumb[aria-current=true]{opacity:1;scale:1.08;box-shadow:0 0 0 2px #fff}
.ot-gl-thumb:focus-visible{outline:2px solid #fff;outline-offset:2px;opacity:1}
.ot-gl-thumb>.ot-gl-img{position:absolute;inset:0}
"#;

const REST: &str = r#".ot-gl-say{position:absolute;left:50%;bottom:calc(var(--gl-b) + .4rem);translate:-50% 0;padding:.4rem .9rem;border-radius:99px;font-size:.8rem;font-weight:600;font-variant-numeric:tabular-nums;color:#1c1917;background:rgb(255 255 255/.94);box-shadow:0 12px 30px -10px #000;transition:opacity .25s,translate .35s var(--gl-spring)}
@starting-style{.ot-gl-say{opacity:0;translate:-50% .6rem}}
.ot-gl-pace{position:absolute;inset:0 0 auto;height:3px;background:rgb(255 255 255/.16);overflow:hidden}
.ot-gl-pace>i{position:absolute;inset:0;background:#fff;transform-origin:0 50%;animation:ot-gl-pace var(--gl-turn,4s) linear both}
.ot-gl-view[data-halt] .ot-gl-pace>i,.ot-gl-view[data-halt] .ot-gl-bars i{animation-play-state:paused}
@keyframes ot-gl-pace{from{scale:0 1}}
.ot-gl-view[data-quiet] .ot-gl-top{translate:0 -100%;opacity:0}.ot-gl-view[data-quiet] .ot-gl-low-bar{translate:0 60%;opacity:0}.ot-gl-view[data-quiet] .ot-gl-way{opacity:0}
.ot-gl-view[data-quiet] .ot-gl-hud:focus-within>*{translate:0;opacity:1}
.ot-gl-view[data-bare]{--gl-b:5rem}
.ot-gl-view:has(>.ot-gl-stage[data-press]) .ot-gl-hud *{pointer-events:none!important}
.ot-gl-view[data-near] .ot-gl-low-bar{opacity:0;pointer-events:none;visibility:hidden}
.ot-gl-view[data-down] .ot-gl-hud{opacity:0}
.ot-gl-side-panel{position:absolute;z-index:7;inset:0 0 0 auto;width:min(21rem,100%);padding:1.2rem 1.25rem 2rem;overflow-y:auto;overscroll-behavior:contain;background:rgb(20 18 16/.78);backdrop-filter:blur(30px) saturate(1.7);box-shadow:inset 1px 0 0 rgb(255 255 255/.1);transition:translate .45s cubic-bezier(.2,.8,.2,1),opacity .3s,visibility .45s}
.ot-gl-side-panel[data-shut]{translate:100% 0;opacity:0;visibility:hidden}
.ot-gl-view[data-info] .ot-gl-hud{right:min(21rem,100%)}.ot-gl-view[data-info] .ot-gl-grab{right:calc(min(21rem,100%) + var(--gl-s))}
.ot-gl-side-panel h2{margin:0;padding-right:2.6rem;font-size:1.15rem;font-weight:650;letter-spacing:-.02em;line-height:1.25;text-wrap:balance}
.ot-gl-side-panel p{margin:.5rem 0 0;color:rgb(255 255 255/.8);font-size:.88rem;text-wrap:pretty}
.ot-gl-side-panel>.ot-gl-tool{position:absolute;right:.9rem;top:.9rem;width:2.2rem;height:2.2rem}
.ot-gl-who{display:flex;align-items:center;gap:.65rem;margin-top:1rem;font-weight:600}
.ot-gl-who>img,.ot-gl-who>i{width:2.1rem;height:2.1rem;border-radius:50%;object-fit:cover;font-style:normal;display:grid;place-items:center;font-size:.75rem;background:var(--gl-h,#ea580c);color:#fff}
.ot-gl-who small{display:block;font-weight:500;color:rgb(255 255 255/.66)}
.ot-gl-facts{display:grid;gap:0;margin:1.1rem 0 0;border-radius:.9rem;background:rgb(255 255 255/.06);box-shadow:inset 0 0 0 1px rgb(255 255 255/.08)}
.ot-gl-facts>div{display:flex;gap:.8rem;align-items:center;padding:.62rem .85rem}
.ot-gl-facts>div+div{border-top:1px solid rgb(255 255 255/.08)}
.ot-gl-facts dt{display:flex;align-items:center;gap:.5rem;color:rgb(255 255 255/.68);font-size:.8rem}
.ot-gl-facts dt svg{width:.95rem;height:.95rem}
.ot-gl-facts dd{margin:0 0 0 auto;font-size:.84rem;font-weight:600;text-align:end;font-variant-numeric:tabular-nums;overflow-wrap:anywhere}
.ot-gl-tags{display:flex;flex-wrap:wrap;gap:.35rem;margin-top:1rem}
.ot-gl-tags>span{padding:.22rem .65rem;border-radius:99px;font-size:.75rem;font-weight:550;background:rgb(255 255 255/.12)}
.ot-gl-all{position:absolute;inset:0;z-index:8;overflow-y:auto;overscroll-behavior:contain;padding:4.4rem 1rem 2rem;background:rgb(12 10 9/.86);backdrop-filter:blur(26px);transition:opacity .25s}
@starting-style{.ot-gl-all{opacity:0}}
.ot-gl-all>div{display:grid;gap:.5rem;grid-template-columns:repeat(auto-fill,minmax(min(7.5rem,30%),1fr));max-width:70rem;margin:0 auto}
.ot-gl-all .ot-gl-thumb{position:relative;left:auto;margin:0;width:100%;height:auto;aspect-ratio:1;opacity:1}
.ot-gl-all .ot-gl-thumb[aria-current=true]{scale:1;box-shadow:0 0 0 3px #fff}
.ot-gl-all>.ot-gl-tool{position:fixed;right:.75rem;top:.65rem;z-index:2}
.ot-gl-all>h2{position:absolute;left:1.2rem;top:1.15rem;margin:0;font-size:1.05rem;font-weight:650}
.ot-gl-view[data-pair] .ot-gl-slide[data-d="0"]{left:-50%;width:calc(50% - .4rem)}.ot-gl-view[data-pair] .ot-gl-slide[data-d="1"]{--d:0;left:.4rem;width:calc(50% - .4rem);opacity:1}
.ot-gl-view[data-pair] .ot-gl-slide{overflow:hidden;--gl-x:0px!important}.ot-gl-view[data-pair] .ot-gl-slide[data-d="-1"]{opacity:0}
.ot-gl-view[data-pair] .ot-gl-frame[data-r]{width:min(calc(50cqw - .4rem),calc(100cqh*var(--r)),var(--w))}.ot-gl-view[data-pair] .ot-gl-frame,.ot-gl-view[data-pair] .ot-gl-frame>.ot-gl-img{max-width:calc(50cqw - .4rem)}
@media(min-width:640px){.ot-gl-pop{--gl-s:4.8rem}}
@media(max-width:639px){.ot-gl-side-panel{inset:auto 0 0;width:100%;max-height:58%;border-radius:1.4rem 1.4rem 0 0;box-shadow:inset 0 1px 0 rgb(255 255 255/.14)}.ot-gl-side-panel[data-shut]{translate:0 100%}.ot-gl-view[data-info] .ot-gl-hud{right:0}.ot-gl-view[data-info] .ot-gl-grab{right:var(--gl-s);bottom:58%}.ot-gl-view[data-info] :is(.ot-gl-low-bar,.ot-gl-way){opacity:0;visibility:hidden}}
@container ot-gl-hud (max-width:560px){.ot-gl-tool[data-wide]{display:none}.ot-gl-pop .ot-gl-way{display:none}.ot-gl-tool{width:2.45rem;height:2.45rem}.ot-gl-top{gap:.28rem;padding-inline:.5rem}}
@container ot-gl-hud (max-width:385px){.ot-gl-top .ot-gl-tool{flex:0 1 2.2rem;min-width:1.8rem;height:2.2rem;border-radius:99px}.ot-gl-top{gap:.2rem;padding-inline:.4rem}.ot-gl-count{padding-inline:.5rem}}
@media(prefers-reduced-motion:reduce){.ot-gl-view *,.ot-gl-view{transition-duration:.01s!important}.ot-gl-pin::after{animation:none}}
@media(forced-colors:active){.ot-gl-tool,.ot-gl-count{border:1px solid ButtonText}.ot-gl-thumb[aria-current=true]{outline:3px solid Highlight}}
@media print{.ot-gl-pop{display:none!important}}
"#;

const INLINE: &str = r#".ot-gl-view.ot-gl-inline{position:relative;border-radius:var(--gl-r);overflow:clip;background:#0c0a09;aspect-ratio:var(--gl-ratio);--gl-t:0px;--gl-b:0px;--gl-s:0px}
.ot-gl-inline :is(.ot-gl-count,.ot-gl-tool:not([aria-pressed=true])){background:rgb(12 10 9/.62)}.ot-gl-inline .ot-gl-tool:not([aria-pressed=true]):hover{background:rgb(12 10 9/.85)}
.ot-gl-inline .ot-gl-stage{touch-action:pan-y}.ot-gl-inline .ot-gl-stage[data-near]{touch-action:none}
.ot-gl-inline:focus-within:has(.ot-gl-stage:focus-visible){outline:2px solid var(--gl-h);outline-offset:3px}
.ot-gl-inline .ot-gl-stage[data-press]::after{position:fixed}
.ot-gl-inline .ot-gl-side-panel{inset:0 0 0 auto;max-height:none;border-radius:0;width:min(17rem,100%)}.ot-gl-view.ot-gl-inline[data-info] .ot-gl-hud{right:min(17rem,100%)}.ot-gl-view.ot-gl-inline[data-info] .ot-gl-grab{right:0;bottom:var(--gl-b)}
.ot-gl-inline .ot-gl-say{bottom:1rem}
.ot-gl-inline .ot-gl-way{top:50%}
.ot-gl-inline .ot-gl-low-bar{padding-bottom:1rem}
.ot-gl-inline:not([data-story]) :is(.ot-gl-top,.ot-gl-low-bar){background:none}
.ot-gl-inline:not([data-story]) .ot-gl-words{padding:.4rem .95rem;border-radius:1.1rem;background:rgb(12 10 9/.62);backdrop-filter:blur(14px) saturate(1.5);text-shadow:none}
.ot-gl-inline .ot-gl-frame>.ot-gl-img{box-shadow:none}
@media(hover:hover){.ot-gl-inline:not([data-story],:hover,:focus-within) :is(.ot-gl-way,.ot-gl-tool:not([aria-pressed=true])){opacity:0}}
.ot-gl-view.ot-gl-inline:fullscreen{border-radius:0;aspect-ratio:auto;--gl-t:3.9rem;--gl-b:3.9rem}
.ot-gl-deck{display:grid;gap:.75rem;min-width:0}
.ot-gl-deck>.ot-gl-strip{width:100%;height:5rem}
.ot-gl-deck>.ot-gl-strip>.ot-gl-run{--gl-u:4.9rem;top:.3rem;height:4.4rem}
.ot-gl-deck>.ot-gl-strip .ot-gl-thumb{width:4.4rem;height:4.4rem;margin-left:-2.2rem;opacity:.62;border-radius:min(var(--gl-r),.9rem);background:var(--gl-wash)}
.ot-gl-deck>.ot-gl-strip .ot-gl-thumb:hover{opacity:.9}
.ot-gl-deck>.ot-gl-strip .ot-gl-thumb[aria-current=true]{opacity:1;scale:.92;box-shadow:0 0 0 2px var(--gl-p),0 0 0 4px var(--gl-h)}
.ot-gl-deck>.ot-gl-strip .ot-gl-thumb:focus-visible{outline-color:var(--gl-h)}
@container ot-gl (min-width:560px){.ot-gl-deck[data-thumbs=left]{grid-template-columns:5rem minmax(0,1fr)}.ot-gl-deck[data-thumbs=right]{grid-template-columns:minmax(0,1fr) 5rem}.ot-gl-deck[data-thumbs=left]>.ot-gl-strip{order:-1}
.ot-gl-deck:is([data-thumbs=left],[data-thumbs=right])>.ot-gl-strip{height:100%;mask-image:linear-gradient(transparent,#000 12%,#000 88%,transparent)}
.ot-gl-deck:is([data-thumbs=left],[data-thumbs=right])>.ot-gl-strip>.ot-gl-run{top:50%;translate:0 calc(var(--n)*var(--gl-u)*-1)}
.ot-gl-deck:is([data-thumbs=left],[data-thumbs=right])>.ot-gl-strip .ot-gl-thumb{left:0;top:calc(var(--n)*var(--gl-u));margin-top:-2.2rem}}
"#;

const STORY: &str = r#".ot-gl-view.ot-gl-inline[data-story]{width:100%;max-width:var(--gl-wide,22rem);margin:0 auto;aspect-ratio:9/16;border-radius:max(var(--gl-r),1.5rem);box-shadow:0 40px 80px -40px rgb(0 0 0/.7)}
.ot-gl-bars{position:absolute;inset:.7rem .8rem auto;display:flex;gap:.25rem;z-index:2}
.ot-gl-bars>span{position:relative;flex:1;height:3px;border-radius:9px;overflow:hidden;background:rgb(255 255 255/.34)}
.ot-gl-bars i{position:absolute;inset:0;background:#fff;border-radius:inherit;transform-origin:0 50%}
.ot-gl-bars [data-bar=wait] i{scale:0 1}
.ot-gl-bars [data-run] i{animation:ot-gl-pace var(--gl-turn,4s) linear both}
.ot-gl-inline[data-story] .ot-gl-top{padding-top:1.35rem}
.ot-gl-inline[data-story] .ot-gl-who{margin:0;margin-inline-end:auto;font-size:.84rem;text-shadow:0 1px 3px rgb(0 0 0/.5)}
.ot-gl-inline[data-story] .ot-gl-words{justify-self:start;text-align:start;padding:0 .4rem}
.ot-gl-zone{position:absolute;top:5rem;bottom:0;width:34%;border:0;padding:0;background:none;cursor:pointer;opacity:0}
.ot-gl-zone[data-way=back]{left:0}.ot-gl-zone[data-way=next]{right:0;width:66%}
.ot-gl-zone:focus-visible{opacity:1;outline:2px solid #fff;outline-offset:-6px;border-radius:1.2rem}
"#;

pub fn sheet(names: &[&str]) -> String {
    let mut out = String::from("@layer components{");
    out.push_str(&PICTURE.replace("MISS", MISS));
    for name in names.iter().flat_map(|name| if *name == "viewer" { &VIEWER[..] } else { std::slice::from_ref(name) }) {
        let piece = match *name {
            "tile" => TILE,
            "placed" => PLACED,
            "flow" => FLOW,
            "rail" => RAIL,
            "carousel" => CAROUSEL,
            "coverflow" => COVERFLOW,
            "strip" => STRIP,
            "marquee" => MARQUEE,
            "accordion" => ACCORDION,
            "honeycomb" => HONEYCOMB,
            "polaroid" => POLAROID,
            "orbit" => ORBIT,
            "parallax" => PARALLAX,
            "days" => DAYS,
            "map" => MAP,
            "compare" => COMPARE,
            "stack" => PILE,
            "hover" => HOVER,
            "caps" => CAPS,
            "frames" => FRAMES,
            "shapes" => SHAPES,
            "wave" => WAVE,
            "arrive" => ARRIVE,
            "bones" => BONES,
            "tools" => TOOLS,
            "hands" => HANDS,
            "view" => VIEW,
            "stage" => STAGE,
            "head" => HEAD,
            "run" => RUN,
            "rest" => REST,
            "inline" => INLINE,
            "story" => STORY,
            _ => SKINS.iter().find(|(known, _)| known == name).map_or("", |(_, css)| css),
        };
        out.push_str(&piece.replace("SPRING", SPRING));
    }
    out.push('}');
    out.lines().collect()
}
