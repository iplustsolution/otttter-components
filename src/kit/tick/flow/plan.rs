pub const ONCE: [&str; 6] = ["id", "name", "autofocus", "for", "aria-labelledby", "aria-describedby"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lane {
    pub items: Vec<usize>,
    pub rounds: usize,
    pub long: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub lanes: Vec<Lane>,
    pub sizes: Vec<f64>,
}

impl Plan {
    pub fn order(&self) -> Vec<(usize, bool)> {
        let mut seen = vec![false; self.sizes.len()];
        let mut out = Vec::new();
        for lane in &self.lanes {
            for _ in 0..lane.rounds {
                for at in &lane.items {
                    out.push((*at, seen[*at]));
                    seen[*at] = true;
                }
            }
        }
        out
    }
}

pub fn split(many: usize, rows: usize) -> Vec<Vec<usize>> {
    if many == 0 {
        return vec![Vec::new()];
    }
    if rows < 2 {
        return vec![(0..many).collect()];
    }
    (0..rows)
        .map(|row| {
            if many >= rows * 3 {
                (row..many).step_by(rows).collect()
            } else {
                (0..many).map(|at| (at + row * many.div_euclid(rows).max(1)) % many).collect()
            }
        })
        .collect()
}

pub fn stops(tag: &str, linked: bool) -> bool {
    match tag {
        "a" | "area" => linked,
        "button" | "input" | "select" | "textarea" | "summary" | "iframe" | "video" | "audio" => true,
        _ => false,
    }
}
