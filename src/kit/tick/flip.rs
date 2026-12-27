use super::one::Check;
use super::{part, sign, spinner, Face, Kid, Part, Ticked};
use crate::kit::many_css::{hex, hue};
use crate::{icons, Color, Num, Strs, Visual};

props! {
    Switch [
        "icons", "left", "right", "full", "disabled", "checked",
        "card", "tile", "row", "hide_label", "required", "readonly", "optional", "loading", "autofocus", "undo", "haptic", "sound", "lock", "theme",
        "burst", "ripple", "halo",
        "glow", "neon", "aurora", "holo", "clay", "raised", "cyber", "crystal", "terminal", "sketch",
    ] {
        label: String,
        hint: String,
        error: String,
        value: String,
        checked: bool,
        disabled: bool,
        name: String,
        track_class: String,
        thumb_class: String,
        label_class: String,
        hint_class: String,
        loading: bool,
        shape: String,
        motion: String,
        icon: Visual,
        off_icon: Visual,
        inside: Strs,
        sides: Strs,
        off_color: String,
        face: Visual,
        image: String,
        badge: String,
        detail: String,
        tip: String,
        on_text: String,
        on_hint: String,
        good: String,
        warn: String,
        missing: String,
        lock: String,
        reveal: N,
        confirm: String,
        confirm_off: String,
        yes: String,
        no: String,
        hold: Num,
        off_after: Num,
        hotkey: String,
        remember: String,
        change: Ticked,
        theme: String,
    }
}

const SHAPES: [&str; 8] = ["slim", "line", "block", "inset", "rocker", "power", "sky", "words"];
const POWER: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 3.5v8\"/><path d=\"M17.4 6.9a7.8 7.8 0 1 1-10.8 0\"/></svg>";
const SCENE: &str = "<svg viewBox=\"0 0 46 24\" preserveAspectRatio=\"xMaxYMid slice\" aria-hidden=\"true\"><g class=\"ot-sw-stars\"><circle cx=\"9\" cy=\"6\" r=\"1\"/><circle cx=\"15\" cy=\"13\" r=\".7\"/><circle cx=\"7\" cy=\"16\" r=\".8\"/><circle cx=\"20\" cy=\"6\" r=\".6\"/><circle cx=\"13\" cy=\"19\" r=\".6\"/></g><g class=\"ot-sw-clouds\"><circle cx=\"28\" cy=\"23\" r=\"5\"/><circle cx=\"35\" cy=\"21\" r=\"6\"/><circle cx=\"43\" cy=\"16\" r=\"7\"/></g></svg>";

pub struct Track {
    shape: &'static str,
    thumb: Option<String>,
    inside: Vec<String>,
    sides: Vec<String>,
    off: Option<String>,
    pub ask: Option<String>,
    pub mark: Option<String>,
}

pub trait Shape<N> {
    fn split(self) -> (Check<N>, Option<Track>);
}

impl<N> Shape<N> for Check<N> {
    fn split(self) -> (Check<N>, Option<Track>) {
        (self, None)
    }
}

impl<N> Switch<N> {
    pub fn wears(&mut self) -> Option<String> {
        self.theme.take().or_else(|| self.look.has("theme").then(|| "circle".into()))
    }
}

fn pair(words: Option<Strs>) -> Vec<String> {
    words.map(|words| words.0).filter(|words| words.len() > 1).unwrap_or_default()
}

