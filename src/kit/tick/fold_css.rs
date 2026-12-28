use crate::kit::many_css::hex;

const BASE: &str = r#".ot-ac{position:relative;width:100%;min-width:0;text-align:start}
.ot-ac,.ot-ac-f{--ac-d:color-mix(in oklab,var(--ac-h,var(--ac-ink)) 62%,var(--ac-mix));--ac-tint:color-mix(in oklab,var(--ac-h,#78716c) 11%,transparent);--ac-out:cubic-bezier(.4,0,.2,1);--ac-ease:cubic-bezier(.22,1,.36,1)}
[data-ac-size=xs]{--ac-t:.8125rem;--ac-w:.8125rem;--ac-y:.5625rem;--ac-x:.75rem;--ac-e:.75rem}[data-ac-size=sm]{--ac-t:.875rem;--ac-w:.875rem;--ac-y:.6875rem;--ac-x:.875rem;--ac-e:.875rem}[data-ac-size=md]{--ac-t:1rem;--ac-w:.9375rem;--ac-y:.9375rem;--ac-x:1.125rem;--ac-e:1.125rem}[data-ac-size=lg]{--ac-t:1.125rem;--ac-w:1rem;--ac-y:1.25rem;--ac-x:1.5rem;--ac-e:1.375rem}[data-ac-size=xl]{--ac-t:1.25rem;--ac-w:1.125rem;--ac-y:1.5rem;--ac-x:1.75rem;--ac-e:1.625rem}
[data-ac-round="0"]{--ac-r:0px}[data-ac-round=sm]{--ac-r:.375rem}[data-ac-round=md]{--ac-r:.5rem}[data-ac-round=lg]{--ac-r:.75rem}[data-ac-round=xl]{--ac-r:1rem}[data-ac-round=full]{--ac-r:1.75rem}
.ot-ac-f{position:relative;min-width:0;color:var(--ac-ink);interpolate-size:allow-keywords}
.ot-ac-f::details-content{height:0;overflow:visible clip;opacity:0;transition:height .24s var(--ac-out),opacity .16s ease,content-visibility .24s allow-discrete}
.ot-ac-f[open]::details-content{height:auto;opacity:1;transition:height .38s var(--ac-ease),opacity .3s ease .05s,content-visibility .38s allow-discrete}
.ot-ac-s{position:relative;display:flex;align-items:center;gap:.75rem;width:100%;padding:var(--ac-y,.9375rem) var(--ac-in,0px);font-size:var(--ac-t,1rem);line-height:1.45;list-style:none;text-align:start;cursor:pointer;-webkit-user-select:none;user-select:none;-webkit-tap-highlight-color:transparent;border-radius:var(--ac-sr,.5rem);transition:background-color .2s,color .2s,border-radius .3s}
.ot-ac-s::-webkit-details-marker{display:none}@media(pointer:coarse){.ot-ac-s{min-height:2.75rem}}
.ot-ac-f[data-ac-off]>.ot-ac-s{pointer-events:none;opacity:.5}
.ot-ac-t{flex:1;min-width:0}.ot-ac-q{display:block;font-weight:600;letter-spacing:-.01em;overflow-wrap:anywhere;transition:color .2s}
.ot-ac-n{display:block;margin-top:.15em;color:var(--ac-dim);font-size:.875em;font-weight:400;letter-spacing:0;overflow-wrap:anywhere}
.ot-ac-i{display:inline-flex;flex:none;align-items:center;justify-content:center;color:var(--ac-d)}.ot-ac-i svg{width:1.3em;height:1.3em}
.ot-ac-e{flex:none;max-width:45%;color:var(--ac-dim);font-size:.8125em;font-variant-numeric:tabular-nums}
.ot-ac-g{flex:none;padding:.15em .6em;border-radius:99px;background:var(--ac-tint);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--ac-h,#78716c) 22%,transparent);color:var(--ac-d);font-size:.71875em;font-weight:600;line-height:1.5;white-space:nowrap}
.ot-ac-m{display:grid;flex:none;place-items:center;width:1.75em;height:1.75em;margin-inline-end:-.3em;border-radius:50%;color:var(--ac-dim);transition:background-color .2s,color .2s}
.ot-ac-m svg{width:1.15em;height:1.15em;transition:rotate .36s var(--ac-ease)}.ot-ac-z{transform-origin:12px 12px;transition:rotate .36s var(--ac-ease)}.ot-ac-m[data-ac-m=none]{display:none}
.ot-ac-f[open]>.ot-ac-s>.ot-ac-m{color:var(--ac-d)}.ot-ac-f[open]>.ot-ac-s>.ot-ac-m svg{rotate:180deg}.ot-ac-f[open]>.ot-ac-s>.ot-ac-m .ot-ac-z{rotate:90deg}
.ot-ac-f[open]>.ot-ac-s>.ot-ac-m:is([data-ac-m=caret],[data-ac-m=arrow]) svg{rotate:90deg}.ot-ac-f[open]>.ot-ac-s>.ot-ac-m[data-ac-m=cross] svg{rotate:45deg}.ot-ac-f[open]>.ot-ac-s>.ot-ac-m[data-ac-m=cross] .ot-ac-z{rotate:none}
@media(hover:hover){.ot-ac-s:hover>.ot-ac-m{background:var(--ac-wash);color:var(--ac-ink)}[data-ac-look] .ot-ac-s:hover,.ot-ac-f[data-ac-look]>.ot-ac-s:hover{background:var(--ac-wash)}}
[data-ac-left] .ot-ac-m,.ot-ac-s[data-ac-left] .ot-ac-m{order:-1;margin-inline:-.3em -.2em}
.ot-ac-b{position:relative;padding:.125rem var(--ac-in,0px) var(--ac-e,1.125rem);color:var(--ac-dim);font-size:var(--ac-w,.9375rem);line-height:1.7}
@media(min-width:40rem){.ot-ac-b{padding-inline-end:calc(var(--ac-in,0px) + 1.25rem)}}
.ot-ac-x{--ac-in:0px;--ac-oo:2px;min-width:0;overflow-wrap:anywhere;translate:0 -.375rem;transition:translate .24s var(--ac-out)}.ot-ac-f[open]>.ot-ac-b>.ot-ac-x{translate:none;transition:translate .42s var(--ac-ease)}
.ot-ac-x>p{margin:0}.ot-ac-x>p+p{margin-top:.75em}
.ot-ac-pic{margin:.875rem 0 0;overflow:hidden;border-radius:calc(var(--ac-r,1rem)*.75)}.ot-ac-pic img{display:block;width:100%;height:auto;max-height:24rem;object-fit:cover}
.ot-ac-acts{display:flex;flex-wrap:wrap;gap:.5rem;margin-top:.875rem}
.ot-ac-in{--ac-in:.75rem;--ac-t:1em;--ac-y:.625rem;--ac-e:.75rem;margin-top:.625rem;border-inline-start:2px solid var(--ac-line);color:var(--ac-ink);font-size:1em}.ot-ac-in .ot-ac-s{border-start-start-radius:0;border-end-start-radius:0}
.ot-ac-w{position:absolute;width:1px;height:1px;opacity:0;pointer-events:none}.ot-ac-f[open]>.ot-ac-s>.ot-ac-w[data-o][data-ac-at=on],.ot-ac-f:not([open])>.ot-ac-s>.ot-ac-w[data-o][data-ac-at=off]{animation:ot-ac-w .01s}@keyframes ot-ac-w{to{opacity:.01}}
.ot-ac-v{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}.ot-ac [hidden]{display:none!important}
.ot-ac-f[data-ac-busy]>.ot-ac-s .ot-ac-q{width:fit-content;background:linear-gradient(90deg,var(--ac-dim) 35%,var(--ac-line) 50%,var(--ac-dim) 65%) 100% 0/250% 100%;background-clip:text;-webkit-background-clip:text;color:transparent;animation:ot-ac-busy 1.8s linear infinite}@keyframes ot-ac-busy{to{background-position:0 0}}
.ot-ac-f[data-ac-peek]:not([open],[data-ac-off])::details-content,[data-ac-peek]>.ot-ac-f:not([open],[data-ac-off])::details-content{height:3.4rem;opacity:.75;content-visibility:visible;-webkit-mask-image:linear-gradient(#000 20%,transparent);mask-image:linear-gradient(#000 20%,transparent)}
.ot-ac-at{position:absolute;inset-block-start:0;scroll-margin-top:8.5rem}.ot-ac-f:has(>.ot-ac-b>.ot-ac-at:target)>.ot-ac-s{animation:ot-ac-aim 1.8s ease-out}@keyframes ot-ac-aim{0%,45%{background:var(--ac-tint);box-shadow:inset 0 0 0 2px var(--ac-h,var(--ac-ink))}to{box-shadow:inset 0 0 0 2px transparent}}
.ot-ac-link{position:absolute;inset-block-start:0;inset-inline-end:var(--ac-in,0px);display:grid;place-items:center;width:1.75rem;height:1.75rem;border-radius:.5rem;color:var(--ac-dim);transition:color .2s,background-color .2s}.ot-ac-link svg{width:.9375rem;height:.9375rem}.ot-ac-link:hover{background:var(--ac-wash);color:var(--ac-ink)}.ot-ac-b:has(>.ot-ac-link){padding-inline-end:calc(var(--ac-in,0px) + 2.25rem)}
.ot-ac-l{min-width:0}.ot-ac-l:where(:not([data-ac-cards]))>.ot-ac-f~.ot-ac-f,.ot-ac-in>.ot-ac-f~.ot-ac-f{border-top:1px solid var(--ac-line)}
.ot-ac-h{margin:0;padding:1.5rem var(--ac-in,0px) .5rem;color:var(--ac-dim);font-size:.8125rem;font-weight:600;line-height:1.4}.ot-ac-l>.ot-ac-h:first-of-type{padding-top:.875rem}.ot-ac-l:not([data-ac-cards])>.ot-ac-h+.ot-ac-f{border-top-color:transparent}
[data-ac-look]{--ac-in:var(--ac-x,1.125rem);--ac-oo:-3px;--ac-sr:0px;overflow:clip;border:1px solid var(--ac-line);border-radius:var(--ac-r,1rem);background:var(--ac-p);transition:box-shadow .35s var(--ac-ease),border-color .3s,background-color .3s}
[data-ac-flush]{--ac-in:0px;--ac-oo:2px;border-block:1px solid var(--ac-line)}[data-ac-flush] .ot-ac-s{--ac-sr:.5rem}
[data-ac-cards]{display:grid;grid-template-columns:minmax(0,1fr);gap:.75rem;align-items:start}[data-ac-cards]>.ot-ac-h{--ac-in:.25rem;grid-column:1/-1;padding-bottom:0}
[data-ac-look=outline]{box-shadow:0 1px 2px rgb(28 25 23/.05)}.ot-ac-f[data-ac-look=outline][open]{box-shadow:0 1px 2px rgb(28 25 23/.06),0 18px 32px -22px rgb(28 25 23/.35)}
[data-ac-look=soft]{border-color:transparent;background:color-mix(in oklab,var(--ac-h,#78716c) 9%,transparent)}.ot-ac-f[data-ac-look=soft][open]{background:color-mix(in oklab,var(--ac-h,#78716c) 14%,transparent)}
[data-ac-look=shadow]{box-shadow:0 20px 50px -24px rgb(0 0 0/.35)}
[data-ac-look=raised]{box-shadow:inset 0 1px 0 rgb(255 255 255/.12),0 1px 2px rgb(28 25 23/.12),0 12px 20px -14px rgb(28 25 23/.24),0 40px 64px -32px rgb(28 25 23/.34)}.ot-ac-f[data-ac-look=raised][open]{box-shadow:inset 0 1px 0 rgb(255 255 255/.12),0 1px 2px rgb(28 25 23/.12),0 20px 32px -16px rgb(28 25 23/.3),0 56px 80px -32px rgb(28 25 23/.42)}
[data-ac-look=dashed]{border:1.5px dashed color-mix(in oklab,var(--ac-h,#78716c) 48%,transparent);background:color-mix(in oklab,var(--ac-h,#78716c) 3%,transparent)}
[data-ac-look=glow]{border-color:color-mix(in oklab,var(--ac-h,#78716c) 34%,transparent)}[data-ac-look=glow]:is(.ot-ac-l,[open]){box-shadow:0 0 40px -10px color-mix(in oklab,var(--ac-h,#78716c) 70%,transparent)}
[data-ac-look=glass]{border-color:color-mix(in oklab,var(--ac-ink) 12%,transparent);background:color-mix(in oklab,var(--ac-p) 72%,transparent);box-shadow:inset 0 1px 0 rgb(255 255 255/.3),0 18px 40px -26px rgb(28 25 23/.5);-webkit-backdrop-filter:blur(18px) saturate(1.6);backdrop-filter:blur(18px) saturate(1.6)}
.ot-ac-l[data-ac-look=gradient]>.ot-ac-f[open]>.ot-ac-s,.ot-ac-f[data-ac-look=gradient][open]>.ot-ac-s{background:linear-gradient(90deg,color-mix(in oklab,var(--ac-h,#78716c) 24%,transparent),color-mix(in oklab,var(--ac-h,#78716c) 4%,transparent))}
.ot-ac-l[data-ac-look=solid]>.ot-ac-f[open]>.ot-ac-s,.ot-ac-f[data-ac-look=solid][open]>.ot-ac-s{margin-bottom:.875rem;background:var(--ac-fill,var(--ac-ink));color:var(--ac-on,var(--ac-p))}:is(.ot-ac-l[data-ac-look=solid]>.ot-ac-f,.ot-ac-f[data-ac-look=solid])[open]>.ot-ac-s :is(.ot-ac-n,.ot-ac-i,.ot-ac-e,.ot-ac-g,.ot-ac-m),:is(.ot-ac-l[data-ac-look=solid]>.ot-ac-f,.ot-ac-f[data-ac-look=solid])[open]>.ot-ac-s::before{color:inherit}
[data-ac-tiles] .ot-ac-i{width:2.5em;height:2.5em;border-radius:.7em;background:var(--ac-tint);box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--ac-h,#78716c) 16%,transparent)}
[data-ac-bar]>.ot-ac-f::before{content:"";position:absolute;z-index:1;inset-block:.625rem;inset-inline-start:0;width:3px;border-radius:9px;background:var(--ac-h,var(--ac-ink));scale:1 0;transition:scale .38s var(--ac-ease)}[data-ac-bar]>.ot-ac-f[open]::before{scale:1 1}[data-ac-bar][data-ac-flush]{--ac-in:1rem}
[data-ac-sticky]>.ot-ac-f[open]>.ot-ac-s{position:sticky;z-index:3;top:var(--ac-top,0px);background:var(--ac-p)}[data-ac-sticky][data-ac-flush]>.ot-ac-f[open]>.ot-ac-s{-webkit-backdrop-filter:blur(12px);backdrop-filter:blur(12px);background:color-mix(in oklab,var(--ac-p) 88%,transparent)}
.ot-ac-hit{border-radius:.2em;background:#fde68a;box-shadow:0 0 0 .08em #fde68a;color:#451a03}
@media(prefers-reduced-motion:reduce){.ot-ac-f::details-content,.ot-ac-f[open]::details-content{transition:opacity .15s}.ot-ac-f,.ot-ac-s,.ot-ac-m,.ot-ac-m svg,.ot-ac-z,.ot-ac-x,.ot-ac-f[open]>.ot-ac-b>.ot-ac-x,.ot-ac-f::before,[data-ac-look]{transition:none!important}.ot-ac-x{translate:none}.ot-ac-f[data-ac-busy]>.ot-ac-s .ot-ac-q{animation:none;background:none;color:var(--ac-dim)}.ot-ac-f:has(>.ot-ac-b>.ot-ac-at:target)>.ot-ac-s{animation:none;background:var(--ac-tint)}}
@media print{.ot-ac-f::details-content{height:auto!important;opacity:1!important;content-visibility:visible!important;-webkit-mask:none!important;mask:none!important}.ot-ac-m,.ot-ac-foot,.ot-ac-link,.ot-ac-find,.ot-ac-all{display:none!important}}
@media(forced-colors:active){[data-ac-bar]>.ot-ac-f::before,[data-ac-lit]{background:Highlight}.ot-ac-hit{background:Mark;color:MarkText}}
"#;

const TOOLS: &str = r#".ot-ac-top{display:flex;flex-wrap:wrap;align-items:center;gap:.75rem;margin-bottom:1rem}.ot-ac-head{flex:1 1 14rem;min-width:0}
.ot-ac-name{margin:0;color:var(--ac-ink);font-size:calc(var(--ac-t,1rem)*1.25);font-weight:650;letter-spacing:-.02em;line-height:1.3;text-wrap:balance}.ot-ac-sub{margin:.25rem 0 0;color:var(--ac-dim);font-size:var(--ac-w,.9375rem);line-height:1.55}
.ot-ac-find{display:flex;flex:1 1 15rem;align-items:center;gap:.5rem;min-width:0;height:2.75rem;padding-inline:.875rem .375rem;border:1px solid var(--ac-line);border-radius:min(var(--ac-r,.875rem),1.375rem);background:var(--ac-p);color:var(--ac-ink);transition:border-color .2s,box-shadow .2s}.ot-ac-find:focus-within{border-color:var(--ac-h,var(--ac-ink));box-shadow:0 0 0 3px color-mix(in oklab,var(--ac-h,var(--ac-ink)) 18%,transparent)}
.ot-ac-lens{display:inline-flex;flex:none;color:var(--ac-dim)}.ot-ac-lens svg{width:1.0625rem;height:1.0625rem}
.ot-ac-type{flex:1;width:100%;min-width:0;height:100%;padding:0;border:0;background:none;color:inherit;font-size:.9375rem;-webkit-appearance:none;appearance:none}.ot-ac-type::placeholder{color:var(--ac-dim)}.ot-ac-type::-webkit-search-cancel-button{display:none}@media(max-width:39.99rem){.ot-ac-type{font-size:1rem}}
.ot-ac-count{flex:none;padding-inline-end:.25rem;color:var(--ac-dim);font-size:.75rem;font-variant-numeric:tabular-nums}
.ot-ac-wipe{display:grid;flex:none;place-items:center;width:2rem;height:2rem;border-radius:50%;color:var(--ac-dim);cursor:pointer}.ot-ac-wipe:hover{background:var(--ac-wash);color:var(--ac-ink)}.ot-ac-wipe svg{width:.9375rem;height:.9375rem}
.ot-ac-all,.ot-ac-more,.ot-ac-tick{display:inline-flex;align-items:center;justify-content:center;gap:.5rem;min-height:2.5rem;padding:.375rem 1rem;border:1px solid var(--ac-line);border-radius:min(var(--ac-r,.75rem),1.25rem);background:var(--ac-p);color:var(--ac-ink);font-size:.875rem;font-weight:550;line-height:1.3;cursor:pointer;transition:background-color .2s,border-color .2s,color .2s,scale .2s var(--ac-ease)}:is(.ot-ac-all,.ot-ac-more,.ot-ac-tick):hover{border-color:color-mix(in oklab,var(--ac-h,var(--ac-ink)) 36%,transparent);background:color-mix(in oklab,var(--ac-h,var(--ac-ink)) 6%,var(--ac-p))}:is(.ot-ac-all,.ot-ac-more,.ot-ac-tick,.ot-ac-vote):active{scale:.97}:is(.ot-ac-all,.ot-ac-more,.ot-ac-tick) svg{width:1rem;height:1rem}.ot-ac-all{margin-inline-start:auto}@media(pointer:coarse){.ot-ac-all,.ot-ac-more,.ot-ac-tick,.ot-ac-find{min-height:2.75rem}}
.ot-ac-end{display:grid;justify-items:center;gap:.75rem;margin-top:1rem}.ot-ac-none{margin:0;padding:1.5rem 1rem;color:var(--ac-dim);font-size:.9375rem;text-align:center}
.ot-ac-pace{display:flex;flex:1 1 100%;align-items:center;gap:.875rem}.ot-ac-bar{display:flex;flex:1;gap:3px;height:.5rem}.ot-ac-bar i{flex:1;min-width:1px;border-radius:9px;background:var(--ac-line);transition:background-color .4s}.ot-ac-bar [data-ac-lit]{background:var(--ac-h,var(--ac-ink))}.ot-ac-tally{color:var(--ac-dim);font-size:.8125rem;font-weight:550;font-variant-numeric:tabular-nums}
.ot-ac-pace[data-ac-all] .ot-ac-bar{position:relative;overflow:clip;border-radius:9px}.ot-ac-pace[data-ac-all] .ot-ac-bar::after{content:"";position:absolute;inset:0;background:linear-gradient(100deg,transparent 35%,rgb(255 255 255/.75) 50%,transparent 65%);translate:-100% 0;animation:ot-ac-win 1s var(--ac-ease) .15s 2}@keyframes ot-ac-win{to{translate:100% 0}}
.ot-ac-foot{display:flex;flex-wrap:wrap;align-items:center;gap:.75rem 1.25rem;margin-top:1rem}.ot-ac-tick[aria-pressed=false]{border-color:transparent;background:var(--ac-fill,var(--ac-ink));color:var(--ac-on,var(--ac-p))}.ot-ac-tick[aria-pressed=false]:hover{background:color-mix(in oklab,var(--ac-fill,var(--ac-ink)) 88%,var(--ac-p))}
.ot-ac-votes{display:flex;flex-wrap:wrap;align-items:center;gap:.375rem;color:var(--ac-dim);font-size:.8125rem}.ot-ac-votes>span:first-child{margin-inline-end:.375rem}.ot-ac-vote{display:grid;place-items:center;width:2.25rem;height:2.25rem;border-radius:.625rem;color:var(--ac-dim);cursor:pointer;transition:background-color .2s,color .2s,scale .2s var(--ac-ease)}.ot-ac-vote:hover{background:var(--ac-wash);color:var(--ac-ink)}.ot-ac-vote[aria-pressed=true]{background:var(--ac-tint);color:var(--ac-d)}.ot-ac-vote svg{width:1.125rem;height:1.125rem}.ot-ac-thanks:not(:empty){animation:ot-ac-in .3s var(--ac-ease)}@keyframes ot-ac-in{from{opacity:0;translate:-.25rem 0}}
.ot-ac-bone{display:flex;align-items:center;justify-content:space-between;gap:1rem;padding:calc(var(--ac-y,.9375rem) + .1875rem) var(--ac-in,0px)}.ot-ac-bone+.ot-ac-bone{border-top:1px solid var(--ac-line)}.ot-ac-bone i{height:1rem;border-radius:.375rem;background:var(--ac-line);animation:ot-ac-bone 1.4s ease-in-out infinite alternate}.ot-ac-bone i:first-child{width:46%}.ot-ac-bone:nth-of-type(even) i:first-child{width:62%}.ot-ac-bone i:last-child{width:1rem}@keyframes ot-ac-bone{to{opacity:.4}}
@media(prefers-reduced-motion:reduce){.ot-ac-pace[data-ac-all] .ot-ac-bar::after,.ot-ac-thanks,.ot-ac-bone i{animation:none!important}.ot-ac-pace[data-ac-all] .ot-ac-bar::after{display:none}.ot-ac-all,.ot-ac-more,.ot-ac-tick,.ot-ac-vote{transition:none}}@media(forced-colors:active){.ot-ac-vote[aria-pressed=true]{outline:2px solid Highlight}}
"#;

const PATH: &str = r#".ot-ac-s[data-ac-n]::before{content:attr(data-ac-n);flex:none;min-width:1.5em;color:var(--ac-dim);font-size:.875em;font-weight:600;font-variant-numeric:tabular-nums;transition:background-color .3s,color .3s,box-shadow .3s}.ot-ac-f[open]>.ot-ac-s[data-ac-n]::before{color:var(--ac-d)}
:is([data-ac-path],[data-ac-checks])>.ot-ac-f>.ot-ac-s{align-items:flex-start;gap:.875rem}:is([data-ac-path],[data-ac-checks])>.ot-ac-f>.ot-ac-s>:is(.ot-ac-m,.ot-ac-i,.ot-ac-e,.ot-ac-g){margin-block:-.1em}
:is([data-ac-path],[data-ac-checks])>.ot-ac-f>.ot-ac-s::before{content:attr(data-ac-n);position:relative;z-index:1;display:grid;flex:none;place-items:center;box-sizing:border-box;width:1.75rem;min-width:0;height:1.75rem;margin-block:calc((1.45em - 1.75rem)/2);border-radius:50%;background:var(--ac-p);box-shadow:inset 0 0 0 1.5px color-mix(in oklab,var(--ac-ink) 24%,transparent);font-size:.75rem;line-height:1}
[data-ac-path]>.ot-ac-f>.ot-ac-s:not([data-ac-n])::before{content:"";width:.875rem;height:.875rem;margin-inline:.4375rem;margin-block:calc((1.45em - .875rem)/2)}
:is([data-ac-path],[data-ac-checks])>.ot-ac-f[open]>.ot-ac-s::before{background:var(--ac-tint);background:color-mix(in oklab,var(--ac-h,#78716c) 14%,var(--ac-p));box-shadow:inset 0 0 0 2px var(--ac-h,var(--ac-ink)),0 0 0 4px var(--ac-tint)}
:is([data-ac-path],[data-ac-checks])>.ot-ac-f[data-ac-done]>.ot-ac-s::before{content:"✓";content:"✓"/"";background:var(--ac-fill,var(--ac-ink));box-shadow:none;color:var(--ac-on,var(--ac-p));font-size:.875rem;font-weight:800;animation:ot-ac-pop .42s var(--ac-ease)}@keyframes ot-ac-pop{0%{scale:.5}55%{scale:1.16}}[data-ac-checks]>.ot-ac-f[data-ac-done]>.ot-ac-s .ot-ac-q{color:var(--ac-dim)}
:is([data-ac-path],[data-ac-checks])>.ot-ac-f>.ot-ac-b{padding-inline-start:calc(var(--ac-in,0px) + 2.625rem)}
[data-ac-path]{border:0}[data-ac-path]>.ot-ac-f~.ot-ac-f{border-top:0}[data-ac-path]>.ot-ac-f::after{content:"";position:absolute;inset-block:calc(var(--ac-y,.9375rem) + .75em) calc(-1*var(--ac-y,.9375rem) - .75em);inset-inline-start:calc(var(--ac-in,0px) + .8125rem);width:2px;background:var(--ac-line);transition:background-color .3s}[data-ac-path]>.ot-ac-f:last-of-type::after{display:none}[data-ac-path]>.ot-ac-f:is([open],[data-ac-done])::after{background:color-mix(in oklab,var(--ac-h,#78716c) 50%,transparent)}[data-ac-path]>.ot-ac-f>.ot-ac-s:hover{background:none}
@media(prefers-reduced-motion:reduce){.ot-ac-f[data-ac-done]>.ot-ac-s::before{animation:none!important}}
"#;

const LIFT: &str = r#"[data-ac-lift]{gap:0}[data-ac-lift]>.ot-ac-f{border-radius:0;transition:margin .36s var(--ac-ease),border-radius .36s var(--ac-ease),box-shadow .36s}[data-ac-lift]>.ot-ac-f~.ot-ac-f{margin-top:-1px}
[data-ac-lift]>:is(.ot-ac-f:first-of-type,.ot-ac-f[open],.ot-ac-f[open]+.ot-ac-f){border-start-start-radius:var(--ac-r,1rem);border-start-end-radius:var(--ac-r,1rem)}[data-ac-lift]>:is(.ot-ac-f:last-of-type,.ot-ac-f[open],.ot-ac-f:has(+.ot-ac-f[open])){border-end-start-radius:var(--ac-r,1rem);border-end-end-radius:var(--ac-r,1rem)}
[data-ac-lift]>.ot-ac-f[open]:not(:first-of-type){margin-top:.75rem}[data-ac-lift]>.ot-ac-f[open]:not(:last-of-type){margin-bottom:.75rem}[data-ac-lift]>.ot-ac-f[open]+.ot-ac-f,[data-ac-lift]>.ot-ac-f[open]+.ot-ac-f[open]{margin-top:0}
@media(prefers-reduced-motion:reduce){[data-ac-lift]>.ot-ac-f{transition:none}}
"#;

const COLUMNS: &str = r#"@media(min-width:48rem){[data-ac-cols="2"]{grid-template-columns:repeat(2,minmax(0,1fr))}[data-ac-cols="3"]{grid-template-columns:repeat(3,minmax(0,1fr))}}
"#;

const STAGE: &str = r#"@media(min-width:48rem){[data-ac-stage]{position:relative;isolation:isolate;min-height:24rem;padding-inline-end:calc(50% + .5rem)}[data-ac-stage]::after{content:"";position:absolute;z-index:-1;inset-block:.75rem;inset-inline-end:.75rem;width:calc(50% - 1rem);border-radius:calc(var(--ac-r,1rem)*.75);background:var(--ac-tint)}
[data-ac-stage] :is(.ot-ac-f,.ot-ac-b){position:static}[data-ac-stage] .ot-ac-pic{position:absolute;inset-block:.75rem;inset-inline-end:.75rem;width:calc(50% - 1rem);margin:0;animation:ot-ac-pic .55s cubic-bezier(.22,1,.36,1)}[data-ac-stage] .ot-ac-pic img{height:100%;max-height:none}[data-ac-stage]>.ot-ac-f[open]>.ot-ac-s{pointer-events:none}}
@keyframes ot-ac-pic{from{opacity:0;scale:1.03}}@media(prefers-reduced-motion:reduce){[data-ac-stage] .ot-ac-pic{animation:none}}
"#;

const SKINS: [(&str, &str, &str); 6] = [
    (
        "neon",
        ".ot-ac[data-ac-skin=neon]{--ac-p:#0b0716;--ac-ink:#f5e8ff;--ac-dim:#c6b3dd;--ac-line:rgb(217 70 239/.28);--ac-wash:rgb(217 70 239/.1);--ac-mix:#fff}.ot-ac[data-ac-skin=neon]:not([data-ac-hue]){--ac-h:#e879f9;--ac-fill:#e879f9;--ac-on:#1a0626}",
        "[data-ac-skin=neon][data-ac-look],[data-ac-skin=neon] [data-ac-look]{border-color:color-mix(in oklab,var(--ac-h) 55%,transparent);background:var(--ac-p);box-shadow:0 0 34px -8px color-mix(in oklab,var(--ac-h) 75%,transparent)}[data-ac-skin=neon] .ot-ac-f[open]>.ot-ac-s .ot-ac-q{text-shadow:0 0 18px var(--ac-h)}",
    ),
    (
        "aurora",
        "",
        "[data-ac-skin=aurora][data-ac-look],[data-ac-skin=aurora] [data-ac-look]{background:radial-gradient(90% 130% at 0 0,rgb(56 189 248/.2),transparent 60%),radial-gradient(80% 120% at 100% 0,rgb(168 85 247/.2),transparent 60%),radial-gradient(90% 90% at 60% 100%,rgb(52 211 153/.18),transparent 65%),var(--ac-p)}",
    ),
    (
        "clay",
        ".ot-ac[data-ac-skin=clay]{--ac-p:#fff4ec;--ac-ink:#5b2c12;--ac-dim:#7c4a2d;--ac-line:rgb(194 65 12/.16);--ac-wash:rgb(234 88 12/.08);--ac-mix:#431407}.ot-ac[data-ac-skin=clay]:not([data-ac-hue]){--ac-h:#ea580c;--ac-fill:#b8420a;--ac-on:#fff}.ot-ac[data-ac-skin=clay]:not([data-ac-round]){--ac-r:1.5rem}",
        "[data-ac-skin=clay][data-ac-look],[data-ac-skin=clay] [data-ac-look]{border-color:transparent;background:var(--ac-p);box-shadow:inset 0 2px 3px #fff,inset 0 -5px 10px rgb(194 65 12/.14),0 18px 32px -18px rgb(124 45 18/.5)}",
    ),
    (
        "crystal",
        "",
        "[data-ac-skin=crystal][data-ac-look],[data-ac-skin=crystal] [data-ac-look]{border-color:color-mix(in oklab,var(--ac-h,#38bdf8) 26%,var(--ac-line));background:linear-gradient(135deg,color-mix(in oklab,var(--ac-h,#38bdf8) 16%,var(--ac-p)),var(--ac-p) 42%,color-mix(in oklab,var(--ac-h,#38bdf8) 9%,var(--ac-p)));box-shadow:inset 0 1px 0 rgb(255 255 255/.5),inset 0 0 24px rgb(255 255 255/.08),0 24px 44px -28px color-mix(in oklab,var(--ac-h,#38bdf8) 60%,#000)}",
    ),
    (
        "terminal",
        ".ot-ac[data-ac-skin=terminal]{--ac-p:#07130b;--ac-ink:#a7f3c0;--ac-dim:#7cc798;--ac-line:rgb(74 222 128/.24);--ac-wash:rgb(74 222 128/.1);--ac-mix:#dcfce7}.ot-ac[data-ac-skin=terminal]:not([data-ac-hue]){--ac-h:#4ade80;--ac-fill:#4ade80;--ac-on:#052e16}.ot-ac[data-ac-skin=terminal]:not([data-ac-round]){--ac-r:.375rem}",
        "[data-ac-skin=terminal]{font-family:ui-monospace,SFMono-Regular,Menlo,monospace}[data-ac-skin=terminal][data-ac-look],[data-ac-skin=terminal] [data-ac-look]{border-color:rgb(74 222 128/.35);background:var(--ac-p)}[data-ac-skin=terminal] .ot-ac-q::before{content:\"> \";color:var(--ac-h)}[data-ac-skin=terminal] .ot-ac-q{letter-spacing:0;font-weight:500}",
    ),
    (
        "paper",
        ".ot-ac[data-ac-skin=paper]{--ac-p:#fbf5e6;--ac-ink:#3f2d17;--ac-dim:#6b5333;--ac-line:rgb(120 72 20/.22);--ac-wash:rgb(120 72 20/.07);--ac-mix:#2a1c0c}.ot-ac[data-ac-skin=paper]:not([data-ac-hue]){--ac-h:#9a5b13;--ac-fill:#7c480d;--ac-on:#fff}.ot-ac[data-ac-skin=paper]:not([data-ac-round]){--ac-r:.25rem}",
        "[data-ac-skin=paper]{font-family:ui-serif,Georgia,serif}[data-ac-skin=paper][data-ac-look],[data-ac-skin=paper] [data-ac-look]{background:var(--ac-p);box-shadow:0 1px 1px rgb(63 45 23/.1),0 16px 26px -20px rgb(63 45 23/.6)}[data-ac-skin=paper] .ot-ac-q{letter-spacing:0}",
    ),
];

#[derive(Clone, Debug, Default)]
pub struct Wants {
    pub hues: Vec<String>,
    pub skin: Option<&'static str>,
    pub tools: bool,
    pub path: bool,
    pub stage: bool,
    pub lift: bool,
    pub columns: bool,
}

fn dye(name: &str) -> String {
    let code = hex(name);
    let (fill, on) = match name {
        "amber" | "yellow" | "lime" => (code.to_string(), "#1c1917"),
        _ => (format!("color-mix(in oklab,{code} 82%,#0c0a09)"), "#fff"),
    };
    format!("[data-ac-hue={name}]{{--ac-h:{code};--ac-fill:{fill};--ac-on:{on}}}")
}

pub fn sheet(wants: &Wants) -> String {
    let mut out = String::from("@layer theme,base,components,utilities;@layer components{");
    out.extend(wants.hues.iter().map(|name| dye(name)));
    out.push_str(BASE);
    let more = [(wants.tools, TOOLS), (wants.path, PATH), (wants.lift, LIFT), (wants.columns, COLUMNS), (wants.stage, STAGE)];
    more.into_iter().filter(|(on, _)| *on).for_each(|(_, css)| out.push_str(css));
    let skin = SKINS.iter().find(|(name, ..)| Some(*name) == wants.skin);
    out.push_str(skin.map_or("", |(_, _, look)| look));
    out.push('}');
    out.push_str(skin.map_or("", |(_, tones, _)| tones));
    out
}
