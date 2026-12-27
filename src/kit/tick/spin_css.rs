use super::spin::forms::KEYS;

pub const EXPO: &str = "cubic-bezier(.16,1,.3,1)";

const MOVE: &str = "@media screen and (prefers-reduced-motion:no-preference)";

pub const BASE: &str = ".ot-sp-a{--sp-t:calc(var(--n,1.2s)*var(--sp-q,1));--sp-b:calc(var(--sp-s)*1em);--sp-f:color-mix(in srgb,currentColor 17%,transparent);position:relative;display:inline-block;flex:none;width:1em;height:1em;line-height:1;vertical-align:middle;direction:ltr;print-color-adjust:exact;-webkit-print-color-adjust:exact}\
.ot-sp-a svg{position:absolute;inset:0;display:block;width:100%;height:100%;overflow:visible}\
.ot-sp-a u,.ot-sp-a i,.ot-sp-a b,.ot-sp-a s{position:absolute;inset:0;display:block;font-style:normal;font-weight:inherit;text-decoration:none}\
.ot-sp-rail{fill:none;stroke:var(--sp-f);stroke-width:calc(var(--sp-s)*16);stroke-linecap:round;stroke-linejoin:round}\
.ot-sp-a u,.ot-sp-a i,.ot-sp-a b,.ot-sp-a s{--a:none;animation:var(--a) calc(var(--sp-t)*var(--k,1)) var(--sp-bend,var(--e,linear)) calc(var(--sp-t)*(var(--d,0) + var(--sp-h,0))) infinite var(--sp-way,normal) var(--sp-play,running)}\
@media (prefers-reduced-motion:reduce){.ot-sp-a u,.ot-sp-a i,.ot-sp-a b,.ot-sp-a s{animation:none}.ot-sp-a{animation:~rest 1.7s ease-in-out infinite alternate}}\
@media print{.ot-sp-a,.ot-sp-a u,.ot-sp-a i,.ot-sp-a b,.ot-sp-a s{animation:none}}";

pub const DRAWS: &str = ".ot-sp-a g{--a:none;transform-box:view-box;transform-origin:center;animation:var(--a) calc(var(--sp-t)*var(--k,1)) var(--sp-bend,var(--e,linear)) calc(var(--sp-t)*(var(--d,0) + var(--sp-h,0))) infinite var(--sp-way,normal) var(--sp-play,running)}\
@media (prefers-reduced-motion:reduce){.ot-sp-a g{animation:none}}@media print{.ot-sp-a g{animation:none}}";

pub const PACES: [(&str, &str); 3] = [("slow", ".ot-sp-a[data-sp-q=slow]{--sp-q:1.8}"), ("fast", ".ot-sp-a[data-sp-q=fast]{--sp-q:.6}"), ("calm", ".ot-sp-a[data-sp-q=calm]{--sp-q:2.1;opacity:.72}")];

pub const OWN: &str = ".ot-sp-own{--a:none;position:absolute;inset:0;display:grid;place-items:center;line-height:1;animation:var(--a) calc(var(--n,1.2s)*var(--sp-q,1)) var(--e,ease-in-out) infinite var(--sp-play,running)}\
.ot-sp-own>*{width:100%;height:100%;object-fit:contain}.ot-sp-own>span{display:grid;place-items:center;font-size:.8em}\
.ot-sp-a[data-sp-ringed]>.ot-sp-own{inset:25%;font-size:.5em}.ot-sp-a[data-sp-ringed]>.ot-sp-own>img{border-radius:50%;object-fit:cover;inset:0}\
@media (prefers-reduced-motion:reduce){.ot-sp-own{animation:none}}@media print{.ot-sp-own{animation:none}}";

pub const DRAWN: &str = ".ot-sp-a[data-sp-m=draw] .ot-sp-own{--n:2.6s}.ot-sp-a[data-sp-m=draw] .ot-sp-own svg *{stroke-dasharray:66;stroke-dashoffset:calc(var(--sp-g)*1px);animation:~draw calc(2.6s*var(--sp-q,1)) cubic-bezier(.5,0,.3,1) infinite}\
@media (prefers-reduced-motion:reduce){.ot-sp-a[data-sp-m=draw] .ot-sp-own svg *{animation:none}}";

