# Introduction

Logical models travel between many tools, and each tool reads the file formats it knows. This part
of the book covers `biodivine-lib-io-logical`, a library that reads, edits, writes and converts the
formats those tools use — `.aeon`, `.bnet`, BooleanNet, TabularQual, GINsim, MaBoSS, SBML-qual and
BMA — through one common intermediate model. This chapter is the tour: how to choose a format, what
a conversion looks like and what it reports, how a failed read tells you what is wrong and where,
how a multi-valued model becomes a Boolean one, and where the library stops. The chapters that
follow introduce each format on its own.

## Choosing a format

The format you read is usually decided by the file you have; the format you write is decided by the
tool you hand the result to. What the library asks you to know is which of the eight formats can
hold what your model needs. Here is the map, in one line per format:

* **`.aeon`** — a text format for Boolean networks that separates a model's *regulations* (who
  regulates whom, and how) from its *update functions* (the Boolean expressions that say when a
  variable changes level). The format of the AEON tools; the only one whose functions may call
  uninterpreted functions.
* **`.bnet`** — the truth-table format of the R package BoolNet: one expression per variable, in a
  fixed list of shapes.
* **BooleanNet** — the per-line rule format of the Python package of the same name, with initial
  values and ranks; the natural exchange format for simulation in Python.
* **TabularQual** — a spreadsheet format (CSV sheets or an XLSX workbook) whose rows describe the
  model's relations, update rules, parameters and notes; multi-valued, and pleasant to edit by hand
  in a spreadsheet program.
* **GINsim** — the `.zginml` archive of the GINsim software: the model together with its graph
  layout, its annotations and its initial states; multi-valued.
* **MaBoSS** — a `.bnd` network whose *rates* define the dynamics, together with its `.cfg` run
  configuration files; the exchange format of the MaBoSS tool.
* **SBML-qual** — SBML documents that describe qualitative, multi-valued models; the standard
  exchange format, readable by most tools that accept SBML. The [SBML part](../sbml/index.md) of
  this book introduces SBML and the library that reads it.
* **BMA** — the JSON and XML formats of the BMA tool, which describe the dynamics as *function
  tables*: for every variable, a list of input patterns with the levels they select.

Two questions usually decide:

* **Does your model have levels above `1`?** Only TabularQual, GINsim, SBML-qual and BMA can hold
  a multi-valued model. A multi-valued model reaches `.aeon`, `.bnet`, BooleanNet and MaBoSS
  through the Boolean encoding, which changes the dynamics and must be
  asked for.
* **What must survive the trip?** Layout survives GINsim; annotations and notes survive SBML-qual,
  TabularQual and GINsim; initial states survive BooleanNet, TabularQual, GINsim, MaBoSS and
  SBML-qual; rates survive MaBoSS only.

The crate documentation of `biodivine-lib-io-logical` carries the full comparison table — its
"The formats at a glance" section, repeated in the crate README — one row per feature (multi-valued
variables, update function, overlapping terms, initial states, regulations, annotations, layout,
rates, comments, constants, inputs) and one column per format, marking what each format cannot
express. It is the authoritative version of the table above; this chapter's examples only ever use
what every format in the table can hold.

## A first conversion

Here is a model, written by hand in `.aeon`: a chain of three variables, where `a` is an input,
`b` follows `a`, and `c` follows `b`.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/first_conversion.rs
:language: rust
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/first_conversion.py
:language: python
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
::::

Converting it to `.bnet` is a chain of two steps through the common model: the source format reads
*into* the common model, the target format writes *out of* it. In Rust that chain is two function
calls; in Python the `biodivine.convert` entry point does it in one call, picking both formats from
the files (the content of the source decides, the extension of the target names it):

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/first_conversion.rs
:language: rust
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/first_conversion.py
:language: python
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
::::

