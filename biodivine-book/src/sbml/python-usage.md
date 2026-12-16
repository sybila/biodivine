# Using the Python package

You work in Python and you want the library without the Rust. This chapter is the entry point for
that: what to install, what the module looks like, which differences from the Rust API are deliberate,
how a failure reaches you, and how to find the same thing in libSBML if you already know it.

The other chapters of this part show every example twice, in Rust and in Python, so this chapter
does not repeat the API: it is about the things that are only true of the Python side.

## Install

```sh
pip install 'biodivine>=0.2.0'
```

The package installs the compiled extension as an exact-version dependency. During release
preparation, use the source checkout described in
[Installation](../installation.md); the module is the `sbml` part of the `biodivine` package, and the
native extension it sits on is `biodivine_sys.sbml` (you never need to import the latter).

## The shape of the module

```python
import biodivine.sbml as sbml

document = sbml.read("model.sbml")     # or sbml.reads(text)
model = document.model
for species in model.species:
    print(species.id, species.compartment)
issues = document.validate()
if not issues.is_valid:
    raise ValueError(issues.errors)
document.write("fixed.sbml")
```

The names are the names of the specification: `Model`, `Species`, `Compartment`, `Reaction`,
`KineticLaw`, `FunctionDefinition`, `InitialAssignment`, `Rule` (and its three kinds), `Event`,
`Parameter`, `UnitDefinition`, and so on. Every type of the object model has a class here, so
`isinstance(species, sbml.Species)` is true for a species of any level the library models.

Three shapes cover the whole object model, and [The object model](the-object-model.md) is the chapter
that takes them apart: an **attribute** is a property, a **child** is a property that returns an
object or `None` plus a `create_<name>()` method, and a **list** is a sequence plus a
`create_<name>()` method for the list itself.

## How the layers fit together

The Python package is a thin, idiomatic layer over the Rust library, and the boundary is worth knowing
because error messages and stack traces cross it:

```text
biodivine-lib-sbml          the Rust library: the object model, validation, MathML
biodivine-lib-sbml-py-sys   a mirror of the Rust API, one Python class per type
biodivine-sys               the native extension that links the mirrors together
biodivine.sbml              the Pythonic layer: properties, sequences, exceptions
```

The middle layer is generated from the Rust library and mirrors it exactly: `Species.id` is a
property in Python, and it is the same accessor as `Species::id()` in Rust. The outer layer adds what
Python expects: a list is a sequence, a failure is an exception, a name is spelled the way Python
spells it. You never see the middle layer from the outside: every value the package hands you is a
class of `biodivine`. [How the packages fit together](../packages.md) is the book-level chapter about
why the native layer of every Biodivine library is one shared extension.

## What is Pythonic on purpose

The Rust API is a mirror of the specification, and the Python API is a mirror of *Python*: the
differences are deliberate, and they are the reason the two layers are separate.

| Rust | Python | why |
| --- | --- | --- |
| `species.id().set_some(&x)` | `species.id = x` | a property, not a setter method |
| `species.id().get()` | `species.id` | a value or `None` |
| `model.species().get_or_create()` | `model.create_species()` | a name that says it writes |
| `XmlList<Species>` | a sequence of `Species` | `len`, indexing, iteration, `append`, `pop` |
| `document.validate()?` returning issues | `document.validate()` returning a report | iteration and `len`; `validate_strict()` raises |
| `SbmlError::Xml(..)` | `SbmlXmlError` | an exception that can be caught |
| `species.id` (an `SId`) | `species.id` (a `str`) | the type is a Rust safety net, not a Python one |
| `MathNodeKind::Operator(MathOperator::Times)` | `sbml.MathOperator.TIMES` | a closed set, named |
| `document.to_xml_string()` | `document.to_string()` | the usual spelling |
| `reaction.try_downcast::<FbcReaction>()` | `sbml.FbcReaction.try_cast_from_super(reaction)` | a cast is a call on the type it casts to |

The last row is the one that surprises a Rust user, and it is the shape every package *view* has: the
view is a class of the package, and the cast is asked for by name, so a model of a package you did not
import cannot be reached by accident. [The packages in practice](packages-in-practice.md) shows the
casts in use.