pub const DRAW_KEY: &str = "@property --sp-g{syntax:\"<number>\";inherits:false;initial-value:0}@keyframes ot-sp-draw{0%{--sp-g:66}45%,62%{--sp-g:0}to{--sp-g:-66}}";

pub const END: &str = ".ot-sp-a[data-sp-now]{--sp-in:.82;transition:color .3s ease-out}.ot-sp-a[data-sp-now]:is([data-sp=ring],[data-sp=arc],[data-sp=comet]){--sp-in:1}.ot-sp-a[data-sp-now]>.ot-sp-go{transition:opacity .28s ease-out,scale .4s EXPO}\
.ot-sp-a[data-sp-now]:is([data-sp-now=done],[data-sp-now=fail],[data-sp-now=wait],[data-sp-now=run],[data-sp-known])>.ot-sp-go{opacity:0;scale:var(--sp-in);visibility:hidden;transition:opacity .28s ease-out,scale .4s EXPO,visibility 0s .3s}\
.ot-sp-a[data-sp-now]:is([data-sp-now=done],[data-sp-now=fail],[data-sp-now=wait],[data-sp-now=run],[data-sp-known]):is([data-sp=orbit],[data-sp=cradle],[data-sp=square],[data-sp=orb],[data-sp=liquid],[data-sp=atom],[data-sp=clock])::before,.ot-sp-a[data-sp-now]:is([data-sp-now=done],[data-sp-now=fail],[data-sp-now=wait],[data-sp-now=run],[data-sp-known]):is([data-sp=orb],[data-sp=atom],[data-sp=clock])::after{animation:none;opacity:0}\
.ot-sp-a[data-sp-now=pause]:is([data-sp=orbit],[data-sp=cradle],[data-sp=square],[data-sp=orb],[data-sp=liquid],[data-sp=atom],[data-sp=clock])::before,.ot-sp-a[data-sp-now=pause]:is([data-sp=orb],[data-sp=atom],[data-sp=clock])::after{animation:none;opacity:.14}\
.ot-sp-a[data-sp-now=pause]{--sp-play:paused}.ot-sp-a[data-sp-now=pause]>.ot-sp-go{opacity:.4}.ot-sp-a[data-sp-now=pause]:not([data-sp=ring],[data-sp=arc],[data-sp=comet])>.ot-sp-go{animation:none;opacity:.14}\
.ot-sp-a[data-sp-now]>.ot-sp-end{--sp-j:0;translate:calc(sin(var(--sp-j)*900deg)*(1 - var(--sp-j))*.12em) 0;transition:scale .5s cubic-bezier(.34,1.8,.5,1) .12s}\
.ot-sp-end circle{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*24);stroke-linecap:var(--sp-cap,round);r:calc(12px - var(--sp-s)*12px);transform:rotate(-90deg);transform-origin:12px 12px;transition:stroke-dasharray .7s EXPO,opacity .25s ease-out}\
.ot-sp-end .ot-sp-rail{stroke:var(--sp-f);opacity:0}.ot-sp-end path{fill:none;stroke:currentColor;stroke-width:calc(var(--sp-s)*26);stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:1;stroke-dashoffset:1;opacity:0;transition:stroke-dashoffset .18s ease-in,opacity .15s}\
.ot-sp-a:is([data-sp-now=done],[data-sp-now=fail],[data-sp-now=wait],[data-sp-now=run],[data-sp-now=pause]) .ot-sp-rail{opacity:1}\
.ot-sp-a[data-sp-now=wait] .ot-sp-end .ot-sp-rail{stroke-dasharray:.1 8.3;stroke:currentColor}\
.ot-sp-a[data-sp-now=done] .ot-sp-ok,.ot-sp-a[data-sp-now=fail] .ot-sp-bad,.ot-sp-a[data-sp-now=pause] .ot-sp-hold{stroke-dashoffset:0;opacity:1;transition:stroke-dashoffset .36s cubic-bezier(.6,0,.3,1) .24s,opacity .1s .24s}\
.ot-sp-a[data-sp-now=busy]:not([data-sp=ring],[data-sp=arc],[data-sp=comet])>.ot-sp-end{scale:.9}.ot-sp-a[data-sp-now=fail]>.ot-sp-end{--sp-j:1;transition:--sp-j .6s linear}\
.ot-sp-no{position:absolute;inset:0;display:grid;place-items:center;font-size:.33em;font-weight:600;font-variant-numeric:tabular-nums;letter-spacing:-.03em;line-height:1;transition:opacity .2s ease-out;white-space:nowrap}.ot-sp-no[data-sp-long]{font-size:.25em}\
.ot-sp-a[data-sp-now]:not([data-sp-now=run])>.ot-sp-no{opacity:0}\
@media (prefers-reduced-motion:reduce){.ot-sp-a[data-sp-now]:not([data-sp-now=busy]){animation:none}.ot-sp-a[data-sp-now]>*,.ot-sp-end *{transition-duration:.01s!important;transition-delay:0s!important}}";

