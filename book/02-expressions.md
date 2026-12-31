# Chapter 2: Expressions and operators
> Summary: Precedence, comparisons, and/or/not with early stop, compound assignment.
> Keywords: operator, precedence, comparison, and, or, not, +=, ++

## Rules
- From strongest to weakest: unary `-`, then `* / %`, then `+ -`, then comparisons `== != < <= > >=`, then `not`, `and`, `or`.
- One comparison per expression. Write `a < b and b < c`, never `a < b < c`.
- `and` and `or` stop early (L4).
- `+=  -=  *=  /=  %=` change a variable in place. `x++` and `x--` add or subtract 1 and are statements, not expressions.

## Examples
```flx
print(2 + 3 * 4)
print((2 + 3) * 4)
print(10 % 4)
print(-3 + 5)
print(1 + 2 == 3)
```
```output
14
20
2
2
true
```

```flx
a = 5
print(a > 1 and a < 10)
print(a < 1 or a == 5)
print(not a == 5)
```
```output
true
true
false
```

`and` skips the right side when the left side is false:
```flx
fn check(): bool
    print("checked")
    return true
if false and check()
    print("never")
print("done")
```
```output
done
```

Compound assignment:
```flx
x = 10
x += 5
x *= 2
x -= 1
x++
print(x)
```
```output
30
```

## Common mistakes
```flx fail
print(1 < 2 < 3)
```
```error
chained comparison
```

## Exercises
1. Print whether 17 is odd.
2. Print whether a year `y = 2024` is divisible by 4 but not by 100.

## Solutions
```flx
print(17 % 2 == 1)
```
```output
true
```
```flx
y = 2024
print(y % 4 == 0 and y % 100 != 0)
```
```output
true
```
