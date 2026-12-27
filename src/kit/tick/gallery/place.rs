use std::ops::{Add, Mul, Sub};

const GOLD: f64 = 1.618_033_988_75;
const HEX: f64 = 1.154_700_538;
const LAST: f64 = 1.25;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Long {
    pub part: f64,
    pub fixed: f64,
}

pub const fn long(part: f64, fixed: f64) -> Long {
    Long { part, fixed }
}

impl Add for Long {
    type Output = Long;
    fn add(self, other: Long) -> Long {
        long(self.part + other.part, self.fixed + other.fixed)
    }
}

impl Sub for Long {
    type Output = Long;
    fn sub(self, other: Long) -> Long {
        long(self.part - other.part, self.fixed - other.fixed)
    }
}

impl Mul<f64> for Long {
    type Output = Long;
    fn mul(self, by: f64) -> Long {
        long(self.part * by, self.fixed * by)
    }
}

impl Long {
    pub fn at(self, wide: f64) -> f64 {
        self.part * wide + self.fixed
    }

    pub fn css(self) -> String {
        let part = trim(self.part * 100.0);
        let fixed = trim(self.fixed);
        match (part.as_str(), fixed.as_str()) {
            ("0", _) => format!("{fixed}px"),
            (_, "0") => format!("{part}cqw"),
            _ if self.fixed < 0.0 => format!("calc({part}cqw - {}px)", trim(-self.fixed)),
            _ => format!("calc({part}cqw + {fixed}px)"),
        }
    }
}

fn trim(number: f64) -> String {
    let text = format!("{number:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".into() } else { text.into() }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: Long,
    pub y: Long,
    pub w: Long,
    pub h: Long,
    pub col: usize,
}

