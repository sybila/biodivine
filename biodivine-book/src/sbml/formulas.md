# Formulas

A kinetic law in a model file is not a string. It is a small tree of MathML tags, and the first time
you read one it is not obvious which tag is the operator and which are its arguments. This chapter is
about that tree: how a formula is written, how to read one the library gives you, how to build one
you want to add, and which operators and constants the format allows.

## How a formula is written

SBML permits a *subset* of MathML and the library models exactly that subset. A `<math>` element holds
one expression, and the expression is one of a handful of shapes:

| shape | element | what it is |
| --- | --- | --- |
| a number | `cn` | a numeric literal, with an optional `type` (`real` by default, or `integer`, `rational`, `e-notation`) |
| a symbol | `ci` | a reference to an object of the model by its identifier, such as a species or a parameter |
| a symbol of SBML | `csymbol` | a quantity of the language itself: the time, the Avogadro constant, a rate of change, an event delay |
| an application | `apply` | an operator and its arguments: the operator element first, then one element per argument |
| a definition of a variable | `bvar` | the bound variable of a `lambda` |
| a function | `lambda` | a formula with named arguments, used by a `functionDefinition` |
| a case distinction | `piecewise` | `piece` and `otherwise` children, which is how a discontinuous formula is written |

The one thing to remember is the shape of an application: in `<apply><times/><ci>k</ci><ci>S</ci></apply>`
the first child is the operator and the rest are the arguments, so the operator is not a property of
the node in the file, it is the first child. The library turns that into a typed node whose *kind*
says what it is, which is what makes a formula navigable rather than parseable.

## Reading a formula

The typed accessor of a formula site gives you the `<math>` element as a node, and from there the
tree is walked by kind. The example below reads a formula it built in the same file; the argument
count of an application includes the operator, which is why an application of two arguments has
three children.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/mathml.rs
:language: rust
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/mathml.py
:language: python
:start-after: ANCHOR: read
:end-before: ANCHOR_END: read
:dedent:
```
:::
::::

A node that the subset does not describe is not lost. It stays in the document, it is reachable
through the XML element of the node it belongs to, and it survives a write; what it does not have is
a typed kind, and [Validating a document](validation.md) is the chapter about the rule that reports
it.

## Building a formula

Building is the same tree from the other end: the leaves are built from the document they will belong
to, and the operators are a closed set, so an operator that the subset does not contain cannot be
built by accident.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/mathml.rs
:language: rust
:start-after: ANCHOR: build
:end-before: ANCHOR_END: build
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/mathml.py
:language: python
:start-after: ANCHOR: build
:end-before: ANCHOR_END: build
:dedent:
```
:::
::::

