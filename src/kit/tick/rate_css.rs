use crate::Variant;

const SHAPES: [(&str, &str); 10] = [
    ("star", "M12 3.1l2.7 5.6 6.1.85-4.45 4.3 1.08 6.1L12 17l-5.43 2.95 1.08-6.1L3.2 9.55l6.1-.85z"),
    ("heart", "M12 20.2C5.6 15.8 2.9 12.6 2.9 8.9c0-2.7 2-4.6 4.5-4.6 1.9 0 3.6 1 4.6 2.8 1-1.8 2.7-2.8 4.6-2.8 2.5 0 4.5 1.9 4.5 4.6 0 3.7-2.7 6.9-9.1 11.3z"),
    ("flame", "M12.6 2.8c.5 3.7 6.1 5.9 6.1 11.6 0 3.8-2.9 6.8-6.7 6.8s-6.7-2.8-6.7-6.6c0-2.6 1.3-4.4 2.8-5.8.3 1.6 1 2.6 2.1 3.1-.4-3.4.4-6.6 2.4-9.1z"),
    ("bolt", "M13.4 2.9L5.2 13.2h5.6l-1.1 7.9 8.9-11.1h-5.9z"),
    ("diamond", "M12 3l9 9-9 9-9-9z"),
    ("leaf", "M20 4C11.2 3.8 4.9 7 4.9 13.4c0 1.5.4 2.8 1.1 3.8L4 20.4c2-.3 2.5-1.5 3.2-2.2.9.5 2 .7 3.2.7C17.9 18.9 20 11.6 20 4z"),
    ("crown", "M3.4 7.8l4.4 3.5L12 4.7l4.2 6.6 4.4-3.5-1.8 11.3H5.2z"),
    ("drop", "M12 2.9c3.3 4.3 6.3 7.4 6.3 11.4a6.3 6.3 0 0 1-12.6 0C5.7 10.3 8.7 7.2 12 2.9z"),
    ("circle", "M12 3.6a8.4 8.4 0 1 1 0 16.8a8.4 8.4 0 1 1 0-16.8z"),
    ("square", "M7 4.2h10A2.8 2.8 0 0 1 19.8 7v10a2.8 2.8 0 0 1-2.8 2.8H7A2.8 2.8 0 0 1 4.2 17V7A2.8 2.8 0 0 1 7 4.2z"),
];

