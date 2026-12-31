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
