use std::rc::Rc;

use super::group::{self, CheckGroup};
use super::seg::Bar;
use super::{part, Act, Deeds, Engine, Mind, Part, Press, Slots};
use crate::kit::choose::One;
use crate::kit::entry::Tell;
use crate::kit::form::Visuals;
use crate::kit::picks::Picks;
use crate::{Num, Nums, Strs, Visual};

props! {
    Radios [
        "horizontal", "cards", "disabled", "required",
        "tiles", "chips", "rows", "swatches", "segments", "scale", "track", "glide", "tree", "end", "hide_box", "hide_label", "full", "optional", "readonly", "lock", "loading",
        "clear", "undo", "find", "fold", "folded", "other", "results", "again", "theme", "haptic", "sound",
        "burst", "ripple", "halo", "fill",
        "glow", "neon", "aurora", "holo", "clay", "raised", "cyber", "crystal", "terminal", "sketch",
    ] {
        label: String,
        options: Strs,
        hints: Strs,
        value: String,
        hint: String,
        error: String,
        empty: String,
        page_size: Num,
        name: String,
        disabled: bool,
        label_class: String,
        hint_class: String,
        item_class: String,
        list_class: String,
        box_class: String,
        kind: String,
        loading: bool,
        values: Strs,
        icons: Visuals,
        groups: Strs,
        items: Picks,
        images: Strs,
        badges: Strs,
        details: Strs,
        dots: Strs,
        tones: Strs,
        also: Strs,
        off: Strs,
        off_why: Strs,
        only: Strs,
        columns: Num,
        tall: String,
        show: Num,
        prices: Nums,
        unit: String,
        total: String,
        other: String,
        find_text: String,
        keys: Strs,
        remember: String,
        good: String,
        warn: String,
        missing: String,
        lock: String,
        failed: String,
        mark: String,
        motion: String,
        icon: Visual,
        ends: Strs,
        best: String,
        best_text: String,
        panels: Vec<N>,
        confirm: String,
        risky: Strs,
        yes: String,
        no: String,
        answer: String,
        why: String,
        votes: Nums,
        change: Tell,
        made: Tell,
        retry: Tell,
        theme: String,
    }
}

#[derive(Default)]
pub struct Solo {
    pub confirm: Option<String>,
    risky: Option<Strs>,
    pub yes: Option<String>,
    pub no: Option<String>,
    answer: Option<String>,
    why: Option<String>,
    votes: Vec<f64>,
    best: Option<String>,
    best_text: Option<String>,
    pub ends: Vec<String>,
    pub hint_class: Option<String>,
    results: bool,
    again: bool,
    pub mark: Option<String>,
    pub bar: Option<Bar>,
}

pub trait Base<N> {
    fn split(self) -> (Radios<N>, Option<Bar>);
}

impl<N> Base<N> for Radios<N> {
    fn split(self) -> (Radios<N>, Option<Bar>) {
        (self, None)
    }
}

fn is(name: &str, one: &One) -> bool {
    name == one.value || name == one.text
}

impl Solo {
    pub fn asks(&self, one: Option<&Rc<One>>) -> bool {
        self.confirm.is_some() && self.risky.as_ref().map_or(true, |risky| one.is_some_and(|one| risky.iter().any(|name| is(name, one))))
    }

    pub fn best(&self, one: &One) -> Option<String> {
        self.best.as_ref().filter(|name| is(name, one)).map(|_| self.best_text.clone().unwrap_or_else(|| "Best choice".into()))
    }

    pub fn done(&self, picked: bool) -> bool {
        self.answer.is_some() && !self.again && picked
    }

