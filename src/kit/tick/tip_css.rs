use super::{Kid, Part};

const BLOCKS: [(&str, &str); 24] = [
    ("ot-tt-r", ".ot-tt-r{display:flex;align-items:center;gap:.5em}"),
    ("ot-tt-c", ".ot-tt-c{display:grid;grid-template-columns:minmax(0,1fr);gap:.6em}"),
    ("ot-tt-m", ".ot-tt-m{display:grid;grid-template-columns:minmax(0,1fr)}"),
    ("ot-tt-under", ".ot-tt-under{padding:.6rem .5rem .45rem}"),
    ("ot-tt-h", ".ot-tt-h{display:flex;align-items:flex-start;gap:.6em}.ot-tt-h[data-one=true]{align-items:center}"),
    ("ot-tt-w", ".ot-tt-w{display:grid;flex:1;min-width:0;gap:.15em;overflow-wrap:anywhere}.ot-tt-w>b{font-weight:600;line-height:1.35}"),
    ("ot-tt-x", ".ot-tt-x{font-weight:400;line-height:1.5;opacity:var(--tt-dim,1)}"),
    ("ot-tt-i", ".ot-tt-i{display:inline-flex;flex:none;color:var(--tt-k,currentColor)}.ot-tt-i>svg{width:1.3em;height:1.3em}"),
    (
        "ot-tt-pic",
        ".ot-tt-pic{display:block;overflow:hidden;aspect-ratio:16/9;border-radius:.45rem;background:linear-gradient(135deg,color-mix(in oklab,currentColor 18%,transparent),color-mix(in oklab,currentColor 6%,transparent))}.ot-tt-pic>*{display:block;width:100%;height:auto;min-height:100%;max-height:100%;object-fit:cover}",
    ),
    (
        "ot-tt-who",
        ".ot-tt-who{position:relative;display:grid;flex:none;place-items:center;width:2.4em;height:2.4em;border-radius:50%;background:color-mix(in oklab,currentColor 16%,transparent);font-weight:600}.ot-tt-who>span{font-size:.85em}.ot-tt-who>img{position:absolute;inset:0;width:100%;height:auto;min-height:100%;max-height:100%;border-radius:50%;object-fit:cover}.ot-tt-who>.ot-tt-dot{position:absolute;right:-.15em;bottom:-.15em;box-sizing:border-box;width:.95em;height:.95em;border:2px solid var(--tt-ground,#1c1917);border-radius:50%;background:#22c55e;font-size:1em}.ot-tt-who>.ot-tt-dot[data-s=away]{background:linear-gradient(#f59e0b 50%,#b45309 0)}.ot-tt-who>.ot-tt-dot[data-s=busy]{background:linear-gradient(#ef4444 34%,#fff 0 62%,#ef4444 0)}.ot-tt-who>.ot-tt-dot[data-s=off]{background:radial-gradient(var(--tt-ground,#1c1917) 34%,#a8a29e 0)}",
    ),
    (
        "ot-tt-n",
        ".ot-tt-n{display:flex;align-items:baseline;gap:.5em;font-variant-numeric:tabular-nums}.ot-tt-n>b{font-size:1.65em;font-weight:650;line-height:1.1;letter-spacing:-.02em}.ot-tt-r>.ot-tt-n>b{font-size:1em;letter-spacing:0}.ot-tt-tr{font-weight:600}",
    ),
    (
        "ot-tt-ch",
        ".ot-tt-ch{display:block;width:100%;height:2.6em;overflow:visible}.ot-tt-ar{fill:currentColor;opacity:.13}.ot-tt-li,.ot-tt-en{fill:none;stroke:currentColor;stroke-width:1.75;stroke-linecap:round;stroke-linejoin:round}.ot-tt-en{stroke-width:6}@media(prefers-reduced-motion:no-preference){.ot-tt-ch{animation:ot-tt-wipe .55s cubic-bezier(.22,1,.36,1) both}}@keyframes ot-tt-wipe{from{clip-path:inset(-8px 100% -8px -8px)}to{clip-path:inset(-8px)}}",
    ),
    (
        "ot-tt-rows",
        ".ot-tt-rows{display:grid;gap:.35em;font-variant-numeric:tabular-nums}.ot-tt-row{display:flex;align-items:center;gap:.55em;min-width:0}.ot-tt-row>span{flex:1;min-width:0;font-weight:400;opacity:var(--tt-dim,1);overflow-wrap:anywhere}.ot-tt-row>b{font-weight:600}.ot-tt-row>i{flex:none;width:.6em;height:.6em;border-radius:.2em;background:#fb923c}.ot-tt-row>i[data-c=\"1\"]{background:#38bdf8}.ot-tt-row>i[data-c=\"2\"]{background:#34d399}.ot-tt-row>i[data-c=\"3\"]{background:#a78bfa}.ot-tt-row>i[data-c=\"4\"]{background:#f472b6}.ot-tt-row>i[data-c=\"5\"]{background:#facc15}",
    ),
    ("ot-tt-rt", ".ot-tt-rt{display:inline-flex;align-items:center;gap:.5em}.ot-tt-rt>svg{width:5.6em;height:1.12em;fill:currentColor}.ot-tt-rt>b{font-weight:600}.ot-tt-gold{fill:#f59e0b}"),
    (
        "ot-tt-bar",
        ".ot-tt-bar{display:flex;align-items:center;gap:.7em;font-variant-numeric:tabular-nums}.ot-tt-bar>svg{flex:1;min-width:0;height:.42em;border-radius:1em;fill:currentColor}.ot-tt-bar>b{font-weight:600}@media(prefers-reduced-motion:no-preference){.ot-tt-go{animation:ot-tt-go .6s cubic-bezier(.22,1,.36,1) both}}@keyframes ot-tt-go{from{scale:0 1}}",
    ),
    ("ot-tt-sws", ".ot-tt-sws{display:flex;flex-wrap:wrap;gap:.4em .7em}.ot-tt-sw{display:inline-flex;align-items:center;gap:.4em;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:.95em;font-weight:400}.ot-tt-sw>svg{width:1.5em;height:1.5em}.ot-tt-sw rect{stroke:currentColor;stroke-opacity:.25;stroke-width:1}"),
    (
        "ot-tt-st",
        ".ot-tt-st{display:grid;gap:.5em;counter-reset:ot-tt-st}.ot-tt-st>span{position:relative;padding-left:1.9em;font-weight:400;line-height:1.45;counter-increment:ot-tt-st}.ot-tt-st>span::before{content:counter(ot-tt-st);position:absolute;left:0;top:.05em;display:grid;place-items:center;width:1.4em;height:1.4em;border-radius:50%;background:color-mix(in oklab,currentColor 18%,transparent);font-size:.92em;font-weight:600;line-height:1}",
    ),
    ("ot-tt-code", ".ot-tt-code{display:block;overflow-x:auto;padding:.55em .7em;border-radius:.45rem;background:color-mix(in oklab,currentColor 10%,transparent);font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:.95em;font-weight:400;line-height:1.5;white-space:pre;scrollbar-width:none}"),
    (
        "ot-tt-more",
        ".ot-tt-more{display:grid;grid-template-rows:1fr;border-top:1px solid color-mix(in oklab,currentColor 18%,transparent)}.ot-tt-more>span{min-height:0;overflow:hidden}.ot-tt-more>span>span{display:block;padding-top:.6em}@media(prefers-reduced-motion:no-preference){.ot-tt-more{position:relative;animation:ot-tt-more .34s cubic-bezier(.22,1,.36,1) .9s both}.ot-tt-more::before{content:\"\";position:absolute;inset:-1px 0 auto;height:1px;background:currentColor;transform-origin:0 0;animation:ot-tt-wait .9s linear both,ot-tt-gone .3s .9s both}}@keyframes ot-tt-more{from{grid-template-rows:0fr;margin-bottom:-.6em}}@keyframes ot-tt-wait{from{scale:0 1}}@keyframes ot-tt-gone{to{opacity:0}}",
    ),
    (
        "ot-tt-f",
        ".ot-tt-f{display:flex;flex-wrap:wrap;align-items:center;gap:.5em .8em}.ot-tt-a{display:inline-flex;align-items:center;gap:.3em;border-radius:.25rem;color:inherit;font-weight:600;text-decoration:underline;text-decoration-color:color-mix(in oklab,currentColor 40%,transparent);text-underline-offset:.25em}.ot-tt-a:hover{text-decoration-color:currentColor}.ot-tt-a:focus-visible{outline:2px solid currentColor;outline-offset:3px}.ot-tt-a svg{width:1.05em;height:1.05em;transition:translate .16s}.ot-tt-a:hover svg{translate:2px 0}",
    ),
    (
        "ot-tt-ok",
        ".ot-tt-ok{display:grid;place-items:center;width:1.35em;height:1.35em;border-radius:50%;background:#34d399;color:#022c22}.ot-tt-ok>svg{width:1em;height:1em;fill:none;stroke:currentColor;stroke-width:2.4;stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:14.2}@media(prefers-reduced-motion:no-preference){.ot-tt-ok{animation:ot-tt-ok .3s cubic-bezier(.34,1.5,.64,1) both}.ot-tt-ok>svg{animation:ot-tt-tick .26s .1s ease-out both}}@keyframes ot-tt-ok{from{scale:.4}}@keyframes ot-tt-tick{from{stroke-dashoffset:14.2}to{stroke-dashoffset:0}}",
    ),
    ("ot-tt-tm", ".ot-tt-r:has(>.ot-tt-tm){padding-bottom:.35em}.ot-tt-tm{position:absolute;inset:auto .75rem 4px;height:2px;border-radius:2px;background:currentColor;opacity:.55;transform-origin:0 50%;animation:ot-tt-tm linear both}@keyframes ot-tt-tm{to{scale:0 1}}"),
    ("ot-tt-ty", "@media(prefers-reduced-motion:no-preference){.ot-tt-ty{animation:ot-tt-ty .55s steps(26) .06s both}}@keyframes ot-tt-ty{from{clip-path:inset(0 100% 0 0)}to{clip-path:inset(0)}}"),
    ("ot-tt-tr", ".ot-tt-tr{white-space:nowrap}"),
];

