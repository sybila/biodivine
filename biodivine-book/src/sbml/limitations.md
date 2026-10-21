# Known limitations

This chapter states what the library does *not* do, in one place, so that you do not have to
discover it from an exception. Everything here is a decision rather than an accident, and most of
them come from the specification itself.

## Which documents resolve a model

The exact contract, and the namespace of Level 2 Version 1, are on [Levels, versions and
packages](levels-versions-and-packages.md).

A document of a level the library does not model is *readable*: the XML tree is there, the container
reports its level and version, and the document can be edited and written back, including the
elements the library does not understand. What is missing is the model, and with it every typed
object: `document.model` is `None`, the formula layer is reached through the object that holds a
formula, and there is no object to hold one. Validation says as much with the `unmodelled-level`
lint, which is a `LibraryLint` of severity `INFO` - a diagnostic of this library rather than a rule
of the specification, and not an error, because a document this library cannot model is not a
*broken* document. A program that needs a model must therefore check for one:

```python
document = sbml.reads(source)
if document.model is None:
    raise ValueError(f"not modelled: {document.level}.{document.version}")
```

The lint is the signal, and `document.validate()` reports it with the reason. Level 1 in particular
is a different language rather than an older spelling of this one: a compartment, a species and a
reaction all have a required `name` and no identifier at all, a compartment has a `volume` rather
than a size, and a species has a required `initialAmount` rather than a concentration. Reading such
a document into the Level 3 object model would produce a model that *looks* right and is not, which
is why the library declines instead.

## The subset of MathML

SBML permits a subset of MathML, and the library models that subset (see
[Formulas](formulas.md)). A formula element outside the subset is not lost - it stays in the
document, and it is reachable through the XML element of the node it belongs to - but it has no
typed node, and the validation layer reports it.

## Validation is a walk, not a proof

The validator implements the rules of the specification that the library implements, and it says
which ones it checked: the report names the rule of every finding, and a rule that never fires
leaves no trace. A document that validates is a document for which the implemented rules found
nothing, which is not the same as a document that is correct - see the crate's `VALIDATION.md` for
the list, and the `unmodelled-level` lint above for the case where a whole model was skipped.

## A rule target that is over-determined is not reported

The specification states, in its appendix on model consistency, that a symbol assigned by a rule must
not also be assigned elsewhere: a parameter targeted by an assignment rule must not be `constant`,
and a species targeted by a rate rule must not have `boundaryCondition="true"`. Those statements are
recommendations for model consistency rather than validation rules, and this library does not report
them: a document with either of those pairs validates with no issues. A document that makes such a
statement twice is not invalid SBML, but a simulator may disagree with itself about it.

## A logarithm with a base is reported as a violation

Rule 10218 counts the arguments of every operator of the MathML subset. The subset permits a `log`
to carry a `logbase` child, which makes it a two-argument application, and the library counts `log`
as a one-argument operator: a formula such as `<apply><log/><logbase><cn>2</cn></logbase><cn>8</cn></apply>`
is reported as `10218` even though the specification allows it. The formula is read correctly (the
tree has the `logbase` as its first child) and written back unchanged, so the only consequence is a
false report on a legal document.

## A rule set cannot be implemented in Python

The rule machinery is public in Rust and reachable from Python as *data* (`RuleSet`,
`RuleDescriptor`, `RuleKind`, the severities), but a rule set implemented in Python cannot be
injected into a validation pass: a rule set is a slice of Rust objects, and calling back into Python
in the middle of the walk would put the interpreter inside the document lock. Writing a package is
a Rust exercise (see [Writing an SBML extension](extensions.md)).

## Notes, annotations and foreign content are opaque

`notes` is XHTML and `annotation` is arbitrary XML, and the library keeps both as XML: it does not
interpret them, does not validate them beyond what the specification says about their presence, and
does not rewrite them. The same is true of the content of a package the library does not know: it is
reachable through the dynamic accessors and the XML layer, and it survives a read/edit/write cycle.

## Thread safety

A document is a handle to a shared tree, and the tree is thread-safe: two threads can read the same
document at once, and an edit is a mutation of the tree that other threads see. The typed accessors
are cheap handles, so a value read on one thread stays valid on another. Interrupting a long
operation (a parse, a validation, a serialization) is what the `cancel-this` crate is for, and the
Python bindings do it for you: a `KeyboardInterrupt` during a long call stops the work and raises.
