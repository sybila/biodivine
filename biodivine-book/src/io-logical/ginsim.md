# The GINsim format

The GINsim format is what the GINsim modeling environment stores and exchanges: a
`.zginml` file, which is a compressed archive holding the model document — the
regulatory graph with its nodes, edges, rules, layout and annotations — beside the files
GINsim keeps for its own tools: the initial states, the perturbations, the simulation
parameters, the bibliography. A model is therefore more than its dynamics: the picture a
modeler drew, the positions of the nodes and the links to the literature travel with it.
The format is multi-valued — a node has a maximum level, and its rules may speak of
levels — so turning it into a Boolean model is the Boolean encoding described in the
[Introduction](introduction.md), which moves one level at a time.

The crate `biodivine-lib-io-ginsim` reads and writes the archive, and the module
`ginsim` of `biodivine-lib-io-logical` converts between the model and the common one.
This chapter reads, edits and writes an archive, and then walks the traps of the format:
the colon level, which names an edge and not a threshold, the two encodings of an update
function, and the fact that an export and its graph can disagree.

## Syntax

The archive is a zip file whose entries live under `GINsim-data/`: the model document
`regulatoryGraph.ginml`, the `initialState` entry with the named initial states, and —
in the files GINsim writes — entries the model does not interpret, kept as bytes. The
model document declares one of the document type declarations of the GINML format; three
of them occur in practice, and reading resolves the declaration against a local table of
identifiers — **no reading path ever fetches anything from the network**.

The document holds a graph of `<node>` and `<edge>` elements. A node has an id, an
optional display name, a maximum level and an input flag, and it carries its update
behaviour in `<value>` elements — a level and the expressions that select it — or in
`<parameter>` entries — a level and the list of incoming edges whose presence selects
it — or in both. An edge has its source, its target, the levels at which it acts
(`minvalue`, `maxvalue`) and a sign, or a per-level list of signs. A fragment of the
small model of this chapter:

```text
<node id="A" maxvalue="2" name="Protein A">
  <value val="2">
    <exp str="B &amp; !C"/>
  </value>
  <value val="1">
    <exp str="B"/>
  </value>
</node>
<edge from="B" sign="negative" to="A">
</edge>
```

The expressions of a rule are Boolean formulas over *references* to the variables and
the edges of the graph, with the operators `!`, `&` and `|`. The layout of every element
and its style, the annotations (links and comments) of the graph, the nodes and the
edges, and the initial states are all part of the model.

## Reading

`read_bytes`, `read_path` and `read_parts` read an archive; the limits on the archive
size and the document depth that `ReadOptions` raises bound what a reading accepts. A
read returns the model and its warnings, and a file that does not parse raises a
`ParseError` carrying every diagnostic with its position. The model keeps the document
order of the nodes and the edges, the annotations, the layout, the initial states, and
every archive entry it does not interpret — entry by entry, as bytes.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/ginsim_round_trip.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/ginsim_round_trip.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

## Editing and converting

Editing works on the structured model: the expressions of a node are replaced, a node
and an edge are added, the initial states are set or removed — and the written document
is regenerated from the structure, while every archive entry the model does not
interpret passes through byte for byte. Editing and saving a GINsim model therefore
keeps the perturbations and the simulation settings beside it; what they cost is visible
only at a conversion, which reports them.

The Python wrapper covers reading, the model protocols and the conversions; the
structured editing API of every format is reachable through the native module
`biodivine_sys.io_logical`, which mirrors the Rust API one to one. What the Python side
does with the model instead of editing it is convert it — into the common model, where
the update functions survive and everything the common model has no place for is a
report entry.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/ginsim_round_trip.rs
:language: rust
:start-after: ANCHOR: edit
:end-before: ANCHOR_END: edit
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/ginsim_round_trip.py
:language: python
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
::::

## Writing

Writing regenerates the model document, writes the initial states, and passes every
other archive entry through unchanged; the output is deterministic — the same model
always gives the same bytes — and reading what was written gives an equal model, for
every model.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/ginsim_round_trip.rs
:language: rust
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/ginsim_round_trip.py
:language: python
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
::::

