# Chapter 12: Projects and tools
> Summary: The command line, splitting a project into files, formatting, building for a website.
> Keywords: import, build, check, fmt, run, project, cli, version

## Commands
| Command | What it does |
|---|---|
| `flexfoz run file.flx` | Run and print the output |
| `flexfoz check file.flx` | Check only; prints `OK` or the error |
| `flexfoz build file.flx out.html` | Run and save the output as a file (creates folders) |
| `flexfoz fmt file.flx` | Tidy indentation in place. `--check` only reports |
| `flexfoz --version` | Engine version |

## Splitting a project
```text
site/
    main.flx
    util/
        math.flx
        cards.flx
```
`main.flx`:
```text
import "util/math.flx"
import "util/cards.flx"

page "Home"
    kpi("Total", gcd(48, 18))
```
Rules:
- `import` works on the command line. Studio resolves imports between its own project files.
- The path must end in `.flx` and stay inside the folder of the main file. `..` and absolute paths are refused.
- An imported file may contain only `fn` and `style` at the top level.
- A file is loaded once, even if imported twice.
- Errors name the file and line, for example `util/math.flx: line 3: ...`.

## Publishing
`flexfoz build site/main.flx dist/index.html` produces plain HTML and CSS. Upload `dist/` to any static host.

## Formatting
`fmt` uses 4 spaces, removes trailing spaces and keeps at most one blank line.
```text
x = 1
if x == 1
      print("a")
```
becomes
```text
x = 1
if x == 1
    print("a")
```