impl<N> Shape<N> for Switch<N> {
    fn split(mut self) -> (Check<N>, Option<Track>) {
        let shape = self.shape.as_deref().and_then(|name| SHAPES.into_iter().find(|known| *known == name)).unwrap_or("pill");
        let mut look = self.look;
        if look.has("left") || (look.has("full") || look.has("card") || look.has("row")) && !look.has("right") {
            look.words.push("end");
        }
        if look.has("icons") && self.icon.is_none() {
            self.icon = Some(icons::check().stroke_width(3.0).into());
            self.off_icon = self.off_icon.or_else(|| Some(icons::x().stroke_width(3.0).into()));
        }
        let mut inside = pair(self.inside);
        if inside.is_empty() && matches!(shape, "rocker" | "words") {
            inside = if shape == "rocker" { vec!["O".into(), "I".into()] } else { vec!["Off".into(), "On".into()] };
        }
        let track = Track {
            shape,
            thumb: self.thumb_class,
            inside,
            sides: pair(self.sides),
            off: self.off_color.as_deref().and_then(Color::parse).map(|color| hex(hue(color)).to_string()),
            ask: self.confirm_off,
            mark: self.theme,
        };
        let check = Check {
            look,
            kids: self.kids,
            label: self.label,
            hint: self.hint,
            error: self.error,
            value: self.value,
            checked: self.checked,
            disabled: self.disabled,
            name: self.name,
            box_class: self.track_class,
            label_class: self.label_class,
            hint_class: self.hint_class,
            loading: self.loading,
            motion: self.motion,
            icon: self.icon,
            off_icon: self.off_icon,
            face: self.face,
            image: self.image,
            badge: self.badge,
            detail: self.detail,
            tip: self.tip,
            on_text: self.on_text,
            on_hint: self.on_hint,
            good: self.good,
            warn: self.warn,
            missing: self.missing,
            lock: self.lock,
            reveal: self.reveal,
            confirm: self.confirm,
            yes: self.yes,
            no: self.no,
            hold: self.hold,
            off_after: self.off_after,
            hotkey: self.hotkey,
            remember: self.remember,
            change: self.change,
            ..Check::default()
        };
        (check, Some(track))
    }
}

impl Track {
    pub fn name(&self) -> Option<String> {
        [&self.sides, &self.inside].into_iter().find(|words| !words.is_empty()).map(|words| words[1].clone())
    }

    pub fn indents(&self) -> bool {
        self.sides.is_empty() && self.inside.is_empty()
    }

    pub fn dress<N>(&self, root: Part<N>) -> Part<N> {
        root.set("data-track", self.shape).put("data-theme-switch", self.mark.clone())
    }

    pub fn css(&self, uid: &str) -> String {
        self.off.as_ref().map(|off| format!(".ot-ck-{uid}{{--sw-off:{off}}}")).unwrap_or_default()
    }

    pub fn side<N>(&self, place: usize) -> Option<Part<N>> {
        self.sides.get(place).map(|word| part("span", "ot-sw-side").set("data-side", if place == 0 { "off" } else { "on" }).set("aria-hidden", "true").say(word.clone()))
    }

    pub(super) fn control<N>(&self, face: &Face, input: Part<N>, busy: bool) -> Part<N> {
        let mut thumb = part("span", crate::tw("ot-sw-thumb", self.thumb.as_deref())).set("aria-hidden", "true");
        if let Some(off) = face.off {
            thumb = thumb.add(sign("ot-sw-off", off.clone()));
        }
        if let Some(own) = face.own {
            thumb = thumb.add(sign("ot-sw-on", own.clone()));
        }
        if self.shape == "power" && face.own.is_none() {
            thumb = thumb.add(Kid::Draw(POWER.into()));
        }
        if busy {
            thumb = thumb.add(spinner());
        }
        let mut track = part("span", "ot-ck-box ot-sw").add(input.set("role", "switch")).add(part("span", "ot-ck-fx").set("aria-hidden", "true"));
        if self.shape == "sky" {
            track = track.add(part("span", "ot-sw-scene").set("aria-hidden", "true").add(Kid::Draw(SCENE.into())));
        }
        if face.look.has("terminal") {
            track = track.add(part("span", "ot-ck-type").set("aria-hidden", "true"));
        }
        track = track.add(thumb);
        for (word, side) in self.inside.iter().zip(["off", "on"]) {
            track = track.add(part("span", "ot-sw-in").set("data-side", side).set("aria-hidden", "true").say(word.clone()));
        }
        track
    }

