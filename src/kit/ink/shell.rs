use super::Ink;

const PROMPTS: [&str; 4] = ["$ ", "❯ ", "% ", "PS> "];
const CARRIERS: [&str; 16] = ["sudo", "doas", "env", "time", "exec", "command", "nohup", "xargs", "nice", "watch", "then", "do", "else", "if", "while", "!"];
const WORDS: [&str; 10] = ["for", "in", "done", "fi", "case", "esac", "function", "until", "elif", "return"];
const TOOLS: &str = " cargo rustup otttter npm npx pnpm yarn bun bunx deno git gh glab docker docker-compose podman kubectl helm k9s brew apt apt-get dnf yum pacman yay apk zypper snap flatpak port nix nix-env \
winget choco scoop pip pip3 pipx uv uvx poetry conda mamba pyenv go gem bundle rails composer php artisan mix dotnet flutter dart swift gradle mvn systemctl service launchctl terraform tofu pulumi ansible aws gcloud az fly flyctl \
vercel netlify heroku wrangler railway supabase prisma stripe firebase turbo nx vite next nvm fnm volta asdf mise tmux openssl make just ollama claude ";

fn blank(c: char) -> bool {
    c.is_whitespace()
}

fn ends(c: char) -> bool {
    blank(c) || matches!(c, '|' | '&' | ';' | '(' | ')' | '<' | '>')
}

fn name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn number(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit()) && word.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ':' | ',' | '%'))
}

fn span(text: &str, keep: impl Fn(char) -> bool) -> usize {
    text.find(|c| !keep(c)).unwrap_or(text.len())
}

fn variable(rest: &str) -> usize {
    let Some(after) = rest.strip_prefix('$') else { return 0 };
    if after.starts_with('{') {
        return after.find('}').map_or(0, |end| end + 2);
    }
    if let Some(named) = after.strip_prefix("env:") {
        return 5 + span(named, name);
    }
    if after.starts_with(|c: char| matches!(c, '?' | '@' | '#' | '$' | '!' | '*' | '0'..='9')) {
        return 2;
    }
    match span(after, name) {
        0 => 0,
        wide => wide + 1,
    }
}

fn percent(rest: &str) -> usize {
    let Some(after) = rest.strip_prefix('%') else { return 0 };
    let wide = span(after, name);
    if wide > 0 && after[wide..].starts_with('%') { wide + 2 } else { 0 }
}

struct Pen<'a> {
    out: Vec<(Ink, &'a str)>,
}

impl<'a> Pen<'a> {
    fn put(&mut self, ink: Ink, text: &'a str) {
        if !text.is_empty() {
            self.out.push((ink, text));
        }
    }

    fn quoted(&mut self, rest: &'a str, quote: char) -> usize {
        let (mut from, mut at) = (0, quote.len_utf8());
        while let Some(c) = rest[at..].chars().next() {
            if c == quote {
                at += quote.len_utf8();
                self.put(Ink::Text, &rest[from..at]);
                return at;
            }
            if c == '\\' && quote == '"' {
                at += 1;
                at += rest[at..].chars().next().map_or(0, char::len_utf8);
                continue;
            }
            let wide = if quote == '"' { variable(&rest[at..]) } else { 0 };
            if wide > 0 {
                self.put(Ink::Text, &rest[from..at]);
                self.put(Ink::Key, &rest[at..at + wide]);
                at += wide;
                from = at;
                continue;
            }
            at += c.len_utf8();
        }
        self.put(Ink::Text, &rest[from..]);
        rest.len()
    }

