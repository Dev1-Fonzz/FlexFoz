# FlexFoz specification (1.0 release candidate)

The nine laws that define the language are in `book/00-principles.md`. This file is the reference for grammar and limits.

## Grammar (indentation syntax)
    file      = { function | record | statement }
    function  = "fn" name "(" [ params ] ")" [ ":" type ] INDENT block
    record    = "record" name INDENT { name ":" type }
    statement = name "=" expr | "print" "(" expr { "," expr } ")" | "write" "(" ... ")" | "return" expr
              | "if" expr INDENT block [ "else" ( INDENT block | if ) ]
              | "while" expr INDENT block | "for" name "in" ( expr ".." expr | list ) INDENT block
              | "break" | "continue" | "const" name "=" literal
              | name op= expr | name "++" | name "--"
              | name "." field assign | name "[" expr "]" [ "." field ] assign
              | "push" "(" name "," expr ")" | "import" string
              | element | "page" title { "," option ":" string } INDENT block | style
    element   = tag [ "." class ] [ args ] [ INDENT block ]
    style     = "style" INDENT { name ":" property [ value ] { "," property [ value ] } }
    type      = "number" | "text" | "bool" | "list" type | record-name

`#` starts a comment. Braces, semicolons and a colon at the end of a line are not part of the language. A file may start with a byte order mark.

## Semantics
- A variable's type is fixed by its first value and checked before execution (L2, L3).
- Block variables end with the block. A function sees its parameters and `const` values only. Functions may be declared in any order (L6).
- `number` is a 64-bit float. Lists and records are copied on assignment (L5).
- `and` and `or` stop early (L4). Text inside elements is escaped (L7).
- Page options: `description`, `canonical`, `image`, `icon`, `theme`, `lang`. They add the matching meta, link and Open Graph tags.

## Limits
No file, network or process access (the command line `import` reads only `.flx` files inside the project folder). Enforced at compile time: source 1 MB, 200000 tokens, nesting 100, program 100000 instructions, one `page` per file, styles 60 KB, list literals 500 items.
Enforced at run time (`runtime error: ...`): string 64 KB, recursion 200, stack 1024, 2048 live slots, output 1 MB, list 100000 items, 4 million list items created per run, 64 MB of list data written per run, 50 million steps (5 million in Studio).

## Vocabulary
See `docs/VOCABULARY.md` (generated from `vocabulary/`).
