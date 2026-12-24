# For maintainers

This chapter covers the workspace layout, development setup, checks, and the sources behind the
library coverage documented in the book. It also explains how to add support for an SBML package.

Everything the other chapters teach is about *using* the library. This one assumes you can read the
code, and it does not repeat the API.

## The workspace layout

The workspace repository pins five submodules and contains the book directly. Each submodule can
also be used on its own with dependencies selected by release version or Git revision.

| path | what it is | entry point of its gates |
| --- | --- | --- |
| `biodivine-lib-xml-dom` | the XML DOM library and its PyO3 wrapper crate | `make verify` (runs `scripts/verify.sh`) |
| `biodivine-lib-sbml` | this library and its PyO3 wrapper crate | `make verify` (runs `scripts/verify.sh`) |
| `biodivine-lib-bdd` | the library of binary decision diagrams, without a PyO3 wrapper crate | `make verify` (lint, build, test, docs, WebAssembly, MSRV) |
| `biodivine-py` | the `biodivine-sys` native extension and the `biodivine` package | `make verify` (lint, develop, test, docs, MSRV) |
| `biodivine-sbml-workbench` | the browser application, built with the SBML WebAssembly bindings | `scripts/verify.sh` |
| `biodivine-book` | this book: no Rust of its own beyond the examples | `make verify` (check, test, book) |

Two rules of the workspace shape everything else:

* **A library with Python bindings holds two crates.** The library itself, which is published, and a
  `_sys` crate of thin PyO3 wrappers, which is never published. `biodivine-py` links the `_sys` crates
  of these libraries into one native extension, so that a Rust type has one Python class no matter which
  library's bindings reach it.
* **The dependencies are not path-based.** In a released state every repository points at the others
  by version or by git revision. The book is the one consumer that always uses the checked-out
  submodules, and it does that without editing any of them (see "How the book is checked" below).

[Using the Python package](python-usage.md) describes the binding layers, and
[How the packages fit together](../packages.md) covers the published crates and Python packages.

## Checking out the workspace

Use the recursive clone command in the workspace README. An HTTPS rewrite lets Git fetch the
submodules on machines without a GitHub SSH key. The workspace pins the release sources used by
the examples. A standalone `biodivine-py` checkout resolves the two wrapper crates from pinned
release tags or revisions and patches SBML's XML DOM dependency to the same tag as the XML DOM wrapper.

## Setting up

Four prerequisites are not in a bare Debian image, and each one blocks a different gate:

| prerequisite | command | what fails without it |
| --- | --- | --- |
| a linker and build tools | `sudo apt-get install -y build-essential` | `cargo check` fails with `linker "cc" not found` |
| Python headers | `sudo apt-get install -y python3-dev` | the wrapper crates fail to link with `cannot find -lpython3.11` |
| rustfmt and clippy | `rustup component add rustfmt clippy` | `cargo fmt` and `cargo clippy` are not installed |
| nightly with Miri | `rustup toolchain install nightly --profile minimal --component miri,rust-src` | `biodivine-lib-xml-dom`'s `make verify` fails rather than skipping |

Two more downloads happen on first use and need network access once: the MSRV toolchain that
`biodivine-py`'s `make verify` runs (`cargo +1.95.0`, which rustup fetches), and the `syntactic` SBML
test corpus that the corpus gates of `biodivine-lib-sbml` read. The corpus is an unpacked directory
(`biodivine-lib-sbml/syntactic`) that is not in the repository, and the gates that need it skip with a
reason when it is absent, so a run without it is a run that checked less than a full one.

For the book, the environment is one more step: `make python-env` builds a virtual environment whose
`biodivine` package comes from the checked-out libraries, and it is what `make test` and `make book`
use. It is also the step to re-run after changing a library or its bindings, because the extension it
builds is a compiled artifact: a stale one silently tests the library as it was.