impl Rect {
    pub fn center(&self, wide: f64) -> (f64, f64) {
        (self.x.at(wide) + self.w.at(wide) / 2.0, self.y.at(wide) + self.h.at(wide) / 2.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub from: f64,
    pub rects: Vec<Rect>,
    pub tall: Long,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub ratio: f64,
    pub span: (usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub lay: &'static str,
    pub cols: usize,
    pub min: f64,
    pub gap: f64,
    pub ratio: f64,
    pub row: f64,
    pub foot: f64,
}

fn unit(cols: usize, gap: f64) -> Long {
    long(1.0, -gap * (cols as f64 - 1.0)) * (1.0 / cols as f64)
}

fn cell(at: usize, size: Long, gap: f64) -> Long {
    (size + long(0.0, gap)) * at as f64
}

fn taller(a: Long, b: Long, wide: f64) -> Long {
    if a.at(wide) >= b.at(wide) { a } else { b }
}

pub fn grid(many: usize, cols: usize, gap: f64, ratio: f64, foot: f64) -> (Vec<Rect>, Long) {
    let w = unit(cols, gap);
    let h = w * (1.0 / ratio) + long(0.0, foot);
    let rects = (0..many).map(|at| Rect { x: cell(at % cols, w, gap), y: cell(at / cols, h, gap), w, h, col: at % cols }).collect();
    (rects, cell(many.div_ceil(cols), h, gap) - long(0.0, if many == 0 { 0.0 } else { gap }))
}

pub fn masonry(pieces: &[Piece], cols: usize, gap: f64, foot: f64, wide: f64) -> (Vec<Rect>, Long) {
    let w = unit(cols, gap);
    let mut ends = vec![Long::default(); cols];
    let rects = pieces
        .iter()
        .map(|piece| {
            let col = (0..cols).fold(0, |best, col| if ends[col].at(wide) + 1.0 < ends[best].at(wide) { col } else { best });
            let h = w * (1.0 / piece.ratio) + long(0.0, foot);
            let y = ends[col];
            ends[col] = y + h + long(0.0, gap);
            Rect { x: cell(col, w, gap), y, w, h, col }
        })
        .collect();
    let tall = ends.into_iter().fold(Long::default(), |most, end| taller(end, most, wide));
    (rects, if pieces.is_empty() { tall } else { tall - long(0.0, gap) })
}

pub fn justified(pieces: &[Piece], row: f64, gap: f64, foot: f64, wide: f64) -> (Vec<Rect>, Long) {
    let mut rects = Vec::with_capacity(pieces.len());
    let mut y = Long::default();
    let mut last = long(0.0, row);
    let mut from = 0;
    while from < pieces.len() {
        let mut to = from;
        let mut sum = 0.0;
        let tall = |sum: f64, many: usize| (wide - gap * (many as f64 - 1.0)) / sum;
        let mut full = false;
        while to < pieces.len() {
            let more = sum + pieces[to].ratio;
            let height = tall(more, to + 1 - from);
            if height <= row {
                let before = if to > from { tall(sum, to - from) } else { f64::INFINITY };
                if before - row > row - height || to == from {
                    sum = more;
                    to += 1;
                }
                full = true;
                break;
            }
            sum = more;
            to += 1;
        }
        let many = to - from;
        let whole = long(1.0, -gap * (many as f64 - 1.0)) * (1.0 / sum);
        let h = if full || whole.at(wide) <= row * LAST { whole } else { last };
        last = h;
        let mut x = Long::default();
        for (col, piece) in pieces[from..to].iter().enumerate() {
            let w = h * piece.ratio;
            rects.push(Rect { x, y, w, h: h + long(0.0, foot), col });
            x = x + w + long(0.0, gap);
        }
        y = y + h + long(0.0, foot + gap);
        from = to;
    }
    (rects, if pieces.is_empty() { y } else { y - long(0.0, gap) })
}

pub fn spans(many: usize) -> Vec<(usize, usize)> {
    const TURN: [(usize, usize); 10] = [(2, 2), (1, 1), (1, 1), (2, 1), (1, 2), (1, 1), (2, 1), (1, 1), (1, 1), (1, 2)];
    (0..many).map(|at| TURN[at % TURN.len()]).collect()
}

pub fn bento(pieces: &[Piece], cols: usize, gap: f64, ratio: f64) -> (Vec<Rect>, Long) {
    let w = unit(cols, gap);
    let h = w * (1.0 / ratio);
    let mut taken: Vec<Vec<bool>> = Vec::new();
    let mut spots: Vec<(usize, usize, usize, usize)> = Vec::new();
    for piece in pieces {
        let (across, down) = (piece.span.0.clamp(1, cols), piece.span.1.max(1));
        let mut row = 0;
        loop {
            while taken.len() < row + down {
                taken.push(vec![false; cols]);
            }
            let free = |col: usize| (row..row + down).all(|r| (col..col + across).all(|c| !taken[r][c]));
            if let Some(col) = (0..=cols - across).find(|col| free(*col)) {
                for line in &mut taken[row..row + down] {
                    line[col..col + across].fill(true);
                }
                spots.push((col, row, across, down));
                break;
            }
            row += 1;
        }
    }
    let rows = taken.iter().rposition(|line| line.contains(&true)).map_or(0, |row| row + 1);
    heal(&mut spots, &mut taken, rows, cols);
    let size = |many: usize, one: Long| cell(many, one, gap) - long(0.0, gap);
    let rects = spots.into_iter().map(|(col, row, across, down)| Rect { x: cell(col, w, gap), y: cell(row, h, gap), w: size(across, w), h: size(down, h), col }).collect();
    (rects, if rows == 0 { Long::default() } else { size(rows, h) })
}

fn heal(spots: &mut [(usize, usize, usize, usize)], taken: &mut [Vec<bool>], rows: usize, cols: usize) {
    for row in 0..rows {
        for col in 0..cols {
            if taken[row][col] {
                continue;
            }
            let beside = spots.iter().position(|(x, y, across, down)| x + across == col && *y <= row && row < y + down && (*y..y + down).all(|line| !taken[line][col]));
            let above = spots.iter().position(|(x, y, across, down)| y + down == row && *x <= col && col < x + across && (*x..x + across).all(|line| !taken[row][line]));
            let after = spots.iter().position(|(x, y, _, down)| *x == col + 1 && *y <= row && row < y + down && (*y..y + down).all(|line| !taken[line][col]));
            if let Some(spot) = beside.or(after) {
                let (x, y, across, down) = spots[spot];
                spots[spot] = (x.min(col), y, across + 1, down);
                taken[y..y + down].iter_mut().for_each(|line| line[col] = true);
            } else if let Some(spot) = above {
                let (x, y, across, down) = spots[spot];
                spots[spot] = (x, y, across, down + 1);
                taken[row][x..x + across].fill(true);
            }
        }
    }
}

pub fn mosaic(many: usize, gap: f64, narrow: bool) -> (Vec<Rect>, Long) {
    let piece = |span: (usize, usize)| Piece { ratio: 1.0, span };
    let pieces: Vec<Piece> = match (many, narrow) {
        (1, _) => vec![piece((4, 2))],
        (2, _) => vec![piece((2, 2)); 2],
        (3, _) => vec![piece((3, 2)), piece((1, 1)), piece((1, 1))],
        (4, false) => vec![piece((2, 2)), piece((1, 2)), piece((1, 1)), piece((1, 1))],
        (4, true) => vec![piece((4, 3)), piece((2, 2)), piece((1, 1)), piece((1, 1))],
        (_, true) => std::iter::once(piece((4, 3))).chain(vec![piece((2, 2)); many - 1]).collect(),
        _ => std::iter::once(piece((2, 2))).chain(vec![piece((1, 1)); many - 1]).collect(),
    };
    bento(&pieces, 4, gap, if narrow { 1.25 } else { 1.2 })
}

pub fn honeycomb(many: usize, cols: usize, gap: f64) -> (Vec<Rect>, Long) {
    let w = unit(cols, gap);
    let h = w * HEX;
    let down = h * 0.75 + long(0.0, gap * 0.866);
    let mut rects = Vec::with_capacity(many);
    let (mut row, mut col) = (0, 0);
    for _ in 0..many {
        let odd = row % 2 == 1 && cols > 1;
        let shift = if odd { (w + long(0.0, gap)) * 0.5 } else { Long::default() };
        rects.push(Rect { x: cell(col, w, gap) + shift, y: down * row as f64, w, h, col });
        col += 1;
        if col >= cols - usize::from(odd) {
            (row, col) = (row + 1, 0);
        }
    }
    let tall = rects.last().map_or(Long::default(), |rect| rect.y + rect.h);
    (rects, tall)
}

pub fn spiral(many: usize, gap: f64, upright: bool) -> (Vec<Rect>, Long) {
    let tall = if upright { GOLD } else { 1.0 / GOLD };
    let (mut x, mut y, mut w, mut h) = (0.0f64, 0.0f64, 1.0f64, tall);
    let first = usize::from(upright);
    let rects = (0..many)
        .map(|at| {
            let last = at + 1 == many;
            let side = w.min(h);
            let (across, down) = if last { (w, h) } else { (side, side) };
            let spot = match (at + first) % 4 {
                0 => {
                    let spot = (x, y);
                    (x, w) = (x + across, w - across);
                    spot
                }
                1 => {
                    let spot = (x, y);
                    (y, h) = (y + down, h - down);
                    spot
                }
                2 => {
                    let spot = (x + w - across, y);
                    w -= across;
                    spot
                }
                _ => {
                    let spot = (x, y + h - down);
                    h -= down;
                    spot
                }
            };
            let edge = |start: f64| if start > 0.0005 { gap / 2.0 } else { 0.0 };
            let far = |end: f64, all: f64| if end < all - 0.0005 { gap / 2.0 } else { 0.0 };
            let (left, top) = (edge(spot.0), edge(spot.1));
            Rect {
                x: long(spot.0, left),
                y: long(spot.1, top),
                w: long(across, -left - far(spot.0 + across, 1.0)),
                h: long(down, -top - far(spot.1 + down, tall)),
                col: at,
            }
        })
        .collect();
    (rects, long(if many == 0 { 0.0 } else { tall }, 0.0))
}

fn columns(plan: &Plan) -> Vec<(f64, usize)> {
    let most = plan.cols.max(1);
    let least = if plan.lay == "honeycomb" || plan.lay == "bento" { 2.min(most) } else { 1 };
    (least..=most).map(|cols| (if cols == least { 0.0 } else { cols as f64 * plan.min + (cols as f64 - 1.0) * plan.gap }, cols)).collect()
}

fn widths(plan: &Plan) -> Vec<(f64, f64)> {
    const EDGES: [f64; 9] = [0.0, 400.0, 520.0, 660.0, 820.0, 1000.0, 1220.0, 1500.0, 1900.0];
    let gap = plan.gap;
    EDGES.iter().enumerate().map(|(at, from)| (*from, EDGES.get(at + 1).map_or(from + 200.0, |to| (from.max(280.0) + to) / 2.0) + gap)).collect()
}

pub fn sheets(plan: &Plan, pieces: &[Piece]) -> Vec<Sheet> {
    let many = pieces.len();
    let narrow = [(0.0, true), (560.0, false)];
    let made: Vec<(f64, (Vec<Rect>, Long))> = match plan.lay {
        "justified" => widths(plan).into_iter().map(|(from, wide)| (from, justified(pieces, if from < 520.0 { plan.row * 0.72 } else { plan.row }, plan.gap, plan.foot, wide))).collect(),
        "mosaic" => narrow.into_iter().map(|(from, narrow)| (from, mosaic(many, plan.gap, narrow))).collect(),
        "spiral" => narrow.into_iter().map(|(from, narrow)| (from, spiral(many, plan.gap, narrow))).collect(),
        _ => columns(plan)
            .into_iter()
            .map(|(from, cols)| {
                let wide = from.max(320.0) + plan.min / 2.0;
                let made = match plan.lay {
                    "masonry" | "parallax" => masonry(pieces, cols, plan.gap, plan.foot, wide),
                    "bento" => bento(pieces, cols, plan.gap, plan.ratio),
                    "honeycomb" => honeycomb(many, cols, plan.gap),
                    _ => grid(many, cols, plan.gap, plan.ratio, plan.foot),
                };
                (from, made)
            })
            .collect(),
    };
    let mut out: Vec<Sheet> = Vec::new();
    for (from, (rects, tall)) in made {
        if out.last().map_or(true, |last| last.rects != rects) {
            out.push(Sheet { from, rects, tall });
        }
    }
    out
}

pub fn sheet_at(sheets: &[Sheet], wide: f64) -> Option<&Sheet> {
    sheets.iter().rev().find(|sheet| sheet.from <= wide).or_else(|| sheets.first())
}

pub fn nearest(sheet: &Sheet, wide: f64, at: (f64, f64)) -> Option<usize> {
    let gap = |start: f64, long: f64, at: f64| (start - at).max(at - start - long).max(0.0);
    let far = |rect: &Rect| {
        let (x, y) = rect.center(wide);
        let out = gap(rect.x.at(wide), rect.w.at(wide), at.0).hypot(gap(rect.y.at(wide), rect.h.at(wide), at.1));
        out * 1000.0 + (x - at.0).hypot(y - at.1)
    };
    (0..sheet.rects.len()).min_by(|a, b| far(&sheet.rects[*a]).total_cmp(&far(&sheet.rects[*b])))
}
