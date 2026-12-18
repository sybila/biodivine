# Changing a value and saving it

One number in the model is wrong, or you want to see what a different one does. This chapter changes a
value, writes the document out, reads it back and checks that the change is there and that nothing
else was lost. It uses the same document as [Inspecting a model](inspect-a-model.md), and it assumes
you can reach an object in it.

## Change it

An accessor is a *view* onto one attribute of one element, so writing through it changes the document
in place: the model you are holding is the model you edited, and nothing has to be rebuilt around it.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../../examples/sbml/workflow.rs
:language: rust
:start-after: ANCHOR: change
:end-before: ANCHOR_END: change
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../../examples/sbml/workflow.py
:language: python
:start-after: ANCHOR: change
:end-before: ANCHOR_END: change
:dedent:
```
:::
::::

Finding the parameter to change is the part of the example that is about the model rather than about
the library: the parameters are a list, and the one you want is the one whose identifier is the name
the modeller gave it. The same holds for a species, a reaction or an object inside a package.

Use `rename_sid` or `rename_metaid` to update an identifier along with references that resolve to
it. These functions are available in Rust's
[`references` module](https://docs.rs/biodivine-lib-sbml/0.3.0/biodivine_lib_sbml/references/)
and under `biodivine.sbml` in the Python bindings built from this workspace.

## Save it

Writing is one call, and the reason the example writes to a file and reads the file back is that this
is the only way to be sure the change is in the *file*, and not only in the object you edited:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../../examples/sbml/workflow.rs
:language: rust
:start-after: ANCHOR: save
:end-before: ANCHOR_END: save
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../../examples/sbml/workflow.py
:language: python
:start-after: ANCHOR: save
:end-before: ANCHOR_END: save
:dedent:
```
:::
::::

What survives that round trip is the point of the design, and it is worth stating plainly, because it
is what makes the library usable on a model somebody else wrote:

* **the parts the library interprets** are written from the objects, so a value you changed is the
  value in the file;
* **the parts it does not interpret** are written as they were read: `notes`, `annotation`, the
  content of a package the library does not type, and any element of a formula outside the MathML
  subset it knows. The example checks the notes of the model for exactly this reason;
* **the layout of the file** is not preserved. The library writes a document from its tree, so the
  whitespace between elements and the order of the attributes of an element differ from the file you
  read. A diff of the two files is therefore not a diff of the models.

If you only need the text, `to_xml_string()` in Rust and `str(document)` in Python are the same
operation without the file.

## Writing somewhere else

The example writes to a temporary directory, and that is the habit worth having: the documents the
workflows read belong to the library's tests, and a workflow that writes into them makes the next
reader's run depend on yours. Two other habits follow from the same idea:

* keep the original file, and write the edited document to a new path, so that a wrong edit is not a
  lost document;
* validate what you wrote before you hand it on, which is the next workflow.

## What you can do now

* Change a value in a document you did not write, and write the result to a file.
* Say what a read, edit and write cycle preserves and what it does not.
* Check your own edit by reading the file back.

Where to go next: [Checking and repairing](check-and-repair.md) is the next task, and
[Formulas](../formulas.md) is the chapter for an edit that changes a rate law rather than a number.