    pub fn verdict(&self, one: &One, on: bool, picked: bool) -> Option<&'static str> {
        let right = is(self.answer.as_ref().filter(|_| picked)?, one);
        match (right, on) {
            (true, true) => Some("good"),
            (true, false) => (!self.again).then_some("shown"),
            (false, true) => Some("bad"),
            _ => None,
        }
    }

    pub fn told(&self, one: Option<&Rc<One>>, good: Option<&String>, answer: impl Fn(&str) -> String) -> Option<(&'static str, String)> {
        let right = self.answer.as_ref()?;
        let one = one?;
        let why = self.why.as_ref().map(|why| format!(" {why}")).unwrap_or_default();
        if is(right, one) {
            return Some(("good", format!("{}{why}", good.cloned().unwrap_or_else(|| "That is right.".into()))));
        }
        Some(("bad", if self.again { "Not quite. Try another one.".into() } else { format!("Not quite. The answer is {}.{why}", answer(right)) }))
    }

    pub fn share(&self, place: usize, picked: Option<usize>) -> Option<usize> {
        if self.votes.is_empty() || !self.results && picked.is_none() {
            return None;
        }
        let count = |at: usize| self.votes.get(at).copied().unwrap_or(0.0).max(0.0) + if picked == Some(at) { 1.0 } else { 0.0 };
        let all: f64 = (0..self.votes.len().max(picked.map_or(0, |at| at + 1))).map(count).sum();
        Some(if all > 0.0 { (count(place) / all * 100.0).round() as usize } else { 0 })
    }

    pub fn css(&self, uid: &str, layout: &str, glide: bool, count: usize, picked: Option<usize>) -> String {
        let mut out = String::from(ONLY);
        if self.best.is_some() {
            out.push_str(BEST);
        }
        if self.answer.is_some() {
            out.push_str(QUIZ);
        }
        if !self.votes.is_empty() {
            out.push_str(POLL);
            for (place, share) in (0..count).filter_map(|place| Some((place, self.share(place, picked)?))) {
                out.push_str(&format!(".ot-ck-{uid} [data-vote=\"{place}\"]{{--rd-share:{share}%}}"));
            }
        }
        out.push_str(match layout {
            "segments" => SEGMENTS,
            "scale" => SCALE,
            "track" => LINE,
            _ => "",
        });
        if let Some(bar) = &self.bar {
            out.push_str(&bar.css(uid, count, picked));
        }
        if matches!(layout, "segments" | "track" | "scale") {
            out.push_str(&format!(".ot-ck-{uid}{{--rd-n:{};--rd-at:{}}}", count.max(1), picked.unwrap_or(0)));
        }
        if glide && matches!(layout, "list" | "cards" | "tiles" | "chips" | "rows" | "horizontal") {
            out.push_str(&GLIDE.replace(".ot-ck-$uid", ".ot-ck.ot-ck-$uid").replace("$uid", uid));
        }
        out
    }
}

pub struct Kit {
    inner: group::Kit,
}

impl<N> Radios<N> {
    pub fn wears(&mut self) -> Option<String> {
        let motion = self.theme.take().or_else(|| self.look.has("theme").then(|| "circle".into()));
        if motion.is_some() && self.options.is_none() && self.items.is_none() && self.kind.is_none() {
            self.kind = Some("theme".into());
        }
        motion
    }
}

fn first(all: Vec<String>) -> String {
    all.into_iter().next().unwrap_or_default()
}

fn listed(one: &str) -> Vec<String> {
    if one.is_empty() { Vec::new() } else { vec![one.to_string()] }
}

impl Kit {
    pub fn new<N>(p: impl Base<N>, uid: &str) -> (Kit, Slots<N>) {
        let (mut p, bar) = p.split();
        if p.disabled == Some(true) {
            p.look.words.push("disabled");
        }
        let solo = Solo {
            confirm: p.confirm,
            risky: p.risky,
            yes: p.yes,
            no: p.no,
            answer: p.answer,
            why: p.why,
            votes: p.votes.map(|votes| votes.0).unwrap_or_default(),
            best: p.best,
            best_text: p.best_text,
            ends: p.ends.map(|ends| ends.0).unwrap_or_default(),
            hint_class: p.hint_class,
            results: p.look.has("results"),
            again: p.look.has("again"),
            mark: p.theme,
            bar,
        };
        let all = CheckGroup {
            look: p.look,
            kids: p.kids,
            label: p.label,
            options: p.options,
            hints: p.hints,
            hint: p.hint,
            error: p.error,
            empty: p.empty,
            page_size: p.page_size,
            name: p.name,
            label_class: p.label_class,
            item_class: p.item_class,
            list_class: p.list_class,
            box_class: p.box_class,
            kind: p.kind,
            loading: p.loading,
            values: p.values,
            icons: p.icons,
            groups: p.groups,
            items: p.items,
            images: p.images,
            badges: p.badges,
            details: p.details,
            dots: p.dots,
            tones: p.tones,
            also: p.also,
            off: p.off,
            off_why: p.off_why,
            only: p.only,
            columns: p.columns,
            tall: p.tall,
            show: p.show,
            prices: p.prices,
            unit: p.unit,
            total: p.total,
            other: p.other,
            find_text: p.find_text,
            keys: p.keys,
            remember: p.remember,
            good: p.good,
            warn: p.warn,
            missing: p.missing,
            lock: p.lock,
            failed: p.failed,
            mark: p.mark,
            motion: p.motion,
            icon: p.icon,
            made: p.made,
            retry: p.retry,
            change: p.change.map(|tell| crate::kit::many::lister(move |all| tell(first(all)))),
            ..CheckGroup::default()
        };
        let (inner, mut slots) = group::Kit::solo(all, uid, solo);
        slots.panels = p.panels.unwrap_or_default();
        (Kit { inner }, slots)
    }
}

