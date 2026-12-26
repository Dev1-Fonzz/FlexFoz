# FlexFoz 0.8 Specification (draft)

## Grammar (indentation syntax)
    file      = { function | statement }
    function  = "fn" name "(" [ params ] ")" [ ":" type ] INDENT block
    statement = name "=" expr | "print" "(" expr ")" | "return" expr
              | "if" expr INDENT block [ "else" ( INDENT block | if ) ] | "while" expr INDENT block | "for" name "in" ( expr ".." expr | list ) INDENT block
              | "record" name INDENT { name ":" type } | name "." field assign | name "[" expr "]" "." field assign
              | "push" "(" name "," expr ")" | name "[" expr "]" "=" expr | "import" string
              | element | "page" [ expr ] INDENT block | style
    element   = tag [ "." class ] [ args ] [ INDENT block ]
    style     = "style" INDENT { name ":" property [ value ] { "," property [ value ] } }
    type      = "number" | "text" | "bool"

`#` starts a comment. A file whose first line is `_ <` uses the legacy brace syntax.

## Semantics
- A variable's type is fixed by its first value and checked before execution.
- Block variables end with the block. Functions are declared before use and cannot read outer variables.
- `number` is a 64-bit float.

## Limits
No file, network or process access (the command line `import` reads only `.flx` files inside the project folder). Enforced at compile time: source 1 MB, 200000 tokens, nesting 100, program 100000 instructions, one `page` per file, styles 60 KB.
Enforced at run time (`runtime error: ...`): string 64 KB, recursion 200, stack 1024, 2048 live slots, output 1 MB,
list 100000 items, 4 million list items created per run, 64 MB of list data written per run, 50 million steps (5 million in Studio).

## Roadmap
Lists and records, `for`, `and`/`or`/`not`, modules, standard library with capabilities, FFI, web and UI, tooling, 1.0 audit.
