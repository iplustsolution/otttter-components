use super::gallery_css::SPRING;
use crate::kit::fx;

const CORE: &str = r#"@property --lb-k{syntax:"<number>";inherits:true;initial-value:0}
:where(.ot-lb [data-b]){display:block}
.ot-lb{--lb-hi:var(--lb-p);anchor-scope:--ot-lb;min-width:0}
span.ot-lb{display:inline}
.ot-lb-pop{--gl-spring:SPRING;--gl-miss:#292524;--gl-t:3.9rem;--gl-b:7.6rem;--gl-s:.5rem;--lb-bg:rgb(12 10 9/.96);--lb-on:#fff;--lb-soft:rgb(255 255 255/.8);--lb-chip:rgb(28 25 23/.66);--lb-lift:rgb(68 64 60/.92);--lb-rim:rgb(255 255 255/.18);--lb-fade:rgb(0 0 0/.55);
position:fixed;inset:0;z-index:2147483000;width:100%;height:100%;max-width:none;max-height:none;margin:0;padding:0;border:0;overflow:hidden;overscroll-behavior:contain;background:none;color:var(--lb-on);font-size:.9rem;font-weight:400;line-height:1.45;letter-spacing:normal;text-align:start;white-space:normal;cursor:default;-webkit-tap-highlight-color:transparent;display:none;transition:overlay .44s allow-discrete,display .44s allow-discrete}
.ot-lb-popOPEN{display:block}.ot-lb-pop:focus{outline:none}
.ot-lb-pop::backdrop{background:none}
.ot-lb-pop:where([data-bare]){--gl-b:5rem}
html:has(.ot-lb-popOPEN:not([data-lay=mini])){overflow:hidden;scrollbar-gutter:stable}
.ot-lb-hall{position:absolute;inset:0;overflow:clip}
.ot-lb-hall:fullscreen{background:#0c0a09}
.ot-lb-hall::backdrop{background:#0c0a09}
.ot-lb-shade{position:absolute;inset:0;overflow:hidden;pointer-events:none;background:var(--lb-bg);opacity:0;transition:opacity .34s}
.ot-lb-popOPEN .ot-lb-shade{opacity:var(--gl-shade,1)}
.ot-lb-veil{position:absolute;inset:0;width:100%;height:100%;padding:0;border:0;background:none;cursor:default;outline:none}
.ot-lb-panel{position:absolute;inset:0;pointer-events:none}
.ot-lb-panel>*{pointer-events:auto}
.ot-lb-view{position:absolute;inset:0;min-width:0;min-height:0}
.ot-lb-hud{position:absolute;inset:0;z-index:6;container:ot-lb-hud/inline-size;pointer-events:none;opacity:0;transition:opacity .28s,right .45s cubic-bezier(.2,.8,.2,1)}
.ot-lb-popOPEN .ot-lb-hud{opacity:1}
@starting-style{.ot-lb-popOPEN :is(.ot-lb-shade,.ot-lb-hud){opacity:0}}
.ot-lb-view :is(.ot-gl-stage,.ot-gl-stage:focus){outline:none}
.ot-lb-view .ot-gl-frame:has(>.ot-gl-img){background:#e7e5e4}
.ot-lb-view .ot-gl-frame{transition:none}
.ot-lb-popOPEN .ot-gl-stage:focus-visible::before{content:"";position:absolute;inset:3px;z-index:5;border-radius:.8rem;pointer-events:none;box-shadow:inset 0 0 0 2px var(--lb-on);opacity:.2}
.ot-lb-hud :is(button,a){pointer-events:auto}
.ot-lb-tool{position:relative;flex:none;display:inline-grid;place-items:center;width:2.6rem;height:2.6rem;border:0;border-radius:50%;padding:0;color:var(--lb-on);background:var(--lb-chip);box-shadow:inset 0 0 0 1px var(--lb-rim);backdrop-filter:blur(14px) saturate(1.5);cursor:pointer;text-decoration:none;transition:background .2s,scale .3s var(--gl-spring),opacity .2s,color .2s}
.ot-lb-tool svg{width:1.15rem;height:1.15rem}
.ot-lb-tool:hover{background:var(--lb-lift)}.ot-lb-tool:active{scale:.9}
:is(.ot-lb-tool,.ot-lb-key,.ot-lb-more,.ot-lb-out,.ot-lb-cta,.ot-lb-dots>button):focus-visible{outline:2px solid currentColor;outline-offset:2px}
.ot-lb-tool[aria-disabled=true]{opacity:.38;cursor:default}
.ot-lb-tool[aria-pressed=true]{background:var(--lb-on);color:#1c1917}
.ot-lb-tool[data-do=like][aria-pressed=true]{background:#fff;color:#e11d48}.ot-lb-tool[data-do=like][aria-pressed=true] svg{fill:currentColor;animation:ot-lb-pop .5s var(--gl-spring)}
@keyframes ot-lb-pop{0%{scale:.6}45%{scale:1.35}100%{scale:1}}
.ot-lb-tip{position:absolute;right:50%;top:calc(100% + .45rem);translate:50% -.25rem;padding:.25rem .55rem;border-radius:.5rem;font-size:.72rem;font-weight:550;white-space:nowrap;color:#fff;background:#1c1917;box-shadow:inset 0 0 0 1px rgb(255 255 255/.14);opacity:0;pointer-events:none;transition:opacity .15s .1s,translate .25s .1s}
@media(hover:hover){.ot-lb-tool:hover>.ot-lb-tip{opacity:1;translate:50% 0}}
.ot-lb-tool:last-child>.ot-lb-tip{right:0;translate:0}
.ot-lb-top{position:absolute;inset:0 0 auto;z-index:3;display:flex;align-items:center;justify-content:flex-end;gap:.35rem;padding:.65rem .75rem;padding-top:max(.65rem,env(safe-area-inset-top));transition:translate .4s cubic-bezier(.2,.8,.2,1),opacity .3s}
.ot-lb-count{margin-inline-end:auto;padding:.34rem .8rem;border-radius:99px;font-size:.78rem;font-weight:600;font-variant-numeric:tabular-nums;white-space:nowrap;background:var(--lb-chip);box-shadow:inset 0 0 0 1px var(--lb-rim);backdrop-filter:blur(14px)}
.ot-lb-low{position:absolute;inset:auto 0 0;z-index:2;display:grid;justify-items:center;gap:.4rem;padding:1.6rem .75rem max(.55rem,env(safe-area-inset-bottom));transition:translate .4s cubic-bezier(.2,.8,.2,1),opacity .3s}
.ot-lb-words{max-width:min(42rem,100%);margin:0;padding:.35rem 1.1rem .4rem;border-radius:1.1rem;text-align:center;background:var(--lb-chip);box-shadow:inset 0 0 0 1px var(--lb-rim);backdrop-filter:blur(16px) saturate(1.5);transition:opacity .3s,translate .4s var(--gl-spring)}
@starting-style{.ot-lb-words{opacity:0;translate:0 .4rem}}
.ot-lb-words b{display:block;font-size:.93rem;font-weight:600;letter-spacing:-.01em}
.ot-lb-words>span{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;color:var(--lb-soft);font-size:.84rem}
.ot-lb-words>span[data-open]{display:block;max-height:38dvh;overflow-y:auto;pointer-events:auto;text-align:start}
.ot-lb-more{border:0;background:none;padding:.15rem .5rem;border-radius:.4rem;color:inherit;font-size:.8rem;font-weight:650;cursor:pointer;text-decoration:underline;text-underline-offset:3px}
.ot-lb-say{position:absolute;left:50%;bottom:calc(var(--gl-b) + .6rem);z-index:4;translate:-50% 0;max-width:calc(100% - 2rem);width:max-content;padding:.45rem 1rem;border-radius:99px;font-size:.8rem;font-weight:600;font-variant-numeric:tabular-nums;color:#1c1917;background:#fff;box-shadow:0 12px 30px -10px rgb(0 0 0/.7),0 0 0 1px rgb(0 0 0/.06);transition:opacity .25s,translate .35s var(--gl-spring)}
@starting-style{.ot-lb-say{opacity:0;translate:-50% .6rem}}
.ot-lb-ring{position:absolute;left:50%;top:50%;z-index:-1;width:2.4rem;height:2.4rem;margin:-1.2rem;border-radius:50%;border:3px solid rgb(120 113 108/.35);border-top-color:#78716c;animation:ot-lb-spin .8s linear infinite}
.ot-gl-frame:has(>.ot-lb-ring){isolation:isolate}.ot-gl-frame:has(>.ot-lb-ring):not([data-r]){min-width:9rem;min-height:9rem}
@keyframes ot-lb-spin{to{rotate:1turn}}
.ot-lb-key{display:inline-flex;align-items:center;gap:.45rem;margin-top:.4rem;padding:.5rem 1rem;border:0;border-radius:99px;font-size:.85rem;font-weight:600;color:#1c1917;background:#fff;cursor:pointer;transition:scale .3s var(--gl-spring)}
.ot-lb-key:active{scale:.95}.ot-lb-key svg{width:1rem!important;height:1rem!important}
.ot-lb-view .ot-gl-lost{color:#fafaf9;background:repeating-linear-gradient(135deg,#292524 0 12px,#1c1917 12px 24px)}
.ot-lb-blank{display:grid;place-items:center;width:100%;height:100%;min-width:3rem;min-height:3rem;color:#fff}.ot-lb-blank svg{width:1.3rem;height:1.3rem}
.ot-lb-tiny{position:absolute;inset:0;display:grid;place-items:center;color:#fff;background:rgb(12 10 9/.35)}.ot-lb-tiny svg{width:1rem;height:1rem}
.ot-lb-edge{position:absolute;width:1px;height:1px;opacity:0;pointer-events:none}
.ot-lb-bell{position:absolute;width:0;height:0;animation:ot-lb-bell .01s}
@keyframes ot-lb-bell{to{opacity:0}}
.ot-lb-pop[data-near] .ot-lb-low{opacity:0;pointer-events:none;visibility:hidden}
.ot-lb-pop[data-down] .ot-lb-hud{opacity:0}
.ot-lb-pop:has(.ot-gl-stage[data-press]) .ot-lb-hud *{pointer-events:none!important}
.ot-lb-pop[data-quiet] .ot-lb-top{translate:0 -100%;opacity:0}.ot-lb-pop[data-quiet] .ot-lb-low{translate:0 60%;opacity:0}.ot-lb-pop[data-quiet] .ot-lb-way{opacity:0}
.ot-lb-pop[data-quiet] .ot-lb-hud:focus-within>*{translate:0;opacity:1}
.ot-lb-deep{position:absolute;inset:0;width:100%;height:100%;max-width:none;color:transparent;font-size:0;pointer-events:none}
.ot-lb-lens{position:absolute;z-index:5;width:190px;height:190px;margin:-95px;border-radius:50%;overflow:hidden;pointer-events:none;background:#e7e5e4;box-shadow:0 0 0 3px #fff,0 18px 50px -12px rgb(0 0 0/.7);cursor:none}
.ot-gl-frame:has(.ot-gl-pin:is(:hover,:focus-visible))>.ot-lb-lens{opacity:0}
.ot-lb-lens>img{position:absolute;left:0;top:0;max-width:none}
@starting-style{.ot-lb-lens{scale:.4;opacity:0}}
.ot-lb-lens{transition:scale .3s var(--gl-spring),opacity .2s}
.ot-lb-map{position:absolute;left:.9rem;bottom:1rem;z-index:4;border-radius:.6rem;overflow:hidden;pointer-events:auto;cursor:crosshair;touch-action:none;background:#e7e5e4;box-shadow:0 0 0 2px #fff,0 14px 34px -10px rgb(0 0 0/.8);transition:opacity .25s}
@starting-style{.ot-lb-map{opacity:0}}
.ot-lb-map>*{pointer-events:none}
.ot-lb-map>img{width:100%;height:100%;object-fit:cover}
.ot-lb-map>i{position:absolute;border-radius:.2rem;box-shadow:0 0 0 2px #fff,0 0 0 3px rgb(0 0 0/.5),0 0 0 999px rgb(12 10 9/.45)}
.ot-lb-amb{position:absolute;inset:0;overflow:hidden;pointer-events:none;background:#1c1917}
.ot-lb-amb>img{position:absolute;inset:-12%;width:124%;height:124%;max-width:none;object-fit:cover;filter:blur(56px) saturate(1.6) brightness(.66);transition:opacity .6s;color:transparent;font-size:0}
@starting-style{.ot-lb-amb>img{opacity:0}}
.ot-lb-amb[data-tint]{background:var(--lb-tint)}
@media(min-width:640px){.ot-lb-pop:not([data-lay=medium]){--gl-s:4.8rem}}
@container ot-lb-hud (max-width:560px){.ot-lb-tool[data-wide]{display:none}.ot-lb-tool{width:2.45rem;height:2.45rem}.ot-lb-top{gap:.28rem;padding-inline:.5rem}}
@container ot-lb-hud (max-width:385px){.ot-lb-top .ot-lb-tool{flex:0 1 2.3rem;min-width:1.9rem;height:2.3rem;border-radius:99px}.ot-lb-top{gap:.2rem;padding-inline:.4rem}.ot-lb-count{padding-inline:.55rem}}
@media(prefers-reduced-motion:reduce){.ot-lb-pop,.ot-lb-pop *{transition-duration:.01s!important}.ot-lb-ring{animation-duration:2.4s}}
@media(forced-colors:active){.ot-lb-tool,.ot-lb-count,.ot-lb-words{border:1px solid ButtonText}.ot-lb-shade{background:Canvas}}
@media print{.ot-lb-pop{display:none!important}}
"#;

const MANY: &str = r#".ot-lb-hud>.ot-lb-way{position:absolute;z-index:3;top:calc(var(--gl-t) + (100% - var(--gl-t) - var(--gl-b))/2);margin-top:-1.5rem;width:3rem;height:3rem}
.ot-lb-hud>.ot-lb-way[data-way=back]{left:.9rem}.ot-lb-hud>.ot-lb-way[data-way=next]{right:.9rem}
.ot-lb-dots{display:flex;align-items:center;gap:.1rem;padding:.2rem .5rem;border-radius:99px;background:var(--lb-chip);box-shadow:inset 0 0 0 1px var(--lb-rim);backdrop-filter:blur(14px)}
.ot-lb-dots>button{position:relative;width:1.25rem;height:1.5rem;border:0;padding:0;background:none;cursor:pointer;border-radius:99px;color:var(--lb-on)}
.ot-lb-dots>button::before{content:"";position:absolute;left:50%;top:50%;width:.45rem;height:.45rem;translate:-50% -50%;border-radius:99px;background:currentColor;opacity:.45;transition:width .35s var(--gl-spring),opacity .2s}
.ot-lb-dots>button:hover::before{opacity:.8}.ot-lb-dots>[aria-current=true]::before{width:1.05rem;opacity:1}
.ot-lb-pace{position:absolute;inset:0 0 auto;z-index:4;height:3px;background:rgb(128 128 128/.35);overflow:hidden}
.ot-lb-pace>i{position:absolute;inset:0;background:var(--lb-on);transform-origin:0 50%;animation:ot-lb-pace var(--lb-turn,4s) linear both}
.ot-lb-pop[data-halt] :is(.ot-lb-pace>i,.ot-lb-bars i){animation-play-state:paused}
@keyframes ot-lb-pace{from{scale:0 1}}
.ot-lb-low .ot-gl-thumb{background:rgb(120 113 108/.5)}.ot-lb-low .ot-gl-thumb[aria-current=true]{box-shadow:0 0 0 2px var(--lb-on)}
@container ot-lb-hud (max-width:560px){.ot-lb-way:not([data-stay]){display:none}.ot-lb-hud>.ot-lb-way[data-stay]{top:auto;bottom:4.35rem;margin:0;width:2.5rem;height:2.5rem}.ot-lb-hud>.ot-lb-way[data-way=back]{left:.5rem}.ot-lb-hud>.ot-lb-way[data-way=next]{right:.5rem}.ot-lb-way[data-stay]~.ot-lb-low>.ot-lb-words{max-width:calc(100% - 5.6rem)}}
"#;

const SIDE: &str = r#".ot-lb-side{position:relative;overflow-y:auto;overscroll-behavior:contain;padding:1.5rem;color:var(--lb-ink);background:var(--lb-p);scrollbar-width:thin}
.ot-lb-side <h2>{margin:0;font-size:1.35rem;font-weight:680;letter-spacing:-.025em;line-height:1.2;text-wrap:balance}
.ot-lb-side><p>{margin:.65rem 0 0;color:var(--lb-dim);font-size:.93rem;line-height:1.6;text-wrap:pretty}
.ot-lb-side>.ot-lb-price{margin-top:.45rem;font-size:1.2rem;font-weight:650;color:var(--lb-ink);font-variant-numeric:tabular-nums}
.ot-lb-who{display:flex;align-items:center;gap:.7rem;font-weight:620;line-height:1.3}
.ot-lb-side>.ot-lb-who{padding-bottom:1.1rem;margin-bottom:1.1rem;border-bottom:1px solid var(--lb-line)}
.ot-lb-who>img,.ot-lb-who>i{flex:none;width:2.4rem;height:2.4rem;border-radius:50%;object-fit:cover;font-style:normal;display:grid;place-items:center;font-size:.78rem;font-weight:650;background:var(--lb-h,#c2410c);color:#fff}
.ot-lb-who small{display:block;font-weight:450;opacity:.75;font-size:.8rem}
.ot-lb-tags{display:flex;flex-wrap:wrap;gap:.4rem;margin-top:1.05rem}
.ot-lb-tags>span{padding:.24rem .7rem;border-radius:99px;font-size:.77rem;font-weight:550;background:var(--lb-wash);box-shadow:inset 0 0 0 1px var(--lb-line)}
.ot-lb-facts{margin:1.2rem 0 0;border-radius:1rem;background:var(--lb-wash)}
.ot-lb-facts><div>{display:flex;gap:.8rem;align-items:center;padding:.65rem .95rem}
.ot-lb-facts><div>+<div>{border-top:1px solid var(--lb-line)}
.ot-lb-facts <dt>{display:flex;align-items:center;gap:.5rem;color:var(--lb-dim);font-size:.82rem}
.ot-lb-facts svg{width:.95rem;height:.95rem}
.ot-lb-facts <dd>{margin:0 0 0 auto;font-size:.86rem;font-weight:600;text-align:end;font-variant-numeric:tabular-nums;overflow-wrap:anywhere}
.ot-lb-own{margin-top:1.1rem}
.ot-lb-acts{display:flex;flex-wrap:wrap;gap:.6rem;margin-top:1.35rem}
.ot-lb-cta{flex:1 1 auto;display:inline-flex;align-items:center;justify-content:center;gap:.5rem;padding:.78rem 1.3rem;border-radius:.9rem;font-weight:650;text-decoration:none;color:var(--lb-hi);background:var(--lb-h,var(--lb-ink));transition:scale .3s var(--gl-spring),filter .2s}
.ot-lb-cta svg{width:1rem;height:1rem;transition:translate .3s var(--gl-spring)}.ot-lb-cta:hover{filter:brightness(1.1)}.ot-lb-cta:hover svg{translate:.2rem 0}.ot-lb-cta:active{scale:.97}
.ot-lb-cta:focus-visible{outline-color:var(--lb-ink)}
.ot-lb-notes{margin-top:1.4rem;padding-top:1.2rem;border-top:1px solid var(--lb-line)}
[data-lay=full]>.ot-lb-hall>.ot-lb-panel>.ot-lb-side{position:absolute;z-index:7;inset:0 0 0 auto;width:min(21rem,100%);box-shadow:-30px 0 60px -30px rgb(0 0 0/.5);transition:translate .45s cubic-bezier(.2,.8,.2,1),visibility .45s}
[data-lay=full]>.ot-lb-hall>.ot-lb-panel>.ot-lb-side[data-shut]{translate:calc(100% + 60px) 0;visibility:hidden}
[data-lay=full] .ot-lb-side>.ot-lb-tool{position:absolute;right:1rem;top:1rem;width:2.2rem;height:2.2rem;color:var(--lb-ink);background:var(--lb-wash);box-shadow:none;backdrop-filter:none}
[data-lay=full] .ot-lb-side <h2>{padding-right:2.6rem}[data-lay=full] .ot-lb-side>.ot-lb-who{padding-right:2.6rem}
.ot-lb-pop[data-info] .ot-lb-words{display:none}.ot-lb-pop[data-info] .ot-lb-hud{right:min(21rem,100%)}.ot-lb-pop[data-info] .ot-gl-grab{right:calc(min(21rem,100%) + var(--gl-s))}
@media(max-width:639px){[data-lay=full]>.ot-lb-hall>.ot-lb-panel>.ot-lb-side{inset:auto 0 0;width:100%;height:58%;border-radius:1.4rem 1.4rem 0 0}[data-lay=full]>.ot-lb-hall>.ot-lb-panel>.ot-lb-side[data-shut]{translate:0 calc(100% + 60px)}
.ot-lb-pop[data-info] .ot-lb-hud{right:0}.ot-lb-pop[data-info] .ot-gl-grab{right:var(--gl-s);bottom:58%}.ot-lb-pop[data-info] :is(.ot-lb-low,.ot-lb-way){opacity:0;visibility:hidden}}
"#;

const SHADES: [(&str, &str); 7] = [
    ("dark", ""),
    ("light", r#".ot-lb-pop[data-shade=light]{--lb-bg:rgb(250 250 249/.985);--lb-on:#1c1917;--lb-soft:#57534e;--lb-chip:rgb(255 255 255/.92);--lb-lift:#e7e5e4;--lb-rim:rgb(28 25 23/.14)}.ot-lb-pop[data-shade=light] .ot-lb-tool[aria-pressed=true]:not([data-do=like]){background:#1c1917;color:#fff}.ot-lb-pop[data-shade=light] .ot-gl-frame>.ot-gl-img{box-shadow:0 30px 70px -30px rgb(28 25 23/.45)}
"#),
    ("blur", r#".ot-lb-pop[data-shade=blur]{--lb-bg:rgb(28 25 23/.42)}.ot-lb-pop[data-shade=blur] .ot-lb-shade{backdrop-filter:blur(26px) saturate(1.5)}
"#),
    ("color", r#".ot-lb-pop[data-shade=color] .ot-lb-shade::after{content:"";position:absolute;inset:0;background:radial-gradient(transparent 40%,rgb(12 10 9/.45))}
"#),
    ("glass", r#".ot-lb-pop[data-shade=glass]{--lb-bg:linear-gradient(135deg,rgb(255 255 255/.5),rgb(255 255 255/.22) 45%,rgb(214 211 209/.42))}.ot-lb-pop[data-shade=glass] .ot-lb-shade{backdrop-filter:blur(38px) saturate(2) brightness(1.02)}.ot-lb-pop[data-shade=glass] .ot-gl-frame>.ot-gl-img{box-shadow:0 0 0 6px rgb(255 255 255/.45),0 30px 80px -24px rgb(0 0 0/.55)}
"#),
    ("theater", r#".ot-lb-pop[data-shade=theater]{--lb-bg:radial-gradient(ellipse 70% 46% at 50% 0,rgb(255 244 214/.2),transparent 70%),radial-gradient(ellipse 60% 12% at 50% 100%,rgb(255 236 200/.09),transparent),#020202}.ot-lb-pop[data-shade=theater] .ot-gl-frame>.ot-gl-img{box-shadow:0 0 120px -10px rgb(255 240 205/.28),0 60px 90px -40px #000}
"#),
    ("paper", r##".ot-lb-pop[data-shade=paper]{--lb-bg:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.8' numOctaves='3'/%3E%3CfeColorMatrix values='0 0 0 0 .45 0 0 0 0 .38 0 0 0 0 .28 0 0 0 .13 0'/%3E%3C/filter%3E%3Crect width='180' height='180' filter='url(%23n)'/%3E%3C/svg%3E"),#f4eee1;--lb-on:#292524;--lb-soft:#57534e;--lb-chip:rgb(255 253 247/.94);--lb-lift:#e9dfca;--lb-rim:rgb(68 52 28/.18)}.ot-lb-pop[data-shade=paper] .ot-lb-tool[aria-pressed=true]:not([data-do=like]){background:#292524;color:#fff}.ot-lb-pop[data-shade=paper] .ot-gl-frame:has(>.ot-gl-img){border-radius:2px}.ot-lb-pop[data-shade=paper] .ot-gl-frame>.ot-gl-img{box-shadow:0 0 0 10px #fffdf8,0 0 0 11px rgb(68 52 28/.14),0 34px 60px -26px rgb(68 52 28/.6)}
"##),
];

const OVER: &str = r#".ot-lb-pop:not([data-lay=full],[data-lay=medium]) .ot-lb-view{--lb-on:#fff;--lb-soft:rgb(255 255 255/.82);--lb-chip:rgb(28 25 23/.66);--lb-lift:rgb(68 64 60/.92);--lb-rim:rgb(255 255 255/.18);color:#fff}
.ot-lb-pop:not([data-lay=full],[data-lay=medium]) .ot-gl-frame>.ot-gl-img{box-shadow:none}
.ot-lb-pop:not([data-lay=full],[data-lay=medium],[data-lay=split]) .ot-gl-frame:has(>.ot-gl-img){border-radius:0}
"#;

const LAYS: [(&str, &str); 7] = [
    ("full", ""),
    ("card", r#".ot-lb-pop[data-lay=card]{--gl-t:0px;--gl-b:0px;--gl-s:0px!important;--lb-bg:rgb(12 10 9/.72)}
[data-lay=card]>.ot-lb-hall>.ot-lb-panel{margin:auto;width:min(72rem,100% - 3rem);height:min(44rem,100% - 4rem);display:grid;grid-template:minmax(0,1fr)/minmax(0,1fr);overflow:clip;border-radius:1.6rem;background:var(--lb-p);box-shadow:0 50px 120px -30px rgb(0 0 0/.75),0 0 0 1px rgb(255 255 255/.09)}
[data-lay=card]>.ot-lb-hall>.ot-lb-panel[data-beside]{grid-template-columns:minmax(0,1fr) 22rem}
[data-lay=card][data-side=left]>.ot-lb-hall>.ot-lb-panel[data-beside]{grid-template-columns:22rem minmax(0,1fr)}
[data-lay=card] .ot-lb-view{position:relative;inset:auto}[data-lay=card][data-side=left] .ot-lb-view{order:1}
@media(max-width:767px){[data-lay=card]>.ot-lb-hall>.ot-lb-panel{width:100%;height:100%;border-radius:0}[data-lay=card]>.ot-lb-hall>.ot-lb-panel[data-beside]{grid-template:50% minmax(0,1fr)/minmax(0,1fr)!important}[data-lay=card][data-side=left] .ot-lb-view{order:0}}
"#),
    ("split", r#".ot-lb-pop[data-lay=split]{--gl-b:3.9rem;--gl-s:1.5rem!important}
[data-lay=split]>.ot-lb-hall>.ot-lb-panel{display:grid;grid-template:minmax(0,1fr)/minmax(0,1fr)}
[data-lay=split]>.ot-lb-hall>.ot-lb-panel[data-beside]{grid-template-columns:minmax(0,1fr) 26rem}
[data-lay=split][data-side=left]>.ot-lb-hall>.ot-lb-panel[data-beside]{grid-template-columns:26rem minmax(0,1fr)}
[data-lay=split] .ot-lb-view{position:relative;inset:auto;overflow:clip}[data-lay=split][data-side=left] .ot-lb-view{order:1}
[data-lay=split] .ot-lb-side{padding:3.6rem 2.2rem 2.2rem}
@media(max-width:767px){.ot-lb-pop[data-lay=split]{--gl-t:0px;--gl-b:0px;--gl-s:0px!important}[data-lay=split]>.ot-lb-hall>.ot-lb-panel[data-beside]{grid-template:50% minmax(0,1fr)/minmax(0,1fr)!important}[data-lay=split] .ot-lb-side{padding:1.5rem}[data-lay=split][data-side=left] .ot-lb-view{order:0}}
"#),
    ("story", r#".ot-lb-pop[data-lay=story]{--gl-t:0px;--gl-b:0px;--gl-s:0px!important;--lb-tall:min(56rem,100dvh - 2rem)}
[data-lay=story]>.ot-lb-hall>.ot-lb-panel{margin:auto;height:var(--lb-tall);width:min(100%,var(--lb-tall)*.5625);overflow:clip;border-radius:1.4rem;background:#0c0a09;box-shadow:0 50px 120px -30px #000}
[data-lay=story] .ot-gl-stage{cursor:pointer}[data-lay=story] .ot-gl-frame{cursor:pointer}
[data-lay=story] .ot-lb-hud::before{content:"";position:absolute;inset:0 0 auto;height:8rem;background:linear-gradient(rgb(0 0 0/.55),transparent)}
[data-lay=story] .ot-lb-top{padding-top:max(1.4rem,env(safe-area-inset-top))}
[data-lay=story] .ot-lb-top>.ot-lb-who{margin-inline-end:auto;font-size:.86rem;text-shadow:0 1px 3px rgb(0 0 0/.6)}
[data-lay=story] .ot-lb-words{text-align:start;justify-self:start}[data-lay=story] .ot-lb-way{display:none}
.ot-lb-bars{position:absolute;inset:.7rem .8rem auto;z-index:4;display:flex;gap:.25rem}
.ot-lb-bars>span{position:relative;flex:1;height:3px;border-radius:9px;overflow:hidden;background:rgb(255 255 255/.38)}
.ot-lb-bars i{position:absolute;inset:0;background:#fff;border-radius:inherit;transform-origin:0 50%}
.ot-lb-bars [data-bar=wait] i{scale:0 1}.ot-lb-bars [data-run] i{animation:ot-lb-pace var(--lb-turn,4s) linear both}
@media(max-width:767px){[data-lay=story]>.ot-lb-hall>.ot-lb-panel{width:100%;height:100%;border-radius:0}}
"#),
    ("mini", r#".ot-lb-pop[data-lay=mini]{--gl-t:0px;--gl-b:0px;--gl-s:0px!important;pointer-events:none}
[data-lay=mini] .ot-lb-shade{display:none}
[data-lay=mini]>.ot-lb-hall{pointer-events:none}
[data-lay=mini]>.ot-lb-hall>.ot-lb-panel{inset:auto 1rem max(1rem,env(safe-area-inset-bottom)) auto;width:min(22rem,100% - 2rem);aspect-ratio:16/9;overflow:clip;border-radius:1.1rem;background:#0c0a09;pointer-events:auto;box-shadow:0 30px 70px -20px rgb(0 0 0/.65),0 0 0 1px rgb(255 255 255/.12)}
[data-lay=mini][data-side=left]>.ot-lb-hall>.ot-lb-panel{inset:auto auto max(1rem,env(safe-area-inset-bottom)) 1rem}
[data-lay=mini] .ot-lb-frame,[data-lay=mini] .ot-lb-frame>:is(.ot-vp,.ot-lb-poster){border-radius:0!important}
[data-lay=mini] .ot-lb-top{padding:.45rem}[data-lay=mini] .ot-lb-tool{width:2.1rem;height:2.1rem}[data-lay=mini] .ot-lb-tip{display:none}
"#),
    ("sheet", r#".ot-lb-pop[data-lay=sheet]{--gl-t:0px;--gl-b:0px;--gl-s:0px!important;--lb-bg:rgb(12 10 9/.6)}
[data-lay=sheet]>.ot-lb-hall>.ot-lb-panel{inset:auto 0 0;margin:0 auto;width:min(42rem,100%);height:72%;display:grid;grid-template:minmax(0,1fr)/minmax(0,1fr);overflow:clip;border-radius:1.6rem 1.6rem 0 0;background:var(--lb-p);box-shadow:0 -30px 90px -20px rgb(0 0 0/.6)}
[data-lay=sheet]>.ot-lb-hall>.ot-lb-panel[data-beside]{height:90%;grid-template-rows:46dvh minmax(0,1fr)}
[data-lay=sheet] .ot-lb-view{position:relative;inset:auto}
[data-lay=sheet] .ot-lb-hud::before{content:"";position:absolute;left:50%;top:.55rem;width:2.6rem;height:.3rem;margin-left:-1.3rem;border-radius:9px;background:rgb(168 162 158/.85)}
"#),
    ("medium", r#".ot-lb-pop[data-lay=medium]{--gl-t:1.5rem;--gl-b:1.5rem;--gl-s:1.5rem;--lb-bg:var(--lb-p);--lb-on:var(--lb-ink);--lb-chip:var(--lb-p);--lb-lift:var(--lb-p);--lb-rim:var(--lb-line)}
[data-lay=medium] :is(.ot-gl-stage,.ot-gl-frame){cursor:zoom-out}[data-lay=medium] .ot-gl-frame>.ot-gl-img{box-shadow:none}
[data-lay=medium] .ot-lb-top>.ot-lb-tool:not(:focus-visible){opacity:0;pointer-events:none}
@media(max-width:767px){.ot-lb-pop[data-lay=medium]{--gl-t:.5rem;--gl-b:.5rem;--gl-s:.5rem}}
"#),
];

const MOVE: &str = r#".ot-lb-pop [data-mover]{transition:opacity .3s,scale .46s cubic-bezier(.2,.9,.24,1),translate .46s cubic-bezier(.2,.9,.24,1),transform .5s cubic-bezier(.2,.9,.24,1),filter .4s,clip-path .5s cubic-bezier(.5,0,.1,1),--lb-k .44s cubic-bezier(.25,.85,.25,1),top .44s cubic-bezier(.25,.85,.25,1),left .44s cubic-bezier(.25,.85,.25,1),right .44s cubic-bezier(.25,.85,.25,1),bottom .44s cubic-bezier(.25,.85,.25,1)}
.ot-lb-pop:not([data-lay=split]) .ot-lb-panel[data-mover]{transform-origin:calc(50% + var(--lb-ox,0px)) calc(50% + var(--lb-oy,0px))}
.ot-lb-pop:is([data-lay=sheet],[data-lay=mini]) .ot-lb-panel[data-mover]{transform-origin:50% 100%}
"#;

const ENTERS: [(&str, &str); 7] = [
    ("fade", "opacity:0"),
    ("zoom", "opacity:0;scale:.82"),
    ("slide", "opacity:0;translate:0 5rem"),
    ("flip", "opacity:0;transform:perspective(1400px) rotateY(-70deg) scale(.86)"),
    ("blur", "opacity:0;filter:blur(28px);scale:1.08"),
    ("curtain", "clip-path:inset(0 50%)"),
    ("sheet", "translate:0 100%"),
];

const GROW: &str = r#"@supports(anchor-scope:--a){.ot-lb-thumb[data-on],.ot-lb-link[data-on]{anchor-name:--ot-lb}
.ot-lb:has(>.ot-lb-popOPEN:not([data-lay=mini],[data-app])) .ot-lb-thumb[data-on]{visibility:hidden}
.ot-lb-thumb[data-on]{transition-property:all,visibility;transition-delay:0s,.36s}
.ot-lb-popOPEN:is([data-lay=full],[data-lay=medium]) .ot-gl-grab{clip-path:inset(calc((1 - var(--lb-k))*-100vmax) round calc(var(--lb-k)*1rem))}
.ot-lb-pop[data-enter=grow]:is([data-lay=full],[data-lay=medium]) .ot-gl-turn:not([data-odd])>.ot-gl-frame[data-r]{width:calc(min(100cqw,100cqh*var(--r),var(--w))*(1 - var(--lb-k)) + max(100cqw,100cqh*var(--r))*var(--lb-k))}
@starting-style{.ot-lb-popOPEN[data-enter=grow] .ot-gl-slide[data-d="0"]{opacity:1;scale:1}}}
@media(prefers-reduced-motion:no-preference){@supports(anchor-scope:--a){.ot-lb-pop:not(OPENED)[data-enter=grow]:is([data-lay=full],[data-lay=medium]) .ot-gl-grab{--lb-k:1;inset:anchor(--ot-lb top,40%) anchor(--ot-lb right,40%) anchor(--ot-lb bottom,40%) anchor(--ot-lb left,40%);clip-path:inset(calc((1 - var(--lb-k))*-100vmax) round calc(var(--lb-k)*1rem))}
@starting-style{.ot-lb-popOPEN[data-enter=grow]:is([data-lay=full],[data-lay=medium]) .ot-gl-grab{--lb-k:1;inset:anchor(--ot-lb top,40%) anchor(--ot-lb right,40%) anchor(--ot-lb bottom,40%) anchor(--ot-lb left,40%)}}}
@supports not (anchor-scope:--a){.ot-lb-pop:not(OPENED)[data-enter=grow] .ot-gl-grab{opacity:0;scale:.86}@starting-style{.ot-lb-popOPEN[data-enter=grow] .ot-gl-grab{opacity:0;scale:.86}}}
.ot-lb-pop:not(OPENED)[data-enter=grow] .ot-lb-panel[data-mover]{opacity:0;scale:.24}@starting-style{.ot-lb-popOPEN[data-enter=grow] .ot-lb-panel[data-mover]{opacity:0;scale:.24}}}
"#;

const FRAME: &str = r#".ot-lb-frame{position:relative;display:grid;justify-items:center;max-width:100cqw;max-height:100cqh;color:#fff;cursor:default}
.ot-lb-frame[data-solid]{user-select:text;-webkit-user-select:text;touch-action:auto}
.ot-lb-poster{display:block;max-width:100%;max-height:100cqh;border-radius:.9rem;object-fit:contain}
"#;

const KINDS: [(&str, &str); 8] = [
    ("video", r#".ot-lb-frame[data-kind=video]{width:min(100cqw,100cqh*var(--r,1.7778),78rem);aspect-ratio:var(--r,1.7778)}
.ot-lb-frame[data-kind=video]>*{width:100%;height:100%;object-fit:contain;border-radius:.9rem;background:#000;box-shadow:0 40px 100px -30px rgb(0 0 0/.8)}
"#),
    ("sound", r#".ot-lb-frame[data-kind=sound]{width:min(100cqw,26rem);gap:1rem;padding:1.8rem .5rem .4rem;border-radius:1.8rem;background:#1c1917;box-shadow:0 40px 100px -30px rgb(0 0 0/.8),inset 0 0 0 1px rgb(255 255 255/.1);overflow-y:auto}
.ot-lb-cover{position:relative;width:min(13rem,40cqh);aspect-ratio:1;border-radius:50%;overflow:hidden;background:repeating-radial-gradient(circle,#292524 0 3px,#0c0a09 3px 6px);display:grid;place-items:center;box-shadow:0 20px 50px -16px #000}
.ot-lb-cover::after{content:"";position:absolute;width:1rem;height:1rem;border-radius:50%;background:#1c1917;box-shadow:0 0 0 3px rgb(255 255 255/.6)}
.ot-lb-cover>:is(.ot-lb-poster,.ot-lb-blank){width:62%;height:62%;max-width:none;border-radius:50%;object-fit:cover}.ot-lb-cover>.ot-lb-blank{background:var(--lb-h,#c2410c)}
.ot-lb-cover[data-on]{animation:ot-lb-spin 9s linear infinite}.ot-lb-cover[data-still]{animation-play-state:paused}
.ot-lb-tune{padding:0 1rem;display:grid;gap:.2rem;width:100%;text-align:center}.ot-lb-tune b{font-size:1.12rem;font-weight:650;letter-spacing:-.02em}.ot-lb-tune span{color:#d6d3d1;font-size:.86rem}@media(prefers-reduced-motion:reduce){.ot-lb-cover[data-on]{animation:none}}
"#),
    ("page", r#".ot-lb-frame:is([data-kind=web],[data-kind=pdf]):has(>.ot-lb-page){width:min(100cqw,74rem);height:100cqh;grid-template-rows:auto minmax(0,1fr);border-radius:1rem;overflow:hidden;background:#fff;box-shadow:0 40px 100px -30px rgb(0 0 0/.8)}
.ot-lb-bar{display:flex;align-items:center;gap:.4rem;width:100%;padding:.5rem .6rem .5rem 1rem;color:#1c1917;background:#f5f5f4;border-bottom:1px solid #e7e5e4}.ot-lb-bar>span{margin-inline-end:auto;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:.84rem;font-weight:600}
.ot-lb-out{flex:none;display:inline-flex;align-items:center;gap:.4rem;padding:.38rem .8rem;border-radius:99px;font-size:.8rem;font-weight:600;color:#1c1917;background:#fff;box-shadow:0 0 0 1px #d6d3d1;text-decoration:none}.ot-lb-out:hover{background:#e7e5e4}.ot-lb-out svg{width:.9rem;height:.9rem}
.ot-lb-frame[data-paper]{width:min(100cqw,24rem);gap:1.1rem;padding:1.6rem;border-radius:1.6rem;overflow-y:auto;color:#1c1917;background:#f5f5f4;box-shadow:0 40px 100px -30px rgb(0 0 0/.8)}
.ot-lb-paper{position:relative;width:min(13rem,42cqh);aspect-ratio:1/1.414;border-radius:.3rem;overflow:hidden;background:#fff;box-shadow:0 0 0 1px #e7e5e4,0 18px 40px -16px rgb(28 25 23/.45);transition:rotate .5s var(--gl-spring),translate .5s var(--gl-spring)}.ot-lb-frame[data-paper]:hover>.ot-lb-paper{rotate:-1.5deg;translate:0 -.3rem}
.ot-lb-paper[data-lines]{background:linear-gradient(#a8a29e,#a8a29e) 1.3rem 1.6rem/55% .55rem no-repeat,repeating-linear-gradient(transparent 0 .62rem,#e7e5e4 .62rem .85rem) 1.3rem 3.2rem/calc(100% - 2.6rem) calc(100% - 7rem) no-repeat,#fff}.ot-lb-paper>b{position:absolute;right:.9rem;bottom:.9rem;padding:.2rem .6rem;border-radius:.35rem;font-size:.72rem;letter-spacing:.04em;color:#fff;background:#b91c1c}
.ot-lb-paper>.ot-lb-poster{width:100%;height:100%;border-radius:0;object-fit:cover}.ot-lb-name{font-size:1.08rem;font-weight:650;letter-spacing:-.02em;text-align:center;overflow-wrap:anywhere}.ot-lb-outs{display:flex;flex-wrap:wrap;justify-content:center;gap:.5rem}
.ot-lb-page{position:relative;width:100%;min-height:0}.ot-lb-page>iframe{position:absolute;inset:0;width:100%;height:100%;border:0;background:#fff;transition:opacity .3s}.ot-lb-page>iframe[data-wait]{opacity:0}
.ot-lb-wait{position:absolute;inset:0;display:grid;place-content:center;justify-items:center;gap:.9rem;color:#57534e;font-size:.88rem}.ot-lb-wait>i{width:2rem;height:2rem;border-radius:50%;border:3px solid #d6d3d1;border-top-color:#57534e;animation:ot-lb-spin .8s linear infinite}
"#),
    ("code", r#".ot-lb-frame[data-kind=code]{width:min(100cqw,58rem);overflow:auto;border-radius:1rem;box-shadow:0 40px 100px -30px rgb(0 0 0/.8)}
.ot-lb-frame[data-kind=code]>*{width:100%}
"#),
    ("quote", r#".ot-lb-frame[data-kind=quote]{width:min(100cqw,50rem);padding:1rem 1.4rem;overflow-y:auto;color:var(--lb-on)}
.ot-lb-frame[data-kind=quote] <blockquote>{margin:0;text-align:center}.ot-lb-frame[data-kind=quote] <p>{margin:0;font-family:ui-serif,Georgia,serif;font-size:clamp(1.35rem,4.4cqw,2.5rem);line-height:1.32;letter-spacing:-.015em;text-wrap:balance}
.ot-lb-frame[data-kind=quote] <p>::before{content:"\201C"}.ot-lb-frame[data-kind=quote] <p>::after{content:"\201D"}
.ot-lb-frame[data-kind=quote] <footer>{display:inline-flex;align-items:center;gap:.7rem;margin-top:1.8rem;font-weight:600}.ot-lb-frame[data-kind=quote] <footer>>:is(img,i){width:2.4rem;height:2.4rem;border-radius:50%;object-fit:cover;display:grid;place-items:center;font-style:normal;font-size:.78rem;background:var(--lb-h,#c2410c);color:#fff}
"#),
    ("pair", r#".ot-lb-frame[data-kind=pair]{width:min(100cqw,100cqh*var(--r,1),80rem);aspect-ratio:var(--r,1)}
.ot-lb-duo{--lb-cut:50%;position:relative;width:100%;height:100%;overflow:hidden;border-radius:.9rem;background:#e7e5e4;touch-action:pan-y;user-select:none;-webkit-user-select:none}
.ot-lb-half{position:absolute;inset:0;overflow:hidden}.ot-lb-half+.ot-lb-half{clip-path:inset(0 0 0 var(--lb-cut));background:#e7e5e4}
.ot-lb-half>img{width:100%;height:100%;max-width:none;object-fit:cover}
.ot-lb-half>span{position:absolute;bottom:.9rem;left:.9rem;padding:.3rem .75rem;border-radius:99px;font-size:.78rem;font-weight:600;color:#fff;background:rgb(12 10 9/.72);backdrop-filter:blur(10px)}.ot-lb-half+.ot-lb-half>span{left:auto;right:.9rem}
.ot-lb-duo>input{position:absolute;inset:0 auto 0 -22px;z-index:3;width:calc(100% + 44px);max-width:none;height:100%;margin:0;opacity:0;cursor:ew-resize;appearance:none}.ot-lb-duo>input::-webkit-slider-thumb{appearance:none;width:44px;height:200vh}
.ot-lb-cut{position:absolute;inset:0 auto 0 var(--lb-cut);z-index:2;width:3px;margin-left:-1.5px;background:#fff;box-shadow:0 0 14px rgb(0 0 0/.45);pointer-events:none}
.ot-lb-cut::after{content:"";position:absolute;left:50%;top:50%;width:2.9rem;height:2.9rem;margin:-1.45rem;border-radius:50%;background:#fff url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%231c1917' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M9 7l-5 5 5 5M15 7l5 5-5 5'/%3E%3C/svg%3E") center/1.4rem no-repeat;box-shadow:0 8px 24px -4px rgb(0 0 0/.5)}
.ot-lb-duo>input:focus-visible~.ot-lb-cut::after{outline:3px solid #fb923c;outline-offset:3px}
"#),
    ("spin", r#".ot-lb-frame[data-kind=spin]{width:min(100cqw,100cqh*var(--r,1));aspect-ratio:var(--r,1);border-radius:.9rem;background:#e7e5e4;overflow:clip}
.ot-lb-turn{position:absolute;inset:0;cursor:grab;touch-action:none;user-select:none;-webkit-user-select:none;outline:none;border-radius:inherit}.ot-lb-turn[data-hold]{cursor:grabbing}.ot-lb-turn[data-hold]::after{content:"";position:fixed;inset:0;z-index:9}
.ot-lb-turn:focus-visible{box-shadow:inset 0 0 0 3px #fb923c}
.ot-lb-turn>img{position:absolute;inset:0;width:100%;height:100%;max-width:none;object-fit:contain;visibility:hidden;pointer-events:none}.ot-lb-turn>img[data-on]{visibility:visible}
.ot-lb-hint{position:absolute;left:50%;bottom:1rem;translate:-50% 0;display:inline-flex;align-items:center;gap:.45rem;padding:.45rem .95rem;border-radius:99px;font-size:.82rem;font-weight:600;color:#fff;background:rgb(12 10 9/.75);pointer-events:none;transition:opacity .3s}.ot-lb-hint[data-off],.ot-lb-pop:not(OPENED) .ot-lb-hint{opacity:0}.ot-lb-hint{white-space:nowrap}.ot-lb-hint svg{width:1rem;height:1rem;animation:ot-lb-sway 2.2s ease-in-out infinite}
@keyframes ot-lb-sway{50%{rotate:28deg}}
@media(prefers-reduced-motion:reduce){.ot-lb-hint svg{animation:none}}
"#),
    ("slot", r#".ot-lb-frame[data-kind=slot]{overflow:auto;overscroll-behavior:contain;border-radius:1.2rem;color:var(--lb-ink);width:max-content;justify-items:stretch}
[data-lay=sheet]>.ot-lb-hall>.ot-lb-panel:not([data-beside]):has([data-d="0"] .ot-lb-frame[data-kind=slot]){height:auto;max-height:90dvh}
[data-lay=sheet] .ot-lb-panel:not([data-beside]):has([data-d="0"] .ot-lb-frame[data-kind=slot]) :is(.ot-gl-stage,.ot-gl-grab,.ot-gl-mid,.ot-gl-slide[data-d="0"],.ot-gl-seen){position:relative;inset:auto;height:auto;container-type:normal}
[data-lay=sheet] .ot-lb-panel:not([data-beside]) [data-d="0"] .ot-gl-turn:has(>.ot-lb-frame[data-kind=slot]){width:100%}
[data-lay=sheet] .ot-lb-panel:not([data-beside]) [data-d="0"] .ot-lb-frame[data-kind=slot]{box-sizing:border-box;width:100%;max-width:none;max-height:90dvh;padding:2.4rem 1rem max(1.4rem,env(safe-area-inset-bottom));border-radius:0;justify-items:center}
"#),
];

const THUMB: &str = r#"button.ot-lb-thumb{color:inherit;font:inherit;text-align:start}
.ot-lb-pic{display:block;width:100%;height:100%;overflow:hidden;border-radius:inherit}
.ot-lb-thumb[data-ar] .ot-lb-pic{position:absolute;inset:0}
.ot-lb-mark{position:absolute;right:.55rem;top:.55rem;z-index:3;display:grid;place-items:center;width:2.05rem;height:2.05rem;border-radius:50%;color:#fff;background:rgb(12 10 9/.68);box-shadow:inset 0 0 0 1px rgb(255 255 255/.2);backdrop-filter:blur(10px);opacity:0;scale:.8;transition:opacity .2s,scale .35s cubic-bezier(.2,1.4,.4,1);pointer-events:none}
.ot-lb-mark svg{width:1rem;height:1rem}
.ot-lb-mark[data-shown],.ot-lb-thumb:is(:hover,:focus-visible)>.ot-lb-mark{opacity:1;scale:1}
.ot-lb-mark[data-big]{right:50%;top:50%;translate:50% -50%;width:3.6rem;height:3.6rem;background:rgb(255 255 255/.94);color:#1c1917;box-shadow:0 14px 34px -10px rgb(0 0 0/.6)}.ot-lb-mark[data-big] svg{width:1.45rem;height:1.45rem;fill:currentColor;translate:.08rem 0}
.ot-lb-thumb:hover>.ot-lb-mark[data-big]{scale:1.12}
.ot-lb-badge,.ot-lb-length{position:absolute;z-index:3;padding:.2rem .6rem;border-radius:99px;font-size:.72rem;font-weight:650;pointer-events:none}
.ot-lb-badge{left:.6rem;top:.6rem;color:#1c1917;background:#fff;box-shadow:0 4px 14px -4px rgb(0 0 0/.5)}.ot-lb-length{right:.6rem;bottom:.6rem;color:#fff;background:rgb(12 10 9/.76);font-variant-numeric:tabular-nums}
.ot-lb-over{position:absolute;inset:auto 0 0;z-index:2;display:grid;gap:.1rem;padding:2.6rem 1rem .85rem;color:#fff;background:linear-gradient(transparent,rgb(0 0 0/.78));pointer-events:none;transition:opacity .3s,translate .4s cubic-bezier(.2,.9,.3,1)}
.ot-lb-over b{font-size:.95rem;font-weight:620;line-height:1.3}.ot-lb-over small{font-size:.8rem;color:rgb(255 255 255/.86)}
@media(hover:hover){[data-show=hover]>.ot-lb-over{opacity:0;translate:0 .8rem}[data-show=hover]:is(:hover,:focus-visible)>.ot-lb-over{opacity:1;translate:0 0}}
.ot-lb-figure{margin:0}.ot-lb-figure><figcaption>{display:grid;gap:.1rem;padding:.6rem .15rem 0;color:var(--lb-ink);font-size:.9rem;line-height:1.4}.ot-lb-figure b{font-weight:600}.ot-lb-figure small{color:var(--lb-dim);font-size:.82rem}
.ot-lb-rest{position:absolute;inset:0;z-index:3;display:grid;place-items:center;font-size:1.35rem;font-weight:680;letter-spacing:-.02em;color:#fff;background:rgb(12 10 9/.6);backdrop-filter:blur(2px);transition:background .25s}.ot-lb-thumb:hover>.ot-lb-rest{background:rgb(12 10 9/.42)}
.ot-lb-set{display:grid;gap:.5rem}.ot-lb-set>.ot-lb-thumb{aspect-ratio:1}
.ot-lb-set[data-set=row]{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr)}
.ot-lb-set[data-set=grid]{gap:.3rem;grid-template-columns:repeat(2,minmax(0,1fr));border-radius:1.2rem;overflow:hidden}.ot-lb-set[data-set=grid]>.ot-lb-thumb{border-radius:.35rem;aspect-ratio:4/3}
.ot-lb-set[data-set=grid][data-many="3"]>:first-child{grid-row:span 2;aspect-ratio:auto;height:100%}.ot-lb-set[data-set=grid]:is([data-many="5"],[data-many="6"]){grid-template-columns:repeat(6,minmax(0,1fr))}.ot-lb-set[data-set=grid]:is([data-many="5"],[data-many="6"])>*{grid-column:span 2}.ot-lb-set[data-set=grid][data-many="5"]>:nth-child(-n+2){grid-column:span 3}
.ot-lb-pile{position:relative;isolation:isolate}
.ot-lb-pile>.ot-lb-thumb{box-shadow:0 0 0 4px #fff,0 18px 40px -18px rgb(0 0 0/.6)}
.ot-lb-leaf{position:absolute;inset:0;z-index:-1;overflow:hidden;border-radius:.9rem;background:#e7e5e4;box-shadow:0 0 0 4px #fff,0 14px 30px -16px rgb(0 0 0/.55);transition:rotate .5s SPRING,translate .5s SPRING}
.ot-lb-leaf[data-leaf="1"]{rotate:4deg;translate:3% 1%}.ot-lb-leaf[data-leaf="2"]{rotate:-5deg;translate:-3% 2%}
@media(hover:hover){.ot-lb-pile:hover>.ot-lb-leaf[data-leaf="1"]{rotate:10deg;translate:12% 1%}.ot-lb-pile:hover>.ot-lb-leaf[data-leaf="2"]{rotate:-11deg;translate:-12% 3%}}
.ot-lb-sum{position:absolute;right:.7rem;bottom:.7rem;z-index:3;display:inline-flex;align-items:center;gap:.35rem;padding:.28rem .7rem;border-radius:99px;font-size:.78rem;font-weight:650;color:#fff;background:rgb(12 10 9/.76);pointer-events:none}.ot-lb-sum svg{width:.95rem;height:.95rem}
.ot-lb-link{display:inline;border:0;padding:0;background:none;font:inherit;color:inherit;text-align:inherit;cursor:zoom-in;font-weight:600;text-decoration:underline;text-decoration-color:var(--lb-h,currentColor);text-decoration-thickness:2px;text-underline-offset:4px;border-radius:.2rem;transition:text-underline-offset .2s}.ot-lb-link:hover{text-underline-offset:6px}.ot-lb-link:focus-visible{outline:2px solid #ea580c;outline-offset:3px}
.ot-lb-glyph{display:inline-block;vertical-align:-.12em;margin-inline-end:.25em}.ot-lb-glyph svg{width:1em;height:1em}
.ot-lb-drawn{display:grid;align-content:center;justify-items:center;gap:.7rem;width:100%;height:100%;min-height:9rem;padding:1.4rem;overflow:hidden;text-align:center;color:var(--lb-ink)}
.ot-lb-drawn>svg{width:1.7rem;height:1.7rem;color:var(--lb-h,var(--lb-dim))}.ot-lb-drawn b{font-weight:600;font-size:.92rem;overflow-wrap:anywhere}
:is([class*=aspect-],[data-ar],[data-small]) .ot-lb-drawn{min-height:0;gap:.35rem;padding:.5rem}:is([class*=aspect-],[data-ar],[data-small]) .ot-lb-drawn>svg{width:1.4rem;height:1.4rem}.ot-lb-drawn>b{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;line-height:1.3}
.ot-lb-drawn[data-kind=quote]>span{display:-webkit-box;-webkit-line-clamp:4;-webkit-box-orient:vertical;overflow:hidden;font-family:ui-serif,Georgia,serif;font-size:1.05rem;line-height:1.45}
.ot-lb-drawn[data-kind=code]{align-content:start;justify-items:start;text-align:start;background:#1c1917;color:#e7e5e4;mask:linear-gradient(#000 62%,transparent)}.ot-lb-drawn code{display:block;white-space:pre;font-size:.74rem;line-height:1.7}
.ot-lb-dots3{width:.6rem;height:.6rem;border-radius:50%;background:#fb7185;box-shadow:.95rem 0 #fbbf24,1.9rem 0 #34d399}
@media(prefers-reduced-motion:reduce){.ot-lb :is(.ot-lb-thumb,.ot-lb-leaf,.ot-lb-mark,.ot-lb-over,.ot-lb-pic>img){transition-duration:.01s!important}}
"#;

const HOVERS: [(&str, &str); 7] = [
    ("tilt", ".ot-lb-thumb[data-hover=tilt]{transition:transform .35s cubic-bezier(.2,.8,.2,1),box-shadow .3s}\n"),
    ("shine", "@media(hover:hover){.ot-lb-thumb[data-hover=shine]>.ot-lb-pic{position:relative}.ot-lb-thumb[data-ar][data-hover=shine]>.ot-lb-pic{position:absolute}.ot-lb-thumb[data-hover=shine]>.ot-lb-pic::after{content:\"\";position:absolute;inset:0;background:linear-gradient(105deg,transparent 38%,rgb(255 255 255/.55) 50%,transparent 62%);translate:-110% 0}.ot-lb-thumb[data-hover=shine]:hover>.ot-lb-pic::after{translate:110% 0;transition:translate .8s ease-out}}\n"),
    ("lift", ".ot-lb-thumb[data-hover=lift]{transition:translate .4s cubic-bezier(.2,1.2,.3,1),box-shadow .4s}@media(hover:hover){.ot-lb-thumb[data-hover=lift]:hover{translate:0 -.4rem;box-shadow:0 26px 40px -22px rgb(0 0 0/.6)}}\n"),
    ("glow", ".ot-lb-thumb[data-hover=glow]{transition:box-shadow .4s}@media(hover:hover){.ot-lb-thumb[data-hover=glow]:hover{box-shadow:0 0 0 3px var(--lb-h,#fb923c),0 0 44px -4px var(--lb-h,#fb923c)}}\n"),
    ("dim", "@media(hover:hover){.ot-lb-thumb[data-hover=dim]:hover img{filter:brightness(.62)}}\n"),
    ("color", ".ot-lb-thumb[data-hover=color] img{filter:grayscale(1)}.ot-lb-thumb[data-hover=color]:is(:hover,:focus-visible) img{filter:none}@media(hover:none){.ot-lb-thumb[data-hover=color] img{filter:none}}\n"),
    ("none", ""),
];

const STILL: &str = ".ot-lb-thumb:not([data-hover=zoom]):hover img{scale:1;transform:none}\n";

const FRAMES: [(&str, &str); 7] = [
    ("mat", ".ot-lb-thumb[data-frame=mat]{padding:clamp(.7rem,7%,1.5rem);border-radius:2px;background:#fbfaf7;outline:1px solid #d6d3d1;box-shadow:inset 0 0 0 1px #e7e5e4,0 20px 40px -22px rgb(0 0 0/.55)}[data-frame=mat]>.ot-lb-pic{position:static!important;border-radius:1px;box-shadow:0 0 0 1px rgb(0 0 0/.14)}\n"),
    ("polaroid", ".ot-lb-thumb[data-frame=polaroid]{display:grid;grid-template-rows:minmax(0,1fr) auto;padding:.75rem .75rem .9rem;border-radius:4px;background:#fdfcf9;color:#292524;rotate:-1.6deg;box-shadow:0 1px 2px rgb(0 0 0/.16),0 20px 40px -20px rgb(0 0 0/.55);transition:rotate .5s SPRING,scale .5s SPRING}.ot-lb-thumb[data-frame=polaroid]:hover{rotate:0deg;scale:1.02}[data-frame=polaroid]>.ot-lb-pic{position:static!important;border-radius:2px}.ot-lb-under{padding-top:.7rem;text-align:center;font-family:\"Segoe Print\",\"Bradley Hand\",\"Marker Felt\",cursive;font-size:.95rem;line-height:1.3}\n"),
    ("black", ".ot-lb-thumb[data-frame=black]{padding:.6rem;border-radius:3px;background:linear-gradient(145deg,#3f3b38,#0c0a09 40%);box-shadow:0 22px 40px -20px rgb(0 0 0/.7),inset 0 0 0 1px #57534e}[data-frame=black]>.ot-lb-pic{position:static!important;border-radius:0;box-shadow:0 0 0 1px #000}\n"),
    ("wood", ".ot-lb-thumb[data-frame=wood]{padding:.75rem;border-radius:3px;background:repeating-linear-gradient(92deg,rgb(69 26 3/.18) 0 2px,transparent 2px 7px),linear-gradient(145deg,#c08457,#7c4a21);box-shadow:0 22px 40px -20px rgb(0 0 0/.65),inset 0 1px 0 rgb(255 255 255/.35)}[data-frame=wood]>.ot-lb-pic{position:static!important;border-radius:0;box-shadow:0 0 0 2px rgb(69 26 3/.55)}\n"),
    ("gold", ".ot-lb-thumb[data-frame=gold]{padding:.8rem;border-radius:3px;background:linear-gradient(135deg,#fde68a,#b45309 22%,#fcd34d 46%,#92400e 70%,#fde68a);box-shadow:0 22px 40px -20px rgb(0 0 0/.65),inset 0 0 0 1px #78350f}[data-frame=gold]>.ot-lb-pic{position:static!important;border-radius:0;box-shadow:0 0 0 2px #78350f,0 0 0 4px #fef3c7}\n"),
    ("window", ".ot-lb-thumb[data-frame=window]{padding:2rem 0 0;border-radius:.9rem;background:#e7e5e4;box-shadow:0 24px 50px -26px rgb(0 0 0/.6),0 0 0 1px rgb(28 25 23/.14)}.ot-lb-thumb[data-frame=window]::before{content:\"\";position:absolute;left:.85rem;top:.7rem;width:.62rem;height:.62rem;border-radius:50%;background:#fb7185;box-shadow:.98rem 0 #fbbf24,1.96rem 0 #34d399}[data-frame=window]>.ot-lb-pic{position:static!important;border-radius:0}\n"),
    ("film", ".ot-lb-thumb[data-frame=film]{padding:1.35rem .3rem;border-radius:4px;background:repeating-linear-gradient(90deg,transparent 0 .45rem,#e7e5e4 .45rem 1rem,transparent 1rem 1.3rem) 0 .4rem/100% .6rem no-repeat,repeating-linear-gradient(90deg,transparent 0 .45rem,#e7e5e4 .45rem 1rem,transparent 1rem 1.3rem) 0 calc(100% - .4rem)/100% .6rem no-repeat,#0c0a09}[data-frame=film]>.ot-lb-pic{position:static!important;border-radius:2px}\n"),
];

pub const BLOCKS: [&str; 12] = ["div", "p", "aside", "h2", "dl", "dt", "dd", "figure", "figcaption", "blockquote", "footer", "pre"];

pub struct Wants<'a> {
    pub lay: &'a str,
    pub shade: &'a str,
    pub enter: &'a str,
    pub beside: bool,
    pub kinds: &'a [&'static str],
    pub frame: Option<&'static str>,
    pub hover: &'static str,
    pub many: bool,
}

fn find(all: &[(&'static str, &'static str)], name: &str) -> &'static str {
    all.iter().find(|(known, _)| *known == name).map_or("", |(_, css)| css)
}

fn enter(name: &str) -> String {
    let start = find(&ENTERS, name);
    match (name, start) {
        ("grow", _) => GROW.into(),
        (_, "") => String::new(),
        _ => format!("@media(prefers-reduced-motion:no-preference){{.ot-lb-pop:not(OPENED)[data-enter={name}] [data-mover]{{{start}}}@starting-style{{.ot-lb-popOPEN[data-enter={name}] [data-mover]{{{start}}}}}}}\n@media(prefers-reduced-motion:reduce){{.ot-lb-pop:not(OPENED) [data-mover]{{opacity:0}}}}\n"),
    }
}

fn tags(css: &str) -> String {
    BLOCKS.into_iter().fold(css.to_string(), |css, tag| css.replace(&format!("<{tag}>"), &format!(":is({tag},[data-b={tag}])")))
}

pub fn sheet(wants: &Wants) -> String {
    let mut css = [CORE, find(&LAYS, wants.lay), find(&SHADES, wants.shade), MOVE, &enter(wants.enter), THUMB].concat();
    if !matches!(wants.lay, "full" | "medium") {
        css.push_str(OVER);
    }
    if wants.many {
        css.push_str(MANY);
    }
    if wants.beside || wants.lay == "story" {
        css.push_str(SIDE);
    }
    if wants.kinds.iter().any(|kind| *kind != "picture") {
        css.push_str(FRAME);
    }
    for (name, piece) in KINDS {
        if wants.kinds.iter().any(|kind| *kind == name || name == "page" && matches!(*kind, "web" | "pdf")) {
            css.push_str(piece);
        }
    }
    if wants.hover != "zoom" {
        css.push_str(STILL);
        css.push_str(find(&HOVERS, wants.hover));
    }
    css.push_str(wants.frame.map_or("", |frame| find(&FRAMES, frame)));
    let css = tags(&css).replace("OPENED", ":popover-open,[data-app]").replace("OPEN", ":is(:popover-open,[data-app])").replace("SPRING", SPRING);
    let mut out = format!("@layer components{{{}}}", css.lines().collect::<String>());
    if wants.hover == "tilt" {
        out.push_str(&fx::css(&["tilt"]).unwrap_or_default());
    }
    out
}
