# The SBML-qual format

SBML-qual is SBML with the Level 3 package for Qualitative Models: a multi-valued
regulatory network written as a list of **qualitative species** — each with an
identifier, a display name, a maximum level, an optional initial level and an
optional `constant` mark — and a list of **transitions**, the package's
replacement for reactions. A transition reads the levels of its inputs and assigns
a level to each of its outputs: one default term with a `resultLevel`, and any
number of function terms whose MathML formula selects when the term applies. The
format is the exchange format of the qualitative-tools world, and it carries the
annotations — creators, dates, identifiers, notes — that SBML is known for.

The crate `biodivine-lib-sbml` reads and writes SBML documents; the module `sbml`
of `biodivine-lib-io-logical` converts between a document and the common model.
Multi-valued models stay multi-valued here — a variable above level 1 is not an
error, and the encoding that turns one into a Boolean model is described in the
[Introduction](introduction.md), which this chapter does not repeat.

## Syntax

A qualitative species is an element of `qual:listOfQualitativeSpecies`: its
`qual:id`, its `qual:compartment`, its `qual:maxLevel`, and optionally
`qual:initialLevel`, `qual:constant`, `qual:name`, `qual:notes` and
`qual:annotation`. A transition has `qual:listOfInputs` — each input names a
species, its `qual:sign` (`positive`, `negative` or `null`), its
`qual:transitionEffect` and optionally an `qual:id` with a `qual:thresholdLevel` —
and `qual:listOfOutputs`, whose elements name the species the transition sets and
its `qual:transitionEffect` (`assignmentLevel`, or the refused `production`). The
`qual:listOfFunctionTerms` holds the default term first and one `qual:functionTerm`
per case, each with its `qual:resultLevel` and a MathML formula.

The example of this chapter is a hand-written two-species model, as
`examples/io_logical/fixtures/sbml_qual_two_species.sbml`:

```text
<qual:qualitativeSpecies qual:id="target" qual:compartment="cell"
                         qual:maxLevel="2" qual:constant="false">
  <notes><body>The regulated species.</body></notes>
</qual:qualitativeSpecies>
...
<qual:transition>
  <qual:listOfInputs>
    <qual:input qual:qualitativeSpecies="signal" qual:transitionEffect="none"
                qual:sign="positive"/>
  </qual:listOfInputs>
  <qual:listOfOutputs>
    <qual:output qual:qualitativeSpecies="target"
                 qual:transitionEffect="assignmentLevel"/>
  </qual:listOfOutputs>
  <qual:listOfFunctionTerms>
    <qual:defaultTerm qual:resultLevel="0"/>
    <qual:functionTerm qual:resultLevel="1"> … signal = 0 … </qual:functionTerm>
    <qual:functionTerm qual:resultLevel="2"> … signal = 1 … </qual:functionTerm>
  </qual:listOfFunctionTerms>
</qual:transition>
```

The model says: `target` takes level 2 while `signal` is 1, level 1 while
`signal` is 0, and level 0 otherwise. The formula is ordinary MathML — a
comparison of the species' identifier against a number, combined with `and`, `or`
and `not` — read the same way a kinetic law is.

## Reading

An SBML-qual document is an SBML document: read it with the SBML library —
the [SBML part](../sbml/index.md) of this book introduces it — as any
other document, and the conversion takes the document object itself. A conversion
that fails raises a `ConversionError` carrying every entry that made it fail, each
with a stable kebab-case code.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/sbml_qual_round_trip.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/sbml_qual_round_trip.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

## Editing and converting

The document itself is edited through the SBML library's typed tree — the same one
that reads it — and written back as it is. What this library offers instead is the
common model as the editing surface of the format: change a variable — its levels,
its initial level, its update function — and write the model back as a document.
Every name that is not a valid SBML identifier is refused by default and rewritten
injectively under the `allow` renaming option, and the report carries the mapping.

The Python converter takes and returns the document classes of `biodivine.sbml` —
one Python class exists per SBML type across the whole package — so a document
built or read by the SBML wrapper converts unchanged, and a converted document is
one the SBML wrapper reads, validates and writes.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/sbml_qual_round_trip.rs
:language: rust
:start-after: ANCHOR: edit
:end-before: ANCHOR_END: edit
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/sbml_qual_round_trip.py
:language: python
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
::::

## Writing

