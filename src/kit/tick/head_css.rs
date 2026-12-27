use crate::kit::many_css::{hex, hue};
use crate::Color;

pub const MIXES: &str = "[--hd-m:#1c1917] [--hd-p:#fff] [--hd-k:68%] [--hd-dim:#57534e] [--hd-line:rgb(28_25_23/0.12)] [--hd-wash:rgb(28_25_23/0.045)] [--hd-e:#7a4d00] [--hd-f:#9a6206] dark:[--hd-e:#e3b341] dark:[--hd-f:#fdecb3] dark:[--hd-m:#fff] dark:[--hd-p:#1c1917] dark:[--hd-k:62%] dark:[--hd-dim:#a8a29e] dark:[--hd-line:rgb(255_255_255/0.14)] dark:[--hd-wash:rgb(255_255_255/0.07)]";
pub const NIGHT: &str = "[--hd-m:#fff] [--hd-p:#1c1917] [--hd-k:62%] [--hd-dim:#d6d3d1] [--hd-line:rgb(255_255_255/0.2)] [--hd-wash:rgb(255_255_255/0.12)] [--hd-e:#e3b341] [--hd-f:#fdecb3]";
pub const STAMPED:[&str; 3] = ["metal", "gold", "duotone"];

const SPRING: &str = "linear(0,.24 9%,.68 22%,.93 34%,1.03 44%,1.04 52%,1.01 70%,1)";
const OUT: &str = "cubic-bezier(.2,.8,.2,1)";
const MOVES: &str = "@media screen and (prefers-reduced-motion:no-preference)";
const CLEAR: &str = "-webkit-background-clip:text;background-clip:text;color:transparent";

