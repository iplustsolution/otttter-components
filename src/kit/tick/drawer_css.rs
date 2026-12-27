use super::drawer::Edge;

#[derive(Clone, Copy, Debug, Default)]
pub struct Wants {
    pub live: bool,
    pub page: bool,
    pub levels: bool,
    pub snaps: bool,
    pub push: bool,
    pub sheet: bool,
    pub peek: bool,
    pub skin: Option<&'static str>,
    pub edge: Edge,
    pub ask: bool,
    pub bones: bool,
    pub cover: bool,
    pub resize: bool,
    pub inside: bool,
}

const HEAD: &str = "@layer theme,base,components,utilities;@layer components{@layer dw-base,dw-side,dw-more,dw-calm;";

const BASE: &str = r#"@layer dw-base{
.ot-dw{--dw-p:color-mix(in oklab,#fff,#1f1c1a var(--dw-d));--dw-ink:color-mix(in oklab,#1c1917,#fafaf9 var(--dw-d));--dw-soft:color-mix(in oklab,#57534e,#b5aea8 var(--dw-d));--dw-line:color-mix(in oklab,rgb(28 25 23/.1),rgb(255 255 255/.11) var(--dw-d));--dw-wash:color-mix(in oklab,rgb(28 25 23/.055),rgb(255 255 255/.08) var(--dw-d));--dw-top:color-mix(in oklab,#fff,rgb(255 255 255/.07) var(--dw-d));--dw-s1:color-mix(in oklab,rgb(28 25 23/.07),rgb(0 0 0/.4) var(--dw-d));--dw-s2:color-mix(in oklab,rgb(28 25 23/.22),rgb(0 0 0/.7) var(--dw-d));--dw-red:color-mix(in oklab,#b91c1c,#fca5a5 var(--dw-d));
--dw-far:0 0 0 1px var(--dw-line),0 1px 2px var(--dw-s1),0 12px 28px -12px var(--dw-s1),0 32px 80px -24px var(--dw-s2);--dw-in:.46s;--dw-out:.24s;--dw-ease:cubic-bezier(.32,.72,0,1);--dw-go:cubic-bezier(.4,0,1,1);
box-sizing:border-box;position:fixed;inset:0;z-index:80;display:none;width:100%;height:100%;max-width:none;max-height:none;margin:0;padding:0;border:0;overflow:clip;background:none;color:var(--dw-ink);outline:none;text-align:start;-webkit-tap-highlight-color:transparent}
@supports(transition-timing-function:linear(0,1)){.ot-dw{--dw-ease:linear(0,.075 5%,.228 10%,.391 15%,.537 20%,.658 25%,.751 30%,.822 35%,.874 40%,.912 45%,.939 50%,.971 60%,.987 70%,.995 80%,1)}}
.ot-dw:is(:popover-open,[data-open=true]){display:flex}
.ot-dw::backdrop{background:none}
.ot-dw-own::backdrop{opacity:0}.ot-dw-own:popover-open::backdrop{opacity:1}
.ot-dw-panel{position:relative;flex:none;display:flex;flex-direction:column;box-sizing:border-box;min-width:0;background:var(--dw-p);font-size:.875rem;line-height:1.5rem;box-shadow:var(--dw-far);translate:calc(var(--dw-x,0)*1px) calc(var(--dw-y,0)*1px);pointer-events:auto;outline:none}
.ot-dw-panel::after{content:"";position:absolute;background:inherit;pointer-events:none}
.ot-dw:not(:popover-open,[data-open=true],[data-page],[data-peek])>.ot-dw-panel{translate:var(--dw-cx,0px) var(--dw-cy,0px)}
.ot-dw-in{position:relative;flex:1 1 auto;display:flex;flex-direction:column;min-width:0;min-height:0;overflow:hidden;overflow:clip;border-radius:inherit}
.ot-dw :where(h2,p,ul,li){margin:0;padding:0;list-style:none}.ot-dw-in :where(button,label){-webkit-tap-highlight-color:transparent}
.ot-dw-shade{position:absolute;inset:0;background:color-mix(in oklab,rgb(12 10 9/.45),rgb(12 10 9/.64) var(--dw-d));opacity:var(--dw-dim,1);touch-action:none;overscroll-behavior:contain}
.ot-dw-shade>button{position:absolute;inset:0;width:100%;height:100%;padding:0;border:0;background:none;opacity:0;cursor:default}
.ot-dw-blur{-webkit-backdrop-filter:blur(6px);backdrop-filter:blur(6px)}
.ot-dw-own>.ot-dw-shade{background:none}
.ot-dw:not(:popover-open,[data-open=true])>.ot-dw-shade{opacity:0}
.ot-dw-sr{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);outline:none}
.ot-dw-head{position:relative;z-index:1;flex:none;display:flex;align-items:flex-start;gap:.875rem;padding:1.125rem 1.25rem .875rem}
.ot-dw-icon{display:grid;place-items:center;flex:none;width:2.5rem;height:2.5rem;border-radius:.75rem;box-shadow:inset 0 0 0 1px color-mix(in oklab,currentColor 10%,transparent)}.ot-dw-icon svg{width:1.25rem;height:1.25rem}
.ot-dw-words{flex:1 1 0;min-width:0;align-self:center;overflow-wrap:anywhere}
.ot-dw-line{display:flex;flex-wrap:wrap;align-items:center;gap:0 .5rem;min-width:0}
.ot-dw-title{min-width:0;font-size:1.0625rem;line-height:1.5rem;font-weight:600;letter-spacing:-.014em;color:var(--dw-ink);text-wrap:balance}
.ot-dw-eyebrow{font-size:.75rem;line-height:1.125rem;font-weight:500;color:var(--dw-soft)}
.ot-dw-text{margin-top:.125rem;font-size:.875rem;line-height:1.375rem;color:var(--dw-soft);text-wrap:pretty}
.ot-dw .ot-dw-text{margin-top:.125rem}
.ot-dw-badge{flex:none;padding:0 .4375rem;border-radius:99px;background:var(--dw-wash);color:var(--dw-soft);font-size:.75rem;line-height:1.25rem;font-weight:500;font-variant-numeric:tabular-nums}
.ot-dw-tools{flex:none;display:flex;align-items:center;gap:.125rem;margin:-.25rem -.5rem -.25rem auto}
.ot-dw-count{padding-inline:.375rem;color:var(--dw-soft);font-size:.8125rem;font-variant-numeric:tabular-nums;white-space:nowrap}
.ot-dw-x{position:relative;flex:none;display:grid;place-items:center;box-sizing:border-box;width:2.25rem;height:2.25rem;padding:0;border:0;border-radius:.625rem;background:none;color:var(--dw-soft);cursor:pointer;transition:background-color .16s,color .16s,scale .16s}
.ot-dw-x svg{width:1.125rem;height:1.125rem;transition:rotate .3s var(--dw-ease),scale .2s}.ot-dw-x:hover{background:var(--dw-wash);color:var(--dw-ink)}.ot-dw-x:active{scale:.92}
.ot-dw-close:hover svg{rotate:90deg}.ot-dw-prev{margin:-.25rem 0 -.25rem -.5rem}.ot-dw-prev:hover svg{translate:-2px 0}
.ot-dw-x:disabled{opacity:.35;cursor:default;background:none;scale:1}
.ot-dw-x>input{position:absolute;inset:0;width:100%;height:100%;margin:0;opacity:0;cursor:pointer}
.ot-dw-in :is(button,a,input):focus-visible,.ot-dw-x:has(:focus-visible){outline:2px solid var(--dw-ink);outline-offset:2px}.ot-dw-x>input:focus-visible{outline:none}
.ot-dw-bar{position:relative;z-index:1;flex:none;padding:0 1.25rem .75rem}
.ot-dw-body{flex:1 1 auto;min-width:0;min-height:0;overflow-x:hidden;overflow-y:auto;overscroll-behavior:contain;padding:.25rem 1.25rem 1.25rem;color:color-mix(in oklab,var(--dw-ink) 82%,var(--dw-p));outline-offset:-2px}
.ot-dw-body:empty{display:none}.ot-dw-in>.ot-dw-body:first-child{padding-top:1.25rem}
.ot-dw-body[data-newest]{display:flex;flex-direction:column-reverse}.ot-dw-body[data-newest]>div{flex:none;min-width:0}
.ot-dw-foot{position:relative;z-index:1;flex:none;display:flex;flex-wrap:wrap;align-items:center;justify-content:flex-end;gap:.625rem;margin-top:auto;padding:.875rem 1.25rem calc(1rem + env(safe-area-inset-bottom,0px))}
.ot-dw-foot>:is(button,a):not(.ot-dw-reset){flex:1 1 auto}.ot-dw-foot>:is(button,a):not(.w-full,.ot-dw-reset){max-width:max(12rem,(34rem - 100%)*999)}
.ot-dw-note{flex:1 1 9rem;min-width:0;color:var(--dw-soft);font-size:.8125rem;line-height:1.25rem}.ot-dw-note:has(+*+*){flex-basis:100%}
.ot-dw-reset{flex:none;margin-inline:-.5rem auto;padding:.375rem .5rem;border:0;border-radius:.5rem;background:none;color:var(--dw-soft);font:inherit;font-weight:500;cursor:pointer;transition:color .16s,background-color .16s}.ot-dw-reset:hover{color:var(--dw-ink);background:var(--dw-wash)}
.ot-dw-error{flex:1 0 100%;display:flex;gap:.5rem;color:var(--dw-red);font-size:.8125rem;line-height:1.25rem;font-weight:500}.ot-dw-error svg{flex:none;width:1rem;height:1rem;margin-top:.125rem}
.ot-dw-kbd{margin-inline-start:.25rem;font:inherit;font-size:.8em;opacity:.7}
.ot-dw-yes:disabled{opacity:.5;cursor:default}.ot-dw-yes[aria-busy]:disabled{opacity:.88;cursor:progress}
.ot-dw-spin{width:1em;height:1em;margin-inline-end:.375rem;border:2px solid;border-right-color:transparent;border-radius:50%;animation:ot-dw-turn .8s linear infinite}
.ot-dw-grip{position:relative;z-index:2;flex:none;align-self:center;display:none;width:6rem;height:1.375rem;margin:0 auto -.625rem;padding:0;border:0;border-radius:.5rem;background:none;cursor:grab;touch-action:none}
.ot-dw-grip::before{content:"";position:absolute;top:.5rem;left:50%;width:2.25rem;height:.3125rem;border-radius:9px;background:color-mix(in oklab,var(--dw-ink) 20%,transparent);translate:-50% 0;transition:width .25s var(--dw-ease),background-color .2s}
.ot-dw-grip:is(:hover,:focus-visible)::before,.ot-dw[data-pull] .ot-dw-grip::before{width:3rem;background:color-mix(in oklab,var(--dw-ink) 38%,transparent)}
.ot-dw-head::after,.ot-dw-bar::after,.ot-dw-foot::before{content:"";position:absolute;inset-inline:0;height:.75rem;opacity:0;pointer-events:none}
.ot-dw-head::after,.ot-dw-bar::after{top:100%;border-top:1px solid var(--dw-line);background:linear-gradient(color-mix(in oklab,var(--dw-s1) 60%,transparent),transparent)}
.ot-dw-foot::before{bottom:100%;border-bottom:1px solid var(--dw-line);background:linear-gradient(transparent,color-mix(in oklab,var(--dw-s1) 60%,transparent))}
.ot-dw-head:has(+.ot-dw-bar)::after{display:none}
@supports not(animation-timeline:scroll()){.ot-dw-foot::before{opacity:1;background:none}}
@supports(animation-timeline:scroll()){.ot-dw-in{timeline-scope:--ot-dw-y}.ot-dw-body{scroll-timeline:--ot-dw-y block}
.ot-dw-head::after,.ot-dw-bar::after{animation:ot-dw-seen linear both;animation-timeline:--ot-dw-y;animation-range:0 1rem}.ot-dw-foot::before{animation:ot-dw-gone linear both;animation-timeline:--ot-dw-y;animation-range:calc(100% - 1rem) 100%}}
.ot-dw-sig{position:absolute;width:0;height:0;overflow:hidden}.ot-dw[data-open=true]:not(:popover-open)+.ot-dw-sig{animation:ot-dw-mark 1ms .12s}
.ot-dw-n0,.ot-dw-n1{position:absolute;width:0;height:0;overflow:hidden}.ot-dw-panel:has(:popover-open)>.ot-dw-n1,.ot-dw-panel:not(:has(:popover-open))>.ot-dw-n0{animation:ot-dw-mark 1ms}
@media(prefers-reduced-motion:no-preference){
.ot-dw{transition:display var(--dw-out) allow-discrete,overlay var(--dw-out) allow-discrete}
.ot-dw-own::backdrop{transition:opacity .3s,display .3s allow-discrete,overlay .3s allow-discrete}
.ot-dw-panel{transition:translate var(--dw-in) var(--dw-ease),scale var(--dw-in) var(--dw-ease),width var(--dw-in) var(--dw-ease),height var(--dw-in) var(--dw-ease),max-height var(--dw-in) var(--dw-ease),border-radius .3s}
.ot-dw:not(:popover-open,[data-open=true],[data-page],[data-peek])>.ot-dw-panel{transition:translate var(--dw-out) var(--dw-go),scale var(--dw-out)}
.ot-dw-shade{transition:opacity .36s cubic-bezier(.22,1,.36,1)}.ot-dw:not(:popover-open,[data-open=true])>.ot-dw-shade{transition:opacity var(--dw-out) linear}
.ot-dw-error{animation:ot-dw-shake .4s}
@starting-style{.ot-dw:popover-open>.ot-dw-panel,body:has([data-o]) .ot-dw[data-open=true]:not([data-page],[data-peek])>.ot-dw-panel{translate:var(--dw-cx,0px) var(--dw-cy,0px)}.ot-dw:popover-open>.ot-dw-shade,body:has([data-o]) .ot-dw[data-open=true]>.ot-dw-shade{opacity:0}.ot-dw-own:popover-open::backdrop{opacity:0}}}
@media(pointer:coarse){.ot-dw-x{width:2.5rem;height:2.5rem}}
@media(forced-colors:active){.ot-dw-panel{border:1px solid CanvasText}.ot-dw-grip::before{background:CanvasText}}
@media print{.ot-dw-shade,.ot-dw-tools{display:none!important}}}"#;