const BASE: &str = r#".ot-rt{--rt-s:1.75rem;--rt-gap:.2rem;--rt-pad:.1rem;--rt-fill:var(--ck-h);--rt-rest:color-mix(in oklab,var(--ck-ink) 16%,var(--ck-p));display:inline-flex;flex-direction:column;align-items:flex-start;gap:.55rem;vertical-align:middle}.ot-rt[data-hue=amber]{--ck-h:#f59e0b}.ot-rt[data-hue=yellow]{--ck-h:#eab308}.ot-rt[data-size=xs]{--rt-s:1.05rem;--rt-gap:.1rem}.ot-rt[data-size=sm]{--rt-s:1.35rem;--rt-gap:.15rem}.ot-rt[data-size=lg]{--rt-s:2.2rem}.ot-rt[data-size=xl]{--rt-s:2.8rem}.ot-rt[data-off]{opacity:.5}.ot-rt[data-wide]{display:flex;width:100%;align-items:stretch}
.ot-rt-head{display:flex;flex-wrap:wrap;align-items:center;gap:.3rem .6rem;width:100%;min-height:1.6rem}.ot-rt-title{font-size:1em;font-weight:600}.ot-rt-star{margin-inline-start:.2em;color:#ef4444}.ot-rt-tools{display:flex;gap:.2rem;margin-inline-start:auto}.ot-rt-line{display:flex;flex-wrap:wrap;align-items:center;gap:.35rem .7rem;max-width:100%}.ot-rt-list{position:relative;display:grid;grid-template-columns:repeat(var(--rt-n),minmax(0,calc(var(--rt-s) + var(--rt-gap))));margin-inline:calc(var(--rt-gap)/-2)}.ot-rt-list[data-upright]{display:flex;flex-direction:column-reverse;width:calc(var(--rt-s) + var(--rt-gap))}
.ot-rt-item{position:relative;display:block;padding:var(--rt-pad) calc(var(--rt-gap)/2)}.ot-rt-art{position:relative;display:block;aspect-ratio:1}.ot-rt-back,.ot-rt-front{position:absolute;inset:0;display:grid;place-items:center;-webkit-mask:var(--rt-mask) center/100% 100% no-repeat;mask:var(--rt-mask) center/100% 100% no-repeat}.ot-rt-back{background:var(--rt-rest)}.ot-rt-front{background:var(--rt-fill);clip-path:inset(0 calc(100% - var(--rt-f,0)*100%) 0 0)}.ot-rt-list[data-upright] .ot-rt-front{clip-path:inset(calc(100% - var(--rt-f,0)*100%) 0 0 0)}
.ot-rt-in{appearance:none;position:absolute;inset:0;width:100%;height:100%;margin:0;opacity:0;pointer-events:none}.ot-rt-cut{position:absolute;z-index:2;top:0;bottom:0;left:0;width:100%;cursor:pointer;-webkit-tap-highlight-color:transparent;-webkit-user-select:none;user-select:none}.ot-rt[data-still] .ot-rt-cut,.ot-rt[data-off] .ot-rt-cut{cursor:default}.ot-rt-item:has(.ot-rt-in:focus-visible)::before{content:"";position:absolute;inset:-.1rem;border:2px solid var(--ck-h);border-radius:.55rem}.ot-rt-hide{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}
.ot-rt-pad{appearance:none;display:none;position:absolute;z-index:3;inset:-.35rem 0;width:100%;height:calc(100% + .7rem);margin:0;opacity:0;touch-action:pan-y}.ot-rt-pad::-webkit-slider-runnable-track{height:100%}.ot-rt-pad::-webkit-slider-thumb{appearance:none;width:1px;height:100%}.ot-rt-pad::-moz-range-thumb{width:1px;height:100%;border:0}@media(pointer:coarse){.ot-rt-pad{display:block}.ot-rt-list[data-upright] .ot-rt-pad{display:none}}
.ot-rt-score{display:inline-flex;align-items:baseline;gap:.15em;font-size:1.05em;font-weight:700;font-variant-numeric:tabular-nums}.ot-rt-score>small{color:var(--ck-dim);font-size:.8em;font-weight:500}.ot-rt-note{color:var(--ck-dim);font-variant-numeric:tabular-nums}.ot-rt-says{padding:.15em .7em;border-radius:99px;background:var(--ck-tint);color:var(--ck-deep);font-size:.92em;font-weight:600;white-space:nowrap}.ot-rt-says[data-none]{background:none;padding-inline:0;color:var(--ck-dim);font-weight:500}.ot-rt-hint{color:var(--ck-dim);font-size:.93em}.ot-rt-ends{display:flex;justify-content:space-between;gap:1rem;width:100%;color:var(--ck-dim);font-size:.86em}.ot-rt-body{display:grid;gap:.35rem;max-width:100%}
.ot-rt[data-busy] .ot-rt-list{opacity:.6}@media(forced-colors:active){.ot-rt-front{background:Highlight;forced-color-adjust:none}.ot-rt-back{background:GrayText;forced-color-adjust:none}}"#;

const OWN: &str = r#".ot-rt[data-own] :is(.ot-rt-back,.ot-rt-front){-webkit-mask:none;mask:none;background:none;font-size:calc(var(--rt-s)*.82);line-height:1}.ot-rt[data-own] :is(.ot-rt-back,.ot-rt-front) svg{width:100%;height:100%}.ot-rt[data-own] .ot-rt-back{color:var(--rt-rest);filter:grayscale(1);opacity:.45}.ot-rt[data-own] .ot-rt-front{color:var(--ck-h)}.ot-rt[data-own] .ot-rt-front svg{fill:color-mix(in oklab,var(--ck-h) 28%,transparent)}"#;

const ONE: &str = r#".ot-rt[data-one]{--rt-gap:.5rem;--rt-pad:.2rem}.ot-rt[data-one]:not([data-shape=numbers]){--rt-s:2.4rem}.ot-rt[data-one][data-size=xs]:not([data-shape=numbers]){--rt-s:1.6rem}.ot-rt[data-one][data-size=sm]:not([data-shape=numbers]){--rt-s:2rem}.ot-rt[data-one][data-size=lg]:not([data-shape=numbers]){--rt-s:3rem}.ot-rt[data-one][data-size=xl]:not([data-shape=numbers]){--rt-s:3.7rem}.ot-rt[data-one] .ot-rt-item{text-align:center}.ot-rt[data-one] .ot-rt-one{display:grid;place-items:center;width:100%;height:100%;color:var(--ck-edge);font-size:calc(var(--rt-s)*.8);line-height:1}.ot-rt[data-one] .ot-rt-one svg{width:100%;height:100%}.ot-rt[data-one] .ot-rt-item[data-lit] .ot-rt-one{color:var(--ck-h)}.ot-rt[data-one][data-some] .ot-rt-item:not([data-lit]) .ot-rt-one{opacity:.5}.ot-rt[data-one] .ot-rt-item[data-lit] .ot-rt-art{scale:1.16}.ot-rt-face{fill:currentColor}.ot-rt-line-art{fill:none;stroke:#1c1917;stroke-width:1.5;stroke-linecap:round;stroke-linejoin:round}.ot-rt-dark{fill:#1c1917}.ot-rt-tag{display:block;margin-top:.35rem;color:var(--ck-dim);font-size:.75rem;line-height:1.2}.ot-rt-item[data-lit] .ot-rt-tag{color:var(--ck-ink);font-weight:600}.ot-rt[data-tagged] .ot-rt-list:not([data-upright]){grid-template-columns:repeat(var(--rt-n),minmax(0,calc(var(--rt-s) + var(--rt-gap) + .9rem)))}.ot-rt[data-tagged] .ot-rt-art{width:min(var(--rt-s),100%);margin-inline:auto}"#;

const NUMBERS: &str = r#".ot-rt[data-shape=numbers]{--rt-gap:.3rem;--rt-s:2.35rem}.ot-rt[data-shape=numbers][data-size=xs]{--rt-s:1.6rem}.ot-rt[data-shape=numbers][data-size=sm]{--rt-s:2rem}.ot-rt[data-shape=numbers][data-size=lg]{--rt-s:2.8rem}.ot-rt[data-shape=numbers][data-size=xl]{--rt-s:3.3rem}.ot-rt[data-shape=numbers] .ot-rt-one{border-radius:.6rem;background:var(--ck-p);box-shadow:inset 0 0 0 1px var(--ck-line);color:var(--ck-ink);font-size:1em;font-weight:600;font-variant-numeric:tabular-nums}.ot-rt[data-shape=numbers] .ot-rt-art{height:var(--rt-s);aspect-ratio:auto}@media(max-width:30rem){.ot-rt[data-shape=numbers]{--rt-gap:.2rem}.ot-rt[data-shape=numbers] .ot-rt-one{font-size:.92em}}.ot-rt[data-shape=numbers][data-round="0"] .ot-rt-one{border-radius:0}.ot-rt[data-shape=numbers][data-round=full] .ot-rt-one{border-radius:99px}.ot-rt[data-shape=numbers] .ot-rt-item:hover:not([data-lit]) .ot-rt-one{background:var(--ck-wash)}.ot-rt[data-shape=numbers][data-some] .ot-rt-item:not([data-lit]) .ot-rt-one{opacity:1;color:var(--ck-dim)}.ot-rt[data-shape=numbers] .ot-rt-item[data-lit] .ot-rt-one{background:var(--ck-fill);box-shadow:0 8px 18px -10px var(--ck-h);color:var(--ck-on)}.ot-rt[data-shape=numbers] .ot-rt-item[data-lit] .ot-rt-art{scale:1.06}"#;

const BAR: &str = r#".ot-rt[data-shape=bar]{--rt-gap:.3rem;--rt-pad:.4rem;display:flex;width:100%;align-items:stretch}.ot-rt[data-shape=bar] .ot-rt-line{width:100%}.ot-rt[data-shape=bar] .ot-rt-body{flex:1;min-width:8rem}.ot-rt[data-shape=bar] .ot-rt-list:not([data-upright]){grid-template-columns:repeat(var(--rt-n),minmax(0,1fr))}.ot-rt[data-shape=bar] .ot-rt-art{height:calc(var(--rt-s)*.32);aspect-ratio:auto}.ot-rt[data-shape=bar] :is(.ot-rt-back,.ot-rt-front){-webkit-mask:none;mask:none;border-radius:99px}.ot-rt[data-shape=bar][data-round="0"] :is(.ot-rt-back,.ot-rt-front){border-radius:0}"#;

const SUMMARY: &str = r#".ot-rt-sum{display:grid;grid-template-columns:auto minmax(0,1fr);align-items:center;gap:1rem 2rem;width:100%}.ot-rt-big{display:grid;justify-items:center;gap:.35rem;text-align:center}.ot-rt-huge{font-size:3.2em;font-weight:700;font-variant-numeric:tabular-nums;letter-spacing:-.04em;line-height:1}.ot-rt-rows{display:grid;gap:.1rem;min-width:0}.ot-rt-row{display:grid;grid-template-columns:1.6em 1fr 2.8em;align-items:center;gap:.6em;width:100%;padding:.22em .45em;border-radius:.5em;color:var(--ck-dim);font-size:.93em;font-variant-numeric:tabular-nums;text-align:start}.ot-rt-row>span:last-child{text-align:end}button.ot-rt-row{cursor:pointer}button.ot-rt-row:hover{background:var(--ck-wash);color:var(--ck-ink)}button.ot-rt-row:focus-visible{outline:2px solid var(--ck-h)}button.ot-rt-row[aria-pressed=true]{background:var(--ck-tint);color:var(--ck-deep);font-weight:600}.ot-rt-rows:has([aria-pressed=true]) .ot-rt-row:not([aria-pressed=true]){opacity:.55}.ot-rt-track{height:.5em;overflow:hidden;border-radius:99px;background:var(--rt-rest)}.ot-rt-track>span{display:block;width:var(--rt-w);height:100%;border-radius:inherit;background:var(--rt-fill)}@media(max-width:26rem){.ot-rt-sum{grid-template-columns:minmax(0,1fr)}}"#;

const MORE: &str = r#".ot-rt-more{display:grid;grid-template-rows:0fr;width:100%;margin-top:-.55rem;visibility:hidden}.ot-rt-more>div{display:grid;gap:.6rem;min-height:0;overflow:hidden}.ot-rt-more[data-open]{grid-template-rows:1fr;margin-top:.15rem;visibility:visible}.ot-rt-more[data-open]>div{overflow:visible}.ot-rt-tags{display:flex;flex-wrap:wrap;gap:.4rem}.ot-rt-chip{min-height:2rem;padding:0 .85rem;border-radius:99px;box-shadow:inset 0 0 0 1px var(--ck-line);color:var(--ck-ink);font-size:.8125rem;font-weight:500;cursor:pointer}.ot-rt-chip:hover{background:var(--ck-wash)}.ot-rt-chip[aria-pressed=true]{background:var(--ck-tint);box-shadow:inset 0 0 0 1.5px var(--ck-h);color:var(--ck-deep);font-weight:600}.ot-rt-chip:focus-visible{outline:2px solid var(--ck-h);outline-offset:2px}.ot-rt-thanks{display:inline-flex;align-items:center;gap:.45em;color:var(--ck-ok);font-weight:600}.ot-rt-thanks svg{width:1.15em;height:1.15em}"#;

const MOVE: &str = r#"[data-live] .ot-rt-front{transition:clip-path .3s cubic-bezier(.3,.9,.3,1) calc(var(--rt-i,0)*26ms),background-color .25s}[data-preview] .ot-rt-front{transition:clip-path .12s ease-out,background-color .25s}.ot-rt-art{transition:scale .35s var(--ck-spring),translate .35s var(--ck-spring)}.ot-rt:not([data-still],[data-off]) .ot-rt-item:hover .ot-rt-art{scale:1.18}.ot-rt:not([data-still],[data-off]) .ot-rt-item:active .ot-rt-art{scale:.9}.ot-rt[data-shape=bar] .ot-rt-item:hover .ot-rt-art{scale:1 1.5}.ot-rt-one{transition:color .2s,opacity .2s,background-color .2s,box-shadow .25s}.ot-rt-says{animation:ot-ck-pop .3s var(--ck-spring)}[data-live] .ot-rt-score>b{animation:ot-ck-swap .24s ease-out}.ot-rt[data-shake=odd] .ot-rt-list{animation:ot-ck-odd .34s}.ot-rt[data-shake=even] .ot-rt-list{animation:ot-ck-even .34s}.ot-rt-thanks{animation:ot-ck-pop .4s var(--ck-spring)}
.ot-rt-more{transition:grid-template-rows .36s cubic-bezier(.2,.9,.3,1),margin .36s,visibility .36s}.ot-rt-more>div{opacity:0;translate:0 -.4rem;transition:opacity .25s,translate .36s cubic-bezier(.2,.9,.3,1),overflow .36s allow-discrete}.ot-rt-more[data-open]>div{opacity:1;translate:none}.ot-rt-chip{transition:background-color .15s,box-shadow .2s,scale .3s var(--ck-spring)}.ot-rt-chip:active{scale:.94}.ot-rt-row{transition:background-color .15s,opacity .2s}.ot-rt-track>span{transform-origin:0 50%;animation:ot-rt-grow .8s cubic-bezier(.2,.9,.3,1) both;animation-delay:calc(var(--rt-i,0)*70ms)}@keyframes ot-rt-grow{from{scale:0 1}}@keyframes ot-rt-wait{50%{opacity:.35}}.ot-rt[data-busy] .ot-rt-list{animation:ot-rt-wait 1.2s ease-in-out infinite}"#;

const MOTIONS: [(&str, &str, &str); 6] = [
    ("pop", ".5s var(--ck-spring)", "from{scale:.55}"),
    ("jump", ".55s ease", "30%{translate:0 -45%}55%{translate:0 0;scale:1.12 .86}78%{translate:0 -10%}"),
    ("spin", ".6s cubic-bezier(.3,1.2,.4,1)", "from{rotate:-216deg;scale:.4}"),
    ("flip", ".6s cubic-bezier(.3,.9,.3,1)", "from{transform:perspective(8rem) rotateY(-180deg)}"),
    ("jelly", ".6s ease", "25%{scale:1.3 .72}45%{scale:.82 1.2}65%{scale:1.1 .92}82%{scale:.97 1.04}"),
    ("tada", ".7s ease", "15%{scale:.86;rotate:-10deg}35%,55%{scale:1.2;rotate:10deg}45%,65%{scale:1.2;rotate:-10deg}"),
];

const SKINS: [(&str, &str); 5] = [
    ("glow", ".ot-rt[data-skin~=glow] .ot-rt-item[data-lit]{filter:drop-shadow(0 0 .32rem color-mix(in oklab,var(--ck-h) 75%,transparent))}"),
    ("neon", ".ot-rt[data-skin~=neon]{--rt-fill:color-mix(in oklab,var(--ck-h) 72%,#fff);--rt-rest:color-mix(in oklab,var(--ck-h) 24%,var(--ck-p))}.ot-rt[data-skin~=neon] .ot-rt-item[data-lit]{filter:drop-shadow(0 0 .05rem var(--ck-h)) drop-shadow(0 0 .35rem var(--ck-h))}"),
    ("aurora", ".ot-rt[data-skin~=aurora] .ot-rt-item{--rt-fill:linear-gradient(100deg,#22d3ee,#818cf8 30%,#e879f9 62%,#fb923c) calc(var(--rt-i,0)/max(1,var(--rt-n) - 1)*100%) 0/calc(var(--rt-n)*100%) 100%}.ot-rt[data-skin~=aurora] .ot-rt-item[data-lit]{filter:drop-shadow(0 .2rem .35rem rgb(168 85 247/.35))}"),
    ("clay", ".ot-rt[data-skin~=clay]{--rt-fill:radial-gradient(circle at 36% 28%,color-mix(in oklab,var(--ck-h) 45%,#fff),var(--ck-h) 52%,color-mix(in oklab,var(--ck-h) 78%,#000))}.ot-rt[data-skin~=clay] .ot-rt-item{filter:drop-shadow(0 .18rem .2rem rgb(0 0 0/.18))}"),
    ("raised", ".ot-rt[data-skin~=raised]{--rt-fill:linear-gradient(color-mix(in oklab,var(--ck-h) 70%,#fff),var(--ck-h) 55%,color-mix(in oklab,var(--ck-h) 80%,#000))}.ot-rt[data-skin~=raised] .ot-rt-item{filter:drop-shadow(0 1px 0 rgb(0 0 0/.35)) drop-shadow(0 2px 2px rgb(0 0 0/.2))}"),
];

const BURST: &str = r#"@media(prefers-reduced-motion:no-preference){.ot-rt[data-beat][data-burst~=burst] .ot-rt-item[data-pick]::after{content:"";position:absolute;inset:0;z-index:1;width:4px;height:4px;margin:auto;border-radius:50%;opacity:0;pointer-events:none;box-shadow:0 -1.7rem #f97316,1.05rem -1.3rem #eab308,1.65rem -.35rem #22c55e,1.45rem .85rem #06b6d4,.55rem 1.6rem #3b82f6,-.55rem 1.6rem #8b5cf6,-1.45rem .85rem #d946ef,-1.65rem -.35rem #ef4444,-1.05rem -1.3rem #f59e0b}.ot-rt[data-beat=odd][data-burst~=burst] .ot-rt-item[data-pick]::after{animation:ot-rt-burst-odd .7s ease-out .1s}.ot-rt[data-beat=even][data-burst~=burst] .ot-rt-item[data-pick]::after{animation:ot-rt-burst-even .7s ease-out .1s}@keyframes ot-rt-burst-odd{0%{opacity:1;scale:.2}55%{opacity:1}100%{opacity:0;scale:1.35}}@keyframes ot-rt-burst-even{0%{opacity:1;scale:.2}55%{opacity:1}100%{opacity:0;scale:1.35}}}"#;

fn mask(shape: &str, line: bool) -> String {
    let path = SHAPES.iter().find(|(name, _)| *name == shape).map_or(SHAPES[0].1, |(_, path)| path);
    let paint = if line { "fill='none' stroke-width='1.6'" } else { "stroke-width='1.8'" };
    format!("url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24'%3E%3Cpath d='{path}' {paint} stroke='black' stroke-linejoin='round'/%3E%3C/svg%3E\")")
}

pub struct Wear<'a> {
    pub shape: &'a str,
    pub motion: Option<&'a str>,
    pub variant: Option<Variant>,
    pub words: &'a [&'static str],
    pub own: bool,
    pub one: bool,
    pub summary: bool,
    pub more: bool,
}

