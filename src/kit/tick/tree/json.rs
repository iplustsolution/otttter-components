use super::twig::{Kind, Twig};

const DEEPEST: usize = 200;

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

pub fn read(text: &str) -> Result<Vec<Twig>, String> {
    let mut reader = Reader { text, at: 0 };
    let whole = reader.value(String::new(), 0)?;
    reader.skip();
    if reader.at < text.len() {
        return Err(reader.wrong("Something is left after the end"));
    }
    Ok(if whole.kids.is_empty() { vec![whole] } else { whole.kids })
}

impl Reader<'_> {
    fn wrong(&self, what: &str) -> String {
        let before = &self.text[..self.at];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or_default().chars().count() + 1;
        format!("{what}, line {line}, column {column}")
    }

    fn skip(&mut self) {
        let rest = &self.text[self.at..];
        self.at += rest.len() - rest.trim_start().len();
    }

    fn peek(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }

    fn take(&mut self, wanted: char) -> bool {
        self.skip();
        let found = self.peek() == Some(wanted);
        if found {
            self.at += wanted.len_utf8();
        }
        found
    }

    fn string(&mut self) -> Result<String, String> {
        if !self.take('"') {
            return Err(self.wrong("A quote is missing"));
        }
        let mut out = String::new();
        loop {
            let Some(letter) = self.peek() else { return Err(self.wrong("The text has no end")) };
            self.at += letter.len_utf8();
            match letter {
                '"' => return Ok(out),
                '\\' => {
                    let Some(next) = self.peek() else { return Err(self.wrong("The text has no end")) };
                    self.at += next.len_utf8();
                    match next {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        'b' | 'f' => {}
                        'u' => out.push(self.code()?),
                        other => out.push(other),
                    }
                }
                other => out.push(other),
            }
        }
    }

    fn unit(&mut self) -> Result<u32, String> {
        let code = self.text.get(self.at..self.at + 4).and_then(|code| u32::from_str_radix(code, 16).ok()).ok_or_else(|| self.wrong("A letter code is broken"))?;
        self.at += 4;
        Ok(code)
    }

    fn code(&mut self) -> Result<char, String> {
        let first = self.unit()?;
        if (0xD800..0xDC00).contains(&first) && self.text[self.at..].starts_with("\\u") {
            self.at += 2;
            let second = self.unit()?;
            let both = 0x10000 + ((first - 0xD800) << 10) + (second.wrapping_sub(0xDC00) & 0x3FF);
            return Ok(char::from_u32(both).unwrap_or('\u{fffd}'));
        }
        Ok(char::from_u32(first).unwrap_or('\u{fffd}'))
    }

    fn many(&mut self, last: char, keyed: bool, deep: usize) -> Result<Vec<Twig>, String> {
        let mut kids = Vec::new();
        self.at += 1;
        if self.take(last) {
            return Ok(kids);
        }
        loop {
            let name = if keyed {
                let name = self.string()?;
                if !self.take(':') {
                    return Err(self.wrong("A colon is missing"));
                }
                name
            } else {
                kids.len().to_string()
            };
            kids.push(self.value(name, deep + 1)?);
            if self.take(last) {
                return Ok(kids);
            }
            if !self.take(',') {
                return Err(self.wrong("A comma is missing"));
            }
        }
    }

    fn value(&mut self, name: String, deep: usize) -> Result<Twig, String> {
        if deep > DEEPEST {
            return Err(self.wrong("This goes too deep"));
        }
        self.skip();
        let mut kids = Vec::new();
        let value = match self.peek() {
            Some('{') => {
                kids = self.many('}', true, deep)?;
                (Kind::Object, kids.len().to_string())
            }
            Some('[') => {
                kids = self.many(']', false, deep)?;
                (Kind::Array, kids.len().to_string())
            }
            Some('"') => (Kind::Text, self.string()?),
            Some(_) => {
                let rest = &self.text[self.at..];
                let word = &rest[..rest.find(|letter: char| matches!(letter, ',' | ']' | '}') || letter.is_whitespace()).unwrap_or(rest.len())];
                let kind = match word {
                    "true" | "false" => Kind::Yes,
                    "null" => Kind::Null,
                    _ if word.starts_with(|letter: char| letter == '-' || letter.is_ascii_digit()) && word.parse::<f64>().is_ok() => Kind::Number,
                    _ => return Err(self.wrong("This is not a value")),
                };
                self.at += word.len();
                (kind, word.into())
            }
            None => return Err(self.wrong("The end came too early")),
        };
        Ok(Twig { name, folder: !kids.is_empty(), kids, value: Some(value), ..Twig::default() })
    }
}