const KEYS: &str = "@keyframes ot-dw-seen{from{opacity:0}to{opacity:1}}@keyframes ot-dw-gone{from{opacity:1}to{opacity:0}}@keyframes ot-dw-turn{to{rotate:360deg}}@keyframes ot-dw-mark{to{opacity:1}}@keyframes ot-dw-shake{20%{translate:-5px 0}42%{translate:4px 0}62%{translate:-3px 0}82%{translate:2px 0}}";

const RIGHT: &str = r#"
.ot-dw[data-side=right]{justify-content:flex-end}.ot-dw[data-side=right]>.ot-dw-panel{--dw-cx:calc(100% + 1.25rem);width:min(var(--dw-w),100% - 2rem);height:100%;transform-origin:100% 50%}
.ot-dw[data-side=right]>.ot-dw-panel::after{inset-block:0;left:100%;width:50vw}.ot-dw[data-side=right][data-round=in]>.ot-dw-panel{border-radius:1.5rem 0 0 1.5rem}
.ot-dw[data-side=right]>.ot-dw-panel:has(.ot-dw:is(:popover-open,[data-open=true])){scale:.955;translate:-2.75rem 0;border-radius:1.25rem 0 0 1.25rem}"#;

const LEFT: &str = r#"
.ot-dw[data-side=left]{justify-content:flex-start}.ot-dw[data-side=left]>.ot-dw-panel{--dw-cx:calc(-100% - 1.25rem);width:min(var(--dw-w),100% - 2rem);height:100%;transform-origin:0 50%}
.ot-dw[data-side=left]>.ot-dw-panel::after{inset-block:0;right:100%;width:50vw}.ot-dw[data-side=left][data-round=in]>.ot-dw-panel{border-radius:0 1.5rem 1.5rem 0}
.ot-dw[data-side=left]>.ot-dw-panel:has(.ot-dw:is(:popover-open,[data-open=true])){scale:.955;translate:2.75rem 0;border-radius:0 1.25rem 1.25rem 0}"#;

