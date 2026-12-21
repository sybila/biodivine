# The MaBoSS format

MaBoSS is a simulator of Boolean networks with stochastic transition rates: every
node of the network flips according to rates that are arithmetic and Boolean
expressions over the parameters of the model, the state of the nodes and the
aliases of the node's own attributes. A model is a `.bnd` file — the network, with
every node's attributes — beside any number of `.cfg` files, the run configurations
with the parameter values, the initial states and the run settings. One network may
come with several configurations. **The rates define the dynamics, not the `logic`
attribute** — the trap this chapter returns to twice.

The crate `biodivine-lib-io-maboss` reads and writes the format, and the module
`maboss` of `biodivine-lib-io-logical` converts between it and the common model.
The format is Boolean: a level above 1 is an error on the way out, and turning a
multi-valued model into a Boolean one is the encoding described in the
[Introduction](introduction.md), which this chapter does not repeat.

## Syntax

A `.bnd` file holds, in file order, node declarations `node NAME { … }` with their
attributes — `logic` (the update function), `rate_up` and `rate_down` (the rates),
`init`, `init_cond` and any other name the file gives them — beside compact
declarations `NAME : expr`, the `targets , factors` header of the old `.bnet`
shape, `SINGLE_EXPRESSION expr ;` and comments of the three kinds the file writes:
`//`, `/* */` and `#` at the beginning of a line. An expression holds names of
nodes, parameters `$name`, aliases `@name` of the node's own attributes, numbers,
the operators `& | ^ == != <= >= < > + - * /` (written also as `&&`, `||`, `AND`,
`OR`, `XOR`, `NOT`, in any case) and the conditional `c ? a : b`.

A `.cfg` file holds parameter assignments `$x = e;`, run settings `key = e;`
(`max_time`, `sample_count`, `seed_pseudorandom` and the others the reference
implementation knows), node attributes `N.attr = e;` (`istate`, `is_internal`,
`refstate`, …), schedules, initial-state groups (`[A, B].istate = 0.5[0], 0.5[1];`)
and the empty declaration `;`.

The example of this chapter is a hand-written two-node network, as
`examples/io_logical/fixtures/maboss_two_nodes.bnd` and its configuration
`maboss_two_nodes.cfg`:

```text
=== maboss_two_nodes.bnd
node x { logic = 0; rate_up = $k; rate_down = $k; }
node y { logic = x; rate_up = @logic ? 1 : 0; rate_down = @logic ? 0 : 1; }

=== maboss_two_nodes.cfg
$k = 1;
max_time = 100;
x.istate = 0;
y.istate = 0;
```

The rates of `x` both read the parameter `$k`, which the configuration sets to 1:
`x` flips to `!x` in every state. The rates of `y` read its own `logic` attribute
through the alias `@logic`, so `y` follows `x`. The `logic = 0` of `x` disagrees
with what its rates derive — the trap below.

## Reading

`read_parts` reads the model from `(file name, text)` pairs — the multi-file form
of the format, without touching the file system — and `FromStr` reads the
single-`.bnd` case. A part that does not parse raises a `ParseError` carrying
**every** diagnostic it found, each with a stable code and a line and column. The
model keeps what the file says: every declaration and every attribute, the
comments, the initial states including the groups, the schedules and the run
settings.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/maboss_rates.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/maboss_rates.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

## Editing and converting

Editing works on the network directly: an attribute of a node is replaced or added
in place — `set_attribute` keeps the place of the first attribute with that name —
and the node keeps its place in the file. The natural way to build a rate
expression is to parse one with the crate's `dialect` and clone the parsed
expression out.

The Python wrapper covers reading, the model protocols and the conversions; the
structured editing API is reachable through the native module
`biodivine_sys.io_logical`, which mirrors the Rust API one to one. What the Python
side does with the model instead of editing it is convert it — into the common
model, where the dynamics come from the rates and everything the common model has
no place for is a report entry.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/maboss_rates.rs
:language: rust
:start-after: ANCHOR: edit
:end-before: ANCHOR_END: edit
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/maboss_rates.py
:language: python
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
::::

