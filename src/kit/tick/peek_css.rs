use crate::kit::many_css::hex;

const LIGHT: &str = "[--hc-ink:#1c1917] [--hc-dim:#57534e] [--hc-line:rgb(28_25_23/0.09)] [--hc-wash:rgb(28_25_23/0.045)] [--hc-mix:#1c1917] [--hc-face:#fff] [--hc-top:rgb(255_255_255/0.9)] [--hc-body:#44403c] [--hc-far:rgb(28_25_23/0.2)]";
const DARK: &str = "dark:[--hc-ink:#fafaf9] dark:[--hc-dim:#a8a29e] dark:[--hc-line:rgb(255_255_255/0.11)] dark:[--hc-wash:rgb(255_255_255/0.06)] dark:[--hc-mix:#fff] dark:[--hc-face:#23201e] dark:[--hc-top:rgb(255_255_255/0.07)] dark:[--hc-body:#d6d3d1] dark:[--hc-far:rgb(0_0_0/0.75)]";
const NIGHT: &str = "[--hc-ink:#fafaf9] [--hc-dim:#a8a29e] [--hc-line:rgb(255_255_255/0.12)] [--hc-wash:rgb(255_255_255/0.07)] [--hc-mix:#fff] [--hc-face:#1c1917] [--hc-top:rgb(255_255_255/0.09)] [--hc-body:#d6d3d1] [--hc-far:rgb(0_0_0/0.6)]";
const PAPER: &str = "[--hc-ink:#33261a] [--hc-dim:#6d5640] [--hc-line:rgb(90_60_30/0.18)] [--hc-wash:rgb(120_80_30/0.07)] [--hc-mix:#33261a] [--hc-face:#fbf5e6] [--hc-top:rgb(255_255_255/0.8)] [--hc-body:#4d3b2a] [--hc-far:rgb(60_40_20/0.3)]";
const TERMINAL: &str = "[--hc-ink:#d1fae5] [--hc-dim:#6ee7b7] [--hc-line:rgb(52_211_153/0.35)] [--hc-wash:rgb(52_211_153/0.1)] [--hc-mix:#d1fae5] [--hc-face:#04140e] [--hc-top:rgb(110_231_183/0.12)] [--hc-body:#a7f3d0] [--hc-far:rgb(0_0_0/0.6)]";

pub const SKINS: [&str; 5] = ["glass", "night", "aurora", "paper", "terminal"];

pub fn paint(skin: Option<&str>) -> String {
    match skin {
        Some("night") => NIGHT.into(),
        Some("paper") => PAPER.into(),
        Some("terminal") => TERMINAL.into(),
        _ => format!("{LIGHT} {DARK}"),
    }
}