pub fn known(shape: &str) -> bool {
    SHAPES.iter().any(|(name, _)| *name == shape)
}

pub fn sheet(wear: &Wear) -> String {
    let mut out = String::from(BASE);
    if known(wear.shape) && !wear.own && !wear.one {
        out.push_str(&format!(".ot-rt[data-shape={}]{{--rt-mask:{}}}", wear.shape, mask(wear.shape, false)));
        if matches!(wear.variant, Some(Variant::Outline | Variant::Dashed | Variant::Ghost)) {
            out.push_str(&format!(".ot-rt:is([data-paint=outline],[data-paint=ghost])[data-shape={}] .ot-rt-back{{--rt-mask:{};background:var(--ck-edge)}}", wear.shape, mask(wear.shape, true)));
        }
    }
    match wear.variant {
        Some(Variant::Soft) => out.push_str(".ot-rt[data-paint=soft]{--rt-rest:color-mix(in oklab,var(--ck-h) 22%,var(--ck-p))}"),
        Some(Variant::Gradient) => out.push_str(".ot-rt[data-paint=gradient]{--rt-fill:linear-gradient(140deg,color-mix(in oklab,var(--ck-h) 45%,#fff),var(--ck-h) 60%,color-mix(in oklab,var(--ck-h) 80%,#000))}"),
        Some(Variant::Glass) => out.push_str(".ot-rt[data-paint=glass]{--rt-fill:color-mix(in oklab,var(--ck-h) 72%,transparent);--rt-rest:color-mix(in oklab,var(--ck-ink) 9%,transparent)}"),
        _ => {}
    }
    let parts = [
        (wear.own, OWN),
        (wear.one, ONE),
        (wear.shape == "numbers", NUMBERS),
        (wear.shape == "bar", BAR),
        (wear.summary, SUMMARY),
        (wear.more, MORE),
        (wear.words.contains(&"burst"), BURST),
    ];
    out.extend(parts.into_iter().filter(|(on, _)| *on).map(|(_, css)| css));
    out.extend(SKINS.iter().filter(|(name, _)| wear.words.contains(name)).map(|(_, css)| *css));
    if wear.motion == Some("none") {
        out.push_str(".ot-rt[data-move=none] *{transition:none!important;animation:none!important}");
        return out;
    }
    out.push_str("@media(prefers-reduced-motion:no-preference){");
    out.push_str(MOVE);
    let (name, pace, frames) = MOTIONS.iter().find(|(name, ..)| wear.motion == Some(name)).unwrap_or(&MOTIONS[0]);
    for beat in ["odd", "even"] {
        out.push_str(&format!("@keyframes ot-rt-{name}-{beat}{{{frames}}}.ot-rt[data-move={name}][data-beat={beat}] .ot-rt-item[data-lit]>.ot-rt-art{{animation:ot-rt-{name}-{beat} {pace} calc(var(--rt-i,0)*45ms) backwards}}"));
    }
    out.push('}');
    out
}
