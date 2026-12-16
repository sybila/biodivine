# Reading a constraint-based model

The model you opened is a metabolic network: a list of reactions with flux bounds, an objective, and
genes behind the reactions. It is the input of a linear program rather than a system of differential
equations, and this chapter reads it as that program. It assumes you have read [The packages in
practice](../packages-in-practice.md), which introduces the FBC package, and that you know what the
bounds and the objective are.

## The document

The model is the one the library's own tests use: a small genome-scale model with five gene products,
one objective and one reaction of interest. It is in
`biodivine-lib-sbml/test-inputs/test-fbc/example_fbc.xml`, and its own notes say what it is: a minimal
model that demonstrates the Level 3 packages, taken from Keating et al. (2019). That makes it a good
first constraint-based model to read, and `biodivine-lib-sbml/test-inputs/README.md` records that the
directory predates the provenance note of the other test inputs.

## Read the genes

The part of a constraint-based model that has no counterpart in a kinetic model is the gene product:
a reaction is enabled by genes, and the association of the reaction says how. The example reads the
gene products of the model and the association of one reaction, which is a single gene there:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../../examples/sbml/fbc.rs
:language: rust
:start-after: ANCHOR: gene_products
:end-before: ANCHOR_END: gene_products
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../../examples/sbml/fbc.py
:language: python
:start-after: ANCHOR: gene_products
:end-before: ANCHOR_END: gene_products
:dedent:
```
:::
::::

The association is a small Boolean tree, because a reaction may need a whole enzyme complex (an `and`
of genes) or one of several alternatives (an `or`), nested as deep as the biology requires. A
reaction whose association is a single reference is the simple case, and the tree is the general one:
the same shape a transition's formula has in a qualitative model.

## What a reading of such a model gives you

Three questions are worth asking in order, and each one is a step in the same file:

* **What may happen?** The flux bounds of every reaction, resolved through the parameters they name
  ([the packages chapter](../packages-in-practice.md) shows that resolution). A reaction bounded
  below and above is a reaction whose flux is a variable of the program.
* **What is the model for?** The objective, its direction and its coefficients, and which objective
  of the model is the active one.
* **What does the model depend on?** The gene products, and the association of each reaction, which
  is what connects the program to a genome.

What the library does *not* do with any of it is solve the program: it reads, edits and validates
models, and a solver is a different program. What it gives a solver is the model, typed, with the
bounds resolved and the objective known.

## Reading a model whose bounds are odd

Two things about FBC models are worth knowing before you trust a reading, because both are common in
the wild:

* **A bound that names a parameter the model does not have** is a violation, and the library reports
  it as a rule of the package rather than resolving it to nothing.
* **A model that states several objectives and no active one** is ambiguous for a solver; the
  package states which objective is active, and the accessor above is what reads it. A model without
  one is a model to ask its author about.

## What you can do now

* Read the gene products of a metabolic model, and the association that enables a reaction.
* Resolve the flux bounds of a reaction through the parameters of the model.
* Say which objective is the model's, and in which direction.
* Say what a constraint-based model needs before a solver can be pointed at it.

Where to go next: [the workflows](index.md) list the other tasks, and [Known
limitations](../limitations.md) is the chapter to read before you build a pipeline on top of any of
them.