const SHELL: &str = r#"@layer components{
.ot-hc{--hc-in:300ms;--hc-out:150ms;--hc-gap:10px;anchor-name:--ot-hc;anchor-scope:--ot-hc,--ot-hc-box}.ot-hc.ot-hc[data-wait=slow]{--hc-in:600ms}.ot-hc.ot-hc[data-wait=now]{--hc-in:0ms}
.ot-hc [interestfor]{interest-delay-start:var(--hc-in);interest-delay-end:var(--hc-out)}
.ot-hc:has(>.ot-hc-gate>.ot-hc-pop:popover-open)~.ot-hc:not([data-wait=now]),.ot-hc:not([data-wait=now]):has(~.ot-hc>.ot-hc-gate>.ot-hc-pop:popover-open){--hc-in:50ms}
.ot-hc{--hc-side:0px;--hc-step:26px;transition:--hc-side 0s linear .35s}.ot-hc:dir(rtl){--hc-step:-26px}
.ot-hc:has(>.ot-hc-gate>.ot-hc-pop:popover-open)~.ot-hc{--hc-side:calc(var(--hc-step)*-1);transition-delay:0s}.ot-hc:has(~.ot-hc>.ot-hc-gate>.ot-hc-pop:popover-open){--hc-side:var(--hc-step);transition-delay:0s}
.ot-hc-pop{position:absolute;z-index:60;inset:auto;box-sizing:border-box;display:block;width:max-content;max-width:calc(100vw - 16px);height:auto;margin:0;padding:0;border:0;overflow:visible;--hc-x:0px;--hc-y:0px;--hc-xx:0px;--hc-yy:0px;background:none;color:var(--hc-body);font-weight:400;font-style:normal;text-align:start;text-transform:none;letter-spacing:normal;white-space:normal;text-indent:0;cursor:auto;pointer-events:auto;visibility:hidden}
.ot-hc-pop::before{content:"";position:absolute;inset:calc(var(--hc-gap)*-1);z-index:-1}
.ot-hc-card{position:relative;box-sizing:border-box;scale:.97;transform-origin:var(--hc-from,center)}
.ot-hc-tail{position:absolute;inset:0;z-index:-1;pointer-events:none}.ot-hc-tail.ot-hc-fore{z-index:1}
.ot-hc-card,.ot-hc-tail{opacity:0;translate:var(--hc-x,0px) var(--hc-y,0px);transition:opacity .11s cubic-bezier(.4,0,1,1) var(--hc-wait,0s),translate .11s cubic-bezier(.4,0,1,1) var(--hc-wait,0s),scale .11s cubic-bezier(.4,0,1,1) var(--hc-wait,0s)}
.ot-hc-arrow{position:absolute;box-sizing:border-box;display:none;width:11px;height:11px;margin:-5.5px;rotate:45deg;border:1px solid var(--hc-line);border-radius:2.5px;background-color:var(--hc-face)}
.ot-hc-fore>.ot-hc-arrow{border-color:transparent!important;background-clip:padding-box}
.ot-hc-pop[OPEN]{visibility:visible}
.ot-hc-pop[OPEN]>:is(.ot-hc-card,.ot-hc-tail){opacity:1;translate:none;scale:none;transition-duration:.18s;transition-timing-function:cubic-bezier(.22,1,.36,1)}
@starting-style{.ot-hc-pop[OPEN]>.ot-hc-card{opacity:0;scale:.97;translate:var(--hc-x,0px) var(--hc-y,0px)}.ot-hc-pop[OPEN]>.ot-hc-tail{opacity:0;translate:var(--hc-x,0px) var(--hc-y,0px)}}
.ot-hc-shield{display:none}.ot-hc-tap{display:none}
.ot-hc-word{appearance:none;display:inline-block;max-width:100%;margin:0;padding:0;border:0;border-radius:3px;background:none;font:inherit;letter-spacing:inherit;color:inherit;text-align:inherit;cursor:help;user-select:text;text-decoration:underline dotted 1px color-mix(in oklab,currentColor 50%,transparent);text-underline-offset:.26em;transition:text-decoration-color .15s,background-color .15s}
.ot-hc-word:is(:hover,:interest-source){text-decoration-color:currentColor}.ot-hc:hover>.ot-hc-word{text-decoration-color:currentColor}
.ot-hc-hold{appearance:none;display:inline-flex;max-width:100%;margin:0;padding:0;border:0;border-radius:10px;background:none;font:inherit;color:inherit;text-align:inherit;cursor:default}
.ot-hc-over{appearance:none;position:absolute;inset:0;z-index:1;margin:0;padding:0;border:0;border-radius:inherit;background:none;cursor:default}
.ot-hc :is(.ot-hc-word,.ot-hc-hold,.ot-hc-over,.ot-hc-tap):focus-visible{outline:2px solid #ea580c;outline-offset:2px}
@supports not (interest-delay:1s){
.ot-hc-gate{z-index:60;visibility:hidden;opacity:0;transition:visibility 0s linear calc(var(--hc-out) + .11s),opacity .11s cubic-bezier(.4,0,1,1) var(--hc-out)}
.ot-hc-gate.ot-hc-gate:has(>.ot-hc-pop[OPEN]){SHOW;transition:none}
.ot-hc-pop{--hc-wait:var(--hc-out);visibility:inherit}.ot-hc-pop[OPEN]{visibility:visible}
.ot-hc-pop>:is(.ot-hc-card,.ot-hc-tail){opacity:1}
.ot-hc:has(:focus-visible)>.ot-hc-gate{SHOW;transition:opacity .18s cubic-bezier(.22,1,.36,1)}
.ot-hc:has(:focus-visible)>.ot-hc-gate>.ot-hc-pop{--hc-wait:0s}
.ot-hc:has(:focus-visible)>.ot-hc-gate>.ot-hc-pop>:is(.ot-hc-card,.ot-hc-tail){SEEN}
@media (hover:hover){.ot-hc:hover>.ot-hc-gate{SHOW;transition:visibility 0s linear var(--hc-in),opacity .18s cubic-bezier(.22,1,.36,1) var(--hc-in)}.ot-hc:hover>.ot-hc-gate>.ot-hc-pop{--hc-wait:var(--hc-in)}.ot-hc:hover>.ot-hc-gate>.ot-hc-pop>:is(.ot-hc-card,.ot-hc-tail){SEEN}}
@supports (transition-behavior:allow-discrete){.ot-hc-pop:not([OPEN]){display:none;transition:display 0s linear calc(var(--hc-out) + .12s);transition-behavior:allow-discrete}.ot-hc.ot-hc:is(:hover,:focus-within)>.ot-hc-gate>.ot-hc-pop{display:block;transition:none}
@media (hover:hover){@starting-style{.ot-hc:hover>.ot-hc-gate>.ot-hc-pop>:is(.ot-hc-card,.ot-hc-tail){translate:var(--hc-x,0px) var(--hc-y,0px)}.ot-hc:hover>.ot-hc-gate>.ot-hc-pop>.ot-hc-card{scale:.97}}}}
.ot-hc-pop:popover-open>.ot-hc-shield{display:block;position:fixed;inset:0;z-index:-1;width:100%;height:100%;margin:0;padding:0;border:0;background:none}
}
@supports (interest-delay:1s){
.ot-hc-pop{transition:display .11s,overlay .11s,visibility .11s;transition-behavior:allow-discrete}.ot-hc-pop:not([OPEN]){display:none}
}
@supports (anchor-scope:all){
.ot-hc-pop{position:fixed;position-anchor:--ot-hc;anchor-name:--ot-hc-box;position-visibility:anchors-visible}
.ot-hc-tail{position:fixed;inset:auto;box-sizing:border-box;width:22px;height:22px;position-anchor:--ot-hc;position-visibility:anchors-visible}
.ot-hc-tail.ot-hc-tail>.ot-hc-arrow{display:block;inset:auto;left:50%;top:50%}.ot-hc-tail.ot-hc-tail>[data-end=t]{top:0}.ot-hc-tail.ot-hc-tail>[data-end=b]{top:100%}.ot-hc-tail.ot-hc-tail>[data-end=l]{left:0}.ot-hc-tail.ot-hc-tail>[data-end=r]{left:100%}
.ot-hc-tail.ot-hc-fore>.ot-hc-arrow{display:none}
}
@supports (container-type:anchored){.ot-hc-pop,.ot-hc-fore{container-type:anchored}.ot-hc-tail.ot-hc-fore>.ot-hc-arrow{display:block}
@container anchored(fallback:flip-block){.ot-hc-card,.ot-hc-tail{--hc-y:var(--hc-yy,0px);--hc-from:var(--hc-turn,center)}.ot-hc-tail.ot-hc-fore>[data-end=t]{top:100%}.ot-hc-tail.ot-hc-fore>[data-end=b]{top:0}}
@container anchored(fallback:flip-block flip-inline){.ot-hc-card,.ot-hc-tail{--hc-y:var(--hc-yy,0px);--hc-from:var(--hc-turn,center)}.ot-hc-tail.ot-hc-fore>[data-end=t]{top:100%}.ot-hc-tail.ot-hc-fore>[data-end=b]{top:0}}
@container anchored(fallback:flip-inline){.ot-hc-card,.ot-hc-tail{--hc-x:var(--hc-xx,0px)}.ot-hc-tail.ot-hc-fore>[data-end=l]{left:100%}.ot-hc-tail.ot-hc-fore>[data-end=r]{left:0}}
@container anchored(fallback:--ot-hc-tu){.ot-hc-tail.ot-hc-fore>.ot-hc-arrow{left:50%;top:0}}@container anchored(fallback:--ot-hc-ta){.ot-hc-tail.ot-hc-fore>.ot-hc-arrow{left:50%;top:100%}}}
.ot-hc-still{position:relative;display:block;max-width:100%;color:var(--hc-body);text-align:start}.ot-hc-still>.ot-hc-card{opacity:1;scale:none;translate:none;transition:none;max-width:100%;overflow:hidden}
@media (prefers-reduced-motion:reduce){.ot-hc-card.ot-hc-card,.ot-hc-tail.ot-hc-tail{translate:none;scale:none;transition-property:opacity}.ot-hc-pop *,.ot-hc-pop ::before,.ot-hc-pop ::after,.ot-hc-still *{animation:none!important}}
@media (forced-colors:active){.ot-hc-card{border:1px solid CanvasText!important}.ot-hc-pop>.ot-hc-tail{display:none}}
@media print{.ot-hc-pop{display:none!important}}
@media (hover:none) and (max-width:640px){
.ot-hc-pop.ot-hc-pop:not([data-open=true]){position:fixed;inset:auto 0 0;position-area:none;position-visibility:always;width:auto;max-width:none;margin:0;z-index:90}
.ot-hc-pop.ot-hc-pop:not([data-open=true])::before,.ot-hc-pop:not([data-open=true]) .ot-hc-pin{display:none}
.ot-hc-pop:not([data-open=true])>.ot-hc-tail{display:none}
.ot-hc-pop:not([data-open=true])>.ot-hc-card{width:100%!important;max-height:85dvh;overflow:auto;overscroll-behavior:contain;border-width:1px 0 0!important;border-radius:20px 20px 0 0!important;padding-bottom:max(12px,env(safe-area-inset-bottom))!important;opacity:1;scale:none;translate:0 102%;transition-duration:.2s}
.ot-hc-pop:not([data-open=true])>.ot-hc-card::before{content:"";display:block;width:36px;height:4px;margin:8px auto 4px;border-radius:9px;background:var(--hc-dim);opacity:.4}
.ot-hc-pop:not([data-open=true])>.ot-hc-card.ot-hc-own::before{margin-top:-6px;margin-bottom:12px}
.ot-hc-pop:not([data-open=true]):popover-open>.ot-hc-card{translate:none;transition-duration:.3s;transition-timing-function:cubic-bezier(.22,1,.36,1)}
@starting-style{.ot-hc-pop:not([data-open=true]):popover-open>.ot-hc-card{opacity:1;scale:none;translate:0 102%}}
.ot-hc-pop::backdrop{background:rgb(12 10 9/.45);opacity:0;transition:opacity .2s,display .2s,overlay .2s;transition-behavior:allow-discrete}.ot-hc-pop:popover-open::backdrop{opacity:1}@starting-style{.ot-hc-pop:popover-open::backdrop{opacity:0}}
.ot-hc-pop:popover-open>.ot-hc-shield{display:block;position:absolute;z-index:-1;left:0;right:0;bottom:0;height:100dvh;margin:0;padding:0;border:0;background:none}
.ot-hc-pop,.ot-hc-pop[OPEN]{transition:display .2s,overlay .2s,visibility .2s;transition-behavior:allow-discrete}
.ot-hc-tap{appearance:none;display:inline-grid;place-items:center;flex:none;align-self:center;width:24px;height:24px;margin:-4px 0 -4px 2px;padding:0;border:0;border-radius:99px;background:none;color:inherit;opacity:.7}.ot-hc-tap svg{width:15px;height:15px}
}}
@property --hc-side{syntax:"<length>";inherits:true;initial-value:0px}
@position-try --ot-hc-under{position-area:block-end;margin:var(--hc-gap) 8px 0}@position-try --ot-hc-above{position-area:block-start;margin:0 8px var(--hc-gap)}
@position-try --ot-hc-tu{position-area:block-end;width:22px;height:calc(anchor-size(--ot-hc-box height) - 12px);margin:var(--hc-gap) 0 12px}@position-try --ot-hc-ta{position-area:block-start;width:22px;height:calc(anchor-size(--ot-hc-box height) - 12px);margin:12px 0 var(--hc-gap)}"#;

