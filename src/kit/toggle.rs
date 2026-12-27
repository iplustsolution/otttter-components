use crate::kit::button::{classes, Bit, Btn};
use crate::kit::form::Visuals;
use crate::kit::{cx, fx};
use crate::{Color, Look, Num, Radius, Strs, Tone, Variant, Visual};

pub const ON: &str = "[data-on=true]";
const LAYER: &str = ":where(.ot-t){position:absolute;inset:0;border-radius:inherit;pointer-events:none;z-index:-1}";
const CALM: &str = "@media(prefers-reduced-motion:reduce){[data-toggle],[data-toggle] *{transition:none!important}}";
const STYLES: [(&str, &str); 14] = [
    ("tick", ".ot-tog-tick{display:inline-flex;order:-1;width:0;margin-inline-end:-.5rem;opacity:0;scale:.4;transition:width .3s,margin .3s,opacity .2s,scale .35s cubic-bezier(.34,1.56,.64,1)}.ot-tog-tick svg{width:1.15em!important;height:1.15em!important}.ot-tog-tick svg *{stroke-dasharray:26;stroke-dashoffset:26;transition:stroke-dashoffset .35s .12s}$on>.ot-tog-tick{width:1.15em;margin-inline-end:0;opacity:1;scale:1}$on>.ot-tog-tick svg *{stroke-dashoffset:0}"),
    ("sweep", "$s>.ot-tint{clip-path:circle(0% at calc(var(--ot-x,50)*1%) calc(var(--ot-y,50)*1%));transition:clip-path .55s cubic-bezier(.3,.9,.3,1)}$on>.ot-tint{clip-path:circle(150% at calc(var(--ot-x,50)*1%) calc(var(--ot-y,50)*1%))}"),
    ("rise", "$s>.ot-tint{clip-path:ellipse(120% 0% at 50% 100%);transition:clip-path .6s cubic-bezier(.3,.9,.3,1)}$on>.ot-tint{clip-path:ellipse(120% 135% at 50% 100%)}"),
    ("wipe", "$s>.ot-tint{clip-path:inset(0 100% 0 0 round var(--ot-r,.5rem));transition:clip-path .45s cubic-bezier(.4,0,.2,1)}$on>.ot-tint{clip-path:inset(0 0 0 0)}"),
    ("trace", "@property --ot-arc{syntax:\"<angle>\";inherits:false;initial-value:0deg}.ot-trace{inset:-2px;padding:2px;z-index:0;background:conic-gradient(currentColor var(--ot-arc),transparent 0);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);transition:--ot-arc .7s cubic-bezier(.4,0,.2,1)}$on>.ot-trace{--ot-arc:360deg}"),
    ("halo", "@keyframes ot-t-halo{to{opacity:.45}}.ot-halo{opacity:0;box-shadow:0 0 1.6em .1em color-mix(in oklab,currentColor 65%,transparent);transition:opacity .4s}$on>.ot-halo{opacity:1}@media(prefers-reduced-motion:no-preference){$on>.ot-halo{animation:ot-t-halo 1.8s ease-in-out .4s infinite alternate}}"),
    ("party", "@keyframes ot-t-party{from{opacity:1;scale:.2}60%{opacity:1}to{opacity:0;scale:1.7}}.ot-party{inset:50% auto auto 50%;width:5px;height:5px;border-radius:50%;opacity:0;z-index:1;box-shadow:0 -44px #f97316,26px -36px #eab308,42px -13px #22c55e,42px 13px #06b6d4,26px 36px #3b82f6,0 44px #8b5cf6,-26px 36px #d946ef,-42px 13px #f43f5e,-42px -13px #f97316,-26px -36px #14b8a6}@media(prefers-reduced-motion:no-preference){$on>.ot-party{animation:ot-t-party .8s cubic-bezier(.1,.8,.3,1)}}"),
    ("led", ".ot-led{inset:.4em .4em auto auto;width:.4em;height:.4em;border-radius:50%;background:#a8a29e;z-index:1;transition:background .25s,box-shadow .25s}$on>.ot-led{background:currentColor;box-shadow:0 0 .7em .1em currentColor}"),
    ("line", ".ot-line{inset:auto 22% .22em;height:2px;border-radius:9px;background:currentColor;scale:0 1;z-index:1;transition:scale .4s cubic-bezier(.34,1.56,.64,1)}$on>.ot-line{scale:1 1}"),
    ("keycap", "$s{box-shadow:0 .28em 0 color-mix(in oklab,currentColor 38%,transparent),inset 0 0 0 1px color-mix(in oklab,currentColor 24%,transparent)}$on{translate:0 .22em;box-shadow:0 .06em 0 color-mix(in oklab,currentColor 38%,transparent),inset 0 .12em .3em rgb(0 0 0/.25)}"),
    ("switch", ".ot-switch{position:relative;flex:none;order:9;margin-inline-start:auto;width:2em;height:1.15em;border-radius:9em;background:rgb(120 113 108/.5);transition:background .25s}.ot-switch::after{content:\"\";position:absolute;inset:.15em auto .15em .15em;aspect-ratio:1;border-radius:9em;background:#fff;box-shadow:0 1px 2px rgb(0 0 0/.35);transition:translate .35s cubic-bezier(.34,1.56,.64,1)}$on>.ot-switch{background:currentColor}$on>.ot-switch.ot-lit{background:rgb(120 113 108/.6)}$on>.ot-switch::after{translate:.85em 0}"),
    ("card", ".ot-check{display:grid;flex:none;place-items:center;order:9;margin-inline-start:auto;width:1.5em;height:1.5em;border-radius:50%;border:2px solid rgb(120 113 108/.45);transition:border-color .25s,background .25s}.ot-check svg{width:.95em!important;height:.95em!important;scale:0;transition:scale .35s cubic-bezier(.34,1.56,.64,1)}$on>.ot-check{border-color:currentColor;background:color-mix(in oklab,currentColor 16%,transparent)}$on>.ot-check svg{scale:1}"),
    ("bubble", ".ot-said{position:absolute;bottom:calc(100% + .5rem);left:50%;z-index:50;translate:-50% .5rem;scale:.8;opacity:0;pointer-events:none;white-space:nowrap;border-radius:.5rem;padding:.25rem .6rem;background:#1c1917;color:#fff;font:600 .75rem/1.25rem ui-sans-serif,system-ui,sans-serif;box-shadow:0 8px 20px -8px rgb(0 0 0/.5),0 0 0 1px rgb(255 255 255/.14);transition:translate .35s cubic-bezier(.34,1.56,.64,1),scale .35s cubic-bezier(.34,1.56,.64,1),opacity .2s}$on>.ot-said{translate:-50% 0;scale:1;opacity:1}"),
    ("fuse", "@keyframes ot-t-fuse{from{scale:1 1}to{scale:0 1}}.ot-fuse{inset:auto 12% 3px;height:2px;border-radius:9px;background:currentColor;transform-origin:left;scale:0 1;z-index:1}$on>.ot-fuse{animation:ot-t-fuse var(--ot-for) linear forwards}"),
];
const TURNS: [(&str, &str, &str); 6] = [
    ("pop", ".45s cubic-bezier(.34,1.56,.64,1)", "40%{scale:1.16}70%{scale:.96}"),
    ("jump", ".55s ease", "35%{translate:0 -32%}60%{translate:0 0;scale:1.06 .92}80%{translate:0 -8%}"),
    ("flip", ".6s cubic-bezier(.3,.9,.3,1)", "from{transform:perspective(16em) rotateX(-180deg)}to{transform:perspective(16em) rotateX(0)}"),
    ("wobble", ".6s ease", "20%{rotate:-6deg}40%{rotate:5deg}60%{rotate:-3deg}80%{rotate:2deg}"),
    ("spin", ".6s cubic-bezier(.4,0,.2,1)", "from{rotate:-360deg}"),
    ("tada", ".8s ease", "15%{scale:.92;rotate:-4deg}35%,55%,75%{scale:1.1;rotate:4deg}45%,65%{scale:1.1;rotate:-4deg}"),
];
const DUO: &str = ".ot-duo{display:inline-grid;justify-items:center;overflow:hidden;font-variant-numeric:tabular-nums}.ot-duo>*{grid-area:1/1;transition:translate .4s cubic-bezier(.3,.9,.3,1),opacity .25s}.ot-duo>:last-child{translate:0 110%;opacity:0}[data-on=true] .ot-duo>:first-child{translate:0 -110%;opacity:0}[data-on=true] .ot-duo>:last-child{translate:0 0;opacity:1}";
const CARD: &str = "h-auto w-full justify-start gap-3 whitespace-normal rounded-2xl p-4 text-left";