## Writing

`write_parts` gives the parts back under the names they were read with — the
`.bnd` file and every configuration — and reading them again gives an equal model:
for every model `m`, `read_parts(write_parts(m))` equals `m`. Only whitespace,
redundant parentheses and the spelling of equivalent operators are lost. The
network alone also has a text form that `parse` reads and `Display` writes.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/maboss_rates.rs
:language: rust
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/maboss_rates.py
:language: python
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
::::

## Conversion

The `maboss` module of `biodivine-lib-io-logical` converts in both directions; the
[Introduction](introduction.md) covers conversions, reports and options in general.
Four things are specific to the format:

* **The rates define the function.** The function of every node is the one derived
  from its rates — `(!x & rate_up > 0) | (x & !(rate_down > 0))` — evaluated with
  the parameter values of the first configuration file. A node with neither rates
  nor logic never changes, and becomes an input.
* **The loss of the rates is reported.** The common model holds the derived
  function and does not carry the rates: a report entry per node whose dynamics
  come from them (`rates-dropped`). A `logic` attribute that disagrees with the
  derived function is a report entry too — the rates win (`logic-disagrees`).
* **The export writes the rates from the function.** Every variable becomes a node
  with `logic = <the function>`, `rate_up = @logic ? $u_x : 0` and
  `rate_down = @logic ? 0 : $d_x`, and the configuration sets every parameter to
  `1`: reading the model back derives the function it was written from. An input
  is written with the identity function — the encoding of
  [`.bnet`](bnet.md) and BooleanNet; under the `omit` input handling it is written
  with the format's own encoding instead, a node with no attributes, which
  [`.aeon`](aeon.md) also writes.
* **The configuration is read for its parameter values.** Its run settings, its
  node attributes (the initial states included), its schedules and its
  initial-state groups are report entries, as are the comments and the
  declarations of the `.bnd` file that are not nodes.

A parameter without a value, a rate whose sign is not a number in some state, an
alias or a node or a function the derivation cannot resolve, a call of `log` or
`exp` (the reference implementation interprets those) are errors that name them.
A variable, term or comparison above level 1 is the error `multi-level-variable`:
the multi-valued-to-Boolean encoding is not applied here.

## Traps

### The rates, not the `logic`

The `logic` attribute looks like the update function — and is not one. The
reference engine evaluates the rates, and `logic` is read only where a rate is
missing (there it stands in as the fallback) or through the alias `@logic`. In the
fixture, `x` has `logic = 0` but its rates derive `!x`: the conversion reports the
disagreement (`logic-disagrees`) and the loss of the rates (`rates-dropped`), and
the dynamics follow the rates. The editing example above repairs the attribute —
and with it the disagreement disappears.

### The errors that name their offender

The rates are the dynamics, so a rate the derivation cannot read stops the
conversion, and the error names the parameter and the node whose rate holds it.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/maboss_traps.rs
:language: rust
:start-after: ANCHOR: missing_parameter
:end-before: ANCHOR_END: missing_parameter
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/maboss_traps.py
:language: python
:start-after: ANCHOR: missing_parameter
:end-before: ANCHOR_END: missing_parameter
:dedent:
```
:::
::::

### Population models are a different format

A model of a *population* of cells — a `.bnd` file with `DIVISION { … }` or
`DEATH { … }` declarations, daughter rates `A.DAUGHTER1 = …`, or `#CELL(…)`
references; a `.cfg` file with `pop_istate` groups — is read by the reference
implementation with a different parser. This format is Boolean: the reading
recognizes the markers and refuses the model with its own diagnostic.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/maboss_traps.rs
:language: rust
:start-after: ANCHOR: population_model
:end-before: ANCHOR_END: population_model
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/maboss_traps.py
:language: python
:start-after: ANCHOR: population_model
:end-before: ANCHOR_END: population_model
:dedent:
```
:::
::::

### The stochastic part is not here

The derived function is the function of one step of the dynamics: which state the
model moves to. The stochastic timing of the flips — the rates as waiting times —
is the business of the simulator, and no part of this library simulates.