const OPEN: &str = ":is(:popover-open,[data-open=true],:has(>.ot-hc-card>.ot-hc-pin>:checked))";
const SEEN: &str = "opacity:1;translate:none;scale:none;transition-duration:.18s;transition-timing-function:cubic-bezier(.22,1,.36,1)";

fn place(at: &str) -> String {
    let (side, align) = at.split_once('-').unwrap_or((at, ""));
    let shell = format!(".ot-hc-pop[data-at={at}]");
    let gap = "var(--hc-gap)";
    let tall = matches!(side, "top" | "bottom");
    let back = matches!(side, "top" | "left");
    let near = match side {
        "top" => "b",
        "left" => "r",
        "right" => "l",
        _ => "t",
    };
    let (from, turn, axis) = if tall { (if back { "100%" } else { "0" }, if back { "0" } else { "100%" }, "y") } else { (if back { "100%" } else { "0" }, "", "x") };
    let cross = match align {
        "start" => "20px",
        "end" => "calc(100% - 20px)",
        _ => "50%",
    };
    let origin = |main: &str| if tall { format!("{cross} {main}") } else { format!("{main} {cross}") };
    let step = if back { "5px" } else { "-5px" };
    let other = if back { "-5px" } else { "5px" };
    let (away, line) = match side {
        "top" => ("bottom", "inset-inline"),
        "left" => ("right", "inset-block"),
        "right" => ("left", "inset-block"),
        _ => ("top", "inset-inline"),
    };
    let sit = match (align, tall) {
        ("", true) => "left:50%;translate:-50%".to_string(),
        ("", false) => "top:50%;translate:0 -50%".to_string(),
        _ => format!("{line}-{align}:0"),
    };
    let dot = match (align, tall) {
        ("", true) => "left:50%".to_string(),
        ("", false) => "top:50%".to_string(),
        _ => format!("{line}-{align}:24px"),
    };
    let turned = if turn.is_empty() { String::new() } else { format!(";--hc-turn:{}", origin(turn)) };
    let glide = if tall { "--hc-x:var(--hc-side,0px);--hc-xx:var(--hc-side,0px);" } else { "" };
    let mut css = format!("{shell}{{{away}:100%;{sit};margin-{away}:{gap};{glide}--hc-{axis}:{step};--hc-{axis}{axis}:{other};--hc-from:{}{turned}}}{shell}>.ot-hc-tail>[data-end={near}]{{display:block;{away}:0;{dot}}}", origin(from));
    let area = match side {
        "top" => "block-start",
        "left" => "left",
        "right" => "right",
        _ => "block-end",
    };
    let span = match (align, tall) {
        ("start", true) => " span-inline-end",
        ("end", true) => " span-inline-start",
        ("start", false) => " span-bottom",
        ("end", false) => " span-top",
        _ => "",
    };
    let (along, size, whole) = if tall { ("block", "width", "height") } else { ("inline", "height", "width") };
    let over = if tall { "inline" } else { "block" };
    let (toward, far) = if back { ("end", "start") } else { ("start", "end") };
    let flips = match (tall, align.is_empty()) {
        (true, true) => "flip-block",
        (true, false) => "flip-block,flip-inline,flip-block flip-inline",
        (false, true) => "flip-inline",
        (false, false) => "flip-inline,flip-block",
    };
    let rest = |under: &str, above: &str| if tall && align.is_empty() { String::new() } else if back && tall { format!(",{above},{under}") } else { format!(",{under},{above}") };
    let shift = format!("min(0px,anchor-size({size})/2 - 26px)");
    let half = format!("min(anchor-size({size}),anchor-size(--ot-hc-box {size}))/2");
    let (pushed, tail) = if align.is_empty() {
        (format!("margin-{over}:8px"), format!("margin-{over}:0"))
    } else {
        let end = if align == "start" { "end" } else { "start" };
        (
            format!("margin-{over}-{align}:{shift};margin-{over}-{end}:0"),
            format!("margin-{over}-{align}:calc({half} - 11px);margin-{over}-{end}:calc(anchor-size(--ot-hc-box {size}) + {shift} - {half} - 11px)"),
        )
    };
    css.push_str(&format!(
        "@supports (anchor-scope:all){{{shell}{{inset:auto;translate:none;position-area:{area}{span};margin-{along}-{toward}:{gap};margin-{along}-{far}:0;{pushed};position-try-fallbacks:{flips}{}}}{shell}>.ot-hc-tail{{position-area:{area}{span};{whole}:calc(anchor-size(--ot-hc-box {whole}) - 12px);margin-{along}-{toward}:{gap};margin-{along}-{far}:12px;{tail};position-try-fallbacks:{flips}{}}}}}",
        rest("--ot-hc-under", "--ot-hc-above"),
        rest("--ot-hc-tu", "--ot-hc-ta"),
    ));
    css
}

