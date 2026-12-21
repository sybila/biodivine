# The BooleanNet format

The BooleanNet format is the rule format of the Python package of the same name, and the natural
exchange format for simulation in Python: a model is a list of rules, one per line, each saying
what a variable updates to. On top of the rules the format carries two things the other Boolean
text formats do not: **ranks**, the numbers before the colon that order the updates, and
**initial values**, the statements that say what a variable starts with — including a random
start. Names may contain `+` and `-`, as in `Ca2+c` or `IL-2`, and the format keeps them exactly
as written.

The crate `biodivine-lib-io-booleannet` reads and writes the format, and the module `booleannet`
of `biodivine-lib-io-logical` converts between it and the common model.

## Syntax

Every line is a statement, and there are three kinds. An **update rule** updates one variable to
a Boolean expression of the others, `x* = expression`; the `*` is what makes it a rule. An
**initial-value statement** fixes the starting value, `A = B = True` initialising every name it
chains, with `True`, `False` or `Random` at the end. A **comment** is a `#` line. A rule may
carry a **rank**, `5: x* = ...`: bigger ranks run first, and the order of the rules decides the
rest.

```text
# A two-gene network.
A = B = True
1: A* = not B
2: B* = A and B
```

The operators are the words `not`, `and` and `or`; `not` binds tighter than both. The words
`and`, `or`, `not`, `True`, `False` and `Random` are reserved and can never be names. A name
starts with a letter, `_`, `+` or `-` and continues with letters, digits, `_`, `+` or `-`.

## Reading

`BooleannetModel::parse` reads the text into a model and its warnings; a text that does not parse
raises a `ParseError` carrying every diagnostic it found, with positions. Ranks and initial
values are part of the model: every rule keeps its rank, and `find_initial_value` answers for
every name the file initialises — the chained statement counts for each name it chains.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/booleannet_round_trip.rs
:language: rust
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
```{literalinclude} ../../examples/io_logical/booleannet_round_trip.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/booleannet_round_trip.py
:language: python
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
```{literalinclude} ../../examples/io_logical/booleannet_round_trip.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

## Editing and converting

An edit replaces a rule **in place** — rank included — and an added rule or initial value is
appended where the file goes on. Removing a rule returns it, rank included; a variable that
nothing mentions any more leaves the network entirely.

The Python wrapper covers reading, the model protocols and the conversions; the structured
editing API is reachable through the native module `biodivine_sys.io_logical`, which mirrors the
Rust API one to one. What the Python side does with the model instead of editing it is convert
it — and here the conversion reports the ranks: the common model holds none, and every ranked
rule is reported as dropped. The initial values do travel: a `True` or `False` start becomes the
variable's initial level.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/booleannet_round_trip.rs
:language: rust
:start-after: ANCHOR: edit
:end-before: ANCHOR_END: edit
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/booleannet_round_trip.py
:language: python
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
::::

## Writing

Printing gives the file format back: the comment, the statements in file order — and parsing the
text again gives the same model, for every model `m`, `parse(m.to_string()) == m`.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/booleannet_round_trip.rs
:language: rust
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/booleannet_round_trip.py
:language: python
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
::::

## Conversion

The `booleannet` module converts in both directions; the [Introduction](introduction.md) covers
conversions, reports and options in general. The specific facts:

* **An input is written as `x* = x`.** Every variable gets a rule, so an input that nothing
  references is still written, as the identity — dropping it would lose a variable of the model.
  [`.aeon`](aeon.md) encodes the same input the other way (no function at all), and
  [`.bnet`](bnet.md) writes `x, x`.
* **Ranks have no place in the common model**: they are dropped and reported, one entry per
  ranked rule. What they mean for a simulation is the business of the simulator.
* **A `Random` initial value has no level**: it is dropped and reported. A `True` or `False`
  start becomes the variable's initial level.
* **Regulations have no syntax here**, so a conversion that meets one drops it — and reports it.

## Traps

### The identity, the random start, and what the common model keeps

The identity `a* = a` reads back as an update function that leaves `a` unchanged; the explicit
call turns such functions into inputs, which is how the format's encoding of an input meets the
common model's. Writing back, the input is the identity again.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/booleannet_inputs.rs
:language: rust
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/booleannet_inputs.py
:language: python
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/booleannet_inputs.rs
:language: rust
:start-after: ANCHOR: report
:end-before: ANCHOR_END: report
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/booleannet_inputs.py
:language: python
:start-after: ANCHOR: report
:end-before: ANCHOR_END: report
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/booleannet_inputs.rs
:language: rust
:start-after: ANCHOR: identity
:end-before: ANCHOR_END: identity
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/booleannet_inputs.py
:language: python
:start-after: ANCHOR: identity
:end-before: ANCHOR_END: identity
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/booleannet_inputs.rs
:language: rust
:start-after: ANCHOR: back
:end-before: ANCHOR_END: back
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/booleannet_inputs.py
:language: python
:start-after: ANCHOR: back
:end-before: ANCHOR_END: back
:dedent:
```
:::
::::

### Statements, triplets and bare numbers

What this format refuses, and what it keeps with a complaint. A line that is not a statement —
a stray expression, two names in a row — is an error, never skipped silently. The simulation
triplet `(concentration, decay, threshold)` is the only place the reference grammar has numbers,
and it is a simulation parameter, not part of the Boolean model: it is refused with
`plde-triplet`. A bare number in a function (`x* = 1`) is outside the grammar, which older
readers accepted: it parses with the warning `number-outside-grammar` and is kept as a constant.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/booleannet_inputs.rs
:language: rust
:start-after: ANCHOR: diagnostics
:end-before: ANCHOR_END: diagnostics
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/booleannet_inputs.py
:language: python
:start-after: ANCHOR: diagnostics
:end-before: ANCHOR_END: diagnostics
:dedent:
```
:::
::::

### The two `x = x`

The update marker `*` distinguishes an update rule from an initial value: `x = x` is not a rule
at all — an initial-value statement must end in `True`, `False` or `Random`, so `a = b` is
refused with `invalid-initial-value` — while `x* = x` is the rule that leaves `x` unchanged, the
way an input is written in this format. The two are different statements, and the library keeps
them different: one initialises, the other updates.

### Names

A name with a `+` is valid here and kept as written — that is what keeps original names like
`Ca2+c` alive for the formats that cannot write them. Converting such a model to
[`.bnet`](bnet.md) meets the renaming option there; the same option applies to every conversion
whose target cannot express a name: the rewrite is injective, and the report carries the
mapping.