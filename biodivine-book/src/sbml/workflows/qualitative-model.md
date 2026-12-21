# Reading a qualitative model

The model you opened has no concentrations: its species take levels, and each transition says which
level an output takes depending on the levels of its inputs. That is a Boolean (or multi-valued)
network written as SBML, and this chapter reads one as a network rather than as a list of objects. It
assumes you have read [The packages in practice](../packages-in-practice.md), which introduces the
qual package and the qualitative species of a model.

## The document

The model is a variant of the specification's example of the lysis-lysogeny decision of phage
lambda: four genes in one compartment, and four transitions. It is in
`biodivine-lib-sbml/test-inputs/test-qual/basic_example.xml`. `biodivine-lib-sbml/test-inputs/README.md`
records why it is a variant: the published example spells two of its identifiers in two ways, so the
copy here uses the spellings the model declares.

## Read a transition

A transition is the package's replacement for a reaction. It has inputs whose sign says how they
influence it, outputs that it sets, and the logical formula that decides which level an output takes:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../../examples/sbml/qual.rs
:language: rust
:start-after: ANCHOR: transitions
:end-before: ANCHOR_END: transitions
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../../examples/sbml/qual.py
:language: python
:start-after: ANCHOR: transitions
:end-before: ANCHOR_END: transitions
:dedent:
```
:::
::::

Three things about that structure are worth knowing before you read a whole network with it:

* **The formula is ordinary MathML**, so it is read with the same typed tree a kinetic law is
  ([Formulas](../formulas.md)). What makes it a *logical* formula is what it is about: comparisons of
  species against levels, combined with `and`, `or` and `not`.
* **The default term is the fallback.** It is the first term of the list, and it says which level the
  output takes when no function term applies. A model whose default term is missing is invalid, and
  the library reports that as a rule of the package.
* **The sign of an input is not the formula.** It is a summary the package asks for, and a tool that
  draws a regulatory graph uses it; the formula is what decides the behaviour. A model whose signs
  disagree with its formulas is a model to be careful with, and the library does not compare the two.

## Reconstruct the network

Reading a qualitative model is mostly one loop: for every transition, take its output, and record the
inputs and their signs. That gives the regulatory graph the model is about, which is what a reader
wants from a Boolean network:

* the **species** are the nodes, with the level range each may take;
* a **transition** is an edge set: its inputs are the regulators of its output;
* the **function terms** are the update rule, case by case, with the default term as the fallback.

Two questions a reader usually has next are outside this library's scope, and worth saying plainly:
the library does not evaluate a formula, so it cannot tell you the state of the network at a given
level assignment, and it does not compare the model's signs with the model's formulas. Both are
things a program built on the library does, and the typed tree is what it needs for it.

## One gap to know about

The typed API of this library does not read a transition's identifier. `qual:id` is what identifies a
transition in the package, and there is no accessor for it: in Rust, `Transition` has none, and in
Python `transition.id` reads the *core* `id` attribute, which a transition does not have, so it is
`None`. The value is in the document, one step away through the XML element
(`transition.element.attributes`). [Known limitations](../limitations.md) records the gap with the
rest of them.

## What you can do now

* Read a transition: its inputs and their signs, its outputs, and the formula that decides the level.
* Tell a default term from a function term, and say what each means.
* Reconstruct the regulatory graph of a qualitative model from its transitions.
* Name what a qualitative model states that this library does not evaluate.

Where to go next: [Reading a constraint-based model](constraint-based-model.md) is the other
non-kinetic workflow, and [the packages in practice](../packages-in-practice.md) is the chapter about
the packages as a whole. To turn a qualitative model into another format — or to read one that
another tool wrote — [the SBML-qual chapter](../../io-logical/sbml-qual.md) of the Logical models
part converts between them through the common model.
