# Inspecting a model

A colleague sent you a file, or you downloaded one, and the first question is what is in it: which
SBML it is, whether it has the objects you expect, and whether it is sound. This chapter reads one
real model from beginning to end and answers those three questions in the order you would ask them.

The document is a published epidemic model, the SEIR model of the first wave of COVID-19 in South
Africa: one compartment, four species and three reactions. It is in
`biodivine-lib-sbml/test-inputs/Mukandavire2020.xml`, and it is read rather than constructed because a
workflow starts from somebody else's file. Its provenance is one thing this repository does not
record: `biodivine-lib-sbml/test-inputs/README.md` states which files were copied from which release
and which directories predate that note, and this file is not in either list, so the model's name in
the file is all this book can tell you about where it came from.

It also has a real defect, which is what makes it a good first case; [Checking and
repairing](check-and-repair.md) is where that is dealt with.

## Open it

Reading a file is one call, and the two facts worth having first are which SBML the file declares and
whether the model you expect is in it:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../../examples/sbml/workflow.rs
:language: rust
:start-after: ANCHOR: open
:end-before: ANCHOR_END: open
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../../examples/sbml/workflow.py
:language: python
:start-after: ANCHOR: open
:end-before: ANCHOR_END: open
:dedent:
```
:::
::::

Reading does not tell you whether the file is *correct*; it tells you that it is a document this
library can walk, and the counts above are the first sanity check. A model with no species, or with
one compartment where you expected five, is a model you should look at before you trust it.

## Walk it

The next question is what the objects are, and a model is small enough to print: every species with
the compartment it lives in and the value it starts at, and every reaction with what it consumes and
what it produces.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../../examples/sbml/workflow.rs
:language: rust
:start-after: ANCHOR: walk
:end-before: ANCHOR_END: walk
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../../examples/sbml/workflow.py
:language: python
:start-after: ANCHOR: walk
:end-before: ANCHOR_END: walk
:dedent:
```
:::
::::

Three things are worth noticing about that walk, because they are what makes it a *reading* of the
model rather than a dump of it:

* the species names are the ones the modeller chose, so a reaction named `Susceptible_to_Exposed`
  tells you what the model is about without opening the paper;
* the numbers of a species are concentrations, unless the document says otherwise; a species whose
  `hasOnlySubstanceUnits` is true is measured in amounts instead
  ([The object model](../the-object-model.md) is the chapter about that distinction);
* a reaction holds *references* to its species, so the same species can appear on both sides of a
  reaction, and the reaction is not where a species' name lives.

What the walk does not show is the mathematics: each reaction has a kinetic law, which is a formula
over the species and parameters of the model. [Formulas](../formulas.md) is the chapter about
reading one, and it is worth doing on a model you have just walked, because a rate law is where a
model's assumptions actually are.

## The questions a first read does not answer

Two things a reader usually wants to know next are not in this walk:

* **Is it correct?** The report of [Validating a document](../validation.md) is the answer, and
  [Checking and repairing](check-and-repair.md) applies it to this document. A model that a tool
  refused is not a model you cannot read: it is a model with one or two things to fix.
* **What does it compute?** The library reads and edits models; it does not simulate them. A model
  that has been read is data, and what a simulator does with it is a different program's business.

## What you can do now

* Say which SBML a file is, and whether it holds the objects you expect.
* Summarise a model you did not write: its compartments, species, reactions and their references.
* Tell what a first read cannot answer, and where the answer lives.

Where to go next: [Changing a value and saving it](change-and-save.md) is the next task on the same
document, and [Reading a qualitative model](qualitative-model.md) is the same kind of reading for a
model that is not kinetics.
