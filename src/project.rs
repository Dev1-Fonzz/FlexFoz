// Projek berbilang fail untuk CLI. Import sentiasa kekal di dalam folder fail utama.
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub struct Segment { pub name: String, pub start: usize, pub len: usize }

pub fn load(entry: &Path) -> Result<(String, Vec<Segment>), String> {
    let entry = fs::canonicalize(entry).map_err(|e| format!("cannot read {}: {e}", entry.display()))?;
    let root = entry.parent().ok_or_else(|| "invalid path".to_string())?.to_path_buf();
    let (mut out, mut segs, mut seen) = (String::new(), Vec::new(), HashSet::new());
    visit(&entry, &root, true, 0, &mut seen, &mut out, &mut segs)?;
    Ok((out, segs))
}

fn visit(path: &Path, root: &Path, is_entry: bool, depth: usize, seen: &mut HashSet<PathBuf>,
         out: &mut String, segs: &mut Vec<Segment>) -> Result<(), String> {
    if depth > 10 { return Err("imports are nested too deeply".to_string()); }
    if !seen.insert(path.to_path_buf()) { return Ok(()); }
    if seen.len() > 100 { return Err("too many imported files".to_string()); }
    let name = path.strip_prefix(root).unwrap_or(path).display().to_string();
    let meta = fs::metadata(path).map_err(|e| format!("{name}: cannot read file: {e}"))?;
    if !meta.is_file() || meta.len() > 1_000_000 { return Err(format!("{name}: not a regular file, or larger than 1 MB")); }
    let text = fs::read_to_string(path).map_err(|e| format!("{name}: cannot read file: {e}"))?;
    if text.len() > 1_000_000 || out.len() + text.len() > 4_000_000 { return Err(format!("{name}: project is too large")); }
    let mut body = String::new();
    for (k, line) in text.lines().enumerate() {
        let at = format!("{name}: line {}", k + 1);
        if let Some(rest) = line.strip_prefix("import ") {
            let rest = rest.trim();
            if rest.len() < 2 || !rest.starts_with('"') || !rest.ends_with('"') { return Err(format!("{at}: expected import \"path.flx\"")); }
            let rel = Path::new(&rest[1..rest.len() - 1]);
            let inside = rel.extension().map_or(false, |e| e == "flx") && rel.components().all(|c| matches!(c, Component::Normal(_)));
            if !inside { return Err(format!("{at}: import path must be a .flx file inside the project folder")); }
            let child = path.parent().unwrap_or(root).join(rel);
            let child = fs::canonicalize(&child).map_err(|e| format!("{at}: cannot read {}: {e}", rel.display()))?;
            if !child.starts_with(root) { return Err(format!("{at}: import path must stay inside the project folder")); }
            visit(&child, root, false, depth + 1, seen, out, segs)?;
        } else if !is_entry && !line.is_empty() && !line.starts_with([' ', '#']) && !line.starts_with("fn ") && line.trim_end() != "style" {
            return Err(format!("{at}: imported files may only define functions and styles"));
        }
        if !line.starts_with("import ") { body.push_str(line); }
        body.push('\n');
    }
    let start = out.bytes().filter(|&b| b == b'\n').count();
    segs.push(Segment { name, start, len: text.lines().count() });
    out.push_str(&body);
    Ok(())
}

pub fn locate(msg: &str, segs: &[Segment]) -> String {
    let Some(rest) = msg.strip_prefix("line ") else { return msg.to_string() };
    let Some((num, tail)) = rest.split_once(": ") else { return msg.to_string() };
    let Ok(n) = num.parse::<usize>() else { return msg.to_string() };
    for s in segs {
        if n > s.start && n <= s.start + s.len { return format!("{}: line {}: {}", s.name, n - s.start, tail); }
    }
    msg.to_string()
}
