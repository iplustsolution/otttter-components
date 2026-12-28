pub struct Shape {
    pub point: &'static str,
    pub form: &'static str,
    pub skin: Option<&'static str>,
    pub scrolls: bool,
    pub hover: bool,
    pub beam: bool,
    pub progress: bool,
    pub spy: bool,
    pub hide: bool,
    pub view: Option<(String, f64)>,
}

const BASE: &str = r##"@property --nb-s{syntax:"<number>";inherits:true;initial-value:0}
.ot-nb{--nb-h:4rem;--nb-f:.875rem;--nb-in:cubic-bezier(.22,1,.36,1);--nb-out:cubic-bezier(.4,0,1,1);--nb-line:rgb(28 25 23/.1);--nb-text:#1c1917;--nb-dim:#57534e;--nb-card:#fff;--nb-far:rgb(28 25 23/.3);--nb-shade:rgb(12 10 9/.45)}
@media(prefers-color-scheme:dark){.ot-nb{--nb-line:rgb(255 255 255/.12);--nb-text:#fff;--nb-dim:#a8a29e;--nb-card:#1c1917;--nb-far:#000;--nb-shade:rgb(12 10 9/.62)}}
.ot-nb[data-nb-on~=floating]{--nb-h:3.5rem}.ot-nb[data-nb-size=xs]{--nb-h:2.75rem;--nb-f:.75rem}.ot-nb[data-nb-size=sm]{--nb-h:3.25rem;--nb-f:.8125rem}.ot-nb[data-nb-size=lg]{--nb-h:4.75rem;--nb-f:1rem}.ot-nb[data-nb-size=xl]{--nb-h:5.5rem;--nb-f:1.125rem}
.ot-nb[data-nb-ink]{--nb-ink:#fff;color:var(--nb-ink)}.ot-nb:has(details[open]:not([hidden])){z-index:60}
.ot-nb-bar{position:relative;isolation:isolate;box-sizing:border-box;display:flex;align-items:center;gap:.75rem;height:calc(var(--nb-h) - var(--nb-s)*var(--nb-d,0rem));margin-inline:auto}
.ot-nb-brand{margin-inline-end:auto}.ot-nb-tools{display:flex;flex:none;align-items:center;gap:.375rem}.ot-nb-gate{order:9;flex:none}
.ot-nb-burger{display:grid;place-items:center;width:2.5rem;height:2.5rem;border-radius:999px;color:inherit;-webkit-tap-highlight-color:transparent}.ot-nb-burger::before{content:"";position:fixed;inset:0;z-index:1;visibility:hidden;opacity:0;cursor:default;transition:opacity .2s,visibility .2s}.ot-nb-gate[open]>.ot-nb-burger::before{visibility:visible;opacity:1}
.ot-nb-x{display:grid;place-content:center;gap:5px;width:2.5rem;height:2.5rem;border-radius:999px;transition:background-color .15s}.ot-nb-burger:hover>.ot-nb-x{background:color-mix(in oklab,currentColor 9%,transparent)}.ot-nb-x b{display:block;width:1.25rem;height:2px;border-radius:2px;background:currentColor;transition:translate .28s var(--nb-in),rotate .28s var(--nb-in),opacity .16s,scale .28s var(--nb-in)}
.ot-nb-gate[open] .ot-nb-x{position:relative;z-index:5}.ot-nb-gate[open] .ot-nb-x b:first-child{translate:0 7px;rotate:45deg}.ot-nb-gate[open] .ot-nb-x b:nth-child(2){opacity:0;scale:0 1}.ot-nb-gate[open] .ot-nb-x b:last-child{translate:0 -7px;rotate:-45deg}
.ot-nb-skip{position:absolute;z-index:9;left:1rem;top:.75rem;padding:.5rem 1rem;border-radius:.625rem;background:#0c0a09;color:#fff;font-size:.875rem;font-weight:600;text-decoration:none}.ot-nb-skip:not(:focus){clip-path:inset(50%);width:1px;height:1px;padding:0;overflow:hidden;white-space:nowrap}
.ot-nb-t{color:inherit}.ot-nb-v{display:inline-flex;margin-inline-start:auto;opacity:.6;transition:rotate .22s var(--nb-in)}.ot-nb-v svg{width:.875rem;height:.875rem}.ot-nb-out{display:inline-flex;opacity:.55}.ot-nb-out svg{width:.8rem;height:.8rem}.ot-nb-d>details[open] .ot-nb-v{rotate:180deg}
.ot-nb-d:has(>.ot-nb-p [aria-current])>details>summary{color:var(--o-a-ink,currentColor);font-weight:600}
.ot-nb-body{display:flex;gap:.75rem}.ot-nb-cols{display:grid;flex:1;min-width:0;gap:.125rem .5rem;align-content:start}.ot-nb-set{display:grid;gap:.125rem;align-content:start;min-width:0}.ot-nb-title{margin:0;padding:.5rem .75rem .25rem;font-size:.75rem;font-weight:500;color:var(--nb-dim)}
.ot-nb-l{position:relative;display:flex;align-items:flex-start;gap:.75rem;min-width:0;padding:.5rem .75rem;border-radius:.625rem;color:inherit;text-decoration:none;font-size:.875rem;line-height:1.25rem;transition:background-color .14s}.ot-nb-l:is(:hover,:focus-visible){background:color-mix(in oklab,currentColor 6%,transparent)}.ot-nb-q a:focus-visible{outline-offset:-2px}.ot-nb-l[aria-current]{background:var(--o-a-soft)}.ot-nb-l[aria-disabled]{opacity:.5;pointer-events:none}
.ot-nb-name{display:flex;align-items:center;gap:.5rem;font-weight:500}.ot-nb-l[aria-current] .ot-nb-name{color:var(--o-a-ink)}.ot-nb-note{display:block;margin-top:.125rem;font-size:.8125rem;line-height:1.2rem;color:var(--nb-dim)}
.ot-nb-tile{display:grid;flex:none;place-items:center;width:2.25rem;height:2.25rem;border-radius:.625rem;background:color-mix(in oklab,currentColor 6%,transparent);transition:background-color .18s,color .18s,scale .28s var(--nb-in)}.ot-nb-tile svg{width:1.125rem;height:1.125rem}.ot-nb-l:is(:hover,:focus-visible) .ot-nb-tile{background:var(--o-a-soft);color:var(--o-a-ink);scale:1.05}
.ot-nb-tag{display:inline-flex;width:fit-content;padding:.1rem .45rem;border-radius:99px;background:var(--o-a-soft);color:var(--o-a-ink);font-size:.6875rem;font-weight:600;line-height:1rem}
.ot-nb-promo{display:grid;align-content:start;gap:.375rem;height:100%;box-sizing:border-box;padding:.75rem;border-radius:.75rem;background:color-mix(in oklab,var(--o-a,currentColor) 8%,transparent);color:inherit;text-decoration:none;font-size:.875rem;transition:background-color .18s}.ot-nb-promo:hover{background:color-mix(in oklab,var(--o-a,currentColor) 13%,transparent)}.ot-nb-pic{width:100%;aspect-ratio:16/9;object-fit:cover;border-radius:.5rem}
.ot-nb-foot{display:flex;flex-wrap:wrap;gap:.5rem 1rem;margin-top:.5rem;padding:.625rem .75rem .375rem;border-top:1px solid var(--nb-line);font-size:.8125rem;font-weight:500}.ot-nb-foot>a{display:inline-flex;align-items:center;gap:.375rem;color:inherit;text-decoration:none}.ot-nb-go{display:inline-flex;transition:translate .22s var(--nb-in)}.ot-nb-go svg{width:.875rem;height:.875rem}a:hover>.ot-nb-go{translate:3px 0}
.ot-nb-d a[data-navlink]:has([data-note]){align-items:flex-start}.ot-nb-hot,.ot-nb-now{display:none}
@media(prefers-reduced-motion:reduce){.ot-nb,.ot-nb *,.ot-nb ::before{transition-duration:.01ms!important;transition-delay:0s!important}}
@media print{.ot-nb{position:static!important}.ot-nb-gate,.ot-nb-read{display:none!important}}"##;

const NARROW: &str = r##"@ .ot-nb-menu{display:none;box-sizing:border-box;flex-direction:column;z-index:4;overflow:hidden auto;overscroll-behavior:contain;opacity:0;transition:opacity .13s var(--nb-out),translate .2s var(--nb-out),scale .13s var(--nb-out),display .2s allow-discrete}
@ .ot-nb-gate[open]~.ot-nb-menu{display:flex;opacity:1;translate:none;scale:none;transition-duration:.2s,.36s,.2s,.2s;transition-timing-function:var(--nb-in)}
@ .ot-nb-row{display:grid}@ .ot-nb-row>[data-navlink],@ .ot-nb-d>details>summary{padding:.75rem 1rem;border-radius:.875rem;font-size:1rem}@ .ot-nb-row>a>:not([data-badge])+.ot-nb-out{margin-inline-start:auto}
@ .ot-nb-p{display:grid;grid-template-rows:0fr;visibility:hidden;transition:grid-template-rows .26s var(--nb-in),visibility .26s}@ .ot-nb-d>details[open]+.ot-nb-p{grid-template-rows:1fr;visibility:visible}
@ .ot-nb-q{min-height:0;overflow:hidden;border:0;background:none;color:inherit}@ .ot-nb-body{flex-direction:column;padding:.125rem 0 .5rem .5rem}
@ .ot-nb-find{padding:.5rem}@ .ot-nb-end{display:flex;flex-wrap:wrap;gap:.5rem;margin-top:.5rem;padding:.75rem .5rem .5rem;border-top:1px solid var(--nb-line)}@ .ot-nb-end>*{flex:1}
@[data-nb-lay=split] .ot-nb-row+.ot-nb-row{margin-top:.25rem}
@[data-nb-skin] .ot-nb-menu{background:var(--nb-q,var(--nb-p));color:var(--nb-ink);border-color:var(--nb-line)}@[data-nb-skin] .ot-nb-row :is([data-navlink]:not([aria-current]),summary){color:var(--nb-ink)}"##;

const DROP: &str = r##"@ .ot-nb-menu{position:absolute;inset:calc(100% + .5rem) .5rem auto;border-radius:1.5rem;max-height:calc(var(--nb-view,100dvh) - var(--nb-h) - 1.5rem);translate:0 -.5rem;scale:.98;transform-origin:50% 0}@starting-style{@ .ot-nb-gate[open]~.ot-nb-menu{opacity:0;translate:0 -.5rem;scale:.98}}
@[data-nb-on~=floating] .ot-nb-menu{inset-inline:0}@media(min-width:40rem){@[data-nb-form=drop] .ot-nb-menu{inset-inline:auto .5rem;width:22rem}}"##;

const DRAWER: &str = r##"@ .ot-nb-menu{position:fixed;inset-block:0;inset-inline:auto 0;width:min(21rem,calc(100% - 2.5rem));padding:.5rem .75rem max(1rem,env(safe-area-inset-bottom));border-width:0;border-inline-start-width:1px;border-radius:1.5rem 0 0 1.5rem;translate:var(--nb-off,100%) 0;opacity:1}@starting-style{@ .ot-nb-gate[open]~.ot-nb-menu{translate:var(--nb-off,100%) 0}}
@:dir(rtl){--nb-off:-100%}@:dir(rtl) .ot-nb-menu{border-radius:0 1.5rem 1.5rem 0}@ .ot-nb-end{margin-top:auto}"##;

const FULL: &str = r##"@ .ot-nb-menu{position:fixed;inset:0;padding:.5rem 1.25rem max(1.25rem,env(safe-area-inset-bottom));border:0;border-radius:0;translate:0 -1.25rem}@starting-style{@ .ot-nb-gate[open]~.ot-nb-menu{opacity:0;translate:0 -1.25rem}}
@ .ot-nb-row>[data-navlink],@ .ot-nb-d>details>summary{padding:.75rem .5rem;font-size:1.625rem;line-height:2rem;letter-spacing:-.02em;font-weight:600}@ .ot-nb-end{margin-top:auto}
@media(prefers-reduced-motion:no-preference){@ .ot-nb-gate[open]~.ot-nb-menu .ot-nb-row>*{animation:ot-nb-rise .34s var(--nb-in) backwards}@ .ot-nb-row>:nth-child(2){animation-delay:.03s!important}@ .ot-nb-row>:nth-child(3){animation-delay:.06s!important}@ .ot-nb-row>:nth-child(4){animation-delay:.09s!important}@ .ot-nb-row>:nth-child(n+5){animation-delay:.12s!important}}@keyframes ot-nb-rise{from{opacity:0;transform:translateY(.75rem)}}"##;

const SHEET: &str = r##"@ .ot-nb-gate[open]>.ot-nb-burger::before{background:var(--nb-shade)}@ .ot-nb-gate[open] .ot-nb-x{position:fixed;inset:.625rem .75rem auto auto;color:var(--nb-ink-m,var(--nb-text))}@:dir(rtl) .ot-nb-gate[open] .ot-nb-x{inset:.625rem auto auto .75rem}
@ .ot-nb-top{display:flex;flex:none;align-items:center;min-height:2.75rem;margin:0;padding-inline:1rem;font-size:.875rem;font-weight:500;color:var(--nb-dim)}@[data-nb-skin]{--nb-ink-m:var(--nb-ink)}html:has(@ .ot-nb-gate[open]):not(:has(.ot-nb-view .ot-nb-gate[open])){overflow:hidden}"##;

const WIDE: &str = r##"@ .ot-nb-menu{display:contents;color:inherit}@ :is(.ot-nb-gate,.ot-nb-top){display:none}
@ .ot-nb-row{display:flex;align-items:center;align-self:stretch;isolation:isolate;min-width:0;margin-inline:.5rem auto}@:not([data-nb-lay=center],[data-nb-lay=split]) .ot-nb-bar:has(.ot-nb-row)>.ot-nb-brand{margin-inline-end:0}
@ .ot-nb-row>*{flex:none}@ .ot-nb-row>[data-navlink],@ .ot-nb-d>details>summary{border-radius:999px;padding-inline:.875rem;font-size:var(--nb-f)}@ .ot-nb-d>details>summary{gap:.5rem;padding-inline-end:.625rem}
@ .ot-nb-end{display:flex;flex:none;align-items:center;gap:.5rem}@ .ot-nb-find{flex:0 1 15rem;min-width:0}
@[data-nb-lay=center] .ot-nb-row{position:absolute;inset:0;margin:0;justify-content:center;pointer-events:none}@[data-nb-lay=center] .ot-nb-row>:not(.ot-nb-hot,.ot-nb-now){pointer-events:auto}
@[data-nb-lay=split] .ot-nb-brand{position:absolute;inset:0;width:fit-content;height:fit-content;margin:auto}@[data-nb-lay=split] .ot-nb-row{margin-inline:0 auto}@[data-nb-lay=split] .ot-nb-row[data-nb-second]{margin-inline:auto 0}
@[data-nb-lay=right] .ot-nb-row{margin-inline:auto 0}
@[data-nb-lay=tiers] .ot-nb-bar{flex-wrap:wrap;height:auto;row-gap:0}@[data-nb-lay=tiers] .ot-nb-bar>.ot-nb-brand{margin-inline-end:auto;height:calc(var(--nb-h) - var(--nb-s)*var(--nb-d,0rem))}@[data-nb-lay=tiers] .ot-nb-row{order:10;flex:0 0 100%;height:2.875rem;margin:0;border-top:1px solid var(--nb-line)}
@ .ot-nb-d{align-self:stretch;display:flex;align-items:center}@ .ot-nb-d:not([data-nb-mega]){position:relative}
@ .ot-nb-row>:not(.ot-nb-hot,.ot-nb-now,.ot-nb-d),@ .ot-nb-d:not(:has(>details[open]))>details{position:relative;z-index:2}
@ .ot-nb-d>details[open]>summary::before{content:"";position:fixed;inset:0;z-index:1;cursor:default}@ .ot-nb-d>details[open]>summary>*{position:relative;z-index:2}@ .ot-nb-bar:has(.ot-nb-d>details[open])>:is(.ot-nb-brand,.ot-nb-tools),@ .ot-nb-bar:has(.ot-nb-d>details[open]) .ot-nb-end{z-index:2}
@ .ot-nb-p{display:none;position:absolute;z-index:3;top:calc(100% - .375rem);left:0;box-sizing:border-box;min-width:15rem;max-width:min(24rem,100vw);width:max-content;padding-top:.5rem;opacity:0;translate:0 -6px;scale:.98;transform-origin:2rem 0;transition:opacity .11s var(--nb-out),translate .11s var(--nb-out),scale .11s var(--nb-out),display .11s allow-discrete}@:is([data-nb-lay=tiers]) .ot-nb-p{top:calc(100% - .125rem)}
@ .ot-nb-d[data-nb-mega]>.ot-nb-p{inset-inline:0;margin-inline:auto;width:fit-content;max-width:min(100%,64rem);transform-origin:50% 0}
@:is([data-nb-lay=right]) .ot-nb-d:not([data-nb-mega])>.ot-nb-p,@ .ot-nb-row[data-nb-second] .ot-nb-d:not([data-nb-mega])>.ot-nb-p{left:auto;right:0;transform-origin:calc(100% - 2rem) 0}
@ .ot-nb-d>details[open]+.ot-nb-p{display:block;opacity:1;translate:none;scale:none;transition-duration:.18s;transition-timing-function:var(--nb-in)}@starting-style{@ .ot-nb-d>details[open]+.ot-nb-p{opacity:0;translate:0 -6px;scale:.98}}
@ .ot-nb-q{max-height:calc(var(--nb-view,100dvh) - var(--nb-h) - 1.5rem);overflow:hidden auto;overscroll-behavior:contain;padding:.375rem;border-radius:1rem;box-shadow:inset 0 1px 0 rgb(255 255 255/.06),0 1px 2px rgb(28 25 23/.08),0 14px 28px -14px rgb(28 25 23/.2),0 40px 72px -28px var(--nb-far)}
@ .ot-nb-cols[data-cols="2"]{grid-template-columns:repeat(2,minmax(11rem,1fr))}@ .ot-nb-cols[data-cols="3"]{grid-template-columns:repeat(3,minmax(10rem,1fr))}@ .ot-nb-cols[data-cols="4"]{grid-template-columns:repeat(4,minmax(9rem,1fr))}@ .ot-nb-side{flex:0 0 15rem}
@[data-nb-skin] .ot-nb-q{background:var(--nb-q,var(--nb-p));color:var(--nb-ink);border-color:var(--nb-line)}
@:is([data-nb-skin],[data-nb-ink]) .ot-nb-row>[data-navlink]:not([aria-current]),@:is([data-nb-skin],[data-nb-ink]) .ot-nb-d:not(:has(>.ot-nb-p [aria-current]))>details>summary{color:var(--nb-ink)}@[data-nb-ink] .ot-nb-row>[aria-current]{color:var(--nb-ink)}
@supports(anchor-scope:all){@ .ot-nb-row{anchor-scope:--ot-nb-hot,--ot-nb-now}
@ .ot-nb-row>a[aria-current][class*="aria-[current]:bg-[color:var(--o-a-soft"],@:not([data-nb-mark=pill],[data-nb-mark=box]) .ot-nb-row>a[aria-current],@ .ot-nb-d:has(>.ot-nb-p [aria-current])>details>summary{anchor-name:--ot-nb-now}
@ .ot-nb-row>a[class~="hover:bg-stone-900/[0.05]"]:not([aria-current]):is(:hover,:focus-visible),@ .ot-nb-d>details>summary:is(:hover,:focus-visible),@ .ot-nb-d>details[open]>summary{anchor-name:--ot-nb-hot}
@ .ot-nb-row>a[aria-current][class*="aria-[current]:bg-[color:var(--o-a-soft"]:is(:hover,:focus-visible),@ .ot-nb-d:has(>.ot-nb-p [aria-current])>details:is([open],:hover)>summary{anchor-name:--ot-nb-now,--ot-nb-hot}
@ :is(.ot-nb-hot,.ot-nb-now){position:absolute;z-index:0;pointer-events:none;border-radius:999px;opacity:1;top:anchor(var(--nb-a) top);left:anchor(var(--nb-a) left);width:anchor-size(var(--nb-a) width);height:anchor-size(var(--nb-a) height);transition:left .32s var(--nb-in),width .32s var(--nb-in),top .32s var(--nb-in),opacity .16s}
@ .ot-nb-hot{--nb-a:--ot-nb-hot;background:color-mix(in oklab,currentColor 7%,transparent)}@ .ot-nb-now{--nb-a:--ot-nb-now;background:var(--o-a-soft)}
@ .ot-nb-row:has(>a:is(:hover,:focus-visible),>.ot-nb-d>details>summary:is(:hover,:focus-visible),>.ot-nb-d>details[open])>.ot-nb-hot,@ .ot-nb-row:has(>a[aria-current],>.ot-nb-d>.ot-nb-p [aria-current])>.ot-nb-now{display:block}@starting-style{@ .ot-nb-row>:is(.ot-nb-hot,.ot-nb-now){opacity:0}}
@:not([data-nb-mark=none]) .ot-nb-row>a[class~="hover:bg-stone-900/[0.05]"]:hover,@:not([data-nb-mark=none]) .ot-nb-row summary:hover,@:not([data-nb-mark=none]) .ot-nb-row>a[aria-current][class*="aria-[current]:bg-[color:var(--o-a-soft"]{background-color:transparent}
@[data-nb-mark=box] :is(.ot-nb-hot,.ot-nb-now){border-radius:.625rem}
@:is([data-nb-mark=line],[data-nb-mark=top],[data-nb-mark=glow]) .ot-nb-now{height:2px;border-radius:2px;background:var(--o-a);scale:.76 1}@[data-nb-mark=line] .ot-nb-now{top:auto;bottom:-1px}@:is([data-nb-mark=top],[data-nb-mark=glow]) .ot-nb-now{top:0}@[data-nb-lay=tiers]:is([data-nb-mark=top],[data-nb-mark=glow]) .ot-nb-now{top:auto;bottom:2.75rem}
@[data-nb-ink]:is([data-nb-mark=pill],[data-nb-mark=box]) .ot-nb-now{background:color-mix(in oklab,var(--nb-ink) 16%,transparent)}
@[data-nb-mark=glow] .ot-nb-now{box-shadow:0 0 12px 1px var(--o-a)}@[data-nb-mark=glow] .ot-nb-now::after{content:"";position:absolute;inset:2px -10% auto;height:calc(var(--nb-h)*.62);background:radial-gradient(50% 100% at 50% 0,color-mix(in oklab,var(--o-a) 34%,transparent),transparent)}
@[data-nb-mark=dot] .ot-nb-now{top:calc(anchor(--ot-nb-now bottom) - .3rem);left:calc(anchor(--ot-nb-now center) - .15625rem);width:.3125rem;height:.3125rem;background:var(--o-a)}}
@media(forced-colors:active){@ .ot-nb-now{outline:2px solid Highlight;outline-offset:-2px}}"##;

const HOVER: &str = r##"@media(hover:hover){@ .ot-nb-d:is(:hover)>.ot-nb-p{display:block;opacity:1;translate:none;scale:none;transition-duration:.18s;transition-delay:.07s;transition-timing-function:var(--nb-in)}@starting-style{@ .ot-nb-d:is(:hover)>.ot-nb-p{opacity:0;translate:0 -6px;scale:.98}}@ .ot-nb-d:not(:hover)>.ot-nb-p{transition-delay:.09s}@ .ot-nb-row:has(>.ot-nb-d:hover)>.ot-nb-d:not(:hover)>.ot-nb-p{display:none;transition:none}}"##;

const SCROLLS: &str = r##"@keyframes ot-nb-s{to{--nb-s:1}}@supports(animation-timeline:scroll()){.ot-nb:is([data-nb-on~=over],[data-nb-on~=shrink],[data-nb-on~=island]){animation:ot-nb-s linear both;animation-timeline:scroll();animation-range:0 6rem}}
@supports not (animation-timeline:scroll()){.ot-nb[data-nb-on~=over]{--nb-s:1}}
.ot-nb:is([data-nb-on~=over],[data-nb-on~=shrink],[data-nb-on~=island]){margin-bottom:calc(var(--nb-m,0rem) + var(--nb-s)*(var(--nb-d,0rem) - var(--nb-i,0rem)))}.ot-nb[data-nb-on~=shrink]{--nb-d:.75rem}.ot-nb[data-nb-on~=shrink] .ot-nb-brand{transform-origin:0 50%;scale:calc(1 - var(--nb-s)*.1)}
.ot-nb[data-nb-on~=over]{--nb-m:calc(-1*var(--nb-h));--nb-ink:color-mix(in oklab,#fff calc((1 - var(--nb-s))*100%),var(--nb-text))}.ot-nb[data-nb-on~=over][data-nb-on~=floating]{--nb-m:calc(-1*var(--nb-h) - .75rem)}
.ot-nb[data-nb-on~=over]:not([data-nb-on~=floating],[data-nb-on~=island])::before,.ot-nb[data-nb-on~=over]:is([data-nb-on~=floating],[data-nb-on~=island])>.ot-nb-bar::before{content:"";position:absolute;inset:0;z-index:-1;border-radius:inherit;opacity:var(--nb-s);background:color-mix(in oklab,var(--nb-p,var(--nb-card)) 84%,transparent);-webkit-backdrop-filter:blur(18px) saturate(1.6);backdrop-filter:blur(18px) saturate(1.6);box-shadow:0 1px 0 var(--nb-line),0 18px 40px -26px var(--nb-far);pointer-events:none}
.ot-nb[data-nb-on~=island]{--nb-i:.625rem;padding-top:calc(var(--nb-s)*.625rem);pointer-events:none}.ot-nb[data-nb-on~=island]>*{pointer-events:auto}.ot-nb[data-nb-on~=island]>.ot-nb-bar{max-width:min(100%,calc(100% + (64rem - 100%)*var(--nb-s)));width:calc(100% - var(--nb-s)*1.25rem);border-radius:calc(var(--nb-s)*1.75rem);border-color:color-mix(in oklab,var(--nb-line) calc(var(--nb-s)*100%),transparent);box-shadow:0 18px 40px -22px color-mix(in oklab,var(--nb-far) calc(var(--nb-s)*100%),transparent)}"##;

const HIDE: &str = r##".ot-nb[data-nb-on~=hide]{transition:translate .34s var(--nb-in)}.ot-nb[data-nb-hid]:not(:has(details[open]:not([hidden]),:focus-visible)){translate:0 calc(-100% - 1.5rem);transition:translate .24s var(--nb-out)}"##;

const BEAM: &str = r##"@property --nb-t{syntax:"<angle>";inherits:false;initial-value:0deg}@keyframes ot-nb-t{to{--nb-t:360deg}}.ot-nb-beam{position:absolute;inset:-1px;z-index:0;padding:1.5px;border-radius:inherit;pointer-events:none;background:conic-gradient(from var(--nb-t),transparent 62%,var(--o-a) 82%,color-mix(in oklab,var(--o-a) 40%,#fff) 92%,transparent);-webkit-mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0)}@media(prefers-reduced-motion:no-preference){.ot-nb-beam{animation:ot-nb-t 5s linear infinite}}"##;

const READ: &str = r##".ot-nb-read{display:none}@supports(animation-timeline:scroll()){.ot-nb-read{display:block;position:absolute;inset:auto 0 -1px;height:2px;background:var(--o-a);transform-origin:0 50%;pointer-events:none;animation:ot-nb-r linear both;animation-timeline:scroll()}.ot-nb-read:dir(rtl){transform-origin:100% 50%}.ot-nb[data-nb-on~=floating] .ot-nb-read{inset-inline:2.25rem}}@keyframes ot-nb-r{from{transform:scaleX(0)}to{transform:scaleX(1)}}"##;

const SPY: &str = r##"html:has(.ot-nb[data-nb-on~=spy]){scroll-padding-top:5.5rem}.ot-nb[data-nb-on~=spy] .ot-nb-row{scroll-target-group:auto}.ot-nb-scroll:has([data-nb-on~=spy]){scroll-padding-top:5rem}@media(prefers-reduced-motion:no-preference){html:has(.ot-nb[data-nb-on~=spy]),.ot-nb-scroll:has([data-nb-on~=spy]){scroll-behavior:smooth}}
@supports selector(a:target-current){@ .ot-nb-row>a[data-navlink]:target-current{color:var(--o-a-ink);font-weight:600;background:var(--o-a-soft)}}"##;

const NOTICE: &str = r##".ot-nb-n{display:grid;grid-template-rows:1fr;transition:grid-template-rows .3s cubic-bezier(.22,1,.36,1),opacity .2s,visibility .3s}.ot-nb-n[data-gone]{grid-template-rows:0fr;opacity:0;visibility:hidden}.ot-nb-clip{min-height:0;overflow:hidden}
.ot-nb-strip{position:relative;display:flex;align-items:center;justify-content:center;min-height:2.5rem;box-sizing:border-box;padding:.5rem 3rem;font-size:.8125rem;line-height:1.25rem;font-weight:500;text-align:center;background-image:radial-gradient(34rem 7rem at 50% 130%,color-mix(in oklab,var(--o-a) 46%,transparent),transparent)}.ot-nb-say{display:inline-flex;align-items:center;gap:.5rem;color:inherit;text-decoration:none;border-radius:.375rem}
.ot-nb-shut{position:absolute;inset-inline-end:.5rem;top:50%;translate:0 -50%;display:grid;place-items:center;width:2rem;height:2rem;border:0;border-radius:99px;background:none;color:inherit;opacity:.75;cursor:pointer;transition:opacity .14s,background-color .14s}.ot-nb-shut:hover{opacity:1;background:color-mix(in oklab,currentColor 14%,transparent)}.ot-nb-shut svg{width:1rem;height:1rem}@media(prefers-reduced-motion:reduce){.ot-nb-n{transition:none}}@media print{.ot-nb-n{display:none}}"##;

const VIEW: &str = r##".ot-nb-view{position:relative;contain:layout;overflow:hidden;width:100%;border-radius:1.25rem;border:1px solid rgb(120 113 108/.22);box-sizing:border-box}.ot-nb-scroll{height:var(--nb-view);overflow:hidden auto;overscroll-behavior:auto;scrollbar-width:thin;outline-offset:-2px}"##;

const PAINT: &str = r##".ot-nb[data-nb-skin]:not([data-nb-on~=floating],[data-nb-on~=island],[data-nb-on~=over]),.ot-nb[data-nb-skin]:is([data-nb-on~=floating],[data-nb-on~=island]):not([data-nb-on~=over])>.ot-nb-bar{background:var(--nb-p);border-color:var(--nb-line);box-shadow:var(--nb-w,none)}.ot-nb[data-nb-skin]:not([data-nb-on~=over]){color:var(--nb-ink)}.ot-nb[data-nb-dark]{--nb-dim:color-mix(in oklab,var(--nb-ink) 72%,transparent);--o-a-ink:color-mix(in oklab,var(--o-a) 62%,#fff);--o-a-soft:color-mix(in oklab,var(--o-a) 26%,transparent)}.ot-nb[data-nb-skin] .ot-nb-q a[data-navlink]:not([aria-current]){color:inherit}.ot-nb[data-nb-skin] :is([data-badge],.ot-nb-tag){background:color-mix(in oklab,var(--nb-ink) 16%,transparent);color:var(--nb-ink)}"##;

const SKINS: [(&str, &str); 10] = [
    ("glow", r##".ot-nb[data-nb-skin=glow]{--nb-p:#fff;--nb-ink:#292524;--nb-line:color-mix(in oklab,var(--o-a) 34%,transparent);--nb-w:0 14px 44px -18px var(--o-a)}@media(prefers-color-scheme:dark){.ot-nb[data-nb-skin=glow]{--nb-p:#12100e;--nb-ink:#e7e5e4}}"##),
    ("neon", r##".ot-nb[data-nb-skin=neon]{--nb-p:#0b0716;--nb-ink:#f5e8ff;--nb-line:color-mix(in oklab,var(--o-a) 62%,transparent);--nb-w:0 0 26px -6px var(--o-a),inset 0 0 22px -12px var(--o-a)}.ot-nb[data-nb-skin=neon] .ot-nb-brand{text-shadow:0 0 14px var(--o-a)}"##),
    ("aurora", r##".ot-nb[data-nb-skin=aurora]{--nb-p:radial-gradient(50% 180% at 8% 0,rgb(56 189 248/.34),transparent),radial-gradient(46% 200% at 92% 0,rgb(168 85 247/.4),transparent),radial-gradient(40% 160% at 52% 120%,rgb(52 211 153/.26),transparent),#0b1020;--nb-q:#0f1530;--nb-ink:#eef2ff;--nb-line:rgb(199 210 254/.2)}"##),
    ("holo", r##".ot-nb[data-nb-skin=holo]{--nb-p:linear-gradient(100deg,#fde4f1,#e0e7ff 28%,#d5f6ee 56%,#fff1cf 80%,#fde4f1);--nb-q:#fbfaff;--nb-ink:#1e1b2e;--nb-dim:#57536b;--nb-line:rgb(99 102 241/.26);--nb-w:inset 0 1px 0 #fff,0 14px 34px -22px rgb(99 102 241/.7);--o-a-ink:#5b21b6;--o-a-soft:rgb(255 255 255/.72)}.ot-nb[data-nb-skin=holo] .ot-nb-q{--o-a-soft:rgb(124 58 237/.12)}"##),
    ("clay", r##".ot-nb[data-nb-skin=clay]{--nb-p:#fff1e6;--nb-ink:#5b2c12;--nb-dim:#85492a;--nb-line:transparent;--nb-w:inset 0 2px 3px #fff,inset 0 -5px 10px rgb(194 65 12/.14),0 18px 34px -20px rgb(124 45 18/.55);--o-a-ink:#9a3412;--o-a-soft:rgb(234 88 12/.15)}"##),
    ("raised", r##".ot-nb[data-nb-skin=raised]{--nb-p:linear-gradient(#fff,#ececea);--nb-q:#fafaf9;--nb-ink:#292524;--nb-line:rgb(28 25 23/.16);--nb-w:inset 0 1px 0 #fff,inset 0 -3px 0 rgb(28 25 23/.09),0 8px 18px -12px rgb(28 25 23/.5)}@media(prefers-color-scheme:dark){.ot-nb[data-nb-skin=raised]{--nb-p:linear-gradient(#34302d,#1c1917);--nb-q:#1c1917;--nb-ink:#f5f5f4;--nb-line:rgb(255 255 255/.14);--nb-w:inset 0 1px 0 rgb(255 255 255/.14),inset 0 -3px 0 rgb(0 0 0/.4),0 8px 18px -10px #000}}"##),
    ("cyber", r##".ot-nb[data-nb-skin=cyber]{--nb-p:repeating-linear-gradient(90deg,color-mix(in oklab,var(--o-a) 9%,transparent) 0 1px,transparent 1px 28px),#070d10;--nb-q:#0a1216;--nb-ink:#d7fbf6;--nb-line:color-mix(in oklab,var(--o-a) 58%,transparent);--nb-w:0 0 24px -10px var(--o-a)}.ot-nb[data-nb-skin=cyber] .ot-nb-brand{text-transform:uppercase;letter-spacing:.12em}.ot-nb[data-nb-skin=cyber] :is([data-navlink],.ot-nb-now,.ot-nb-hot,.ot-nb-bar,.ot-nb-q,.ot-nb-l){border-radius:3px}"##),
    ("crystal", r##".ot-nb[data-nb-skin=crystal]{--nb-p:linear-gradient(115deg,rgb(255 255 255/.86),rgb(224 242 254/.72) 46%,rgb(255 255 255/.9));--nb-q:#fff;--nb-ink:#1c2733;--nb-line:rgb(125 180 220/.45);--nb-w:inset 0 1px 0 #fff,inset 0 -1px 0 rgb(186 230 253/.7),0 20px 44px -28px rgb(14 116 144/.7)}@media(prefers-color-scheme:dark){.ot-nb[data-nb-skin=crystal]{--nb-p:linear-gradient(115deg,rgb(30 41 59/.88),rgb(12 74 110/.7) 46%,rgb(15 23 42/.9));--nb-q:#121b2b;--nb-ink:#e0f2fe;--nb-line:rgb(125 211 252/.28);--nb-w:inset 0 1px 0 rgb(255 255 255/.16),0 20px 44px -28px #000}}"##),
    ("terminal", r##".ot-nb[data-nb-skin=terminal]{--nb-p:#07130b;--nb-ink:#a7f3c0;--nb-line:rgb(74 222 128/.34)}.ot-nb[data-nb-skin=terminal] :is(.ot-nb-bar,.ot-nb-menu){font-family:ui-monospace,SFMono-Regular,Menlo,monospace}.ot-nb[data-nb-skin=terminal] .ot-nb-brand::before{content:"$ ";opacity:.6}.ot-nb[data-nb-skin=terminal] :is([data-navlink],.ot-nb-now,.ot-nb-hot,.ot-nb-q,.ot-nb-l){border-radius:4px}"##),
    ("sketch", r##".ot-nb[data-nb-skin=sketch]{--nb-p:#fffdf5;--nb-ink:#292524;--nb-dim:#57534e;--nb-line:#292524;--o-a-soft:rgb(250 204 21/.34);--o-a-ink:#1c1917}.ot-nb[data-nb-skin=sketch]:is([data-nb-on~=floating])>.ot-nb-bar,.ot-nb[data-nb-skin=sketch] .ot-nb-q{border-width:2px;border-radius:255px 18px 225px 18px/18px 225px 18px 255px}.ot-nb[data-nb-skin=sketch] .ot-nb-q{border-radius:1.1rem 1.6rem 1.2rem 1.5rem/1.5rem 1.1rem 1.6rem 1.2rem}.ot-nb[data-nb-skin=sketch] :is(.ot-nb-now,.ot-nb-hot){border-radius:60% 40% 55% 45%/70% 50% 60% 40%}"##),
];

fn from(point: &str) -> Option<&'static str> {
    [("sm", "40rem"), ("md", "48rem"), ("lg", "64rem"), ("xl", "80rem")].into_iter().find(|(name, _)| *name == point).map(|(_, size)| size)
}

pub fn sheet(shape: &Shape) -> String {
    let me = format!(".ot-nb[data-nb-at={}]", shape.point);
    let own = |css: &str| {
        let mut out = String::with_capacity(css.len() * 2);
        let mut rest = css;
        while let Some(at) = rest.find('@') {
            let (before, after) = rest.split_at(at);
            out.push_str(before);
            let rule = after[1..].starts_with(|c: char| c.is_ascii_lowercase());
            out.push_str(if rule { "@" } else { &me });
            rest = &after[1..];
        }
        out + rest
    };
    let form = match shape.form {
        "drawer" => [DRAWER, SHEET].concat(),
        "full" => [FULL, SHEET].concat(),
        _ => DROP.to_string(),
    };
    let narrow = own(&[NARROW, &form].concat());
    let wide = own(&[WIDE, if shape.hover { HOVER } else { "" }, if shape.spy { SPY } else { "" }].concat());
    let mut out = String::from(BASE);
    match (shape.point, from(shape.point)) {
        (_, Some(size)) => {
            out.push_str(&format!("@media(width < {size}){{{narrow}}}@media(width >= {size}){{{wide}}}"));
        }
        ("never", _) => out.push_str(&wide),
        _ => out.push_str(&narrow),
    }
    for (on, css) in [(shape.scrolls, SCROLLS), (shape.hide, HIDE), (shape.beam, BEAM), (shape.progress, READ), (shape.skin.is_some(), PAINT)] {
        if on {
            out.push_str(css);
        }
    }
    if let Some((_, css)) = SKINS.iter().find(|(name, _)| Some(*name) == shape.skin) {
        out.push_str(css);
    }
    out.push_str(NOTICE);
    if let Some((uid, height)) = &shape.view {
        out.push_str(VIEW);
        out.push_str(&format!(".ot-nb-u{uid}{{--nb-view:{height}rem}}"));
    }
    crate::kit::tick::themed(&out)
}