pub const END_KEY: &str = "@property --sp-j{syntax:\"<number>\";inherits:false;initial-value:0}";

pub const LATE: &str = ".ot-sp-late{animation:~in .32s EXPO var(--sp-wait,.4s) backwards}";
pub const LATE_KEY: &str = "@keyframes ot-sp-in{0%{opacity:0;visibility:hidden}1%{opacity:0;visibility:visible}}";

pub const GATE: &str = ".ot-sp-gate{transition:opacity .22s ease-out,scale .3s EXPO,display .3s allow-discrete,visibility .3s}.ot-sp-gate:is([hidden],[data-sp-off]){opacity:0;scale:.86;visibility:hidden}@starting-style{body:has([data-o]) .ot-sp-gate:not([hidden],[data-sp-off]){opacity:0;scale:.86}}@media (prefers-reduced-motion:reduce){.ot-sp-gate{transition-duration:.01s}}";

pub const SWAP: &str = ".ot-sp-swap>:not(style){grid-area:1/1;transition:opacity .22s ease-out,translate .34s EXPO,visibility .22s}\
.ot-sp-swap>.ot-sp-in{display:inline-flex;align-items:center;justify-content:center;gap:.5em}\
.ot-sp-swap>:is(.ot-sp-in:not([inert]),.ot-sp-up:not([data-sp-off])){transition-delay:.08s,.04s,0s}.ot-sp-swap>:is([inert],[data-sp-off]){transition-duration:.13s,.3s,.2s}\
.ot-sp-swap>.ot-sp-in[inert]{opacity:0;translate:0 -.5em;visibility:hidden}.ot-sp-swap>.ot-sp-up{align-items:center;justify-content:center;white-space:nowrap}\
.ot-sp-swap>.ot-sp-up[data-sp-off]{opacity:0;translate:0 .5em;visibility:hidden}.ot-sp-swap>.ot-sp-up[data-sp-off] .ot-sp-a{--sp-play:paused}\
.ot-sp-swap[data-sp-dim]>.ot-sp-in[inert]{opacity:.32;translate:0;visibility:visible}\
@media (prefers-reduced-motion:reduce){.ot-sp-swap>*{transition-duration:.01s!important}}";

pub const DOTTED: &str = ".ot-sp-el i{font-style:normal;animation:~type 1.5s steps(1,end) infinite}.ot-sp-el i:nth-child(1){--sp-l:0}.ot-sp-el i:nth-child(2){animation-name:~type-b}.ot-sp-el i:nth-child(3){animation-name:~type-c}@media (prefers-reduced-motion:reduce){.ot-sp-el i{animation:none}}";
pub const DOTTED_KEY: &str = "@keyframes ot-sp-type{0%{opacity:0}20%{opacity:1}}@keyframes ot-sp-type-b{0%{opacity:0}42%{opacity:1}}@keyframes ot-sp-type-c{0%{opacity:0}64%{opacity:1}}";

pub const SHINE: &str = ".ot-sp-shine{background:linear-gradient(100deg,currentColor 38%,color-mix(in oklab,currentColor 36%,transparent) 50%,currentColor 62%) calc(var(--sp-x)*1%) 0/260% 100% no-repeat;-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;padding-block:.12em;margin-block:-.12em;animation:~shine 2.2s cubic-bezier(.4,0,.5,1) infinite}\
@media (prefers-reduced-motion:reduce){.ot-sp-shine{animation:none;-webkit-text-fill-color:currentColor;background:none}}@media print{.ot-sp-shine{-webkit-text-fill-color:currentColor;background:none}}@media (forced-colors:active){.ot-sp-shine{-webkit-text-fill-color:CanvasText;background:none}}";
pub const SHINE_KEY: &str = "@property --sp-x{syntax:\"<number>\";inherits:false;initial-value:50}@keyframes ot-sp-shine{0%{--sp-x:100}78%,to{--sp-x:0}}";