pub(crate) fn button_with(look: &Look, variant: Variant, square: bool, extra: &[&str]) -> String {
    let mut plain = look.clone();
    plain.class = None;
    plain.variant = Some(look.variant_or(variant));
    let mut parts = vec![classes(&plain, square, false)];
    parts.extend(extra.iter().map(|part| part.to_string()));
    look.finish(&cx(&parts.iter().map(String::as_str).collect::<Vec<_>>()))
}

fn when_on(classes: &str) -> String {
    let named: Vec<String> = classes
        .split_whitespace()
        .map(|class| match class.strip_prefix("dark:") {
            Some(rest) => format!("dark:data-[on=true]:{rest}"),
            None => format!("data-[on=true]:{class}"),
        })
        .collect();
    named.join(" ")
}

fn words_only(classes: &str) -> String {
    let kept: Vec<&str> = classes.split_whitespace().filter(|class| class.rsplit(':').next().is_some_and(|last| last.starts_with("text-"))).collect();
    kept.join(" ")
}

pub fn tinted(look: &Look) -> bool {
    ["sweep", "rise", "wipe"].iter().any(|word| look.has(word))
}

pub fn marks(look: &Look) -> Vec<&'static str> {
    STYLES.iter().map(|(name, _)| *name).filter(|name| look.has(name)).collect()
}

pub fn sheet(names: &[&str], when: &str) -> String {
    if names.is_empty() {
        return String::new();
    }
    let mut all = String::from(LAYER);
    for (name, style) in STYLES.iter().filter(|(name, _)| names.contains(name)) {
        let own = format!("[data-toggle~={name}]");
        all.push_str(&style.replace("$on", &format!("{own}{when}")).replace("$s", &own));
    }
    all.push_str(CALM);
    all
}

pub fn turn(name: Option<&str>, when: &str) -> Option<(&'static str, String)> {
    let (name, pace, frames) = TURNS.iter().find(|(known, ..)| Some(*known) == name)?;
    Some((name, format!("@keyframes ot-turn-{name}{{{frames}}}@media(prefers-reduced-motion:no-preference){{[data-turn={name}]{when}{{animation:ot-turn-{name} {pace}}}}}")))
}