const PARTS: [(&str, &str); 75] = [
    ("ot-hc-pin", ".ot-hc-pin{position:absolute;z-index:3;top:8px;inset-inline-end:8px;display:grid;place-items:center;width:28px;height:28px;border-radius:9px;color:var(--hc-dim);background:color-mix(in oklab,var(--hc-face) 86%,transparent);cursor:pointer;transition:color .15s,background-color .15s,rotate .25s cubic-bezier(.22,1,.36,1)}.ot-hc-pin:hover{color:var(--hc-ink)}.ot-hc-pin svg{width:15px;height:15px;rotate:38deg;transition:rotate .25s cubic-bezier(.22,1,.36,1)}.ot-hc-pin input{position:absolute;opacity:0;inset:0;margin:0;cursor:pointer}.ot-hc-pin:has(:checked){color:var(--hc-ink);background:color-mix(in oklab,var(--hc-ink) 12%,var(--hc-face))}.ot-hc-pin:has(:checked) svg{rotate:0deg;fill:currentColor}.ot-hc-pin:has(:focus-visible){outline:2px solid var(--hc-ink);outline-offset:1px}.ot-hc-pin~.ot-hc-in .ot-hc-top,.ot-hc-pin~.ot-hc-in>.ot-hc-row:first-of-type{padding-inline-end:28px}"),
    ("ot-hc-scroll", ".ot-hc-scroll{max-height:min(24rem,60dvh);overflow-y:auto;overscroll-behavior:contain;scrollbar-width:thin}@supports (animation-timeline:scroll()){.ot-hc-scroll{animation:ot-hc-fade linear both;animation-timeline:scroll(self);mask-image:linear-gradient(#000 calc(100% - 28px),rgb(0 0 0/var(--hc-end,0)));}@property --hc-end{syntax:\"<number>\";inherits:false;initial-value:0}@keyframes ot-hc-fade{90%{--hc-end:0}to{--hc-end:1}}}"),
    ("ot-hc-in", ".ot-hc-in{display:grid;grid-template-columns:minmax(0,1fr);gap:12px;padding:16px;font-size:13px;line-height:20px;color:var(--hc-body)}.ot-hc-in>*{min-width:0}.ot-hc-in svg{display:block;flex:none}"),
    ("ot-hc-fresh", ".ot-hc-fresh{transition:opacity .25s}@starting-style{.ot-hc-fresh{opacity:0}}"),
    ("ot-hc-row", ".ot-hc-row{display:flex;align-items:center;gap:12px;min-width:0}.ot-hc-row.ot-hc-wide{justify-content:space-between}.ot-hc-row.ot-hc-tight{gap:8px}.ot-hc-row.ot-hc-up{align-items:flex-start}"),
    ("ot-hc-split", ".ot-hc-split{padding-top:12px;border-top:1px solid var(--hc-line)}"),
    ("ot-hc-names", ".ot-hc-names{display:grid;grid-template-columns:minmax(0,1fr);gap:2px;min-width:0}"),
    ("ot-hc-grow", ".ot-hc-grow{flex:1;min-width:0}"),
    ("ot-hc-name", ".ot-hc-name{display:flex;align-items:center;gap:5px;min-width:0;font-size:15px;line-height:21px;font-weight:600;letter-spacing:-.011em;color:var(--hc-ink)}"),
    ("ot-hc-strong", ".ot-hc-name>.ot-hc-cut:has(.ot-hc-strong){font-weight:400;color:var(--hc-dim)}.ot-hc-strong{font-weight:600;color:var(--hc-ink)}"),
    ("ot-hc-seal", ".ot-hc-seal{color:#2563eb}.ot-hc-seal svg{width:16px;height:16px;fill:currentColor;stroke:var(--hc-face)}"),
    ("ot-hc-cut", ".ot-hc-cut{display:block;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}"),
    ("ot-hc-to", ".ot-hc-to{color:inherit;text-decoration:none;border-radius:4px}.ot-hc-to:hover{text-decoration:underline;text-decoration-thickness:1px;text-underline-offset:3px}.ot-hc-to:focus-visible{outline:2px solid currentColor;outline-offset:2px}"),
    ("ot-hc-dim", ".ot-hc-dim{color:var(--hc-dim)}"),
    ("ot-hc-ink", ".ot-hc-ink{color:var(--hc-ink)}"),
    ("ot-hc-num", ".ot-hc-num{font-variant-numeric:tabular-nums}"),
    ("ot-hc-head", ".ot-hc-head{display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:3;overflow:hidden;font-size:15px;line-height:21px;font-weight:600;letter-spacing:-.011em;color:var(--hc-ink);overflow-wrap:anywhere;text-wrap:pretty}"),
    ("ot-hc-text", ".ot-hc-text{display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:5;overflow:hidden;color:var(--hc-body);overflow-wrap:anywhere;text-wrap:pretty}.ot-hc-text[data-lines=\"2\"]{-webkit-line-clamp:2}.ot-hc-text[data-lines=\"3\"]{-webkit-line-clamp:3}.ot-hc-text[data-lines=\"8\"]{-webkit-line-clamp:8}"),
    ("ot-hc-job", ".ot-hc-job{color:var(--hc-ink);font-weight:500;margin-top:-6px}"),
    ("ot-hc-i", ".ot-hc-i{display:inline-flex}.ot-hc-i svg{width:14px;height:14px}"),
    ("ot-hc-m", ".ot-hc-m{display:inline-flex;align-items:center;gap:6px;min-width:0;max-width:100%;font-size:12.5px;line-height:18px;color:var(--hc-dim);font-variant-numeric:tabular-nums}.ot-hc-m[data-good=true] .ot-hc-i{color:color-mix(in oklab,#059669 72%,var(--hc-mix))}.ot-hc-m[data-good=false] .ot-hc-i{color:color-mix(in oklab,#dc2626 72%,var(--hc-mix))}"),
    ("ot-hc-meta", ".ot-hc-meta{display:flex;flex-wrap:wrap;align-items:center;gap:6px 14px}.ot-hc-meta[data-tall]{display:grid;gap:6px}"),
    ("ot-hc-tags", ".ot-hc-tags{display:flex;flex-wrap:wrap;align-items:center;gap:6px}"),
    ("ot-hc-tag", ".ot-hc-tag{max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;padding:1px 8px;border-radius:99px;font-size:12px;line-height:18px;font-weight:500;background:var(--hc-wash);color:var(--hc-body)}.ot-hc-tag[data-hue]{background:var(--hc-t);color:var(--hc-d)}"),
    ("ot-hc-face", ".ot-hc-face{position:relative;display:grid;place-items:center;flex:none;overflow:hidden;border-radius:99px;font-weight:600;letter-spacing:.01em;color:#fff;background:linear-gradient(145deg,color-mix(in oklab,var(--hc-h) 94%,#000),color-mix(in oklab,var(--hc-h) 62%,#000));box-shadow:inset 0 1px 0 rgb(255 255 255/.22)}.ot-hc-face img{position:absolute;inset:0;width:100%;height:auto;min-height:100%;max-height:100%;object-fit:cover}"),
    ("ot-hc-big", ".ot-hc-big{width:56px;height:56px;font-size:19px}"),
    ("ot-hc-tiny", ".ot-hc-tiny{width:20px;height:20px;font-size:8.5px}"),
    ("ot-hc-who", ".ot-hc-who{position:relative;display:inline-flex}.ot-hc-who>.ot-hc-dot{position:absolute;right:1px;bottom:1px;width:14px;height:14px;border:2.5px solid var(--hc-face)}"),
    ("ot-hc-dot", ".ot-hc-dot{box-sizing:border-box;flex:none;width:8px;height:8px;border-radius:99px;background:#a8a29e}.ot-hc-dot[data-state=online]{background:#10b981}.ot-hc-dot[data-state=away]{background:#f59e0b}.ot-hc-dot[data-state=busy]{background:#ef4444}"),
    ("ot-hc-top", ".ot-hc-top{display:flex;align-items:flex-start;justify-content:space-between;gap:12px}"),
    ("ot-hc-band", ".ot-hc-band{position:relative;display:block;height:76px;margin:-10px -10px 0;border-radius:10px;overflow:hidden;background:linear-gradient(120deg,color-mix(in oklab,var(--hc-h) 60%,#fff),var(--hc-h))}.ot-hc-band svg,.ot-hc-band img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}.ot-hc-in[data-cover] .ot-hc-top{margin-top:-36px;align-items:flex-end;position:relative}.ot-hc-in[data-cover] .ot-hc-who{padding:3px;margin-inline-start:-3px;border-radius:99px;background:var(--hc-face)}.ot-hc-in[data-cover] .ot-hc-who>.ot-hc-dot{right:4px;bottom:4px}"),
    ("ot-hc-counts", ".ot-hc-counts{display:flex;flex-wrap:wrap;gap:4px 16px}.ot-hc-count{display:inline-flex;gap:5px}.ot-hc-count .ot-hc-ink{font-weight:600}.ot-hc-count[data-low] .ot-hc-dim{text-transform:lowercase}"),
    ("ot-hc-crowd", ".ot-hc-crowd{display:flex;align-items:center;gap:8px;min-width:0;font-size:12.5px;line-height:18px;color:var(--hc-dim)}"),
    ("ot-hc-pile", ".ot-hc-pile{display:inline-flex;flex:none}.ot-hc-pile>.ot-hc-face{box-shadow:0 0 0 2px var(--hc-face)}.ot-hc-pile>*+*{margin-inline-start:-6px}"),
    ("ot-hc-act", ".ot-hc-act{position:relative;display:inline-grid;flex:none;height:32px;border-radius:10px;font-size:13px;line-height:20px;font-weight:550;cursor:pointer;user-select:none;-webkit-tap-highlight-color:transparent;transition:scale .15s cubic-bezier(.22,1,.36,1)}.ot-hc-act:active{scale:.96}.ot-hc-act>span{grid-area:1/1;display:inline-flex;align-items:center;justify-content:center;gap:6px;padding:0 13px;border-radius:10px;white-space:nowrap;transition:opacity .16s,scale .2s cubic-bezier(.22,1,.36,1),background-color .15s,color .15s}.ot-hc-off{background:var(--hc-ink);color:var(--hc-face)}.ot-hc-act:hover .ot-hc-off{background:color-mix(in oklab,var(--hc-ink) 88%,var(--hc-face))}.ot-hc-on{opacity:0;scale:.92;background:var(--hc-wash);color:var(--hc-ink);box-shadow:inset 0 0 0 1px var(--hc-line)}.ot-hc-tick{position:absolute;inset:0;z-index:1;width:100%;height:100%;margin:0;opacity:0;cursor:pointer}.ot-hc-tick:checked~.ot-hc-off{opacity:0;scale:.92}.ot-hc-tick:checked~.ot-hc-on{opacity:1;scale:1}.ot-hc-act:has(:focus-visible){outline:2px solid var(--hc-ink);outline-offset:2px}.ot-hc-leave{display:none}@media (hover:hover){.ot-hc-act:hover .ot-hc-on[data-leave]{background:color-mix(in oklab,#dc2626 11%,transparent);color:color-mix(in oklab,#dc2626 74%,var(--hc-mix))}.ot-hc-act:hover .ot-hc-on[data-leave] .ot-hc-stay,.ot-hc-act:hover .ot-hc-on[data-leave] .ot-hc-i{display:none}.ot-hc-act:hover .ot-hc-on[data-leave] .ot-hc-leave{display:inline}}.ot-hc-act:is([data-star],[data-love]) .ot-hc-on svg{fill:currentColor}.ot-hc-act[data-star] .ot-hc-on svg{color:#f59e0b}.ot-hc-act[data-love] .ot-hc-on svg{color:#e11d48}.ot-hc-tick:checked~.ot-hc-on .ot-hc-i svg{animation:ot-hc-pop .32s cubic-bezier(.22,1,.36,1)}@keyframes ot-hc-pop{0%{scale:.4}55%{scale:1.22}}"),
    ("ot-hc-foot", ".ot-hc-foot{display:flex;align-items:center;justify-content:space-between;gap:12px;margin:2px -16px -16px;padding:10px 16px;border-top:1px solid var(--hc-line);background:color-mix(in oklab,var(--hc-wash) 55%,transparent);border-radius:0 0 15px 15px}.ot-hc-foot>.ot-hc-link:only-child{flex:1;justify-content:space-between}"),
    ("ot-hc-link", ".ot-hc-link{display:inline-flex;align-items:center;gap:6px;min-width:0;min-height:24px;font-weight:550;color:var(--hc-ink);text-decoration:none;border-radius:6px}.ot-hc-link svg{transition:translate .2s cubic-bezier(.22,1,.36,1);opacity:.7}.ot-hc-link:hover svg{translate:2px 0;opacity:1}.ot-hc-link:dir(rtl) svg{scale:-1 1}.ot-hc-link:dir(rtl):hover svg{translate:-2px 0}.ot-hc-link:hover{text-decoration:underline;text-decoration-thickness:1px;text-underline-offset:3px}.ot-hc-link:focus-visible{outline:2px solid currentColor;outline-offset:3px}.ot-hc-source{font-size:12.5px;font-weight:500;color:var(--hc-dim)}"),
    ("ot-hc-facts", ".ot-hc-facts{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px 16px;padding:12px;border-radius:10px;background:var(--hc-wash)}"),
    ("ot-hc-fact", ".ot-hc-fact{display:grid;min-width:0;gap:1px}.ot-hc-fact>.ot-hc-dim{font-size:12px;line-height:16px}.ot-hc-fact>.ot-hc-ink{font-weight:500}"),
    ("ot-hc-pair", ".ot-hc-pair{display:grid;grid-template-columns:1fr 1fr;gap:16px}"),
    ("ot-hc-rows", ".ot-hc-rows{display:grid;grid-template-columns:minmax(0,1fr)}.ot-hc-line{display:flex;align-items:center;justify-content:space-between;gap:16px;min-width:0;padding:5px 0}.ot-hc-line+.ot-hc-line{border-top:1px solid var(--hc-line)}.ot-hc-line>:last-child{font-weight:500}"),
    ("ot-hc-tile", ".ot-hc-tile{display:grid;place-items:center;flex:none;width:44px;height:44px;border-radius:12px;font-size:18px;font-weight:650;color:#fff;background:linear-gradient(145deg,color-mix(in oklab,var(--hc-h) 94%,#000),color-mix(in oklab,var(--hc-h) 62%,#000));box-shadow:inset 0 1px 0 rgb(255 255 255/.25)}.ot-hc-tile svg{width:22px;height:22px}.ot-hc-tile.ot-hc-low{width:36px;height:36px;border-radius:10px;font-size:15px}.ot-hc-tile.ot-hc-low svg{width:18px;height:18px}.ot-hc-tile.ot-hc-mini{width:18px;height:18px;border-radius:5px;font-size:10.5px}.ot-hc-tile.ot-hc-mini svg{width:11px;height:11px}.ot-hc-up>.ot-hc-tile.ot-hc-mini{width:auto;min-width:20px;height:20px;padding:0 5px;color:var(--hc-d);background:var(--hc-t);box-shadow:none;font-size:11.5px}"),
    ("ot-hc-pic", ".ot-hc-pic{position:relative;display:block;margin:-10px -10px 0;border-radius:10px;overflow:hidden;background:color-mix(in oklab,var(--hc-h,#a8a29e) 13%,var(--hc-face))}.ot-hc-pic img{display:block;width:100%;height:auto;min-height:100%;max-height:100%;object-fit:cover}.ot-hc-pic::after{content:\"\";position:absolute;inset:0;border-radius:inherit;box-shadow:inset 0 0 0 1px var(--hc-line);pointer-events:none}"),
    ("ot-hc-wide-pic", ".ot-hc-wide-pic{aspect-ratio:1.91}.ot-hc-wide-pic>svg{width:100%;height:100%}"),
    ("ot-hc-shop", ".ot-hc-pic.ot-hc-shop{aspect-ratio:1.45;background:radial-gradient(circle at 50% 38%,color-mix(in oklab,var(--hc-h) 6%,var(--hc-face)),color-mix(in oklab,var(--hc-h) 20%,var(--hc-face)))}.ot-hc-pic.ot-hc-shop img{position:absolute;inset:12px;width:calc(100% - 24px);height:calc(100% - 24px);min-height:0;object-fit:contain}"),
    ("ot-hc-colors", ".ot-hc-colors{flex:none}.ot-hc-ringed{stroke:rgb(120 113 108/.45);stroke-width:1}"),
    ("ot-hc-price", ".ot-hc-price{display:inline-flex;align-items:center;gap:8px}.ot-hc-price>.ot-hc-ink{font-size:19px;line-height:24px;font-weight:600;letter-spacing:-.02em}"),
    ("ot-hc-rate", ".ot-hc-rate{display:flex;align-items:center;gap:8px}.ot-hc-stars svg{fill:currentColor}.ot-hc-stars{color:var(--hc-dim)}.ot-hc-gold{color:#f59e0b}"),
    ("ot-hc-pill", ".ot-hc-pill{display:inline-flex;align-items:center;gap:5px;flex:none;padding:2px 9px;border-radius:99px;font-size:12px;line-height:18px;font-weight:600;background:var(--hc-t);color:var(--hc-d)}.ot-hc-pill svg{width:13px;height:13px}"),
    ("ot-hc-langs", ".ot-hc-langs{display:grid;gap:8px}.ot-hc-bar{overflow:hidden;border-radius:99px}.ot-hc-bar svg{width:100%;height:7px}.ot-hc-spot svg{width:8px;height:8px}"),
    ("ot-hc-delta", ".ot-hc-delta{display:inline-flex;align-items:center;gap:7px;font-size:12.5px;line-height:18px;font-weight:550;font-variant-numeric:tabular-nums}.ot-hc-plus{color:color-mix(in oklab,#059669 72%,var(--hc-mix))}.ot-hc-minus{color:color-mix(in oklab,#dc2626 74%,var(--hc-mix))}.ot-hc-five{display:inline-flex;gap:2px}.ot-hc-five i{width:8px;height:8px;border-radius:2px;background:var(--hc-line)}.ot-hc-five i[data-way=up]{background:#10b981}.ot-hc-five i[data-way=down]{background:#ef4444}"),
    ("ot-hc-map", ".ot-hc-map{aspect-ratio:2.25;--l:color-mix(in oklab,var(--hc-face) 91%,#a8875a);--p:color-mix(in oklab,var(--hc-face) 70%,#54a53c);--t:color-mix(in oklab,var(--hc-face) 48%,#54a53c);--b:color-mix(in oklab,var(--hc-face) 78%,#9b8660);--w:color-mix(in oklab,var(--hc-face) 52%,#3f9fdc);--r:color-mix(in oklab,var(--hc-face) 84%,#fff);--e:color-mix(in oklab,var(--hc-face) 78%,#8f8068)}.ot-hc-map>svg{width:100%;height:100%}.ot-hc-land{fill:var(--l)}.ot-hc-park{fill:var(--p)}.ot-hc-tree{fill:var(--t)}.ot-hc-home{fill:var(--b)}.ot-hc-water{fill:none;stroke:var(--w);stroke-width:20}.ot-hc-edge,.ot-hc-road{fill:none;stroke:var(--e);stroke-width:10.5}.ot-hc-road{stroke:var(--r);stroke-width:8.5}.ot-hc-way{fill:none;stroke:color-mix(in oklab,#2563eb 80%,var(--hc-mix));stroke-width:3.5;stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:1 7}.ot-hc-pin-spot{position:absolute;left:50%;top:53%;width:28px;margin:-35px 0 0 -14px;color:var(--hc-h);filter:drop-shadow(0 4px 5px rgb(0 0 0/.28))}.ot-hc-pin-spot svg{width:28px;height:36px;fill:currentColor;stroke:#fff;stroke-width:2;animation:ot-hc-drop .5s cubic-bezier(.22,1,.36,1)}.ot-hc-pin-spot svg circle{fill:#fff;stroke:none}@keyframes ot-hc-drop{0%{translate:0 -18px;opacity:0}60%{translate:0 2px}}"),
    ("ot-hc-leaf", ".ot-hc-leaf{display:grid;flex:none;width:46px;border-radius:11px;overflow:hidden;text-align:center;background:var(--hc-face);box-shadow:inset 0 0 0 1px var(--hc-line),0 1px 2px rgb(0 0 0/.08)}.ot-hc-month{padding:1px 0;font-size:10px;line-height:15px;font-weight:700;letter-spacing:.06em;text-transform:uppercase;color:#fff;background:#dc2626}.ot-hc-date{font-size:20px;line-height:29px;font-weight:600;letter-spacing:-.02em;color:var(--hc-ink);font-variant-numeric:tabular-nums}"),
    ("ot-hc-desk", ".ot-hc-pic.ot-hc-desk{display:grid;place-items:center;height:118px;background:radial-gradient(circle at 50% 30%,color-mix(in oklab,var(--hc-h) 9%,var(--hc-face)),color-mix(in oklab,var(--hc-h) 22%,var(--hc-face)))}.ot-hc-paper{position:relative;display:block;filter:drop-shadow(0 6px 8px rgb(0 0 0/.16))}.ot-hc-paper svg{width:68px;height:85px}.ot-hc-page{fill:#fff}.ot-hc-fold{fill:color-mix(in oklab,var(--hc-h) 38%,#fff)}.ot-hc-rules{fill:#d6d3d1}.ot-hc-ending{position:absolute;left:-7px;bottom:12px;padding:1px 7px;border-radius:5px;font-size:11px;line-height:17px;font-weight:700;letter-spacing:.03em;color:#fff;background:color-mix(in oklab,var(--hc-h) 88%,#000)}"),
    ("ot-hc-entry", ".ot-hc-entry{display:block;font-family:ui-serif,Georgia,\"Times New Roman\",serif;font-size:25px;line-height:31px;font-weight:600;letter-spacing:-.015em;color:var(--hc-ink);overflow-wrap:anywhere}.ot-hc-sound{font-size:13px;color:var(--hc-dim)}.ot-hc-speech{font-family:ui-serif,Georgia,serif;font-style:italic;font-size:14px;color:var(--hc-d,var(--hc-dim))}"),
    ("ot-hc-senses", ".ot-hc-senses{display:grid;gap:8px}.ot-hc-sense{display:grid;grid-template-columns:14px minmax(0,1fr);gap:8px}.ot-hc-example{display:block;color:var(--hc-dim);font-style:italic}"),
    ("ot-hc-quote", ".ot-hc-quote{display:block;padding-inline-start:12px;border-inline-start:2px solid var(--hc-line);font-family:ui-serif,Georgia,serif;font-size:14px;font-style:italic;color:var(--hc-body)}"),
    ("ot-hc-sums", ".ot-hc-sums{display:grid;gap:6px}.ot-hc-sum{display:flex;align-items:baseline;justify-content:space-between;gap:12px}.ot-hc-sum>.ot-hc-ink{font-weight:550}.ot-hc-main-sum{justify-content:flex-start;gap:8px;margin-top:-10px;font-size:15px}.ot-hc-main-sum>.ot-hc-ink{font-size:30px;line-height:38px;font-weight:600;letter-spacing:-.03em}.ot-hc-main-sum+.ot-hc-sum{margin-top:2px;padding-top:10px;border-top:1px solid var(--hc-line)}"),
    ("ot-hc-figure", ".ot-hc-figure{font-size:28px;line-height:34px;font-weight:600;letter-spacing:-.03em;color:var(--hc-ink);font-variant-numeric:tabular-nums}"),
    ("ot-hc-change", ".ot-hc-change{display:inline-flex;align-items:center;gap:5px;flex:none;padding:2px 9px;border-radius:99px;font-size:12.5px;line-height:18px;font-weight:600;font-variant-numeric:tabular-nums;color:var(--hc-dim);background:var(--hc-wash)}.ot-hc-change[data-way=up]{color:color-mix(in oklab,#059669 68%,var(--hc-mix));background:color-mix(in oklab,#059669 13%,transparent)}.ot-hc-change[data-way=down]{color:color-mix(in oklab,#dc2626 72%,var(--hc-mix));background:color-mix(in oklab,#dc2626 12%,transparent)}"),
    ("ot-hc-chart", ".ot-hc-chart{position:relative;display:block;aspect-ratio:288/64;color:var(--hc-h);border-bottom:1px solid var(--hc-line)}.ot-hc-in .ot-hc-chart svg{position:absolute;overflow:visible}.ot-hc-area{inset:0;width:100%;height:100%;fill:currentColor;opacity:.26;mask-image:linear-gradient(#000,transparent)}.ot-hc-spark{left:-1.39%;top:-6.25%;width:102.78%;height:112.5%}.ot-hc-spark path{fill:none;stroke:currentColor;stroke-width:2.2;stroke-linecap:round;stroke-linejoin:round;animation:ot-hc-draw .8s cubic-bezier(.22,1,.36,1)}.ot-hc-spark circle{fill:currentColor;stroke:var(--hc-face);stroke-width:1.5}.ot-hc-ping{transform-box:fill-box;transform-origin:center;opacity:0;animation:ot-hc-ping 2.2s ease-out infinite}@keyframes ot-hc-draw{from{clip-path:inset(-12px 100% -12px -12px)}to{clip-path:inset(-12px)}}@keyframes ot-hc-ping{0%{opacity:.5;scale:1}70%,to{opacity:0;scale:3.2}}"),
    ("ot-hc-track", ".ot-hc-track{display:block;overflow:hidden;border-radius:99px;background:color-mix(in oklab,var(--hc-ink) 11%,transparent)}.ot-hc-track svg{width:100%;height:6px;fill:var(--hc-h);transform-origin:left;animation:ot-hc-fill .7s cubic-bezier(.22,1,.36,1)}.ot-hc-track rect{rx:3px}.ot-hc-goal{display:grid;gap:7px}@keyframes ot-hc-fill{from{scale:0 1}}"),
    ("ot-hc-sky", ".ot-hc-in:has(>.ot-hc-sky:last-child){padding-bottom:6px}.ot-hc-sky{display:flex;justify-content:space-between;gap:12px;margin:-10px -10px 0;padding:14px 16px;border-radius:10px;color:#fff;background:linear-gradient(165deg,#1668b8,#2f80c9 60%,#4d8fc9);text-shadow:0 1px 2px rgb(0 0 0/.18)}.ot-hc-sky[data-sky=night]{background:linear-gradient(165deg,#0b1026,#27306b)}.ot-hc-sky[data-sky=rain]{background:linear-gradient(165deg,#33475c,#4d6780)}.ot-hc-sky[data-sky=storm]{background:linear-gradient(165deg,#1f2333,#454b66)}.ot-hc-sky[data-sky=snow]{background:linear-gradient(165deg,#3f6489,#5a7ea1)}.ot-hc-sky:is([data-sky=cloud],[data-sky=fog]){background:linear-gradient(165deg,#4b5f73,#64788b)}.ot-hc-spot-name{font-size:15px;font-weight:600}.ot-hc-soft{font-size:12.5px;line-height:17px}.ot-hc-degrees{margin-top:6px;font-size:44px;line-height:46px;font-weight:300;letter-spacing:-.04em}.ot-hc-sun{display:grid;justify-items:end;align-content:space-between;flex:none;font-weight:550}.ot-hc-sun svg{width:70px;height:60px;overflow:visible}.ot-hc-rays{transform-box:fill-box;transform-origin:center;animation:ot-hc-turn 24s linear infinite}.ot-hc-float{animation:ot-hc-float 5s ease-in-out infinite alternate}.ot-hc-drops>*{animation:ot-hc-rain 1.1s linear infinite}.ot-hc-drops>:nth-child(2){animation-delay:-.4s}.ot-hc-drops>:nth-child(3){animation-delay:-.75s}.ot-hc-bolt{animation:ot-hc-bolt 3.2s linear infinite}@keyframes ot-hc-turn{to{rotate:1turn}}@keyframes ot-hc-float{to{translate:4px 0}}@keyframes ot-hc-rain{0%{translate:0 -5px;opacity:0}30%{opacity:1}to{translate:-2px 8px;opacity:0}}@keyframes ot-hc-bolt{0%,8%,14%,to{opacity:1}4%,11%{opacity:.25}}"),
    ("ot-hc-hours", ".ot-hc-hours{display:grid;grid-auto-flow:column;grid-auto-columns:minmax(0,1fr)}.ot-hc-hour{display:grid;justify-items:center;gap:2px}.ot-hc-hour>.ot-hc-dim{font-size:12px;line-height:16px}.ot-hc-hour>.ot-hc-ink{font-weight:550}"),
    ("ot-hc-mono", ".ot-hc-mono{display:inline-flex;align-items:center;gap:6px;padding:1px 8px;border-radius:7px;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:12px;line-height:20px;color:var(--hc-ink);background:var(--hc-wash)}"),
    ("ot-hc-mono-text", ".ot-hc-mono-text{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:12px}"),
    ("ot-hc-pick", ".ot-hc-pick{user-select:all}"),
    ("ot-hc-disc", ".ot-hc-disc{position:relative;flex:none;width:72px;height:72px;margin-inline-end:16px}.ot-hc-disc>.ot-hc-pic{width:100%;height:100%;margin:0;box-shadow:0 4px 12px -3px rgb(0 0 0/.35)}.ot-hc-sleeve>svg{width:100%;height:100%}.ot-hc-vinyl{position:absolute;inset:4px -16px 4px auto;aspect-ratio:1;border-radius:99px;box-shadow:0 0 0 1px var(--hc-line);background:radial-gradient(circle,#fafaf9 0 5%,#c2410c 6% 28%,#1c1917 29%,#3a3532 40%,#1c1917 41% 54%,#3a3532 55%,#1c1917 56% 72%,#3a3532 73%,#1c1917 74%)}.ot-hc-vinyl::after{content:\"\";position:absolute;inset:0;border-radius:inherit;background:conic-gradient(from 20deg,transparent 0 8%,rgb(255 255 255/.22) 13%,transparent 18% 58%,rgb(255 255 255/.22) 63%,transparent 68%)}.ot-hc-disc[data-playing] .ot-hc-vinyl{animation:ot-hc-turn 4s linear infinite}@keyframes ot-hc-turn{to{rotate:1turn}}"),
    ("ot-hc-bars", ".ot-hc-bars{display:inline-flex;align-items:flex-end;gap:2px;flex:none;height:12px}.ot-hc-bars i{width:2.5px;height:100%;border-radius:2px;background:var(--hc-d);transform-origin:bottom;animation:ot-hc-beat .9s ease-in-out infinite alternate}.ot-hc-bars i:nth-child(2){animation-duration:.62s}.ot-hc-bars i:nth-child(3){animation-duration:1.1s}.ot-hc-bars i:nth-child(4){animation-duration:.74s}@keyframes ot-hc-beat{from{scale:1 .25}to{scale:1 1}}"),
    ("ot-hc-play", ".ot-hc-play{display:grid;gap:4px;font-size:12px}.ot-hc-play .ot-hc-track svg{height:4px}"),
    ("ot-hc-bigday", ".ot-hc-bigday{flex:none;font-size:40px;line-height:42px;font-weight:600;letter-spacing:-.05em;color:var(--hc-ink);font-variant-numeric:tabular-nums}"),
    ("ot-hc-plan", ".ot-hc-plan{display:grid;gap:4px}.ot-hc-slot{display:grid;grid-template-columns:auto minmax(0,1fr);gap:10px;padding:5px 10px;border-radius:8px;background:var(--hc-t);box-shadow:inset 3px 0 0 var(--hc-h)}.ot-hc-slot{padding-inline-start:13px}.ot-hc-slot>.ot-hc-dim{color:var(--hc-body)}"),
    ("ot-hc-calm", ".ot-hc-calm{display:flex;align-items:center;gap:8px;padding:10px 12px;border-radius:10px;color:var(--hc-dim);background:var(--hc-wash)}"),
    ("ot-hc-chip", ".ot-hc-chip{aspect-ratio:288/104}.ot-hc-chip>svg{width:100%;height:100%}.ot-hc-sample{position:absolute;inset-inline-start:14px;bottom:10px;display:grid;font-size:13px;line-height:18px;font-weight:550;color:#fff}.ot-hc-chip[data-on=dark] .ot-hc-sample{color:#1c1917}.ot-hc-aa{font-size:24px;line-height:28px;font-weight:650;letter-spacing:-.02em}"),
    ("ot-hc-ramp", ".ot-hc-ramp{overflow:hidden;border-radius:6px;box-shadow:0 0 0 1px var(--hc-line)}.ot-hc-ramp svg{width:100%;height:18px}"),
];