pub const SECONDS: &str = ".ot-sp-sec{counter-reset:ot-m var(--sp-cm) ot-s var(--sp-cs);font-variant-numeric:tabular-nums;animation:~secs 60s steps(60) var(--sp-from,0s) infinite,~mins 3600s steps(60) var(--sp-from,0s) infinite}.ot-sp-sec::before{content:counter(ot-m) \":\" counter(ot-s,decimal-leading-zero)}";
pub const SECONDS_KEY: &str = "@property --sp-cs{syntax:\"<integer>\";inherits:true;initial-value:0}@property --sp-cm{syntax:\"<integer>\";inherits:true;initial-value:0}@keyframes ot-sp-secs{to{--sp-cs:60}}@keyframes ot-sp-mins{to{--sp-cm:60}}";

pub const TURNS: &str = ".ot-sp-turns{display:inline-grid;overflow:hidden}.ot-sp-turns>*{grid-area:1/1;opacity:0;white-space:nowrap}.ot-sp-turns>:first-child{opacity:1}MOVE{.ot-sp-turns>:first-child{opacity:0}.ot-sp-turns>*{animation:var(--sp-turn) calc(var(--sp-each,2.2s)*var(--sp-all)) infinite both;animation-delay:calc(var(--sp-each,2.2s)*var(--sp-at))}}";

pub fn turns(count: usize) -> String {
    let share = 100.0 / count as f64;
    let step = |part: f64| super::pace::paint::short(share * part);
    let nth: String = (0..count).map(|at| format!(".ot-sp-turns[data-sp-n=\"{count}\"]>:nth-child({}){{--sp-at:{at}}}", at + 1)).collect();
    format!(
        ".ot-sp-turns[data-sp-n=\"{count}\"]>*{{--sp-turn:ot-sp-turn-{count};--sp-all:{count}}}{nth}@keyframes ot-sp-turn-{count}{{0%{{opacity:0;transform:translateY(.7em)}}{}%{{opacity:1;transform:none;animation-timing-function:linear}}{}%{{opacity:1;transform:none}}{}%,to{{opacity:0;transform:translateY(-.7em)}}}}",
        step(0.16),
        step(0.9),
        step(1.04)
    )
}

pub const INDEX: [&str; 11] = ["[--i:0]", "[--i:1]", "[--i:2]", "[--i:3]", "[--i:4]", "[--i:5]", "[--i:6]", "[--i:7]", "[--i:8]", "[--i:9]", "[--i:10]"];

