use super::face::shape::Shape;

const WAVE: &str = "@keyframes ot-av-wave{from{opacity:.75;scale:1}to{opacity:0;scale:1.42}}\
.ot-av-wave{opacity:0;scale:1.14}\
@media(prefers-reduced-motion:no-preference){.ot-av-wave{animation:ot-av-wave 1.9s cubic-bezier(.2,.6,.35,1) infinite}.ot-av-wave+.ot-av-wave{animation-delay:.62s}}\
@media(prefers-reduced-motion:reduce){.ot-av-wave{opacity:.4}}";

pub fn outline(shape: &Shape) -> String {
    format!(
        ".ot-av-in[data-shape={}]{{mask:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100' preserveAspectRatio='none'%3E%3Cpath d='{}'/%3E%3C/svg%3E\") center/100% 100% no-repeat}}",
        shape.name, shape.path
    )
}

pub fn css(shape: Option<&Shape>, waves: bool, tilt: bool) -> Option<String> {
    let mut text = shape.map(outline).unwrap_or_default();
    if waves {
        text += WAVE;
    }
    if tilt {
        text += &crate::kit::fx::css(&["tilt"]).unwrap_or_default();
    }
    (!text.is_empty()).then_some(text)
}
