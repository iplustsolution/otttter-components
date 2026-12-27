pub const PAINT: &str = "[--ph-m:#1c1917] [--ph-p:#fff] [--ph-line:rgb(28_25_23/0.14)] [--ph-dim:#57534e] [--ph-tile:#f5f5f4] dark:[--ph-m:#fafaf9] dark:[--ph-p:#1c1917] dark:[--ph-line:rgb(255_255_255/0.16)] dark:[--ph-dim:#a8a29e] dark:[--ph-tile:#292524]";

pub const MISSING: &str = "relative after:absolute after:inset-0 after:grid after:place-content-center after:bg-stone-100 after:p-3 after:text-center after:text-sm after:leading-5 after:text-stone-600 after:content-[attr(alt)] dark:after:bg-stone-800 dark:after:text-stone-300";
pub const STRUT: &str = "before:block before:aspect-video";

pub const FILTERS: [(&str, &str); 8] = [
    ("gray", "grayscale(1)"),
    ("sepia", "sepia(.75) saturate(1.15)"),
    ("duotone", "grayscale(1) contrast(1.15) brightness(1.05)"),
    ("vintage", "sepia(.38) contrast(.92) brightness(1.06) saturate(1.25) hue-rotate(-8deg)"),
    ("noir", "grayscale(1) contrast(1.45) brightness(.88)"),
    ("soft", "contrast(.86) brightness(1.1) saturate(.82)"),
    ("vivid", "saturate(1.55) contrast(1.08)"),
    ("night", "brightness(.8) saturate(.8)"),
];

pub const MASKS: [(&str, &str); 12] = [
    ("circle", "border-radius:50%"),
    ("squircle", "D50 0C89 0 100 11 100 50S89 100 50 100 0 89 0 50 11 0 50 0Z"),
    ("hexagon", "clip-path:polygon(25% 0,75% 0,100% 50%,75% 100%,25% 100%,0 50%)"),
    ("blob", "D83 17C98 32 104 57 94 76S62 102 42 98 6 82 2 60 6 22 25 9 68 2 83 17Z"),
    ("arch", "border-radius:50vw 50vw 1rem 1rem"),
    ("heart", "D50 94C18 71 3 53 3 32 3 15 15 5 28 5 38 5 46 11 50 20 54 11 62 5 72 5 85 5 97 15 97 32 97 53 82 71 50 94Z"),
    ("star", "D50 3Q53 3 55 7L66 31 92 35Q100 37 94 43L75 62 80 89Q81 97 74 94L50 81 26 94Q19 97 20 89L25 62 6 43Q0 37 8 35L34 31 45 7Q47 3 50 3Z"),
    ("torn", "clip-path:polygon(0 0,100% 0,100% 94%,96% 97%,91% 93%,87% 98%,82% 95%,77% 99%,71% 94%,66% 97%,61% 93%,55% 98%,50% 95%,44% 99%,39% 94%,33% 97%,28% 93%,22% 98%,17% 95%,11% 99%,6% 94%,0 97%)"),
    ("ticket", "-webkit-mask:radial-gradient(circle at 0 50%,#0000 .9rem,#000 .95rem) left/51% 100% no-repeat,radial-gradient(circle at 100% 50%,#0000 .9rem,#000 .95rem) right/51% 100% no-repeat;mask:radial-gradient(circle at 0 50%,#0000 .9rem,#000 .95rem) left/51% 100% no-repeat,radial-gradient(circle at 100% 50%,#0000 .9rem,#000 .95rem) right/51% 100% no-repeat"),
    ("diamond", "clip-path:polygon(50% 0,100% 50%,50% 100%,0 50%)"),
    ("brush", "D3 10L38 5 96 8 90 13 99 17 94 21 98 25 91 29 100 34 95 38 99 43 92 47 98 52 94 56 100 61 93 65 97 70 90 74 98 79 92 84 96 90 55 95 5 92 10 87 1 82 7 77 2 73 9 68 0 63 6 58 2 54 8 49 1 44 6 40 3 35 9 31 0 26 7 21 2 16Z"),
    ("cut", "clip-path:polygon(0 0,calc(100% - 2.25rem) 0,100% 2.25rem,100% 100%,2.25rem 100%,0 calc(100% - 2.25rem))"),
];

const STILL: &str = "@media print,(prefers-reduced-motion:reduce)";
const CALM: &str = "@media screen and (prefers-reduced-motion:no-preference)";
const ON: &str = "ME:is(:hover,:focus-within) ";
const PAPER: &str = "background:#fff;color:#1c1917;box-shadow:0 1px 2px rgb(0 0 0/.18),0 18px 34px -18px rgb(0 0 0/.5)";