    fn value(&mut self, word: &'a str, usual: Ink) {
        if number(word) {
            return self.put(Ink::Number, word);
        }
        if word.contains("://") {
            return self.put(Ink::Type, word);
        }
        match word.rfind('@').filter(|at| *at > 0) {
            Some(at) if word[at + 1..].starts_with(|c: char| c.is_ascii_digit() || matches!(c, '^' | '~')) || &word[at + 1..] == "latest" => {
                self.put(usual, &word[..at]);
                self.put(Ink::Mark, &word[at..at + 1]);
                self.put(Ink::Number, &word[at + 1..]);
            }
            _ => self.put(usual, word),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Want {
    Command,
    Sub,
    File,
    Rest,
}

pub fn shell(line: &str) -> Vec<(Ink, &str)> {
    let mut pen = Pen { out: Vec::new() };
    let mut want = Want::Command;
    let lead = span(line, blank);
    pen.put(Ink::Plain, &line[..lead]);
    let mut at = lead;
    if let Some(mark) = PROMPTS.iter().find(|mark| line[at..].starts_with(**mark)) {
        pen.put(Ink::Mark, &line[at..at + mark.len()]);
        at += mark.len();
    }
    while let Some(c) = line[at..].chars().next() {
        let rest = &line[at..];
        let fresh = line[..at].chars().next_back().map_or(true, ends);
        if blank(c) {
            let wide = span(rest, blank);
            pen.put(Ink::Plain, &rest[..wide]);
            at += wide;
        } else if c == '#' && fresh {
            pen.put(Ink::Note, rest);
            break;
        } else if c == '\'' || c == '"' || c == '`' {
            at += pen.quoted(rest, c);
            want = if want == Want::Command { Want::Sub } else { Want::Rest };
        } else if rest.starts_with("$(") {
            pen.put(Ink::Mark, &rest[..2]);
            at += 2;
            want = Want::Command;
        } else if matches!(c, '|' | '&' | ';' | '(' | ')') {
            let wide = span(rest, |c| matches!(c, '|' | '&' | ';')).max(1);
            pen.put(Ink::Mark, &rest[..wide]);
            at += wide;
            want = if c == ')' { Want::Rest } else { Want::Command };
        } else if c == '<' || c == '>' || (c.is_ascii_digit() && fresh && rest[1..].starts_with('>')) {
            let digit = usize::from(c.is_ascii_digit());
            let mut wide = digit + span(&rest[digit..], |c| matches!(c, '<' | '>' | '&'));
            wide += if rest[..wide].ends_with('&') { span(&rest[wide..], |c| c.is_ascii_digit()) } else { 0 };
            pen.put(Ink::Mark, &rest[..wide]);
            at += wide;
            want = if want == Want::Command { Want::Command } else { Want::File };
        } else if variable(rest).max(percent(rest)) > 0 {
            let wide = variable(rest).max(percent(rest));
            pen.put(Ink::Key, &rest[..wide]);
            at += wide;
            want = if want == Want::Command { Want::Sub } else { want };
        } else {
            at += word(&mut pen, rest, fresh, &mut want);
        }
    }
    let mut merged: Vec<(Ink, &str)> = Vec::with_capacity(pen.out.len());
    let mut from = 0;
    let mut to = 0;
    for (ink, text) in pen.out {
        to += text.len();
        match merged.last_mut() {
            Some((last, held)) if *last == ink => *held = &line[from..to],
            _ => {
                from = to - text.len();
                merged.push((ink, &line[from..to]));
            }
        }
    }
    merged
}

fn stretch(rest: &str) -> usize {
    let mut skip = false;
    for (at, c) in rest.char_indices() {
        if skip {
            skip = false;
        } else if c == '\\' {
            skip = true;
        } else if at > 0 && (ends(c) || matches!(c, '\'' | '"' | '`') || variable(&rest[at..]) > 0 || rest[at..].starts_with("$(")) {
            return at;
        }
    }
    rest.len()
}

fn word<'a>(pen: &mut Pen<'a>, rest: &'a str, fresh: bool, want: &mut Want) -> usize {
    let wide = stretch(rest);
    let word = &rest[..wide];
    if word == "\\" || word == "^" {
        pen.put(Ink::Mark, word);
        return wide;
    }
    if !fresh {
        pen.value(word, match pen.out.last() {
            Some((Ink::Text | Ink::Key, _)) => Ink::Plain,
            Some((ink, _)) if *ink != Ink::Mark => *ink,
            _ => Ink::Plain,
        });
        return wide;
    }
    if *want == Want::Command {
        let left = span(word, name);
        if left > 0 && word[left..].starts_with('=') && !word.starts_with(|c: char| c.is_ascii_digit()) {
            pen.put(Ink::Key, &word[..left]);
            pen.put(Ink::Mark, &word[left..left + 1]);
            pen.value(&word[left + 1..], Ink::Text);
            return wide;
        }
        if word.starts_with('-') {
            pen.put(Ink::Flag, word);
            return wide;
        }
        if WORDS.contains(&word) {
            pen.put(Ink::Word, word);
            *want = Want::Rest;
            return wide;
        }
        pen.put(Ink::Name, word);
        if !CARRIERS.contains(&word) {
            let tool = word.rsplit(['/', '\\']).next().unwrap_or(word);
            *want = if TOOLS.split(' ').any(|known| !known.is_empty() && known == tool) { Want::Sub } else { Want::Rest };
        }
        return wide;
    }
    if word.len() > 1 && (word.starts_with('-') || (word.starts_with('+') && *want == Want::Sub)) {
        let left = word.find('=').unwrap_or(word.len());
        pen.put(Ink::Flag, &word[..left]);
        if left < word.len() {
            pen.put(Ink::Mark, &word[left..left + 1]);
            pen.value(&word[left + 1..], Ink::Text);
        }
        return wide;
    }
    let sub = *want == Want::Sub && word.starts_with(|c: char| c.is_ascii_lowercase()) && word.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '_'));
    pen.value(word, if sub { Ink::Word } else { Ink::Plain });
    *want = Want::Rest;
    wide
}
