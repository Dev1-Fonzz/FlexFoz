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