pub const CUT: &str = "@keyframes ot-tt-cut{from,to{--tt-cut:block}}";

pub const GLIDE: &str = r#"@supports(interest-delay:0s) and (anchor-scope:all){.ot-tt-gl{--tt-l:0;anchor-scope:--ot-tt-old,--ot-tt-tail;transition:--tt-g 1ms .3s allow-discrete,--tt-l 1ms .3s allow-discrete}.ot-tt-gl:hover{--tt-l:1;transition:--tt-g 1ms .4s allow-discrete,--tt-l 1ms .52s allow-discrete}
.ot-tt-gl [popover=hint]{anchor-scope:--ot-tt-me;transition:display .16s allow-discrete,overlay .16s allow-discrete}.ot-tt-gl [popover=hint]>span{background:none;box-shadow:none;color:var(--tt-gi);scale:none;translate:none;transition:opacity .14s;anchor-name:--ot-tt-me}.ot-tt-gl [popover=hint]:not(:popover-open)>span{anchor-name:--ot-tt-old;transition-duration:70ms}
.ot-tt-gl [popover=hint]>i{position:fixed;z-index:-1;clip-path:none;left:anchor(--ot-tt-me left);right:anchor(--ot-tt-me right);top:anchor(--ot-tt-me top);bottom:anchor(--ot-tt-me bottom);border-radius:.5rem;background:var(--tt-gp);box-shadow:var(--tt-gs);transition:left .26s cubic-bezier(.22,1,.36,1),right .26s cubic-bezier(.22,1,.36,1),top .26s cubic-bezier(.22,1,.36,1),bottom .26s cubic-bezier(.22,1,.36,1),opacity .14s}
.ot-tt-gl [popover=hint]:not(:popover-open)>i{opacity:0;transition:none}.ot-tt-gl:not(:hover) [popover=hint]:not(:popover-open)>i{transition:opacity .11s}
.ot-tt-gl [popover=hint]>i>b{background:var(--tt-gp);transition:left .26s cubic-bezier(.22,1,.36,1),top .26s cubic-bezier(.22,1,.36,1)}.ot-tt-gl [popover=hint]>i>.ot-tt-ed{background:var(--tt-ge)}.ot-tt-gl [popover=hint]:not(:popover-open)>i>b:last-child{anchor-name:--ot-tt-tail}
.ot-tt-gl [popover=hint]:is([class*="area:top"],[class*="area:bottom"])>i>b{clip-path:polygon(0 0,14px 0,14px 1px,8px 6.5px,6px 6.5px,0 1px)}.ot-tt-gl [popover=hint][class*="area:bottom"]>i>b{clip-path:polygon(0 100%,14px 100%,14px calc(100% - 1px),8px calc(100% - 6.5px),6px calc(100% - 6.5px),0 calc(100% - 1px))}
.ot-tt-gl [popover=hint]:is([class*="area:left"],[class*="area:right"])>i>b[class~="w-3.5"]{display:none}.ot-tt-gl [popover=hint][class*="area:left"]>i>b{clip-path:polygon(0 0,0 14px,1px 14px,6.5px 8px,6.5px 6px,1px 0)}.ot-tt-gl [popover=hint][class*="area:right"]>i>b{clip-path:polygon(100% 0,100% 14px,calc(100% - 1px) 14px,calc(100% - 6.5px) 8px,calc(100% - 6.5px) 6px,calc(100% - 1px) 0)}
@container anchored(fallback:flip-block){.ot-tt-gl [popover=hint][class*="area:top"]>i>b{clip-path:polygon(0 100%,14px 100%,14px calc(100% - 1px),8px calc(100% - 6.5px),6px calc(100% - 6.5px),0 calc(100% - 1px))}.ot-tt-gl [popover=hint][class*="area:bottom"]>i>b{clip-path:polygon(0 0,14px 0,14px 1px,8px 6.5px,6px 6.5px,0 1px)}}
@container anchored(fallback:flip-inline){.ot-tt-gl [popover=hint][class*="area:right"]>i>b{clip-path:polygon(0 0,0 14px,1px 14px,6.5px 8px,6.5px 6px,1px 0)}.ot-tt-gl [popover=hint][class*="area:left"]>i>b{clip-path:polygon(100% 0,100% 14px,calc(100% - 1px) 14px,calc(100% - 6.5px) 8px,calc(100% - 6.5px) 6px,calc(100% - 1px) 0)}}
@starting-style{.ot-tt-gl [popover=hint]:popover-open>span{opacity:0}.ot-tt-gl [popover=hint]:popover-open>i{opacity:var(--tt-l);left:anchor(--ot-tt-old left,anchor(--ot-tt-me left));right:anchor(--ot-tt-old right,anchor(--ot-tt-me right));top:anchor(--ot-tt-old top,anchor(--ot-tt-me top));bottom:anchor(--ot-tt-old bottom,anchor(--ot-tt-me bottom))}
.ot-tt-gl [popover=hint]:is([class*="area:top"],[class*="area:bottom"]):popover-open>i>b{left:anchor(--ot-tt-tail left,calc(anchor(--ot-tt center) - 7px))}.ot-tt-gl [popover=hint]:is([class*="area:left"],[class*="area:right"]):popover-open>i>b{top:anchor(--ot-tt-tail top,calc(anchor(--ot-tt center) - 7px))}}
@media(prefers-reduced-motion:reduce){.ot-tt-gl [popover=hint]>i,.ot-tt-gl [popover=hint]>i>b{transition:none}}}"#;

fn collect<N>(part: &Part<N>, found: &mut String) {
    for (name, value) in &part.attrs {
        if *name == "class" {
            found.push(' ');
            found.push_str(value);
        } else if *name == "data-s" && part.tag == "i" {
            found.push_str(" timer:");
            found.push_str(value);
        }
    }
    for kid in &part.kids {
        match kid {
            Kid::Part(inner) => collect(inner, found),
            Kid::Draw(svg) if svg.contains("ot-tt-ch") => found.push_str(" ot-tt-ch"),
            _ => {}
        }
    }
}

pub fn sheet<N>(root: &Part<N>) -> String {
    let mut found = String::new();
    collect(root, &mut found);
    let has = |name: &str| found.split(' ').any(|word| word == name);
    let mut css: String = BLOCKS.iter().filter(|(name, _)| has(name)).map(|(_, css)| *css).collect();
    if let Some(seconds) = found.split(' ').find_map(|word| word.strip_prefix("timer:")) {
        css.push_str(&format!(".ot-tt-tm[data-s=\"{seconds}\"]{{animation-duration:{seconds}s}}"));
    }
    css
}
