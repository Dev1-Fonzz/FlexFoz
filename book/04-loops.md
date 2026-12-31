# Chapter 4: Loops
> Summary: while, for over a range, for over a list, break and continue, nested loops.
> Keywords: while, for, range, break, continue, loop, 1..5

## Rules
- `for i in 1..5` visits 1, 2, 3, 4, 5. Both ends are included. If the end is smaller than the start the loop does not run.
- `for item in list` visits each item in order.
- The loop variable exists only inside the loop (L3).
- `break` leaves the loop. `continue` jumps to the next turn.
- A program that loops more than 50 million steps stops with an error.

## Examples
```flx
for i in 1..3
    print(i)
```
```output
1
2
3
```

```flx
n = 3
while n > 0
    print(n)
    n--
print("go")
```
```output
3
2
1
go
```

Skip even numbers, stop after 7:
```flx
total = 0
for i in 1..10
    if i % 2 == 0
        continue
    if i > 7
        break
    total += i
print(total)
```
```output
16
```

Over a list:
```flx
names = ["Ali", "Siti", "Raj"]
for n in names
    print("Hi " + n)
```
```output
Hi Ali
Hi Siti
Hi Raj
```

Nested loops build a table:
```flx
for r in 1..3
    line = ""
    for c in 1..3
        line += to_text(r * c) + " "
    print(trim(line))
```
```output
1 2 3
2 4 6
3 6 9
```

## Common mistakes
```flx fail
for i in 1..2
    print(i)
print(i)
```
```error
undefined name: i
```
Endless loops are stopped:
```flx fail
while true
    x = 1
```
```error
step limit
```
`range(5)` as in Python does not exist; use `1..5`:
```flx fail
for i in range(5)
    print(i)
```
```error
range needs two numbers
```

## Exercises
1. Print the squares of 1 to 5.
2. Sum the numbers from 1 to 100 with a loop.

## Solutions
```flx
for i in 1..5
    print(i * i)
```
```output
1
4
9
16
25
```
```flx
total = 0
for i in 1..100
    total += i
print(total)
```
```output
5050
```
