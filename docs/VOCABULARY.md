# FlexFoz vocabulary

Generated from `vocabulary/*.json`. Edit those files, then run `python3 tools/vocab.py generate`.

## Keywords

| Word | Meaning | Malay | Syntax | Since |
|---|---|---|---|---|
| `fn` | Declare a function. Without a return type it is a component that writes elements. | Takrif fungsi. Tanpa jenis pulangan ia ialah komponen. | `fn name(a: number): number` | 0.8 |
| `return` | Give a value back from a function. | Pulangkan nilai daripada fungsi. | `return expr` | 0.8 |
| `if` | Run a block when a condition is true. | Jalankan blok jika syarat benar. | `if condition` | 0.8 |
| `else` | Run a block when the condition is false. May be followed by if. | Jalankan blok jika syarat palsu. | `else` | 0.8 |
| `while` | Repeat a block while a condition is true. | Ulang blok selagi syarat benar. | `while condition` | 0.8 |
| `print` | Write values separated by a space, then a new line. Text may contain {name} to insert a variable. | Tulis nilai ke output. | `print(a, b, c)` | 0.8 |
| `true` | Boolean literal. | Nilai logik benar. | `true` | 0.8 |
| `false` | Boolean literal. | Nilai logik palsu. | `false` | 0.8 |
| `page` | Write a full HTML page; its block becomes the body and all style blocks become its CSS. | Hasilkan halaman HTML penuh. | `page "Title"` | 1.0 |
| `style` | Define style classes with short property names. Compiles to CSS. | Takrif kelas gaya. Dijana menjadi CSS. | `style` | 1.0 |
| `for` | Repeat a block for each whole number from start to end, inclusive. | Ulang blok untuk setiap nombor bulat dari mula hingga akhir. | `for i in 1..5` | 1.0 |
| `in` | Part of for. | Sebahagian daripada for. | `for name in a..b` | 1.0 |
| `and` | True when both sides are true. Stops early when the left side is false. | Benar jika kedua-dua benar. | `a and b` | 1.0 |
| `or` | True when either side is true. Stops early when the left side is true. | Benar jika salah satu benar. | `a or b` | 1.0 |
| `not` | Reverse a bool. | Terbalikkan nilai logik. | `not a` | 1.0 |
| `list` | A list of numbers, text or bool. Literal [1, 2, 3], empty list: list number, type: list number. | Senarai nombor, teks atau logik. | `xs = [1, 2]  \|  xs = list text` | 1.0 |
| `push` | Add a value to the end of a list variable. Lists hold up to 100000 items. | Tambah nilai di hujung senarai. | `push(xs, value)` | 1.0 |
| `import` | Load functions and styles from another .flx file. Command line only; the path must stay inside the project folder. | Ambil fungsi dan gaya daripada fail lain. | `import "util/math.flx"` | 1.0 |
| `const` | Top-level read-only value (number, text or bool literal). Functions can read it. | Nilai tetap peringkat atas. Fungsi boleh membacanya. | `const NAME = literal` | 1.0 |
| `break` | Leave the current loop. | Keluar dari gelung. | `break` | 1.0 |
| `continue` | Skip to the next loop turn. | Terus ke pusingan seterusnya. | `continue` | 1.0 |
| `write` | Like print but without a new line. Accepts several values. | Seperti print tanpa baris baharu. | `write(a, b)` | 1.0 |
| `record` | Declare a named group of fields (number, text or bool). Create with Name(values), read p.field, write p.field = value. Records can go in lists and functions. | Takrif jenis data bernama dengan beberapa medan. | `record Name` | 1.0 |

## Types

| Type | Meaning | Malay |
|---|---|---|
| `number` | 64-bit floating point number. | Nombor titik terapung 64-bit. |
| `text` | UTF-8 text, up to 64 KB. | Teks UTF-8, sehingga 64 KB. |
| `bool` | true or false. | Nilai logik. |

## Built-in functions

| Function | Meaning | Malay |
|---|---|---|
| `to_text(value): text` | Turn a number, text or bool into text. | Tukar nilai kepada teks. |
| `to_number(text): number` | Read a number from text. Stops the program if invalid. | Baca nombor daripada teks. |
| `len(text or list): number` | Number of characters in text, or items in a list. | Bilangan aksara dalam teks. |
| `sqrt(number): number` | Square root. Negative input stops the program. | Punca kuasa dua. |
| `floor(number): number` | Round down to a whole number. | Bulatkan ke bawah. |
| `abs(number): number` | Absolute value. | Nilai mutlak. |
| `round(number): number` | Round to the nearest whole number. | Bulatkan. |
| `ceil(number): number` | Round up. | Bulatkan ke atas. |
| `max(number, number): number` | Larger of two numbers. | Nombor lebih besar. |
| `min(number, number): number` | Smaller of two numbers. | Nombor lebih kecil. |
| `sum(list number): number` | Add all numbers in a list. | Jumlah semua nombor. |
| `range(number, number): list number` | Whole numbers from a to b, inclusive. | Senarai nombor bulat. |
| `upper(text): text` | Upper case. | Huruf besar. |
| `lower(text): text` | Lower case. | Huruf kecil. |
| `trim(text): text` | Remove spaces at both ends. | Buang ruang di hujung. |
| `contains(text, text): bool` | True when the first text contains the second. | Teks mengandungi teks lain. |
| `split(text, text): list text` | Split text at a separator. | Pecahkan teks. |
| `join(list text, text): text` | Join a list with a separator. | Sambung senarai. |

