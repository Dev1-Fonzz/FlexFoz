pub struct Tok {
    pub kind: char, // i=nama n=nombor s=teks p=simbol e=tamat
    pub text: String,
    pub line: usize,
}

pub fn fail(line: usize, m: &str) -> String {
    format!("line {line}: {m}")
}

pub fn suggest(word: &str, options: &[String]) -> String {
    if word.chars().count() < 3 { return String::new(); }
    let a: Vec<char> = word.chars().collect();
    let dist = |b: &str| {
        let b: Vec<char> = b.chars().collect();
        let mut prev: Vec<usize> = (0..=b.len()).collect();
        for i in 1..=a.len() {
            let mut cur = vec![i];
            for j in 1..=b.len() {
                let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
                cur.push((prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost));
            }
            prev = cur;
        }
        prev[b.len()]
    };
    let mut best: Option<(usize, &String)> = None;
    for o in options {
        let d = dist(o);
        if d > 0 && d <= 2 && best.map_or(true, |(bd, _)| d < bd) { best = Some((d, o)); }
    }
    best.map_or(String::new(), |(_, o)| format!(" (did you mean '{o}'?)"))
}

pub fn lex(src: &str) -> Result<Vec<Tok>, String> {
    if src.len() > 1_000_000 {
        return Err(fail(1, "file exceeds 1 MB"));
    }
    let s = src.as_bytes();
    let at = |k: usize| s.get(k).copied().unwrap_or(0);
    let name = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let (mut out, mut i, mut line) = (Vec::new(), 0, 1);
    while i < s.len() {
        if out.len() > 200_000 { return Err(fail(line, "program has too many tokens")); }
        let (c, b) = (s[i], i);
        if c.is_ascii_whitespace() || c == 11 {
            if c == b'\n' { line += 1; }
            i += 1;
        } else if c == b'#' {
            while i < s.len() && s[i] != b'\n' { i += 1; }
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while name(at(i)) { i += 1; }
            out.push(Tok { kind: 'i', text: src[b..i].to_string(), line });
        } else if c.is_ascii_digit() {
            while at(i).is_ascii_digit() { i += 1; }
            if at(i) == b'.' && at(i + 1).is_ascii_digit() {
                i += 1;
                while at(i).is_ascii_digit() { i += 1; }
            }
            if i - b > 300 { return Err(fail(line, "number is too long")); }
            out.push(Tok { kind: 'n', text: src[b..i].to_string(), line });
        } else if s[i..].starts_with(b"\"\"\"") {
            let Some(n) = src[i + 3..].find("\"\"\"") else { return Err(fail(line, "unterminated string")) };
            if n > 65536 { return Err(fail(line, "string is too long")); }
            let text = src[i + 3..i + 3 + n].to_string();
            let start = line;
            line += text.matches('\n').count();
            out.push(Tok { kind: 's', text, line: start });
            i += n + 6;
        } else if c == b'"' || c == b'\'' {
            let mut v = Vec::new();
            i += 1;
            while i < s.len() && s[i] != c && s[i] != b'\n' {
                if s[i] == b'\\' {
                    i += 1;
                    v.push(match at(i) {
                        b'n' => b'\n',
                        b't' => b'\t',
                        e @ (b'\\' | b'"' | b'\'') => e,
                        _ => return Err(fail(line, "invalid escape")),
                    });
                } else {
                    v.push(s[i]);
                }
                i += 1;
            }
            if at(i) != c { return Err(fail(line, "unterminated string")); }
            if v.len() > 65536 { return Err(fail(line, "string is too long")); }
            i += 1;
            let text = String::from_utf8(v).map_err(|_| fail(line, "string is not UTF-8"))?;
            out.push(Tok { kind: 's', text, line });
        } else {
            let two = (matches!(c, b'=' | b'!' | b'<' | b'>') && at(i + 1) == b'=') || (c == b'.' && at(i + 1) == b'.')
                || (matches!(c, b'+' | b'-' | b'*' | b'/' | b'%') && at(i + 1) == b'=')
                || ((c == b'+' || c == b'-') && at(i + 1) == c);
            if !two && !b"+-*/%=<>(){},;:[].".contains(&c) {
                return Err(fail(line, "unknown character"));
            }
            i += if two { 2 } else { 1 };
            out.push(Tok { kind: 'p', text: src[b..i].to_string(), line });
        }
    }
    out.push(Tok { kind: 'e', text: String::new(), line });
    Ok(out)
}