const BLOCKS: [(&str, &str, &str); 45] = [
    (
        "base",
        "",
        ".ot-ph-out{position:relative;display:block;min-width:0}.ot-ph-box{isolation:isolate}.ot-ph-lay{position:absolute;inset:0;z-index:1;width:100%;height:100%}.ot-ph-veil{position:absolute;inset:0;z-index:2;pointer-events:none}",
    ),
    ("back", "", ".ot-ph-back{position:absolute;inset:-8%;z-index:-1;max-width:none;width:116%;height:116%;object-fit:cover;filter:blur(12px)}"),
    (
        "wait",
        "@keyframes ot-ph-shine{to{transform:translateX(100%)}}@keyframes ot-ph-come{to{opacity:1}}",
        ".ot-ph-box[data-wait~=skeleton]::before{content:\"\";position:absolute;inset:0;z-index:-1;background:linear-gradient(100deg,#0000 20%,rgb(255 255 255/.55) 50%,#0000 80%);transform:translateX(-100%)}.dark .ot-ph-box[data-wait~=skeleton]::before{opacity:.12}\
ME .ot-ph-box:not([data-wait])>.ot-ph-back{opacity:0;transition:opacity .4s .5s}CALM{.ot-ph-box[data-wait~=skeleton]::before{animation:ot-ph-shine 1.5s ease-in-out infinite}.ot-ph-box[data-wait] .ot-ph-main{opacity:0;animation:ot-ph-come .3s 3s forwards}}",
    ),
    (
        "lost",
        "",
        ".ot-ph-lost{position:absolute;inset:0;z-index:4;display:grid;place-content:center;justify-items:center;gap:.6rem;padding:1rem;text-align:center;font-size:.875rem;line-height:1.35;color:var(--ph-dim);background:repeating-linear-gradient(135deg,#0000 0 11px,var(--ph-line) 11px 12px),var(--ph-tile)}.ot-ph-lost>svg{width:2rem;height:2rem;opacity:.75}.ot-ph-lost>*{max-width:22rem}\
.ot-ph-box[data-lost]{min-height:9rem}.ot-ph-lost button{display:inline-flex;align-items:center;gap:.4rem;min-height:2.25rem;padding:0 .9rem;border:1px solid var(--ph-line);border-radius:99px;background:var(--ph-p);color:var(--ph-m);font-weight:600;cursor:pointer}.ot-ph-lost button svg{width:1rem;height:1rem}.ot-ph-lost button:focus-visible{outline:2px solid currentColor;outline-offset:2px}",
    ),
    ("filter", "", ".ot-ph-main,.ot-ph-lay{transition:filter .5s,opacity .5s,scale .6s cubic-bezier(.2,.8,.2,1)}"),
    ("duotone", "", ".ot-ph-duo{mix-blend-mode:screen;background:color-mix(in oklab,var(--ph-hue) 60%,#000)}.ot-ph-duo+.ot-ph-duo{mix-blend-mode:multiply;background:color-mix(in oklab,var(--ph-hue) 22%,#fff)}.ot-ph-duo{transition:opacity .5s}"),
    ("vintage", "", "ME .ot-ph-tint{background:radial-gradient(circle at 50% 45%,#0000 45%,rgb(120 60 10/.3));mix-blend-mode:multiply}"),
    ("night", "", "ME .ot-ph-tint{background:linear-gradient(#5b6fd6,#3a3f96);mix-blend-mode:multiply}"),
    ("undo", "", ".ot-ph[data-ph~=undo]:is(:hover,:focus-within) :is(.ot-ph-main,.ot-ph-lay){filter:none}.ot-ph[data-ph~=undo]:is(:hover,:focus-within) :is(.ot-ph-duo,.ot-ph-tint){opacity:0}.ot-ph-tint{transition:opacity .5s}"),
    ("grow", "", "CALM{@media(hover:hover){ON .ot-ph-main{scale:1.06}}}"),
    ("lift", "", "ME .ot-ph-out{transition:translate .4s cubic-bezier(.2,.8,.2,1)}CALM{@media(hover:hover){ON .ot-ph-out{translate:0 -.4rem}}}"),
    ("blur", "", "@media(hover:hover){ON .ot-ph-main{filter:blur(6px)}}"),
    ("tilt", "", "ME .ot-ph-out{transition:transform .6s cubic-bezier(.2,.8,.2,1)}CALM{ME .ot-ph-out{transform:perspective(900px) rotateX(7deg) rotateY(-14deg)}ON .ot-ph-out{transform:perspective(900px) rotateX(0) rotateY(0)}}"),
    ("grain", "", ".ot-ph-grain{opacity:.22;mix-blend-mode:overlay;background:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='160'%3E%3Cfilter id='g'%3E%3CfeTurbulence baseFrequency='.85' numOctaves='2' stitchTiles='stitch'/%3E%3CfeColorMatrix values='1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 0 0 0 0 1'/%3E%3C/filter%3E%3Crect width='160' height='160' filter='url(%23g)'/%3E%3C/svg%3E\")}"),
    ("vignette", "", ".ot-ph-shade{background:radial-gradient(ellipse at center,#0000 52%,rgb(0 0 0/.62) 118%)}"),
    ("scrim", "", ".ot-ph-scrim{background:linear-gradient(to top,rgb(0 0 0/.78),rgb(0 0 0/.42) 28%,#0000 62%)}"),
    ("aurora", "@keyframes ot-ph-glow{to{transform:scale(1.07) rotate(1.5deg);opacity:.85}}", ".ot-ph-aura{position:absolute;inset:-5%;z-index:-1;max-width:none;width:110%;height:110%;object-fit:cover;filter:blur(30px) saturate(1.8);opacity:.6;pointer-events:none}.ot-ph-out:has(>.ot-ph-aura){isolation:isolate}CALM{.ot-ph-aura{animation:ot-ph-glow 6s ease-in-out infinite alternate}}@media print{.ot-ph-aura{display:none}}"),
    ("reflect", "", ".ot-ph-pool{height:5.5rem;margin-top:.35rem;overflow:hidden;opacity:.42;pointer-events:none;-webkit-mask:linear-gradient(#000,#0000 88%);mask:linear-gradient(#000,#0000 88%)}.ot-ph-pool>*{transform:scaleY(-1);filter:blur(1px)}@media print{.ot-ph-pool{display:none}}"),
    ("drift", "@keyframes ot-ph-drift{from{transform:scale(1.02)}to{transform:scale(1.2) translate(-3.5%,2.5%)}}", "CALM{ME .ot-ph-main{animation:ot-ph-drift 16s ease-in-out infinite alternate}}"),
    ("parallax", "@keyframes ot-ph-slide{from{transform:scale(1.24) translateY(-9%)}to{transform:scale(1.24) translateY(9%)}}", "@supports(animation-timeline:view()){CALM{ME .ot-ph-main{animation:ot-ph-slide linear both;animation-timeline:view()}}}"),
    ("wipe", "@keyframes ot-ph-wipe{from{clip-path:inset(0 100% 0 0)}to{clip-path:inset(0)}}", "ME .ot-ph-show{--ph-show:ot-ph-wipe}"),
    ("curtain", "@keyframes ot-ph-curtain{from{clip-path:inset(0 50%)}to{clip-path:inset(0)}}", "ME .ot-ph-show{--ph-show:ot-ph-curtain}"),
    ("iris", "@keyframes ot-ph-iris{from{clip-path:circle(0)}to{clip-path:circle(75%)}}", "ME .ot-ph-show{--ph-show:ot-ph-iris}"),
    ("blinds", "@property --ph-k{syntax:\"<percentage>\";inherits:false;initial-value:100%}@keyframes ot-ph-blinds{from{--ph-k:0%}to{--ph-k:100%}}", "ME .ot-ph-show{--ph-show:ot-ph-blinds;-webkit-mask:linear-gradient(90deg,#000 var(--ph-k),#0000 0) 0 0/10% 100%;mask:linear-gradient(90deg,#000 var(--ph-k),#0000 0) 0 0/10% 100%}"),
    ("pixels", "@property --ph-k{syntax:\"<percentage>\";inherits:false;initial-value:100%}@keyframes ot-ph-pixels{from{--ph-k:0%}to{--ph-k:100%}}", "ME .ot-ph-show{--ph-show:ot-ph-pixels;-webkit-mask:linear-gradient(90deg,#000 var(--ph-k),#0000 0) 0 0/5% 100%,linear-gradient(#000 var(--ph-k),#0000 0) 0 0/100% 8%;-webkit-mask-composite:source-in;mask:linear-gradient(90deg,#000 var(--ph-k),#0000 0) 0 0/5% 100% intersect,linear-gradient(#000 var(--ph-k),#0000 0) 0 0/100% 8%}"),
    ("reveal", "", "CALM{.ot-ph-show{animation:var(--ph-show) 1.1s cubic-bezier(.65,0,.25,1) both}@supports(animation-timeline:view()){.ot-ph-show{animation-duration:auto;animation-timing-function:linear;animation-timeline:view();animation-range:entry 20% cover 42%}}}"),
    (
        "words",
        "",
        ".ot-ph-words{display:grid;gap:.3rem;margin-top:.75rem;font-size:.875rem;line-height:1.45;color:var(--ph-dim)}.ot-ph-words>*{margin:0}.ot-ph-title{font-size:1.0625rem;font-weight:650;line-height:1.3;color:var(--ph-m)}.ot-ph-line{display:flex;flex-wrap:wrap;align-items:center;gap:.3rem .9rem}.ot-ph-line>span{display:inline-flex;align-items:center;gap:.35rem}.ot-ph-line svg{width:.95rem;height:.95rem}\
.ot-ph-face{display:grid;place-items:center;width:1.5rem;height:1.5rem;overflow:hidden;border-radius:50%;object-fit:cover;background:var(--ph-m);color:var(--ph-p);font-size:.625rem;font-weight:700}.ot-ph-price{font-size:1rem;font-weight:700;color:var(--ph-m)}.ot-ph-tags{display:flex;flex-wrap:wrap;gap:.3rem}.ot-ph-tags>span{padding:.1rem .55rem;border:1px solid var(--ph-line);border-radius:99px;font-size:.75rem}.ot-ph-fig{font-weight:650;color:var(--ph-m)}",
    ),
    (
        "over",
        "",
        ".ot-ph-words[data-over]{position:absolute;inset:auto 0 0;z-index:3;margin:0;padding:2.25rem 1.1rem 1rem;background:linear-gradient(to top,rgb(0 0 0/.4) 70%,#0000);--ph-m:#fff;--ph-p:#1c1917;--ph-dim:rgb(255 255 255/.9);--ph-line:rgb(255 255 255/.45);pointer-events:none;text-shadow:0 1px 3px rgb(0 0 0/.45)}.ot-ph-words[data-over] :is(a,button){pointer-events:auto;text-shadow:none}.ot-ph-face{text-shadow:none}",
    ),
    (
        "peek",
        "",
        "@media(hover:hover){ME:not(:hover,:focus-within) :is(.ot-ph-words[data-over],.ot-ph-scrim){opacity:0}ME:not(:hover,:focus-within) .ot-ph-words[data-over]{translate:0 .6rem}}ME :is(.ot-ph-words[data-over],.ot-ph-scrim){transition:opacity .35s,translate .45s cubic-bezier(.2,.8,.2,1)}@media print{ME :is(.ot-ph-words[data-over],.ot-ph-scrim){opacity:1!important}}",
    ),
    (
        "slide",
        "",
        "ME .ot-ph-words[data-over]{padding-top:1rem;background:color-mix(in oklab,var(--ph-hue,#1c1917) 90%,#000);text-shadow:none;transition:translate .5s cubic-bezier(.2,.8,.2,1)}@media(hover:hover){ME:not(:hover,:focus-within) .ot-ph-words[data-over]{translate:0 101%}}@media print{ME .ot-ph-words[data-over]{translate:none!important}}",
    ),
    ("side", "", "@media(min-width:640px){.ot-ph[data-ph~=side]{display:grid;grid-template-columns:minmax(0,1.3fr) minmax(0,1fr);gap:1.5rem;align-items:center}.ot-ph[data-ph~=side]>.ot-ph-words{margin:0}}"),
    (
        "tooltip",
        "",
        ".ot-ph-words[data-tip]{position:absolute;left:50%;bottom:calc(100% + .6rem);z-index:20;width:max-content;max-width:min(18rem,90%);margin:0;padding:.45rem .75rem;border-radius:.6rem;background:var(--ph-m);color:var(--ph-p);--ph-dim:var(--ph-p);translate:-50% .4rem;opacity:0;pointer-events:none;transition:opacity .2s,translate .3s}.ot-ph:is(:hover,:focus-within) .ot-ph-words[data-tip]{opacity:1;translate:-50% 0}@media(hover:none),print{.ot-ph-words[data-tip]{position:static;width:auto;max-width:none;margin-top:.6rem;translate:none;opacity:1;background:none;color:var(--ph-m);padding:0}}",
    ),
    (
        "corner",
        "",
        ".ot-ph-top{position:absolute;inset:.7rem .7rem auto;z-index:5;display:flex;flex-wrap:wrap;align-items:flex-start;gap:.4rem;pointer-events:none}.ot-ph-top>*{pointer-events:auto}.ot-ph-badge{padding:.25rem .65rem;border-radius:99px;background:var(--ph-hue,#1c1917);color:#fff;font-size:.75rem;font-weight:700;line-height:1.2}.ot-ph-gap{flex:1}\
.ot-ph-key{position:relative;display:grid;place-items:center;width:2.25rem;height:2.25rem;border-radius:50%;background:rgb(255 255 255/.94);color:#1c1917;box-shadow:0 1px 4px rgb(0 0 0/.3);cursor:pointer;transition:scale .2s}.ot-ph-key:active{scale:.9}.ot-ph-key svg{width:1.05rem;height:1.05rem}.ot-ph-key input{position:absolute;inset:-.2rem;width:auto;height:auto;margin:0;opacity:0;cursor:pointer}.ot-ph-key:is(:focus-visible,:has(:focus-visible)){outline:3px solid #fff;box-shadow:0 0 0 5px #1c1917}\
.ot-ph-key:has(:checked){color:#e11d48}.ot-ph-key:has(:checked) svg,.ot-ph-key:has(:checked) svg *{fill:currentColor;fill-opacity:1}@media print{.ot-ph-key{display:none}}",
    ),
    ("beat", "@keyframes ot-ph-beat{40%{scale:1.35}}", "CALM{.ot-ph-key:has(:checked) svg{animation:ot-ph-beat .45s cubic-bezier(.3,1.6,.5,1)}}"),
    ("credit", "", ".ot-ph-credit{position:absolute;right:.5rem;bottom:.5rem;z-index:3;max-width:80%;padding:.15rem .5rem;border-radius:.4rem;background:rgb(12 10 9/.72);color:#fff;font-size:.6875rem;line-height:1.4}.ot-ph-words[data-over]~.ot-ph-credit{top:.7rem;bottom:auto}"),
    (
        "note",
        "",
        ".ot-ph-alt{position:absolute;left:.6rem;bottom:.6rem;z-index:6;max-width:calc(100% - 1.2rem);font-size:.8125rem;line-height:1.4}.ot-ph-alt>summary{display:inline-block;padding:.2rem .5rem;border-radius:.4rem;background:rgb(12 10 9/.82);color:#fff;font-size:.6875rem;font-weight:800;letter-spacing:.06em;list-style:none;cursor:pointer}summary::-webkit-details-marker{display:none}.ot-ph-alt>summary:focus-visible{outline:2px solid #fff;box-shadow:0 0 0 4px #1c1917}.ot-ph-alt>p{margin:0 0 .4rem;padding:.6rem .8rem;border-radius:.6rem;background:rgb(12 10 9/.9);color:#fff}.ot-ph-alt[open]{display:flex;flex-direction:column-reverse;align-items:flex-start}",
    ),
    (
        "pins",
        "@keyframes ot-ph-ping{70%,to{box-shadow:0 0 0 .8rem #0000}}@keyframes ot-ph-pop{from{opacity:0;scale:.92}}",
        ".ot-ph-pin{position:absolute;z-index:7;translate:-50% -50%}.ot-ph-pin[open]{z-index:9}.ot-ph-pin>summary{display:grid;place-items:center;width:1.75rem;height:1.75rem;border:2px solid #fff;border-radius:50%;background:var(--ph-hue,#1c1917);color:#fff;font-size:.8125rem;font-weight:800;line-height:1;list-style:none;cursor:pointer;box-shadow:0 0 0 0 rgb(255 255 255/.75),0 2px 8px rgb(0 0 0/.4)}.ot-ph-pin>summary::-webkit-details-marker{display:none}.ot-ph-pin>summary::after{content:\"\";position:absolute;inset:-.5rem}.ot-ph-pin>summary:focus-visible{outline:3px solid #fff;box-shadow:0 0 0 6px #1c1917}\
.ot-ph-pin>div{position:absolute;top:calc(100% + .5rem);left:0;width:max-content;max-width:12rem;padding:.6rem .8rem;border-radius:.7rem;background:#fff;color:#1c1917;font-size:.8125rem;line-height:1.4;box-shadow:0 12px 30px -8px rgb(0 0 0/.5)}.ot-ph-pin[data-end]>div{left:auto;right:0}.ot-ph-pin[data-high]>div{top:auto;bottom:calc(100% + .5rem)}.ot-ph-pin b{display:block}CALM{.ot-ph-pin:not([open])>summary{animation:ot-ph-ping 2.2s ease-out infinite}.ot-ph-pin>div{animation:ot-ph-pop .2s ease-out}}@media print{.ot-ph-pin>summary{animation:none}}",
    ),
    ("play", "", ".ot-ph-play{position:absolute;left:50%;top:50%;z-index:3;display:grid;place-items:center;width:clamp(3rem,18%,4.5rem);aspect-ratio:1;translate:-50% -50%;border-radius:50%;background:rgb(255 255 255/.94);color:#1c1917;box-shadow:0 6px 24px rgb(0 0 0/.4);pointer-events:none;transition:scale .3s cubic-bezier(.2,.8,.2,1)}.ot-ph-play svg{width:38%;height:38%;margin-left:6%}.ot-ph-play svg *{fill:currentColor;fill-opacity:1}ON .ot-ph-play{scale:1.1}"),
    ("link", "", ".ot-ph-go{position:absolute;inset:0;z-index:4;border-radius:inherit}.ot-ph-go:focus-visible{outline:3px solid #fff;outline-offset:-5px;box-shadow:inset 0 0 0 7px #1c1917}"),
    ("swap", "", ".ot-ph-swap{opacity:0;background:inherit}@media(hover:hover){ON .ot-ph-swap{opacity:1}}.ot-ph:has(.ot-ph-go:focus-visible) .ot-ph-swap{opacity:1}@media print{.ot-ph-swap{display:none}}"),
    ("film", "", ".ot-ph-film{object-fit:cover}STILL{.ot-ph-film{display:none}}"),
    (
        "lens",
        "",
        ".ot-ph-catch{position:absolute;inset:0;z-index:4;cursor:zoom-in;touch-action:pan-y}.ot-ph-lens{background:inherit;pointer-events:none;z-index:3;max-width:none}.ot-ph-rim{position:absolute;z-index:3;width:9rem;height:9rem;translate:-50% -50%;border-radius:50%;box-shadow:0 0 0 3px #fff,0 10px 30px rgb(0 0 0/.5);pointer-events:none}@media print{.ot-ph-lens,.ot-ph-rim{display:none}}",
    ),
    (
        "compare",
        "",
        ".ot-ph-bar{position:absolute;inset-block:0;left:var(--ph-cut);z-index:4;width:3px;margin-left:-1.5px;background:#fff;box-shadow:0 0 6px rgb(0 0 0/.5);pointer-events:none}.ot-ph-bar::after{content:\"\";position:absolute;left:50%;top:50%;width:2.5rem;height:2.5rem;translate:-50% -50%;border-radius:50%;box-shadow:0 2px 10px rgb(0 0 0/.45);background:#fff url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%231c1917' stroke-width='2.5' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M9 7l-5 5 5 5M15 7l5 5-5 5'/%3E%3C/svg%3E\") center/1.25rem no-repeat}.ot-ph-old{background:inherit;clip-path:inset(0 calc(100% - var(--ph-cut)) 0 0)}\
.ot-ph-range{position:absolute;inset:0;z-index:5;width:100%;height:100%;margin:0;opacity:0;-webkit-appearance:none;appearance:none;cursor:ew-resize;touch-action:pan-y}.ot-ph-range::-webkit-slider-thumb{-webkit-appearance:none;width:1px;height:1px}.ot-ph-range::-moz-range-thumb{width:1px;height:1px;border:0}.ot-ph-range:focus-visible~.ot-ph-bar::after{outline:3px solid #1c1917;outline-offset:2px}.ot-ph-side{position:absolute;top:.7rem;z-index:3;padding:.2rem .6rem;border-radius:99px;background:rgb(12 10 9/.75);color:#fff;font-size:.75rem;font-weight:650;pointer-events:none}.ot-ph-side[data-side=left]{left:.7rem}.ot-ph-side[data-side=right]{right:.7rem}",
    ),
    ("dark", "", ".ot-ph-lay.ot-ph-night{z-index:0}"),
    ("print", "", "@media print{.ot-ph-grain,.ot-ph-shade{display:none}}@media(forced-colors:active){.ot-ph-words[data-over]{background:Canvas;color:CanvasText;text-shadow:none}.ot-ph-badge,.ot-ph-credit,.ot-ph-side{border:1px solid}}"),
];

