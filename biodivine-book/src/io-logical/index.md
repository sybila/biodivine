# Reading and writing logical models

A *logical model* describes a biological network as a set of variables that take discrete levels —
Boolean models use the levels `0` and `1`, multi-valued models use more — together with the
conditions under which each variable changes its level. Such models are exchanged between tools
through many file formats, each with its own syntax and its own view of what a model contains.

This part of the book covers the `biodivine-lib-io-logical` library, which reads, edits, writes and
converts between the formats that the tools of systems biology use:

* `.aeon` — a text format that separates a model's regulations (who regulates whom, and how) from
  its update functions (the Boolean expressions that say when a variable changes level);
* `.bnet` — the BooleanNet truth-table format, with its fixed list of update functions;
* BooleanNet — the per-line rule format of the R package of the same name, with initial values and
  ranks;
* TabularQual — a table-based format, as CSV sheets or an XLSX workbook, whose sheets describe the
  model's relations, update rules, parameters and notes;
* GINsim — the `.zginml` archive of the GINsim software, carrying the model together with its
  layout and its annotations;
* MaBoSS — a `.bnd` network whose rates define the dynamics, together with its `.cfg`
  configuration files;
* SBML-qual — SBML documents that describe qualitative, multi-valued models.

Every format has its own crate (`biodivine-lib-io-aeon`, `biodivine-lib-io-bnet`, and so on) that
keeps what the file says — the order of the variables, comments, annotations, initial levels,
rates, layout, original names — and `biodivine-lib-io-logical` converts between the formats
through a common intermediate model, the `LogicalModel`. Conversions never drop information
silently: each one returns a report of what was dropped or rewritten, and a conversion that would
change the dynamics of the model is an error unless you ask for it. Multi-valued models convert to
Boolean models through an explicit encoding, in which one variable becomes several Boolean bits.

The crates are not on crates.io yet; the book builds them from the checked-out repositories, next
to the book. The Python API is `biodivine.io_logical`, with one submodule per format; the function
`biodivine.convert` converts between any two formats, picking them from the file names.

Each chapter of this part introduces one format — what it is for, its syntax by example, reading,
editing and writing it, and the traps where two formats read the same syntax differently — and then
the conversions between the formats. The [Introduction](introduction.md) comes first: it explains
how to choose a format, what a conversion and its report look like, how a failed read reports every
problem with its position, how a multi-valued model becomes a Boolean one, and where the library
stops.

```{toctree}
:maxdepth: 1
introduction
aeon
bnet
booleannet
tabular-qual
ginsim
maboss
sbml-qual
```