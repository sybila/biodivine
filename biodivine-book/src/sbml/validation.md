# Validating a document

A tool refused your model, or you want to know whether a model you downloaded is sound before you
build on it. This chapter is about the answer the library gives: a report that names every finding,
says how serious it is and where it was found, and that you can act on. Validation never refuses to
read a document, so this is the chapter that tells you whether a document you already hold is
correct.

## The report

Validation is *explicit* in this library. Every check the library performs is one function with a
rule id, a severity, and a message that says what is wrong and where. The id is the number of the
rule in the specification, or a name of the library's own for a diagnostic that no rule covers. A
validation pass returns all of it as a report; it does not throw the first problem away.

The document the examples of this chapter validate is the same model twice: two species that share an
identifier, which rule 10301 forbids.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/validation.rs
:language: rust
:start-after: ANCHOR: broken
:end-before: ANCHOR_END: broken
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/validation.py
:language: python
:start-after: ANCHOR: broken
:end-before: ANCHOR_END: broken
:dedent:
```
:::
::::

Validating it is one call, and the report is the result:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/validation.rs
:language: rust
:start-after: ANCHOR: report
:end-before: ANCHOR_END: report
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/validation.py
:language: python
:start-after: ANCHOR: report
:end-before: ANCHOR_END: report
:dedent:
```
:::
::::

The message names the object and the model it belongs to, because a report that says *what* is wrong
without saying *where* is not much use on a document with a thousand species.

Printing an issue includes its rule, severity, readable location, and message. Use
`issue.location()` in Rust or `issue.location` in Python to display only the path. Identifiers
or sibling positions help distinguish elements with the same tag.

## Severities and kinds

A finding has one of three severities: `Error`, `Warning` or `Info`, which is the API's spelling of
what a reader would call a note. The rules this library implements are errors and infos today, and no
rule it checks is a warning, so a `Warning` in a report is not something you will meet yet. Only an
`Error` means the document violates the specification; a document whose report holds only infos is
still a valid document. The *kind* of a rule is a separate axis: a `SpecRule` is a rule of the
specification, and a `LibraryLint` is a diagnostic this library adds (an unused namespace
declaration, a model that was not modelled).

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/validation.rs
:language: rust
:start-after: ANCHOR: severities
:end-before: ANCHOR_END: severities
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/validation.py
:language: python
:start-after: ANCHOR: severities
:end-before: ANCHOR_END: severities
:dedent:
```
:::
::::

In Python the report is a container as well as a result: it is iterable, it has a length, it groups
its findings (`errors`, `warnings`) and it says whether the document is valid (`is_valid`). Its
truth value follows the container convention, so `if report:` asks whether there is any finding at
all, and `if not report.is_valid:` is the question a program usually means.

## What was not checked

The walk is a *typed* walk: it visits the objects of the document as the objects they claim to be.
When the type check of a subtree fails, the walk skips that subtree, because the typed accessors
inside it would read attributes that may not be there, and it reports one issue for the subtree
instead.

Read coverage lints alongside the errors. `not-validated` identifies a skipped subtree.
`partially-checked-level` identifies a Level 2 document, and `unmodelled-level` and
`unmodelled-package` identify content outside the typed validator’s coverage. A document beyond
the validation depth limit raises an error before the walk runs.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/validation.rs
:language: rust
:start-after: ANCHOR: not-validated
:end-before: ANCHOR_END: not-validated
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/validation.py
:language: python
:start-after: ANCHOR: not-validated
:end-before: ANCHOR_END: not-validated
:dedent:
```
:::
::::

The note names the rule that made the type check fail, which is the rule to look up first: the object
it was found on is the object whose contents the walk did not see.

## Repairing what it reports

Validation reads the document as it is, so fixing a violation is an edit like any other, and the next
pass sees the fix. Nothing is re-read and nothing is rebuilt: the report of the next pass is a report
about the document you are holding.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/validation.rs
:language: rust
:start-after: ANCHOR: fix
:end-before: ANCHOR_END: fix
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/validation.py
:language: python
:start-after: ANCHOR: fix
:end-before: ANCHOR_END: fix
:dedent:
```
:::
::::

[The workflow on checking and repairing](workflows/check-and-repair.md) is the same idea on a document
somebody else wrote, where the violation is real and the repair has to be found first.

## A document that must be valid

A program that cannot do anything useful with a broken document usually wants an exception rather
than a report. In Python that is one call: `document.validate_strict()` raises `SbmlValidationError`
when the report contains an error, and the exception carries the issues (`error.issues`) so the
report is not lost. In Rust the report is the only form, and the caller decides:

```rust
// In a function that returns `Result<(), Vec<SbmlIssue>>`:
let issues = document.validate()?;
if !issues.is_empty() {
    return Err(issues);
}
```

## The rules themselves

The set of rules the library implements is public data: a rule set holds one descriptor per rule,
with the id, the kind, the severity and a one-line summary, and it can be looked up by id. In Python
that is `sbml.RuleSet.CORE`, which is useful for two things: reporting *which* rules a run checked,
and building a rule set of your own when you write a package ([For
maintainers](for-maintainers.md) is the chapter about that).

## What is not checked at all

The report is honest about what the walk skipped, and [Known limitations](limitations.md) is the
chapter that states what the library does not check even when nothing was skipped: which rules of the
specification are not implemented, which statements of the specification are not validation rules at
all, and the two places where a check of this library is known to be wrong. Read that chapter before
you treat a clean report as a certificate.

## What you can do now

* Read a report: which rule, which object, how serious, and what to do about it.
* Tell an error from a lint, and know what a `not-validated` note means.
* Repair a document and see the report shrink, in either language.
* Find out which rules a run checked.

Where to go next: [the workflows](workflows/index.md) apply this to a document somebody else wrote,
and [the packages in practice](packages-in-practice.md) is the chapter that explains the rules a
package's own report is about.