pub fn layers(names: &[&str], tone: &Tone, tint: &str, lit: bool) -> Vec<Bit> {
    let own = if lit { "ot-lit" } else { tone.text };
    let mut bits = Vec::new();
    if names.iter().any(|name| matches!(*name, "sweep" | "rise" | "wipe")) {
        bits.push(Bit::hidden(cx(&["ot-t ot-tint", tint])));
    }
    for name in names {
        bits.push(match *name {
            "tick" => Bit { visual: Some(crate::icons::check().into()), ..Bit::hidden("ot-tog-tick") },
            "trace" => Bit::hidden(cx(&["ot-t ot-trace", tone.text])),
            "halo" => Bit::hidden(cx(&["ot-t ot-halo", tone.text])),
            "party" => Bit::hidden("ot-t ot-party"),
            "led" => Bit::hidden(cx(&["ot-t ot-led", own])),
            "line" => Bit::hidden(cx(&["ot-t ot-line", own])),
            "switch" => Bit::hidden(cx(&["ot-switch", own])),
            "card" => Bit { visual: Some(crate::icons::check().into()), ..Bit::hidden(cx(&["ot-check", own])) },
            _ => continue,
        });
    }
    bits
}

pub fn short(count: f64) -> String {
    let (size, unit) = if count >= 999_950.0 {
        (count / 1_000_000.0, "M")
    } else if count >= 1_000.0 {
        (count / 1_000.0, "K")
    } else {
        return format!("{count:.0}");
    };
    format!("{}{unit}", format!("{size:.1}").trim_end_matches(".0"))
}

props! {
    ToggleBtn [
        "full", "disabled", "square_icon", "loading", "wrap", "stacked", "start", "expand", "caps", "lift", "shine", "touch", "dot", "phone_full",
        "ripple", "spotlight", "tilt", "magnetic", "beam", "aurora", "pulse", "shimmer", "neon", "burst", "roll", "liquid", "sparkle", "jelly", "glitch", "appear", "fill", "always",
        "tick", "sweep", "rise", "wipe", "trace", "halo", "party", "led", "line", "keycap", "switch", "card",
        "haptic", "sound", "online", "no_double",
    ] {
        icon: Visual,
        on_icon: Visual,
        on: bool,
        label: String,
        title: String,
        disabled: bool,
        text_class: String,
        on_text: String,
        count: Num,
        sub: String,
        picture: String,
        badge: Num,
        tip: String,
        on_tip: String,
        keys: String,
        motion: String,
        on_motion: String,
        loading: bool,
        busy: String,
        hotkey: String,
        hold: Num,
        confirm: String,
        cooldown: Num,
        remember: String,
        off_after: Num,
        name: String,
        value: String,
    }
}

impl<N> ToggleBtn<N> {
    fn variant(&self) -> Variant {
        self.look.variant_or(if self.look.has("card") { Variant::Outline } else { Variant::Ghost })
    }

    fn lit(&self) -> bool {
        tinted(&self.look) || !matches!(self.variant(), Variant::Outline | Variant::Dashed | Variant::Ghost | Variant::Link | Variant::Glass)
    }

    pub fn tint(&self) -> String {
        match self.variant() {
            Variant::Gradient | Variant::Glow | Variant::Raised | Variant::Shadow => self.variant().paint(self.look.tone()),
            _ => self.look.tone().solid.into(),
        }
    }

    fn paints(&self) -> (Variant, String) {
        let tone = self.look.tone();
        let variant = self.variant();
        let (base, on) = match variant {
            Variant::Outline | Variant::Dashed => (variant, format!("{} {}", tone.on_soft, tone.on_line)),
            Variant::Soft => (Variant::Soft, tone.on_solid.to_string()),
            Variant::Ghost | Variant::Link => (Variant::Ghost, tone.on_soft.to_string()),
            Variant::Solid => (Variant::Ghost, tone.on_solid.to_string()),
            _ => (Variant::Ghost, when_on(&variant.paint(tone))),
        };
        if tinted(&self.look) || self.look.has("slid") {
            (base, words_only(&when_on(&self.tint())))
        } else {
            (base, cx(&[&on, "data-[on=true]:shadow-inner"]))
        }
    }

    fn square(&self) -> bool {
        self.look.has("square_icon") || self.kids.is_empty() && self.count.is_none() && self.on_text.is_none()
    }

    pub fn class(&self) -> String {
        let (base, on) = self.paints();
        let mut plain = self.look.clone();
        plain.color = Some(Color::Default);
        plain.variant = Some(base);
        button_with(&plain, base, self.square(), &[&on, if self.look.has("card") { CARD } else { "" }])
    }

    pub fn off(&self) -> bool {
        self.disabled == Some(true) || self.look.has("disabled")
    }

    pub fn text_classes(&self) -> String {
        crate::tw("truncate", self.text_class.as_deref())
    }

    pub fn fuse(&self) -> u32 {
        self.off_after.map_or(0, |seconds| (seconds.get().max(0.0) * 1000.0) as u32)
    }