const SIDES: &str = r#"
.ot-dw:is([data-side=left],[data-side=right])>.ot-dw-panel>.ot-dw-in{padding-top:env(safe-area-inset-top,0px)}
.ot-dw[data-full]:is([data-side=left],[data-side=right])>.ot-dw-panel,.ot-dw:is([data-side=left],[data-side=right]):has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-big>input:checked)>.ot-dw-panel{width:100%}"#;

const TOP: &str = r#"
.ot-dw[data-side=top]{align-items:flex-start}.ot-dw[data-side=top]>.ot-dw-panel{--dw-cy:calc(-100% - 1.25rem);width:100%;max-height:var(--dw-t);transform-origin:50% 0}
.ot-dw[data-side=top]>.ot-dw-panel>.ot-dw-in{padding-top:env(safe-area-inset-top,0px)}
.ot-dw[data-side=top]>.ot-dw-panel::after{inset-inline:0;bottom:100%;height:50vh}.ot-dw[data-side=top][data-round=in]>.ot-dw-panel{border-radius:0 0 1.5rem 1.5rem}
.ot-dw[data-side=top]>.ot-dw-panel:has(.ot-dw:is(:popover-open,[data-open=true])){scale:.955;translate:0 1rem;border-radius:0 0 1.25rem 1.25rem}
.ot-dw[data-side=top][data-full]>.ot-dw-panel{height:100%;max-height:none}"#;