const LATE: [(&str, &str); 4] = [
    ("ot-hc-code", ".ot-hc-code{display:block;overflow:hidden;padding:10px 12px;border-radius:10px;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:12.5px;line-height:20px;white-space:pre-wrap;overflow-wrap:anywhere;color:var(--hc-ink);background:var(--hc-wash)}.ot-hc-code .ot-ik-w{color:color-mix(in oklab,#be185d 60%,var(--hc-mix))}.ot-hc-code .ot-ik-n{color:color-mix(in oklab,#7c3aed 68%,var(--hc-mix))}.ot-hc-code :is(.ot-ik-t,.ot-ik-g){color:color-mix(in oklab,#0369a1 60%,var(--hc-mix))}.ot-hc-code .ot-ik-s{color:color-mix(in oklab,#047857 74%,var(--hc-mix))}.ot-hc-code :is(.ot-ik-d,.ot-ik-k){color:color-mix(in oklab,#b45309 72%,var(--hc-mix))}.ot-hc-code :is(.ot-ik-c,.ot-ik-p){color:var(--hc-dim)}"),
    ("ot-hc-bone", ".ot-hc-bone{display:block;height:11px;border-radius:6px;box-shadow:none;background:color-mix(in oklab,var(--hc-ink) 11%,var(--hc-face));animation:ot-hc-wait 1.3s ease-in-out infinite alternate}.ot-hc-bone.ot-hc-big{height:56px;border-radius:99px}.ot-hc-bone.ot-hc-tile{height:44px;border-radius:12px;background:color-mix(in oklab,var(--hc-ink) 11%,var(--hc-face))}.ot-hc-bone.ot-hc-pic{height:auto;border-radius:10px;background:color-mix(in oklab,var(--hc-ink) 9%,var(--hc-face))}.ot-hc-in .ot-hc-names:has(>.ot-hc-bone){gap:9px}.ot-hc-b1{width:92%}.ot-hc-b2{width:58%}.ot-hc-b3{width:100%}.ot-hc-bone.ot-hc-b4{width:96px;height:32px;border-radius:10px}.ot-hc-b5{width:34%}@keyframes ot-hc-wait{to{opacity:.45}}"),
    ("ot-hc-halt", ".ot-hc-halt{display:grid;justify-items:center;gap:8px;padding:20px 20px 18px;text-align:center;font-size:13px;line-height:19px;color:var(--hc-body)}.ot-hc-halt .ot-hc-round-icon{display:grid;place-items:center;width:38px;height:38px;border-radius:12px;color:var(--hc-dim);background:var(--hc-wash)}.ot-hc-halt .ot-hc-round-icon svg{width:18px;height:18px}.ot-hc-halt[data-why=failed] .ot-hc-round-icon{color:color-mix(in oklab,#dc2626 74%,var(--hc-mix));background:color-mix(in oklab,#dc2626 11%,transparent)}"),
    ("ot-hc-retry", ".ot-hc-retry{appearance:none;height:30px;margin-top:2px;padding:0 12px;border:0;border-radius:9px;font:inherit;font-weight:550;cursor:pointer;color:var(--hc-ink);background:var(--hc-wash);box-shadow:inset 0 0 0 1px var(--hc-line);transition:scale .15s,background-color .15s}.ot-hc-retry:hover{background:color-mix(in oklab,var(--hc-ink) 10%,transparent)}.ot-hc-retry:active{scale:.96}.ot-hc-retry:focus-visible{outline:2px solid var(--hc-ink);outline-offset:2px}"),
];