const FRAMES: [(&str, &str); 13] = [
    ("polaroid", ".ot-ph-out[data-f=polaroid]{padding:.7rem .7rem 1.1rem;border-radius:.2rem;PAPER;rotate:-1.6deg;transition:rotate .4s cubic-bezier(.2,.8,.2,1)}.ot-ph:hover>[data-f=polaroid]{rotate:0deg}.ot-ph [data-f=polaroid] .ot-ph-words{--ph-m:#1c1917;--ph-dim:#44403c;margin-top:.8rem;text-align:center;font-family:\"Segoe Print\",\"Bradley Hand\",\"Comic Sans MS\",cursive;font-size:1rem}"),
    ("stamp", ".ot-ph-out[data-f=stamp]{padding:1rem;PAPER;box-shadow:none;filter:drop-shadow(0 2px 3px rgb(0 0 0/.35))}.ot-ph-out[data-f=stamp]::before{content:\"\";position:absolute;inset:0;background:#fff;-webkit-mask:radial-gradient(circle,#0000 .27rem,#000 .3rem) -.45rem -.45rem/.9rem .9rem;mask:radial-gradient(circle,#0000 .27rem,#000 .3rem) -.45rem -.45rem/.9rem .9rem}.ot-ph-out[data-f=stamp]{background:none}.ot-ph-out[data-f=stamp]::after{content:\"\";position:absolute;inset:.45rem;background:#fff}.ot-ph-out[data-f=stamp]>*{z-index:1}.ot-ph [data-f=stamp]>.ot-ph-words{position:relative;--ph-m:#1c1917;--ph-dim:#44403c;margin-top:.6rem}"),
    ("filmstrip", ".ot-ph-out[data-f=filmstrip]{padding:1.9rem .5rem;background:#0c0a09;border-radius:.25rem}.ot-ph-out[data-f=filmstrip]::before,.ot-ph-out[data-f=filmstrip]::after{content:\"\";position:absolute;inset-inline:.35rem;top:.6rem;height:.7rem;background:linear-gradient(90deg,#fafaf9 60%,#0000 0) 0 0/1.2rem 100%;border-radius:.1rem;opacity:.9}.ot-ph-out[data-f=filmstrip]::after{top:auto;bottom:.6rem}"),
    ("postcard", ".ot-ph-out[data-f=postcard]{display:grid;grid-template-columns:minmax(0,1.15fr) minmax(0,1fr);gap:1.1rem;padding:1rem;border-radius:.3rem;PAPER;background:#fffdf7}.ot-ph [data-f=postcard] .ot-ph-words{--ph-m:#1c1917;--ph-dim:#44403c;--ph-line:#d6d3d1;margin:0;padding:.25rem 0 0 1.1rem;border-left:1px solid #d6d3d1;align-content:start;font-family:\"Segoe Print\",\"Bradley Hand\",\"Comic Sans MS\",cursive;background:repeating-linear-gradient(#0000 0 1.69rem,#e7e5e4 1.69rem 1.75rem) 1.1rem 4.2rem no-repeat;padding-top:4.2rem;font-size:.95rem;line-height:1.75rem;gap:0}.ot-ph [data-f=postcard] .ot-ph-title{line-height:1.75rem}.ot-ph-out[data-f=postcard]::after{content:\"\";position:absolute;right:1rem;top:1rem;width:2.6rem;height:3.1rem;border:3px dotted #fffdf7;outline:1px solid #d6d3d1;background:linear-gradient(135deg,#fb923c,#be123c)}@media(max-width:480px){.ot-ph-out[data-f=postcard]{grid-template-columns:minmax(0,1fr)}.ot-ph [data-f=postcard] .ot-ph-words{padding:.25rem 0 0;border:0}.ot-ph-out[data-f=postcard]::after{display:none}}"),
    ("framed", ".ot-ph-out[data-f=framed]{padding:clamp(1.25rem,8%,2.5rem);border:.85rem solid #292524;border-image:linear-gradient(135deg,#57534e,#1c1917 45%,#44403c) 1;background:#fafaf9;box-shadow:inset 0 .35rem .9rem rgb(0 0 0/.35),0 1.4rem 2.2rem -1.1rem rgb(0 0 0/.65)}.ot-ph-out[data-f=framed]>.ot-ph-box{border-radius:0;box-shadow:0 0 0 1px rgb(0 0 0/.25),inset 0 0 0 2px #fff}"),
    ("phone", ".ot-ph-out[data-f=phone]{max-width:17rem;margin-inline:auto;padding:.55rem;border-radius:2.6rem;background:#0c0a09;box-shadow:inset 0 0 0 2px #57534e,0 1.6rem 3rem -1.4rem rgb(0 0 0/.7)}.ot-ph-out[data-f=phone]>.ot-ph-box{border-radius:2.1rem}.ot-ph-out[data-f=phone]::after{content:\"\";position:absolute;left:50%;top:1.05rem;z-index:8;width:28%;height:1.15rem;translate:-50%;border-radius:99px;background:#0c0a09}"),
    ("tablet", ".ot-ph-out[data-f=tablet]{padding:.9rem;border-radius:1.6rem;background:#1c1917;box-shadow:inset 0 0 0 2px #57534e,0 1.6rem 3rem -1.4rem rgb(0 0 0/.7)}.ot-ph-out[data-f=tablet]>.ot-ph-box{border-radius:.8rem}"),
    ("watch", ".ot-ph-out[data-f=watch]{width:11rem;max-width:100%;margin:4.4rem auto;padding:.6rem;border-radius:2.8rem;background:#0c0a09;box-shadow:inset 0 0 0 2px #57534e,0 1rem 2rem -1rem rgb(0 0 0/.7)}.ot-ph-out[data-f=watch]>.ot-ph-box{border-radius:2.2rem}.ot-ph-out[data-f=watch]::before,.ot-ph-out[data-f=watch]::after{content:\"\";position:absolute;left:18%;right:18%;height:4.2rem;bottom:calc(100% - .2rem);border-radius:1.1rem 1.1rem .3rem .3rem;background:linear-gradient(90deg,#292524,#57534e 50%,#292524)}.ot-ph-out[data-f=watch]::after{bottom:auto;top:calc(100% - .2rem);rotate:180deg}"),
    ("laptop", ".ot-ph-out[data-f=laptop]{padding:.65rem .65rem .8rem;margin-inline:6%;margin-bottom:.9rem;border-radius:1rem 1rem 0 0;background:#0c0a09;box-shadow:inset 0 0 0 2px #57534e}.ot-ph-out[data-f=laptop]>.ot-ph-box{border-radius:.4rem}.ot-ph-out[data-f=laptop]::after{content:\"\";position:absolute;inset:100% -7% auto;height:.85rem;border-radius:.15rem .15rem .9rem .9rem;background:linear-gradient(#d6d3d1,#a8a29e 45%,#78716c);box-shadow:0 1.2rem 1.6rem -.8rem rgb(0 0 0/.55)}"),
    ("browser", ".ot-ph-out[data-f=browser]{padding-top:2.4rem;border:1px solid var(--ph-line);border-radius:.85rem;overflow:clip;background:var(--ph-tile);box-shadow:0 1.4rem 2.6rem -1.4rem rgb(0 0 0/.5)}.ot-ph-out[data-f=browser]>.ot-ph-box{border-radius:0;box-shadow:none}.ot-ph-out[data-f=browser]::before{content:\"\";position:absolute;left:.95rem;top:.85rem;width:.7rem;height:.7rem;border-radius:50%;background:#f87171;box-shadow:1.1rem 0 #fbbf24,2.2rem 0 #34d399}.ot-ph-site{position:absolute;left:5rem;right:1rem;top:.5rem;height:1.45rem;overflow:hidden;border-radius:99px;background:var(--ph-p);color:var(--ph-dim);font-size:.75rem;line-height:1.45rem;text-align:center;text-overflow:ellipsis;white-space:nowrap;padding-inline:.75rem}"),
    ("stack", ".ot-ph-out[data-f=stack]{margin:.75rem 1rem;isolation:isolate}.ot-ph-out[data-f=stack]::before,.ot-ph-out[data-f=stack]::after{content:\"\";position:absolute;inset:0;z-index:-1;border:.45rem solid #fff;background:#d6d3d1;box-shadow:0 .5rem 1.2rem -.4rem rgb(0 0 0/.45);rotate:4.5deg;transition:rotate .5s cubic-bezier(.2,.8,.2,1)}.ot-ph-out[data-f=stack]::after{rotate:-3.5deg;background:#e7e5e4}.ot-ph-out[data-f=stack]>.ot-ph-box{border:.45rem solid #fff;border-radius:0;box-shadow:0 .5rem 1.4rem -.4rem rgb(0 0 0/.5)}.ot-ph:hover>[data-f=stack]::before{rotate:8deg}.ot-ph:hover>[data-f=stack]::after{rotate:-7deg}"),
    ("tape", ".ot-ph-out[data-f=tape]{rotate:1.2deg;margin-top:.8rem}.ot-ph-out[data-f=tape]::before,.ot-ph-out[data-f=tape]::after{content:\"\";position:absolute;top:-.75rem;left:-1.2rem;z-index:8;width:5.5rem;height:1.6rem;rotate:-34deg;background:repeating-linear-gradient(90deg,rgb(253 230 138/.86) 0 .3rem,rgb(252 211 77/.8) .3rem .6rem);box-shadow:0 1px 3px rgb(0 0 0/.25)}.ot-ph-out[data-f=tape]::after{left:auto;right:-1.2rem;rotate:34deg}.ot-ph-out[data-f=tape]>.ot-ph-box{border-radius:.15rem}"),
    ("clip", ".ot-ph-out[data-f=clip]{margin-top:1rem;padding:.6rem;PAPER;rotate:-1deg}.ot-ph-out[data-f=clip]::after{content:\"\";position:absolute;right:12%;top:-1.2rem;z-index:8;width:1.4rem;height:3.8rem;background:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 28 76' fill='none' stroke='%2378716c' stroke-width='3.2' stroke-linecap='round'%3E%3Cpath d='M20 22v34a7 7 0 0 1-14 0V14a10 10 0 0 1 20 0v42a13 13 0 0 1-10 13'/%3E%3C/svg%3E\") center/contain no-repeat}.ot-ph [data-f=clip] .ot-ph-words{--ph-m:#1c1917;--ph-dim:#44403c}"),
];

