# Contributing

Before a pull request:
1. `cargo build --release` and `bash tests/run.sh target/release/flexfoz`.
2. `python3 tools/book.py test target/release/flexfoz` (every book example is run).
3. If you add or rename a word: edit `vocabulary/*.json`, then `python3 tools/vocab.py generate` and `python3 tools/vocab.py check`.
4. If you change a book chapter: `python3 tools/book.py build`.
5. Add a test in `tests/pass` or `tests/fail`, and a line in `CHANGELOG.md`.

Code map: `docs/ENGINE.md`.