Two things in the written file are worth pausing on. `.bnet` has no place for a comment and no
place for a regulation, so both are dropped — and the report of the conversion says so (below).
And `.bnet` has no place for an *input* either: the input `a` is written as the identity function
`a, a`, which any reader of the file takes for what it is. An input that nothing references is
always written, never dropped.

The conversion is faithful in the sense the libraries promise: for every model, parsing what the
library wrote gives the same model back. The written file reads back, and every update function
survives the round trip:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/first_conversion.rs
:language: rust
:start-after: ANCHOR: roundtrip
:end-before: ANCHOR_END: roundtrip
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/first_conversion.py
:language: python
:start-after: ANCHOR: roundtrip
:end-before: ANCHOR_END: roundtrip
:dedent:
```
:::
::::

The same conversion is available from the command line, which is the shortest way to convert a
file you already have:

```sh
python -m biodivine convert model.aeon model.bnet
```

## Reports and diagnostics

Nothing is lost silently. A conversion that succeeds returns a `Conversion`: the converted value
and a `report` of everything the conversion dropped, rewrote or could not express. Each entry of
the report carries a **stable code in kebab-case** (the codes are listed in the crate
documentation), the **variable** the entry is about when there is one, and a **message** that says
what happened. Converting between two file formats is a chain of two steps, and the entries of both
steps belong to the one report. The model is the same small chain as above:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/reports_and_diagnostics.rs
:language: rust
:start-after: ANCHOR: report
:end-before: ANCHOR_END: report
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/reports_and_diagnostics.py
:language: python
:start-after: ANCHOR: report
:end-before: ANCHOR_END: report
:dedent:
```
:::
::::

A conversion that would change the **dynamics** of the model is not a success with a report: it is
an error — unless the options ask for it (the Boolean encoding is the
example this chapter meets). The error carries every entry that made it fail, in the same shape as
a report.

A failed read works the same way, one level earlier. A parser never gives up at the first problem:
it recovers at the next line or element and reports **every** problem it found, together, each with
a stable code, a message, and the **line and column** where the problem is. A model with two
mistakes on two lines yields two diagnostics, not one:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/reports_and_diagnostics.rs
:language: rust
:start-after: ANCHOR: broken
:end-before: ANCHOR_END: broken
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/reports_and_diagnostics.py
:language: python
:start-after: ANCHOR: broken
:end-before: ANCHOR_END: broken
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/reports_and_diagnostics.rs
:language: rust
:start-after: ANCHOR: diagnostics
:end-before: ANCHOR_END: diagnostics
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/reports_and_diagnostics.py
:language: python
:start-after: ANCHOR: diagnostics
:end-before: ANCHOR_END: diagnostics
:dedent:
```
:::
::::

A parse that succeeds *with complaints* — a syntax the format's grammar does not define but older
readers accepted, for instance — returns the model together with its warnings, and the warnings
travel with the model instead of failing the read.

## Multi-valued models and the Boolean encoding

Four of the eight formats hold levels above `1`: TabularQual, GINsim, SBML-qual and BMA. The other
four hold only `0` and `1`. The common model is multi-valued and never assumes Boolean, so a
Boolean format meets a multi-valued model at the door, and by default it refuses it: a conversion
that would change the dynamics is an error, and the error names the variable and its code,
`multi-level-variable`.

When you want the change anyway, the options ask for it, and the library applies the
**multi-valued-to-Boolean encoding**. Every variable `x` with maximum level `m` becomes `m` Boolean
variables `x_b1` to `x_bm`, one per level; the value of `x` in a state is its **highest active
bit**, so a valid state has all bits below the highest active one set as well. Comparisons follow:
`x >= k` is `x_bk | ... | x_bm`.

Here is a hand-written multi-valued model — `a` is Boolean, and `x` has the levels `0`, `1` and
`2`, rising to `2` exactly while `a` is on. (In Python the model is read from the BMA format, the
shortest hand-written multi-valued source; the Rust example builds the same model directly.)

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/boolean_encoding.rs
:language: rust
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/boolean_encoding.py
:language: python
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
::::

By default, the Boolean format refuses it:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/boolean_encoding.rs
:language: rust
:start-after: ANCHOR: refuse
:end-before: ANCHOR_END: refuse
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/boolean_encoding.py
:language: python
:start-after: ANCHOR: refuse
:end-before: ANCHOR_END: refuse
:dedent:
```
:::
::::

