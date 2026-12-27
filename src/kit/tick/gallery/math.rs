pub const MOST: f64 = 8.0;
pub const STEP: f64 = 1.6;
pub const SLIP: f64 = 6.0;
const RUBBER: f64 = 0.35;
const FAR: f64 = 0.22;
const FLICK: f64 = 11.0;
const GLIDE: f64 = 7.0;

pub type Point = (f64, f64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub zoom: f64,
    pub x: f64,
    pub y: f64,
}

impl Default for Seen {
    fn default() -> Self {
        Seen { zoom: 1.0, x: 0.0, y: 0.0 }
    }
}

impl Seen {
    pub fn near(&self) -> bool {
        self.zoom > 1.001
    }

    pub fn percent(&self) -> u32 {
        (self.zoom * 100.0).round() as u32
    }
}

pub fn fit(room: Point, size: Option<Point>, turned: bool, fill: bool) -> Point {
    let Some((wide, tall)) = size.filter(|(wide, tall)| *wide > 0.0 && *tall > 0.0) else {
        return room;
    };
    let (wide, tall) = if turned { (tall, wide) } else { (wide, tall) };
    let (across, down) = (room.0 / wide, room.1 / tall);
    let scale = if fill { across.max(down) } else { across.min(down) };
    (wide * scale, tall * scale)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

impl View {
    pub fn even(room: Point) -> View {
        View { left: room.0 / 2.0, right: room.0 / 2.0, top: room.1 / 2.0, bottom: room.1 / 2.0 }
    }
}

pub fn reach(zoom: f64, view: View, fitted: Point) -> (Point, Point) {
    let (wide, tall) = (fitted.0 * zoom / 2.0, fitted.1 * zoom / 2.0);
    (((view.right - wide).min(0.0), (wide - view.left).max(0.0)), ((view.bottom - tall).min(0.0), (tall - view.top).max(0.0)))
}

pub fn limit(seen: Seen, view: View, fitted: Point) -> Seen {
    let zoom = if seen.zoom.is_finite() { seen.zoom.clamp(1.0, MOST) } else { 1.0 };
    if zoom <= 1.001 {
        return Seen::default();
    }
    let (x, y) = reach(zoom, view, fitted);
    Seen { zoom, x: seen.x.clamp(x.0, x.1), y: seen.y.clamp(y.0, y.1) }
}

pub fn zoom_at(seen: Seen, zoom: f64, at: Point, view: View, fitted: Point) -> Seen {
    let zoom = zoom.clamp(1.0, MOST);
    let by = zoom / seen.zoom;
    limit(Seen { zoom, x: at.0 - (at.0 - seen.x) * by, y: at.1 - (at.1 - seen.y) * by }, view, fitted)
}

pub fn twice(seen: Seen, view: View, size: Option<Point>, fitted: Point) -> f64 {
    if seen.near() {
        return 1.0;
    }
    let real = size.map_or(0.0, |(wide, _)| wide / fitted.0.max(1.0));
    let cover = ((view.left + view.right) / fitted.0.max(1.0)).max((view.top + view.bottom) / fitted.1.max(1.0));
    real.max(cover).clamp(2.0, 4.0)
}

pub fn roll(delta: f64) -> f64 {
    (-delta.clamp(-120.0, 120.0) * 0.0032).exp()
}

pub fn rubber(past: f64, (least, most): Point) -> f64 {
    let edge = past.clamp(least, most);
    edge + (past - edge) * RUBBER
}

pub fn pan(start: Seen, by: Point, view: View, fitted: Point) -> Seen {
    let (x, y) = reach(start.zoom, view, fitted);
    Seen { zoom: start.zoom, x: rubber(start.x + by.0, x), y: rubber(start.y + by.1, y) }
}

pub fn glide(seen: Seen, step: Point, view: View, fitted: Point) -> Seen {
    limit(Seen { x: seen.x + step.0 * GLIDE, y: seen.y + step.1 * GLIDE, ..seen }, view, fitted)
}

pub fn swipe(pull: f64, step: f64, wide: f64) -> i32 {
    let far = pull.abs() > (wide * FAR).clamp(40.0, 160.0);
    let quick = step.abs() > FLICK && pull.abs() > 24.0 && step.signum() == pull.signum();
    let back = step.abs() > FLICK && step.signum() != pull.signum();
    if back || !(far || quick) {
        0
    } else if pull < 0.0 {
        1
    } else {
        -1
    }
}

pub fn apart(a: Point, b: Point) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

pub fn middle(a: Point, b: Point) -> Point {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

pub fn pinch(start: Seen, from: (Point, Point), now: (Point, Point), view: View, fitted: Point) -> Seen {
    let by = apart(now.0, now.1) / apart(from.0, from.1).max(1.0);
    let zoom = (start.zoom * by).clamp(1.0, MOST);
    let by = zoom / start.zoom;
    let (was, here) = (middle(from.0, from.1), middle(now.0, now.1));
    limit(Seen { zoom, x: here.0 - (was.0 - start.x) * by, y: here.1 - (was.1 - start.y) * by }, view, fitted)
}

pub fn step(at: usize, by: i64, many: usize, round: bool) -> Option<usize> {
    if many == 0 {
        return None;
    }
    let (at, many) = (at as i64, many as i64);
    let to = if round { (at + by).rem_euclid(many) } else { (at + by).clamp(0, many - 1) };
    (to != at).then_some(to as usize)
}
