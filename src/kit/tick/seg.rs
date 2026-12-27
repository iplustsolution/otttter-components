use super::slide::paint;
use super::solo::{Base, Radios};
use super::{part, Act, Mind, Part};
use crate::kit::entry::Tell;
use crate::kit::form::Visuals;
use crate::{Num, Strs};

props! {
    Segment [
        "full", "disabled",
        "heading", "vertical", "fit", "icons_only", "expand", "shrink", "stack", "readonly", "required", "optional", "lock", "loading",
        "clear", "undo", "drag", "theme", "haptic", "sound",
        "glow", "neon", "aurora", "clay", "raised",
    ] {
        label: String,
        options: Strs,
        value: String,
        name: String,
        disabled: bool,
        item_class: String,
        shape: String,
        motion: String,
        every: Num,
        hint: String,
        error: String,
        label_class: String,
        hint_class: String,
        list_class: String,
        loading: bool,
        values: Strs,
        kind: String,
        only: Strs,
        icons: Visuals,
        images: Strs,
        hints: Strs,
        badges: Strs,
        details: Strs,
        dots: Strs,
        tones: Strs,
        off: Strs,
        off_why: Strs,
        keys: Strs,
        remember: String,
        missing: String,
        good: String,
        warn: String,
        lock: String,
        failed: String,
        panels: Vec<N>,
        confirm: String,
        risky: Strs,
        yes: String,
        no: String,
        change: Tell,
        retry: Tell,
        theme: String,
    }
}

const SHAPES: [&str; 7] = ["underline", "ring", "blocks", "tab", "dots", "lamp", "dock"];
const MOVES: [&str; 6] = ["slide", "jelly", "bounce", "fade", "slow", "none"];

pub struct Bar {
    pub name: Option<String>,
    shape: &'static str,
    motion: &'static str,
    every: f64,
}

fn known(all: &[&'static str], name: Option<&String>, usual: &'static str) -> &'static str {
    name.and_then(|name| all.iter().copied().find(|one| one == name)).unwrap_or(usual)
}

impl<N> Segment<N> {
    pub fn wears(&mut self) -> Option<String> {
        let motion = self.theme.take().or_else(|| self.look.has("theme").then(|| "circle".into()));
        if motion.is_some() && self.options.is_none() && self.kind.is_none() {
            self.kind = Some("theme".into());
        }
        motion
    }

    pub fn first(&mut self) -> String {
        let usual = || self.values.iter().chain(&self.options).find_map(|all| all.iter().next()).cloned();
        let usual = if self.look.has("clear") || self.look.has("required") { None } else { usual() };
        self.value.take().or(usual).unwrap_or_default()
    }
}

impl<N> Base<N> for Segment<N> {
    fn split(self) -> (Radios<N>, Option<Bar>) {
        let mut look = self.look;
        look.words.push("bar");
        let titled = look.has("heading");
        let bar = Bar {
            name: self.label.clone().filter(|_| !titled),
            shape: known(&SHAPES, self.shape.as_ref(), "tray"),
            motion: known(&MOVES, self.motion.as_ref(), "stretch"),
            every: self.every.map_or(0.0, |every| every.get().max(0.0)),
        };
        let radios = Radios {
            look,
            kids: self.kids,
            label: self.label.filter(|_| titled),
            options: self.options,
            value: self.value,
            name: self.name,
            disabled: self.disabled,
            item_class: self.item_class,
            hint: self.hint,
            error: self.error,
            label_class: self.label_class,
            hint_class: self.hint_class,
            list_class: self.list_class,
            loading: self.loading,
            values: self.values,
            kind: self.kind,
            only: self.only,
            icons: self.icons,
            images: self.images,
            hints: self.hints,
            badges: self.badges,
            details: self.details,
            dots: self.dots.map(|dots| Strs(dots.iter().map(|dot| paint(dot)).collect())),
            tones: self.tones,
            off: self.off,
            off_why: self.off_why,
            keys: self.keys,
            remember: self.remember,
            missing: self.missing,
            good: self.good,
            warn: self.warn,
            lock: self.lock,
            failed: self.failed,
            panels: self.panels,
            confirm: self.confirm,
            risky: self.risky,
            yes: self.yes,
            no: self.no,
            change: self.change,
            retry: self.retry,
            theme: self.theme,
            ..Radios::default()
        };
        (radios, Some(bar))
    }
}

