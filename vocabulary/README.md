# Extending FlexFoz

1. Add an entry to the right file in this folder (`keywords`, `types`, `operators`, `elements`, `style`, `symbols`).
2. Implement it in `src/` (reserved words in `compiler.rs`, elements in `TAGS`, style properties in `layout.rs`).
3. Add tests in `tests/pass` and `tests/fail`.
4. Run `python3 tools/vocab.py generate`, then `python3 tools/vocab.py check`.

Entries under `planned.json` are not supported yet. Move an entry to its real category when it is implemented.