## Operators

| Operator | Meaning | Precedence |
|---|---|---|
| `+` | Add numbers or join text. | 2 |
| `-` | Subtract, or negate when unary. | 2 |
| `*` | Multiply. | 3 |
| `/` | Divide. Dividing by zero stops the program. | 3 |
| `%` | Remainder. | 3 |
| `==` | Equal. | 1 |
| `!=` | Not equal. | 1 |
| `<` | Less than. | 1 |
| `<=` | Less than or equal. | 1 |
| `>` | Greater than. | 1 |
| `>=` | Greater than or equal. | 1 |
| `=` | Assign. The first value fixes the type. | 0 |
| `+=` | Add to a variable (also joins text). | 0 |
| `-=` | Subtract from a variable. | 0 |
| `*=` | Multiply a variable. | 0 |
| `/=` | Divide a variable. | 0 |
| `%=` | Remainder into a variable. | 0 |
| `++` | Add 1 to a variable (statement). | 0 |
| `--` | Subtract 1 from a variable (statement). | 0 |

## Symbols

| Symbol | Meaning |
|---|---|
| `#` | Comment until end of line. |
| `"..."` | Text literal. Escapes: \n \t \\ \" \'. |
| `"""..."""` | Multi-line text literal. |
| `:` | Type annotation (n: number) and attribute (class: "x"). |
| `.` | Add a class to an element: p.big "text". |
| `,` | Separate parameters, arguments, attributes and style properties. |
| `( )` | Group an expression or call a function. |
| `..` | Range in for: 1..5 means 1, 2, 3, 4, 5. |

## Elements

| Element | Kind | Meaning |
|---|---|---|
| `html` | container | Document root |
| `head` | container | Document metadata |
| `body` | container | Page content |
| `title` | container | Page title |
| `meta` | void | Metadata, no content |
| `style` | raw | CSS text, literal only |
| `script` | raw | JavaScript text, literal only |
| `header` | container | Page or section header |
| `footer` | container | Page or section footer |
| `main` | container | Main content |
| `section` | container | Section |
| `nav` | container | Navigation |
| `aside` | container | Side content |
| `div` | container | Generic block |
| `span` | container | Generic inline |
| `h1` | container | Heading level 1 |
| `h2` | container | Heading level 2 |
| `h3` | container | Heading level 3 |
| `p` | container | Paragraph |
| `a` | container | Link |
| `b` | container | Bold text |
| `ul` | container | Bulleted list |
| `ol` | container | Numbered list |
| `li` | container | List item |
| `table` | container | Table |
| `thead` | container | Table head |
| `tbody` | container | Table body |
| `tr` | container | Table row |
| `th` | container | Header cell |
| `td` | container | Cell |
| `button` | container | Button |
| `label` | container | Form label |
| `input` | void | Input field, no content |
| `br` | void | Line break, no content |
| `hr` | void | Divider, no content |
| `form` | container | Form |
| `select` | container | Dropdown |
| `option` | container | Dropdown option |
| `img` | void | Image, no content |
| `pre` | container | Preformatted text; keeps line breaks. |
| `code` | container | Code text. |
| `strong` | container | Strong emphasis. |
| `link` | void | Document link such as an icon or canonical address, no content. |

## Style properties

| Property | CSS | Value | Meaning | Malay aliases |
|---|---|---|---|---|
| `padding` | `padding` | size | Inner space. | jarak-dalam |
| `margin` | `margin` | size | Outer space. | jarak-luar |
| `gap` | `gap` | size | Space between children. | ruang |
| `width` | `width` | size | Width. | lebar |
| `height` | `height` | size | Height. | tinggi |
| `border` | `border` | size | Border, e.g. border 1 solid #333. | sempadan |
| `round` | `border-radius` | size | Rounded corners. | bulat |
| `size` | `font-size` | size | Text size. | saiz, saiz-fon |
| `back` | `background` | raw | Background color. | latar |
| `text` | `color` | raw | Text color. | warna |
| `bold` | `font-weight:bold` | none | Bold text. | tebal |
| `center` | `text-align:center` | none | Center text. | tengah |
| `row` | `display:flex` | none | Lay children out in a row. | baris |
| `max-width` | `max-width` | size | Largest width. | lebar-maks |
| `font` | `font-family` | raw | Font family, one name such as system-ui or monospace. | fon |
| `line` | `line-height` | raw | Line height as a plain number, for example 1.6. |  |
| `wrap` | `flex-wrap:wrap` | none | Let a row wrap onto new lines. |  |
| `align` | `text-align` | raw | Text alignment: left, center or right. | jajaran |
| `shadow` | `box-shadow` | size | Shadow, for example shadow 0 4 12 #00000022. | bayang |
| `deco` | `text-decoration` | raw | Text decoration such as none or underline. |  |
| `scroll` | `overflow-x:auto` | none | Scroll sideways when content is too wide. |  |

## Planned (not supported yet)

| Word | Purpose |
|---|---|
| `export` | Share a name with other files. |
| `try` | Handle an error. |
| `catch` | Handle an error. |
| `ask` | Read a value typed by the user. |
| `file` | Read and write files with permission. |
| `http` | Network access with permission. |
| `on` | Respond to a click or event in a page. |
| `map` | Look up values by key. |

