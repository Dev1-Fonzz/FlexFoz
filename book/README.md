# FlexFoz book

16 chapters for AI assistants and people. Chapter 0 holds the nine laws; the rest apply them with worked examples, common mistakes, exercises and solutions.

| Need | Read |
|---|---|
| How the language thinks | 00 |
| Syntax for values, operators, decisions, loops | 01 to 04 |
| Functions, lists, records, text | 05 to 08 |
| Web pages, styles, pages from data | 09 to 11 |
| Command line, multi-file projects | 12 |
| An error message you do not understand | 13 |
| Limits and safety | 14 |
| Solved problems to copy from | 15 |

For an AI chat, paste `ALL.md` (about 8,000 words). For a small context, paste `../llms.txt` and only the chapters listed in `index.json` that match the task.

Every `flx` code block is checked by `python3 tools/book.py test`. A block followed by an `output` block must print exactly that. A `flx fail` block followed by an `error` block must fail with that text.