The conversion writes a document, the SBML library validates and serializes it, and
what was written reads back as an equal model: for every model `m`, the common
model of `from_logical(m)` equals `m`. The written document carries the multi-valued
levels (`qual:maxLevel`), the initial levels, the names and the notes; the notes of
a species, its transition, its inputs and its outputs are collected into the notes
of the variable and written back as the notes of the species, so they survive the
round trip.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/sbml_qual_round_trip.rs
:language: rust
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/sbml_qual_round_trip.py
:language: python
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
::::

## Conversion

The `sbml` module of `biodivine-lib-io-logical` converts in both directions; the
[Introduction](introduction.md) covers conversions, reports and options in general.
Four things are specific to the format:

* **The species map onto the common model.** A species keeps its document order
  and becomes a variable, with its maximum and initial levels; the function terms
  of the transition that outputs it become its update function, in **document
  order** — the specification intends descending level, but the document says what
  it says, and the first matching term wins — with the default term as the default
  level. A species that no transition outputs becomes a variable with an unknown
  update function: an input when nothing regulates it, which is how the format
  writes inputs.
* **The export makes the terms disjoint.** Whenever several terms can hold together
  while selecting different levels, the export conjoins each condition with the
  negation of the earlier ones, which is what the specification requires of
  overlapping terms; terms that are already disjoint are written unchanged, and
  the rewrite preserves the level every state selects.
* **The annotations travel.** The free-text `notes` of an element and the RDF
  `annotation` content are read and written: a qualifier in the `bqbiol` or
  `bqmodel` namespace becomes a qualifier–resource pair of the annotations, a
  compact identifier on one side an `identifiers.org` URL on the other, and the
  annotations of the model as a whole carry the creators, contributors and dates.
  The SBML library keeps `notes` and `annotation` as raw XML
  ([the object model](../sbml/the-object-model.md)); this is where they become
  structured data.
  An annotation that holds neither RDF nor nothing is reported
  (`annotation-ignored`) and left alone.
* **The content the common model has no place for is reported**, never silently
  lost: compartments, the `constant` mark of a species, a species that is the
  output of more than one transition with terms (`multiple-transitions`, the first
  one wins), core SBML content outside the qual package.

The input effect `consumption` and the output effect `production` change levels
outside the term structure the common model holds, so a document with either is
refused — see the trap below.

## Traps

### An identifier of an input is its threshold

In a formula, the identifier of a qualitative species represents its level — but
the identifier of an **input** represents its `thresholdLevel`, and the identifier
of an output its `outputLevel`: both are the constants of the transition the
formula belongs to. A `<ci>` that names an input without a `thresholdLevel` has no
value to represent, and the conversion is an error that says so.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/sbml_qual_logic.rs
:language: rust
:start-after: ANCHOR: threshold_level
:end-before: ANCHOR_END: threshold_level
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/sbml_qual_logic.py
:language: python
:start-after: ANCHOR: threshold_level
:end-before: ANCHOR_END: threshold_level
:dedent:
```
:::
::::

### The refused effects

The input effect `consumption` and the output effect `production` change levels
outside the term structure: a consumption consumes the species in every state, not
only where a term applies, and the common model — whose terms say *when* a level
is selected — cannot say what a consumption does to the transitions that do not
consume. A document with either effect is refused with its own code.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/sbml_qual_logic.rs
:language: rust
:start-after: ANCHOR: refused_effects
:end-before: ANCHOR_END: refused_effects
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/sbml_qual_logic.py
:language: python
:start-after: ANCHOR: refused_effects
:end-before: ANCHOR_END: refused_effects
:dedent:
```
:::
::::

### Overlapping terms

Whenever several terms are true, the specification requires their levels to be
equal (section 3.6.6 of the qual package). Two terms that can hold together while
selecting different levels are a `conflicting-terms` report entry — the model stays
deterministic either way, because the first matching term wins — and the export
makes the terms disjoint. [TabularQual](tabular-qual.md) has the same overlap
problem and the same fix: its terms are ordered by descending level on the way in
and disjoined on the way out; here the terms keep the document order they were
written in.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/sbml_qual_logic.rs
:language: rust
:start-after: ANCHOR: disjoint_export
:end-before: ANCHOR_END: disjoint_export
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/sbml_qual_logic.py
:language: python
:start-after: ANCHOR: disjoint_export
:end-before: ANCHOR_END: disjoint_export
:dedent:
```
:::
::::