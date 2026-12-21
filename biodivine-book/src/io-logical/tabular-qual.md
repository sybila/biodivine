# The TabularQual format

The TabularQual format is a spreadsheet format for Boolean and multi-valued regulatory
networks: a model is a workbook, or a directory of CSV files, whose sheets describe the
model's relations, its update rules and its metadata. It is the exchange format of the
`tabularqual` tools, and its tables are small enough to read by eye — which is what it
is for. The format is multi-valued: every species has a maximum level, and the rules may
compare levels. Turning such a model into a Boolean one is the Boolean encoding described
in the [Introduction](introduction.md), which moves one level at a time; this chapter
does not repeat it.

The crate `biodivine-lib-io-tabular-qual` reads and writes the format, and the module
`tabular_qual` of `biodivine-lib-io-logical` converts between it and the common model.
This chapter reads, edits and writes a model, and then walks the traps of the format:
the precedence of its operators, its threshold shorthand, its quoted names, and its
overlapping terms.

## Syntax

A model is a set of numbered **sheets**. The required ones are **Species** — one row per
variable, with its maximum and initial level — and **Transitions** — one row per rule,
naming the target, the level the rule selects, and the rule itself. The optional ones are
**Model**, the metadata of the model (its name, creators, dates, qualifiers), and
**Interactions**, the annotated pairwise relations with their sign. In the CSV form every
sheet is one file, `<prefix>_<Sheet>.csv`; the format also travels as an XLSX workbook,
one worksheet per sheet, and a workbook and its CSV version give equal models. Columns
that repeat carry a number — `Relation1`, `Identifier2`, `Notes3` — and a model may hold
sheets, columns and fields beyond these: they are kept as ignored content, written back
unchanged, and reported.

The example of this chapter is the two-species network of the format's own
documentation, as the CSV directory `examples/io_logical/fixtures/tabular_qual_cro/`:

```text
=== Species.csv
Species_ID,Name,MaxLevel,InitialLevel
CI,CI,3,0
Cro,Cro,3,3

=== Transitions.csv
Transitions_ID,Target,Level,Rule
tr_Cro_3,Cro,3,!CI
tr_Cro_2,Cro,2,!CI:2
tr_Cro_1,Cro,1,!CI:3
tr_CI,CI,1,Cro < 1

=== Interactions.csv
Target,Source,Sign
Cro,CI,negative
CI,Cro,negative
```

The `Rule` column holds a Boolean or multi-valued expression: comparisons (`A >= 2`, and
the threshold shorthand `A:2` for the same condition), the operators `!`, `&`, `^` and
`|`, the keywords `TRUE` and `FALSE`, and quoted names for the names that are not
identifiers. The species type, the signs and the qualifiers come from a controlled
vocabulary; a value outside it is kept and reported.

## Reading

`read_path` reads a directory of CSV files (or a file prefix), `read_parts` reads
`(file name, CSV text)` pairs without touching the file system, and `parse` reads a text
form of a whole model; each returns the model and its warnings, and a text that does not
parse raises a `ParseError` carrying **every** diagnostic it found, each with a stable
code and a line and column. The model keeps what the file says: the sheets in their order,
the rows, the annotations, the notes, and the ignored content.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/tabular_qual_cro.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/tabular_qual_cro.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

The rows of one target are one update function, read back by **descending level**: the
highest level whose rule holds is the selected level, and the default level is 0 — the
order the format's documentation intends, whatever order the sheet holds the rows in.

## Editing and converting

Editing works on the sheets directly: a species is a row and a rule is a row, and both
keep their place. Adding a rule through the model checks it against the species — every
name in it must be the id or the name of a species — so an edit cannot produce a model
the format could not hold.

The Python wrapper covers reading, the model protocols and the conversions; the
structured editing API of every format is reachable through the native module
`biodivine_sys.io_logical`, which mirrors the Rust API one to one. What the Python side
does with the model instead of editing it is convert it — into the common model, where
the update functions survive and the transition ids are reported as dropped.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/tabular_qual_cro.rs
:language: rust
:start-after: ANCHOR: edit
:end-before: ANCHOR_END: edit
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/tabular_qual_cro.py
:language: python
:start-after: ANCHOR: convert
:end-before: ANCHOR_END: convert
:dedent:
```
:::
::::

## Writing

Writing gives the sheets back as `(file name, CSV text)` pairs, or as CSV files in a
directory, or — under the `xlsx` feature of the crate — as an XLSX workbook. A whole
model also has a text form that `parse` reads and `Display` writes, so for every model
`m`, `parse(m.to_string()) == m`. The written file uses the canonical spelling of each
rule: the threshold shorthand comes back as the comparison it means (`!CI:2` is written
`!CI >= 2`), and the minimal parentheses the printer computes replace the ones the file
may have held. Only the spelling changes; the condition, and the model, are the same.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/tabular_qual_cro.rs
:language: rust
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/tabular_qual_cro.py
:language: python
:start-after: ANCHOR: write
:end-before: ANCHOR_END: write
:dedent:
```
:::
::::