const BLOCKS: [(&str, &str, &str); 46] = [
    (
        "base",
        "",
        ".ot-hd{--hd-t:color-mix(in srgb,var(--hd-h) var(--hd-k),var(--hd-m));position:relative;min-width:0;max-width:100%;color:var(--hd-m)}.ot-hd-words,.ot-hd-rest{display:flex;flex-direction:column;align-items:flex-start;gap:.875rem;min-width:0;max-width:100%}\
.ot-hd-line{display:flex;flex-wrap:wrap;align-items:center;gap:.375rem .75rem;min-width:0;max-width:100%}.ot-hd-line>:first-child{min-width:0}.ot-hd-t{max-width:100%;overflow-wrap:break-word}\
.ot-hd[data-hd-mid]{margin-inline:auto}.ot-hd[data-hd-mid] :is(.ot-hd-words,.ot-hd-rest){align-items:center;text-align:center}.ot-hd[data-hd-mid] .ot-hd-line{justify-content:center}\
.ot-hd-sub{font-size:1.25em;line-height:1.4;letter-spacing:-.012em;font-weight:500;text-wrap:balance;color:var(--hd-m)}\
.ot-hd a:focus-visible{outline:2px solid var(--hd-t);outline-offset:3px;border-radius:.25rem}",
    ),
    ("layout", "", ".ot-hd[data-hd-lay]{container:ot-hd/inline-size;width:100%}.ot-hd-in{display:flex;flex-direction:column;gap:1.25rem;min-width:0}.ot-hd[data-hd-mid] .ot-hd-in{align-items:center}"),
    ("acts", "", ".ot-hd-acts{display:flex;flex-wrap:wrap;align-items:center;gap:.625rem;max-width:100%;margin-top:.5rem}.ot-hd[data-hd-mid] .ot-hd-acts{justify-content:center}"),
    (
        "bar",
        "",
        ".ot-hd-in[data-hd-bar]{flex-direction:row;flex-wrap:wrap;align-items:flex-end;justify-content:space-between;gap:1rem 2rem}.ot-hd-in[data-hd-bar]>.ot-hd-words{flex:1 1 16rem;gap:.375rem}.ot-hd-in[data-hd-bar]>.ot-hd-acts{margin:0}\
@container ot-hd (max-width:34rem){.ot-hd-in[data-hd-bar]>.ot-hd-acts{width:100%}.ot-hd-in[data-hd-bar]>.ot-hd-acts>*{flex:1 1 auto}}",
    ),
    (
        "split",
        "",
        "@container ot-hd (min-width:38rem){.ot-hd[data-hd-lay=split] .ot-hd-in{display:grid;grid-template-columns:minmax(0,1.15fr) minmax(0,.85fr);align-items:end;gap:1.5rem 4rem}.ot-hd[data-hd-flip] .ot-hd-in>.ot-hd-words{order:2}}",
    ),
    (
        "hero",
        "",
        ".ot-hd[data-hd-lay=hero] .ot-hd-in{gap:1.75rem;padding-block:clamp(1.5rem,6cqi,5rem)}.ot-hd[data-hd-lay=hero] :is(.ot-hd-words,.ot-hd-rest){gap:clamp(1rem,2.4cqi,1.75rem)}\
.ot-hd-huge{--hd-s:clamp(2.75rem,1rem + 9cqi,8.5rem);font-size:max(1.5rem,min(var(--hd-s),calc(158cqi / var(--hd-w,8))));line-height:.96;letter-spacing:-.05em;font-weight:760}.ot-hd-huge[data-hd-long=w]{--hd-s:clamp(3rem,1rem + 16cqi,13rem)}.ot-hd-huge[data-hd-long=m]{--hd-s:clamp(2.5rem,1rem + 6.6cqi,6.25rem);letter-spacing:-.05em;line-height:.99}\
.ot-hd-huge[data-hd-long=l]{--hd-s:clamp(2.125rem,1rem + 4.6cqi,4.5rem);letter-spacing:-.042em;line-height:1.04}.ot-hd-huge[data-hd-long=x]{--hd-s:clamp(1.75rem,1rem + 3cqi,3.25rem);letter-spacing:-.032em;line-height:1.1}\
.ot-hd-huge[data-hd-tall]{letter-spacing:0;line-height:1.28}",
    ),
    (
        "behind",
        "",
        ".ot-hd-behind{position:absolute;inset:0;z-index:-1;overflow:hidden;border-radius:inherit;background:linear-gradient(135deg,color-mix(in oklab,var(--hd-h) 55%,#0c0a09),#0c0a09 70%)}.ot-hd-behind>img{width:100%;height:100%;object-fit:cover}.ot-hd-behind::after{content:\"\";position:absolute;inset:0;background:linear-gradient(180deg,rgb(12 10 9/.62),rgb(12 10 9/.72))}\
.ot-hd[data-hd-lay=hero][data-hd-pic]{isolation:isolate;border-radius:1.5rem}.ot-hd[data-hd-pic] .ot-hd-in{padding-inline:clamp(1.25rem,5cqi,4rem)}",
    ),
    (
        "section",
        "",
        ".ot-hd[data-hd-lay=section] .ot-hd-in{position:relative;padding-top:1.75rem;border-top:1px solid var(--hd-line)}.ot-hd[data-hd-lay=section] .ot-hd-in::before{content:\"\";position:absolute;top:-1px;inset-inline-start:0;width:4rem;height:2px;border-radius:2px;background:var(--hd-t)}.ot-hd[data-hd-lay=section][data-hd-mid] .ot-hd-in::before{inset-inline-start:calc(50% - 2rem)}",
    ),
    (
        "editorial",
        "",
        ".ot-hd[data-hd-lay=editorial] .ot-hd-in{gap:1.5rem;padding-top:.875rem;border-top:3px solid var(--hd-m)}.ot-hd[data-hd-lay=editorial] .ot-hd-in::before{content:\"\";order:-1;height:1px;margin-top:-.625rem;background:var(--hd-line)}.ot-hd[data-hd-lay=editorial] .ot-hd-rest{padding-top:1rem;border-top:1px solid var(--hd-line);width:100%}\
@container ot-hd (min-width:38rem){.ot-hd[data-hd-lay=editorial] .ot-hd-rest{display:grid;grid-template-columns:minmax(0,1.4fr) minmax(0,1fr);align-items:start;gap:1rem 3rem}.ot-hd[data-hd-lay=editorial] .ot-hd-rest>:nth-child(n+2){justify-self:end}}",
    ),
    (
        "side",
        "",
        ".ot-hd[data-hd-lay=side] .ot-hd-in{display:grid;grid-template-columns:auto minmax(0,1fr);align-items:start;gap:.5rem clamp(1rem,4cqi,3rem)}.ot-hd[data-hd-lay=side] .ot-hd-in>:first-child{grid-row:1/span 2}.ot-hd[data-hd-lay=side] .ot-hd-rest{grid-column:2}.ot-hd-far{padding-top:.08em;font-size:clamp(2.5rem,1.5rem + 7cqi,7rem);font-weight:750;line-height:.82;letter-spacing:-.06em;font-variant-numeric:tabular-nums;color:color-mix(in oklab,var(--hd-h) 34%,transparent)}\
@supports(-webkit-text-stroke:1px red){.ot-hd-far{color:var(--hd-p);-webkit-text-stroke:3px color-mix(in srgb,var(--hd-h) 62%,var(--hd-p));paint-order:stroke fill}}",
    ),
    (
        "page",
        "",
        ".ot-hd-cover{position:relative;overflow:hidden;height:clamp(7rem,26cqi,17rem);border-radius:1.125rem;background:linear-gradient(120deg,color-mix(in oklab,var(--hd-h) 72%,#fff),var(--hd-h) 48%,color-mix(in oklab,var(--hd-h) 60%,#4c1d95));box-shadow:inset 0 0 0 1px rgb(255 255 255/.12)}.ot-hd-cover>img{width:100%;height:100%;object-fit:cover}\
.ot-hd-cover+.ot-hd-in>.ot-hd-words>.ot-hd-ico:first-child{position:relative;z-index:1;margin-top:-3.75rem;box-shadow:0 0 0 4px var(--hd-p),0 12px 28px -12px rgb(28 25 23/.45)}.ot-hd-cover+.ot-hd-in{padding-top:1.25rem}",
    ),
    (
        "sticky",
        "",
        ".ot-hd[data-hd-lay][data-hd-stick]{container:ot-hd/inline-size scroll-state;position:sticky;top:0;z-index:20;width:100%;padding-block:1rem;pointer-events:none}.ot-hd[data-hd-stick]>.ot-hd-in{pointer-events:auto}\
.ot-hd-pane{position:absolute;inset:0;z-index:-1;background:color-mix(in oklab,var(--hd-p) 82%,transparent);-webkit-backdrop-filter:blur(16px) saturate(1.6);backdrop-filter:blur(16px) saturate(1.6);box-shadow:0 1px 0 var(--hd-line),0 12px 24px -20px rgb(28 25 23/.4);opacity:0;pointer-events:none}\
.ot-hd[data-hd-stick] .ot-hd-t{transform-origin:0 0}.ot-hd[data-hd-stick] .ot-hd-t:dir(rtl){transform-origin:100% 0}\
@container ot-hd scroll-state(stuck:top){.ot-hd-pane{opacity:1;inset:0 0 auto;height:3.75rem}.ot-hd-in .ot-hd-t{scale:var(--hd-min,.52)}.ot-hd-in :is(.ot-hd-k,.ot-hd-sub,.ot-hd-lead,.ot-hd-meta,.ot-hd-rest){opacity:0;visibility:hidden}.ot-hd-in>.ot-hd-acts{align-self:flex-start}}\
@media(prefers-reduced-motion:no-preference){.ot-hd-pane{transition:opacity .25s}.ot-hd[data-hd-stick] .ot-hd-t{transition:scale .35s OUT}.ot-hd[data-hd-stick] :is(.ot-hd-k,.ot-hd-sub,.ot-hd-lead,.ot-hd-meta,.ot-hd-rest){transition:opacity .2s,visibility .2s}}",
    ),
    (
        "ribbon",
        "",
        ".ot-hd-band{position:relative;display:inline-flex;max-width:calc(100% - 1.5rem);margin-inline:.75rem;padding:.42em 1.5em;color:#fff;background:linear-gradient(180deg,color-mix(in srgb,var(--hd-h) 74%,#1c1917),color-mix(in srgb,var(--hd-h) 60%,#1c1917));box-shadow:inset 0 1px 0 rgb(255 255 255/.28),0 14px 28px -16px var(--hd-h)}\
.ot-hd-band::before,.ot-hd-band::after{content:\"\";position:absolute;z-index:-1;top:.38rem;bottom:-.38rem;width:1.5rem;background:color-mix(in srgb,var(--hd-h) 45%,#1c1917)}.ot-hd-band::before{left:-.75rem;clip-path:polygon(0 0,100% 0,100% 100%,0 100%,.5rem 50%)}.ot-hd-band::after{right:-.75rem;clip-path:polygon(0 0,100% 0,calc(100% - .5rem) 50%,100% 100%,0 100%)}.ot-hd[data-hd-lay=ribbon]{isolation:isolate}.ot-hd-band .ot-hd-t{color:#fff}",
    ),
    ("rule", "", ".ot-hd-rule{height:1px;width:100%;margin-top:1.25rem;background:linear-gradient(90deg,var(--hd-t),var(--hd-line) 30%,var(--hd-line));opacity:.9}.ot-hd[data-hd-mid] .ot-hd-rule{background:linear-gradient(90deg,transparent,var(--hd-line) 20%,var(--hd-t) 50%,var(--hd-line) 80%,transparent)}.ot-hd-rule:dir(rtl){scale:-1 1}"),
    ("tabs", "", ".ot-hd-tabs{width:100%;min-width:0;margin-top:1rem}.ot-hd-tabs+.ot-hd-rule{margin-top:0;background:var(--hd-line)}"),
    (
        "kicker",
        "@keyframes ot-hd-beat{0%{scale:1;opacity:.55}70%,to{scale:2.8;opacity:0}}",
        ".ot-hd-k{display:inline-flex;align-items:center;gap:.6em;max-width:100%;color:var(--hd-t)}.ot-hd-k>svg,.ot-hd-k>span>svg{width:1.2em;height:1.2em;flex:none}.ot-hd-k[data-hd-k=line]::before,.ot-hd-k[data-hd-k=lines]::before,.ot-hd-k[data-hd-k=lines]::after{content:\"\";flex:none;width:2.25em;height:1px;background:currentColor;opacity:.7}\
.ot-hd-k[data-hd-k=pill],.ot-hd-k[data-hd-k=badge]{padding:.375em .9em;border-radius:99px;text-transform:none;letter-spacing:0;font-weight:550;transition:background-color .2s,box-shadow .2s}.ot-hd-k[data-hd-k=pill]{color:var(--hd-m);background:var(--hd-wash);box-shadow:inset 0 0 0 1px var(--hd-line),0 1px 2px rgb(28 25 23/.05)}.ot-hd-k[data-hd-k=badge]{background:color-mix(in oklab,var(--hd-h) 13%,transparent);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--hd-h) 26%,transparent)}\
a.ot-hd-k{text-decoration:none}a.ot-hd-k[data-hd-k=pill]:hover{box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--hd-h) 55%,transparent)}.ot-hd-k>span{min-width:0}.ot-hd-new{flex:none;margin-inline-start:-.5em;padding:.2em .7em;border-radius:99px;background:color-mix(in srgb,var(--hd-h) 74%,#1c1917);color:#fff;font-size:.86em;font-weight:650}.ot-hd-go{display:inline-flex;transition:translate .3s SPRING}a:hover>.ot-hd-go{translate:.2em 0}a:hover>.ot-hd-go:dir(rtl){translate:-.2em 0}.ot-hd-go:dir(rtl)>svg{scale:-1 1}\
.ot-hd-beat{position:relative;flex:none;width:.5em;height:.5em;border-radius:50%;background:var(--hd-h)}MOVES{.ot-hd-beat::after{content:\"\";position:absolute;inset:0;border-radius:50%;background:inherit;animation:ot-hd-beat 2.4s OUT infinite}.ot-hd:is(:hover,:focus-within) .ot-hd-beat::after{animation-play-state:paused}}",
    ),
    ("number", "", ".ot-hd-no{font-variant-numeric:tabular-nums;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;letter-spacing:.02em}.ot-hd-no+span::before{content:\"\";display:inline-block;vertical-align:middle;width:1.75em;height:1px;margin-inline-end:.7em;background:currentColor;opacity:.5}"),
    ("count", "", ".ot-hd-count{padding:.15em .6em;border-radius:99px;background:var(--hd-wash);box-shadow:inset 0 0 0 1px var(--hd-line);color:var(--hd-dim);font-size:clamp(.8125rem,.45em,1.125rem);font-weight:600;font-variant-numeric:tabular-nums}"),
    (
        "ico",
        "",
        ".ot-hd-ico{display:grid;place-items:center;flex:none;width:3.5rem;height:3.5rem;overflow:hidden;border-radius:1rem;background:linear-gradient(160deg,color-mix(in oklab,var(--hd-h) 84%,#fff),color-mix(in oklab,var(--hd-h) 88%,#000));color:#fff;font-size:1.75rem;line-height:1;box-shadow:inset 0 1px 0 rgb(255 255 255/.35),0 10px 22px -10px var(--hd-h)}.ot-hd-ico svg{width:1.75rem;height:1.75rem}.ot-hd-ico>img{width:100%;height:100%;object-fit:cover}\
.ot-hd-beside{display:flex;align-items:center;gap:clamp(.875rem,3cqi,1.25rem);min-width:0;max-width:100%}.ot-hd-beside>.ot-hd-words{flex:1}",
    ),
    (
        "meta",
        "",
        ".ot-hd-meta{display:flex;flex-wrap:wrap;align-items:center;gap:.375rem .625rem;color:var(--hd-dim);font-size:.875rem;line-height:1.5}.ot-hd-meta{margin-inline-start:-1.125rem;column-gap:0;clip-path:inset(-.25rem 0 -.25rem 1.125rem)}.ot-hd-meta:dir(rtl){clip-path:inset(-.25rem 1.125rem -.25rem 0)}.ot-hd-meta>span{position:relative;display:inline-flex;align-items:center;gap:.5rem;padding-inline-start:1.125rem}.ot-hd-meta>span::before{content:\"\";position:absolute;inset-inline-start:.5rem;top:calc(50% - 1.5px);width:3px;height:3px;border-radius:50%;background:currentColor;opacity:.6}.ot-hd-meta b{color:var(--hd-m);font-weight:600}.ot-hd[data-hd-mid] .ot-hd-meta{justify-content:center}",
    ),
    ("link", "", ".ot-hd-more{display:inline-flex;align-items:center;gap:.35em;color:var(--hd-t);font-size:1rem;font-weight:600;text-decoration:none}.ot-hd-more>span:first-child{background:linear-gradient(currentColor,currentColor) 0 100%/0 1px no-repeat;transition:background-size .3s OUT}.ot-hd-more:hover>span:first-child{background-size:100% 1px}.ot-hd-more svg{width:1.05em;height:1.05em}.ot-hd-go{display:inline-flex;transition:translate .3s SPRING}a:hover>.ot-hd-go{translate:.2em 0}a:hover>.ot-hd-go:dir(rtl){translate:-.2em 0}.ot-hd-go:dir(rtl)>svg{scale:-1 1}"),
    ("back", "", ".ot-hd-back{display:inline-flex;align-items:center;gap:.375rem;width:max-content;max-width:100%;color:var(--hd-dim);font-size:.875rem;font-weight:500;text-decoration:none;transition:color .2s}.ot-hd-back:hover{color:var(--hd-m)}.ot-hd-back svg{width:1rem;height:1rem;transition:translate .3s SPRING}.ot-hd-back:hover svg{translate:-.2rem 0}.ot-hd-back:dir(rtl) svg{scale:-1 1}"),
    ("top", "", ".ot-hd-top{display:flex;flex-direction:column;gap:.5rem;margin-bottom:1rem;min-width:0}.ot-hd[data-hd-mid] .ot-hd-top{align-items:center}"),
    (
        "anchor",
        "",
        ".ot-hd-t{scroll-margin-top:6rem}.ot-hd-hash{display:inline-grid;place-items:center;flex:none;min-width:1.75rem;height:1.75rem;border-radius:.5rem;color:var(--hd-dim);font-size:1rem;font-weight:500;line-height:1;text-decoration:none;opacity:0;transition:opacity .2s,background-color .2s,color .2s}.ot-hd-hash svg{width:1.05rem;height:1.05rem}.ot-hd-hash:hover{background:var(--hd-wash);color:var(--hd-t)}.ot-hd-line:hover>.ot-hd-hash,.ot-hd-hash:focus-visible,.ot-hd-hash[data-on]{opacity:1}.ot-hd-hash[data-on]{color:var(--hd-t)}@media(hover:none){.ot-hd-hash{opacity:.55}}\
.ot-hd-t:target{background:linear-gradient(color-mix(in oklab,var(--hd-h) 20%,transparent),color-mix(in oklab,var(--hd-h) 20%,transparent)) 0 100%/100% .35em no-repeat}",
    ),
    (
        "tip",
        "",
        ".ot-hd-tip{display:inline-grid;place-items:center;flex:none;width:1.75rem;height:1.75rem;padding:0;border:0;border-radius:50%;background:none;color:var(--hd-dim);cursor:pointer;transition:background-color .2s,color .2s}.ot-hd-tip:hover{background:var(--hd-wash);color:var(--hd-m)}.ot-hd-tip:focus-visible{outline:2px solid var(--hd-t)}.ot-hd-tip svg{width:1.05rem;height:1.05rem}\
.ot-hd-note{max-width:min(18rem,calc(100vw - 2rem));padding:.625rem .875rem;border:0;border-radius:.75rem;background:#1c1917;color:#fafaf9;font-size:.8125rem;font-weight:450;line-height:1.45;letter-spacing:0;text-align:start;box-shadow:0 0 0 1px rgb(255 255 255/.12),0 16px 36px -12px rgb(0 0 0/.5)}@supports(position-area:top){.ot-hd-note{position-area:top;position-try-fallbacks:flip-block;margin:.5rem}}\
@media(prefers-reduced-motion:no-preference){.ot-hd-note{transition:opacity .18s,scale .3s SPRING,display .2s allow-discrete,overlay .2s allow-discrete;opacity:0;scale:.92}.ot-hd-note:popover-open{opacity:1;scale:1;@starting-style{opacity:0;scale:.92}}}",
    ),
    ("clamp", "", ".ot-hd-t[data-hd-clamp]{display:-webkit-box;-webkit-box-orient:vertical;overflow:hidden}"),
    ("pieces", "", ".ot-hd-w,.ot-hd-w>i{display:inline-block;font-style:inherit}.ot-hd-w{white-space:nowrap;max-width:100%}.ot-hd-w[data-hd-far]{white-space:normal}"),
    (
        "swap",
        "",
        ".ot-hd-swap{display:inline-grid;text-align:start;max-width:100%;vertical-align:bottom;overflow:hidden;overflow:clip;padding:.14em .06em .2em;margin:-.14em -.06em -.2em;color:var(--hd-t)}.ot-hd-swap>span{grid-area:1/1;min-width:0}.ot-hd-swap>span:nth-child(n+2){visibility:hidden}",
    ),
    ("mark", "", ".ot-hd-m{color:var(--hd-t)}"),
    ("mark-gradient", "", ".ot-hd-m[data-hd-m=gradient]{background-image:linear-gradient(100deg,var(--hd-t),color-mix(in srgb,var(--hd-g) var(--hd-k),var(--hd-m)));-webkit-box-decoration-break:clone;box-decoration-break:clone;padding-bottom:.12em;CLEAR}"),
    (
        "mark-marker",
        "@keyframes ot-hd-fill{from{background-size:0 100%}}",
        ".ot-hd-m[data-hd-m=marker]{color:inherit;padding:0 .14em;margin:0 -.14em;border-radius:.18em .42em .22em .5em;background:linear-gradient(179.3deg,transparent 14%,color-mix(in oklab,var(--hd-h) 40%,transparent) 15%,color-mix(in oklab,var(--hd-h) 28%,transparent) 90%,transparent 91%) 0 0/100% 100% no-repeat;-webkit-box-decoration-break:clone;box-decoration-break:clone}MOVES{.ot-hd-m[data-hd-m=marker]{animation:ot-hd-fill .8s .45s OUT backwards}}",
    ),
    (
        "mark-drawn",
        "@keyframes ot-hd-pen{from{clip-path:inset(-20% 100% -20% -5%)}to{clip-path:inset(-20% -5% -20% -5%)}}",
        ".ot-hd-m:is([data-hd-m=underline],[data-hd-m=circle]){position:relative;display:inline-block;max-width:100%;color:inherit}.ot-hd-m>svg{position:absolute;overflow:visible;fill:none;stroke:var(--hd-h);stroke-linecap:round;stroke-linejoin:round;pointer-events:none}.ot-hd-m[data-hd-m=underline]>svg{left:-1%;width:102%;top:calc(100% - .12em);height:.24em;stroke-width:4}.ot-hd-m[data-hd-m=circle]{z-index:0;margin-inline:.26em}.ot-hd-m[data-hd-m=circle]>svg{inset:-.1em -.32em -.16em;width:calc(100% + .64em);height:calc(100% + .26em);z-index:-1;stroke-width:3}\
.ot-hd-m>svg path{vector-effect:non-scaling-stroke}MOVES{.ot-hd-m>svg{animation:ot-hd-pen .9s .55s cubic-bezier(.65,0,.3,1) backwards}}",
    ),
    ("mark-serif", "", ".ot-hd-m[data-hd-m=serif]{color:inherit;font-family:\"Instrument Serif\",\"New York\",\"Iowan Old Style\",Palatino,Georgia,serif;font-style:italic;font-weight:400;letter-spacing:-.03em}"),
    ("mark-outline", "", "@supports(-webkit-text-stroke:1px red){.ot-hd-m[data-hd-m=outline]{color:var(--hd-p);-webkit-text-stroke:max(2px,.055em) var(--hd-m);paint-order:stroke fill}}"),
    ("mark-wavy", "", ".ot-hd-m[data-hd-m=wavy]{color:inherit;text-decoration:underline wavy var(--hd-h) .06em;text-underline-offset:.16em;text-decoration-skip-ink:none}"),
    ("mark-pill", "", ".ot-hd-m[data-hd-m=pill]{color:#fff;padding:0 .26em .04em;border-radius:.3em;background:linear-gradient(180deg,color-mix(in srgb,var(--hd-h) 76%,#1c1917),color-mix(in srgb,var(--hd-h) 62%,#1c1917));box-shadow:inset 0 1px 0 rgb(255 255 255/.25);-webkit-box-decoration-break:clone;box-decoration-break:clone}"),
    (
        "mark-box",
        "@keyframes ot-hd-snap{from{opacity:0;inset:-.7em}}",
        ".ot-hd-m[data-hd-m=box]{position:relative;display:inline-block;max-width:100%;color:inherit;margin-inline:.2em}.ot-hd-m[data-hd-m=box]>i{--c:conic-gradient(var(--hd-p) 0 0) content-box,conic-gradient(var(--hd-h) 0 0);position:absolute;inset:-.02em -.14em -.08em;border:max(1.5px,.02em) solid var(--hd-h);background:color-mix(in oklab,var(--hd-h) 9%,transparent);pointer-events:none}\
.ot-hd-m[data-hd-m=box]>i::before,.ot-hd-m[data-hd-m=box]>i::after{content:\"\";position:absolute;inset-block:-5px;width:8px;background:linear-gradient(var(--hd-h),var(--hd-h)) 0 0/8px 8px no-repeat,linear-gradient(var(--hd-h),var(--hd-h)) 0 100%/8px 8px no-repeat}.ot-hd-m[data-hd-m=box]>i::before{left:-5px}.ot-hd-m[data-hd-m=box]>i::after{right:-5px}MOVES{.ot-hd-m[data-hd-m=box]>i{animation:ot-hd-snap .5s .5s SPRING backwards}}",
    ),
    ("clip", "", "@media(forced-colors:active){.ot-hd :is(.ot-hd-t,.ot-hd-w,.ot-hd-m,.ot-hd-far){background:none;color:CanvasText;-webkit-text-stroke:0;text-shadow:none}}@media print{.ot-hd :is(.ot-hd-t,.ot-hd-w,.ot-hd-m,.ot-hd-far){background:none!important;color:#000!important;-webkit-text-stroke:0!important;text-shadow:none!important}}"),
    ("fx-outline", "", "@supports(-webkit-text-stroke:1px red){.ot-hd-t[data-hd-fx=outline]{color:var(--hd-p);-webkit-text-stroke:max(2px,.05em) var(--hd-m);paint-order:stroke fill}.ot-hd-t[data-hd-fx=outline][data-hd-ink]{-webkit-text-stroke-color:var(--hd-t)}}"),
    (
        "fx-solid",
        "",
        ".ot-hd-t[data-hd-fx=extrude]{--x:color-mix(in srgb,var(--hd-h) 34%,#1c1917);color:color-mix(in srgb,var(--hd-h) 90%,#1c1917);padding:0 .1em .1em 0;text-shadow:.012em .012em 0 var(--x),.024em .024em 0 var(--x),.036em .036em 0 var(--x),.048em .048em 0 var(--x),.06em .06em 0 var(--x),.072em .072em 0 var(--x),.084em .084em 0 var(--x),.12em .16em .18em rgb(28 25 23/.35)}\
.ot-hd-t[data-hd-fx=shadow]{text-shadow:0 .012em 0 color-mix(in oklab,var(--hd-m) 40%,transparent),0 .05em .06em rgb(28 25 23/.16),0 .16em .24em rgb(28 25 23/.26)}\
.ot-hd-t[data-hd-fx=glow]{text-shadow:0 0 .12em color-mix(in oklab,var(--hd-h) 55%,transparent),0 0 .5em color-mix(in oklab,var(--hd-h) 60%,transparent)}\
.ot-hd-t[data-hd-fx=neon]{color:color-mix(in srgb,var(--hd-h) var(--hd-k),var(--hd-m));text-shadow:0 0 .04em color-mix(in oklab,var(--hd-h) 60%,transparent),0 0 .16em color-mix(in oklab,var(--hd-h) 70%,transparent),0 0 .5em var(--hd-h),0 0 1em color-mix(in oklab,var(--hd-h) 60%,transparent)}",
    ),
    (
        "fx-metal",
        "",
        ".ot-hd-p[data-hd-fx=metal]{--e:color-mix(in srgb,var(--hd-m) 92%,#64748b);--f:color-mix(in srgb,var(--hd-m) 66%,#94a3b8);background-image:linear-gradient(180deg,var(--f) 12%,var(--e) 46%,var(--e) 52%,var(--f) 54%,var(--e) 92%)}\
.ot-hd-p[data-hd-fx=gold]{background-image:linear-gradient(180deg,var(--hd-f) 14%,var(--hd-e) 50%,color-mix(in srgb,var(--hd-e) 82%,#1c1917) 53%,var(--hd-f) 90%)}\
.ot-hd-p[data-hd-fx=duotone]{background-image:linear-gradient(180deg,var(--hd-m) 56%,var(--hd-t) 56.5%)}.ot-hd-p:is([data-hd-fx=metal],[data-hd-fx=gold],[data-hd-fx=duotone]){padding-bottom:.12em;CLEAR}",
    ),
    ("fx-glass", "", ".ot-hd-t[data-hd-fx=glass]{padding-bottom:.12em;background-image:linear-gradient(170deg,var(--hd-m) 18%,color-mix(in srgb,var(--hd-m) 72%,var(--hd-h)) 60%,color-mix(in srgb,var(--hd-m) 88%,var(--hd-h)));CLEAR;filter:drop-shadow(0 .02em 0 rgb(255 255 255/.5)) drop-shadow(0 .08em .12em color-mix(in oklab,var(--hd-h) 40%,transparent))}"),
    ("fx-texture", "", ".ot-hd-t[data-hd-fx=texture]{padding-bottom:.12em;background-image:repeating-linear-gradient(-45deg,var(--hd-m) 0 .055em,var(--hd-t) .055em .11em);-webkit-box-decoration-break:clone;box-decoration-break:clone;CLEAR}"),
    ("fx-fill", "", ".ot-hd-t[data-hd-fx=fill]{padding-bottom:.12em;background-color:var(--hd-t);background-position:center;background-size:cover;CLEAR}MOVES{@supports(animation-timeline:view()){.ot-hd-t[data-hd-fx=fill]{background-size:max(100%,34rem) auto;animation:ot-hd-pan linear both;animation-timeline:view()}}}"),
    (
        "mark-view",
        "",
        "MOVES{@supports(animation-timeline:view()){.ot-hd-m[data-hd-m=marker]:not(.ot-hd-w),.ot-hd-m>svg,.ot-hd-m[data-hd-m=box]>i{animation-delay:0s;animation-timeline:view();animation-range:entry 60% cover 38%}}}",
    ),
    ("side-pic", "", "@container ot-hd (min-width:38rem){.ot-hd-in:has(>.ot-hd-aside){display:grid;grid-template-columns:minmax(0,1.1fr) minmax(0,.9fr);align-items:center;gap:1.5rem clamp(1.5rem,5cqi,4rem)}.ot-hd-in>.ot-hd-aside{grid-area:1/2/span 3}}.ot-hd-aside{min-width:0;width:100%}"),
];

