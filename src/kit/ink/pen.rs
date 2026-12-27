use super::Ink;

pub struct Pen<'a> {
    pub code: &'a str,
    pub bytes: &'a [u8],
    pub at: usize,
    out: Vec<(Ink, usize)>,
}

impl<'a> Pen<'a> {
    pub fn new(code: &'a str) -> Pen<'a> {
        Pen { code, bytes: code.as_bytes(), at: 0, out: Vec::with_capacity(code.len() / 5) }
    }

    pub fn byte(&self, at: usize) -> u8 {
        self.bytes.get(at).copied().unwrap_or(0)
    }

    pub fn here(&self) -> u8 {
        self.byte(self.at)
    }

    pub fn sees(&self, text: &str) -> bool {
        self.bytes[self.at..].starts_with(text.as_bytes())
    }

    pub fn put(&mut self, ink: Ink, end: usize) {
        let mut end = end.min(self.bytes.len());
        while !self.code.is_char_boundary(end) {
            end += 1;
        }
        if end <= self.at {
            return;
        }
        let from = self.at;
        self.at = end;
        if let [.., (first, start), (Ink::Plain, stop)] = self.out[..] {
            if first == ink && self.bytes[start..stop].iter().all(|byte| matches!(byte, b' ' | b'\t')) && stop == from {
                self.out.pop();
            }
        }
        match self.out.last_mut() {
            Some((last, stop)) if *last == ink => *stop = end,
            _ => self.out.push((ink, end)),
        }
    }

    pub fn step(&mut self, ink: Ink) {
        self.put(ink, self.at + 1);
    }

    pub fn blank(&mut self, end: usize) {
        let mut to = self.at;
        while to < end && matches!(self.bytes[to], b' ' | b'\t' | b'\r') {
            to += 1;
        }
        self.put(Ink::Plain, to);
    }

    pub fn seek(&self, text: &str, from: usize, end: usize) -> Option<usize> {
        let first = *text.as_bytes().first()?;
        let mut at = from;
        while at + text.len() <= end {
            if self.bytes[at] == first && self.bytes[at..].starts_with(text.as_bytes()) {
                return Some(at);
            }
            at += 1;
        }
        None
    }

    pub fn line(&self, end: usize) -> usize {
        self.bytes[self.at..end].iter().position(|byte| *byte == b'\n').map_or(end, |at| self.at + at)
    }

    pub fn word(&self, from: usize, end: usize, more: &[u8]) -> usize {
        let mut to = from;
        while to < end && (self.bytes[to].is_ascii_alphanumeric() || self.bytes[to] == b'_' || self.bytes[to] >= 0x80 || more.contains(&self.bytes[to])) {
            to += 1;
        }
        to
    }

    pub fn number(&self, end: usize) -> usize {
        let mut to = self.at;
        let plain = !(self.byte(to) == b'0' && matches!(self.byte(to + 1) | 32, b'x' | b'b' | b'o'));
        while to < end {
            let byte = self.bytes[to];
            let dot = byte == b'.' && self.byte(to + 1).is_ascii_digit() && self.byte(to.wrapping_sub(1)) != b'.';
            let sign = plain && matches!(byte, b'+' | b'-') && self.byte(to - 1) | 32 == b'e' && self.byte(to + 1).is_ascii_digit() && to > self.at;
            if !(byte.is_ascii_alphanumeric() || byte == b'_' || dot || sign) {
                break;
            }
            to += 1;
        }
        to
    }

    pub fn quoted(&self, end: usize) -> usize {
        let quote = self.here();
        let mut to = self.at + 1;
        while to < end {
            match self.bytes[to] {
                b'\\' => to += 1,
                b'\n' => return to,
                byte if byte == quote => return to + 1,
                _ => {}
            }
            to += 1;
        }
        end
    }

    pub fn next(&self, from: usize, end: usize) -> u8 {
        self.bytes[from.min(end)..end].iter().copied().find(|byte| !matches!(byte, b' ' | b'\t')).unwrap_or(0)
    }

    pub fn lines(self) -> Vec<Vec<(Ink, &'a str)>> {
        let mut all = Vec::with_capacity(self.code.len() / 24 + 1);
        let mut line = Vec::new();
        let mut from = 0;
        for (ink, end) in self.out {
            let mut rest = &self.code[from..end];
            while let Some((first, more)) = rest.split_once('\n') {
                if !first.is_empty() {
                    line.push((ink, first));
                }
                all.push(std::mem::take(&mut line));
                rest = more;
            }
            if !rest.is_empty() {
                line.push((ink, rest));
            }
            from = end;
        }
        all.push(line);
        all
    }
}
