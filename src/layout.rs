// Sintaks 1.0 berasaskan lekuk baris. Ditukar kepada bentuk dalaman berkurungan sebelum dikompil;
// nombor baris kekal sama supaya mesej ralat tepat.
use crate::compiler::TAGS;
use crate::lexer::{fail, suggest};
use std::collections::HashSet;

const PROPS: &[&str] = &["padding", "margin", "gap", "width", "height", "border", "round", "size", "back", "text", "bold", "center", "row",
    "max-width", "font", "line", "wrap", "align", "shadow", "deco", "scroll"];

fn code_end(l: &str) -> usize {
    let b = l.as_bytes();
    let (mut quote, mut i) = (0u8, 0);
    while i < b.len() {
        let c = b[i];
        if quote != 0 {
            if c == b'\\' { i += 1; } else if c == quote { quote = 0; }
        } else if c == b'"' || c == b'\'' {
            quote = c;
        } else if c == b'#' {
            return i;
        }
        i += 1;
    }
    b.len()
}

fn style_end(l: &str) -> usize {
    let b = l.as_bytes();
    for i in 0..b.len() {
        if b[i] == b'#' && (i == 0 || b[i - 1] == b' ') && (i + 1 == b.len() || b[i + 1] == b' ') { return i; }
    }
    b.len()
}

fn indent(l: &str, n: usize) -> Result<usize, String> {
    let k = l.len() - l.trim_start_matches(' ').len();
    if l[k..].starts_with('\t') { return Err(fail(n, "tabs are not allowed; use spaces")); }
    Ok(k)
}

fn is_blank(l: &str) -> bool {
    let t = l.trim();
    t.is_empty() || t.starts_with('#')
}

fn has_forbidden(code: &str) -> bool {
    let (mut quote, mut escaped) = (0u8, false);
    for &c in code.as_bytes() {
        if quote != 0 {
            if escaped { escaped = false; } else if c == b'\\' { escaped = true; } else if c == quote { quote = 0; }
        } else if c == b'"' || c == b'\'' {
            quote = c;
        } else if matches!(c, b'{' | b'}' | b';') {
            return true;
        }
    }
    false
}

const ALIASES: &[(&str, &str)] = &[
    ("jarak-dalam", "padding"), ("jarak-luar", "margin"), ("ruang", "gap"), ("lebar", "width"), ("tinggi", "height"),
    ("sempadan", "border"), ("bulat", "round"), ("saiz", "size"), ("saiz-fon", "size"), ("latar", "back"),
    ("warna", "text"), ("tebal", "bold"), ("tengah", "center"), ("baris", "row"),
    ("lebar-maks", "max-width"), ("fon", "font"), ("jajaran", "align"), ("bayang", "shadow"),
];

fn alias(k: &str) -> Option<&'static str> {
    ALIASES.iter().find(|(a, _)| *a == k).map(|(_, e)| *e)
}

