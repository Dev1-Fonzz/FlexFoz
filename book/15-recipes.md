# Chapter 15: Recipes and solved problems
> Summary: Fifteen complete solutions: classic exercises, number theory, lists, records, text and tables.
> Keywords: recipe, solution, fizzbuzz, prime, gcd, sort, collatz, invoice, leaderboard, pyramid

Each recipe states the task, then a verified solution.

## 1. FizzBuzz from 1 to 15
```flx
for i in 1..15
    if i % 15 == 0
        print("FizzBuzz")
    else if i % 5 == 0
        print("Buzz")
    else if i % 3 == 0
        print("Fizz")
    else
        print(i)
```
```output
1
2
Fizz
4
Buzz
Fizz
7
8
Fizz
Buzz
11
Fizz
13
14
FizzBuzz
```

## 2. How many primes up to 30
```flx
fn is_prime(n: number): bool
    if n < 2
        return false
    d = 2
    while d * d <= n
        if n % d == 0
            return false
        d++
    return true
count = 0
for n in 1..30
    if is_prime(n)
        count++
print(count)
```
```output
10
```

## 3. Greatest common divisor (Euclid)
```flx
fn gcd(a: number, b: number): number
    while b != 0
        r = a % b
        a = b
        b = r
    return a
print(gcd(48, 18))
```
```output
6
```

## 4. Average
```flx
scores = [70, 80, 90]
print(sum(scores) / len(scores))
```
```output
80
```

## 5. Digit sum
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

## 6. Temperature table
```flx
for c in [0, 10, 20, 30]
    f = c * 9 / 5 + 32
    print("{c}C = {f}F")
```
```output
0C = 32F
10C = 50F
20C = 68F
30C = 86F
```

## 7. Word count
```flx
print(len(split("the quick brown fox", " ")))
```
```output
4
```

## 8. Largest and smallest
```flx
xs = [4, 9, 2]
hi = xs[0]
lo = xs[0]
for x in xs
    hi = max(hi, x)
    lo = min(lo, x)
print(hi, lo)
```
```output
9 2
```

## 9. Invoice with tax
```flx
record Line
    item: text
    qty: number
    price: number
const TAX = 0.1
lines = [Line("Pen", 3, 2), Line("Book", 2, 10)]
subtotal = 0
for l in lines
    subtotal += l.qty * l.price
print(subtotal, subtotal * TAX, subtotal + subtotal * TAX)
```
```output
26 2.6 28.6
```

## 10. Grade function
```flx
fn grade(score: number): text
    if score >= 80
        return "A"
    else if score >= 60
        return "B"
    return "C"
print(grade(85), grade(65), grade(40))
```
```output
A B C
```

## 11. Leaderboard sorted by score
```flx
record Player
    name: text
    score: number
board = [Player("Ali", 70), Player("Siti", 95), Player("Raj", 82)]
n = len(board)
for i in 1..n
    for j in 0..n - 2
        if board[j].score < board[j + 1].score
            tmp = board[j]
            board[j] = board[j + 1]
            board[j + 1] = tmp
for p in board
    print(p.name, p.score)
```
```output
Siti 95
Raj 82
Ali 70
```

## 12. Text pyramid
```flx
for row in 1..4
    line = ""
    for k in 1..row
        line += "*"
    print(line)
```
```output
*
**
***
****
```

## 13. Countdown on one line
```flx
n = 5
while n > 0
    write(n)
    write(" ")
    n--
print("liftoff")
```
```output
5 4 3 2 1 liftoff
```

## 14. Collatz steps from 6
```flx
n = 6
steps = 0
while n != 1
    if n % 2 == 0
        n = n / 2
    else
        n = 3 * n + 1
    steps++
print(steps)
```
```output
8
```

## 15. A product page
```flx
style
    body: back #f4f6f8
    card: padding 16, round 12, back #ffffff
    price: bold, text #16a34a
record Product
    name: text
    price: number
fn show(item: Product)
    card
        h2 item.name
        p.price "RM " + to_text(item.price)
products = [Product("Pen", 2), Product("Bag", 40)]
page "Shop"
    h1 "Shop"
    for p in products
        show(p)
```