impl Engine for Kit {
    type Value = String;

    fn act(&self, mind: &mut Mind, value: &String, act: &Act, press: &Press) -> Deeds<String> {
        let deeds = self.inner.act(mind, &listed(value), act, press);
        Deeds { value: deeds.value.map(first), focus: deeds.focus, hold: deeds.hold, calls: deeds.calls, later: deeds.later, tone: deeds.tone, ask: deeds.ask, bring: deeds.bring }
    }

    fn draw<N>(&self, mind: &Mind, value: &String, slots: Slots<N>) -> Part<N> {
        self.inner.draw(mind, &listed(value), slots)
    }

    fn hotkeys(&self) -> Vec<(String, Act)> {
        self.inner.hotkeys()
    }

    fn remember(&self) -> Option<String> {
        self.inner.remember()
    }

    fn save(&self, mind: &Mind, value: &String) -> String {
        self.inner.save(mind, &listed(value))
    }

    fn load(&self, mind: &mut Mind, text: &str) -> String {
        first(self.inner.load(mind, text))
    }

    fn feels(&self) -> (bool, bool) {
        self.inner.feels()
    }
}

pub fn ends<N>(ends: &[String]) -> Option<Part<N>> {
    (!ends.is_empty()).then(|| part("div", "ot-rd-ends").all(ends.iter().map(|end| part("span", "").say(end.clone()))))
}

const ONLY: &str = r#".ot-ck-in[type=radio],.ot-ck-in[type=radio]~*{--ck-t0:"( )";--ck-t1:"(•)";--ck-wobble:52% 48% 55% 45%/48% 55% 45% 52%}.ot-ck-stem{flex:1;font-weight:600}.ot-ck-list[data-tree] .ot-ck-stem{display:flex;align-items:center;min-height:1.75rem}"#;

const BEST: &str = r#".ot-ck-item[data-best]:is([data-as=card],[data-as=tile]){box-shadow:inset 0 0 0 1px color-mix(in oklab,var(--ck-h) 45%,var(--ck-line))}.ot-ck-list:is([data-list=cards],[data-list=tiles]):has(>.ot-ck-item>.ot-rd-best){margin-top:.4rem}.ot-rd-best{border-radius:99px;background:linear-gradient(100deg,color-mix(in oklab,var(--ck-h) 82%,#fff),var(--ck-fill));color:var(--ck-on);font-size:.72em;font-weight:700;line-height:1.7;padding:0 .75em;white-space:nowrap}.ot-ck-item:is([data-as=card],[data-as=tile])>.ot-rd-best{position:absolute;z-index:2;top:-.85em;inset-inline-start:1.3em;box-shadow:0 5px 12px -5px var(--ck-h)}.ot-ck-item[data-as=tile]>.ot-rd-best{inset-inline-start:50%;translate:-50% 0}.ot-ck-item[data-as=segment]>.ot-rd-best{display:none}
@keyframes ot-rd-shine{to{background-position:-200% 0}}@media(prefers-reduced-motion:no-preference){.ot-rd-best{background:linear-gradient(100deg,transparent 40%,rgb(255 255 255/.5) 50%,transparent 60%) 200% 0/200% 100%,var(--ck-fill);animation:ot-rd-shine 4s ease-in-out infinite}}"#;

