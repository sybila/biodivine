(bma-chapter)=
# Working with BMA models

BMA is the exchange format of the BMA tool for Boolean and multi-valued networks. A model
exists in two serialisations — JSON and XML — that describe the same model: its variables
and their levels, the *function table* that gives the update of every variable as a list
of input patterns with the levels they select, the regulatory relationships between
variables, a layout tree and metadata.

The crate `biodivine-lib-io-bma` reads and writes both serialisations, evaluates a function
table in a state, and checks a model. (It also converts to `biodivine-lib-param-bn` behind
its `param-bn` feature; this book documents the conversion through the common model
instead, and builds the crate without that feature.) The `bma` module of
`biodivine-lib-io-logical` converts between BMA and the other formats through the common
`LogicalModel`, and the Python API is `biodivine.io_bma`, with the conversions in
`biodivine.io_logical.bma`.

## The format

A model is a *network*, a *layout* and *metadata*. The network holds the variables and the
relationships:

* A **variable** has an id, a name (free text — it may be empty and need not be unique), a
  level range and a *formula*: arithmetic over references `var(id)` to other variables, the
  aggregations `min`, `max` and `avg`, the functions `ceil`, `floor` and `abs`, and the four
  arithmetic operations. The value of the formula is the variable's next level. There are no
  inputs: every variable carries a formula, and a variable that has none takes the default
  function BMA gives it — the average of its activators minus the average of its inhibitors,
  `0` when it has neither.
* A **relationship** has an id and two endpoints, and its type is `Activator` or `Inhibitor`
  (the format reads other types too, as an unknown type).

The JSON serialisation keeps the layout in its own section, with one entry per variable; the
XML serialisation stores the layout of a variable *inside* the variable element, which is
the asymmetry the reading section below returns to.

The model of this chapter is a hand-written three-variable network, the same in both
languages: `a` follows `b`, `b` sits one level above `a`, both with the levels `0`, `1` and
`2`, and `c` is a Boolean copy of `a`.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/reading.rs
:language: rust
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/reading.py
:language: python
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
::::

## Reading and writing

`from_json_string` and `from_xml_string` read the two serialisations; `to_json_string` and
`to_xml_string` write them. A document that does not read is a `BmaFormatError` that names
the format that failed. The model keeps what the document says, including a formula the
parser cannot read — that is kept as text, with the error that says why it does not read
(see the checking section below).

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/reading.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/reading.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

The Python wrapper adds the protocols that fit a model: `str(model)` is the JSON text,
`repr` a short summary, `==` compares models, and `len`, `in` and iteration run over the
variable names (`in` also accepts a variable id); `from_json_file` and `from_xml_file` read
a file.

The JSON round trip is exact. The XML round trip is not: the XML format cannot say "this
variable has no layout entry", so reading an XML document fabricates a default layout entry
for every variable. The network part of the round trip is always equal, and
`xml_expressiveness_issues` reports the parts of a model the XML format cannot express — a
layout description, a layout name that differs from the network name, a metadata key XML
does not know.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/reading.rs
:language: rust
:start-after: ANCHOR: round_trip
:end-before: ANCHOR_END: round_trip
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/reading.py
:language: python
:start-after: ANCHOR: round_trip
:end-before: ANCHOR_END: round_trip
:dedent:
```
:::
::::

## Checking a model

`validate` checks the whole model at once and reports every problem, not the first one:
invalid ids and level ranges, formulas the parser refused or that reference variables the
model does not declare as regulators, relationships that disagree with the monotonicity of
the formulas, and function tables that cannot be built — a division by zero, say. Because a
broken formula does not stop the reading, the check is where such problems surface. The
Python wrapper covers the failures that surface at the point of use instead: a document
that does not read raises `BmaFormatError` with its `kind`, and evaluating a variable whose
formula is broken raises `EvaluationError` with a kebab-case `kind` and the data of the
failure.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/checking.rs
:language: rust
:start-after: ANCHOR: check
:end-before: ANCHOR_END: check
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/checking.py
:language: python
:start-after: ANCHOR: check
:end-before: ANCHOR_END: check
:dedent:
```
:::
::::

## Evaluating a function table

The update of a variable is its formula evaluated in a state: `network().evaluate` takes a
variable id and a valuation of levels, and returns the level the variable takes next. Before
the formula sees them, the levels are normalised: a level of one variable is mapped from its
range into the range of the evaluated variable, and the result is rounded and truncated into
that range. `build_function_table` gives the whole table at once — every combination of the
levels of the variable's declared regulators, with the level each combination selects.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/evaluation.rs
:language: rust
:start-after: ANCHOR: evaluate
:end-before: ANCHOR_END: evaluate
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/evaluation.py
:language: python
:start-after: ANCHOR: evaluate
:end-before: ANCHOR_END: evaluate
:dedent:
```
:::
::::

The normalization is what makes the ranges of two variables meet, and it is worth a second
look: in the model of this chapter, `c` has the levels `0` and `1` and reads `a`, which has
the levels `0`, `1` and `2`. `a` at level `2` is `1` for `c`; `a` at level `1` is halfway —
`0.5` — which BMA's rounding (half away from zero) sends to `1`.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/evaluation.rs
:language: rust
:start-after: ANCHOR: normalize
:end-before: ANCHOR_END: normalize
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/evaluation.py
:language: python
:start-after: ANCHOR: normalize
:end-before: ANCHOR_END: normalize
:dedent:
```
:::
::::

