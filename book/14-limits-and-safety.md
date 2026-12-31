# Chapter 14: Limits and safety
> Summary: What a FlexFoz program can never do, the resource limits, and the guarantees and non-guarantees.
> Keywords: limits, security, sandbox, memory, steps, recursion, safety, xss

## Cannot do (L8)
No file access, no network, no running other programs, no reading environment variables. These functions do not exist. Only the command-line `import` reads `.flx` files, and only inside the project folder.

## Limits
| Limit | Value |
|---|---|
| Source size | 1 MB, 200000 tokens |
| Nesting depth | 100 |
| Text value | 64 KB |
| Recursion depth | 200 |
| Live variables | 2048 |
| List items | 100000 per list, 4 million created per run, 64 MB of list data written |
| Output | 1 MB |
| Steps | 50 million (5 million in Studio) |
| Pages | 1 per file |
| Record fields | 32 |

Reaching a limit stops the program with an error. It never crashes the engine.

## Web safety
Text and attribute values are escaped. Links, sources, event handlers and script or style text accept only literals written by the developer. A developer who writes a bad literal gets exactly that.

## Examples
```flx fail
s = "x"
for i in 1..17
    s += s
```
```error
string is too long
```
```flx fail
fn f(n: number): number
    return f(n + 1)
print(f(1))
```
```error
recursion limit
```

## What is not promised
The engine has not been independently audited. Do not use it for sensitive data or critical systems.
