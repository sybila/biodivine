# Known limitations

You are deciding whether to build on this library, or you have found something it does not do. This
chapter states what it does not do in one place, so that you do not have to discover it from an
exception, and it separates three different kinds of "not": what the library does not model, what it
models but does not check, and the few places where a check it does run is known to be wrong.

Everything here is a decision or a measured gap rather than an accident, and most of the decisions
come from the specification itself.

## What the library does not model

* **Level 1**, and any level or version it does not know: the document is readable and editable, but
  it resolves no model. The exact contract, and the namespace of Level 2 Version 1, are on [Levels,
  versions and packages](levels-versions-and-packages.md).
* **The packages the library does not type**, and one version of a fourth: `render`, `spatial`, and
  FBC Version 3. A document that declares one of them is still read, edited and written, and it earns
  the `unmodelled-package` lint so that "no issues" never means "checked" for content the library did
  not read.
  [The packages in practice](packages-in-practice.md) is the chapter about which packages are typed,
  and the crate's package coverage page (`biodivine-lib-sbml/docs/design/package-coverage.md`) states
  package by package what is typed and what is not.
* **Most of the conformance rules of the specification.** The library reports the rules it
  implements, under the specification's own rule ids, and the crate's rule coverage page
  (`biodivine-lib-sbml/docs/design/rule-coverage.md`) lists every rule with the gap named. The
  standard's `consistency` and `modeling` rules are not checked at all, because they are
  recommendations rather than conformance rules.
* **The subset of MathML that SBML does not permit**, which has no typed node. It is not lost: it
  stays in the document, reachable through the XML element of the node it belongs to, and the
  validation layer reports it. [Formulas](formulas.md) is the chapter about the subset.
* **A rule set written in Python.** The rule machinery is public in Rust and reachable from Python as
  *data* (`RuleSet`, `RuleDescriptor`, `RuleKind`, the severities), but a rule set implemented in
  Python cannot be injected into a validation pass: a rule set is a slice of Rust objects, and
  calling back into Python in the middle of the walk would put the interpreter inside the document
  lock. Writing a package is a Rust exercise ([For maintainers](for-maintainers.md) has the
  checklist).

## What the library reads but does not interpret

`notes` is XHTML and `annotation` is arbitrary XML, and the library keeps both as XML: it does not
interpret them, does not validate them beyond what the specification says about their presence, and
does not rewrite them. The same is true of the content of a package the library does not know: it is
reachable through the dynamic accessors and the XML layer, and it survives a read, edit and write
cycle.

## What the library does not evaluate

The library reads, edits and validates models. It does not simulate them and it does not evaluate a
formula:

* a **constraint** is read like any other formula and not enforced, so a constraint whose formula is
  literally false reports nothing;
* an **event** is read as the objects it is made of, and nothing runs its trigger;
* a **qualitative model's** transitions are read as inputs, outputs and formulas, and nothing
  computes the next state of the network.

## Where a check is known to be wrong

Four places are worth knowing before you trust a report, because the library's behaviour there is
either narrower or wider than the specification:

* **A rule target that is over-determined is not reported.** The specification states, in its
  appendix on model consistency, that a symbol assigned by a rule must not also be assigned
  elsewhere: a parameter targeted by an assignment rule must not be `constant`, and a species
  targeted by a rate rule must not have `boundaryCondition="true"`. Those statements are
  recommendations for model consistency rather than validation rules, and this library does not
  report them: a document with either of those pairs validates with no issues.
* **A logarithm with a base is reported as a violation.** Rule 10218 counts the arguments of every
  operator of the MathML subset. The subset permits a `log` to carry a `logbase` child, which makes
  it a two-argument application, and the library counts `log` as a one-argument operator, so such a
  formula is reported as `10218` even though the specification allows it. The formula is read
  correctly and written back unchanged.
* **A transition's identifier is read under its own name.** The qual package identifies a
  transition with a `qual:id` attribute, which is not the core `id` attribute, so the typed accessors
  spell it `qual_id()` in Rust and `qual_id` in Python (`qual_name` for `qual:name`). Reading
  `transition.id` returns the core attribute, which a transition normally does not carry, so it is
  `None` by design rather than by omission.
* **A warning is not a severity you will meet.** The report can carry three severities, and every
  rule this library checks is an error or an info.

## What a clean report does not mean

The validator implements the rules of the specification that the library implements, and it says
which ones it checked: the report names the rule of every finding, and a rule that never fires leaves
no trace. A document that validates is a document for which the implemented rules found nothing,
which is not the same as a document that is correct. [Validating a document](validation.md) is the
chapter about reading a report, including the note that says a subtree was not walked at all.

## What you can rely on

Three properties of the library are worth stating from the same side, because they are promises
rather than gaps:

* **A read, edit and write cycle does not lose content.** Where SBML *interprets* text as a value (an
  identifier, a number, an enumerated value), the incidental whitespace around that value is
  ignored, because the XML Schema datatypes collapse it; everything else is written as it was read.
* **A document is thread-safe.** A document is a handle to a shared tree: two threads can read the
  same document at once, and an edit is a mutation of the tree that other threads see. The typed
  accessors are cheap handles, so a value read on one thread stays valid on another.
* **A long operation can be interrupted.** Parsing, validating and serializing consult a cancellation
  trigger, which is what the `cancel-this` crate provides in Rust and what `Ctrl-C` does in Python.

## What you can do now

* Say what the library does not model, and where the numbers for each package and rule are stated.
* Tell "not modelled" from "not checked" from "checked, and wrong".
* Know which of your own computations the library will not do for you.
* Know what a clean report does and does not promise.

Where to go next: [the workflows](workflows/index.md) are the tasks, and the crate's own package and
rule coverage pages are the two documents to read if you need the gap for one package or one rule.