fn bottom(at: &str) -> String {
    r#"
AT{justify-content:center;align-items:flex-end}AT>.ot-dw-panel{--dw-cx:0px;--dw-cy:calc(100% + 1.25rem);width:100%;height:auto;max-height:var(--dw-t);border-radius:1.25rem 1.25rem 0 0;transform-origin:50% 100%}
AT[data-round=none]>.ot-dw-panel{border-radius:0}AT[data-round=in]>.ot-dw-panel{border-radius:1.75rem 1.75rem 0 0}
AT>.ot-dw-panel>.ot-dw-in{padding-top:0;padding-bottom:0}AT .ot-dw-in:not(:has(>.ot-dw-foot))>.ot-dw-body{padding-bottom:calc(1.25rem + env(safe-area-inset-bottom,0px))}
AT>.ot-dw-panel::after{inset:100% 0 auto;width:auto;height:50vh}AT>.ot-dw-panel>.ot-dw-in>.ot-dw-grip{display:block}
AT[data-center]>.ot-dw-panel{max-width:min(var(--dw-c,42rem),100%)}
AT>.ot-dw-panel:has(.ot-dw:is(:popover-open,[data-open=true])){scale:.95;translate:0 -.875rem;border-radius:1.25rem 1.25rem 0 0}
AT[data-full]>.ot-dw-panel,AT:has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-big>input:checked)>.ot-dw-panel{height:calc(100% - .75rem);max-height:none}
AT .ot-dw-head{touch-action:none}"#
        .replace("AT", at)
}

const SHAPES: &str = r#"
.ot-dw[data-floating]{padding:.75rem}.ot-dw[data-floating]>.ot-dw-panel::after{display:none}.ot-dw[data-floating][data-round]>.ot-dw-panel{border-radius:var(--dw-r,1.25rem)}
.ot-dw[data-floating][data-round=none]{--dw-r:0}.ot-dw[data-floating][data-round=sm]{--dw-r:.5rem}.ot-dw[data-floating][data-round=md]{--dw-r:.75rem}.ot-dw[data-floating][data-round=lg]{--dw-r:1rem}.ot-dw[data-floating][data-round=full]{--dw-r:2rem}
.ot-dw[data-floating]:is([data-side=left],[data-side=right])>.ot-dw-panel{max-width:100%}
.ot-dw .ot-dw>.ot-dw-shade{opacity:calc(var(--dw-dim,1)*.6)}.ot-dw .ot-dw:not(:popover-open,[data-open=true])>.ot-dw-shade{opacity:0}
.ot-dw[data-modeless]{pointer-events:none}"#;

const LIVE: &str = r#"@layer dw-more{
.ot-dw-panel{touch-action:pan-y}.ot-dw[data-persistent]>.ot-dw-panel{touch-action:auto}
.ot-dw[data-side=bottom] .ot-dw-body{touch-action:pan-y}.ot-dw[data-side=bottom][data-top]:not([data-low])>.ot-dw-panel>.ot-dw-in>.ot-dw-body{touch-action:PANS}.ot-dw[data-snaps]:not([data-top])>.ot-dw-panel>.ot-dw-in>.ot-dw-body{touch-action:none;overflow-y:hidden}
.ot-dw[data-held]{pointer-events:auto;-webkit-user-select:none;user-select:none}
.ot-dw:is([data-inside],[data-peek],[data-modeless]):is([data-held],:has(>.ot-dw-panel:active))::before{content:"";position:fixed;inset:0;pointer-events:auto}
.ot-dw[data-back]{--dw-ease:linear(0,.24 8%,.68 20%,.94 32%,1.03 42%,1.038 50%,1.01 68%,1);--dw-in:.44s}
.ot-dw[data-pull]{cursor:grabbing}.ot-dw[data-pull]>.ot-dw-panel,.ot-dw[data-pull]>.ot-dw-shade{transition:none!important}.ot-dw[data-pull]>.ot-dw-panel>.ot-dw-in{pointer-events:none}
.ot-dw[data-flung]{--dw-out:calc(var(--dw-fast)*1s);--dw-go:cubic-bezier(.22,.7,.4,1)}
@media(prefers-reduced-motion:no-preference){.ot-dw[data-nudge="1"]>.ot-dw-panel{animation:ot-dw-nudge .34s}.ot-dw[data-nudge="0"]>.ot-dw-panel{animation:ot-dw-nudges .34s}}
.ot-dw-gate{position:fixed;z-index:60;touch-action:none}.ot-dw-gate[data-edge=left]{inset:0 auto 0 0;width:1.125rem}.ot-dw-gate[data-edge=right]{inset:0 0 0 auto;width:1.125rem}.ot-dw-gate[data-edge=top]{inset:0 0 auto;height:1rem}.ot-dw-gate[data-edge=bottom]{inset:auto 0 0;height:1.25rem}@media(pointer:fine){.ot-dw-gate{display:none}}}"#;