const REVEALS: [(&str, &str, &str, f64, u32); 11] = [
    ("rise", "from{opacity:0;translate:0 .55em}", "OUT", 0.8, 0),
    ("blur", "from{opacity:0;filter:blur(14px);translate:0 .2em}", "OUT", 1.0, 0),
    ("focus", "from{opacity:0;filter:blur(22px);scale:1.08}", "OUT", 1.2, 0),
    ("wipe", "from{clip-path:inset(-.2em 105% -.3em -.2em)}to{clip-path:inset(-.2em -.3em -.3em -.2em)}", "cubic-bezier(.65,0,.2,1)", 1.0, 0),
    ("words", "from{opacity:0;translate:0 .5em;filter:blur(8px)}", "OUT", 0.7, 70),
    ("letters", "from{opacity:0;translate:0 .45em;filter:blur(6px)}", "OUT", 0.6, 24),
    ("mask", "from{translate:0 1.15em;clip-path:inset(-.3em -.3em 115%)}to{translate:0 0;clip-path:inset(-.3em -.3em -.3em)}", "cubic-bezier(.16,1,.3,1)", 1.0, 75),
    ("wave", "0%{opacity:0;translate:0 .7em}45%{opacity:1;translate:0 -.16em}72%{translate:0 .05em}", "ease-out", 0.8, 32),
    ("typed", "from{opacity:0}", "steps(1)", 0.05, 46),
    ("scramble", "0%,99%{color:transparent}", "steps(1)", 0.5, 34),
    ("lit", "from{opacity:.38}", "linear", 0.6, 60),
];

