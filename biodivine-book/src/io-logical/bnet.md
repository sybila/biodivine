# The .bnet format

The `.bnet` format is the truth-table format of the R package BoolNet, the format its
`loadNetwork` function reads: a header line and then one line per target of the network, each
giving the target, a Boolean function of the other variables, and — in a probabilistic network —
the probability of that rule. It is a small, fixed grammar: the functions of a rule come from a
list of shapes, and there is nowhere for a regulation, a rate or a layout to hide. That is the
point of the format: a file is easy to read and easy to write by hand.

The crate `biodivine-lib-io-bnet` reads and writes the format, and the module `bnet` of
`biodivine-lib-io-logical` converts between it and the common model.

## Syntax

The first line is the header, `targets, factors` — or `targets, functions`, or either with a
third column `probabilities` for a probabilistic network, in any letter case and with any
spacing around the commas. The crate accepts all of these and keeps the spelling it read, so it
writes it back. Every following line is a rule, `target, function`, or a comment:

```text
targets, factors
Gene1, !Gene2 | Gene3
Gene2, all(Gene1, Gene3)
Gene3, sumgt(Gene1, Gene2, 2)
Gene4, 1
```

The operators are `!`, `&` and `|`, with parentheses, and the constants are `0` and `1` — there
are no other numbers in the format. The defined functions are `all`, `any`, `maj`, `sumgt` and
`sumlt`; the last two take an integer threshold. `=>` is outside the documented grammar but
older readers accepted it: it parses with the warning `operator-outside-grammar` and is written
back as it was read.

## Reading

`BnetModel::parse` reads the text into a model and its warnings; a text that does not parse
raises a `ParseError` carrying every diagnostic it found, with positions. The order of the file
is the order of the model: `variables` lists the targets in file order, and every rule keeps its
function — and, in a probabilistic network, its probability.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_round_trip.rs
:language: rust
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
```{literalinclude} ../../examples/io_logical/bnet_round_trip.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_round_trip.py
:language: python
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
```{literalinclude} ../../examples/io_logical/bnet_round_trip.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

A name a rule references but no rule targets is an input: its level never changes on its own.
`rules_for` gives every rule of a target — one in an ordinary network, several in a
probabilistic one.

## Editing and converting

An edit replaces a rule **in place** — `set_rule` keeps the rule's position in the file — and an
added rule is appended where the file goes on. Removing a rule returns it.

The Python wrapper covers reading, the model protocols and the conversions; the structured
editing API is reachable through the native module `biodivine_sys.io_logical`, which mirrors the
Rust API one to one. What the Python side does with the model instead of editing it is convert
it — and here the conversion reports something: the defined function `all` has no counterpart in
the common model, so it is expanded into the conjunction it means, and the comment is dropped.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_round_trip.rs
:language: rust
:start-after: ANCHOR: edit
:end-before: ANCHOR_END: edit
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_round_trip.py
:language: python
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
::::

## Writing

Printing gives the file format back: the header first, then the elements in file order, and
parsing the text again gives the same model — for every model `m`, `parse(m.to_string()) == m`.
The header carries the spelling the file used.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_round_trip.rs
:language: rust
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_round_trip.py
:language: python
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
::::

## Conversion

The `bnet` module converts in both directions; the [Introduction](introduction.md) covers
conversions, reports and options in general. The specific facts:

* **An input is written as the identity.** Every target gets a rule, so an input that nothing
  references is written as `a, a` — the format's way of saying a variable never changes — and an
  input that nothing references is never dropped. [`.aeon`](aeon.md) encodes the same input the
  other way (no function at all), and [BooleanNet](booleannet.md) writes `x* = x`.
* **A probabilistic network parses but does not convert.** The common model holds a single
  Boolean function per variable, so a rule with a probability is the error `probabilistic-model`
  (and a target with several rules is `repeated-target`).
* **`maj`, `sumgt` and `sumlt` count**, which the common condition cannot hold: converting a
  model that uses them is the error `function-not-expressible`. `all` and `any` are expanded
  into the conjunction and disjunction they mean, and reported.
