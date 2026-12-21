# The packages in practice

You downloaded a model and half of its tags start with `fbc:` or `qual:` or `comp:`. This chapter is
about what those packages add to a model and how to reach it: what a constraint-based model, a
qualitative model, a composed model, a multi-state species, a diagram and a group look like when the
library reads them, and which packages it types and which it does not.

[Levels, versions and packages](levels-versions-and-packages.md) is the chapter about how a document
declares a package. This one assumes you know that a package adds its own namespaces to a document
and gets on with the content.

## FBC: bounds, an objective and gene products

A constraint-based model is a metabolic network read as a linear program: the reactions of the model
are the variables, the flux bounds say how much of each reaction may happen, and an objective says
which linear combination of fluxes the model is asking to maximize or minimize. The FBC package adds
exactly those three things, plus gene products, which say which gene enables a reaction.

The bounds are the part that surprises people, because they are not numbers:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/fbc.rs
:language: rust
:start-after: ANCHOR: bounds
:end-before: ANCHOR_END: bounds
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/fbc.py
:language: python
:start-after: ANCHOR: bounds
:end-before: ANCHOR_END: bounds
:dedent:
```
:::
::::

A bound names a parameter, and the parameter holds the number. That indirection is what lets a model
state one bound once and use it on hundreds of reactions, which is what a genome-scale model does.

The objective is a direction plus a weighted sum of reactions, and a model may state several
objectives and say which one is active:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/fbc.rs
:language: rust
:start-after: ANCHOR: objective
:end-before: ANCHOR_END: objective
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/fbc.py
:language: python
:start-after: ANCHOR: objective
:end-before: ANCHOR_END: objective
:dedent:
```
:::
::::

The example reads `biodivine-lib-sbml/test-inputs/test-fbc/example_fbc.xml`; [the workflow on
constraint-based models](workflows/constraint-based-model.md) says where that document comes from and
what it is.

Two things about this package are worth knowing before you rely on it. The library types the
**Version 2** element set, and Version 1's `listOfFluxBounds` has no typed objects; and the flux
bounds of a reaction refer to parameter identifiers. Rust's typed reference view resolves each
bound within the containing model. The Python example looks up the identifier in that model's
parameter list.

## qual: qualitative models

A qualitative model has no concentrations. It has qualitative species, each with a range of levels,
and transitions that set those levels from a Boolean formula over the levels of the inputs. That is
how a Boolean network is written as SBML, and the package is what makes it more than a diagram of
arrows.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/qual.rs
:language: rust
:start-after: ANCHOR: species
:end-before: ANCHOR_END: species
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/qual.py
:language: python
:start-after: ANCHOR: species
:end-before: ANCHOR_END: species
:dedent:
```
:::
::::

A qualitative species is placed in a compartment like any other species, which is what lets a model
mix the two kinds. [The workflow on qualitative models](workflows/qualitative-model.md) is where the
transitions and their formulas are read. If you want to read a qualitative model as a network, or
convert it to or from the other logical formats, the [Logical models](../io-logical/index.md) part
has a chapter on [SBML-qual](../io-logical/sbml-qual.md) that does both.

The qual accessors `qual_id` and `qual_name` read the package identity. The inherited `id`
and `name` see the same attributes on classes that declare them. Version 1 uses the package
prefix, while Level 3 Version 2 also accepts unprefixed identity attributes. Edits preserve
the spelling already present in the file.

## comp: hierarchical models

The Hierarchical Model Composition package is what turns several models into one. A composed document
holds its *model definitions* beside the model, and its *submodels* instantiate them; a submodel may
also expose ports, delete components of the definition it brings in, or replace one component with
another. The example matches a submodel’s identifier against the definitions in the document:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/packages.rs
:language: rust
:start-after: ANCHOR: comp
:end-before: ANCHOR_END: comp
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/packages.py
:language: python
:start-after: ANCHOR: comp
:end-before: ANCHOR_END: comp
:dedent:
```
:::
::::

