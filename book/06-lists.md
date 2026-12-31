# Chapter 6: Lists
> Summary: Creating, reading, changing and combining lists; sorting and searching patterns.
> Keywords: list, push, index, len, sum, range, split, join, sort, for each

## Rules
- A list holds one kind of value: number, text, bool or one record type.
- `[1, 2, 3]` creates a list. `names = list text` creates an empty list of text. An empty `[]` is an error because its type is unknown.
- Indexes start at 0. Reading or writing outside the list is a runtime error.
- `push(xs, v)` adds at the end. `len(xs)`, `sum(xs)` (numbers), `range(a, b)`, `split(text, sep)` and `join(list, sep)` help.
- Lists are copied on assignment (L5). A list holds at most 100000 items.

## Examples
```flx
xs = [5, 3, 8]
print(xs)
print(len(xs), xs[0], sum(xs))
push(xs, 1)
xs[1] = 10
print(xs)
```
```output
[5, 3, 8]
3 5 16
[5, 10, 8, 1]
```

```flx
names = list text
push(names, "Ali")
push(names, "Siti")
print(join(names, " & "))
```
```output
Ali & Siti
```

```flx
print(range(1, 5))
print(split("a,b,c", ","))
```
```output
[1, 2, 3, 4, 5]
[a, b, c]
```

A list as a parameter:
```flx
fn largest(xs: list number): number
    best = xs[0]
    for x in xs
        if x > best
            best = x
    return best
print(largest([4, 9, 2]))
```
```output
9
```

Bubble sort:
```flx
xs = [5, 2, 9, 1]
n = len(xs)
for i in 1..n
    for j in 0..n - 2
        if xs[j] > xs[j + 1]
            tmp = xs[j]
            xs[j] = xs[j + 1]
            xs[j + 1] = tmp
print(xs)
```
```output
[1, 2, 5, 9]
```

## Common mistakes
```flx fail
xs = [1, 2]
print(xs[5])
```
```error
out of range
```
```flx fail
xs = [1]
xs.append(2)
```
```error
push(list, value)
```
```flx fail
xs = []
```
```error
needs a type
```

## Exercises
1. Count how many numbers in `[3, 8, 12, 5, 20]` are greater than 6.
2. Build the list of the first 5 square numbers.

## Solutions
```flx
count = 0
for x in [3, 8, 12, 5, 20]
    if x > 6
        count++
print(count)
```
```output
3
```
```flx
squares = list number
for i in 1..5
    push(squares, i * i)
print(squares)
```
```output
[1, 4, 9, 16, 25]
```
