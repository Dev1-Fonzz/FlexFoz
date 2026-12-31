# Chapter 1: Values and types
> Summary: Numbers, text and bool; how a variable gets its type; converting between them.
> Keywords: number, text, bool, variable, type, to_text, to_number, len, interpolation

## Rules
- `number` is a 64-bit float. `text` is UTF-8, up to 64 KB. `bool` is `true` or `false`.
- `name = value` declares a variable and fixes its type (L3).
- Numbers and text never mix. Convert with `to_text(n)` or `to_number(s)`, or write `"{n}"` inside text.
- `len(text)` counts characters.

## Examples
```flx
price = 12
name = "Pen"
ready = true
print(name, price, ready)
```
```output
Pen 12 true
```

Conversion in both directions:
```flx
n = 42
print("n is " + to_text(n))
print(to_number("7") + 1)
print("n is {n}")
```
```output
n is 42
8
n is 42
```

Arithmetic:
```flx
print(7 / 2)
print(7 % 3)
print(len("flex"))
```
```output
3.5
1
4
```

## Common mistakes
A variable cannot change type:
```flx fail
x = 1
x = "a"
```
```error
type mismatch
```
Numbers and text cannot be added:
```flx fail
print(1 + "a")
```
```error
type mismatch
```
Dividing by zero stops the program:
```flx fail
print(1 / 0)
```
```error
division by zero
```

## Exercises
1. Store your name and age in two variables and print one sentence with both.
2. Turn the text "15" into a number and add 5.

## Solutions
```flx
name = "Ali"
age = 20
print("{name} is {age} years old")
```
```output
Ali is 20 years old
```
```flx
print(to_number("15") + 5)
```
```output
20
```
