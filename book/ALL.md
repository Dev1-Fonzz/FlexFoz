# The FlexFoz Book

One text for AI assistants and people. Chapters build on each other; chapter 0 holds the laws. Every example was run by the test suite.


---

# Chapter 0: Principles
> Summary: The nine laws every FlexFoz program obeys, and the way to think about a problem. Read this first.
> Keywords: laws, model, types, scope, evaluation, copies, safety, errors

FlexFoz checks a whole program before running it. A program that passes the check cannot fail with a type error while running. It can still stop at a resource limit or at a runtime error such as dividing by zero.

## The laws
- **L1 Structure.** A block is the group of lines indented deeper than the line above. There are no braces, semicolons or `end`.
- **L2 Types.** Every expression has exactly one type: number, text, bool, a list of one of those or of a record, or a record. The type is known before running.
- **L3 Variables.** The first assignment to a name declares it and fixes its type. The variable lives until the end of the block that declared it. Assigning a value of another type is an error.
- **L4 Order.** Expressions are evaluated left to right. `and` and `or` stop as soon as the answer is known.
- **L5 Copies.** Assigning or passing a list or record gives an independent value. Changing one never changes the other.
- **L6 Functions.** A function sees its parameters and `const` values, nothing else. It may be defined before or after its first use.
- **L7 Output.** `print`, `write` and every element append to one output stream. A web page is only text written to that stream.
- **L8 Safety.** A program cannot read files, use the network or start other programs. Resource limits stop runaway programs with an error.
- **L9 Errors.** Mistakes are reported as `line N: message` and always name the reason.

## L3 and L5 at work
```flx
x = 5
if x > 1
    y = x * 2
    print(y)
a = [1, 2]
b = a
b[0] = 99
print(a, b)
```
```output
10
[1, 2] [99, 2]
```

The variable `y` ended with the `if` block (L3):
```flx fail
if true
    y = 1
print(y)
```
```error
undefined name: y
```

## How to solve a problem
1. Name the data. A few values are variables, many values are a list, a group of fields is a record.
2. Write small functions that each do one thing.
3. Produce output with `print`, or with a `page` when the result is a web page.
4. Run `flexfoz check`. Read the error, fix the line it names, repeat.

## Pipeline
`source.flx` is turned into blocks (layout), then tokens, then checked and compiled, then run, then written to the output.

---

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

---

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

---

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

---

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

---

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

---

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

---

# Chapter 7: Records
> Summary: Grouping fields into a record, lists of records, updating fields, value semantics.
> Keywords: record, field, constructor, list of records, struct, class

## Rules
- `record Name` followed by indented `field: type` lines declares a record. Field types are number, text or bool. Declare records at the top level.
- `Name(v1, v2, ...)` creates one. Values come in field order.
- `p.field` reads, `p.field = v` and `p.field += v` write. `items[i].field = v` writes inside a list.
- Records are copied on assignment (L5).
- There are no classes, methods or inheritance. Put behaviour in functions that take the record.

## Examples
```flx
record Point
    x: number
    y: number
p = Point(3, 4)
print(p.x, p.y)
p.x = 10
print(p)
```
```output
3 4
(10, 4)
```

A function over a record:
```flx
record Point
    x: number
    y: number
fn dist(p: Point): number
    return sqrt(p.x * p.x + p.y * p.y)
print(dist(Point(3, 4)))
```
```output
5
```

Copies are independent (L5):
```flx
record Point
    x: number
    y: number
a = Point(1, 2)
b = a
b.x = 99
print(a.x, b.x)
```
```output
1 99
```

Lists of records:
```flx
record Item
    name: text
    price: number
items = [Item("Pen", 2), Item("Book", 15)]
total = 0
for it in items
    total += it.price
print(total)
items[0].price = 3
print(items[0].price + items[1].price)
```
```output
17
18
```

## Common mistakes
```flx fail
record R
    a: number
x = R(1)
print(x.b)
```
```error
unknown field: b
```
```flx fail
record R
    a: number
x = R("s")
```
```error
type mismatch
```

## Exercises
1. Declare `Book(title, pages)` and print the total pages of two books.
2. Write `discount(item, percent)` that returns the new price.

## Solutions
```flx
record Book
    title: text
    pages: number
a = Book("A", 120)
b = Book("B", 80)
print(a.pages + b.pages)
```
```output
200
```
```flx
record Item
    name: text
    price: number
fn discount(item: Item, percent: number): number
    return item.price - item.price * percent / 100
print(discount(Item("Bag", 200), 25))
```
```output
150
```

---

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

---

# Chapter 9: Pages and elements
> Summary: Writing HTML with elements instead of tags: page, nesting, attributes, classes, escaping.
> Keywords: page, element, html, attribute, class, href, escape, h1, ul, table