const QUIZ: &str = r#".ot-ck-item[data-verdict=good],.ot-ck-item[data-verdict=shown]{--ck-h:#10b981;--ck-fill:#047857;--ck-tint:rgb(16 185 129/.13);--ck-deep:var(--ck-ok);--ck-on:#fff}.ot-ck-item[data-verdict=bad]{--ck-h:#ef4444;--ck-fill:#dc2626;--ck-tint:rgb(239 68 68/.12);--ck-on:#fff}.ot-ck-item[data-verdict][data-off]>*{opacity:1}.ot-ck-item[data-verdict=shown]:is([data-as=card],[data-as=tile]){box-shadow:inset 0 0 0 1.5px var(--ck-h)}.ot-ck-item[data-verdict=shown] .ot-ck-in{box-shadow:inset 0 0 0 1.5px var(--ck-h)}.ot-ck-item[data-verdict=shown] .ot-ck-name{color:var(--ck-ok)}
@media(prefers-reduced-motion:no-preference){[data-live] .ot-ck-list>.ot-ck-item[data-verdict=bad]{animation:ot-ck-odd .38s}[data-live] .ot-ck-list>.ot-ck-item[data-verdict=good]{animation:ot-ck-nod .5s var(--ck-spring)}}@keyframes ot-ck-nod{40%{scale:1.03}}"#;

const POLL: &str = r#".ot-ck-item[data-vote]{isolation:isolate;overflow:hidden}.ot-ck-item[data-vote]::before{content:"";position:absolute;z-index:-1;inset:0;width:var(--rd-share,0%);border-radius:inherit;background:color-mix(in oklab,var(--ck-h) 15%,transparent)}.ot-ck-item[data-as=plain][data-vote]{padding:.6em .8em;border-radius:.8em;background:var(--ck-wash)}@keyframes ot-rd-grow{from{width:0}}@media(prefers-reduced-motion:no-preference){.ot-ck-item[data-vote]::before{animation:ot-rd-grow .9s cubic-bezier(.2,.9,.25,1) both}.ot-ck-item[data-vote]>.ot-ck-detail{animation:ot-ck-pop .4s var(--ck-spring) .15s both}}"#;

const SEGMENTS: &str = r#".ot-ck-list[data-list=segments]{isolation:isolate;gap:0;grid-template-columns:repeat(var(--rd-n),minmax(0,1fr));padding:.25rem;border-radius:calc(var(--rd-r) + .25rem);background:var(--ck-wash);box-shadow:inset 0 1px 2px rgb(0 0 0/.05)}.ot-ck{--rd-r:.7rem}.ot-ck[data-round=full]{--rd-r:.7rem}.ot-ck-list[data-list=segments]::before{content:"";position:absolute;z-index:0;top:.25rem;bottom:.25rem;inset-inline-start:.25rem;width:calc((100% - .5rem)/var(--rd-n));border-radius:var(--rd-r);background:var(--ck-p);box-shadow:0 0 0 1px var(--ck-line),0 2px 6px -2px var(--ck-shade);translate:calc(var(--rd-at)*100%) 0;opacity:0}.ot-ck-list[data-list=segments]:dir(rtl)::before{translate:calc(var(--rd-at)*-100%) 0}.ot-ck-list[data-list=segments]:has(.ot-ck-in:checked)::before{opacity:1}
.ot-ck[data-hue]:not([data-hue=ink]) .ot-ck-list[data-list=segments]::before{background:var(--ck-fill);box-shadow:0 6px 14px -8px var(--ck-h)}.ot-ck-item[data-as=segment]{display:flex;z-index:1;align-items:center;justify-content:center;gap:.45em;min-height:2.3em;padding:.35em .6em;border-radius:var(--rd-r);color:var(--ck-dim);text-align:center}.ot-ck-item[data-as=segment]>*{flex:0 1 auto}.ot-ck-item[data-as=segment]>.ot-ck-detail{margin:0;padding:0;font-size:.86em}.ot-ck-item[data-as=segment]:hover{color:var(--ck-ink)}.ot-ck-item[data-as=segment]>.ot-ck-face{color:inherit}.ot-ck-item[data-as=segment]>.ot-ck-box{position:static;isolation:auto;width:0;height:0;margin:0 -.45em 0 0}.ot-ck-item[data-as=segment]>.ot-ck-box>*{display:none}.ot-ck-item[data-as=segment] .ot-ck-in{position:absolute;inset:0;display:block;border-radius:inherit;opacity:0}.ot-ck-item[data-as=segment]:has(.ot-ck-in:checked){color:var(--ck-ink)}.ot-ck[data-hue]:not([data-hue=ink]) .ot-ck-item[data-as=segment]:has(.ot-ck-in:checked),.ot-ck[data-hue]:not([data-hue=ink]) .ot-ck-item[data-as=segment]:has(.ot-ck-in:checked) :is(.ot-ck-hint,.ot-ck-detail){color:var(--ck-on)}.ot-ck-item[data-as=segment]:has(.ot-ck-in:focus-visible){outline:2px solid var(--ck-h);outline-offset:1px}
@container(max-width:24rem){.ot-ck-list[data-list=segments] .ot-ck-item{font-size:.92em;padding-inline:.3em}.ot-ck-list[data-list=segments]:has(>:nth-child(4)) .ot-ck-face{display:none}}@media(prefers-reduced-motion:no-preference){.ot-ck-list[data-list=segments]::before{transition:translate .42s var(--ck-spring),opacity .2s}.ot-ck-item[data-as=segment]{transition:color .2s}.ot-ck-item[data-as=segment]:active>*{scale:.95}.ot-ck-item[data-as=segment]>*{transition:scale .3s var(--ck-spring)}[data-live] .ot-ck-list[data-list=segments]>*{animation:none}}"#;