## Conversion

The `tabular_qual` module of `biodivine-lib-io-logical` converts in both directions; the
[Introduction](introduction.md) covers conversions, reports and options in general. Four
things are specific to the format:

* **The sheets map onto the common model.** The species keep their order and become
  variables, with their maximum and initial levels; the rows of a target become one
  update function whose terms are ordered by descending level; the interactions become
  regulations with their sign. The transition ids, the model's own metadata and the
  compartments are report entries, never a silent loss.
* **An export makes the terms disjoint.** The terms of every update function are
  conjoined with the negation of the earlier ones they can hold with, so that no state
  matches two terms; the rewrite preserves the level every state selects, and every
  rewritten variable is a report entry (`terms-made-disjoint`). Terms that are already
  disjoint are written unchanged.
* **An input is a species without a rule.** A variable whose update function the source
  leaves unknown gets a Species row and no Transitions row, which is how the format
  writes inputs.
* **A call of an uninterpreted function is the error `function-not-expressible`**, and a
  model whose terms are not ordered by descending level, or whose default level is not
  0, is an error (`terms-not-ordered`, `default-level-not-expressible`) unless the
  dynamics options allow the reorder or the extra term, which are then report entries.

## Traps

### Operator precedence

The precedence of the specification, from loosest to tightest, is `|`, then `^`, then
`&`, then `!`, then the comparisons; every binary operator groups to the left. So in
this format `a & b ^ c` is `(a & b) ^ c` — and this is the **opposite** of
[`.aeon`](aeon.md), where `&` binds tighter than `^` and the same text is the tree
`a & (b ^ c)`. A chain that reads one way in one file can group the other way in
another, and the only safe habit is to parenthesise.

A comparison is an atomic term, and `!` applies to the whole of it: `!A >= 2` is
`!(A >= 2)`. Some tools apply `!` to the species first and then refuse the trailing
comparison; the specification puts comparisons above `!`, and this crate follows it.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/tabular_qual_rules.rs
:language: rust
:start-after: ANCHOR: precedence
:end-before: ANCHOR_END: precedence
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/tabular_qual_rules.py
:language: python
:start-after: ANCHOR: precedence
:end-before: ANCHOR_END: precedence
:dedent:
```
:::
::::

### The threshold shorthand

`A:2` is the threshold shorthand for the comparison it means: `A >= 2`. The two
spellings are the same condition, and the file may use either. The colon here is a
threshold — unlike the colon of a [GINsim](ginsim.md) expression, where a level after a
colon names an **edge** and holds only between that edge's bounds.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/tabular_qual_rules.rs
:language: rust
:start-after: ANCHOR: shorthand
:end-before: ANCHOR_END: shorthand
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/tabular_qual_rules.py
:language: python
:start-after: ANCHOR: shorthand
:end-before: ANCHOR_END: shorthand
:dedent:
```
:::
::::

### Names and spaces

A species whose name is not an identifier is written in double quotes, and the name
inside the quotes is kept exactly, spaces included. Two names in a row are not one name:
`a b` is an error with a diagnostic, never the name `ab` — some tools delete the spaces
before parsing and read it as `AB`, and drop the spaces inside a quoted name, which
silently renames the species. Since a sheet is CSV, a quote inside a rule cell is
written doubled there, as in `""name""`.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/tabular_qual_rules.rs
:language: rust
:start-after: ANCHOR: names
:end-before: ANCHOR_END: names
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/tabular_qual_rules.py
:language: python
:start-after: ANCHOR: names
:end-before: ANCHOR_END: names
:dedent:
```
:::
::::

### Overlapping terms

The format's own documentation defines `Cro` by the three rules `!CI`, `!CI:2` and
`!CI:3`, which read `CI < 1`, `CI < 2` and `CI < 3`: at `CI = 0` all three hold at once,
and the level the model selects depends on which rule is read first. Reading keeps the
rows as written — the spreadsheet stores what the file says — but an export makes the
terms disjoint, because a TabularQual model becomes an [SBML-qual](sbml-qual.md) document
on the way out, and there the specification requires that whenever several terms hold, they select
the same level. Each condition is conjoined with the negation of the earlier ones it can
hold with; the level every state selects is unchanged, so at `CI = 0` the disjoint
export still selects 3. The reference tool, by contrast, writes overlapping rules
through to its SBML export unchanged — a documented difference, not a dispute about the
files.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/io_logical/tabular_qual_rules.rs
:language: rust
:start-after: ANCHOR: overlap
:end-before: ANCHOR_END: overlap
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/io_logical/tabular_qual_rules.py
:language: python
:start-after: ANCHOR: overlap
:end-before: ANCHOR_END: overlap
:dedent:
```
:::
::::