## Conversion

The `ginsim` module of `biodivine-lib-io-logical` converts in both directions; the
[Introduction](introduction.md) covers conversions, reports and options in general. The
conversion reads the update behaviour of every node — from the expressions, from the
parameter entries, or from both, by the rule the next sections give — into one update
function, and an input-flagged node becomes an input. Everything the common model has no
place for is a report entry, never a silent loss: the layout of a node or an edge, the
named styles, the annotations of an edge, the upper bound of an edge's level range, the
id of the graph, and every archive entry beside the model. Writing back uses the
expression encoding: every term becomes a `<value>` element whose condition is written
as a reference into an edge the conversion creates for it, so the conditions survive
exactly.

## Traps

### A level after a colon is an edge

This is the trap of the format, and the place where a natural reading goes wrong. In an
expression, a level written after a colon refers to an **edge**, not to a threshold:
`A:1` does *not* mean `A >= 1`. It names an edge from `A` to the variable whose rule
holds it — the edge whose explicit `minvalue` is 1 — and it holds only between that
edge's `minvalue` and its `maxvalue`. The contrast with the threshold shorthand of
[TabularQual](tabular-qual.md), where `A:2` *is* the comparison `A >= 2`, could not be
sharper.

A small hand-written model says it. `A` has two levels and regulates `B` through two
edges: the edge `A:B:1` acts exactly at level 1, and the edge `A:B:2` acts at level 2
and more. The rule of `B` reads `A:1` for its level-2 term. At `A = 1` the edge acts and
`B` selects level 2; at `A = 2` the edge does **not** act — the first edge is not there
— and `B` falls back to its default level 0. A threshold reading would select level 2 in
both states.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/ginsim_two_edges.rs
:language: rust
:start-after: ANCHOR: build
:end-before: ANCHOR_END: build
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/ginsim_two_edges.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/ginsim_two_edges.rs
:language: rust
:start-after: ANCHOR: evaluate
:end-before: ANCHOR_END: evaluate
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/ginsim_two_edges.py
:language: python
:start-after: ANCHOR: conditions
:end-before: ANCHOR_END: conditions
:dedent:
```
:::
::::

Two further readings of the same syntax follow from the edge semantics. A reference
without a colon holds when the level of the variable is at least the **lowest level at
which it regulates the variable being defined** — the smallest `minvalue` among the
edges from it, and 1 when it has no edge. And when no edge carries an explicit `minvalue`
of the written level, `A:k` falls back to a level reference and holds exactly when `A`
is at level `k`. A reference that matches more than one edge, or names a variable the
graph does not define, is a diagnostic — nothing is silently guessed.

### Two encodings of one rule

A node may carry its update behaviour as expressions, as parameter entries, or as both,
and the format allows the two at once. A parameter entry is active when every edge it
names acts **and** every incoming edge it does not name does not — the table describes
which combinations of edges select which level, exhaustively — and a node with a
`basevalue` carries an implicit entry selecting it when nothing acts. When a node carries
both encodings, the level it selects is the **larger** of the two functions: the terms of
the two sources merge into one function, ordered by descending level, and the common
model reports such a variable (`both-encoding-merged`), because the merged table is not
either source. The crate keeps the two functions apart
(`expression_update_function`, `parameter_update_function`) for a conversion that wants
to report a variable as it is.

### When an export disagrees with the graph

GINsim writes SBML exports of its models, and those exports are a common source of
ground truth — but they can hide logical errors of the model itself. When an export and
the GINsim file disagree, the model is examined by hand first — the rule text, the
parameter table, the edges, the exported transitions — before either side is blamed: the
export may have been written when the graph carried less, or the graph may have been
edited afterwards. The converters follow the semantics of the graph and report what they
did; a disagreement is a fact about the files, not a bug in either reader.

### What the archive keeps beside the model

The entries a GINsim archive holds beside the model — the perturbations, the simulation
parameters, the bibliography — are part of the file and strangers to the model. Reading
keeps them, editing and saving a model keeps them, and a conversion reports them
(`non-model-archive-entry`): the common model has no place for a perturbation, and the
report says so rather than dropping it in silence.