const LIVE_KEYS: &str = "@keyframes ot-dw-nudge{35%{scale:1.014}70%{scale:.997}}@keyframes ot-dw-nudges{35%{scale:1.014}70%{scale:.997}}";

const SNAPS: &str = r#"@layer dw-more{.ot-dw[data-snaps][data-side=bottom]>.ot-dw-panel{height:calc(var(--dw-h)*1% + var(--dw-grow,0)*1px);max-height:none}
.ot-dw[data-snaps][data-side=bottom]:has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-big>input:checked)>.ot-dw-panel{height:calc(100% - .75rem)}}"#;

const PHONE_SNAPS: &str = "@layer dw-more{@media(max-width:639.98px){.ot-dw[data-snaps][data-sheet]>.ot-dw-panel{height:calc(var(--dw-h)*1% + var(--dw-grow,0)*1px);max-height:none}}}";

const PHONE_LIVE: &str = "@layer dw-more{@media(max-width:639.98px){.ot-dw[data-sheet][data-top]:not([data-low])>.ot-dw-panel>.ot-dw-in>.ot-dw-body{touch-action:PANS}}}";

const PEEK: &str = r#"@layer dw-more{.ot-dw[data-peek]{display:flex;pointer-events:none}.ot-dw[data-peek]:not([data-open=true],:popover-open){z-index:40}.ot-dw[data-peek][data-open=true]:not([data-modeless]){pointer-events:auto}
.ot-dw[data-peek]:not([data-open=true],:popover-open)>.ot-dw-panel{translate:0 calc(100% - var(--dw-peek)*1px + var(--dw-y,0)*1px)}
.ot-dw[data-peek][data-snaps]:not([data-open=true],:popover-open)>.ot-dw-panel{height:calc(var(--dw-peek)*1px + var(--dw-grow,0)*1px);translate:0 calc(var(--dw-y,0)*1px)}
.ot-dw[data-peek]>.ot-dw-shade{pointer-events:none}.ot-dw[data-peek][data-open=true]>.ot-dw-shade{pointer-events:auto}
.ot-dw-mini{position:absolute;z-index:3;inset:0 0 auto;height:calc(var(--dw-peek)*1px);display:flex;align-items:center;box-sizing:border-box;padding:.5rem 1rem 0;background:var(--dw-p);touch-action:none;cursor:grab;transition:opacity .2s .08s,visibility .2s .08s}
.ot-dw[data-open=true]>.ot-dw-panel>.ot-dw-in>.ot-dw-mini{opacity:0;visibility:hidden;transition-delay:0s}
.ot-dw-in:has(>.ot-dw-mini)>.ot-dw-grip{z-index:4}.ot-dw-in:has(>.ot-dw-mini)>:is(.ot-dw-head,.ot-dw-bar,.ot-dw-body,.ot-dw-foot){transition:opacity .22s}.ot-dw[data-peek]:not([data-open=true])>.ot-dw-panel>.ot-dw-in:has(>.ot-dw-mini)>:is(.ot-dw-head,.ot-dw-bar,.ot-dw-body,.ot-dw-foot){opacity:0}}"#;