pub fn known(reveal: &str) -> Option<&'static str> {
    REVEALS.iter().map(|(name, ..)| *name).find(|name| *name == reveal)
}

pub fn pieced(reveal: &str) -> bool {
    REVEALS.iter().any(|(name, .., step)| *name == reveal && *step > 0)
}

pub fn lettered(reveal: &str) -> bool {
    matches!(reveal, "letters" | "wave" | "typed" | "scramble")
}

fn dressed(css: &str) -> String {
    css.replace("SPRING", SPRING).replace(" OUT", &format!(" {OUT}")).replace("MOVES", MOVES).replace("CLEAR", CLEAR)
}

pub fn sheet(names: &[&str]) -> String {
    let wanted = || BLOCKS.iter().filter(|(name, ..)| names.contains(name));
    let outside: String = wanted().map(|(_, outside, _)| *outside).collect();
    let inside: String = wanted().map(|(.., inside)| *inside).collect();
    let pan = if names.contains(&"fx-fill") { "@keyframes ot-hd-pan{from{background-position:50% 100%}to{background-position:50% 0}}" } else { "" };
    dressed(&format!("{outside}{pan}@layer components{{{inside}}}"))
}

pub fn second(color: Color) -> &'static str {
    match hue(color) {
        "red" | "rose" => "#ea580c",
        "orange" | "amber" | "yellow" => "#db2777",
        "lime" | "green" | "emerald" => "#0891b2",
        "teal" | "cyan" => "#4f46e5",
        "sky" | "blue" => "#9333ea",
        "indigo" | "violet" | "purple" => "#db2777",
        "fuchsia" | "pink" => "#ea580c",
        _ => "#78716c",
    }
}