## Rules
- An element line is `tag content`. Children are indented below it. The tag is any name from the vocabulary list (div, p, h1, ul, li, table, tr, td, a, img, button, ...).
- `tag.class content` adds a class. A style name alone (for example `card`) becomes a `div` with that class.
- Attributes are `name: value`. They may come before or after the content.
- `href`, `src` and `on...` attributes accept only plain string literals, so user data cannot become a link or a script.
- Text and numbers inside elements are escaped automatically (L7).
- `img`, `br`, `hr`, `input`, `meta` and `link` have no content and no children.
- `page "Title"` writes the whole document and puts its children in the body. A file may contain one page, and a page needs at least one child.

- Page options add search and sharing tags: `page "Title", description: "text", canonical: "https://example.com/", image: "https://example.com/card.png", icon: "logo.svg", theme: "#0b1020", lang: "en"`. Values must be quoted text.

## Examples
Elements work anywhere, even without `page`:
```flx
ul
    li "One"
    li "Two"
a "Docs", href: "https://example.com"
img src: "logo.png", alt: "Logo"
br
```
```output
<ul><li>One</li><li>Two</li></ul><a href="https://example.com">Docs</a><img src="logo.png" alt="Logo"><br>
```

```flx
p.note "Hi"
```
```output
<p class="note">Hi</p>
```

Escaping:
```flx
danger = "<b>bold</b> & more"
p danger
```
```output
<p>&lt;b&gt;bold&lt;/b&gt; &amp; more</p>
```

A whole page:
```flx
page "Hello"
    h1 "Hello, world"
    p "Made with FlexFoz."
```
```output
<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Hello</title></head><body><h1>Hello, world</h1><p>Made with FlexFoz.</p></body></html>
```

A page with a description:
```flx
page "T", description: "D"
    p "x"
```
```output
<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>T</title><meta name="description" content="D"><meta property="og:title" content="T"><meta property="og:type" content="website"><meta property="og:description" content="D"></head><body><p>x</p></body></html>
```

## Common mistakes
```flx fail
link = "https://example.com"
a "Open", href: link
```
```error
only a string literal
```
```flx fail
page "A"
```
```error
at least one element
```
Do not build HTML by printing text. Use elements.

## Exercises
1. Write a list of three links.
2. Show a number `n = 5` inside a paragraph.

## Solutions
```flx
ul
    li
        a "A", href: "https://a.example"
    li
        a "B", href: "https://b.example"
    li
        a "C", href: "https://c.example"
```
```output
<ul><li><a href="https://a.example">A</a></li><li><a href="https://b.example">B</a></li><li><a href="https://c.example">C</a></li></ul>
```
```flx
n = 5
p "Value: {n}"
```
```output
<p>Value: 5</p>
```

---

# Chapter 10: Styles
> Summary: The style block, selectors, the 21 properties, Malay aliases, and how styles become CSS.
> Keywords: style, css, padding, margin, back, text, round, size, class, selector, color

## Rules
- A `style` block holds lines `name: property value, property value`. A one-line form also works: `style card: padding 16`.
- A name that is an HTML tag (`body`, `h1`, `table`, `button`) styles that tag. Any other name is a class.
- Properties: `padding margin gap width height border round size back text bold center row max-width font line wrap align shadow deco scroll`.
  - `size 28` is `font-size`, `text #333` is the text color, `back #fff` is the background, `round 8` is `border-radius`, `row` is `display:flex`.
  - `font system-ui`, `line 1.6` and `align center` take plain values; `scroll` lets wide content scroll sideways; `wrap` lets a row wrap; `shadow 0 4 12 #00000022` makes a shadow; `deco none` removes underlines.
  - Plain numbers become px. `border 1 solid #ccc` and `padding 10 18` take several values.
- Colors are written like `#0c4ff5`. A `#` followed by a space starts a comment.
- Malay aliases exist: `warna`, `latar`, `jarak-dalam`, `jarak-luar`, `ruang`, `lebar`, `tinggi`, `sempadan`, `bulat`, `saiz`, `saiz fon`, `tebal`, `tengah`, `baris`, `lebar-maks`, `fon`, `jajaran`, `bayang`. Prefer English in shared code.
- Only these properties exist. Others are rejected with a hint.

## Examples
```flx
style
    card: padding 16, round 12, back #ffffff
    body: back #f4f6f8
page "S"
    card
        p "Hi"
```
```output
<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>S</title><style>.card{padding:16px;border-radius:12px;background:#ffffff}body{background:#f4f6f8}</style></head><body><div class="card"><p>Hi</p></div></body></html>
```

Malay names produce the same CSS:
```flx
style
    kotak: jarak-dalam 8, warna #0c4ff5, saiz fon 28
page "A"
    kotak
        h1 "x"
```
```output
<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>A</title><style>.kotak{padding:8px;color:#0c4ff5;font-size:28px}</style></head><body><div class="kotak"><h1>x</h1></div></body></html>
```