The validation report is worth one more sentence: it is iterable, it has a length, it groups its
findings (`errors`, `warnings`) and it says whether the document is valid (`is_valid`). `bool()`
follows the container convention: a report is true when it is *not empty*, so `if report:` asks
whether there is any finding at all.

To locate a validation finding, read `issue.location` or print the issue. For package declarations,
`declared_package_prefix(*sbml.NS_FBC)` returns the prefix used in the file.
`declares_any_package_version(*sbml.NS_FBC)` accepts any published FBC version.
`declares_modelled_package(*sbml.NS_FBC)` checks the modeled version at its conventional prefix.

## Errors

Every failure is an exception that derives from `SbmlError`: `SbmlXmlError` (not well-formed XML,
which includes a document with no root element), `SbmlIoError` (the file could not be read or
written), `SbmlCancelledError` (the operation was interrupted) and `SbmlValidationError` (a strict
validation that found an error, carrying the `issues`). A document that exceeds
`MAX_DOCUMENT_DEPTH` raises `SbmlNestingDepthError` during validation. The hierarchy also declares
`SbmlUnsupportedLevelError`, which nothing raises today: a document of a level the library does not
model reads, and the `unmodelled-level` lint is what tells you about it (see [Levels, versions and
packages](levels-versions-and-packages.md)). `SbmlDocumentError` is declared for the same reason and
is reported as an XML error in practice: the parser already rejects a document without a root
element.

## Interruption and threads

A long operation (parsing a large document, validating it, serializing it) can be interrupted with
`Ctrl-C`. The bindings release the interpreter lock while the Rust code runs, and on the main thread
the operation runs on a worker thread while the calling thread waits without the lock and checks for
signals between waits: the handler therefore runs on the thread that holds no document lock, its
exception stops the work and it is raised unchanged. A short operation, and one started on another
thread, simply runs with the lock released. In Rust the same cancellation comes from the
`cancel-this` crate, and a cancelled operation reports `SbmlError::Cancelled`.

A document is a cheap, thread-safe handle as well: passing one to another thread does not copy the
tree, and two threads may read the same document at once. [Known limitations](limitations.md) states
what the library does and does not promise about that.

## If you know libSBML

The two libraries describe the same standard, and the names differ enough to be worth a table.
Everything on the right is covered in this part; the differences are Python's conventions (a property
instead of a getter, a sequence instead of a list object, an exception instead of a return code).

| libSBML (C++/Python) | `biodivine.sbml` |
| --- | --- |
| `readSBML(path) -> SBMLDocument` | `sbml.read(path) -> Document` |
| `readSBMLFromString(text)` | `sbml.reads(text)` |
| `document.writeSBML(path)` / `toSBML()` | `document.write(path)` / `document.to_string()` |
| `document.getModel()` | `document.model` |
| `model.getSpecies()` / `getNumSpecies()` | `model.species` (a sequence: `len(model.species)`) |
| `model.createSpecies()` | `Species.new_empty(document)` + `model.create_species().append(...)` |
| `species.getId()` / `setId(x)` | `species.id` / `species.id = x` |
| `document.checkConsistency()` + error log | `document.validate()` (a report, not a log) |
| `SBase.getNotes()` / `getAnnotation()` | `object.notes` / `object.annotation` (XML elements) |
| `species.getLevel()` | `document.level` |
| `MathML` (`ASTNode`) | `MathNode` (typed, iterable) |
| packages (`FbcModelPlugin`, ...) | modelled in the core types, plus the extension mechanism |

## What you can do now

* Use the Python package, and know which of its differences from Rust are deliberate.
* Catch a failure as an exception, and tell the four that can be raised apart.
* Read and write a report, and interrupt a long call.
* Find the equivalent of a libSBML call you already know.

Where to go next: [the workflows](workflows/index.md) are the same tasks as for Rust, and
[For maintainers](for-maintainers.md) is the chapter for a package of your own, which is the one
thing this part cannot show from Python: a package is written in Rust.
