use crate::kit::dot::Since;
use crate::kit::sections::epoch_ms;

pub const SHORT: [&str; 4] = ["d", "h", "m", "s"];

fn zoned(text: &str) -> bool {
    let clock = text.split_once(['T', ' ']).map_or("", |(_, clock)| clock);
    clock.ends_with('Z') || clock.contains(['+', '-'])
}

const OFFSET: f64 = 1e12;

pub fn moment(when: &Since, wall: &dyn Fn(f64) -> String) -> Option<f64> {
    match when {
        Since::At(at) => at.is_finite().then_some(*at),
        Since::Text(text) => {
            let text = text.trim().replace('z', "Z");
            let at = epoch_ms(&text)?;
            if zoned(&text) {
                return Some(at);
            }
            let ahead = |then: f64| epoch_ms(&wall(then)).map_or(0.0, |here| ((here - then) / 60_000.0).round() * 60_000.0);
            Some(at - ahead(at - ahead(at)))
        }
    }
}

pub fn settled(when: &Since, wall: &dyn Fn(f64) -> String, behind: f64) -> Option<f64> {
    let at = moment(when, wall)?;
    Some(if behind > 0.0 && at < OFFSET && matches!(when, Since::At(_)) { at / 1000.0 + behind } else { at })
}

pub fn seconds(left: f64) -> u64 {
    (left.max(0.0) / 1000.0).ceil() as u64
}

pub fn wake(left: f64) -> Option<u32> {
    if left <= 0.0 {
        return None;
    }
    let rest = left % 1000.0;
    Some(if rest > 0.0 { rest.ceil() as u32 } else { 1000 })
}

pub fn parts(seconds: u64) -> [u64; 4] {
    [seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60, seconds % 60]
}

pub fn said(seconds: u64, say: &dyn Fn(&str) -> String) -> String {
    let [days, hours, minutes, _] = parts(seconds);
    let one = |count: u64, single: &str, many: &str| (count > 0).then(|| format!("{count} {}", say(if count == 1 { single } else { many })));
    let all: Vec<String> = [one(days, "day", "days"), one(hours, "hour", "hours"), one(minutes, "minute", "minutes")].into_iter().flatten().collect();
    match all.as_slice() {
        [] => say("Less than a minute left"),
        all => format!("{}: {}", say("Time left"), all.join(", ")),
    }
}

pub fn brief(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