    fn names(&self) -> Vec<&'static str> {
        let mut names = marks(&self.look);
        if self.fuse() > 0 {
            names.push("fuse");
        }
        names
    }

    pub fn marks(&self) -> Option<String> {
        let names = self.names();
        (!names.is_empty()).then(|| names.join(" "))
    }

    pub fn turns(&self) -> Option<&'static str> {
        turn(self.on_motion.as_deref(), ON).map(|(name, _)| name)
    }

    pub fn sheet(&self) -> Option<String> {
        let duo = if self.on_text.is_some() || self.count.is_some() { DUO } else { "" };
        let all = sheet(&self.names(), ON) + &turn(self.on_motion.as_deref(), ON).map(|(_, css)| css).unwrap_or_default() + duo;
        (!all.is_empty()).then_some(all)
    }

    pub fn layers(&self) -> Vec<Bit> {
        let mut bits = layers(&self.names(), self.look.tone(), &self.tint(), self.lit());
        if self.fuse() > 0 {
            bits.push(Bit::hidden(format!("ot-t ot-fuse [--ot-for:{}ms]", self.fuse())));
        }
        bits
    }

    pub fn counts(&self) -> Option<(String, String)> {
        self.count.map(|count| (short(count.get()), short(count.get() + 1.0)))
    }

    pub fn button(&mut self, on: bool) -> Btn<N> {
        let (base, paint) = self.paints();
        let mut look = self.look.clone();
        let extra = cx(&[&paint, if look.has("card") { CARD } else { "" }]);
        look.class = Some(crate::tw(&extra, self.look.class.as_deref()));
        look.id = self.look.id.take();
        look.color = Some(Color::Default);
        look.variant = Some(base);
        look.words.retain(|word| Btn::<N>::WORDS.contains(word));
        look.words.push("toggled");
        if self.square() {
            look.words.push("square_icon");
        }
        Btn {
            look,
            kids: std::mem::take(&mut self.kids),
            icon: self.icon.take(),
            swap: self.on_icon.take(),
            pressed: Some(on),
            label: self.label.take(),
            title: self.title.take(),
            disabled: self.disabled.take(),
            loading: self.loading.take(),
            busy: self.busy.take(),
            text_class: self.text_class.take(),
            sub: self.sub.take(),
            picture: self.picture.take(),
            badge: self.badge.take(),
            tip: self.on_tip.take().filter(|_| on).or_else(|| self.tip.take()),
            keys: self.keys.take(),
            motion: self.motion.take(),
            hotkey: self.hotkey.take(),
            hold: self.hold.take(),
            confirm: self.confirm.take(),
            cooldown: self.cooldown.take(),
            ..Btn::default()
        }
    }
}

