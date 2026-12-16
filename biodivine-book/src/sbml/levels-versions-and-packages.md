# Levels, versions and packages

The first line of the file you opened says `level="2" version="4"`, and the root element binds three
namespaces you did not write. This chapter is about those declarations: what a level, a version and a
package are, how a document declares which ones it uses, which of those declarations the library
resolves a model for, and what it does with the ones it does not.

## The three axes

SBML is not one language but a family, and a document says which member of the family it belongs to
on its root element:

* **Level** is the major revision. Level 1, Level 2 and Level 3 are different languages: Level 1
  names its objects and writes its formulas as text, Level 2 introduced identifiers and MathML
  formulas, and Level 3 rewrote units, reactions and events and moved what not every model needs into
  packages. A document declares its level as `level="1"`, `"2"` or `"3"`.
* **Version** is a revision *within* a level: an attribute that becomes optional, a rule that
  changes, a class that is added. The changes are small and local where a level's are not, and a
  document declares `version="1"`, `"2"`, and so on.
* **Package** is an extension on top of Level 3. Level 3 was designed to be modular: a *core* that is
  a self-sufficient modelling language, and packages layered on the core, each with its own
  specification, its own namespace and its own rules. A document declares the packages it uses next
  to its level and version.

The three are independent axes, and a document declares one point on each: Level 3 Version 2 is a
core language, and a document of Level 3 Version 2 that uses the Layout package is the same core
language with one package switched on. Level 1 and Level 2 have no package mechanism at all, so an
extension of those levels is outside the standard; that is one of the reasons Level 3 was designed
the way it was.

## How a document declares which SBML it is

The root element has three required attributes: `xmlns`, `level` and `version`. The namespace encodes
the level and the version, so the two numbers and the URL have to agree:

| attribute | what it says | for a Level 3 Version 2 core document |
| --- | --- | --- |
| `level` | the major revision of the language | `3` |
| `version` | the revision within that level | `2` |
| `xmlns` | the namespace of the core language | `http://www.sbml.org/sbml/level3/version2/core` |

The specification draws the two elements this is about: the document element, with the three
attributes it fixes, and the model it contains.

<!-- diagram: uml-sbml-container.svg -->
<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<!--
  Redrawn from the SBML Level 3 Version 2 Core specification's `figs/sbml-uml.tex` (the TikZ source
  that `components.tex` inputs): the same two boxes, the same attributes and the same composition
  from `SBML` to `Model`. The specification draws this figure with TikZ rather than shipping an SVG,
  so this file is a redraw, not a copy of a specification file. See `docs-images/README.md`.
