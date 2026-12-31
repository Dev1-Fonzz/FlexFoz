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