const OWN: &str = ".ot-hc-own>.ot-hc-title svg{width:16px;height:16px}.ot-hc-own>.ot-hc-lead{display:block;margin-bottom:8px;font-size:13px;line-height:20px;color:var(--hc-dim)}.ot-hc-own>.ot-hc-end{display:block;margin:14px -16px -16px;padding:10px 16px;border-top:1px solid var(--hc-line);background:color-mix(in oklab,var(--hc-wash) 55%,transparent);border-radius:0 0 15px 15px}";

const MARK: &str = ".ot-hc[data-mark]>a{text-decoration:underline dotted 1px color-mix(in oklab,currentColor 50%,transparent);text-underline-offset:.26em}.ot-hc-mark{align-self:center;flex:none;margin-inline-start:3px;opacity:.55;transition:opacity .15s,scale .2s cubic-bezier(.22,1,.36,1)}.ot-hc-mark svg{display:block;width:.8em;height:.8em}.ot-hc:hover>.ot-hc-mark{opacity:1;scale:1.12}";

const LOOKS: [(&str, &str); 4] = [
    ("glass", ".ot-hc-card[data-skin=glass]{background-color:color-mix(in oklab,var(--hc-face) 80%,transparent);backdrop-filter:blur(22px) saturate(1.7)}"),
    ("aurora", ".ot-hc-card[data-skin=aurora]{overflow:clip}.ot-hc-card[data-skin=aurora]::after{content:\"\";position:absolute;z-index:0;inset:-40% -20% 45%;pointer-events:none;border-radius:50%;background:conic-gradient(from 90deg,#f97316,#ec4899,#8b5cf6,#06b6d4,#f97316);filter:blur(42px);opacity:.2;animation:ot-hc-sway 14s linear infinite}.ot-hc-card[data-skin=aurora]>*{position:relative;z-index:1}.ot-hc-card[data-skin=aurora]>.ot-hc-pin{position:absolute}@keyframes ot-hc-sway{to{rotate:1turn}}"),
    ("paper", ".ot-hc-card[data-skin=paper]{font-family:ui-serif,Georgia,serif;background-image:repeating-linear-gradient(0deg,rgb(120 80 30/.035) 0 1px,transparent 1px 4px)}"),
    ("terminal", ".ot-hc-card[data-skin=terminal]{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;background-image:repeating-linear-gradient(0deg,rgb(52 211 153/.05) 0 1px,transparent 1px 3px);box-shadow:0 0 0 1px rgb(52 211 153/.12),0 18px 50px -16px rgb(16 185 129/.45)}"),
];

