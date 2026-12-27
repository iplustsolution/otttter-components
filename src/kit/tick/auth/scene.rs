use super::super::{part, Kid, Part};

pub const BACKDROPS: [&str; 7] = ["aurora", "mesh", "beams", "grid", "stars", "waves", "dots"];

const WAVES: &str = r#"<svg viewBox="0 0 2400 320" preserveAspectRatio="none" aria-hidden="true"><path d="M0 170Q150 90 300 170T600 170T900 170T1200 170T1500 170T1800 170T2100 170T2400 170V320H0z"/><path d="M0 200Q200 130 400 200T800 200T1200 200T1600 200T2000 200T2400 200V320H0z"/><path d="M0 240Q150 190 300 240T600 240T900 240T1200 240T1500 240T1800 240T2100 240T2400 240V320H0z"/></svg>"#;

const PET: &str = r##"<svg viewBox="0 0 160 108" aria-hidden="true">
<svg x="0" y="0" width="160" height="96" viewBox="0 0 160 96" aria-hidden="true"><g class="ot-au-head">
<g class="ot-au-ear"><circle cx="35" cy="39" r="11" fill="#5b3a24"/><circle cx="35.5" cy="40" r="5.6" fill="#b98560"/></g>
<g class="ot-au-ear ot-au-far"><circle cx="125" cy="39" r="11" fill="#5b3a24"/><circle cx="124.5" cy="40" r="5.6" fill="#b98560"/></g>
<path d="M80 9c31 0 52 19 54 48 1.3 18-1 56-1 56H27s-2.3-38-1-56C28 28 49 9 80 9z" fill="#7d5236"/>
<path d="M80 9c31 0 52 19 54 48C124 36 104 27 80 27S36 36 26 57C28 28 49 9 80 9z" fill="#8f6143"/>
<path d="M80 54c9 0 13-5 22-3 12 2.6 18 14 18 28 0 12-3 34-3 34H43s-3-22-3-34c0-14 6-25.4 18-28 9-2 13 3 22 3z" fill="#f3e2cd"/>
<g class="ot-au-blush"><ellipse cx="48" cy="72" rx="7" ry="4.2" fill="#f08a6b"/><ellipse cx="112" cy="72" rx="7" ry="4.2" fill="#f08a6b"/></g>
<g class="ot-au-hair" stroke="#c9ab8b" stroke-width="1.7" stroke-linecap="round" fill="none"><path d="M50 78l-23-3M50 83l-22 3M110 78l23-3M110 83l22 3"/></g>
<g class="ot-au-eyes"><g class="ot-au-lid"><ellipse cx="56" cy="50" rx="6.6" ry="7.6" fill="#21150d"/><circle cx="58.4" cy="47" r="2.3" fill="#fff"/></g><g class="ot-au-lid"><ellipse cx="104" cy="50" rx="6.6" ry="7.6" fill="#21150d"/><circle cx="106.4" cy="47" r="2.3" fill="#fff"/></g></g>
<path class="ot-au-glad" d="M48 52q8-9.5 16 0M96 52q8-9.5 16 0" fill="none" stroke="#21150d" stroke-width="3.6" stroke-linecap="round"/>
<path class="ot-au-brow" d="M47 40q7-6 15-6M113 40q-7-6-15-6" fill="none" stroke="#4a2e1b" stroke-width="3" stroke-linecap="round"/>
<path d="M70.5 61.5q9.5-4 19 0c2 6-4.5 12.5-9.5 12.5s-11.5-6.5-9.5-12.5z" fill="#2e1b10"/><ellipse cx="77" cy="63.3" rx="3.2" ry="1.3" fill="#fff" opacity=".35"/>
<path class="ot-au-calm" d="M80 74v4m0 0q-6 7-12 2m12-2q6 7 12 2" fill="none" stroke="#5b3a24" stroke-width="2.4" stroke-linecap="round"/>
<path class="ot-au-smile" d="M68 78q12 5 24 0c0 9-5.5 14-12 14s-12-5-12-14z" fill="#8c2f2a"/>
<path class="ot-au-frown" d="M70 87q10-9 20 0" fill="none" stroke="#5b3a24" stroke-width="2.6" stroke-linecap="round"/>
</g><rect class="ot-au-arm" x="24" y="94" width="24" height="90" rx="12" fill="#6b442c"/><rect class="ot-au-arm ot-au-far" x="112" y="94" width="24" height="90" rx="12" fill="#6b442c"/></svg>
<g class="ot-au-paw"><rect x="19.5" y="83.5" width="33" height="24" rx="12" fill="#94664a" stroke="#6b442c" stroke-width="1.2"/><path d="M31 98v6.5M41 98v6.5" stroke="#5b3a24" stroke-width="2.2" stroke-linecap="round"/></g>
<g class="ot-au-paw ot-au-far"><rect x="107.5" y="83.5" width="33" height="24" rx="12" fill="#94664a" stroke="#6b442c" stroke-width="1.2"/><path d="M119 98v6.5M129 98v6.5" stroke="#5b3a24" stroke-width="2.2" stroke-linecap="round"/></g></svg>"##;

pub fn pet<N>() -> Part<N> {
    part("div", "ot-au-pet").key("pet").set("aria-hidden", "true").add(Kid::Draw(PET.replace('\n', "")))
}

pub fn backdrop<N>(name: &str) -> Part<N> {
    let scene = part("div", "ot-au-scene").key("scene").set("aria-hidden", "true").set("data-scene", name);
    match name {
        "waves" => scene.add(Kid::Draw(WAVES.into())),
        _ => scene.all((0..3).map(|_| part("i", ""))),
    }
}