-->
<svg xmlns="http://www.w3.org/2000/svg" version="1.1" viewBox="0 0 900 300" width="900pt" height="300pt">
  <defs>
    <marker id="open-triangle" viewBox="0 0 12 12" refX="11" refY="6" markerWidth="11" markerHeight="11" orient="auto">
      <path d="M 1 1 L 11 6 L 1 11 z" fill="#ffffff" stroke="#000000" stroke-width="1.1"/>
    </marker>
    <marker id="diamond" viewBox="0 0 12 12" refX="6" refY="6" markerWidth="13" markerHeight="13" orient="auto">
      <path d="M 6 0 L 12 6 L 6 12 L 0 6 z" fill="#ffffff" stroke="#000000" stroke-width="1.1"/>
    </marker>
  </defs>

  <style>
    .box { fill: #ffffff; stroke: #000000; stroke-width: 1.4; }
    .classname { font-family: "DejaVu Sans", Helvetica, Arial, sans-serif; font-size: 16px; font-style: italic; text-anchor: middle; }
    .attr { font-family: "DejaVu Sans Mono", monospace; font-size: 10px; }
    .label { font-family: "DejaVu Sans", Helvetica, Arial, sans-serif; font-size: 13px; }
  </style>

  <!-- SBase: the root of the object model -->
  <rect class="box" x="340" y="14" width="170" height="42"/>
  <text class="classname" x="425" y="41">SBase</text>

  <!-- the two children of SBase in this figure: the document element itself, and Model -->
  <path d="M 425 56 L 425 76 L 245 76 L 245 98" fill="none" stroke="#000000" stroke-width="1.4" marker-end="url(#open-triangle)"/>
  <path d="M 425 56 L 425 76 L 725 76 L 725 98" fill="none" stroke="#000000" stroke-width="1.4" marker-end="url(#open-triangle)"/>

  <!-- SBML: the document element, with the attributes the specification fixes -->
  <rect class="box" x="10" y="98" width="470" height="152"/>
  <path d="M 10 128 L 480 128" stroke="#000000" stroke-width="1.4"/>
  <text class="classname" x="245" y="121">SBML</text>
  <text class="attr" x="24" y="152">xmlns: string { use = "required" fixed =</text>
  <text class="attr" x="36" y="168">"http://www.sbml.org/sbml/level3/version2/core" }</text>
  <text class="attr" x="24" y="192">level: positiveInteger { use = "required" fixed = "3" }</text>
  <text class="attr" x="24" y="214">version: positiveInteger { use = "required" fixed = "2" }</text>
  <text class="attr" x="24" y="238">{ Additional attributes permitted. }</text>

  <!-- Model -->
  <rect class="box" x="650" y="98" width="150" height="46"/>
  <text class="classname" x="725" y="126">Model</text>

  <!-- the composition from the document element to its model -->
  <path d="M 480 174 L 570 174 L 570 121 L 640 121" fill="none" stroke="#000000" stroke-width="1.4" marker-start="url(#diamond)"/>
  <text class="label" x="492" y="166">model</text>
  <text class="label" x="546" y="152">0..1</text>
</svg>
<!-- /diagram -->

The figure is the specification's, used with the permission of the SBML Editors;
`biodivine-lib-sbml/docs-images/README.md` states that this one is a redraw of a figure the
specification draws with TikZ, and where the rest come from.

A package is declared the same way, with one namespace declaration per package and one attribute per
package that says whether the package is *required*:

```xml
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      comp:required="true" layout:required="false">
```

Two things about that declaration are easy to get wrong:

* **The namespace is the declaration.** Content in a package's namespace belongs to the package; the
  same element name in the core namespace does not. A package's namespace has the same shape as the
  core's, with the package's name in place of `core`, which is what makes the two distinguishable at
  a glance.
* **`required` is a property of the package, not of the document.** It says whether the package may
  change the *mathematical interpretation* of the model, and it is fixed by the package's own
  specification: `comp:required` is always `true` because Hierarchical Model Composition can replace
  a component, and `layout:required` is always `false` because a diagram cannot change what a model
  computes. It is written out whether or not the document uses any of the package's constructs. A
  reader can therefore tell from the root element alone whether a program that ignores the package
  can be trusted with the model.

Package prefixes are chosen by the document. For example, an FBC declaration can use `flux`
in place of `fbc`. The library also recognizes libSBML's Level 3 Version 2 package URL aliases
and uses the declared URL when writing package content.

## Which documents resolve a model

The library models Level 3 (every version) and Level 2 (every version, including the first), and it
reads every other document without modelling it. Two examples are enough to see both sides:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/levels.rs
:language: rust
:start-after: ANCHOR: documents
:end-before: ANCHOR_END: documents
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/levels.py
:language: python
:start-after: ANCHOR: documents
:end-before: ANCHOR_END: documents
:dedent:
```
:::
::::

A document of a level the library models resolves a model, and the typed accessors behave the same
way for all of them: the library reads every level it knows into *one* object model, so a Level 2
compartment is a `Compartment` with the accessors of its revision, and code written against Level 3
reads a Level 2 model without a special case.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/levels.rs
:language: rust
:start-after: ANCHOR: resolve
:end-before: ANCHOR_END: resolve
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/levels.py
:language: python
:start-after: ANCHOR: resolve
:end-before: ANCHOR_END: resolve
:dedent:
```
:::
::::

The Level 2 examples also check for the informational `partially-checked-level` lint. Typed
access is available for those models, and the validator checks the Level 2 rules listed in the
[rule coverage reference](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/rule_coverage/index.html).

The exact contract is:

| level | versions | a model resolves? |
| --- | --- | --- |
| Level 3 | 1, 2 | yes, every version the library knows |
| Level 2 | 1, 2, 3, 4, 5 | yes, every version of the level |
| Level 1 | any | no: the document is readable, the model is not modelled |
| anything else | any | no |

Level 2 Version 1 is worth one sentence of its own, because it is the version a reader is most likely
to get wrong by hand: its namespace is `http://www.sbml.org/sbml/level2`, with *no* version in it
(the versioned namespaces start at Level 2 Version 2), and its objects are named rather than
identified, so a compartment of that version has a `name` and no `id`.

## A document that does not resolve

Reading such a document *succeeds*, and that is deliberate: the XML tree is there, the container
reports the level and version it declares, and an editor can still work with the document, including
the parts the library does not model. What the library reports is that it did not model the model:

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/levels.rs
:language: rust
:start-after: ANCHOR: unmodelled
:end-before: ANCHOR_END: unmodelled
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/levels.py
:language: python
:start-after: ANCHOR: unmodelled
:end-before: ANCHOR_END: unmodelled
:dedent:
```
:::
::::

The lint is called `unmodelled-level`. It is a *library lint* rather than a rule of the
specification, and it is an `Info`: the document is not wrong, it is just not a document this library
models. A program that needs a model should therefore treat the *absence* of a model as the failure
and the lint as the explanation, rather than looking for an exception:

```python
issues = document.validate()
if document.model is None:
    raise ValueError("this document has no model this library can model")
```

[Validating a document](validation.md) is the chapter about the report that lint appears in, and
[Known limitations](limitations.md) states the same contract from the other side, as something to
know before you depend on the library.

## Which packages this library types

These packages have typed objects in this library, which means that their elements and attributes
are reached through accessors rather than through the raw XML:

| package | what it adds to a model |
| --- | --- |
| [FBC](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-fbc) | flux bounds on reactions, objectives, and gene products with their associations |
| [qual](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-qual) | qualitative models: qualitative species, transitions, and the logical formula of each |
| [comp](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-comp) | hierarchical composition: submodels, model definitions, ports, replacements and deletions |
| [multi](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-multi) | multi-state and multicompartment species: species types, features and bonds |
| [layout](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-layout) | diagrams: layouts, glyphs, and the curves between them |
| [groups](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-groups) | groups of components, with the members that belong to them |
| [req](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-req) | declarations that another package changes the mathematics of an object, and whether the object is usable without it |
| [distrib](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-distrib) | uncertainty on values, and the statistics that describe a distribution |
| [arrays](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-arrays) | dimensions and index formulas, which make an object an array of values |
| [dyn](https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html#package-dyn) | references that an event applies to, and the spatial components of a compartment |

The authoritative statement of what is typed, how much of each package's conformance rules the
library reports and why anything is missing is one page of the crate's documentation, *SBML package
coverage*: it is `biodivine-lib-sbml/docs/design/package-coverage.md` in a checkout of the crate, and
it is published with the crate's documentation at
`https://docs.rs/biodivine-lib-sbml/0.2.1/biodivine_lib_sbml/documentation/package_coverage/index.html`.
Each package has a section of its own there, which the names in the
table above link to: the page names a section `#package-<name>` after the package. That page, not
this chapter, is where the numbers live.

The packages the library deliberately does not type are these, and a document that declares one of
them is still read, edited and written correctly:

* **render** is the instruction set of a renderer: the shapes and colours of a diagram.
* **spatial** is a geometry payload for spatial simulators, with its own geometry representations.
* **FBC Version 3** states four classes in prose and has no schema in the specification checkout, so
  the crate types FBC Version 2 and knows the Version 3 namespace without typing its classes.

What a document of an untyped package gets from the library is one library lint, `unmodelled-package`:
a document that declares a package the library does not type is reported once, with the package named,
so that "no issues" never means "checked" for content the library did not read. Its content is not
lost: it stays in the XML tree, reachable through the XML element of the object it belongs to.

## What you can do now

* Read the three axes off a root element, and say whether the numbers and the namespace agree.
* Say what a package declaration is, and what `required` tells you about the package.
* Tell whether a document resolves a model before you write code that needs one.
* Find the authoritative statement of what of a package is typed and checked.

Where to go next: [Validating a document](validation.md) is the chapter about the report the lint of
this chapter appears in, and [For maintainers](for-maintainers.md) is the chapter
that says what adding a package to this library costs, and how a package of your own is written.

The description of the levels, the versions and the package mechanism of this chapter is adapted
from the SBML specification, including its example of a package declaration; see [Where this text
comes from](index.md#where-this-text-comes-from).
