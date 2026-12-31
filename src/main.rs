use flexfoz_core::{compiler::compile, project, vm::run};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && args[1] == "--version" {
        println!("flexfoz {}", flexfoz_core::VERSION);
        return ExitCode::SUCCESS;
    }
    if args.len() >= 3 && args[1] == "fmt" {
        let check = args[2] == "--check";
        let Some(path) = args.get(if check { 3 } else { 2 }) else {
            eprintln!("Usage: flexfoz fmt [--check] file.flx");
            return ExitCode::from(2);
        };
        if std::fs::metadata(path).map(|m| !m.is_file() || m.len() > 1_000_000).unwrap_or(true) {
            eprintln!("Cannot read file: not a regular file, or larger than 1 MB");
            return ExitCode::from(2);
        }
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Cannot read file: {e}");
                return ExitCode::from(2);
            }
        };
        return match flexfoz_core::formatter::format(&text) {
            Ok(out) if check => {
                if out == text { ExitCode::SUCCESS } else { eprintln!("{path}: needs formatting"); ExitCode::from(1) }
            }
            Ok(out) => match std::fs::write(path, out) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("Cannot write file: {e}");
                    ExitCode::from(2)
                }
            },
            Err(e) => {
                eprintln!("{path}: {e}");
                ExitCode::from(1)
            }
        };
    }
    let build = args.len() == 4 && args[1] == "build";
    if !build && (args.len() != 3 || (args[1] != "run" && args[1] != "check")) {
        eprintln!("Usage: flexfoz run|check file.flx | build file.flx out.html | fmt [--check] file.flx");
        return ExitCode::from(2);
    }
    let (src, segs) = match project::load(Path::new(&args[2])) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let result = compile(&src)
        .and_then(|p| {
            match args[1].as_str() {
                "run" => run(&p, &mut std::io::stdout(), 50_000_000),
                "build" => {
                    let mut buf: Vec<u8> = Vec::new();
                    run(&p, &mut buf, 50_000_000)?;
                    let out = std::path::Path::new(&args[3]);
                    if let Some(dir) = out.parent() { let _ = std::fs::create_dir_all(dir); }
                    std::fs::write(out, buf).map_err(|e| format!("cannot write {}: {e}", args[3]))?;
                    println!("Built {}", args[3]);
                    Ok(())
                }
                _ => {
                    println!("OK");
                    Ok(())
                }
            }
        })
        ;
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}: {}", args[2], project::locate(&e, &segs));
            if let Some(line) = frame(&e, &src) { eprintln!("{line}"); }
            ExitCode::from(1)
        }
    }
}

fn frame(msg: &str, src: &str) -> Option<String> {
    let n: usize = msg.strip_prefix("line ")?.split(':').next()?.parse().ok()?;
    let text = src.lines().nth(n.checked_sub(1)?)?;
    let safe: String = text.trim_end().chars().map(|c| if c.is_control() { '?' } else { c }).collect();
    Some(format!("  {n} | {safe}"))
}
