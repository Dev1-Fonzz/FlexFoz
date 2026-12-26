# Changelog
## 1.0.0-rc.8
- Security audit: list data memory budget, 200000 token limit, one page per file, `{ } ;` rejected in source, file size checks, safer import checks in Studio, Android hardening, terminal-safe error lines.
- CI fuzz test (fixed seed). `SECURITY.md` rewritten. `docs/ENGINE.md` code map.
## 1.0.0-rc.7
- New: `record` types (create, read, write fields, lists of records), `flexfoz fmt [--check]`, Studio word suggestions and error-line marker, CI benchmark summary.
## 1.0.0-rc.6
- Fix: error line numbers pointed at the line after the mistake (statement separators now stay on the same line).
- CI: native jobs no longer cancel each other.
## 1.0.0-rc.5
- `print(a, b)` with several values, `write()`, `{name}` text insertion, `const`, `+= -= *= /= %= ++ --`, `break`, `continue`.
- Functions can be called before they are defined. `style name: props` on one line.
- 13 more built-ins (`abs round ceil max min sum range upper lower trim contains split join`); your own functions may reuse these names.
- Errors: spelling hints, `runtime error:` prefix, source line in the CLI. Studio: engine version, `import` between project files, wrap toggle, snippets, plain output is shown as text in the preview.
## 1.0.0-rc.4
- New: lists (`[1, 2]`, `list text`, indexing, `push`, `for x in list`, `len`), `import` for multi-file projects on the command line.
## Unreleased
- New logo and icon set (vector), `.flx` file icons, banner and social preview. Regenerate with `python3 tools/brand.py`.
## 1.0.0-rc.3
- New: `for i in a..b` (inclusive), `and`, `or`, `not` with short-circuit, `to_text`, `to_number`, `len`, `sqrt`, `floor`.
## 1.0.0-rc.2
- BREAKING: the legacy `_ < ... > /_` syntax and `++` comments are removed.
- New: `vocabulary/` library (single source of truth), `tools/vocab.py`, `docs/VOCABULARY.md`.
## 1.0.0-rc.1
- New indentation syntax: no `_ < > /_`, no `;`, `#` comments, `page` and `style` blocks, element lines like `h1 "Title"`.
- Files starting with `_ <` still use the legacy syntax.
## 0.9.0
- HTML elements with automatic escaping, functions without a return value, `"""` multi-line text.
## 0.8.0
- BREAKING: English keywords and error messages (`if`, `else`, `while`, `fn`, `return`, `print`, `number`, `text`, `bool`, `true`, `false`).
- BREAKING: `Tambah`, `Tolak`, `Darab`, `Bahagi` removed; use `+ - * /`.
## Belum dikeluarkan
- FlexFoz Studio 0.1.0: editor berbilang fail, pratonton web, APK Android.
- Sambungan VS Code 0.1.0 dan contoh penjana web statik.
## 0.7.0
- Baharu: `llms.txt` dan `pustaka/matematik.flx`.
- Enjin C++ diganti dengan Rust; sintaks dan had tidak berubah.
- Nombor sangat besar atau kecil kini dipapar penuh, bukan notasi eksponen.
## 0.6.0
- BREAKING: compiler Python dan VM FZBC diganti dengan satu binari C++17 (`flxc`, `fozvm` dibuang).
- Baharu: jika/lain, selagi, fungsi, jenis statik, had sumber, editor PWA.
- Dibaiki: gabung teks gagal; escape dalam teks tidak dinyahkod.
- Perubahan: nama simpanan tidak boleh jadi pemboleh ubah; jenis tidak boleh bertukar.