* **Regulations have no syntax here**, so a conversion that meets one drops it — and reports it
  (`regulation-not-expressible`).

## Traps

### Probabilities

A probabilistic network is a `.bnet` file like any other: the header may carry a third column,
and a target may have several rules. The model keeps every rule and its probability — but the
conversion refuses the model, with an error that names what it refuses.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.rs
:language: rust
:start-after: ANCHOR: probabilistic
:end-before: ANCHOR_END: probabilistic
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.py
:language: python
:start-after: ANCHOR: probabilistic
:end-before: ANCHOR_END: probabilistic
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.rs
:language: rust
:start-after: ANCHOR: probabilistic-parse
:end-before: ANCHOR_END: probabilistic-parse
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.py
:language: python
:start-after: ANCHOR: probabilistic-parse
:end-before: ANCHOR_END: probabilistic-parse
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.rs
:language: rust
:start-after: ANCHOR: probabilistic-refuse
:end-before: ANCHOR_END: probabilistic-refuse
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.py
:language: python
:start-after: ANCHOR: probabilistic-refuse
:end-before: ANCHOR_END: probabilistic-refuse
:dedent:
```
:::
::::

### Inputs

The identity `a, a` reads back as an update function that leaves `a` unchanged; the explicit
call `turn_identities_into_inputs` on the common model turns such functions into inputs, which
is how the format's encoding meets the common model's. The same model written by the two
Boolean formats shows the two encodings side by side: `.bnet` writes the identity and reports
the dropped regulation, `.aeon` writes the regulation line and leaves the input without a
function.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.rs
:language: rust
:start-after: ANCHOR: identity
:end-before: ANCHOR_END: identity
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.py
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
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.rs
:language: rust
:start-after: ANCHOR: encoding
:end-before: ANCHOR_END: encoding
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.py
:language: python
:start-after: ANCHOR: encoding
:end-before: ANCHOR_END: encoding
:dedent:
```
:::
::::

### Temporal syntax

The extended BoolNet format has temporal constructs — time delays (`A[-1]`), temporal iterators
(`all[i=1..2](...)`) and the operators `timeis`, `timegt`, `timelt`, `timeStep` and `time`. They
are not part of the truth-table format, and they are never misread: they are recognized and
rejected with the code `temporal-syntax`.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.rs
:language: rust
:start-after: ANCHOR: temporal
:end-before: ANCHOR_END: temporal
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.py
:language: python
:start-after: ANCHOR: temporal
:end-before: ANCHOR_END: temporal
:dedent:
```
:::
::::

### The operator outside the grammar

`=>` is not in the documented grammar, but older readers accepted it, so the parser keeps it:
the model parses with the warning `operator-outside-grammar`, and the printer writes it back as
it was read.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.rs
:language: rust
:start-after: ANCHOR: outside-grammar
:end-before: ANCHOR_END: outside-grammar
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_probabilistic.py
:language: python
:start-after: ANCHOR: outside-grammar
:end-before: ANCHOR_END: outside-grammar
:dedent:
```
:::
::::

### Names

The grammar of the format allows ASCII letters, digits and underscores, starting with a letter
or an underscore. A name the target cannot express — `Ca2+c`, which
[BooleanNet](booleannet.md) keeps as written, or a name with a space or a non-ASCII letter — is
an error by default: the conversion refuses rather than write text no reader of the format
accepts. The renaming option rewrites such names injectively, so no two variables collide, and
the report carries the whole old-to-new mapping.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_renaming.rs
:language: rust
:start-after: ANCHOR: model
:end-before: ANCHOR_END: model
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_renaming.py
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
```{literalinclude} ../../examples/io_logical/bnet_renaming.rs
:language: rust
:start-after: ANCHOR: refuse
:end-before: ANCHOR_END: refuse
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_renaming.py
:language: python
:start-after: ANCHOR: refuse
:end-before: ANCHOR_END: refuse
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/bnet_renaming.rs
:language: rust
:start-after: ANCHOR: rename
:end-before: ANCHOR_END: rename
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/bnet_renaming.py
:language: python
:start-after: ANCHOR: rename
:end-before: ANCHOR_END: rename
:dedent:
```
:::
::::