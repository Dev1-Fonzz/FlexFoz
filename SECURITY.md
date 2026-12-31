# Security

FlexFoz is a young language. It has **not** been independently audited. Do not use it for sensitive data or critical systems.

## What the engine protects
- Programs cannot read files, use the network, start processes or read environment variables. There is no such API.
- Resources are limited so a program cannot exhaust the host: source 1 MB, 200000 tokens, string 64 KB, recursion 200, live variables 2048, output 1 MB, 50 million steps, 100000 items per list, 64 MB of list data written per run.
- Generated HTML escapes text and attribute values. `href`, `src`, `on...`, `style` and `script` accept only literals written by the developer.
- `import` (command line only) stays inside the main file's folder, accepts only `.flx` files and rejects symbolic links that leave the folder.
- The engine has no third-party dependencies and no `unsafe` code.

## What it does not protect
- A developer who writes `href: "javascript:..."` as a literal gets exactly that.
- Memory use can still reach roughly 200 MB in the worst case.
- Bugs may exist. CI runs a fixed-seed fuzz test, but that is not a proof.

## Reporting
Open a private security advisory on the repository. Include the smallest `.flx` file that reproduces the problem.