Infix text such as `k * S` can be parsed into MathML and printed back to text. In Rust, use
[`math::infix::parse` and `print`](https://docs.rs/biodivine-lib-sbml/0.3.0/biodivine_lib_sbml/math/infix/).
The Python bindings built from this workspace expose `sbml.parse_infix` and `sbml.print_infix`.
Check the printer's `is_losslessly_editable` result before using its output for round-trip editing.

## Attaching it to the model

A formula hangs on a `<math>` child of a kinetic law, a rule, a constraint, an event assignment, a
delay or a trigger. The accessor of the site creates the element when it is missing, and setting the
expression replaces what it holds, which is how a rate law is changed without rebuilding the
reaction around it.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/mathml.rs
:language: rust
:start-after: ANCHOR: attach
:end-before: ANCHOR_END: attach
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/mathml.py
:language: python
:start-after: ANCHOR: attach
:end-before: ANCHOR_END: attach
:dedent:
```
:::
::::

## The vocabulary of a formula

The subset has 52 operators, 6 constants and 4 symbols of SBML's own. All three sets are closed: a
name that is not in them is not a formula of SBML, and the library reports it as a violation of the
specification rather than ignoring it. The tables below are the complete sets, grouped the way the
specification groups them.

Relational operators, all of which accept any number of arguments and compare them in a chain:

| element | meaning |
| --- | --- |
| `eq` | equal |
| `neq` | not equal |
| `gt` | greater than |
| `lt` | less than |
| `geq` | greater than or equal |
| `leq` | less than or equal |

Arithmetic operators:

| element | meaning |
| --- | --- |
| `plus` | sum of any number of arguments |
| `minus` | negation (one argument) or difference (two) |
| `times` | product of any number of arguments |
| `divide` | quotient of two arguments |
| `power` | first argument raised to the second |
| `root` | root of the second argument, with the degree as an optional `degree` child |
| `abs` | absolute value |
| `exp` | e raised to the argument |
| `ln` | natural logarithm |
| `log` | logarithm, with the base as an optional `logbase` child |
| `floor` | largest integer not greater than the argument |
| `ceiling` | smallest integer not less than the argument |
| `factorial` | factorial |
| `quotient` | integer quotient of two arguments |
| `rem` | remainder of the division of two arguments |
| `max` | largest of the arguments |
| `min` | smallest of the arguments |

Logical operators:

| element | meaning |
| --- | --- |
| `and` | conjunction of any number of arguments |
| `or` | disjunction of any number of arguments |
| `xor` | exclusive or, chained over its arguments |
| `not` | negation of one argument |
| `implies` | implication of two arguments |

Trigonometric and hyperbolic operators, each of one argument:

| element | meaning | element | meaning |
| --- | --- | --- | --- |
| `sin` | sine | `arcsin` | inverse sine |
| `cos` | cosine | `arccos` | inverse cosine |
| `tan` | tangent | `arctan` | inverse tangent |
| `sec` | secant | `arcsec` | inverse secant |
| `csc` | cosecant | `arccsc` | inverse cosecant |
| `cot` | cotangent | `arccot` | inverse cotangent |
| `sinh` | hyperbolic sine | `arcsinh` | inverse hyperbolic sine |
| `cosh` | hyperbolic cosine | `arccosh` | inverse hyperbolic cosine |
| `tanh` | hyperbolic tangent | `arctanh` | inverse hyperbolic tangent |
| `sech` | hyperbolic secant | `arcsech` | inverse hyperbolic secant |
| `csch` | hyperbolic cosecant | `arccsch` | inverse hyperbolic cosecant |
| `coth` | hyperbolic cotangent | `arccoth` | inverse hyperbolic cotangent |

The constants, each an element with no content and no arguments, are six. `true` and `false` are the
two Boolean ones. `notanumber` is the result of an undefined operation, `pi` is the ratio of a
circle's circumference to its diameter, `infinity` is the limit that is larger than any number, and
`exponentiale` is the base of the natural logarithm.

The four symbols of SBML are written as the content of a `csymbol` whose `definitionURL` names them,
because they are quantities of the language rather than of the model:

| symbol | `definitionURL` | what it denotes |
| --- | --- | --- |
| `time` | `http://www.sbml.org/sbml/symbols/time` | the current time of the simulation |
| `delay` | `http://www.sbml.org/sbml/symbols/delay` | the delay of an event |
| `avogadro` | `http://www.sbml.org/sbml/symbols/avogadro` | the Avogadro constant |
| `rateOf` | `http://www.sbml.org/sbml/symbols/rateOf` | the rate of change of a species |

### How many arguments an operator takes

The specification states an argument count for every operator of the subset, and the library checks
it. One argument: the trigonometric and hyperbolic operators above, and `abs`, `exp`, `ln`, `floor`,
`ceiling`, `factorial` and `not`. Two: `divide`, `power`, `quotient`, `rem` and `implies`. One or two:
`minus` and `root`. Any number, including none: the relational operators, `plus`, `times`, `max`,
`min`, `and`, `or` and `xor`.

A `log` application takes one argument and can include a `logbase` qualifier. The validator
counts the argument independently of the qualifier. This example checks a base-two logarithm.

::::{tab-set}
:::{tab-item} Rust
:sync: rust
```{literalinclude} ../../examples/sbml/mathml.rs
:language: rust
:start-after: ANCHOR: logarithm
:end-before: ANCHOR_END: logarithm
:dedent:
```
:::
:::{tab-item} Python
:sync: python
```{literalinclude} ../../examples/sbml/mathml.py
:language: python
:start-after: ANCHOR: logarithm
:end-before: ANCHOR_END: logarithm
:dedent:
```
:::
::::

## What you can do now

* Read a `<math>` element as a tree, and say which child is the operator.
* Build a formula of your own and attach it to a kinetic law, a rule or an event.
* Look up any operator, constant or symbol the subset allows, and know how many arguments it takes.

Where to go next: [Levels, versions and packages](levels-versions-and-packages.md) is the chapter
about the levels, versions and packages of a document, and the workflows of chapter 8 use formulas
where a model needs them.

The description of the MathML subset, and the tables above, are adapted from the SBML specification;
see [Where this text comes from](index.md#where-this-text-comes-from).