pub fn hues(color: Color) -> String {
    let name = hue(color);
    format!("@layer components{{[data-hd-hue={name}]{{--hd-h:{};--hd-g:{}}}}}", hex(name), second(color))
}

pub fn steps(most: usize) -> String {
    let all: String = (1..=most).map(|at| format!("[data-hd-i=\"{at}\"]{{--i:{at}}}")).collect();
    format!("@layer components{{[data-hd-of=\"{most}\"]{{--of:{}}}{all}}}", most.max(1))
}

pub fn reveal(name: &str, how: &str, wait: u32) -> String {
    let Some((name, frames, ease, long, step)) = REVEALS.iter().find(|(known, ..)| *known == name).copied() else {
        return String::new();
    };
    let target = match (step > 0, lettered(name)) {
        (false, _) => ".ot-hd-t",
        (true, false) => ".ot-hd-w",
        (true, true) => ".ot-hd-w>i",
    };
    let root = format!("[data-hd-in=\"{name}-{how}-{wait}\"]");
    let late = if step > 0 { format!("calc({wait}ms + var(--i,0)*{step}ms)") } else { format!("{wait}ms") };
    let frames = format!("@keyframes ot-hd-{name}{{{frames}}}");
    let own = match how {
        "load" => format!("{root} {target}{{animation:ot-hd-{name} {long}s {late} {ease} backwards}}"),
        _ => {
            let span = if how == "scroll" { ["18%", "38%", "22%", "42%"] } else { ["4%", "14%", "14%", "20%"] };
            let range = if step > 0 {
                format!("cover calc({} + var(--i,0)/var(--of,1)*{}) cover calc({} + var(--i,0)/var(--of,1)*{})", span[0], span[1], span[2], span[3])
            } else if how == "scroll" {
                "cover 8% cover 46%".into()
            } else {
                "cover 2% cover 24%".into()
            };
            let ease = if name == "typed" || name == "scramble" { ease } else { "linear" };
            format!("@supports(animation-timeline:view()){{{root} .ot-hd-line{{view-timeline:--ot-hd}}{root} .ot-hd-line {target}{{animation:ot-hd-{name} 1ms {ease} both;animation-timeline:--ot-hd;animation-range:{range}}}}}")
        }
    };
    let mates = match how {
        "load" => format!("{root} :is(.ot-hd-k,.ot-hd-ico){{animation:ot-hd-come .7s {wait}ms {OUT} backwards}}{root} :is(.ot-hd-sub,.ot-hd-lead,.ot-hd-meta,.ot-hd-acts,.ot-hd-aside,.ot-hd-more){{animation:ot-hd-come .8s {}ms {OUT} backwards}}{root} .ot-hd-rest>*+*{{animation-delay:{}ms}}", wait + 380, wait + 480),
        _ => String::new(),
    };
    let come = if mates.is_empty() { "" } else { "@keyframes ot-hd-come{from{opacity:0;translate:0 .75rem}}" };
    let noise = if name == "scramble" && how == "load" {
        format!("{root} .ot-hd-w>i{{position:relative}}{root} .ot-hd-w>i::before{{content:none;position:absolute;inset:0;overflow:hidden;color:var(--hd-t);animation:ot-hd-noise {long}s {late} steps(1) backwards}}")
    } else {
        String::new()
    };
    let glyphs = if noise.is_empty() { "" } else { "@keyframes ot-hd-noise{0%{content:\"#\"}16%{content:\"%\"}32%{content:\"/\"}48%{content:\"&\"}64%{content:\"+\"}80%{content:\"=\"}99%{content:\"-\"}}" };
    let caret = if name == "typed" && how == "load" {
        format!("{root} .ot-hd-t::after{{content:\"\";display:inline-block;width:.06em;height:.82em;margin-inline-start:.08em;vertical-align:-.06em;background:var(--hd-t);opacity:0;animation:ot-hd-wink .7s {wait}ms steps(1) 5}}")
    } else {
        String::new()
    };
    let wink = if caret.is_empty() { "" } else { "@keyframes ot-hd-wink{0%{opacity:1}50%,to{opacity:0}}" };
    format!("{frames}{come}{glyphs}{wink}@layer components{{{MOVES}{{{own}{mates}{noise}{caret}}}}}").replace(" OUT ", &format!(" {OUT} "))
}