#[macro_export]
macro_rules! toggle {
    (@view $p:ident $a:tt [$b:expr] $o:tt) => {{
        let __on = $b;
        $crate::__weigh!($o plain __toggle $p __on $a)
    }};
    (@view $p:ident $a:tt [] $o:tt) => {{
        let __on = state($p.on.unwrap_or(false));
        $crate::__weigh!($o plain __toggle $p __on $a)
    }};
    ($($t:tt)*) => { $crate::__go!(@start toggle ToggleBtn; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __weigh {
    ([$($o:tt)*] smart $next:ident $($pass:tt)*) => { $crate::$next!(@smart $($pass)*) };
    ([] $how:ident $next:ident $($pass:tt)*) => { $crate::$next!(@$how $($pass)*) };
    ([hotkey $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([] smart $($n)*) };
    ([hold $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([] smart $($n)*) };
    ([confirm $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([] smart $($n)*) };
    ([cooldown $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([] smart $($n)*) };
    ([haptic $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([] smart $($n)*) };
    ([sound $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([] smart $($n)*) };
    ([online $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([] smart $($n)*) };
    ([no_double $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([] smart $($n)*) };
    ([on_icon $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([on_text $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([on_tip $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([on_motion $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([count $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([sub $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([picture $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([badge $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([tip $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([keys $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([motion $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([loading $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([remember $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([off_after $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([name $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([link $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([bubble $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([stacked $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([expand $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([dot $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([ripple $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([spotlight $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([tilt $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([magnetic $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([beam $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([aurora $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([pulse $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([shimmer $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([neon $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([burst $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([roll $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([liquid $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([sparkle $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([jelly $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([glitch $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([appear $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([fill $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([tick $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([sweep $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([rise $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([wipe $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([trace $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([halo $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([party $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([led $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([line $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([keycap $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([switch $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([card $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] rich $($n)*) };
    ([$light:tt $($o:tt)*] $how:ident $($n:tt)*) => { $crate::__weigh!([$($o)*] $how $($n)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bits {
    ($bits:expr) => {
        $bits.into_iter().map(|__bit: $crate::kit::button::Bit| span![class: __bit.class, aria-hidden: "true", __bit.visual.map(|__visual| $crate::__vis!(__visual)), __bit.text]).collect::<::std::vec::Vec<Node>>()
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toggle {
    (@plain $p:ident $on:ident [$($a:tt)*]) => {{
        let __class = $p.class();
        let __pressed: bool = $on.get();
        let __text: ::core::option::Option<Node> = (!$p.kids.is_empty()).then(|| span![class: $p.text_classes(), ::std::mem::take(&mut $p.kids)]);
        $crate::__arm!(button![
            class: __class, "type": "button", aria-pressed: __pressed.to_string(), data-on: __pressed.to_string(),
            disabled: $p.off(), aria-label: $p.label.take(), "title": $p.title.take(), id: $p.look.id.take(),
            onclick: move |_| $on.flip(),
            $crate::__icon!($p.icon.take(), "inline-flex"),
            __text,
        ]; $($a)*)
    }};
    (@rich $p:ident $on:ident $a:tt) => { $crate::__toggle!(@full $p $on $a rich) };
    (@smart $p:ident $on:ident $a:tt) => { $crate::__toggle!(@full $p $on $a smart) };
    (@draw rich $q:ident $on:ident [$($own:tt)*] [$($a:tt)*]) => {
        $crate::__arm!($crate::__btn!($q false [$($own)* onclick: move |_| $on.flip(),] $crate::kit::press::Step::Idle); $($a)*)
    };
    (@draw smart $q:ident $on:ident [$($own:tt)*] [$($a:tt)*]) => {{
        $q.look.words.push("eager");
        $crate::__press!($q false [$($own)* $($a)*] [$on])
    }};
    (@full $p:ident $on:ident $a:tt $how:ident) => {{
        let __now: bool = $on.get();
        if let ::core::option::Option::Some(__name) = $p.remember.take() {
            let __read = keep(false);
            effect(__now, move || {
                if __read.get() {
                    return storage::local::set(&__name, if __now { "on" } else { "off" });
                }
                __read.set(true);
                if let ::core::option::Option::Some(__kept) = storage::local::get(&__name).map(|__kept| __kept == "on") {
                    if __kept != $on.get() {
                        $on.set(__kept);
                    }
                }
            });
        }
        let __fuse = $p.fuse();
        if __fuse > 0 {
            effect_with_cleanup(__now, move || {
                let __burning = __now.then(|| timer::after(__fuse, move || $on.set(false)));
                move || {
                    if let ::core::option::Option::Some(__burning) = __burning {
                        __burning.stop();
                    }
                }
            });
        }
        let __value = $p.value.take().unwrap_or_else(|| "on".into());
        let __sent = $p.name.take().filter(|_| __now).map(|__name| input!["type": "hidden", name: __name, value: __value, disabled: $p.off()]);
        let (__layers, __css) = ($p.layers(), $p.sheet());
        let (__marks, __turns) = ($p.marks(), $p.turns());
        if let ::core::option::Option::Some(__other) = $p.on_text.take() {
            let __kids = ::std::mem::take(&mut $p.kids);
            $p.kids.push(span![class: "sr-only", __kids.clone()]);
            $p.kids.push(span![class: "ot-duo", aria-hidden: "true", span![__kids], span![__other]]);
        }
        if let ::core::option::Option::Some((__off, __up)) = $p.counts() {
            if !$p.kids.is_empty() {
                $p.kids.push(Node::from(" "));
            }
            $p.kids.push(span![class: "sr-only", if __now { __up.clone() } else { __off.clone() }]);
            $p.kids.push(span![class: "ot-duo", aria-hidden: "true", span![__off], span![__up]]);
        }
        let mut __q = $p.button(__now);
        let mut __node: Node = $crate::__toggle!(@draw $how __q $on [data-on: __now.to_string(), data-toggle: __marks, data-turn: __turns,] $a);
        if let Node::Element { children: __inside, .. } = &mut __node {
            __inside.extend(__css.map(|__css| tag!("style", __css)));
            __inside.extend($crate::__bits!(__layers));
        }
        match __sent {
            ::core::option::Option::Some(__sent) => Node::Fragment(::std::vec![__node, __sent]),
            ::core::option::Option::None => __node,
        }
    }};
}

const FRAME: &str = "inline-flex max-w-full flex-wrap items-center gap-1 rounded-xl border border-stone-900/10 p-1 dark:border-white/10";
const BARE: &str = "gap-2 rounded-none border-0 p-0";
const TRAY: &str = "border-transparent bg-stone-900/[0.06] dark:border-transparent dark:bg-white/[0.08]";
const GLASS: &str = "border-white/50 bg-white/45 shadow-[inset_0_1px_0_rgba(255,255,255,0.7),0_12px_32px_-12px_rgba(0,0,0,0.35)] backdrop-blur-xl backdrop-saturate-150 dark:border-white/15 dark:bg-white/[0.07]";
const FLOATING: &str = "border-transparent bg-white shadow-2xl ring-1 ring-stone-900/10 dark:border-transparent dark:bg-stone-900 dark:ring-white/10";
const COUNTER: &str = "ot-bump px-2 text-xs font-semibold tabular-nums text-stone-600 dark:text-stone-300";
const CLEAR: &str = "ot-clear grid size-8 shrink-0 cursor-pointer place-items-center rounded-full text-stone-600 transition-all duration-300 hover:bg-stone-900/[0.07] hover:text-stone-950 focus-visible:outline-2 dark:text-stone-300 dark:hover:bg-white/10 dark:hover:text-white [&_svg]:size-4";
const GROUPS: [(&str, &str); 4] = [
    ("merge", "[data-group~=merge]{column-gap:0}[data-group~=merge]>button{transition:border-radius .3s,color .2s,background-color .25s,scale .2s}[data-group~=merge]>[data-on=true]:has(+[data-on=true]){border-start-end-radius:0;border-end-end-radius:0}[data-group~=merge]>[data-on=true]+[data-on=true]{border-start-start-radius:0;border-end-start-radius:0}"),
    ("joined", "[data-group~=joined]>button+button{border-inline-start:1px solid color-mix(in oklab,currentColor 18%,transparent)}"),
    ("clear", "[data-group~=clear]>.ot-clear:disabled{opacity:0;scale:.4;rotate:-90deg}"),
    ("limit", "@keyframes ot-no-even{20%,60%{translate:-5px 0}40%,80%{translate:5px 0}}@keyframes ot-no-odd{20%,60%{translate:-5px 0}40%,80%{translate:5px 0}}[data-group~=full]>[data-on=false]{opacity:.5}@media(prefers-reduced-motion:no-preference){[data-no=even]{animation:ot-no-even .4s}[data-no=odd]{animation:ot-no-odd .4s}}"),
];
const SLID: &str = "[data-group~=slid]:not(:has(>[aria-pressed=true]))>:is(.ot-slide,.ot-near){opacity:0!important}";

props! {
    Toggles [
        "disabled", "icon_only", "one", "glide", "merge", "joined", "bare", "tray", "glass", "floating", "chips", "vertical", "full",
        "clear", "counter", "paint", "haptic", "sound", "dim", "dock", "grow", "appear", "scroll", "phone_stack",
        "tick", "sweep", "rise", "wipe", "trace", "halo", "party", "led", "line", "keycap", "switch", "card",
    ] {
        label: String,
        options: Strs,
        icons: Visuals,
        value: Strs,
        name: String,
        button_class: String,
        subs: Strs,
        badges: Strs,
        tips: Strs,
        off: Strs,
        min: Num,
        max: Num,
        columns: Num,
        gap: Num,
        all: String,
        keys: String,
        remember: String,
        motion: String,
        on_motion: String,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub one: bool,
    pub min: usize,
    pub max: usize,
}

impl Rule {
    pub fn press(&self, options: &Strs, now: &[String], option: &str) -> Result<Vec<String>, String> {
        let on = now.iter().any(|have| have == option);
        if on && now.len() <= self.min {
            return if self.one { Ok(now.to_vec()) } else { Err(format!("Keep at least {}", self.min)) };
        }
        if !on && self.one {
            return Ok(vec![option.to_string()]);
        }
        if !on && now.len() >= self.max {
            return Err(format!("You can pick up to {}", self.max));
        }
        Ok(pressed(options, now, option))
    }

    pub fn paint(&self, options: &Strs, now: &[String], option: &str, on: bool) -> Result<Vec<String>, String> {
        if now.iter().any(|have| have == option) == on { Ok(now.to_vec()) } else { self.press(options, now, option) }
    }

    pub fn every(&self, options: &Strs, can: &[bool], now: &[String]) -> Vec<String> {
        let open: Vec<String> = options.iter().zip(can).filter(|(have, can)| **can || now.contains(have)).map(|(have, _)| have.clone()).take(self.max).collect();
        if now.len() >= open.len() { self.none(options, can, now) } else { open }
    }

    pub fn none(&self, options: &Strs, can: &[bool], now: &[String]) -> Vec<String> {
        let locked: Vec<String> = options.iter().zip(can).filter(|(have, can)| !**can && now.contains(have)).map(|(have, _)| have.clone()).collect();
        if locked.len() >= self.min { locked } else { now.iter().take(self.min).cloned().collect() }
    }
}

pub fn pressed(options: &Strs, now: &[String], option: &str) -> Vec<String> {
    options.iter().filter(|have| (have.as_str() == option) != now.contains(have)).cloned().collect()
}

pub fn kept(options: &Strs, text: &str) -> Vec<String> {
    options.iter().filter(|have| text.split('\n').any(|line| line == have.as_str())).cloned().collect()
}

fn whole(value: Option<Num>) -> Option<usize> {
    value.map(|value| value.get().max(0.0) as usize)
}

impl<N> Toggles<N> {
    pub fn rule(&self) -> Rule {
        let max = whole(self.max).unwrap_or(usize::MAX).max(1);
        Rule { one: self.look.has("one") || self.look.has("glide") || max == 1, min: whole(self.min).unwrap_or(0), max }
    }

    pub fn class(&self) -> String {
        let look = &self.look;
        let columns = whole(self.columns).filter(|columns| *columns > 0);
        let cards = look.has("card");
        let extra = cx(&[
            if look.has("bare") || look.has("chips") || cards { BARE } else { "" },
            if look.has("tray") { TRAY } else { "" },
            if look.has("glass") { GLASS } else { "" },
            if look.has("floating") { FLOATING } else { "" },
            if look.has("joined") { "gap-0 overflow-hidden p-0 [&>button]:rounded-none" } else { "" },
            if look.has("glide") { "relative isolate" } else { "" },
            if look.has("vertical") { "flex-col items-stretch" } else { "" },
            if look.has("full") { "w-full [&>button]:flex-1" } else { "" },
            &match columns {
                Some(columns) => format!("grid grid-cols-[repeat({columns},minmax(0,1fr))]"),
                None if cards => "grid w-full grid-cols-[repeat(auto-fit,minmax(min(100%,13rem),1fr))]".into(),
                None => String::new(),
            },
            &self.gap.map(|gap| format!("gap-[{gap}px]")).unwrap_or_default(),
        ]);
        self.look.finish(&if extra.is_empty() { FRAME.to_string() } else { crate::tw(FRAME, Some(&extra)) })
    }

    fn one(&self) -> ToggleBtn<()> {
        let mut look = Look { class: None, id: None, ..self.look.clone() };
        if look.has("glide") {
            look.words.push("slid");
        }
        look.words.retain(|word| ToggleBtn::<()>::WORDS.contains(word) && *word != "full" || *word == "slid");
        if look.has("card") {
            look.words.push("tall");
        }
        if look.has("chips") || self.look.has("chips") {
            look.variant = Some(look.variant_or(Variant::Outline));
            look.radius = Some(look.radius_or(Radius::Full));
        }
        let kids = if self.look.has("icon_only") { Vec::new() } else { vec![()] };
        ToggleBtn { look, kids, on_motion: self.on_motion.clone(), ..Default::default() }
    }

    pub fn button_classes(&self) -> String {
        crate::tw(&self.one().class(), self.button_class.as_deref())
    }

    pub fn icon(&self, at: usize) -> Option<Visual> {
        self.icons.as_ref().and_then(|icons| icons.0.get(at).cloned())
    }

    pub fn note(list: &Option<Strs>, at: usize) -> Option<String> {
        list.as_ref().and_then(|list| list.get(at)).filter(|text| !text.is_empty()).map(str::to_string)
    }

    pub fn can(&self, option: &str) -> bool {
        !self.look.has("disabled") && !self.off.as_ref().is_some_and(|off| off.iter().any(|name| name == option))
    }

    pub fn layers(&self) -> Vec<Bit> {
        self.one().layers()
    }

    pub fn slide(&self) -> Option<String> {
        let radius = self.look.radius_or(Radius::Lg).class();
        self.look.has("glide").then(|| cx(&["ot-slide", &self.one().tint(), radius]))
    }

    pub fn marks(&self) -> Option<String> {
        self.one().marks()
    }

    pub fn turns(&self) -> Option<&'static str> {
        self.one().turns()
    }

    pub fn moves(&self) -> Option<&'static str> {
        fx::motion(self.motion.as_deref()?, false).map(|(name, _)| name)
    }

    pub fn bar(&self) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = ["glide", "dim", "dock", "grow", "appear", "scroll", "phone_stack"].into_iter().filter(|name| self.look.has(name)).collect();
        if self.look.has("glide") && self.look.has("vertical") {
            names.push("vertical");
        }
        names
    }

    pub fn group(&self, picked: usize) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = ["merge", "joined", "clear"].into_iter().filter(|name| self.look.has(name)).collect();
        if self.min.is_some() || self.max.is_some() {
            names.push("limit");
            if !self.rule().one && picked >= self.rule().max {
                names.push("full");
            }
        }
        if self.look.has("glide") {
            names.push("slid");
        }
        names
    }

    pub fn sheet(&self) -> Option<String> {
        let names = self.group(0);
        let mut all = self.one().sheet().unwrap_or_default();
        all.extend(fx::bar_css(&self.bar()));
        all.extend(self.motion.as_deref().and_then(|name| fx::motion(name, false)).map(|(_, css)| css));
        all.extend(GROUPS.iter().filter(|(name, _)| names.contains(name)).map(|(_, style)| *style));
        if names.contains(&"slid") {
            all.push_str(SLID);
        }
        if self.look.has("counter") {
            all.extend(fx::css(&["bump"]));
        }
        (!all.is_empty()).then_some(all)
    }

    pub fn counter_class(&self) -> &'static str {
        COUNTER
    }

    pub fn clear_class(&self) -> &'static str {
        CLEAR
    }

    pub fn aims(&self, key: &str) -> bool {
        matches!(key, "ArrowLeft" | "ArrowRight") || matches!(key, "ArrowUp" | "ArrowDown") && (self.look.has("vertical") || self.look.has("card") || self.columns.is_some())
    }
}

#[macro_export]
macro_rules! toggles {
    (@view $p:ident [$($a:tt)*] [$b:expr] [$($o:tt)*]) => {{
        let __on: State<::std::vec::Vec<::std::string::String>> = $b;
        $crate::__toggles!($p __on [$($a)*])
    }};
    (@view $p:ident [$($a:tt)*] [] [$($o:tt)*]) => {{
        let __on: State<::std::vec::Vec<::std::string::String>> = state($p.value.take().unwrap_or_default().0);
        $crate::__toggles!($p __on [$($a)*])
    }};
    ($($t:tt)*) => { $crate::__go!(@start toggles Toggles; $($t)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __toggles {
    ($p:ident $on:ident [$($a:tt)*]) => {{
        let __uid = uid();
        let __no = state((0u32, ::std::string::String::new()));
        let __brush = keep(::core::option::Option::<(::std::string::String, bool)>::None);
        let __painted = keep(false);
        let __now: ::std::vec::Vec<::std::string::String> = $on.get();
        let __options = ::std::rc::Rc::new($p.options.take().unwrap_or_default());
        let __can: ::std::rc::Rc<::std::vec::Vec<bool>> = ::std::rc::Rc::new(__options.iter().map(|__text| $p.can(__text)).collect());
        let (__rule, __bare, __off, __paints) = ($p.rule(), $p.look.has("icon_only"), $p.look.has("disabled"), $p.look.has("paint"));
        let (__haptic, __sound) = ($p.look.has("haptic"), $p.look.has("sound"));
        let __put = move |__next: ::core::result::Result<::std::vec::Vec<::std::string::String>, ::std::string::String>| match __next {
            ::core::result::Result::Ok(__next) if __next != $on.get() => {
                if __haptic {
                    vibrate::pulse(12);
                }
                if __sound {
                    audio::play(&audio::Tone { frequency: 660.0, milliseconds: 45, volume: 0.08, ..::core::default::Default::default() });
                }
                if !__no.get().1.is_empty() {
                    __no.set((__no.get().0, ::std::string::String::new()));
                }
                $on.set(__next);
            }
            ::core::result::Result::Ok(_) => {}
            ::core::result::Result::Err(__why) => __no.set((__no.get().0 + 1, __why)),
        };
        if let ::core::option::Option::Some(__first) = $p.keys.take() {
            for __at in 0..9usize {
                let (__all, __open) = (::std::rc::Rc::clone(&__options), ::std::rc::Rc::clone(&__can));
                hotkey(&::std::format!("{__first}+{}", __at + 1), move || if __open.get(__at) == ::core::option::Option::Some(&true) {
                    __put(__rule.press(&__all, &$on.get(), __all.get(__at).unwrap_or_default()));
                });
            }
        }
        if let ::core::option::Option::Some(__name) = $p.remember.take() {
            let (__read, __saved, __all) = (keep(false), __now.join("\n"), ::std::rc::Rc::clone(&__options));
            effect(__saved.clone(), move || {
                if __read.get() {
                    return storage::local::set(&__name, &__saved);
                }
                __read.set(true);
                if let ::core::option::Option::Some(__text) = storage::local::get(&__name) {
                    let __kept = $crate::kit::toggle::kept(&__all, &__text);
                    if __kept != $on.get() {
                        $on.set(__kept);
                    }
                }
            });
        }
        let (__class, __marks, __turns, __moves) = ($p.button_classes(), $p.marks(), $p.turns(), $p.moves());
        let __p = ::std::rc::Rc::new($p);
        let __buttons: ::std::vec::Vec<Node> = __options.iter().enumerate().map(|(__at, __text)| {
            let (__all, __mine) = (::std::rc::Rc::clone(&__options), __text.clone());
            let (__every, __here, __first) = (::std::rc::Rc::clone(&__options), __text.clone(), __text.clone());
            let (__open, __keys, __name) = (::std::rc::Rc::clone(&__can), ::std::rc::Rc::clone(&__p), __uid.clone());
            let __is = __now.contains(__text);
            let __pressed = __is.to_string();
            let __tip = $crate::kit::Toggles::<Node>::note(&__p.tips, __at);
            let __sub = $crate::kit::Toggles::<Node>::note(&__p.subs, __at).map(|__sub| span![class: $crate::kit::button::SUB, __sub]);
            let __badge = $crate::kit::Toggles::<Node>::note(&__p.badges, __at).map(|__badge| span![class: $crate::kit::button::BADGE, __badge]);
            let __words: ::core::option::Option<Node> = (!__bare).then(|| match __sub {
                ::core::option::Option::Some(__sub) => span![class: "flex min-w-0 flex-col items-start leading-tight", span![class: "max-w-full truncate", __text.clone()], __sub],
                ::core::option::Option::None => span![class: "truncate", __text.clone()],
            });
            button![class: __class.clone(), "type": "button", id: ::std::format!("{__uid}-{__at}"), aria-pressed: __pressed.clone(), data-on: __pressed, disabled: !__can[__at],
                aria-label: __bare.then(|| __text.clone()), "title": (__bare && __tip.is_none()).then(|| __text.clone()), aria-description: __tip.clone(),
                data-toggle: __marks.clone(), data-turn: __turns, data-motion: __moves,
                onclick: move |_| if !(__paints && __painted.get()) { __put(__rule.press(&__all, &$on.get(), &__mine)) },
                onkeydown: move |__event: ::otttter::Event| if __keys.aims(&__event.key) {
                    if let ::core::option::Option::Some(__to) = $crate::kit::bar::arrow(&__event.key, __at, &__open) {
                        page::focus(&::std::format!("{__name}-{__to}"));
                    }
                },
                onpointerdown: move |__event: ::otttter::Event| if __paints && __event.button == 0 {
                    __painted.set(false);
                    __brush.set(::core::option::Option::Some((__first.clone(), !__is)));
                },
                onpointerenter: move |__event: ::otttter::Event| if __paints && __event.buttons == 1 {
                    if let ::core::option::Option::Some((__from, __want)) = __brush.get().filter(|(__from, _)| *__from != __here || __painted.get()) {
                        __painted.set(true);
                        let __start = __rule.paint(&__every, &$on.get(), &__from, __want);
                        __put(__start.and_then(|__next| __rule.paint(&__every, &__next, &__here, __want)));
                    }
                },
                $crate::__bits!(__p.layers()),
                $crate::__icon!(__p.icon(__at), "ot-icon inline-flex"),
                __words, __badge,
                __tip.map(|__tip| span![class: $crate::kit::button::TIP, aria-hidden: "true", __tip]),
            ]
        }).collect();
        let __whole = __p.all.clone().map(|__label| {
            let (__all, __open) = (::std::rc::Rc::clone(&__options), ::std::rc::Rc::clone(&__can));
            let __is = !__now.is_empty() && __now.len() == __options.len().min(__rule.max);
            button![class: __class.clone(), "type": "button", aria-pressed: if __is { "true" } else if __now.is_empty() { "false" } else { "mixed" }, data-on: __is.to_string(), data-toggle: __marks.clone(), disabled: __off,
                onclick: move |_| __put(::core::result::Result::Ok(__rule.every(&__all, &__open, &$on.get()))), $crate::__bits!(__p.layers()), span![class: "truncate", __label]]
        });
        let __clear = __p.look.has("clear").then(|| {
            let (__all, __open) = (::std::rc::Rc::clone(&__options), ::std::rc::Rc::clone(&__can));
            button![class: __p.clear_class(), "type": "button", aria-label: "Clear", disabled: __off || __now.len() <= __rule.min,
                onclick: move |_| __put(::core::result::Result::Ok(__rule.none(&__all, &__open, &$on.get()))), markup($crate::icons::x().to_string())]
        });
        let __counter = __p.look.has("counter").then(|| {
            span![class: __p.counter_class(), data-pace: if __now.len() % 2 == 0 { "even" } else { "odd" }, ::std::format!("{}/{}", __now.len(), __options.len().min(__rule.max))]
        });
        let __slide = __p.slide().map(|__class| [tag!("i", class: "ot-near rounded-lg", aria-hidden: "true"), tag!("i", class: __class, data-slide: "solid", aria-hidden: "true")]);
        let __sent: ::std::vec::Vec<Node> = __p.name.clone().map(|__name| __now.iter().map(|__v| input!["type": "hidden", name: __name.clone(), value: __v.clone(), disabled: __off]).collect()).unwrap_or_default();
        let (__times, __why) = __no.get();
        let (__bar, __group) = (__p.bar().join(" "), __p.group(__now.len()).join(" "));
        div![class: __p.class(), role: "group", aria-label: __p.label.clone().unwrap_or_else(|| "Options".into()), id: __p.look.id.clone(),
            data-bar: (!__bar.is_empty()).then_some(__bar), data-group: (!__group.is_empty()).then_some(__group),
            data-no: (__times > 0).then_some(if __times % 2 == 0 { "even" } else { "odd" }),
            onpointerup: move |_: ::otttter::Event| if __paints {
                __brush.set(::core::option::Option::None);
                timer::after(0, move || __painted.set(false));
            },
            $($a)*
            __slide, __whole, __buttons, __counter, __clear, __sent,
            (__p.min.is_some() || __p.max.is_some()).then(|| span![class: "sr-only", role: "status", aria-live: "polite", __why]),
            __p.sheet().map(|__css| tag!("style", __css)),
        ]
    }};
}
