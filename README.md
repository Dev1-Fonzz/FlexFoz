<p align="center"><img src="assets/banner.png" alt="FlexFoz" width="560"></p>

# FlexFoz 0.7.0

Bahasa pengaturcaraan sumber terbuka (Apache-2.0) dengan jenis statik, enjin Rust tanpa pergantungan luar dan had sumber terbina. Fail sumber: `.flx`.

Status keluaran: pra-keluaran (pre-release). Sintaks dan API boleh berubah sebelum 1.0.

## Example
    style
        card: padding 16, round 12, back #111a2e, text white

    page "Hello"
        card
            h1 "FlexFoz"

## Status

FlexFoz is a young, personal programming language. It is built for personal projects, learning and generating static web pages. It is not meant to compete with established languages. Performance and security have not been measured or audited, so do not use it for sensitive data or critical systems. Syntax may change before a stable 1.0.

Format kod: `flexfoz fmt file.flx` (atau `--check`). Versi enjin: `flexfoz --version`.

## Bina dan jalankan
    cargo build --release
    ./target/release/flexfoz run examples/functions.flx
    ./target/release/flexfoz check examples/hello.flx
    bash tests/run.sh target/release/flexfoz

Konfigurasi: tiada environment variable atau secret.

## Editor
GitHub Actions menghasilkan artifact `flexfoz-web`. Hoskan folder itu pada hos statik HTTPS,
kemudian pasang sebagai PWA (desktop, Android, iOS). Tiada deploy automatik.

Spesifikasi: `docs/SPEC.md`. Kosa kata: `docs/VOCABULARY.md`.

## Rujukan
- Spesifikasi: `docs/SPEC.md`
- Untuk AI: `llms.txt`
- Contoh: `examples/`
- Pustaka: `lib/`

## VS Code
Pasang fail `.vsix` daripada artifact `flexfoz-vscode`, kemudian tetapkan `flexfoz.path` kepada binari `flexfoz`.

## FlexFoz Studio
Editor projek dengan enjin terbina. Android: artifact `flexfoz-studio-apk`. Lain-lain: artifact `flexfoz-web` (PWA).

## Ikon
Aset di `branding/` dan `assets/`. Jana semula: `python3 tools/brand.py`. Daftar ikon fail `.flx`: `branding/install/windows.ps1` atau `branding/install/linux.sh`.