This is the one package whose objects live *outside* the model: a model definition is a sibling of
the model, which is why the document element is what hands out the list. A document that composes
models can also state a `required="true"` flag, because replacing a component can change what the
model computes ([the packages chapter](levels-versions-and-packages.md) explains that flag).

## multi: multi-state species

The Multistate, Multicomponent and Multicompartment Species package describes a species that is not a
single pool: a receptor with two binding sites, a protein with a phosphorylation state, a complex
whose parts sit in different compartments. The species is a *structure* whose type says which
components it has and whose features say which state each of them is in.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/packages.rs
:language: rust
:start-after: ANCHOR: multi
:end-before: ANCHOR_END: multi
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/packages.py
:language: python
:start-after: ANCHOR: multi
:end-before: ANCHOR_END: multi
:dedent:
```
:::
::::

A species feature is a package *extension* of a core object rather than an object of its own, which
is why reading it is a cast: the species is a species, and its features are the package's view of
it.

## layout and groups: diagrams and membership

Two packages add no mathematics at all. **Layout** stores the diagram of a model beside the model, as
a canvas with one glyph per compartment, species and reaction, each with a position and a size and
each pointing at the object it draws:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/packages.rs
:language: rust
:start-after: ANCHOR: layout
:end-before: ANCHOR_END: layout
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/packages.py
:language: python
:start-after: ANCHOR: layout
:end-before: ANCHOR_END: layout
:dedent:
```
:::
::::

**Groups** states that a set of components belongs together, and its kind says what the set means: a
classification of things that are alike, a partonomy of things that are parts of one another, and a
few other relations the package defines. Its members are references, so a group never owns what it
groups:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/packages.rs
:language: rust
:start-after: ANCHOR: groups
:end-before: ANCHOR_END: groups
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/packages.py
:language: python
:start-after: ANCHOR: groups
:end-before: ANCHOR_END: groups
:dedent:
```
:::
::::

Neither of these packages changes what a model computes, which is why a reader meets them without
noticing: they add objects that say where things are drawn and which things belong together, and
nothing that a simulator reads. That is also what the `required` flag of a package declaration says,
and the reason `layout:required` is always `false`.

## The packages this chapter does not show

Other packages have typed objects in this library as well. They are smaller, or narrower, than the
ones above, and each has a section of its own on the crate's package coverage page, which is
`biodivine-lib-sbml/docs/design/package-coverage.md` in a checkout of the crate and is published with
the crate documentation:

| package | what it adds | its section |
| --- | --- | --- |
| arrays | dimensions and index formulas, which make an object an array of values | [#package-arrays](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-arrays) |
| distrib | uncertainty on a value, and the statistics that describe a distribution | [#package-distrib](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-distrib) |
| dyn | references that an event applies to, and the spatial components of a compartment | [#package-dyn](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-dyn) |
| req | a statement that another package changes the mathematics of an object, and whether the object is usable without it | [#package-req](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-req) |

The packages the library does not type are these, and a document that declares one of them is still
read, edited and written correctly: **render**, the drawing instructions of a diagram; **spatial**, a
geometry payload for spatial simulators; and **FBC Version 3**, which the specification checkout
states in prose only. The lint a document of an untyped package earns, and why it exists, are on
[Levels, versions and packages](levels-versions-and-packages.md); what a program should do about it
is on [Known limitations](limitations.md).

## What you can do now

* Read a metabolic model as a linear program: its bounds, its objective and the genes behind its
  reactions.
* Read a qualitative model, a composed model and a multi-state species.
* Reach a diagram and a group, and say why neither changes what a model computes.
* Find out what of any other package the library types, and what it does not.

Where to go next: [the workflows](workflows/index.md) take three of these further as tasks, and
[Validating a document](validation.md) is the chapter about the report that a package's own rules
appear in.

The descriptions of the packages in this chapter are adapted from their specifications, which are
part of the SBML standard; see [Where this text comes from](index.md#where-this-text-comes-from).