## Common mistakes
```flx fail
style
    card: pading 16
```
```error
did you mean 'padding'
```
```flx fail
style
    card: wobble 4
```
```error
unknown style property
```

## Exercises
1. Style a button: green background, white text, rounded 6, padding 10 18.
2. Make a row of two cards with a 12 px gap.

## Solutions
```flx
style
    button: back #16a34a, text #ffffff, round 6, padding 10 18
page "B"
    button "Save"
```
```output
<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>B</title><style>button{background:#16a34a;color:#ffffff;border-radius:6px;padding:10px 18px}</style></head><body><button>Save</button></body></html>
```
```flx
style
    cards: row, gap 12
    card: padding 12, border 1 solid #cccccc
page "Cards"
    cards
        card
            p "One"
        card
            p "Two"
```

---

# Chapter 11: Pages from data
> Summary: Components, loops that write elements, tables and dashboards built from records and lists.
> Keywords: component, table, loop, dashboard, record, data, page, kpi

## Rules
- A component is a function without a return type. Its body is elements. Call it like a statement.
- Loops and `if` work inside elements, so data decides what is written.
- Compute values first, then show them. Keep logic out of the page block when possible.

## Examples
A component used twice:
```flx
fn badge(label: text)
    span.badge label
badge("new")
badge("sale")
```
```output
<span class="badge">new</span><span class="badge">sale</span>
```

A table from a list of records:
```flx
record Row
    name: text
    qty: number
rows = [Row("Pen", 2), Row("Book", 1)]
table
    for r in rows
        tr
            td r.name
            td r.qty
```
```output
<table><tr><td>Pen</td><td>2</td></tr><tr><td>Book</td><td>1</td></tr></table>
```

Choosing what to show:
```flx
stock = 3
if stock == 0
    p "Sold out"
else
    p "In stock: {stock}"
```
```output
<p>In stock: 3</p>
```

A dashboard with a shared component:
```flx
const RATE = 0.06
style
    body: back #0b1220
    grid: row, gap 12
    card: padding 14, round 12, back #111a2e, text #e6edf3
fn kpi(label: text, value: number)
    card
        p label
        h2 value
sales = [120, 340, 560]
total = sum(sales)
page "Dashboard"
    h1 "Sales"
    grid
        kpi("Total", total)
        kpi("Tax", total * RATE)
        kpi("Orders", len(sales))
```

An inventory page with a total row:
```flx
record Product
    name: text
    price: number
    stock: number
fn row(p: Product)
    tr
        td p.name
        td p.price
        td p.stock
items = [Product("Laptop", 5500, 15), Product("Mouse", 80, 40)]
value = 0
for p in items
    value += p.price * p.stock
page "Inventory"
    h1 "Inventory"
    table
        tr
            th "Name"
            th "Price"
            th "Stock"
        for p in items
            row(p)
    p "Stock value: {value}"
```

## Exercises
Make a page that lists three products with their prices and shows the cheapest one.

## Solution
```flx
record Product
    name: text
    price: number
items = [Product("A", 30), Product("B", 12), Product("C", 25)]
cheapest = items[0]
for p in items
    if p.price < cheapest.price
        cheapest = p
page "Products"
    ul
        for p in items
            li p.name + ": " + to_text(p.price)
    p "Cheapest: " + cheapest.name
```

---

# Chapter 12: Projects and tools
> Summary: The command line, splitting a project into files, formatting, building for a website.
> Keywords: import, build, check, fmt, run, project, cli, version

## Commands
| Command | What it does |
|---|---|
| `flexfoz run file.flx` | Run and print the output |
| `flexfoz check file.flx` | Check only; prints `OK` or the error |
| `flexfoz build file.flx out.html` | Run and save the output as a file (creates folders) |
| `flexfoz fmt file.flx` | Tidy indentation in place. `--check` only reports |
| `flexfoz --version` | Engine version |

## Splitting a project
```text
site/
    main.flx
    util/
        math.flx
        cards.flx
```
`main.flx`:
```text
import "util/math.flx"
import "util/cards.flx"

page "Home"
    kpi("Total", gcd(48, 18))
```
Rules:
- `import` works on the command line. Studio resolves imports between its own project files.
- The path must end in `.flx` and stay inside the folder of the main file. `..` and absolute paths are refused.
- An imported file may contain only `fn` and `style` at the top level.
- A file is loaded once, even if imported twice.
- Errors name the file and line, for example `util/math.flx: line 3: ...`.

## Publishing
`flexfoz build site/main.flx dist/index.html` produces plain HTML and CSS. Upload `dist/` to any static host.

## Formatting
`fmt` uses 4 spaces, removes trailing spaces and keeps at most one blank line.
```text
x = 1
if x == 1
      print("a")
```
becomes
```text
x = 1
if x == 1
    print("a")
```

---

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

---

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

---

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
