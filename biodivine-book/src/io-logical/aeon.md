# The .aeon format

The `.aeon` format is the text format of the AEON tools. A file is a list of lines, and every
line is one of four things: a **regulation** between two variables, an **update function** of one
variable, a comment, or an `#!` annotation. What makes the format worth knowing is that it keeps
the two halves of a model apart: the regulations are the picture of the network — who regulates
whom, and how — while the update functions are the Boolean expressions that say when a variable
changes level. A reader of the file can take either half alone.

The crate `biodivine-lib-io-aeon` reads and writes the format, and the module `aeon` of
`biodivine-lib-io-logical` converts between it and the common model. This chapter reads, edits
and writes a model, and then walks the traps of the format: its operator structure, its calls of
uninterpreted functions, and its one rule for names.

## Syntax

A regulation is a source, an arrow, and a target. The arrow carries the sign: `>` is positive,
`-|` negative, `-?` unknown, and a trailing `?` marks the regulation non-observable. An update
function is `$target: expression`, where the expression is built from variable names, the
constants `true`, `false`, `0` and `1`, the operators `!`, `&`, `|`, `^`, `=>` and `<=>`,
parentheses, and calls of uninterpreted functions:

```text
# A regulation: a activates b; b inhibits c.
a -> b
b -| c

# A non-observable negative regulation.
c -|? a

# Update functions: b changes level exactly while a is on.
$b: a
$c: !b
```

Comments are `#` lines and annotations are `#!` lines of the shape `#!path: value`; both are
part of the model, kept in file order and written back. The constants `True` and `False` are
outside the documented grammar — older readers accepted them, and they parse with the warning
`constant-outside-grammar`.

## Reading

`AeonModel::parse` reads the text into a model and its warnings; a text that does not parse
raises a `ParseError` carrying **every** diagnostic it found, each with a stable code and a line
and column. The model keeps what the file says: the order of the lines, the comments, the
annotations, the regulations with their signs and observability marks, and the update functions.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/aeon_round_trip.rs
:language: rust
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
```{literalinclude} ../../examples/io_logical/aeon_round_trip.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/aeon_round_trip.py
:language: python
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
```{literalinclude} ../../examples/io_logical/aeon_round_trip.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

A comment is kept as the text that follows the `#`, the space included, and an annotation as its
path segments and its value. A variable is a regulation endpoint or a function target, in the
order the file first mentions it.

## Editing and converting

Editing a model keeps the file order: `set_update_function` replaces a function **in place**,
while an added regulation or function is appended where the file goes on. Removing an element
returns it. The format allows one regulation per ordered pair, so adding a pair twice is an
error, not a duplicate — the same rule the parser enforces on a file.

The Python wrapper covers reading, the model protocols and the conversions; the structured
editing API of every format is reachable through the native module `biodivine_sys.io_logical`,
which mirrors the Rust API one to one. What the Python side does with the model instead of
editing it is convert it — into the common model, where the update functions survive and the
comments and annotations are reported as dropped.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/aeon_round_trip.rs
:language: rust
:start-after: ANCHOR: edit
:end-before: ANCHOR_END: edit
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/aeon_round_trip.py
:language: python
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
::::

## Writing

Printing gives the file format back, and parsing it again gives the same model: for every model
`m`, `parse(m.to_string()) == m`. Only the spacing of an annotation is canonicalised
(`#!path: value`); the order of the lines is the order the model holds them.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/aeon_round_trip.rs
:language: rust
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/aeon_round_trip.py
:language: python
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
::::

## Conversion

The `aeon` module of `biodivine-lib-io-logical` converts in both directions; the
[Introduction](introduction.md) covers conversions, reports and options in general. Three things
are specific to `.aeon`:

* **Regulations survive.** `.aeon` has a syntax for them, unlike [`.bnet`](bnet.md) and
  [BooleanNet](booleannet.md), which have none: the sign maps onto the common sign, and the
  observability mark onto the common essentiality. A dual sign has no place here and is reported
  (`sign-not-expressible`).
* **An input is written without a function.** A variable that nothing regulates and no function
  mentions is an input, and the format's way of saying so is silence: the regulation line is the
  whole of what it says about the variable. An input that nothing else references at all is
  written with the identity function and reported (`input-as-identity`). The other Boolean
  formats encode an input as a function instead — [`.bnet`](bnet.md) writes `x, x`, and
  [BooleanNet](booleannet.md) writes `x* = x` — so converting between the two families changes
  what the file says about inputs while the model stays the same.
* **Calls of uninterpreted functions are `.aeon` only.** No other format has a syntax for them,
  and a conversion that meets one is an error (`call-not-expressible`).

## Traps

### Operator structure

Every binary operator of the format groups to the **right**: `a & b & c` is the tree
`a & (b & c)`, exactly as the reference implementation builds it. The precedence, from loosest
to tightest, is `<=>`, `=>`, `|`, `&`, `^`, and `!` binds tightest of all — so `a & b ^ c` is
`a & (b ^ c)`. Operator data is not universal across the formats: every format defines its own
dialect, and a chain that reads one way in one file can group the other way in another —
[TabularQual](tabular-qual.md) puts `&` tighter than `^`, the **opposite** of here, so the same
text `a & b ^ c` is `(a & b) ^ c` there.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/aeon_expressions.rs
:language: rust
:start-after: ANCHOR: associativity
:end-before: ANCHOR_END: associativity
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/aeon_expressions.py
:language: python
:start-after: ANCHOR: associativity
:end-before: ANCHOR_END: associativity
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/aeon_expressions.rs
:language: rust
:start-after: ANCHOR: precedence
:end-before: ANCHOR_END: precedence
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/aeon_expressions.py
:language: python
:start-after: ANCHOR: precedence
:end-before: ANCHOR_END: precedence
:dedent:
```
:::
::::

### Calls

A name that is not a variable is the name of an **uninterpreted function**: the format has no
meaning of its own for it, and the model only requires that every use of the name take the same
number of arguments (a bare use counts as zero). A name that is a variable can never be called:
a name is either a variable or an uninterpreted function, never both.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/aeon_expressions.rs
:language: rust
:start-after: ANCHOR: calls
:end-before: ANCHOR_END: calls
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/aeon_expressions.py
:language: python
:start-after: ANCHOR: calls
:end-before: ANCHOR_END: calls
:dedent:
```
:::
::::

### Names

The constants `true`, `false`, `0` and `1` are never names: inside a function they are the
constants, and a variable named `1` — which would read as `true` — is refused with
`constant-name`. The same definition of a name applies everywhere, in regulations, in function
targets and inside functions: Unicode letters and numbers, `_`, `{` and `}`. (Older readers
accepted `{}` and non-ASCII names only inside functions; this crate reports the same rule
everywhere.)

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/aeon_expressions.rs
:language: rust
:start-after: ANCHOR: names
:end-before: ANCHOR_END: names
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/aeon_expressions.py
:language: python
:start-after: ANCHOR: names
:end-before: ANCHOR_END: names
:dedent:
```
:::
::::

### What the format does not hold

The `.aeon` support reads and writes the **Boolean** format: multi-valued `.aeon` models are a
separate design and are out of scope here. Nothing in the model assumes or forbids more than the
file says, and a multi-valued model is free to travel through the other formats — but this crate
does not interpret one. A name a target format cannot express is an error by default; the
renaming option rewrites names injectively, with the mapping in the report (the
[`.bnet` chapter](bnet.md) has an example).