impl Bar {
    pub fn dress<N>(&self, root: Part<N>, mind: &Mind, has: impl Fn(&str) -> bool) -> Part<N> {
        let ways: Vec<&str> = ["vertical", "fit", "icons_only", "expand", "shrink", "stack"].into_iter().filter(|word| has(word)).collect();
        root.set("data-bar", self.shape)
            .set("data-move", self.motion)
            .set("data-way", if mind.way { "on" } else { "back" })
            .set("data-beat", if mind.beat { "odd" } else { "even" })
            .set("data-fit", ways.join(" "))
            .put("aria-label", self.name.clone())
    }

    pub fn timer<N>(&self, on: bool) -> Option<Part<N>> {
        (on && self.every > 0.0).then(|| part("span", "ot-sg-time").set("aria-hidden", "true").on("animationend", Act::Next))
    }

    pub fn css(&self, uid: &str, count: usize, picked: Option<usize>) -> String {
        let own = format!("[data-bar={}]", self.shape);
        let shape = SHAPES.iter().zip(FORMS).find(|(name, _)| **name == self.shape).map_or(TRAY, |(_, css)| css).replace(&own, &format!("{own}[data-bar][data-bar]"));
        let motion = MOVES.iter().zip(STEPS).find(|(name, _)| **name == self.motion).map_or(STRETCH, |(_, css)| css);
        let time = if self.every > 0.0 { TIME } else { "" };
        let still = if self.motion == "none" { motion.to_string() } else { format!("@media(prefers-reduced-motion:no-preference){{{EASE}{motion}}}") };
        format!("{BASE}{shape}{still}{time}.ot-ck-{uid}{{--sg-name:--sg-{uid};--sg-n:{};--sg-at:{};--sg-every:{}s}}", count.max(1), picked.unwrap_or(0), self.every)
    }
}