pub fn frames() -> impl Iterator<Item = &'static str> {
    FRAMES.iter().map(|(name, _)| *name)
}

pub fn sheet(names: &[&str], rules: &[String]) -> String {
    let (mut outside, mut inside) = (String::new(), String::new());
    for (name, keys, css) in BLOCKS.iter().filter(|(name, ..)| names.contains(name)) {
        outside.push_str(keys);
        inside.push_str(&css.replace("ON ", ON).replace("ME", &format!(".ot-ph[data-ph~={name}]")));
    }
    for (_, css) in FRAMES.iter().filter(|(name, _)| names.contains(name)) {
        inside.push_str(css);
    }
    for rule in rules {
        inside.push_str(rule);
    }
    let css = format!("{outside}@layer components{{{inside}}}");
    [("STILL", STILL), ("CALM", CALM), ("PAPER", PAPER)].into_iter().fold(css, |css, (word, value)| css.replace(word, value))
}

pub fn mask(name: &str) -> Option<String> {
    let (_, shape) = MASKS.iter().find(|(known, _)| *known == name)?;
    Some(match shape.strip_prefix('D') {
        Some(path) => {
            let drawn = format!("url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100' preserveAspectRatio='none'%3E%3Cpath d='M{path}'/%3E%3C/svg%3E\") center/100% 100% no-repeat");
            format!("-webkit-mask:{drawn};mask:{drawn};border-radius:0")
        }
        None if shape.starts_with("border") => (*shape).into(),
        None => format!("{shape};border-radius:0"),
    })
}

pub fn cast() -> String {
    let steps: Vec<String> = (1..=28).map(|at| format!("{at}px {at}px rgb(0 0 0/.024)")).collect();
    format!("box-shadow:{}", steps.join(","))
}

pub fn marks(names: &[&'static str]) -> Vec<&'static str> {
    BLOCKS.iter().filter(|(name, _, css)| names.contains(name) && (css.contains("ME") || css.contains("ON ") || css.contains("data-ph~="))).map(|(name, ..)| *name).collect()
}
