# Chapter 3: Decisions
> Summary: if, else if and else; combining conditions; returning early from functions.
> Keywords: if, else, else if, condition, bool

## Rules
- The condition must be a `bool`. FlexFoz has no truthiness: `if 1` is an error.
- `else if` and `else` start a new line at the same indent as the `if`.
- A variable first assigned inside a block ends with that block (L3).

## Examples
```flx
score = 72
if score >= 80
    print("A")
else if score >= 60
    print("B")
else
    print("C")
```
```output
B
```

```flx
age = 20
member = true
if age >= 18 and member
    print("discount")
else
    print("full price")
```
```output
discount
```

Early return keeps code flat:
```flx
fn is_leap(year: number): bool
    if year % 400 == 0
        return true
    if year % 100 == 0
        return false
    return year % 4 == 0
print(is_leap(1900), is_leap(2000), is_leap(2024))
```
```output
false true true
```

## Common mistakes
```flx fail
if 1
    print("yes")
```
```error
type mismatch
```
```flx fail
x = 1
if x > 0:
    print(1)
```
```error
do not end a line with ':'
```
```flx fail
x = 1
if x > 0
    print(1)
elif x == 0
    print(2)
```
```error
else if
```

## Exercises
1. Write `sign(n)` that returns "negative", "zero" or "positive".
2. Write `max3(a, b, c)` that returns the largest of three numbers without using `max`.

## Solutions
```flx
fn sign(n: number): text
    if n < 0
        return "negative"
    else if n == 0
        return "zero"
    return "positive"
print(sign(-4), sign(0), sign(9))
```
```output
negative zero positive
```
```flx
fn max3(a: number, b: number, c: number): number
    best = a
    if b > best
        best = b
    if c > best
        best = c
    return best
print(max3(3, 9, 5))
```
```output
9
```
