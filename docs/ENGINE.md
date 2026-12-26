# Engine map

    source.flx -> layout.rs -> lexer.rs -> compiler.rs -> vm.rs -> output
                  (indent)     (tokens)    (types+code)   (run)

| File | Job |
|---|---|
| `src/layout.rs` | Turns indentation into braces, expands `page`, `style` and element lines. Keeps line numbers. |
| `src/lexer.rs` | Splits text into tokens. Also spelling hints (`suggest`). |
| `src/compiler.rs` | Parses, checks types, emits instructions. One pass, plus a pre-pass for functions and records. |
| `src/vm.rs` | Runs instructions on a small stack machine. All limits live here. |
| `src/project.rs` | Command-line `import`. Merges files and maps errors back to a file and line. |
| `src/formatter.rs` | `flexfoz fmt`. |
| `src/lib.rs`, `src/main.rs` | WebAssembly entry points, command line. |
| `vocabulary/*.json` | Official word list. `tools/vocab.py` keeps docs and tooling in step with the engine. |
| `tests/` | `run.sh` runs every case in `pass`, `fail`, `projects`, `fmt`. `fuzz.py` mutates programs looking for crashes. |

To add a word: see `vocabulary/README.md`.