A valuation that lacks a value the formula needs is an error that names the variable, and a
formula that divides by zero is an error of its own; in Python both raise `EvaluationError`
with the `kind` of the failure.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/evaluation.rs
:language: rust
:start-after: ANCHOR: table
:end-before: ANCHOR_END: table
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/evaluation.py
:language: python
:start-after: ANCHOR: table
:end-before: ANCHOR_END: table
:dedent:
```
:::
::::

## Conversion

The `bma` module of `biodivine-lib-io-logical` converts in both directions, and the
[Introduction](../io-logical/introduction.md) covers conversions, reports and options in
general. Four things are specific to the format:

* **The reading evaluates the function tables.** Every formula is read by evaluating it in
  every combination of the levels of the variables it mentions — the BMA library's own
  evaluation, with its normalization and its rounding — and the resulting table becomes the
  terms of the update function: one term per level, the first matching term (the highest
  selected level) winning. The enumeration has a limit, `BmaImportOptions`
  `table_size_limit` (65,536 rows by default), and a table above it is the error
  `function-table-too-large`, which names the size. A Boolean formula in the fragment BMA's
  own tools write — `min`, `max`, `1 - e`, references and constants — is read node by node
  instead, with no state enumerated, however large the model is.
* **Ranges that do not start at `0` are shifted.** A variable with range `a..=b` becomes a
  variable with levels `0..=b - a`, every level the model holds for it shifted by `a`, and
  the report records every shift as `range-shifted`.
* **The writing computes the formulas.** Every variable becomes a variable with the range
  `0..=maximum level` and an arithmetic formula that evaluates to its selected level, and
  every regulation becomes a relationship. An input — a variable with an unknown function
  that nothing regulates — is written with the identity formula `var(id)`, the encoding the
  BMA tools use for inputs, and reported as `input-as-identity`. A variable that is
  partially specified (nothing defines its function and something regulates it) is the error
  `update-function-missing`.
* **The layout, the metadata and the model name are report entries.** The common model has
  no place for them, and neither direction loses them silently.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/conversion.rs
:language: rust
:start-after: ANCHOR: import
:end-before: ANCHOR_END: import
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/conversion.py
:language: python
:start-after: ANCHOR: import
:end-before: ANCHOR_END: import
:dedent:
```
:::
::::

The report of the reading above says what every conversion says: what was dropped, what was
rewritten, and — for the two variables whose range holds more than two values — that BMA
moves a variable one level per step while the common model's function may select any level.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/conversion.rs
:language: rust
:start-after: ANCHOR: shift
:end-before: ANCHOR_END: shift
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/conversion.py
:language: python
:start-after: ANCHOR: shift
:end-before: ANCHOR_END: shift
:dedent:
```
:::
::::

The enumeration of the reading has its limit, which the import options raise or lower.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/conversion.rs
:language: rust
:start-after: ANCHOR: limit
:end-before: ANCHOR_END: limit
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/conversion.py
:language: python
:start-after: ANCHOR: limit
:end-before: ANCHOR_END: limit
:dedent:
```
:::
::::

The dynamics survive the round trip: in every state of the small model, every variable takes
the level it took in the original model.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_bma/conversion.rs
:language: rust
:start-after: ANCHOR: export
:end-before: ANCHOR_END: export
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_bma/conversion.py
:language: python
:start-after: ANCHOR: export
:end-before: ANCHOR_END: export
:dedent:
```
:::
::::

A condition that calls an uninterpreted function is the error `call-not-expressible`, and a
formula that would nest deeper than the format's parser reads (20,000 groups) is
`formula-too-deep`.

## Limitations

* **BMA moves a variable one level per step.** The function table of a BMA model selects any
  level, but the BMA tool walks a multi-valued variable toward the selected level one step
  per step: a variable that travels between level `0` and level `2` takes two steps, never
  one. The common model has no such restriction, and both directions of the conversion
  report the difference as `one-level-per-step`, per variable. The
  [Introduction](../io-logical/introduction.md) explains what this means for the
  multi-valued-to-Boolean encoding; the BMA conversion reports the difference, it does not
  apply the encoding — turning a multi-valued model into a Boolean one is the encoding's
  job, in any target format.
* **The XML serialisation cannot say "no layout entry".** Reading an XML document fabricates
  a default layout entry for every variable, so the XML round trip of a model whose layout
  holds nothing is not equal to it; the network part always is.
* **Neither side holds everything the other does.** The BMA format has no place for initial
  levels, positions, display names, per-variable annotations, regulation thresholds or
  essentialities: exporting a common model that holds them reports each one. The common
  model has no place for the layout, the metadata or the model name: importing reports them.
  Nothing is lost silently in either direction.
* **The formulas are arithmetic over integers.** A condition the common model holds maps to
  an expression whose value is `0` or `1`, and a formula the format's parser refuses — one
  that nests more than 20,000 groups, say — is an error that names the variable.
* **No simulation and no analysis.** This library reads, writes, evaluates, checks and
  converts; the dynamics of a model belong to the tools a converted file is handed to.