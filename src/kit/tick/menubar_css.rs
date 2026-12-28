const TRIGGER: &str = r#".ot-mb-t{position:relative;z-index:1;display:inline-flex;height:var(--mb-t,2rem);flex:none;align-items:center;gap:.4rem;margin:0;padding:0 .65rem;border:0;border-radius:var(--mb-tr,.5rem);background:none;color:var(--mb-m,#44403c);font-family:inherit;font-size:var(--mb-f,.875rem);font-weight:500;line-height:1;text-decoration:none;white-space:nowrap;cursor:pointer;-webkit-user-select:none;user-select:none;-webkit-tap-highlight-color:transparent;transition:color .14s,background-color .14s}
.ot-mb-t:hover,.ot-mb-t:focus-visible{background:var(--mb-hot,rgb(28 25 23/.06));color:var(--mb-hi,#0c0a09)}.ot-mb-e:has(>.ot-me-p:is(:popover-open,[data-open=true]))>.ot-mb-t{background:var(--mb-on,rgb(28 25 23/.08));color:var(--mb-ot,#0c0a09)}.ot-mb-t:focus-visible{outline:2px solid var(--mb-ring,#ea580c);outline-offset:-2px}.ot-mb-t:disabled{opacity:.42;cursor:default;background:none}
.ot-mb-t svg{width:1.05em;height:1.05em;flex:none}.ot-mb-i{display:inline-flex}.ot-mb-w u{text-decoration-thickness:1px;text-underline-offset:.18em}.ot-mb-n{padding:.18em .5em;border-radius:99px;background:var(--mb-on,rgb(28 25 23/.08));font-size:.74em;font-weight:650;font-variant-numeric:tabular-nums}.ot-mb-c{display:none}.ot-mb-o{position:absolute;inset:0;display:none}
.ot-mb-e:has(>.ot-me-p a[aria-current=page])>.ot-mb-t .ot-mb-w,.ot-mb-t[aria-current=page] .ot-mb-w{box-shadow:0 .42em 0 -.32em currentColor}.ot-mb-e>.ot-me-p a[aria-current=page]{font-weight:600}
@media(prefers-color-scheme:dark){.ot-mb-t{color:var(--mb-m,#d6d3d1)}.ot-mb-t:hover,.ot-mb-t:focus-visible{background:var(--mb-hot,rgb(255 255 255/.09));color:var(--mb-hi,#fff)}.ot-mb-e:has(>.ot-me-p:is(:popover-open,[data-open=true]))>.ot-mb-t{background:var(--mb-on,rgb(255 255 255/.13));color:var(--mb-ot,#fff)}.ot-mb-n{background:var(--mb-on,rgb(255 255 255/.13))}}
@media(pointer:coarse){.ot-mb-t{min-height:2.5rem}}@media(forced-colors:active){.ot-mb-e:has(>.ot-me-p:popover-open)>.ot-mb-t{outline:2px solid Highlight;outline-offset:-2px}}
"#;

const BAR: &str = r#".ot-mb{--mb-p:#fff;--mb-m:#44403c;--mb-hi:#0c0a09;--mb-ot:#0c0a09;--mb-dim:#57534e;--mb-line:rgb(28 25 23/.1);--mb-hot:rgb(28 25 23/.06);--mb-on:rgb(28 25 23/.09);--mb-mix:#1c1917;--mb-w:#fff;--mb-ring:var(--mb-h);--mb-t:2rem;--mb-f:.875rem;--mb-r:.75rem;--mb-tr:.5rem;--mb-pad:.25rem;position:relative;display:flex;box-sizing:border-box;width:fit-content;max-width:100%;min-width:0;align-items:center;gap:.25rem;padding:var(--mb-pad);border:1px solid var(--mb-line);border-radius:var(--mb-r);background:var(--mb-p);color:var(--mb-m);font-size:var(--mb-f);box-shadow:inset 0 1px 0 rgb(255 255 255/.7),0 1px 2px rgb(28 25 23/.05)}
@media(prefers-color-scheme:dark){.ot-mb{--mb-p:#1c1917;--mb-m:#d6d3d1;--mb-hi:#fff;--mb-ot:#fff;--mb-dim:#a8a29e;--mb-line:rgb(255 255 255/.1);--mb-hot:rgb(255 255 255/.09);--mb-on:rgb(255 255 255/.14);--mb-mix:#fff;box-shadow:inset 0 1px 0 rgb(255 255 255/.05),0 1px 2px rgb(0 0 0/.4)}}
.ot-mb[data-full]{width:100%}.ot-mb[data-tint]{--mb-on:color-mix(in oklab,var(--mb-h) 15%,transparent);--mb-ot:color-mix(in oklab,var(--mb-h) 62%,var(--mb-mix))}.ot-mb[data-tint] .ot-me-p{--ot-me-hot:color-mix(in oklab,var(--mb-h) 13%,transparent)}
.ot-mb-row{position:relative;display:flex;min-width:0;align-items:center;gap:2px;overflow-x:auto;scrollbar-width:none}.ot-mb-row::-webkit-scrollbar{display:none}.ot-mb-row:has(>.ot-mb-e>[data-open=true]){overflow:visible}.ot-mb-row:has(>.ot-mb-e>[data-open=true])>.ot-mb-e>.ot-mb-t{z-index:81}
@media(hover:hover){.ot-mb-row:has(>.ot-mb-e>.ot-me-p:is(:popover-open,[data-open=true]))>.ot-mb-e:not(:has(>.ot-me-p:is(:popover-open,[data-open=true])))>.ot-mb-t:not(:disabled)>.ot-mb-o{display:block}}
.ot-mb-g{display:none}@supports(anchor-scope:all){@media(prefers-reduced-motion:no-preference){.ot-mb-row{anchor-scope:--ot-mb-g}.ot-mb-t:not(:disabled):is(:hover,:focus-visible),.ot-mb-row:not(:has(.ot-mb-t:not(:disabled):hover))>.ot-mb-e:has(>.ot-me-p:is(:popover-open,[data-open=true]))>.ot-mb-t{anchor-name:--ot-mb-g}.ot-mb-row:has(.ot-mb-t:not(:disabled):hover) .ot-mb-t:focus-visible:not(:hover){anchor-name:none}
.ot-mb-row .ot-mb-t:hover,.ot-mb-row .ot-mb-t:focus-visible{background-color:transparent}.ot-mb-row:has(.ot-mb-t:not(:disabled):is(:hover,:focus-visible),>.ot-mb-e>.ot-me-p:is(:popover-open,[data-open=true]))>.ot-mb-g{position:absolute;z-index:0;display:block;top:anchor(--ot-mb-g top);left:anchor(--ot-mb-g left);width:anchor-size(--ot-mb-g width);height:anchor-size(--ot-mb-g height);border-radius:var(--mb-tr);background:var(--mb-hot);pointer-events:none;transition:left .2s cubic-bezier(.22,1,.36,1),width .2s cubic-bezier(.22,1,.36,1)}}}
.ot-mb-side{display:inline-flex;flex:none;align-items:center;gap:.4rem;padding-inline:.35rem;color:var(--mb-hi)}.ot-mb-side svg{width:1.15em;height:1.15em}.ot-mb-side[data-end]{margin-inline-start:auto}.ot-mb-title{display:flex;min-width:0;flex:1 1 0;align-items:center;justify-content:center;gap:.5rem;padding-inline:.75rem;color:var(--mb-dim);font-size:.93em}.ot-mb-title b{overflow:hidden;color:var(--mb-hi);font-weight:600;text-overflow:ellipsis;white-space:nowrap}
.ot-mb-dot{width:.42rem;height:.42rem;flex:none;border-radius:9px;background:var(--mb-h);animation:ot-mb-in .3s cubic-bezier(.34,1.56,.64,1)}@keyframes ot-mb-in{from{scale:0}}.ot-mb-status{display:inline-flex;flex:none;align-items:center;gap:.4rem;padding-inline:.5rem;color:var(--mb-dim);font-size:.86em;font-variant-numeric:tabular-nums;white-space:nowrap}.ot-mb-title~.ot-mb-side[data-end],.ot-mb-status~.ot-mb-side[data-end]{margin-inline-start:0}.ot-mb-row~.ot-mb-status{margin-inline-start:auto}.ot-mb-title~.ot-mb-status,.ot-mb-find~.ot-mb-status{margin-inline-start:0}
.ot-mb-spin{width:.8rem;height:.8rem;border:2px solid;border-inline-end-color:transparent;border-radius:9px;opacity:.7;animation:ot-mb-spin .7s linear infinite}@keyframes ot-mb-spin{to{rotate:1turn}}.ot-mb-find{min-width:0;flex:0 1 17rem;margin-inline-start:auto}.ot-mb-title~.ot-mb-find{margin-inline-start:0}.ot-mb-burger{display:none}
@media(prefers-reduced-motion:reduce){.ot-mb-t,.ot-mb-dot{transition:none;animation:none}.ot-mb-spin{animation-duration:2.4s}}@media(max-width:39.99rem){.ot-mb-title{justify-content:flex-start}.ot-mb-find{flex-basis:9rem}.ot-mb-status:has(~.ot-mb-side){display:none}}@media print{.ot-mb{display:none}}
"#;

const FOLD: &str = r#".ot-mb-row[data-fold]{inset:auto;margin:0;padding:0;border:0;background:none;color:inherit;width:auto;height:auto;max-width:none;max-height:none}
@media(max-width:39.99rem){.ot-mb-burger{display:inline-flex}.ot-mb-row[data-fold]{position:fixed;inset:auto .5rem max(.5rem,env(safe-area-inset-bottom));display:none;max-height:82dvh;flex-direction:column;align-items:stretch;gap:2px;padding:1.1rem .5rem .5rem;overflow:hidden auto;overscroll-behavior:contain;border:1px solid var(--mb-line);border-radius:1.25rem;background:var(--mb-sheet,var(--mb-p));color:var(--mb-m);font-size:1rem;box-shadow:0 -1px 0 rgb(255 255 255/.06),0 40px 72px -20px rgb(0 0 0/.55);opacity:0;translate:0 2.5rem;transition:opacity .17s cubic-bezier(.4,0,1,1),translate .17s cubic-bezier(.4,0,1,1),display .17s allow-discrete,overlay .17s allow-discrete}
.ot-mb-row[data-fold]:popover-open{display:flex;opacity:1;translate:none;transition-duration:.3s;transition-timing-function:cubic-bezier(.22,1,.36,1)}@starting-style{.ot-mb-row[data-fold]:popover-open{opacity:0;translate:0 2.5rem}}.ot-mb-row[data-fold]::before{content:"";position:absolute;top:.45rem;left:50%;width:2.25rem;height:.25rem;translate:-50% 0;border-radius:9px;background:currentColor;opacity:.2}.ot-mb-row[data-fold]::backdrop{background:rgb(12 10 9/.45);opacity:0;transition:opacity .2s,display .2s allow-discrete,overlay .2s allow-discrete}.ot-mb-row[data-fold]:popover-open::backdrop{opacity:1}@starting-style{.ot-mb-row[data-fold]:popover-open::backdrop{opacity:0}}
.ot-mb-row[data-fold]>.ot-mb-e{display:flex}.ot-mb-row[data-fold]>.ot-mb-e>.ot-mb-t{width:100%;height:auto;min-height:2.85rem;padding-inline:.85rem;font-size:1rem}.ot-mb-row[data-fold] .ot-mb-c{display:inline-flex;margin-inline-start:auto;opacity:.5}.ot-mb-row[data-fold] .ot-mb-o,.ot-mb-row[data-fold]>.ot-mb-g{display:none}}
@media(max-width:39.99rem) and (prefers-reduced-motion:reduce){.ot-mb-row[data-fold],.ot-mb-row[data-fold]:popover-open{translate:none}}
"#;

const FIND: &str = r#".ot-mb .ot-mb-find .ot-cm-line>.ot-cm-bar{height:max(var(--mb-t),1.75rem);gap:.5rem;padding-inline:.6rem .4rem;border-radius:var(--mb-tr);background:var(--mb-hot);color:var(--mb-hi);box-shadow:inset 0 0 0 1px var(--mb-line)}.ot-mb .ot-mb-find .ot-cm-line>.ot-cm-bar:focus-within{box-shadow:inset 0 0 0 1px var(--mb-ring),0 0 0 3px color-mix(in oklab,var(--mb-ring) 22%,transparent)}.ot-mb .ot-mb-find .ot-cm-bar .ot-cm-mag{color:var(--mb-dim)}.ot-mb .ot-mb-find .ot-cm-bar .ot-cm-input::placeholder{color:var(--mb-dim)}.ot-mb .ot-mb-find .ot-cm-bar kbd{height:1.2rem;background:none;box-shadow:inset 0 0 0 1px var(--mb-line);color:var(--mb-dim)}
@media(pointer:fine){.ot-mb .ot-mb-find .ot-cm-bar .ot-cm-input{font-size:var(--mb-f)}}@media(pointer:coarse){.ot-mb .ot-mb-find .ot-cm-line>.ot-cm-bar{height:2.5rem}}"#;
const EYES: &str =r#"@keyframes ot-mb-see{to{outline-color:transparent}}.ot-mb-eye{position:absolute;top:0;left:0;width:1px;height:1px;opacity:0;pointer-events:none;animation:ot-mb-see 1ms!important}"#;
const BUSY: &str = ":is(:is(input:not([type=button],[type=submit],[type=reset],[type=image],[type=checkbox],[type=radio],[type=range],[type=color],[type=file]),textarea,select,[contenteditable]:not([contenteditable=false]),[role=textbox]):focus,dialog:modal,[aria-modal=true]:popover-open)";

const PAINTS: [(&str, &str); 8] = [
    ("solid", ".ot-mb{--mb-p:color-mix(in oklab,var(--mb-h) 80%,#000);--mb-m:color-mix(in oklab,var(--mb-w) 88%,transparent);--mb-hi:var(--mb-w);--mb-ot:var(--mb-w);--mb-dim:color-mix(in oklab,var(--mb-w) 78%,transparent);--mb-hot:color-mix(in oklab,var(--mb-w) 14%,transparent);--mb-on:color-mix(in oklab,var(--mb-w) 23%,transparent);--mb-line:transparent;--mb-ring:var(--mb-w)}"),
    ("soft", ".ot-mb{--mb-p:color-mix(in oklab,var(--mb-h) 9%,transparent);--mb-sheet:color-mix(in oklab,var(--mb-h) 9%,var(--mb-base));--mb-line:transparent;box-shadow:none}"),
    ("ghost", ".ot-mb{--mb-p:transparent;--mb-sheet:var(--mb-base);--mb-line:transparent;box-shadow:none}"),
    ("dashed", ".ot-mb{border-style:dashed;--mb-line:color-mix(in oklab,var(--mb-h) 45%,transparent);box-shadow:none}"),
    ("raised", ".ot-mb{box-shadow:inset 0 -3px 0 color-mix(in oklab,var(--mb-h) 16%,transparent),inset 0 1px 0 rgb(255 255 255/.5),0 6px 14px -8px rgb(28 25 23/.4);padding-bottom:calc(var(--mb-pad) + 3px)}"),
    ("shadow", ".ot-mb{box-shadow:0 1px 2px -1px rgb(28 25 23/.2),0 14px 28px -14px rgb(28 25 23/.28),0 32px 56px -28px rgb(28 25 23/.4)}"),
    ("glow", ".ot-mb{--mb-line:color-mix(in oklab,var(--mb-h) 45%,transparent);box-shadow:0 0 0 1px color-mix(in oklab,var(--mb-h) 12%,transparent),0 0 28px -6px color-mix(in oklab,var(--mb-h) 60%,transparent)}"),
    ("glass", ".ot-mb{--mb-p:color-mix(in oklab,var(--mb-base) 62%,transparent);--mb-sheet:var(--mb-base);isolation:isolate}.ot-mb::before{content:\"\";position:absolute;z-index:-1;inset:0;border-radius:inherit;-webkit-backdrop-filter:blur(22px) saturate(1.7);backdrop-filter:blur(22px) saturate(1.7)}"),
];

const LOOKS: [(&str, &str); 8] = [
    ("mac", ".ot-mb{--mb-t:1.6rem;--mb-f:.8125rem;--mb-r:.7rem;--mb-tr:.35rem;--mb-pad:.35rem .6rem;--mb-p:linear-gradient(#f7f7f7,#ececec);--mb-sheet:#f4f4f4;--mb-on:color-mix(in oklab,var(--mb-h) 84%,#000);--mb-ot:#fff}.ot-mb[data-hue=ink]{--mb-h:#2563eb}@media(prefers-color-scheme:dark){.ot-mb{--mb-p:linear-gradient(#3a3a3c,#2c2c2e);--mb-sheet:#2c2c2e}}.ot-mb-dots{display:inline-flex;flex:none;gap:.5rem;padding-inline-end:.6rem}.ot-mb-dots i{width:.75rem;height:.75rem;border-radius:9px;background:#ff5f57;box-shadow:inset 0 0 0 .5px rgb(0 0 0/.2)}.ot-mb-dots i:nth-child(2){background:#febc2e}.ot-mb-dots i:nth-child(3){background:#28c840}"),
    ("windows", ".ot-mb{--mb-t:1.75rem;--mb-f:.8125rem;--mb-r:.25rem;--mb-tr:.25rem;--mb-pad:.15rem .3rem;--mb-p:#f3f3f3;--mb-m:#1b1b1b;box-shadow:none}.ot-mb-t{font-weight:400}@media(prefers-color-scheme:dark){.ot-mb{--mb-p:#202020;--mb-m:#f3f3f3}}"),
    ("code", ".ot-mb{--mb-t:1.6rem;--mb-f:.8125rem;--mb-r:.5rem;--mb-tr:.3rem;--mb-pad:.25rem .5rem;--mb-p:#1f1f1f;--mb-m:#cccccc;--mb-hi:#fff;--mb-ot:#fff;--mb-dim:#a6a6a6;--mb-mix:#fff;--mb-line:#353535;--mb-hot:rgb(255 255 255/.09);--mb-on:rgb(255 255 255/.14);box-shadow:none}.ot-mb[data-hue=ink]{--mb-h:#3794ff}.ot-mb-t{font-weight:400}.ot-mb-find{flex:0 1 24rem;margin-inline:auto}"),
    ("neon", ".ot-mb{--mb-p:#0b0716;--mb-m:#e9d5ff;--mb-hi:#fff;--mb-ot:#fff;--mb-dim:#c4a9e6;--mb-mix:#fff;--mb-line:rgb(217 70 239/.55);--mb-hot:rgb(217 70 239/.2);--mb-on:rgb(217 70 239/.34);--mb-ring:#f0abfc;box-shadow:0 0 0 1px rgb(217 70 239/.15),0 0 34px -8px rgb(217 70 239/.6)}"),
    ("terminal", ".ot-mb{--mb-p:#07130b;--mb-m:#a7f3c0;--mb-hi:#d1fadf;--mb-ot:#04240f;--mb-dim:#86c79a;--mb-mix:#fff;--mb-line:rgb(74 222 128/.35);--mb-hot:rgb(74 222 128/.18);--mb-on:#4ade80;--mb-ring:#4ade80;--mb-r:6px;--mb-tr:2px;font-family:ui-monospace,SFMono-Regular,Menlo,monospace;box-shadow:none}"),
    ("paper", ".ot-mb{--mb-p:#fbf5e6;--mb-m:#4a3620;--mb-hi:#2b1d0d;--mb-ot:#2b1d0d;--mb-dim:#6b573f;--mb-mix:#1c1917;--mb-line:rgb(120 72 20/.24);--mb-hot:rgb(120 72 20/.1);--mb-on:rgb(120 72 20/.17);font-family:ui-serif,Georgia,serif}"),
    ("clay", ".ot-mb{--mb-p:#fff4ec;--mb-m:#6b3417;--mb-hi:#431c07;--mb-ot:#431c07;--mb-dim:#7c4a2d;--mb-mix:#1c1917;--mb-line:transparent;--mb-hot:rgb(234 88 12/.11);--mb-on:rgb(234 88 12/.2);--mb-r:1.4rem;--mb-tr:1rem;--mb-pad:.4rem;box-shadow:inset 0 2px 3px #fff,inset 0 -5px 10px rgb(194 65 12/.14),0 16px 28px -16px rgb(124 45 18/.5)}"),
    ("aurora", ".ot-mb{background-image:radial-gradient(60% 160% at 8% 0,rgb(56 189 248/.24),transparent),radial-gradient(50% 160% at 92% 10%,rgb(168 85 247/.24),transparent),radial-gradient(60% 140% at 55% 100%,rgb(52 211 153/.2),transparent)}"),
];

const CODE: &str = r#".ot-mb[data-look=code] .ot-me-p,.ot-mb[data-look=code] .ot-me-f{--ot-me-p:#1f1f1f;--ot-me-hot:#04395e;--ot-me-hr:.3rem;background-color:#1f1f1f;border-color:#454545;border-radius:.5rem;color:#ccc}.ot-mb[data-look=code] .ot-me-p :is(.ot-me-r,.ot-me-r:is(:hover,:focus-visible),.mi-icon,kbd,.ot-me-t *,.ot-me-m){color:#ccc}.ot-mb[data-look=code] .ot-me-p .ot-me-d .ot-me-t *{color:#f48771}.ot-mb[data-look=code] .ot-me-p [role=separator]{background-color:#454545}"#;

pub const LOOK_NAMES: [&str; 8] = ["mac", "windows", "code", "neon", "terminal", "paper", "clay", "aurora"];

const SIZES: [(&str, &str, &str); 5] = [("1.5rem", ".75rem", ".75rem"), ("1.75rem", ".8125rem", ".8125rem"), ("2rem", ".875rem", ".875rem"), ("2.4rem", "1rem", "1rem"), ("2.8rem", "1.125rem", "1.125rem")];
const ROUNDS: [(&str, &str, &str); 6] = [("0", "0", "0"), (".4rem", ".25rem", ".4rem"), (".6rem", ".4rem", ".55rem"), (".75rem", ".5rem", ".875rem"), ("1rem", ".75rem", "1rem"), ("99px", "99px", "1.25rem")];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wants {
    pub id: String,
    pub hue: &'static str,
    pub paint: Option<&'static str>,
    pub look: Option<&'static str>,
    pub size: Option<usize>,
    pub round: Option<usize>,
    pub fold: bool,
    pub hears: bool,
    pub finds: bool,
}

fn own(css: &str, mark: &str) -> String {
    css.replace(".ot-mb{", &format!(".ot-mb{mark}{{")).replace(".ot-mb[data-hue", &format!(".ot-mb{mark}[data-hue")).replace(".ot-mb::before", &format!(".ot-mb{mark}::before")).replace(".ot-mb-t{", &format!(".ot-mb{mark} .ot-mb-t{{")).replace(".ot-mb-find{", &format!(".ot-mb{mark} .ot-mb-find{{"))
}

pub fn alone() -> String {
    format!("@layer components{{{TRIGGER}}}")
}

pub fn sheet(wants: &Wants) -> String {
    let mut css = format!("@layer components{{{TRIGGER}{BAR}");
    css.push_str(".ot-mb{--mb-base:#fff}@media(prefers-color-scheme:dark){.ot-mb{--mb-base:#1c1917}}");
    if wants.hue == "ink" {
        css.push_str(".ot-mb[data-hue=ink]{--mb-h:#44403c}.ot-mb[data-hue=ink]{--mb-ring:#ea580c}@media(prefers-color-scheme:dark){.ot-mb[data-hue=ink]{--mb-h:#d6d3d1;--mb-ring:#fb923c}.ot-mb[data-hue=ink][data-paint=solid]{--mb-h:#fff;--mb-w:#1c1917}}");
    } else {
        css.push_str(&format!(".ot-mb[data-hue={0}]{{--mb-h:{1}}}", wants.hue, crate::kit::many_css::hex(wants.hue)));
    }
    if wants.fold {
        css.push_str(FOLD);
    }
    if let Some((name, rules)) = PAINTS.iter().find(|(name, _)| Some(*name) == wants.paint) {
        css.push_str(&own(rules, &format!("[data-paint={name}]")));
    }
    if wants.paint == Some("gradient") {
        css.push_str(&own(PAINTS[0].1, "[data-paint=gradient]"));
        css.push_str(".ot-mb[data-paint=gradient]{--mb-sheet:var(--mb-p);background-image:linear-gradient(100deg,color-mix(in oklab,var(--mb-h) 80%,#000),color-mix(in oklab,var(--mb-h) 62%,#6d28d9))}");
    }
    if let Some((name, rules)) = LOOKS.iter().find(|(name, _)| Some(*name) == wants.look) {
        css.push_str(&own(rules, &format!("[data-look={name}]")));
    }
    let id = &wants.id;
    let mut panels = String::new();
    if let Some((height, text, inside)) = wants.size.and_then(|at| SIZES.get(at)) {
        css.push_str(&format!(".ot-mb.ot-mb-{id}{{--mb-t:{height};--mb-f:{text}}}"));
        panels.push_str(&format!(".ot-mb-{id} .ot-me-p{{font-size:{inside}}}"));
    }
    if let Some((bar, trigger, panel)) = wants.round.and_then(|at| ROUNDS.get(at)) {
        css.push_str(&format!(".ot-mb.ot-mb-{id}{{--mb-r:{bar};--mb-tr:{trigger}}}"));
        panels.push_str(&format!(".ot-mb-{id} .ot-me-p{{border-radius:{panel};--ot-me-hr:min({trigger},.75rem)}}"));
    }
    css.push('}');
    css.push_str(&panels);
    if wants.look == Some("code") {
        css.push_str(CODE);
    }
    if wants.finds {
        css.push_str(FIND);
    }
    if wants.hears {
        css.push_str(EYES);
        css.push_str(&format!("html:not(:has({BUSY})) .ot-mb-eye[data-eye=on],html:has({BUSY}) .ot-mb-eye[data-eye=off]{{animation:none!important}}"));
    }
    crate::kit::tick::themed(&css)
}
