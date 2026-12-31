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