fn css_rule(name: &str, props: &str, n: usize) -> Result<String, String> {
    let mut decl: Vec<String> = Vec::new();
    for prop in props.split(|c| c == ',' || c == ';') {
        let words: Vec<&str> = prop.split_whitespace().collect();
        if words.is_empty() { continue; }
        let first = words[0].trim_end_matches(':');
        let two = if words.len() >= 2 { format!("{first}-{}", words[1].trim_end_matches(':')) } else { String::new() };
        let (orig, vals): (String, &[&str]) = match alias(&two) {
            Some(_) => (two.clone(), &words[2..]),
            None => (first.to_string(), &words[1..]),
        };
        let key = alias(&orig).unwrap_or(orig.as_str()).to_string();
        if vals.iter().any(|v| !v.chars().all(|c| c.is_ascii_alphanumeric() || "#.%-".contains(c))) {
            return Err(fail(n, "invalid style value"));
        }
        let sized: Vec<String> = vals.iter().map(|v| {
            if v.chars().all(|c| c.is_ascii_digit() || c == '.') { format!("{v}px") } else { v.to_string() }
        }).collect();
        let (css, plain) = match key.as_str() {
            "padding" | "margin" | "gap" | "width" | "height" | "border" => (key.as_str(), false),
            "round" => ("border-radius", false),
            "size" => ("font-size", false),
            "back" => ("background", true),
            "text" => ("color", true),
            "bold" => { decl.push("font-weight:bold".to_string()); continue; }
            "center" => { decl.push("text-align:center".to_string()); continue; }
            "row" => { decl.push("display:flex".to_string()); continue; }
            "wrap" => { decl.push("flex-wrap:wrap".to_string()); continue; }
            "scroll" => { decl.push("overflow-x:auto".to_string()); continue; }
            "max-width" => ("max-width", false),
            "shadow" => ("box-shadow", false),
            "font" => ("font-family", true),
            "line" => ("line-height", true),
            "align" => ("text-align", true),
            "deco" => ("text-decoration", true),
            _ => {
                let options: Vec<String> = PROPS.iter().map(|p| p.to_string()).chain(ALIASES.iter().map(|a| a.0.to_string())).collect();
                return Err(fail(n, &format!("unknown style property: {orig}{}", suggest(&orig, &options))));
            }
        };
        if vals.is_empty() { return Err(fail(n, &format!("style property needs a value: {orig}"))); }
        let value = if plain { vals.join(" ") } else { sized.join(" ") };
        decl.push(format!("{css}:{value}"));
    }
    let selector = if TAGS.contains(&name) { name.to_string() } else { format!(".{name}") };
    Ok(format!("{selector}{{{}}}", decl.join(";")))
}