const PAGE: &str = r#"@layer dw-more{.ot-dw[data-page]{position:relative;inset:auto;z-index:auto;display:flex;flex:none;width:auto;max-width:100%;height:auto;overflow:visible}
.ot-dw[data-page]>.ot-dw-panel{width:min(var(--dw-w),100%);height:auto;box-shadow:0 0 0 1px var(--dw-line),0 1px 2px var(--dw-s1)}.ot-dw[data-page]>.ot-dw-panel::after{display:none}
.ot-dw[data-page][data-round=in]>.ot-dw-panel{border-radius:1rem}.ot-dw[data-page][data-floating]{padding:0}.ot-dw[data-page] .ot-dw-head{padding:.75rem .75rem .5rem;align-items:center}.ot-dw[data-page] .ot-dw-tools{margin:0}.ot-dw[data-page] .ot-dw-words{padding-inline-start:.5rem}.ot-dw[data-page] .ot-dw-body{padding:.25rem .75rem .75rem}
.ot-dw-fold svg{transition:scale .3s var(--dw-ease)}.ot-dw[data-page] .ot-dw-in>*{transition:opacity .2s}
.ot-dw[data-page]:is([data-open=false],:has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-fold>input:checked))>.ot-dw-panel{width:3.75rem}
.ot-dw[data-page] .ot-dw-body>*{box-sizing:border-box;min-width:calc(var(--dw-w) - 1.5rem)}
.ot-dw[data-page]:is([data-open=false],:has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-fold>input:checked))>.ot-dw-panel>.ot-dw-in{--dw-fade:0%}
.ot-dw[data-page] .ot-dw-words,.ot-dw[data-page] .ot-dw-icon{transition:opacity .2s}.ot-dw[data-page]:is([data-open=false],:has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-fold>input:checked)) :is(.ot-dw-words,.ot-dw-icon){position:absolute;opacity:0;visibility:hidden}
.ot-dw[data-page] .ot-dw-body{-webkit-mask:linear-gradient(90deg,#000 2.875rem,rgb(0 0 0/var(--dw-fade,100%)) 3rem);mask:linear-gradient(90deg,#000 2.875rem,rgb(0 0 0/var(--dw-fade,100%)) 3rem);transition:--dw-fade .24s}
.ot-dw[data-page]:is([data-open=false],:has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-fold>input:checked)) .ot-dw-foot{opacity:0;visibility:hidden}
.ot-dw[data-page] .ot-dw-levels{margin-inline:0}.ot-dw[data-page] .ot-dw-body:has(>.ot-dw-levels){-webkit-mask:none;mask:none}.ot-dw[data-page] .ot-dw-link{clip-path:inset(0 0 0 0 round .625rem);transition:background-color .14s,clip-path .4s var(--dw-ease)}.ot-dw[data-page] .ot-dw-link:focus-visible{clip-path:none}.ot-dw[data-page] :is(.ot-dw-say,.ot-dw-more,.ot-dw-group,.ot-dw-link>.ot-dw-badge){transition:opacity .2s}
.ot-dw[data-page]:is([data-open=false],:has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-fold>input:checked)) .ot-dw-link{clip-path:inset(0 calc(100% - 2.375rem) 0 0 round .625rem)}.ot-dw[data-page]:is([data-open=false],:has(>.ot-dw-panel>.ot-dw-in>.ot-dw-head .ot-dw-fold>input:checked)) :is(.ot-dw-say,.ot-dw-more,.ot-dw-group,.ot-dw-link>.ot-dw-badge){opacity:0}}
@property --dw-fade{syntax:"<percentage>";inherits:true;initial-value:100%}"#;

const RESIZE: &str = r#"@layer dw-more{.ot-dw-line-x{position:absolute;z-index:4;inset-block:0;width:.875rem;outline:none;cursor:ew-resize;touch-action:none}.ot-dw[data-side=right]>.ot-dw-panel>.ot-dw-line-x{left:-.4375rem}.ot-dw[data-side=left]>.ot-dw-panel>.ot-dw-line-x{right:-.4375rem}
.ot-dw-line-x::after{content:"";position:absolute;inset-block:0;left:50%;width:3px;translate:-50% 0;background:color-mix(in oklab,var(--dw-ink) 55%,transparent);opacity:0;transition:opacity .16s .06s}.ot-dw-line-x::before{content:"";position:absolute;top:50%;left:50%;width:.3125rem;height:2rem;border-radius:9px;translate:-50% -50%;background:color-mix(in oklab,var(--dw-ink) 24%,transparent);box-shadow:0 0 0 2px var(--dw-p);transition:height .3s var(--dw-ease),background-color .2s}
.ot-dw-line-x:is(:hover,:focus-visible)::after,.ot-dw[data-held=line] .ot-dw-line-x::after{opacity:1}.ot-dw-line-x:is(:hover,:focus-visible)::before,.ot-dw[data-held=line] .ot-dw-line-x::before{height:3rem;background:var(--dw-ink)}
.ot-dw[data-held=line],.ot-dw[data-held=line] *{cursor:ew-resize}.ot-dw[data-held=line]>.ot-dw-panel{transition:none!important}.ot-dw[data-page][data-held=line]::before{content:"";position:fixed;inset:0;z-index:90}
@media(max-width:639.98px){.ot-dw[data-sheet] .ot-dw-line-x{display:none}}}"#;

const LEVELS: &str = r#"@layer dw-more{.ot-dw-levels{display:grid;margin-inline:-.625rem;overflow-x:clip}.ot-dw-level{grid-area:1/1;min-width:0;visibility:hidden;opacity:0}.ot-dw-level[data-at=now]{visibility:visible;opacity:1}.ot-dw-level[data-at=past]{translate:-28% 0}.ot-dw-level[data-at=next]{translate:100% 0}
@media(prefers-reduced-motion:no-preference){.ot-dw-level{transition:translate .42s var(--dw-ease),opacity .3s,visibility 0s .42s}.ot-dw-level[data-at=now]{transition-delay:0s}}
.ot-dw-group{padding:.875rem .625rem .25rem!important;color:var(--dw-soft);font-size:.75rem;line-height:1.125rem;font-weight:500}.ot-dw-list>.ot-dw-group:first-child{padding-top:.25rem!important}
.ot-dw-link,.ot-dw-up{display:flex;align-items:center;gap:.75rem;box-sizing:border-box;width:100%;min-height:2.5rem;padding:.4375rem .625rem;border:0;border-radius:.625rem;background:none;color:var(--dw-ink);font:inherit;font-weight:500;text-align:start;text-decoration:none;cursor:pointer;transition:background-color .14s}
.ot-dw-in :is(.ot-dw-link,.ot-dw-up):focus-visible{outline-offset:-2px}
.ot-dw-link:hover,.ot-dw-up:hover,.ot-dw-link[aria-current]{background:var(--dw-wash)}.ot-dw-link[aria-current]{font-weight:600}.ot-dw-link:disabled{opacity:.45;cursor:default;background:none}
.ot-dw-up{margin-bottom:.25rem;gap:.5rem;font-weight:600}.ot-dw-up svg{width:1.125rem;height:1.125rem;transition:translate .2s}.ot-dw-up:hover svg{translate:-2px 0}
.ot-dw-mark{flex:none;display:grid;place-items:center;color:var(--dw-soft)}.ot-dw-mark svg{width:1.125rem;height:1.125rem}.ot-dw-say{flex:1 1 0;min-width:0;display:grid;overflow-wrap:anywhere;line-height:1.25rem}.ot-dw-say small{color:var(--dw-soft);font-size:.8125rem;font-weight:400}
.ot-dw-more{flex:none;color:var(--dw-soft)}.ot-dw-more svg{display:block;width:1rem;height:1rem;transition:translate .2s}.ot-dw-link:hover .ot-dw-more svg{translate:2px 0}.ot-dw-link[data-danger],.ot-dw-link[data-danger] .ot-dw-mark{color:var(--dw-red)}
@media(pointer:coarse){.ot-dw-link,.ot-dw-up{min-height:2.875rem}}}"#;