pub fn swaps(count: usize, every: f64, look: &str) -> String {
    let count = count.clamp(2, 12);
    let share = 100.0 / count as f64;
    let edge = (0.45 / every * share).min(share * 0.4);
    let (come, go) = match look {
        "fade" => ("opacity:0", "opacity:0"),
        "blur" => ("opacity:0;filter:blur(12px);scale:.96", "opacity:0;filter:blur(12px);scale:1.04"),
        "flip" => ("opacity:0;transform:perspective(6em) rotateX(-90deg)", "opacity:0;transform:perspective(6em) rotateX(90deg)"),
        "drop" => ("opacity:0;translate:0 -105%", "opacity:0;translate:0 105%"),
        _ => ("opacity:0;translate:0 105%", "opacity:0;translate:0 -105%"),
    };
    let look = if ["fade", "blur", "flip", "drop"].contains(&look) { look } else { "roll" };
    let still = "opacity:1;translate:0 0;transform:none;filter:none;scale:1";
    let name = format!("{look}-{count}-{}", format!("{every}").replace('.', "_"));
    let cycle = every * count as f64;
    let wait = |at: usize| at as f64 * every - cycle - edge / 100.0 * cycle;
    let delays: String = (0..count).map(|at| format!("[data-hd-swap=\"{name}\"]>:nth-child({}){{--w:{:.3}s}}", at + 1, wait(at))).collect();
    format!(
        "@keyframes ot-hd-{name}{{0%{{{come};animation-timing-function:{OUT}}}{edge:.3}%,{share:.3}%{{{still};animation-timing-function:cubic-bezier(.5,0,.8,.3)}}{:.3}%,to{{{go}}}}}@layer components{{{MOVES}{{[data-hd-swap=\"{name}\"]>span.ot-hd-turn{{visibility:visible;animation:ot-hd-{name} {cycle:.3}s var(--w) infinite both}}{delays}.ot-hd:is(:hover,:focus-within) .ot-hd-turn{{animation-play-state:paused}}}}}}",
        share + edge
    )
}

pub fn picture(address: &str, key: &str) -> String {
    format!("@layer components{{[data-hd-fill=\"{key}\"]{{background-image:url(\"{address}\")}}}}")
}

pub fn numbers(key: &str, rules: &str) -> String {
    format!("@layer components{{[data-hd-n=\"{key}\"]{{{rules}}}}}")
}