fn split_top(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut quote, mut escaped) = (Vec::new(), String::new(), '\0', false);
    for ch in s.chars() {
        if quote != '\0' {
            cur.push(ch);
            if escaped { escaped = false; } else if ch == '\\' { escaped = true; } else if ch == quote { quote = '\0'; }
        } else if ch == '"' || ch == '\'' {
            quote = ch;
            cur.push(ch);
        } else if ch == ',' {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn rewrite(code: &str, styles: &HashSet<String>, css: &str, n: usize) -> Result<(String, usize, bool), String> {
    let word_end = code.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(code.len());
    let (word, after) = (&code[..word_end], &code[word_end..]);
    if word == "page" && (after.is_empty() || after.starts_with(' ')) {
        let parts = split_top(after.trim());
        let title = if parts[0].is_empty() { "\"App\"".to_string() } else { parts[0].clone() };
        let mut lang = "\"en\"".to_string();
        let (mut desc, mut canon, mut image, mut icon, mut theme): (Option<String>, Option<String>, Option<String>, Option<String>, Option<String>) = (None, None, None, None, None);
        for part in parts.iter().skip(1) {
            let Some((k, v)) = part.split_once(':') else { return Err(fail(n, "page options look like description: \"text\"")) };
            let (k, v) = (k.trim(), v.trim());
            let quoted = v.len() >= 2 && v.starts_with('"') && v.ends_with('"') && !v[1..v.len() - 1].contains('"');
            if !quoted { return Err(fail(n, "page options accept only quoted text")); }
            match k {
                "description" => desc = Some(v.to_string()),
                "canonical" => canon = Some(v.to_string()),
                "image" => image = Some(v.to_string()),
                "icon" => icon = Some(v.to_string()),
                "theme" => theme = Some(v.to_string()),
                "lang" => {
                    if !v[1..v.len() - 1].chars().all(|c| c.is_ascii_alphanumeric() || c == '-') { return Err(fail(n, "invalid lang")); }
                    lang = v.to_string();
                }
                _ => return Err(fail(n, &format!("unknown page option: {k} (use description, canonical, image, icon, theme or lang)"))),
            }
        }
        let mut extra = String::new();
        if let Some(v) = &desc { extra.push_str(&format!("meta(name: \"description\", content: {v}); ")); }
        if let Some(v) = &canon { extra.push_str(&format!("link(rel: \"canonical\", href: {v}); ")); }
        if let Some(v) = &icon { extra.push_str(&format!("link(rel: \"icon\", href: {v}); ")); }
        if let Some(v) = &theme { extra.push_str(&format!("meta(name: \"theme-color\", content: {v}); ")); }
        if desc.is_some() || canon.is_some() || image.is_some() {
            extra.push_str(&format!("meta(property: \"og:title\", content: {title}); meta(property: \"og:type\", content: \"website\"); "));
            if let Some(v) = &desc { extra.push_str(&format!("meta(property: \"og:description\", content: {v}); ")); }
            if let Some(v) = &canon { extra.push_str(&format!("meta(property: \"og:url\", content: {v}); ")); }
            if let Some(v) = &image { extra.push_str(&format!("meta(property: \"og:image\", content: {v}); meta(name: \"twitter:card\", content: \"summary_large_image\"); ")); }
        }
        let mut head = String::new();
        head.push_str("print(\"<!doctype html>\"); html(lang: ");
        head.push_str(&lang);
        head.push_str(") { head { meta(charset: \"utf-8\"); meta(name: \"viewport\", content: \"width=device-width,initial-scale=1\"); title(");
        head.push_str(&title);
        head.push_str("); ");
        head.push_str(&extra);
        if !css.is_empty() {
            head.push_str("style(\"");
            head.push_str(css);
            head.push_str("\"); ");
        }
        head.push_str("} body {");
        return Ok((head, 2, false));
    }
    let mut classes: Vec<String> = Vec::new();
    if styles.contains(word) { classes.push(word.to_string()); }
    let mut rest = after;
    while let Some(r) = rest.strip_prefix('.') {
        let e = r.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).unwrap_or(r.len());
        if e == 0 { break; }
        classes.push(r[..e].to_string());
        rest = &r[e..];
    }
    let args_text = rest.trim_start();
    let known = TAGS.contains(&word) || styles.contains(word);
    if !known || args_text.starts_with('(') || args_text.starts_with('=') || args_text.starts_with(':')
        || ["+=", "-=", "*=", "/=", "%=", "++", "--"].iter().any(|o| args_text.starts_with(o)) || (!rest.is_empty() && !rest.starts_with(' ')) {
        return Ok((code.to_string(), 1, false));
    }
    let tag = if TAGS.contains(&word) { word } else { "div" };
    let mut args = String::new();
    if !classes.is_empty() { args.push_str(&format!("class: \"{}\"", classes.join(" "))); }
    if !args_text.is_empty() {
        if !args.is_empty() { args.push_str(", "); }
        args.push_str(args_text);
    }
    let open = args_text.matches("\"\"\"").count() % 2 == 1;
    let line = if open { format!("{tag}({args}") } else { format!("{tag}({args})") };
    Ok((line, 1, open))
}

pub fn layout(src: &str) -> Result<String, String> {
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let first = src.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'));
    if first.map_or(false, |l| l.starts_with("_ <") || l.starts_with("_<")) {
        return Err(fail(1, "the '_ < ... > /_' syntax was removed in 1.0; use indentation instead"));
    }

    let mut lines: Vec<String> = src.lines().map(String::from).collect();
    let (mut css, mut styles) = (String::new(), HashSet::new());
    let mut i = 0;
    let mut in_raw1 = false;
    while i < lines.len() {
        let marks1 = lines[i].matches("\"\"\"").count();
        if in_raw1 {
            if marks1 % 2 == 1 { in_raw1 = false; }
            i += 1;
            continue;
        }
        let whole = lines[i].clone();
        if let Some(rest) = whole[..style_end(&whole)].trim_end().strip_prefix("style ") {
            if let Some((name, props)) = rest.split_once(':') {
                let name = name.trim();
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                    css.push_str(&css_rule(name, props, i + 1)?);
                    if !TAGS.contains(&name) { styles.insert(name.to_string()); }
                    lines[i].clear();
                    i += 1;
                    continue;
                }
            }
        }
        if lines[i].trim_end() != "style" {
            if marks1 % 2 == 1 { in_raw1 = true; }
            i += 1;
            continue;
        }
        lines[i].clear();
        i += 1;
        while i < lines.len() && (is_blank(&lines[i]) || indent(&lines[i], i + 1)? > 0) {
            let l = lines[i].clone();
            if !is_blank(&l) {
                let Some((name, props)) = l[..style_end(&l)].trim().split_once(':') else {
                    return Err(fail(i + 1, "expected 'name: properties'"));
                };
                let name = name.trim();
                if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                    return Err(fail(i + 1, "invalid style name"));
                }
                css.push_str(&css_rule(name, props, i + 1)?);
                if !TAGS.contains(&name) { styles.insert(name.to_string()); }
            }
            lines[i].clear();
            i += 1;
        }
    }

    if css.len() > 60_000 { return Err(fail(1, "styles are too large")); }
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<(usize, usize)> = vec![(0, 0)];
    let (mut last_closers, mut seen, mut in_raw, mut pending) = (1usize, false, false, false);
    let mut last_pos: Option<(usize, usize)> = None;
    let mut pages = 0usize;
    let mut after_page = false;
    for (k, l) in lines.iter().enumerate() {
        let n = k + 1;
        let marks = l.matches("\"\"\"").count();
        if in_raw {
            let mut l = l.clone();
            if marks % 2 == 1 {
                in_raw = false;
                let mut at = l.rfind("\"\"\"").unwrap_or(0) + 3;
                if pending {
                    l.insert(at, ')');
                    at += 1;
                    pending = false;
                }
                last_pos = Some((out.len(), at));
            }
            out.push(l);
            continue;
        }
        if is_blank(l) { out.push(l.clone()); continue; }
        let ind = indent(l, n)?;
        let top = stack.last().map_or(0, |s| s.0);
        if after_page && ind <= top { return Err(fail(n, "a page needs at least one element")); }
        let mut sep = String::new();
        if !seen {
            if ind != 0 { return Err(fail(n, "unexpected indentation")); }
        } else if ind > top {
            if !after_page { sep.push_str(" {"); }
            stack.push((ind, last_closers));
        } else if ind == top {
            sep.push(';');
        } else {
            while stack.last().map_or(0, |s| s.0) > ind {
                let (_, c) = stack.pop().unwrap_or((0, 1));
                sep.push_str(&"}".repeat(c));
            }
            if stack.last().map_or(0, |s| s.0) != ind { return Err(fail(n, "inconsistent indentation")); }
        }
        // Penanda ditambah di hujung pernyataan sebelumnya supaya nombor baris ralat tepat.
        if !sep.is_empty() {
            if let Some((idx, off)) = last_pos { out[idx].insert_str(off, &sep); }
        }
        seen = true;
        let end = code_end(l);
        if !l.contains("\"\"\"") && has_forbidden(&l[ind..end]) {
            return Err(fail(n, "'{', '}' and ';' are not used in FlexFoz; use indentation"));
        }
        let shown = l[ind..end].trim_end();
        let first_word = shown.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
        if shown.ends_with(':') && ["if", "else", "while", "for", "fn"].contains(&first_word) {
            return Err(fail(n, "do not end a line with ':'; indent the next line instead"));
        }
        let (code, closers, wrapped) = rewrite(l[ind..end].trim_end(), &styles, &css, n)?;
        last_closers = closers;
        after_page = closers == 2;
        if closers == 2 {
            pages += 1;
            if pages > 1 { return Err(fail(n, "a file can contain only one page")); }
        }
        if code.matches("\"\"\"").count() % 2 == 1 { in_raw = true; pending = wrapped; }
        last_pos = Some((out.len(), ind + code.len()));
        out.push(format!("{}{code}{}", &l[..ind], &l[end..]));
    }
    if after_page { return Err(fail(lines.len(), "a page needs at least one element")); }
    let mut tail = String::new();
    while stack.len() > 1 {
        let (_, c) = stack.pop().unwrap_or((0, 1));
        tail.push_str(&"}".repeat(c));
    }
    if let Some((idx, off)) = last_pos { out[idx].insert_str(off, &tail); }
    Ok(format!("_ < {}\n> /_", out.join("\n")))
}
