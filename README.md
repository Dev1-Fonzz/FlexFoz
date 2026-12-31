<p align="center"><img src="assets/banner.png" alt="FlexFoz" width="560"></p>

# FlexFoz

Readable, indented code in. Standard HTML and CSS out. FlexFoz is a small open-source language (Apache-2.0) with static types, a Rust engine with no third-party dependencies, and built-in resource limits. Source files end in `.flx`.

**Website:** `https://<owner>.github.io/<repo>/` (built from this repository on every push to `main`). Studio, the in-browser editor, is at `/studio/`.

## A page in FlexFoz
```
style
    card: padding 16, round 12, back #111a2e, text white

page "Hello"
    card
        h1 "FlexFoz"
        p "Readable code in, standard HTML and CSS out."
```

## Use
```
cargo build --release
./target/release/flexfoz run examples/functions.flx          # run
./target/release/flexfoz check examples/hello.flx            # check only
./target/release/flexfoz build site/index.flx dist/index.html # write a web page
./target/release/flexfoz fmt file.flx                        # tidy (add --check to only report)
```
Tests: `bash tests/run.sh target/release/flexfoz`. No environment variables or secrets are needed.

## Publish the website (one time)
1. Push this repository to GitHub.
2. Open **Settings, Pages** and set **Source** to **GitHub Actions**.
3. Push to `main`. The *Website* workflow builds the engine, builds the landing page with FlexFoz, adds Studio, the book and the AI guide, and deploys.

## Make a release
After the *FlexFoz CI* checks are green, create a tag: `git tag v1.0.0 && git push origin v1.0.0`. The *Release* workflow builds binaries for Linux, macOS and Windows, the website bundle and the VS Code extension, and publishes a GitHub release. A tag with a dash, such as `v1.0.0-rc.12`, is marked as a pre-release.

## For AI assistants
- `llms.txt`: short guide to paste into a chat.
- `book/ALL.md`: the full book, 16 chapters with solved problems. Every example is run by CI (`python3 tools/book.py test`).
- Studio has **AI guide** and **Fix request** buttons that copy the guide, or an error report, to the clipboard.

## Repository map
| Folder | Content |
|---|---|
| `src/` | The engine. See `docs/ENGINE.md` |
| `vocabulary/` | The official word list; `tools/vocab.py` keeps docs and tools in step |
| `book/`, `examples/`, `tests/` | Teaching text, examples and tests (all run by CI) |
| `web/`, `android/`, `vscode/` | Studio (PWA), the Android app, the VS Code extension |
| `site/` | The website, written in FlexFoz |
| `branding/`, `assets/` | Logo and icons. Regenerate with `python3 tools/brand.py` |

## Status and safety
FlexFoz 1.0 is a release candidate. It has not been independently audited. Do not use it for sensitive data or critical systems. See `SECURITY.md` for what is and is not protected.

## Ringkasan (Bahasa Melayu)
FlexFoz ialah bahasa yang menukar kod berlekuk yang mudah dibaca kepada HTML dan CSS standard. Tolak ke GitHub, hidupkan **Settings, Pages, Source: GitHub Actions**, dan laman webnya dibina serta diterbitkan secara automatik. Buku lengkap dan panduan AI ada dalam `book/` dan `llms.txt`.