const SCALE: &str = r#".ot-ck-list[data-list=scale]{gap:.4rem;grid-template-columns:repeat(var(--rd-n),minmax(0,1fr))}.ot-ck-item[data-as=step]{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:.2em;min-height:2.9em;padding:.4em .2em;border-radius:.75em;background:var(--ck-p);box-shadow:inset 0 0 0 1px var(--ck-line);font-variant-numeric:tabular-nums;text-align:center}.ot-ck-item[data-as=step]>.ot-ck-face{font-size:1.7em;filter:grayscale(1) opacity(.65)}.ot-ck-item[data-as=step]:is(:hover,:has(.ot-ck-in:checked))>.ot-ck-face{filter:none}.ot-ck-item[data-as=step]>.ot-ck-box{position:static;isolation:auto;width:0;height:0;margin:0 0 -.2em}.ot-ck-item[data-as=step]>.ot-ck-box>*{display:none}.ot-ck-item[data-as=step] .ot-ck-in{position:absolute;inset:0;display:block;border-radius:inherit;opacity:0}
.ot-ck-item[data-as=step]:hover{box-shadow:inset 0 0 0 1.5px var(--ck-h);background:var(--ck-tint)}.ot-ck-item[data-as=step]:has(.ot-ck-in:checked){background:var(--ck-fill);box-shadow:0 10px 18px -12px var(--ck-h);color:var(--ck-on)}.ot-ck-item[data-as=step]:has(>.ot-ck-face):has(.ot-ck-in:checked){background:var(--ck-tint);box-shadow:inset 0 0 0 1.5px var(--ck-h);color:var(--ck-ink)}.ot-ck-item[data-as=step]:has(.ot-ck-in:focus-visible){outline:2px solid var(--ck-h);outline-offset:2px}.ot-rd-ends{display:flex;justify-content:space-between;gap:1rem;margin-top:-.25rem;color:var(--ck-dim);font-size:.8125rem}.ot-rd-ends>:last-child{text-align:end}
@container(max-width:26rem){.ot-ck-list[data-list=scale]:has(>:nth-child(8)){grid-template-columns:repeat(6,minmax(0,1fr))}}@media(prefers-reduced-motion:no-preference){.ot-ck-item[data-as=step]{transition:background-color .18s,box-shadow .2s,color .18s,scale .32s var(--ck-spring),translate .32s var(--ck-spring)}.ot-ck-item[data-as=step]:hover{translate:0 -2px}.ot-ck-item[data-as=step]:active{scale:.92}.ot-ck-item[data-as=step]>.ot-ck-face{transition:filter .2s,scale .35s var(--ck-spring)}.ot-ck-item[data-as=step]:has(.ot-ck-in:checked)>.ot-ck-face{scale:1.18}[data-live] .ot-ck-list[data-list=scale]>*{animation:none}}"#;