pub const SKINS: [(&str, &str); 9] = [
    ("neon", ".ot-sp-skin[data-sp-skin=neon] .ot-sp-a,.ot-sp-a[data-sp-skin=neon]{filter:drop-shadow(0 0 .035em currentColor) drop-shadow(0 0 .16em currentColor)}.ot-sp-a[data-sp-skin=neon]{--sp-f:color-mix(in srgb,currentColor 26%,transparent)}"),
    ("aurora", ".ot-sp-a[data-sp-skin=aurora]{--sp-mix:transparent 2%,#10b981 30%,#06b6d4 55%,#8b5cf6 80%,#d946ef;--sp-tip:#d946ef}.ot-sp-a[data-sp-skin=aurora]::before{content:\"\";position:absolute;inset:-.02em;border-radius:50%;background:conic-gradient(#10b981,#06b6d4,#8b5cf6,#d946ef,#10b981);mask:radial-gradient(closest-side,#0000 54%,#000 78%);filter:blur(.13em);opacity:.5}"),
    ("holo", ".ot-sp-a[data-sp-skin=holo]{--sp-mix:#a855f7,#3b82f6,#0891b2,#0d9488,#ca8a04,#db2777,#a855f7;--sp-tip:transparent}.ot-sp-a[data-sp-skin=holo]::after{content:\"\";position:absolute;inset:0;border-radius:50%;background:conic-gradient(transparent 6%,rgb(255 255 255/.85) 14%,transparent 22% 52%,rgb(255 255 255/.6) 62%,transparent 72%);mask:radial-gradient(farthest-side,#0000 calc(100% - var(--sp-b) - .5px),#000 calc(100% - var(--sp-b)))}"),
    ("clay", ".ot-sp-skin[data-sp-skin=clay]{border-radius:42%;background:color-mix(in srgb,color-mix(in oklab,currentColor 24%,#1c1917) var(--mt-n,0%),color-mix(in oklab,currentColor 16%,#fff));box-shadow:0 .14em .3em -.08em color-mix(in srgb,currentColor 45%,transparent),inset 0 -.09em .13em color-mix(in srgb,currentColor 24%,transparent),inset 0 .06em .08em color-mix(in srgb,rgb(255 255 255/.2) var(--mt-n,0%),rgb(255 255 255/.9))}"),
    ("crystal", ".ot-sp-skin[data-sp-skin=crystal]{border-radius:32%;--sp-hi:color-mix(in srgb,rgb(255 255 255/.22) var(--mt-n,0%),rgb(255 255 255/.72));background:linear-gradient(140deg,var(--sp-hi),color-mix(in srgb,currentColor 14%,transparent) 46%,color-mix(in srgb,currentColor 24%,transparent));box-shadow:inset 0 0 0 1px var(--sp-hi),inset .05em .05em .02em var(--sp-hi),0 0 0 .5px color-mix(in srgb,currentColor 24%,transparent),0 .1em .32em -.1em color-mix(in srgb,currentColor 50%,transparent);backdrop-filter:blur(8px)}"),
    ("terminal", ".ot-sp-skin[data-sp-skin=terminal]{border-radius:.22em;background:#0b0f0c;color:#4ade80;box-shadow:inset 0 0 0 1px rgb(74 222 128/.26),inset 0 0 .4em rgb(74 222 128/.14)}"),
    ("paper", ".ot-sp-skin[data-sp-skin=paper]{border-radius:50%;background:#fdfaf2;color:#44403c;box-shadow:0 1px 1px rgb(28 25 23/.14),0 .1em .22em -.06em rgb(28 25 23/.3),inset 0 0 0 1px rgb(28 25 23/.06)}"),
    ("glass", ".ot-sp-skin[data-sp-skin=glass]{border-radius:32%;background:rgb(255 255 255/.16);box-shadow:inset 0 0 0 1px rgb(255 255 255/.3),inset 0 1px 0 rgb(255 255 255/.4),0 .1em .3em -.1em rgb(0 0 0/.3);backdrop-filter:blur(12px) saturate(1.5)}"),
    ("metal", ".ot-sp-skin[data-sp-skin=metal]{border-radius:50%;color:#1c1917;background:conic-gradient(from 20deg,#d6d3d1,#fafaf9 12%,#a8a29e 25%,#e7e5e4 38%,#fafaf9 50%,#a8a29e 63%,#e7e5e4 76%,#fafaf9 88%,#d6d3d1);box-shadow:0 .08em .2em -.05em rgb(0 0 0/.45),inset 0 0 0 1px rgb(255 255 255/.55),inset 0 0 0 .05em rgb(68 64 60/.16)}"),
];

pub const PLATE: &str = ".ot-sp-skin{display:inline-grid;place-items:center;flex:none;padding:.42em}";

#[derive(Default)]
pub struct Sheet {
    outside: String,
    inside: String,
    raw: Vec<&'static str>,
}

impl Sheet {
    pub fn add(&mut self, css: &'static str) {
        if !self.raw.contains(&css) {
            self.raw.push(css);
            self.inside.push_str(css);
        }
    }

    pub fn key(&mut self, css: &'static str) {
        if !self.raw.contains(&css) {
            self.raw.push(css);
            self.outside.push_str(css);
        }
    }

    pub fn own(&mut self, css: impl AsRef<str>) {
        self.inside.push_str(css.as_ref());
    }

    pub fn empty(&self) -> bool {
        self.inside.is_empty() && self.outside.is_empty()
    }

    pub fn text(self) -> String {
        let mut keys = self.outside;
        for (name, body) in KEYS {
            let mark = format!("~{name}");
            let used = self.inside.match_indices(&mark).any(|(at, _)| !self.inside[at + mark.len()..].starts_with(|next: char| next.is_ascii_alphanumeric() || next == '-'));
            if used {
                keys.push_str(&format!("@keyframes ot-sp-{name}{{{body}}}"));
            }
        }
        format!("{keys}@layer components{{{}}}", self.inside).replace("MOVE{", &format!("{MOVE}{{")).replace("EXPO", EXPO).replace('~', "ot-sp-")
    }
}
