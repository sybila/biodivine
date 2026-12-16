# Biodivine SBML

You have a file that ends in `.sbml`, or a model that some tool exported as one, and you want to
know what is inside it, change something in it, or check that it is correct. This part of the book
teaches you the format and the library that reads it at the same time, so that the file stops being
a wall of tags and the library stops being a list of functions.

Add the Rust crate with `cargo add biodivine-lib-sbml@0.3.0`. The library's Python API is
`biodivine.sbml`. See [Installation](../installation.md) for the library versions used by the
published package and the workspace. See the [SBML API reference](https://docs.rs/biodivine-lib-sbml/0.3.0/biodivine_lib_sbml/)
for the Rust modules and validation coverage.

The [SBML Workbench](https://biodivine.fi.muni.cz/workbench/latest/) uses the same Rust library
to open, inspect, edit, and validate models in a browser. Try a bundled example to explore the
object model and jump from a validation finding to the affected element.

Every example in this part has a Rust tab and a Python tab. Both show a program you can run.

## What SBML is

SBML, the *Systems Biology Markup Language*, is an electronic model representation format for
systems biology. It describes the things a model of a biological system is made of: compartments,
species, reactions, and the mathematics that connects them. It writes them in XML, so that a program
that simulates a model, one that draws it and one that analyses it can exchange the model.

SBML is not a programming language and not a simulation algorithm, and it is deliberately not a
universal modelling language either: it is a common intermediate format that carries the essential
aspects of a model between tools. The standard is developed by an international community and
published by the SBML Editors, as a family of documents: a *core* specification and one
specification per *package* ([Levels, versions and packages](levels-versions-and-packages.md) is the
chapter about that family).

What makes SBML worth a library rather than an XML parser is that the format is a *typed object
model*. A document is not a bag of tags: a `<species>` is a species with a compartment, a
concentration and a flag that says whether the numbers are amounts or concentrations, and the
specification states which attributes it must have, which elements may contain it and which
formulas may refer to it. A library that knows those rules can hand you the model instead of the
tags, and can check a document against the rules it knows.

## What this part teaches

By the end of the part you can do the four things the library is for:

* **read** a document, of any level, version and package the library knows, and reach the objects
  inside it by name and by type;
* **read the mathematics**: the MathML formulas of kinetic laws, rules, events and constraints, as
  typed trees rather than as text;
* **change** a document and write it back without losing the parts the library does not interpret,
  such as annotations and the content of a package it does not type;
* **check** a document against the conformance rules the library implements, read the report it
  produces, and repair what it reports.

Along the way the part introduces the standard itself: the anatomy of a document, the object model,
the formula language, the three axes of level, version and package, and the packages this library
types.

## Two reading paths

**You are new to SBML.** Read [What SBML is](what-is-sbml.md), [The object
model](the-object-model.md), [Formulas](formulas.md) and [Levels, versions and
packages](levels-versions-and-packages.md) first, in that order, and stop wherever you have what you
need. Those four chapters teach the format; [the packages in practice](packages-in-practice.md) and
[Validating a document](validation.md) add the packages and the reports, and chapter 8 is where they
come together in tasks.

**You have a job to do.** Go to [the workflows](workflows/index.md), chapter 8, and pick the one
that matches: inspecting a model you downloaded, changing a value and writing it back, checking and
repairing one, or reading a qualitative or a constraint-based model. Each workflow says in its first lines what it assumes you
know, and links back into chapters 2 to 7 for the rest.

## The chapters

| # | chapter | what it gives you |
| --- | --- | --- |
| 1 | this page | why SBML exists, and how to read this part |
| 2 | [What SBML is](what-is-sbml.md) | the anatomy of a document, and a first real one read in both languages |
| 3 | [The object model](the-object-model.md) | one example per kind of object, and what `SBase`, `SId` and `metaId` mean |
| 4 | [Formulas](formulas.md) | the MathML subset: reading a formula and building one |
| 5 | [Levels, versions and packages](levels-versions-and-packages.md) | the three axes, and which documents the library resolves a model for |
| 6 | [The packages in practice](packages-in-practice.md) | FBC, qual, comp, multi, layout, groups and the other typed packages, one use case each |
| 7 | [Validating a document](validation.md) | the report, its severities, what is not checked, and the repair |
| 8 | [The workflows](workflows/index.md) | inspecting a model, changing and saving a value, checking and repairing, qualitative and constraint-based models |
| 9 | [Using the Python package](python-usage.md) | what is Pythonic on purpose, the exceptions, and interruption |
| 10 | [Known limitations](limitations.md) | what the library does not do, stated plainly |
| 11 | [For maintainers](for-maintainers.md) | the workspace layout, checks, setup, and how to add a package |

## Where this text comes from

The object model descriptions, the summaries of the conformance rules and the class diagrams of this
part are adapted from the SBML specification, in particular:

> **The Systems Biology Markup Language (SBML): Language Specification for Level 3 Version 2 Core**,
> Release 2, 29 March 2019.
>
> Michael Hucka (Chair), Frank T. Bergmann, Claudine Chaouiya, Andreas Dräger, Stefan Hoops, Sarah M.
> Keating, Matthias König, Nicolas Le Novère, Chris J. Myers, Brett G. Olivier, Sven Sahle, James C.
> Schaff, Rahuman Sheriff, Lucian P. Smith, Dagmar Waltemath, Darren J. Wilkinson and Fengkai Zhang.
>
> SBML is developed and maintained by the SBML Editors, <sbml-editors@sbml.org>, <https://sbml.org>.

The material is reused with the permission of the SBML Editors. The chapters that adapt it say so
where they do. The figures are the specification's own, except the container figure of chapter 5,
which is a redraw of a figure the specification draws with TikZ; `biodivine-lib-sbml/docs-images/`
holds one file per figure and states where each one comes from and whether it was changed.

The library, and therefore the names in the examples, follow the specification's class names. Where
this part needs a term the specification does not use, it says so at first use.

## Where to go next

* Read [What SBML is](what-is-sbml.md) next if you are starting from nothing.
* Read [the workflows](workflows/index.md) next if you already have a file and a task.
* Read [Known limitations](limitations.md) first if you are deciding whether to depend on the
  library at all.

```{toctree}
:maxdepth: 1
:hidden:
what-is-sbml
the-object-model
formulas
levels-versions-and-packages
packages-in-practice
validation
workflows/index
python-usage
limitations
for-maintainers
```