const ASK: &str = r#"@layer dw-more{.ot-dw-ask{position:absolute;z-index:5;inset:auto 0 0;display:grid;gap:.25rem;padding:1.25rem 1.25rem calc(1.25rem + env(safe-area-inset-bottom,0px));border-radius:1.25rem 1.25rem 0 0;background:var(--dw-p);box-shadow:0 0 0 1px var(--dw-line),0 -18px 48px -12px var(--dw-s2)}
.ot-dw-asked{font-size:1rem;font-weight:600;letter-spacing:-.01em}.ot-dw-lost{color:var(--dw-soft)}.ot-dw-answers{display:flex;flex-wrap:wrap;gap:.625rem;margin-top:.875rem}
.ot-dw-answers>button{flex:1 1 8rem;min-height:2.5rem;padding:.375rem 1rem;border:0;border-radius:.75rem;font:inherit;font-weight:600;cursor:pointer;transition:filter .16s,background-color .16s}.ot-dw-keep{background:var(--dw-wash);color:var(--dw-ink)}.ot-dw-toss{background:#b91c1c;color:#fff}.ot-dw-answers>button:hover{filter:brightness(1.08)}
.ot-dw-toss{animation:ot-dw-arm .32s}.ot-dw[data-asks]>.ot-dw-panel>.ot-dw-in>:not(.ot-dw-ask){opacity:.4;pointer-events:none;transition:opacity .24s}
@media(prefers-reduced-motion:no-preference){.ot-dw-ask{animation:ot-dw-rise .36s var(--dw-ease)}}}@keyframes ot-dw-rise{from{translate:0 100%}}@keyframes ot-dw-arm{from,to{pointer-events:none}}"#;

const BONES: &str = r#"@layer dw-more{.ot-dw-bones{display:grid;gap:1.125rem;padding-top:.25rem}.ot-dw-bone{display:flex;align-items:center;gap:.875rem;animation:ot-dw-breathe 1.5s ease-in-out infinite}.ot-dw-bone:nth-child(2){animation-delay:-.2s}.ot-dw-bone:nth-child(3){animation-delay:-.4s}.ot-dw-bone:nth-child(4){animation-delay:-.6s}.ot-dw-bone:nth-child(5){animation-delay:-.8s}
.ot-dw-bone>i{flex:none;width:2.5rem;height:2.5rem;border-radius:.75rem;background:color-mix(in oklab,var(--dw-ink) 11%,transparent)}.ot-dw-bone>span{flex:1;display:grid;gap:.5rem}.ot-dw-bone b{height:.625rem;border-radius:9px;background:color-mix(in oklab,var(--dw-ink) 11%,transparent)}.ot-dw-bone b:first-child{width:68%}.ot-dw-bone b:last-child{width:42%}}@keyframes ot-dw-breathe{50%{opacity:.45}}"#;

const COVER: &str = "@layer dw-more{.ot-dw-cover{position:relative;flex:none;height:10rem;overflow:hidden;background:linear-gradient(135deg,color-mix(in oklab,var(--dw-ink) 14%,var(--dw-p)),color-mix(in oklab,var(--dw-ink) 4%,var(--dw-p)))}.ot-dw-cover>img{display:block;width:100%;height:auto;min-height:100%;max-height:100%;object-fit:cover}.ot-dw-in:has(>.ot-dw-cover)>.ot-dw-grip{position:absolute;top:0;left:50%;translate:-50% 0}.ot-dw:is(:popover-open,[data-open=true])>.ot-dw-panel>.ot-dw-in:has(>.ot-dw-cover)>.ot-dw-grip::before{background:#fff;box-shadow:0 0 0 1px rgb(0 0 0/.35)}}";

const INSIDE: &str = "@layer dw-more{.ot-dw[data-inside]{position:absolute;z-index:10;border-radius:inherit}.ot-dw[data-inside][data-full]>.ot-dw-panel{height:100%}}";

const PUSHED: &str = "@layer dw-more{.ot-dw[data-push]>.ot-dw-panel{box-shadow:0 0 0 1px var(--dw-line),0 1px 2px var(--dw-s1)}}";