const LINE: &str = r#".ot-ck-list[data-list=track]{--rd-run:calc((100% - 100%/var(--rd-n))*var(--rd-at)/max(1,var(--rd-n) - 1));gap:0;grid-template-columns:repeat(var(--rd-n),minmax(0,1fr));isolation:isolate}.ot-ck-list[data-list=track]::before,.ot-ck-list[data-list=track]::after{content:"";position:absolute;z-index:-1;top:calc(var(--ck-b)/2 - 1.5px);inset-inline-start:calc(50%/var(--rd-n));height:3px;border-radius:9px}.ot-ck-list[data-list=track]::before{width:calc(100% - 100%/var(--rd-n));background:var(--ck-line)}.ot-ck-list[data-list=track]::after{width:var(--rd-run);background:var(--ck-fill)}
.ot-ck-item[data-as=stop]{display:flex;flex-direction:column;align-items:center;gap:.55em;padding:0 .35em;text-align:center}.ot-ck-item[data-as=stop]>.ot-ck-box{margin:0}.ot-ck-item[data-as=stop]>.ot-ck-box::before{content:"";grid-area:1/1;border-radius:50%;background:var(--ck-p)}.ot-ck-item[data-as=stop]>.ot-ck-detail{margin:0;padding:0;white-space:normal}.ot-ck-item[data-as=stop][data-past] .ot-ck-in{background:var(--ck-fill);box-shadow:none}
@media(prefers-reduced-motion:no-preference){.ot-ck-list[data-list=track]::after{transition:width .5s cubic-bezier(.3,1.1,.4,1)}[data-live] .ot-ck-list[data-list=track]>*{animation:none}}"#;

const GLIDE: &str = r#"@supports(anchor-name:--a){.ot-ck-$uid .ot-ck-item:has(.ot-ck-in:checked){anchor-name:--rd-$uid;background:none;box-shadow:none}.ot-ck-$uid .ot-ck-list:not(.ot-ck-list .ot-ck-list){isolation:isolate}.ot-ck-$uid .ot-ck-list:not(.ot-ck-list .ot-ck-list)::after{content:"";position:absolute;position-anchor:--rd-$uid;z-index:-1;top:anchor(top);left:anchor(left);width:anchor-size(width);height:anchor-size(height);border-radius:1.1em;background:color-mix(in oklab,var(--ck-h) 9%,var(--ck-p));box-shadow:inset 0 0 0 1.5px var(--ck-h),0 14px 28px -22px var(--ck-h);pointer-events:none;opacity:0}.ot-ck-$uid .ot-ck-list:not(.ot-ck-list .ot-ck-list):has(.ot-ck-in:checked)::after{opacity:1}.ot-ck-$uid .ot-ck-list[data-list=chips]::after{border-radius:99px!important;background:var(--ck-fill)!important}.ot-ck-$uid .ot-ck-list[data-list=rows]::after{border-radius:0!important;background:var(--ck-tint)!important;box-shadow:inset 3px 0 0 var(--ck-h)!important}.ot-ck-$uid .ot-ck-list:is([data-list=list],[data-list=horizontal])::after{margin:-.45em -.7em;padding:.45em .7em;box-sizing:content-box;border-radius:.7em!important;box-shadow:none!important;background:var(--ck-tint)!important}.ot-ck-$uid .ot-ck-list[data-list=rows]{overflow:visible}
@media(prefers-reduced-motion:no-preference){.ot-ck-$uid:is([data-live],:hover,:focus-within) .ot-ck-list:not(.ot-ck-list .ot-ck-list)::after{transition:top .42s cubic-bezier(.3,1.25,.4,1),left .42s cubic-bezier(.3,1.25,.4,1),width .36s,height .36s,opacity .2s}}}"#;
