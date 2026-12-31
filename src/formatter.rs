// flexfoz fmt: lekuk 4 ruang, buang ruang di hujung baris, satu baris kosong paling banyak.
pub fn format(src: &str) -> Result<String, String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<usize> = vec![0];
    let (mut blanks, mut in_raw) = (0usize, false);
    for (k, l) in src.lines().enumerate() {
        let marks = l.matches("\"\"\"").count();
        if in_raw {
            out.push(l.to_string());
            if marks % 2 == 1 { in_raw = false; }
            continue;
        }
        let t = l.trim_end();
        if t.trim().is_empty() {
            blanks += 1;
            if blanks == 1 && !out.is_empty() { out.push(String::new()); }
            continue;
        }
        blanks = 0;
        let lead = t.len() - t.trim_start_matches(' ').len();
        if t[lead..].starts_with('\t') { return Err(format!("line {}: tabs are not allowed; use spaces", k + 1)); }
        let body = &t[lead..];
        let depth = if body.starts_with('#') {
            stack.iter().filter(|&&v| v <= lead).count() - 1
        } else {
            while stack.last().map_or(false, |&v| v > lead) { stack.pop(); }
            if stack.last().copied() != Some(lead) { stack.push(lead); }
            stack.len() - 1
        };
        out.push(format!("{}{}", "    ".repeat(depth), body));
        if marks % 2 == 1 { in_raw = true; }
    }
    while out.last().map_or(false, |l| l.is_empty()) { out.pop(); }
    if out.is_empty() { return Ok(String::new()); }
    Ok(out.join("\n") + "\n")
}