    pub(super) fn sheet(&self, face: &Face) -> String {
        let shape = SHAPES.iter().zip(FORMS).find(|(name, _)| **name == self.shape).map(|(_, css)| css);
        let motion = MOVES.iter().find(|(name, _)| face.motion == Some(name)).map(|(_, css)| *css);
        let words = !self.inside.is_empty() || !self.sides.is_empty();
        let motion = motion.map(|css| if css.contains("none!") { css.to_string() } else { format!("@media(prefers-reduced-motion:no-preference){{{css}}}") });
        let shape = shape.map(|css| css.replace("[data-track=", "[data-track][data-track="));
        [Some(TRACK), words.then_some(WORDS), shape.as_deref(), motion.as_deref()].into_iter().flatten().collect()
    }
}

const TRACK: &str = r#".ot-ck[data-track][data-track]{--ck-b:calc(1.5rem*var(--sw-s)*var(--sw-k))}.ot-ck[data-track]{--sw-s:1;--sw-k:1;--sw-w:calc(var(--ck-b)*1.84);--sw-pad:calc(var(--ck-b)*.09);--sw-t:calc(var(--ck-b) - var(--sw-pad)*2);--sw-grow:0px;--sw-rest:var(--sw-off,color-mix(in oklab,var(--ck-ink) 25%,var(--ck-p)));--sw-ink:var(--ck-h);--sw-ease:linear(0,.3 7%,.82 17%,1.04 27%,1.06 34%,1.012 50%,.996 66%,1);--sw-time:.46s}.ot-ck[data-track]:not([data-round]){--ck-r:99px}
.ot-ck[data-track][data-size=xs]{--sw-s:.67}.ot-ck[data-track][data-size=sm]{--sw-s:.835}.ot-ck[data-track][data-size=lg]{--sw-s:1.167}.ot-ck[data-track][data-size=xl]{--sw-s:1.4}
.ot-sw{grid-template:100%/auto;width:max-content;min-width:var(--sw-w)}.ot-sw>.ot-ck-in{position:absolute;inset:0;background:var(--sw-rest);box-shadow:inset 0 1px 2px rgb(0 0 0/.16)}.ot-ck-item:hover .ot-sw>.ot-ck-in:not(:checked,:disabled){box-shadow:inset 0 1px 2px rgb(0 0 0/.16),0 0 0 4px var(--ck-tint)}.ot-sw>.ot-ck-in:checked{background:var(--ck-fill)}.ot-sw>.ot-ck-fx{position:absolute;inset:0}
.ot-sw-thumb{position:absolute;z-index:1;top:var(--sw-pad);inset-inline-start:var(--sw-pad);display:grid;place-items:center;width:calc(var(--sw-t) + var(--sw-grow));height:var(--sw-t);border-radius:max(0px,calc(var(--ck-r) - var(--sw-pad)));background:#fff;box-shadow:0 1px 3px rgb(0 0 0/.3),0 3px 7px -3px rgb(0 0 0/.3);color:var(--sw-ink);pointer-events:none}.ot-ck-in:checked~.ot-sw-thumb{inset-inline-start:calc(100% - var(--sw-t) - var(--sw-grow) - var(--sw-pad));background:var(--ck-on)}
.ot-sw-thumb>*{grid-area:1/1}.ot-sw-on,.ot-sw-off{display:grid;place-items:center;font-size:calc(var(--sw-t)*.62);line-height:1}.ot-sw-on svg,.ot-sw-off svg{width:calc(var(--sw-t)*.62);height:calc(var(--sw-t)*.62)}.ot-sw-off{color:#78716c}.ot-sw-on,.ot-ck-in:checked~.ot-sw-thumb>.ot-sw-off{opacity:0;scale:.3;rotate:-90deg}.ot-ck-in:checked~.ot-sw-thumb>.ot-sw-on{opacity:1;scale:1;rotate:none}
.ot-sw-thumb>.ot-ck-spin{background:inherit;border-radius:inherit;inset:0;width:100%;height:100%;color:#78716c}.ot-ck-in:checked~.ot-sw-thumb>.ot-ck-spin{color:var(--sw-ink)}.ot-ck[data-track].ot-ck-under>p{padding-inline-start:calc(var(--sw-w) + var(--ck-f)*.7)}.ot-ck[data-track] .ot-ck-item[data-as=card]{align-items:center}.ot-ck[data-track] .ot-ck-item[data-as=card]>.ot-ck-box{margin-top:0}
.ot-ck[data-track] .ot-ck-item[data-as=tile]{align-items:flex-start;text-align:start}.ot-ck[data-track] .ot-ck-item[data-as=tile]>.ot-ck-box{top:1.1em;right:1em;scale:1}.ot-ck[data-track] .ot-ck-item[data-as=tile]>.ot-ck-face{margin-bottom:.5em}
.ot-ck[data-track] .ot-ck-charge{inset:0;overflow:hidden;border-radius:var(--ck-r)}.ot-ck[data-track] .ot-ck-charge svg{display:none}.ot-ck-charge::before{content:"";position:absolute;inset:0;background:color-mix(in oklab,var(--ck-h) 60%,transparent);scale:0 1;transform-origin:0 50%}[data-down] .ot-ck-charge::before{scale:1 1}
.ot-ck[data-track]:is([data-hue=ink],[data-paint=soft],[data-paint=outline],[data-paint=glass],[data-paint=ghost],[data-skin~=neon],[data-skin~=aurora],[data-skin~=cyber]){--sw-ink:var(--ck-p)}.ot-ck[data-track][data-hue=ink]{--sw-ink:var(--ck-ink)}.ot-ck[data-track][data-skin~=aurora] .ot-sw-thumb{top:var(--sw-pad)}
.ot-ck[data-track]:is([data-skin~=neon],[data-paint=glass],[data-paint=soft],[data-paint=ghost],[data-paint=outline]) .ot-ck-in:not(:checked)~.ot-sw-thumb{background:color-mix(in oklab,var(--ck-dim) 70%,var(--ck-p));box-shadow:none}.ot-ck[data-track][data-skin~=neon] .ot-ck-in:checked~.ot-sw-thumb{box-shadow:0 0 12px var(--ck-h)}.ot-ck[data-track][data-paint=outline] .ot-ck-in:not(:checked){background:none;box-shadow:inset 0 0 0 2px var(--ck-edge)}
.ot-ck[data-track][data-skin~=clay] .ot-sw-thumb{box-shadow:inset 0 -3px 4px rgb(0 0 0/.14),0 3px 6px -2px rgb(0 0 0/.35)}.ot-ck[data-track][data-skin~=raised] .ot-ck-in:checked~.ot-sw-thumb{translate:0 2px}.ot-ck[data-track][data-skin~=cyber] .ot-sw-thumb{clip-path:polygon(28% 0,100% 0,100% 72%,72% 100%,0 100%,0 28%);background:var(--ck-dim)}.ot-ck[data-track][data-skin~=cyber] .ot-ck-in:checked~.ot-sw-thumb{background:var(--ck-deep)}.ot-ck[data-track][data-skin~=sketch] .ot-sw-thumb{background:color-mix(in oklab,var(--ck-ink) 55%,var(--ck-p));border-radius:60% 45% 55% 48%/50% 58% 45% 55%;box-shadow:none;scale:.8}.ot-ck[data-track][data-skin~=sketch] .ot-ck-in:checked~.ot-sw-thumb{background:var(--ck-h)}
.ot-ck[data-track][data-skin~=terminal] .ot-sw-thumb,.ot-ck[data-track][data-skin~=terminal] .ot-sw-in{display:none}.ot-ck[data-track][data-skin~=terminal]{--sw-w:0px}.ot-ck[data-track]{--ck-t0:"[off]";--ck-t1:"[ on]"}
@media(prefers-reduced-motion:no-preference){.ot-sw-thumb{transition:inset-inline-start var(--sw-time) var(--sw-ease),width .22s cubic-bezier(.3,1.2,.5,1),background-color .22s,rotate .5s cubic-bezier(.3,1.1,.4,1),box-shadow .22s,translate .2s}.ot-sw-on,.ot-sw-off{transition:opacity .18s,scale .34s var(--ck-spring),rotate .34s var(--ck-spring)}.ot-ck[data-track] .ot-ck-item:active .ot-ck-in:not(:disabled){scale:1}.ot-ck[data-track]:not([data-track=power],[data-track=rocker],[data-track=words]) .ot-ck-item:active:not([data-off]) .ot-sw{--sw-grow:calc(var(--ck-b)*.2)}[data-down] .ot-ck-charge::before{transition:scale var(--ck-hold,.8s) linear}.ot-ck[data-theme-switch]:not([data-live]) :is(.ot-ck-in,.ot-sw-thumb,.ot-sw-thumb *,.ot-sw-scene *){transition:none}}
@media(forced-colors:active){.ot-sw-thumb{background:ButtonText!important;forced-color-adjust:none}}"#;

const WORDS: &str = r#".ot-sw-in{align-self:center;color:var(--ck-ink);font-size:calc(var(--ck-b)*.42);font-weight:700;letter-spacing:.02em;line-height:1;text-align:center;white-space:nowrap;pointer-events:none}.ot-sw-in[data-side=off]{padding-inline:calc(var(--sw-t) + var(--sw-pad)*3) calc(var(--sw-pad)*4)}.ot-sw-in[data-side=on]{padding-inline:calc(var(--sw-pad)*4) calc(var(--sw-t) + var(--sw-pad)*3);color:var(--ck-on);opacity:0;translate:-.35em 0}.ot-ck-in:checked~.ot-sw-in[data-side=on]{opacity:1;translate:none}.ot-ck-in:checked~.ot-sw-in[data-side=off]{opacity:0;translate:.35em 0}
.ot-sw-side{align-self:center;color:var(--ck-dim);font-weight:500}.ot-ck-item:has(.ot-ck-in:not(:checked)) .ot-sw-side[data-side=off],.ot-ck-item:has(.ot-ck-in:checked) .ot-sw-side[data-side=on]{color:var(--ck-ink);font-weight:600}@media(prefers-reduced-motion:no-preference){.ot-sw-in{transition:opacity .2s,translate .3s var(--ck-spring),color .2s}.ot-sw-side{transition:color .2s}}"#;

const FORMS: [&str; 8] = [
    r#".ot-ck[data-track=slim] .ot-sw>.ot-ck-in,.ot-ck[data-track=slim] .ot-sw>.ot-ck-fx{inset:22% 2%;width:96%;height:56%}.ot-ck[data-track=slim]{--sw-pad:0px;--sw-t:calc(var(--ck-b)*.92)}.ot-ck[data-track=slim] .ot-sw-thumb{top:4%}.ot-ck[data-track=slim] .ot-sw>.ot-ck-in:checked{background:color-mix(in oklab,var(--ck-h) 42%,var(--ck-p))}.ot-ck[data-track=slim]:not([data-paint],[data-skin]) .ot-ck-in:checked~.ot-sw-thumb{background:var(--ck-fill);color:var(--ck-on);box-shadow:0 1px 3px rgb(0 0 0/.3),0 0 0 .3rem var(--ck-tint)}"#,
    r#".ot-ck[data-track=line] .ot-sw>.ot-ck-in,.ot-ck[data-track=line] .ot-sw>.ot-ck-fx{inset:44% 0;width:100%;height:12%;box-shadow:none}.ot-ck[data-track=line]{--sw-pad:0px;--sw-t:calc(var(--ck-b)*.68)}.ot-ck[data-track=line] .ot-sw-thumb{top:16%;background:var(--ck-p);box-shadow:inset 0 0 0 2px var(--ck-edge)}.ot-ck[data-track=line] .ot-ck-in:checked~.ot-sw-thumb{background:var(--ck-fill);box-shadow:0 0 0 .3rem var(--ck-tint);color:var(--ck-on)}"#,
    r#".ot-ck[data-track=block]:not([data-round]){--ck-r:.42em}.ot-ck[data-track=block]{--sw-w:calc(var(--ck-b)*2.05)}.ot-ck[data-track=block] .ot-sw-thumb{width:calc(var(--sw-t)*1.12 + var(--sw-grow))}.ot-ck[data-track=block] .ot-ck-in:checked~.ot-sw-thumb{inset-inline-start:calc(100% - var(--sw-t)*1.12 - var(--sw-grow) - var(--sw-pad))}.ot-ck[data-track=block] .ot-ck-in:not(:checked)~.ot-sw-thumb{color:#78716c}.ot-ck[data-track=block] .ot-sw-thumb::after{content:"";width:34%;height:42%;border-inline:1.5px solid currentColor;opacity:.4;grid-area:1/1}.ot-ck[data-track=block] .ot-sw-thumb:has(*)::after{display:none}"#,
    r#".ot-ck[data-track=inset]{--sw-w:calc(var(--ck-b)*2);--sw-pad:calc(var(--ck-b)*.16)}.ot-ck[data-track=inset]:not([data-skin],[data-paint]) .ot-sw>.ot-ck-in{box-shadow:inset 0 .2em .45em rgb(0 0 0/.3),inset 0 0 0 1px rgb(0 0 0/.08),0 1px 0 rgb(255 255 255/.35)}.ot-ck[data-track=inset] .ot-sw-thumb{background:linear-gradient(180deg,#fff,#d6d3d1);box-shadow:0 .2em .4em rgb(0 0 0/.4),inset 0 1px 0 #fff}.ot-ck[data-track=inset] .ot-sw-thumb::before{content:"";grid-area:1/1;width:56%;height:56%;border-radius:inherit;background:linear-gradient(180deg,#d6d3d1,#fff)}.ot-ck[data-track=inset] .ot-ck-in:checked~.ot-sw-thumb{background:linear-gradient(180deg,#fff,#d6d3d1)}.ot-ck[data-track=inset] .ot-sw-thumb:has(*)::before{display:none}"#,
    r#".ot-ck[data-track=rocker]:not([data-round]){--ck-r:.45em}.ot-ck[data-track=rocker]{--sw-k:1.34;--sw-w:calc(var(--ck-b)*1.9)}.ot-ck[data-track=rocker] .ot-sw{grid-template:100%/1fr 1fr}.ot-ck[data-track=rocker] .ot-sw>.ot-ck-in{background:#292524;box-shadow:inset 0 0 0 1px #0c0a09,0 1px 0 rgb(255 255 255/.25)}.ot-ck[data-track=rocker] .ot-sw-thumb{inset:3px;width:auto;height:auto;border-radius:calc(var(--ck-r) - 3px);background:linear-gradient(90deg,#1c1917,#44403c 52%,#78716c);box-shadow:inset 3px 0 5px #0c0a09,inset -2px 0 1px #a8a29e}.ot-ck[data-track=rocker] .ot-ck-in:checked~.ot-sw-thumb{inset:3px;background:linear-gradient(270deg,color-mix(in oklab,var(--ck-h) 62%,#000),var(--ck-fill) 52%,color-mix(in oklab,var(--ck-h) 78%,#fff));box-shadow:inset -3px 0 5px color-mix(in oklab,var(--ck-h) 30%,#000),inset 2px 0 1px color-mix(in oklab,var(--ck-h) 40%,#fff),0 0 18px -3px var(--ck-h)}
.ot-ck[data-track=rocker][data-hue=ink]{--ck-h:#f97316;--ck-fill:#ea580c}.ot-ck[data-track=rocker] .ot-sw-in{z-index:2;padding:0;color:#fff;font-size:calc(var(--ck-b)*.4);opacity:.45;translate:none}.ot-ck[data-track=rocker] .ot-sw-in[data-side=off]{grid-area:1/1;opacity:.95}.ot-ck[data-track=rocker] .ot-sw-in[data-side=on]{grid-area:1/2}.ot-ck[data-track=rocker] .ot-ck-in:checked~.ot-sw-in{translate:none;opacity:.5}.ot-ck[data-track=rocker] .ot-ck-in:checked~.ot-sw-in[data-side=on]{opacity:1;text-shadow:0 0 8px #fff}"#,
    r#".ot-ck[data-track=power]{--sw-k:1.8;--sw-w:var(--ck-b)}.ot-ck[data-track=power] .ot-ck-item{align-items:center}.ot-ck[data-track=power] .ot-sw{margin-top:0}.ot-ck[data-track=power] .ot-sw>.ot-ck-in:not(:checked){background:var(--ck-p);box-shadow:inset 0 0 0 1px var(--ck-line),0 4px 10px -4px var(--ck-shade)}.ot-ck[data-track=power] .ot-sw-thumb,.ot-ck[data-track=power] .ot-ck-in:checked~.ot-sw-thumb{inset:0;width:auto;height:auto;background:none;box-shadow:none;color:var(--ck-dim)}.ot-ck[data-track=power] .ot-ck-in:checked~.ot-sw-thumb{color:var(--ck-on)}
.ot-ck[data-track=power] .ot-sw-thumb>svg{width:52%;height:52%;fill:none;stroke:currentColor;stroke-width:2.2;stroke-linecap:round}.ot-ck[data-track=power] .ot-sw-thumb path:last-child{stroke-dasharray:38;stroke-dashoffset:0;transform-origin:50% 50%}.ot-ck[data-track=power] .ot-sw>.ot-ck-in:checked{box-shadow:inset 0 1px 0 rgb(255 255 255/.3),0 0 0 .3em var(--ck-tint),0 0 1.8em -.2em var(--ck-h)}@keyframes ot-sw-boot{from{stroke-dashoffset:38;rotate:-120deg}}@media(prefers-reduced-motion:no-preference){.ot-ck[data-track=power] .ot-ck-item:active .ot-sw{scale:.92}.ot-ck[data-track=power] .ot-sw{transition:scale .35s var(--ck-spring)}[data-live][data-track=power] .ot-ck-in:checked~.ot-sw-thumb path:last-child{animation:ot-sw-boot .6s cubic-bezier(.3,.9,.3,1)}}"#,
    r#".ot-ck[data-track=sky]{--sw-w:calc(var(--ck-b)*2)}.ot-ck[data-track=sky] .ot-sw>.ot-ck-in{background:linear-gradient(180deg,#38bdf8,#7dd3fc);box-shadow:inset 0 2px 5px rgb(2 60 100/.4)}.ot-ck[data-track=sky] .ot-sw>.ot-ck-in:checked{background:linear-gradient(180deg,#1e1b4b,#3730a3);box-shadow:inset 0 2px 6px rgb(0 0 0/.6),0 0 0 1px rgb(255 255 255/.12)}.ot-sw-scene{position:absolute;inset:0;overflow:hidden;border-radius:var(--ck-r);pointer-events:none}.ot-sw-scene svg{display:block;width:100%;height:100%}.ot-sw-clouds{fill:#fff}.ot-sw-stars{fill:#fff;opacity:0;transform:translateY(-14px)}.ot-ck-in:checked~.ot-sw-scene .ot-sw-clouds{opacity:0;transform:translateY(18px)}.ot-ck-in:checked~.ot-sw-scene .ot-sw-stars{opacity:1;transform:none}
.ot-ck[data-track=sky] .ot-sw-thumb{background:radial-gradient(circle at 35% 30%,#fef08a,#facc15 60%,#f59e0b);box-shadow:0 0 0 .22em rgb(255 255 255/.28),0 0 1em rgb(253 224 71/.9)}.ot-ck[data-track=sky] .ot-ck-in:checked~.ot-sw-thumb{background:radial-gradient(circle at 66% 30%,#a8a29e 0 12%,transparent 13%),radial-gradient(circle at 34% 58%,#a8a29e 0 17%,transparent 18%),radial-gradient(circle at 70% 72%,#a8a29e 0 9%,transparent 10%),#e7e5e4;box-shadow:0 0 0 .22em rgb(255 255 255/.12),0 0 .9em rgb(226 232 240/.55);rotate:-40deg}@keyframes ot-sw-star{50%{opacity:.25}}@media(prefers-reduced-motion:no-preference){.ot-sw-clouds,.ot-sw-stars{transition:transform .55s cubic-bezier(.3,1.1,.4,1),opacity .35s}.ot-ck-in:checked~.ot-sw-scene circle:nth-child(odd){animation:ot-sw-star 2.6s ease-in-out infinite}.ot-ck-in:checked~.ot-sw-scene circle:nth-child(even){animation:ot-sw-star 3.4s ease-in-out .8s infinite}}"#,
    r#".ot-ck[data-track=words]{--sw-k:1.5;--sw-pad:.2rem}.ot-ck[data-track=words] .ot-ck-item{align-items:center}.ot-ck[data-track=words] .ot-sw{grid-template:100%/1fr 1fr;margin-top:0}.ot-ck[data-track=words]:not([data-skin],[data-paint]) .ot-sw>.ot-ck-in{background:color-mix(in oklab,var(--ck-ink) 9%,var(--ck-p));box-shadow:inset 0 1px 2px rgb(0 0 0/.1)}.ot-ck[data-track=words] .ot-sw-thumb{width:calc(50% - var(--sw-pad));background:var(--ck-fill)}.ot-ck[data-track=words] .ot-ck-in:checked~.ot-sw-thumb{inset-inline-start:50%;background:var(--ck-fill)}.ot-ck[data-track=words] .ot-sw-in{z-index:2;padding:0 1.05em;color:var(--ck-dim);font-size:var(--ck-f);font-weight:600;opacity:1;translate:none}.ot-ck[data-track=words] .ot-sw-in[data-side=off]{grid-area:1/1}.ot-ck[data-track=words] .ot-sw-in[data-side=on]{grid-area:1/2}.ot-ck[data-track=words] .ot-ck-in:checked~.ot-sw-in{opacity:1;translate:none}.ot-ck[data-track=words] .ot-ck-in:not(:checked)~.ot-sw-in[data-side=off],.ot-ck[data-track=words] .ot-ck-in:checked~.ot-sw-in[data-side=on]{color:var(--ck-on)}"#,
];

const MOVES: [(&str, &str); 7] = [
    ("stretch", "@keyframes ot-sw-long{45%{width:calc(var(--sw-t)*1.5);scale:1 .84}}@keyframes ot-sw-longer{45%{width:calc(var(--sw-t)*1.5);scale:1 .84}}[data-live][data-motion=stretch] .ot-ck-in:checked~.ot-sw-thumb{animation:ot-sw-long .4s ease}[data-live][data-motion=stretch] .ot-ck-in:not(:checked)~.ot-sw-thumb{animation:ot-sw-longer .4s ease}"),
    ("jelly", "@keyframes ot-sw-jelly{25%{scale:1.32 .72}50%{scale:.8 1.18}72%{scale:1.1 .94}}@keyframes ot-sw-jellied{25%{scale:1.32 .72}50%{scale:.8 1.18}72%{scale:1.1 .94}}[data-live][data-motion=jelly] .ot-ck-in:checked~.ot-sw-thumb{animation:ot-sw-jelly .6s ease}[data-live][data-motion=jelly] .ot-ck-in:not(:checked)~.ot-sw-thumb{animation:ot-sw-jellied .6s ease}"),
    ("jump", "@keyframes ot-sw-jump{45%{translate:0 -55%;scale:1.08}}@keyframes ot-sw-jumped{45%{translate:0 -55%;scale:1.08}}[data-live][data-motion=jump] .ot-ck-in:checked~.ot-sw-thumb{animation:ot-sw-jump .42s cubic-bezier(.3,.7,.4,1)}[data-live][data-motion=jump] .ot-ck-in:not(:checked)~.ot-sw-thumb{animation:ot-sw-jumped .42s cubic-bezier(.3,.7,.4,1)}"),
    ("roll", ".ot-ck[data-motion=roll] .ot-ck-in:checked~.ot-sw-thumb{rotate:360deg}"),
    ("bounce", ".ot-ck[data-track][data-motion=bounce]{--sw-time:.75s;--sw-ease:linear(0,.06 8%,.25 16%,.56 24%,1 33%,.8 41%,.74 48%,.8 55%,1 66%,.94 74%,1 83%,.985 90%,1)}"),
    ("slow", ".ot-ck[data-track][data-motion=slow]{--sw-time:.9s;--sw-ease:cubic-bezier(.6,0,.2,1)}"),
    ("none", ".ot-ck[data-motion=none] *{transition:none!important;animation:none!important}"),
];