With the option that allows a change of dynamics — or by calling `boolean_encoding` on the common
model directly — the encoding applies, and the report says what happened, per encoded variable:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/boolean_encoding.rs
:language: rust
:start-after: ANCHOR: encode
:end-before: ANCHOR_END: encode
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/boolean_encoding.py
:language: python
:start-after: ANCHOR: encode
:end-before: ANCHOR_END: encode
:dedent:
```
:::
::::

**The encoding moves one level at a time.** With `t_k` the condition under which the update
function of `x` selects a level of at least `k`, bit `k` updates to
`(t_k & x_b(k-1)) | x_b(k+1)`, leaving out the bits that do not exist (`x_b0` and `x_b(m+1)`). The
two neighbours do the work: a bit can only turn on when the bit below it is on, and stays on while
the bit above it is on. From a valid state this moves the variable one level per step toward the
level the function selects — from level `0` to level `3` takes three steps — never the selected
level itself. It is a different dynamics from the original one, which is exactly why the encoding
is an option and never a default, and why the regulations are dropped by it: a regulation between
multi-valued variables has no counterpart among their bits, and every dropped regulation is
reported.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/boolean_encoding.rs
:language: rust
:start-after: ANCHOR: one-level
:end-before: ANCHOR_END: one-level
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/boolean_encoding.py
:language: python
:start-after: ANCHOR: one-level
:end-before: ANCHOR_END: one-level
:dedent:
```
:::
::::

The same statement holds for the BMA format itself, which describes the dynamics as a function
table that moves a multi-valued variable by one level per step; {ref}`bma-chapter` says where
that matters.

## Limitations

What these libraries do not do:

* **No simulation and no analysis.** They read, edit, write, convert and validate models; they do
  not compute trajectories, attractors or anything else about a model's behaviour. Simulation
  belongs to the tools a converted file is handed to.
* **Multi-valued `.aeon` is out of scope.** The `.aeon` support reads and writes the Boolean
  format; multi-valued `.aeon` models are a separate design and are not covered here. Nothing
  outside the `.aeon` crate assumes that an `.aeon` model is Boolean, and a multi-valued model is
  free to travel through the other formats.
* **The Boolean encoding, and BMA itself, move one level at a time.** Any conversion that applies
  the encoding, and any reading or writing of a multi-valued model as BMA, changes how fast a
  variable travels between levels; the report says so, per variable.
* **MaBoSS dynamics live in the rates.** A conversion to another format derives the Boolean
  function of every node from its rates with the parameter values of a configuration; the rates
  themselves have no place in the common model and are reported as dropped, and a `logic` attribute
  that disagrees with the rates is reported too. A parameter with no value, or a rate that cannot
  be decided from zero, is an error that names it. Population models are recognized and refused.
* **Probabilistic `.bnet` models parse but do not convert.** The common model cannot hold a
  probability, and the conversion says so.
* **Comments are not part of the common model.** A comment survives a round trip through its own
  format, but a conversion to another format drops it — and reports it. The same is true of the
  metadata a target format cannot write: initial levels, positions, display names, annotations.
* **Calls of uninterpreted functions are `.aeon` only.** No other format has a syntax for them,
  and a conversion that meets one is an error.
* **Names a format cannot express are an error by default.** The renaming option rewrites them
  injectively — no two variables collide after the rewrite — and the report carries the whole
  old-to-new mapping.

What remains is in the chapters that follow: one per format, on its syntax, its traps, and how to
read, edit and write it.