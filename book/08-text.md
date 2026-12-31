# Chapter 8: Working with text
> Summary: Joining, inserting values, cleaning, searching, splitting and multi-line text.
> Keywords: text, string, upper, lower, trim, contains, split, join, interpolation, escape

## Rules
- `+` joins text. `"{name}"` inserts the variable `name`; only a plain variable or constant name works, not an expression such as `{p.name}` or `{a + b}` (use `to_text` and `+` for those). Braces around anything else stay as written.
- Escapes: `\n` new line, `\t` tab, `\\`, `\"`, `\'`. Triple quotes `"""` allow several lines.
- `upper`, `lower`, `trim`, `len`, `contains(text, part)`, `split(text, sep)` and `join(list, sep)` are built in.
- Text cannot be indexed by character. Work with whole words by splitting.
- A text value holds at most 64 KB.

## Examples
```flx
s = "  Hello, FlexFoz  "
print(trim(s))
print(upper(trim(s)))
print(lower("ABC"))
print(len(trim(s)))
print(contains(s, "Flex"))
```
```output
Hello, FlexFoz
HELLO, FLEXFOZ
abc
14
true
```

```flx
name = "Ali"
age = 20
print("{name} is {age}")
print("{text} stays")
```
```output
Ali is 20
{text} stays
```

```flx
print("line1\nline2")
poem = """roses
violets"""
print(poem)
```
```output
line1
line2
roses
violets
```

```flx
words = split("one two three", " ")
print(len(words))
print(join(words, "-"))
```
```output
3
one-two-three
```

## Common mistakes
```flx fail
print(split("abc", ""))
```
```error
separator must not be empty
```
```flx fail
s = "x"
for i in 1..17
    s += s
```
```error
string is too long
```

## Exercises
1. Count the words in "the quick brown fox".
2. Turn "ali,siti,raj" into "ALI | SITI | RAJ".

## Solutions
```flx
print(len(split("the quick brown fox", " ")))
```
```output
4
```
```flx
print(join(split(upper("ali,siti,raj"), ","), " | "))
```
```output
ALI | SITI | RAJ
```
