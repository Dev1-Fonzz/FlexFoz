# Chapter 5: Functions
> Summary: Declaring functions, return types, components, constants, recursion and scope.
> Keywords: fn, return, parameter, const, recursion, component, void, hoisting

## Rules
- `fn name(a: number, b: text): number` declares a function. Every parameter has a type. The return type follows `:`.
- Without a return type the function is a component: it writes output and returns nothing. A component is called as a statement.
- Every path through a function with a return type must end in `return` (L2).
- A function sees only its parameters and `const` values (L6). Pass anything else as a parameter.
- Functions are declared at the top level only, in any order.
- Recursion is limited to 200 nested calls.

## Examples
```flx
fn square(n: number): number
    return n * n
print(square(7))
```
```output
49
```

Recursion and a loop give the same answer:
```flx
fn factorial(n: number): number
    if n <= 1
        return 1
    return n * factorial(n - 1)
print(factorial(10))
```
```output
3628800
```
```flx
fn fib(n: number): number
    prev = 0
    cur = 1
    for i in 1..n
        tmp = prev + cur
        prev = cur
        cur = tmp
    return prev
print(fib(10))
```
```output
55
```

A component:
```flx
fn greet(name: text)
    print("Hello, {name}!")
greet("Ali")
greet("Siti")
```
```output
Hello, Ali!
Hello, Siti!
```

Definition order does not matter:
```flx
print(double(4))
fn double(n: number): number
    return n * 2
```
```output
8
```

Constants:
```flx
const PI = 3.14159
fn area(r: number): number
    return PI * r * r
print(area(2))
```
```output
12.56636
```

## Common mistakes
```flx fail
rate = 5
fn f(): number
    return rate
print(f())
```
```error
undefined name: rate
```
```flx fail
fn f(x: number): number
    if x > 0
        return 1
print(f(1))
```
```error
all paths
```
```flx fail
fn r(): number
    return r()
print(r())
```
```error
recursion limit
```

## Exercises
1. Write `cube(n)`.
2. Write `digit_sum(n)` for a positive whole number.
3. Write `power(base, exp)` without recursion.

## Solutions
```flx
fn cube(n: number): number
    return n * n * n
print(cube(3))
```
```output
27
```
```flx
fn digit_sum(n: number): number
    total = 0
    while n > 0
        total += n % 10
        n = floor(n / 10)
    return total
print(digit_sum(2024))
```
```output
8
```
```flx
fn power(base: number, exp: number): number
    result = 1
    for i in 1..exp
        result *= base
    return result
print(power(2, 10))
```
```output
1024
```
