# Checking and repairing

A tool refused the file you sent it. This chapter takes a real model with a real defect, reads the
report the library produces, finds the cause, repairs it and validates again. It uses the same
document as [Inspecting a model](inspect-a-model.md), and it assumes you have read
[Validating a document](../validation.md), which explains the report itself.

## Read the report

Validation returns every finding, so the first thing to do with a refused file is to print the report
and look at which rules are named:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../../examples/sbml/workflow.rs
:language: rust
:start-after: ANCHOR: check
:end-before: ANCHOR_END: check
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../../examples/sbml/workflow.py
:language: python
:start-after: ANCHOR: check
:end-before: ANCHOR_END: check
:dedent:
```
:::
::::

This model reports one rule three times, once per reaction, and one library lint. The lint is about
the `render` package: the document declares it, this library does not type it, and the report says so
rather than staying silent. That is a finding to *note*, not a defect to fix.

## Find the cause

Rule 21110 is "the document has an attribute no rule of the specification allows on this element",
and its message names the attribute: `fast`. The attribute is not a typo. It existed in SBML Level 2
and in Level 3 Version 1, where it marked a reaction as fast enough to be treated as a constraint,
and Level 3 Version 2 removed it: every reaction of a Version 2 model is what `fast="false"` used to
mean.

The lesson is the one a reader of a refused file should take away: **a document that a Level 3
Version 2 tool refuses is often a document written for an older version of the language**. The level
and version of the root element are what tell you which language the document claims to be in, and
[Levels, versions and packages](../levels-versions-and-packages.md) is the chapter about them.

## Repair it

The repair is to remove the attribute, and that is an edit with the XML layer rather than with a
typed accessor: an attribute no rule allows has no accessor to remove it, and the XML element of an
object is the escape hatch that reaches it.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../../examples/sbml/workflow.rs
:language: rust
:start-after: ANCHOR: repair
:end-before: ANCHOR_END: repair
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../../examples/sbml/workflow.py
:language: python
:start-after: ANCHOR: repair
:end-before: ANCHOR_END: repair
:dedent:
```
:::
::::

The second report is the point of the workflow: the three errors are gone, nothing was made worse,
and what is left is the one lint that says a package was not checked. That is what a repaired
document looks like: not necessarily an empty report, but a report whose findings you can explain.

## When the repair is a value

Not every repair is an attribute to delete. The report says which rule was broken and which element
it was found on, and the fix follows from the rule:

* a **missing required attribute** is a value to add, which the accessor of that attribute writes;
* a **reference to an object that does not exist** is either the reference or the object to change,
  and the report names both the element and the identifier;
* a **duplicate identifier** is one of the two objects to rename, and
  [Validating a document](../validation.md) shows that repair on a smaller document.

Whatever the repair is, the loop is the same: read the report, decide what the document should say,
edit, and validate again. A finding you cannot explain is worth reporting to whoever wrote the file
rather than editing around.

## What you can do now

* Read a report from a document you did not write, and tell a defect from a lint.
* Recognise a document written for an older version of the language.
* Repair a violation, including one that has no typed accessor.
* Say what a repaired document's report should look like.

Where to go next: [Reading a qualitative model](qualitative-model.md) and [reading a
constraint-based model](constraint-based-model.md) are the two workflows for models whose subject is
not kinetics, and [the packages in practice](../packages-in-practice.md) is the chapter behind them.