const BASE: &str = r#".ot-ck[data-bar]{--sg-pad:.25rem;--sg-gap:0px;--sg-r:.7rem;--sg-h:2.3em;--sg-x:.95em;--sg-bg:color-mix(in oklab,var(--ck-p) 83%,#fff);--sg-on:var(--ck-ink);--sg-sh:0 0 0 1px var(--ck-line),0 2px 6px -2px var(--ck-shade);display:inline-grid;container-type:normal;width:auto;max-width:100%;vertical-align:top}.ot-ck[data-bar][data-full]{display:grid;width:100%}.ot-ck[data-bar][data-size=xs]{--sg-r:.5rem;--sg-h:2em}.ot-ck[data-bar][data-size=sm]{--sg-r:.6rem}.ot-ck[data-bar][data-size=lg]{--sg-r:.8rem;--sg-h:2.5em}.ot-ck[data-bar][data-size=xl]{--sg-r:.95rem;--sg-h:2.6em}.ot-ck[data-bar][data-round="0"]{--sg-r:0px}.ot-ck[data-bar][data-round=full]{--sg-r:99px}
.ot-ck[data-bar]:not([data-hue=ink]){--sg-bg:var(--ck-fill);--sg-on:#fff;--sg-sh:0 6px 14px -8px var(--ck-h)}.ot-ck[data-bar][data-paint=soft]{--sg-bg:color-mix(in oklab,var(--ck-h) 17%,var(--ck-p));--sg-on:var(--ck-deep);--sg-sh:none}.ot-ck[data-bar][data-paint=outline]{--sg-bg:var(--ck-p);--sg-on:var(--ck-deep);--sg-sh:inset 0 0 0 1.5px var(--ck-h)}.ot-ck[data-bar][data-paint=ghost]{--sg-bg:transparent;--sg-on:var(--ck-deep);--sg-sh:none}.ot-ck[data-bar][data-paint=gradient]{--sg-bg:linear-gradient(120deg,color-mix(in oklab,var(--ck-h) 78%,#fff),var(--ck-h) 45%,color-mix(in oklab,var(--ck-h) 66%,#000));--sg-on:#fff}.ot-ck[data-bar][data-hue=ink][data-paint=gradient]{--sg-bg:linear-gradient(120deg,#ea580c,#db2777 55%,#7c3aed)}.ot-ck[data-bar][data-paint=glass]{--sg-bg:color-mix(in oklab,var(--ck-h) 18%,color-mix(in oklab,var(--ck-p) 55%,transparent));--sg-on:var(--ck-deep);--sg-sh:inset 0 1px 0 rgb(255 255 255/.35),0 0 0 1px color-mix(in oklab,var(--ck-h) 26%,transparent),0 6px 16px -8px var(--ck-h)}
.ot-ck[data-bar][data-skin~=glow]{--sg-sh:0 0 20px -2px var(--ck-h),0 0 5px color-mix(in oklab,var(--ck-h) 60%,transparent)}.ot-ck[data-bar][data-skin~=neon]{--sg-bg:color-mix(in oklab,var(--ck-h) 16%,var(--ck-p));--sg-on:var(--ck-deep);--sg-sh:inset 0 0 0 1.5px var(--ck-h),0 0 16px -1px var(--ck-h),inset 0 0 10px color-mix(in oklab,var(--ck-h) 32%,transparent)}.ot-ck[data-bar][data-skin~=aurora]{--sg-bg:linear-gradient(var(--ck-p),var(--ck-p)) padding-box,linear-gradient(100deg,#22d3ee,#818cf8 35%,#e879f9 65%,#fb923c) border-box;--sg-on:var(--ck-ink);--sg-sh:0 5px 18px -8px #a855f7}.ot-ck[data-bar][data-skin~=aurora] .ot-ck-list::before{border:2px solid transparent}.ot-ck[data-bar][data-skin~=clay]{--sg-sh:inset 0 -4px 6px rgb(0 0 0/.16),inset 0 3px 4px rgb(255 255 255/.45),0 6px 10px -5px var(--ck-h)}.ot-ck[data-bar][data-skin~=raised]{--sg-sh:inset 0 0 0 1px var(--ck-line),0 3px 0 color-mix(in oklab,var(--ck-h) 38%,var(--ck-p)),0 6px 9px -3px rgb(0 0 0/.28)}.ot-ck[data-bar][data-skin~=raised]:not([data-hue=ink]){--sg-sh:0 3px 0 color-mix(in oklab,var(--ck-h) 62%,#000),0 6px 9px -3px rgb(0 0 0/.3)}
.ot-ck-list[data-list=bar]{position:relative;isolation:isolate;display:grid;grid-auto-flow:column;grid-auto-columns:minmax(max-content,1fr);gap:var(--sg-gap);min-width:0;max-width:100%;padding:var(--sg-pad);border-radius:calc(var(--sg-r) + var(--sg-pad));overflow-x:auto;overflow-y:hidden;scrollbar-width:none}.ot-ck-list[data-list=bar]::-webkit-scrollbar{display:none}[data-fit~=fit]>.ot-ck-list,[data-fit~=expand]>.ot-ck-list{grid-auto-columns:max-content}[data-fit~=fit][data-full]>.ot-ck-list{grid-auto-columns:auto}[data-fit~=vertical]>.ot-ck-list{grid-auto-flow:row;grid-auto-columns:auto;overflow:visible}
.ot-ck-list[data-list=bar]::before{content:"";position:absolute;z-index:0;top:var(--sg-pad);bottom:var(--sg-pad);left:calc(var(--sg-pad) + (100% - var(--sg-pad)*2)/var(--sg-n)*var(--sg-at));right:calc(var(--sg-pad) + (100% - var(--sg-pad)*2)/var(--sg-n)*(var(--sg-n) - 1 - var(--sg-at)));border-radius:var(--sg-r);background:var(--sg-bg);box-shadow:var(--sg-sh);opacity:0;pointer-events:none}.ot-ck-list[data-list=bar]:has(>[data-on])::before{opacity:1}@supports(anchor-name:--a){.ot-ck-item[data-as=bit][data-on]{anchor-name:var(--sg-name)}.ot-ck-list[data-list=bar]:has(>[data-on])::before{position-anchor:var(--sg-name);inset:anchor(top) anchor(right) anchor(bottom) anchor(left)}}
.ot-ck-item[data-as=bit]{z-index:1;display:flex;align-items:center;justify-content:center;gap:.45em;min-height:var(--sg-h);padding:.3em var(--sg-x);border-radius:var(--sg-r);color:var(--ck-dim);text-align:center;white-space:nowrap}.ot-ck-item[data-as=bit]:not([data-off]):hover{color:var(--ck-ink)}.ot-ck-item[data-as=bit][data-on],.ot-ck-item[data-as=bit][data-on]:hover{color:var(--sg-on)}.ot-ck-item[data-as=bit]>.ot-ck-box{position:static;isolation:auto;width:0;height:0;margin:0 -.45em 0 0}.ot-ck-item[data-as=bit]>.ot-ck-box>*{display:none}.ot-ck-item[data-as=bit] .ot-ck-in{position:absolute;inset:0;display:block;border-radius:inherit;opacity:0}.ot-ck-item[data-as=bit]:has(.ot-ck-in:focus-visible){outline:2px solid var(--ck-h);outline-offset:-2px}
.ot-ck-item[data-as=bit]>.ot-ck-face{width:auto;height:1.4em;color:inherit}.ot-ck-item[data-as=bit]>img.ot-ck-face{width:1.5em;height:1.5em;border-radius:50%}.ot-ck-item[data-as=bit] .ot-ck-words{gap:0}.ot-ck-item[data-as=bit] .ot-ck-hint{font-size:.82em;line-height:1.35;color:inherit;opacity:.75}.ot-ck-item[data-as=bit]>.ot-ck-detail{margin:0;padding:0;font-size:.86em;font-weight:500;opacity:.75;color:inherit}.ot-ck-item[data-as=bit][data-on] .ot-ck-badge{background:color-mix(in oklab,currentColor 20%,transparent);color:inherit}.ot-ck-item[data-as=bit]>.ot-ck-lock{display:none}
[data-fit~=stack]>.ot-ck-list>.ot-ck-item{flex-direction:column;gap:.15em;padding-block:.5em}[data-fit~=stack] .ot-ck-item[data-as=bit]>.ot-ck-box{margin:0 0 -.15em}[data-fit~=stack] .ot-ck-item[data-as=bit]>.ot-ck-face svg{width:1.5em;height:1.5em}[data-fit~=stack] .ot-ck-item[data-as=bit] .ot-ck-name{font-size:.86em}[data-fit~=vertical] .ot-ck-item[data-as=bit]{justify-content:flex-start;text-align:start}[data-fit~=vertical] .ot-ck-item[data-as=bit]>.ot-ck-detail{margin-inline-start:auto;padding-inline-start:1em}
[data-fit~=icons_only] .ot-ck-item[data-as=bit]{min-width:var(--sg-h);padding-inline:.5em}[data-fit~=icons_only] .ot-ck-item[data-as=bit]:has(>.ot-ck-face)>.ot-ck-words{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}[data-fit~=expand] .ot-ck-item[data-as=bit]:has(>.ot-ck-face)>.ot-ck-words{grid-template-columns:1fr;overflow:hidden}[data-fit~=expand] .ot-ck-item[data-as=bit]:has(>.ot-ck-face)>.ot-ck-words>*{min-width:0;overflow:hidden}[data-fit~=expand] .ot-ck-item[data-as=bit]:has(>.ot-ck-face):not([data-on])>.ot-ck-words{grid-template-columns:0fr;margin-inline-start:-.45em;opacity:0}@media(max-width:40rem){[data-fit~=shrink] .ot-ck-item[data-as=bit]:has(>.ot-ck-face):not([data-on])>.ot-ck-words{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}[data-fit~=shrink]>.ot-ck-list{grid-auto-columns:auto}}
.ot-ck[data-bar] .ot-ck-bone{width:4.5rem;height:var(--sg-h);border-radius:var(--sg-r)}.ot-ck[data-bar] .ot-rd-panel{margin-top:0}@media(forced-colors:active){.ot-ck-item[data-as=bit][data-on]{outline:2px solid Highlight;outline-offset:-3px}}"#;

const TRAY: &str = r#".ot-ck[data-bar=tray]>.ot-ck-list{background:var(--ck-wash);box-shadow:inset 0 1px 2px rgb(0 0 0/.06)}.ot-ck[data-bar=tray]:not([data-fit~=vertical])>.ot-ck-list>.ot-ck-item+.ot-ck-item::before{content:"";position:absolute;inset-inline-start:0;top:28%;bottom:28%;width:1px;background:var(--ck-line)}.ot-ck[data-bar=tray]>.ot-ck-list>.ot-ck-item:is([data-on],[data-on]+*)::before{opacity:0}@media(prefers-reduced-motion:no-preference){.ot-ck[data-bar=tray]>.ot-ck-list>.ot-ck-item::before{transition:opacity .2s}}"#;

const FORMS: [&str; 7] = [
    r#".ot-ck[data-bar=underline]{--sg-pad:0px;--sg-on:var(--ck-deep);--sg-r:.4rem;--sg-h:2.7em}.ot-ck[data-bar=underline]>.ot-ck-list{border-radius:0;box-shadow:inset 0 -1px 0 var(--ck-line)}.ot-ck[data-bar=underline]>.ot-ck-list::before{height:2.5px;top:auto!important;border-radius:9px;background:var(--ck-h);box-shadow:none}.ot-ck[data-bar=underline][data-skin~=glow]>.ot-ck-list::before,.ot-ck[data-bar=underline][data-skin~=neon]>.ot-ck-list::before{box-shadow:0 -2px 14px 1px var(--ck-h)}.ot-ck[data-bar=underline][data-fit~=vertical]>.ot-ck-list{box-shadow:inset 1px 0 0 var(--ck-line)}.ot-ck[data-bar=underline][data-fit~=vertical]>.ot-ck-list::before{top:anchor(top)!important;right:auto;width:2.5px;height:auto}"#,
    r#".ot-ck[data-bar=ring]{--sg-pad:3px;--sg-on:var(--ck-deep);--sg-gap:.2rem}.ot-ck[data-bar=ring]>.ot-ck-list::before{background:var(--ck-tint);box-shadow:inset 0 0 0 2px var(--ck-h),0 0 0 3px var(--ck-tint)}"#,
    r#".ot-ck[data-bar=blocks]{--sg-pad:0px;--sg-gap:.5rem;--sg-h:2.7em}.ot-ck[data-bar=blocks]>.ot-ck-list{overflow:visible}.ot-ck[data-bar=blocks]>.ot-ck-list>.ot-ck-item{box-shadow:inset 0 0 0 1px var(--ck-line)}.ot-ck[data-bar=blocks]>.ot-ck-list>.ot-ck-item:not([data-off],[data-on]):hover{background:var(--ck-wash)}.ot-ck[data-bar=blocks]:not([data-paint],[data-skin])[data-hue=ink]{--sg-bg:var(--ck-ink);--sg-on:var(--ck-p)}@media(max-width:40rem){.ot-ck[data-bar=blocks]:not([data-fit~=vertical])>.ot-ck-list{overflow-x:auto}}"#,
    r#".ot-ck[data-bar=tab]{--sg-pad:0px;--sg-on:var(--ck-deep);--sg-h:2.7em;gap:0}.ot-ck[data-bar=tab]>.ot-ck-list{padding:3px .8rem 0;border-radius:0;box-shadow:inset 0 -1px 0 var(--ck-line)}.ot-ck[data-bar=tab]>.ot-ck-list::before{background:var(--ck-p);border:1px solid var(--ck-line);border-bottom-color:var(--ck-p);border-radius:var(--sg-r) var(--sg-r) 0 0;box-shadow:inset 0 2.5px 0 var(--ck-h)}.ot-ck[data-bar=tab]>.ot-rd-panel[data-open]{padding:1rem;border:1px solid var(--ck-line);border-top:0;border-radius:0 0 var(--sg-r) var(--sg-r);background:var(--ck-p)}.ot-ck[data-bar=tab]>p{margin-top:.6rem}"#,
    r#".ot-ck[data-bar=dots]{--sg-pad:.35rem;--sg-gap:.45rem;--sg-r:99px;--sg-bg:var(--ck-fill);--sg-sh:none}.ot-ck[data-bar=dots]>.ot-ck-list{grid-auto-columns:max-content;justify-content:center;overflow:visible}.ot-ck[data-bar=dots]>.ot-ck-list>.ot-ck-item{gap:0;width:.6rem;min-width:0;height:.6rem;min-height:0;padding:0;background:var(--ck-edge)}.ot-ck[data-bar=dots]>.ot-ck-list>.ot-ck-item:not([data-off]):hover{background:var(--ck-dim)}.ot-ck[data-bar=dots]>.ot-ck-list>.ot-ck-item[data-on]{width:1.9rem;background:none}.ot-ck[data-bar=dots]>.ot-ck-list>.ot-ck-item::after{content:"";position:absolute;inset:-.45rem -.2rem}.ot-ck[data-bar=dots]>.ot-ck-list>.ot-ck-item>:not(.ot-ck-box,.ot-sg-time){position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}.ot-ck[data-bar=dots]>.ot-ck-list>.ot-ck-item:has(.ot-ck-in:focus-visible){outline-offset:3px}@media(prefers-reduced-motion:no-preference){.ot-ck[data-bar=dots]>.ot-ck-list>.ot-ck-item{transition:width .4s var(--ck-spring),background-color .2s}}"#,
    r#".ot-ck[data-bar=lamp]{--sg-pad:.3rem;--sg-gap:.15rem;--sg-h:2.6em;--sg-on:var(--ck-deep)}.ot-ck[data-bar=lamp]:not([data-round]){--sg-r:.8rem}.ot-ck[data-bar=lamp]>.ot-ck-list{background:var(--ck-p);box-shadow:0 0 0 1px var(--ck-line),0 14px 30px -22px var(--ck-shade)}.ot-ck[data-bar=lamp]>.ot-ck-list::before{background:linear-gradient(var(--ck-h),var(--ck-h)) 50% 0/38% 3px no-repeat,radial-gradient(60% 90% at 50% 0,color-mix(in oklab,var(--ck-h) 42%,transparent),transparent 72%),var(--ck-tint);box-shadow:none}"#,
    r#".ot-ck[data-bar=dock]{--sg-pad:.4rem;--sg-gap:.25rem;--sg-h:2.9em;--sg-x:.65em;--sg-on:var(--ck-deep)}.ot-ck[data-bar=dock]:not([data-round]){--sg-r:.8rem}.ot-ck[data-bar=dock]>.ot-ck-list{overflow:visible;padding-bottom:.65rem;background:color-mix(in oklab,var(--ck-p) 72%,transparent);-webkit-backdrop-filter:blur(16px) saturate(1.6);backdrop-filter:blur(16px) saturate(1.6);box-shadow:0 0 0 1px var(--ck-line),0 18px 36px -22px var(--ck-shade)}.ot-ck[data-bar=dock]>.ot-ck-list::before{top:auto!important;translate:0 .4rem;height:4px;background:radial-gradient(circle,var(--ck-h) 1.8px,transparent 2.3px) 50%/5px 5px no-repeat;box-shadow:none}.ot-ck[data-bar=dock]>.ot-ck-list>.ot-ck-item{transform-origin:50% 100%;background:var(--ck-wash)}.ot-ck[data-bar=dock]>.ot-ck-list>.ot-ck-item[data-on]{background:var(--ck-tint)}@media(prefers-reduced-motion:no-preference){.ot-ck[data-bar=dock]>.ot-ck-list>.ot-ck-item{transition:scale .34s var(--ck-spring),margin .34s var(--ck-spring),background-color .2s,color .2s}.ot-ck[data-bar=dock]>.ot-ck-list>.ot-ck-item:not([data-off]):hover{scale:1.32;margin-inline:.5em}.ot-ck[data-bar=dock]>.ot-ck-list>.ot-ck-item:is(:has(+.ot-ck-item:hover),.ot-ck-item:hover+*){scale:1.12;margin-inline:.16em}}"#,
];

const EASE: &str = r#"[data-live][data-bar]>.ot-ck-list::before{--sg-ease:cubic-bezier(.3,1.1,.35,1);transition:left .4s var(--sg-ease),right .4s var(--sg-ease),top .4s var(--sg-ease),bottom .4s var(--sg-ease),opacity .2s,background-color .3s,box-shadow .3s}.ot-ck-item[data-as=bit]{transition:color .22s}.ot-ck-item[data-as=bit]>*{transition:scale .3s var(--ck-spring),opacity .2s}.ot-ck-item[data-as=bit]:active:not([data-off])>*{scale:.94}[data-live] .ot-ck-item[data-as=bit][data-on]>.ot-ck-face{animation:ot-sg-nod .42s var(--ck-spring)}@keyframes ot-sg-nod{40%{scale:1.2;rotate:-6deg}}[data-fit~=expand] .ot-ck-item[data-as=bit]>.ot-ck-words{transition:grid-template-columns .4s cubic-bezier(.3,1.1,.35,1),margin .4s cubic-bezier(.3,1.1,.35,1),opacity .25s}[data-live][data-fit~=expand]>.ot-ck-list::before,[data-live][data-bar=dots]>.ot-ck-list::before{transition-duration:.18s,.18s,.18s,.18s,.2s,.3s,.3s}[data-live][data-bar]>.ot-ck-list>*{animation:none}"#;

const STRETCH: &str = r#"[data-live][data-move=stretch][data-way=on]>.ot-ck-list::before{transition-duration:.52s,.26s,.52s,.26s,.2s,.3s,.3s}[data-live][data-move=stretch][data-way=back]>.ot-ck-list::before{transition-duration:.26s,.52s,.26s,.52s,.2s,.3s,.3s}"#;

const STEPS: [&str; 6] = [
    "",
    r#"@keyframes ot-sg-odd{30%{scale:1.1 .78}55%{scale:.95 1.1}78%{scale:1.02 .97}}@keyframes ot-sg-even{30%{scale:1.1 .78}55%{scale:.95 1.1}78%{scale:1.02 .97}}[data-live][data-move=jelly][data-beat=odd]>.ot-ck-list::before{animation:ot-sg-odd .55s ease}[data-live][data-move=jelly][data-beat=even]>.ot-ck-list::before{animation:ot-sg-even .55s ease}"#,
    r#"[data-live][data-move=bounce]>.ot-ck-list::before{--sg-ease:linear(0,.06 8%,.25 16%,.56 24%,1 33%,.88 41%,.85 48%,.88 55%,1 66%,.97 74%,1 83%,1);transition-duration:.75s,.75s,.75s,.75s,.2s,.3s,.3s}"#,
    r#"@keyframes ot-sg-in-odd{from{opacity:0;scale:.9}}@keyframes ot-sg-in-even{from{opacity:0;scale:.9}}[data-live][data-move=fade]>.ot-ck-list::before{transition:none}[data-live][data-move=fade][data-beat=odd]>.ot-ck-list::before{animation:ot-sg-in-odd .3s ease-out}[data-live][data-move=fade][data-beat=even]>.ot-ck-list::before{animation:ot-sg-in-even .3s ease-out}"#,
    r#"[data-live][data-move=slow]>.ot-ck-list::before{--sg-ease:cubic-bezier(.6,0,.2,1);transition-duration:.9s,.9s,.9s,.9s,.3s,.5s,.5s}"#,
    ".ot-ck[data-move=none] *{transition:none!important;animation-duration:0s!important}.ot-ck[data-move=none] .ot-sg-time{animation-duration:var(--sg-every)!important}",
];

const TIME: &str = r#".ot-sg-time{position:absolute;inset:auto .7em .22em;height:2.5px;border-radius:9px;background:currentColor;opacity:.55;transform-origin:0 50%;scale:0 1;pointer-events:none}.ot-ck[data-bar=underline] .ot-sg-time{inset:auto 0 0;background:var(--ck-p);opacity:.55}.ot-ck[data-bar=dots] .ot-sg-time{inset:0;height:auto;background:var(--ck-p);opacity:.45}@keyframes ot-sg-time{from{scale:0 1}to{scale:1 1}}@media(prefers-reduced-motion:no-preference){.ot-ck-item[data-as=bit]>.ot-sg-time{animation:ot-sg-time var(--sg-every) linear both;transition:none}.ot-ck[data-bar]:is(:hover,:focus-within) .ot-sg-time{animation-play-state:paused}}"#;