const CALM: &str = r#"@layer dw-calm{@media(prefers-reduced-motion:reduce){.ot-dw{transition:display .18s allow-discrete,overlay .18s allow-discrete}.ot-dw>.ot-dw-panel,.ot-dw>.ot-dw-shade{transition:opacity .18s}
.ot-dw:not(:popover-open,[data-open=true],[data-page],[data-peek])>.ot-dw-panel{translate:none;opacity:0}@starting-style{.ot-dw:popover-open>.ot-dw-panel,.ot-dw:popover-open>.ot-dw-shade{opacity:0}}.ot-dw-spin{animation-duration:3s}.ot-dw-bone{animation-duration:3s}}}"#;

const LOCK: &str = "html:has(.ot-dw[data-lock]:is(:popover-open,[data-open=true])){overflow:hidden}@supports(animation-timeline:scroll()){html:has(.ot-dw[data-lock]:is(:popover-open,[data-open=true])){animation:ot-dw-bar linear both;animation-timeline:scroll(root)}@keyframes ot-dw-bar{from,to{scrollbar-gutter:stable}}}";

fn skin(name: &str) -> &'static str {
    match name {
        "glass" => "@layer dw-more{.ot-dw[data-skin=glass]>.ot-dw-panel{--dw-p:color-mix(in oklab,rgb(255 255 255/.8),rgb(31 28 26/.8) var(--dw-d));-webkit-backdrop-filter:blur(28px) saturate(1.7);backdrop-filter:blur(28px) saturate(1.7);box-shadow:var(--dw-far),inset 0 1px 0 var(--dw-top)}.ot-dw[data-skin=glass]>.ot-dw-shade{background:rgb(12 10 9/.22)}.ot-dw[data-skin=glass]>.ot-dw-panel::after{display:none}}",
        "paper" => "@layer dw-more{.ot-dw[data-skin=paper]{--dw-p:color-mix(in oklab,#fdf8ec,#262019 var(--dw-d));--dw-line:color-mix(in oklab,rgb(120 90 40/.18),rgb(255 236 200/.13) var(--dw-d));--dw-soft:color-mix(in oklab,#6b5a40,#c9b99d var(--dw-d))}.ot-dw[data-skin=paper] .ot-dw-title{font-family:ui-serif,Georgia,serif;font-size:1.25rem;font-weight:600}}",
        _ => "@layer dw-more{.ot-dw[data-skin=aurora]>.ot-dw-panel{background:radial-gradient(28rem 16rem at 12% -4rem,color-mix(in oklab,#a78bfa 34%,transparent),transparent 72%),radial-gradient(26rem 15rem at 96% -3rem,color-mix(in oklab,#22d3ee 28%,transparent),transparent 72%),radial-gradient(30rem 14rem at 60% -7rem,color-mix(in oklab,#fb7185 26%,transparent),transparent 74%),var(--dw-p)}.ot-dw[data-skin=aurora]>.ot-dw-panel::after{background:var(--dw-p)}}",
    }
}

const PANS: &str = "pan-down";

pub fn sheet(mark: &str, wide: &str, tall: &str, wants: &Wants) -> String {
    let mut css = String::from(HEAD);
    css.push_str(BASE);
    css.push_str("@layer dw-side{");
    match wants.edge {
        Edge::Right => css.push_str(RIGHT),
        Edge::Left => css.push_str(LEFT),
        Edge::Top => css.push_str(TOP),
        Edge::Bottom => css.push_str(&bottom(".ot-dw[data-side=bottom]")),
    }
    if wants.edge.beside() {
        css.push_str(SIDES);
    }
    if wants.sheet {
        css.push_str("@media(max-width:639.98px){");
        css.push_str(&bottom(".ot-dw[data-sheet][data-side]"));
        css.push('}');
    }
    css.push_str(SHAPES);
    css.push('}');
    let blocks = [
        (wants.live, LIVE),
        (wants.live && wants.sheet, PHONE_LIVE),
        (wants.snaps && wants.edge == Edge::Bottom, SNAPS),
        (wants.snaps && wants.sheet, PHONE_SNAPS),
        (wants.peek, PEEK),
        (wants.page, PAGE),
        (wants.resize, RESIZE),
        (wants.levels, LEVELS),
        (wants.ask, ASK),
        (wants.bones, BONES),
        (wants.cover, COVER),
        (wants.inside, INSIDE),
        (wants.push, PUSHED),
        (true, CALM),
    ];
    for (_, block) in blocks.iter().filter(|(wanted, _)| *wanted) {
        css.push_str(&block.replace("PANS", PANS));
    }
    if let Some(name) = wants.skin {
        css.push_str(skin(name));
    }
    css.push('}');
    css.push_str(KEYS);
    if wants.live {
        css.push_str(LIVE_KEYS);
    }
    if !wants.page && !wants.inside {
        css.push_str(LOCK);
    }
    let centered = if wants.edge.beside() { String::new() } else { format!("--dw-c:{};", if wide == "26rem" { "42rem" } else { wide }) };
    css.push_str(&format!(".{mark}{{--dw-w:{wide};--dw-t:{tall};{centered}}}"));
    if wants.push {
        let edge = wants.edge.name();
        css.push_str(&format!("@media(min-width:768px){{body:has(.{mark}[data-push]){{transition:padding .46s cubic-bezier(.32,.72,0,1)}}body:has(.{mark}[data-push]:is(:popover-open,[data-open=true])){{padding-{edge}:min({wide},100vw - 2rem)}}}}@media(prefers-reduced-motion:reduce){{body:has([data-push]){{transition:none}}}}"));
    }
    if wants.sheet {
        css.push_str(&format!("@media(max-width:639.98px){{.{mark}{{--dw-t:{}}}}}", if tall == "60%" { "88%" } else { tall }));
    }
    css
}