pub struct Want<'a> {
    pub at: Option<&'a str>,
    pub skin: Option<&'a str>,
    pub mark: bool,
    pub own: bool,
    pub classes: &'a [String],
    pub hues: &'a [String],
    pub extra: String,
}

pub fn sheet(want: &Want<'_>) -> String {
    let mut css = SHELL.replace("[OPEN]", OPEN).replace("SHOW", "visibility:visible;opacity:1").replace("SEEN", SEEN);
    css.push_str("@layer components{");
    if let Some(at) = want.at {
        css.push_str(&place(at));
    }
    if !want.hues.is_empty() {
        css.push_str(".ot-hc-card [data-hue]{--hc-d:color-mix(in oklab,var(--hc-h) 55%,var(--hc-mix));--hc-t:color-mix(in oklab,var(--hc-h) 13%,transparent)}");
        for hue in want.hues {
            css.push_str(&format!(".ot-hc-card [data-hue={hue}]{{--hc-h:{}}}", hex(hue)));
        }
    }
    for (name, block) in PARTS.iter().chain(&LATE) {
        if want.classes.iter().any(|class| class == name) {
            css.push_str(block);
        }
    }
    if want.own {
        css.push_str(OWN);
    }
    if want.mark {
        css.push_str(MARK);
    }
    if let Some((_, block)) = LOOKS.iter().find(|(name, _)| Some(*name) == want.skin) {
        css.push_str(block);
    }
    css.push_str(&want.extra);
    css.push('}');
    css
}