For Workbench, install Node.js 24, `wasm-pack`, and the Rust target `wasm32-unknown-unknown`.
The [Workbench development instructions](https://github.com/sybila/biodivine-sbml-workbench/tree/v0.1.0#building-and-running)
cover building and running the application locally.

## The gates, and what each defends

`biodivine-lib-sbml`'s `scripts/verify.sh` is the repository's one entry point. It prints each gate with its exit code, and reports a gate it cannot run as *skipped* rather than
failed, so read the summary line and not only the exit code. The gates, grouped by what they defend:

| what it defends | gates | what it needs |
| --- | --- | --- |
| form, lint and tests | `cargo fmt --check`, clippy in debug and release, `cargo test` in debug and release | the corpus, because the test suite feature walks it |
| the API reference | `cargo doc` with warnings denied, twice (public items, then private ones too) | nothing |
| the Python surface | `public_surface.py --check`, `gen_wrappers.py --check`, and the wrapper tests, lint, documentation and Python 3.9 stable-ABI compile check | a built `target/doc`, and Python headers |
| the examples | `cargo build --examples` and the runnable example programs | nothing |
| the rule table | `check_rule_ids.py`, `check_emitted_ids.py` | the coverage matrix |
| coverage | `gen_rule_coverage_doc.py --check`, `spec_coverage.py --check`, `spec_ids_audit.py --check` | the specification checkout, passed as `SPEC=...` |
| the corpus | the syntactic test-suite harness, `scripts/corpus.py check` against the recorded baseline | the unpacked corpus |

`biodivine-lib-xml-dom` uses nightly Rust for its Miri runs. `biodivine-py` also runs Ruff, the
Python tests, the Sphinx API reference build, and the minimum Rust version check.

Workspace CI runs Rust formatting, Clippy, and tests for the pinned XML DOM, SBML, BDD,
and Python repositories. Its Workbench job checks the Wasm crate, builds the browser module, runs the
application's unit tests, and checks the production bundle's size. Workbench's own CI also runs
browser and accessibility tests and builds its release site. The workspace book job runs the
examples and tests the Python bindings against the checked-out libraries.

Two properties of these gates are worth internalising, because they explain most of the maintainer
work: **a generated artifact has a generator and a `--check` mode, and nothing regenerates itself**;
and **the gates check structure, not truth**. A wrong sentence in a documentation page passes every
gate in the workspace, which is why the documentation review of a change is a review task rather than
a gate.

## How the book is checked

The book is a plain directory of the workspace repository, and its examples are real programs, so its
gates are about the examples rather than about prose:

* **`make check`** runs `scripts/check_book.py`, which checks the chapter registry (every chapter the
  book promises exists and starts with its title), that every example is a Rust and a Python tab pair
  in the right sync groups, that every include is an anchored region of a real file whose lines fit
  the code column, that every Rust example is registered in `Cargo.toml` as a Cargo example that
  `cargo test` runs, and that every anchor of an example file is used by a chapter. It then runs
  `scripts/sync_diagrams.py --check`, `cargo fmt --check` and `cargo clippy`.
* **`make test`** runs every Rust example through `cargo test` and every Python example through
  `pytest`, so a chapter cannot show code that no longer runs.
* **`make book`** builds the book with Sphinx, warnings denied, and then checks the built HTML:
  every chapter has a page, the language switch is there, the theme is the expected one, and the
  longest rendered code line fits the column.
* **`make python-env`** is the environment step described above.

The book's Rust examples depend on the checked-out crates. Its Cargo manifest patches
SBML's registry XML DOM dependency to the XML DOM submodule. For Python, `make python-env`
patches both wrapper crates and the registry XML DOM crate to those same checkouts. Cargo applies
the registry patch in the consuming workspace. Both graphs use a single XML DOM library, so
handles can pass directly between SBML and the XML DOM. The Python build restores the
standalone lockfile when it exits.

## Where every number comes from

The documentation of this library states numbers, and every one of them is derivable from a file in
the repository rather than remembered:

| number | its source |
| --- | --- |
| how many rules a package states, and which of them the crate reports | `spec-coverage/rules.csv`, regenerated by `scripts/spec_coverage.py` from the specification checkout, rendered by `scripts/gen_rule_coverage_doc.py` |
| what is typed, and why something is not | `docs/design/package-coverage.md`, whose rows a test pins against the crate's own tables |
| which rules the corpus compares | `validated-rules.txt` |
| the public Python surface | `biodivine-lib-sbml-py-sys/BINDINGS.md`, classification counts checked by `public_surface.py` against rustdoc |
| the Python classes and their members | `biodivine-py/biodivine/src/biodivine/sbml/_generated.py`, generated from the built extension |

The rule of the house is that a page which states a number also names the file it came from, and that
the pages which merely *use* a number link to the page that derives it. The book follows the same
rule: [the packages chapter](packages-in-practice.md) links to the coverage page instead of copying
its counts, because a copy would be wrong after the next package batch.

## How to add a package

Adding a package means touching more files than the new module, and each of them has a gate that
notices when it is missed. The checklist below is the one the repository uses, with the gate in the
third column:

| # | file | what changes | what notices a missed edit |
| --- | --- | --- | --- |
| 1 | `src/constants/packages.rs` and `src/constants/namespaces.rs` | the package row, published namespace URLs, and any accepted aliases | the element tables panic on an unknown prefix, and a new public constant makes the bindings manifest stale |
| 2 | `src/constants/element.rs` | the allowed attributes, the attribute types, the required attributes and the allowed children of every element the package adds | the base-table delta test, and the corpus gates |
| 3 | `src/constants/element.rs`, `package_value_rules.rs` | schema rows for attributes and children, plus package value rules | a row whose id the rule table does not describe fails a unit test |
| 4 | `src/validation/rules.rs` | one descriptor per new rule id | `check_rule_ids.py` fails on an id the specification does not define |
| 5 | every source that emits an id | the id must be registered | `check_emitted_ids.py` fails on an unregistered emission |
| 6 | `src/lib.rs` | one `pub mod` with its module documentation | `missing_docs` plus warnings-denied clippy |
| 7 | `src/xml/xml_object/tests.rs` | one name per new wrapper type | the public-surface check, not the list's own count assertion |
| 8 | the wrapper crate | check or update the binding inventory and regenerate wrappers (`make bindings WRITE=1`) | the two `--check` gates |
| 9 | `biodivine-py` | regenerate `_generated.py` from a built extension | `gen_sbml_module.py --check`, which the Python test suite runs |
| 10 | `docs/design/specification.md`, `decisions.md` | the package table and any design note | only structure: both are compiled into rustdoc, so a wrong sentence passes |
| 11 | `docs/design/rule-coverage.md` and `spec-coverage/` | regenerate (`make coverage`) | the coverage `--check` gates |
| 12 | `validated-rules.txt` | one line per rule the corpus should compare | the coverage gate fails on a line that is not a rule id |
| 13 | this book | a section for the package, and its example | only structure: the chapter registry, the anchors and the Sphinx build all pass on a wrong sentence |
| 14 | the crate's tests | a test per new type and rule | nothing specific: the gates run whatever tests exist |

Review the new namespace against its schema rows, then run a fixture through the typed API and
validation. Check the examples and coverage claims against the specification and the crate.

What a package addition buys is worth stating as well, because it is not data preservation: reading,
editing and writing a document of an untyped package already keeps every element, attribute and text
node. A typed module buys two things, and only two: **typed access** to the package's data instead of
walks over XML elements, and **validation** of the package's rules under its own rule ids.

## Why the library looks the way it does

Five decisions explain most of what a reader of the source will meet. They are the answers to the
questions a new maintainer asks first:

* **A value of the object model is a view, not a copy.** An object holds the XML element and nothing
  else, so copying it does not copy the document, two handles to one element see each other's edits,
  and an edit cannot lose the parts of a document the library does not understand. Returning copies
  would make every edit a rebuild and would drop `notes`, `annotation` and unknown package content.
* **Validation returns a report, and the report says what it could not check.** A validator that stops
  at the first problem is easy to write and useless on a real document. The walk therefore collects
  everything, and a subtree whose type check failed is skipped and reported rather than walked with
  accessors that may panic.
* **A rule is a function with an id, a kind and a severity.** That is what makes the rule set *data*:
  it can be listed, looked up and published, and a package can add to it.
* **Levels are modules and versions are deltas.** Level 2 and Level 3 differ locally and globally
  (units, reactions, events), and Level 1 is a different language, so the library reads every level it
  knows into one object model and declines to model a level it does not.
* **A package's view of a core object is a cast, and its rules are injected.** The core library does
  not know the package and the package does not own the document; the two meet at a cast and at
  `validate_with`.

The design pages of the crate (`biodivine-lib-sbml/docs/design/decisions.md` and
`docs/design/specification.md`) are the long form of all five, and they are compiled into the crate's
own documentation.

## Writing a package of your own

A package outside this crate is written against the same machinery, and the crate ships a worked
example: `biodivine-lib-sbml/examples/extension-example.rs`, which the crate's `make examples` runs.
The parts a package needs are four:

* **A namespace.** A package's namespace is its identity, and it has the shape of a standard
  package's (`.../level3/version2/<package>/version1`), because the type check reports content in a
  namespace that is neither standard nor foreign.
* **Elements.** A package's element is a wrapper exactly like a wrapper of the core: a declaration
  with the element name and the namespace, which is what makes the element a value is built from and
  the element the type recognizes the same by construction.
* **A view of a core object**, when the package extends one: `ExtensionOf` names the package and
  converts in both directions, and a cast is what a caller uses to get a view *checked*, so a view
  cannot be read out of a document that does not declare the package.
* **Rules**, when the package constrains a document: a rule is a descriptor plus a check, the check
  must consult the cancellation trigger it is given, and an issue carries the element it was found on.

A package that adds content to a document it is asked to edit also has to *activate* itself, which is
`Sbml::activate_package(namespace)` in Rust and `document.activate_package(prefix, url)` in Python.
That call declares the package's namespace and adds its `required` attribute, which is what makes
the document valid after the edit.

The one thing a package cannot do is be written in Python: the rule machinery is reachable from Python
as data, but injecting a rule set implemented in Python would put the interpreter inside the document
lock. [Known limitations](limitations.md) states that, and the example is the template to copy.

## What you can do now

* Say which repository a change belongs to, and which gate defends it.
* Set up the workspace from a fresh clone, including the four prerequisites and the HTTPS path.
* Add a package by following the checklist, and know the two edits no gate catches.
* Say where a number in the documentation comes from, and why the book links instead of copying.
* Explain the five decisions behind the library's shape, and write a package against them.

Where to go next: the repository `README.md` and `AGENTS.md` files are the working instructions for
each repository, and the crate's `docs/design/` directory is the long form of the architecture. The
[workflows](workflows/index.md) are what a maintainer should be able to do with the library before
changing it.
