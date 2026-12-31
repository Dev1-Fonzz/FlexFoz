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
