# Chapter 13: Errors and debugging
> Summary: How to read an error, a catalogue of common messages with causes and fixes.
> Keywords: error, debug, hint, undefined name, type mismatch, runtime error, did you mean

## Reading an error
`line 7: undefined name: totl (did you mean 'total'?)` says: line 7, kind of problem, the word, and a suggestion. Compile errors come before anything runs. `runtime error:` means the program started and then hit a limit or an impossible operation.

## Catalogue
| Message contains | Cause | Fix |
|---|---|---|
| `undefined name` | Spelling, or used outside its block | Check the name and where it was first assigned |
| `type mismatch` | Mixed number and text, wrong argument type | Convert with `to_text` / `to_number` |
| `unknown function` | Not defined, or other language's name | Define it, or use the FlexFoz name |
| `unknown field` | Wrong record field | Check the `record` lines |
| `all paths` | A function can end without `return` | Add a final `return` |
| `use indentation` | `{`, `}` or `;` used | Remove them and indent |
| `do not end a line with ':'` | Python habit | Remove the colon |
| `only a string literal` | Dynamic `href`, `src`, `on...` or script text | Use a literal |
| `only one page` | Two `page` lines | Keep one |
| `out of range` | Bad list index | Check `len` |
| `division by zero` | Divisor is 0 | Test before dividing |
| `step limit` | Endless loop | Fix the loop condition |
| `recursion limit` | Function calls itself without end | Add a base case |
| `memory limit` | Too much list data | Keep fewer or smaller items |

## Examples
```flx fail
total = 1
print(totl)
```
```error
did you mean 'total'
```
```flx fail
let x = 1
```
```error
no declaration keyword
```
```flx fail
x = 1
if x > 0
    print(1)
else if x == 0
    print(2)
    {
```
```error
use indentation
```
```flx fail
page "A"
    p "a"
page "B"
    p "b"
```
```error
only one page
```
```flx fail
s = "x"
for i in 1..16
    s += s
xs = list text
for i in 1..100000
    push(xs, s)
```
```error
memory limit
```

## Method
1. Read the line number and the reason.
2. Fix only that error, then run again. One mistake often causes several messages.
3. If stuck, make the program smaller until the error disappears, then add back.
