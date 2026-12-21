# Biodivine workspace

Biodivine is a family of libraries for systems biology, written in Rust and available in Python.
Each library is its own repository; this repository brings them together as git submodules, along
with the documentation that covers all of them.

> This repository is currently a work in progress, aiming to unify and improve our existing
> codebase. A lot of the writing has been heavily assisted by LLMs, but all major features and
> algorithms are designed and reviewed by human authors. If you find a discrepancy anywhere,
> feel free to reach out to us.

Read the [published Biodivine book](https://biodivine.fi.muni.cz/book/latest/) for tutorials and
runnable Rust and Python examples.

| path | what it is |
| --- | --- |
| [`biodivine-lib-xml-dom`](https://github.com/sybila/biodivine-lib-xml-dom) | an XML DOM library: the `biodivine-lib-xml-dom` crate, plus its thin PyO3 wrapper crate |
| [`biodivine-lib-sbml`](https://github.com/sybila/biodivine-lib-sbml) | an SBML library built on the XML DOM: the `biodivine-lib-sbml` crate, plus its thin PyO3 wrapper crate |
| [`biodivine-lib-io-logical`](https://github.com/sybila/biodivine-lib-io-logical) | reading, writing and conversion between Boolean and multi-valued model formats (`.aeon`, `.bnet`, BooleanNet, TabularQual, GINsim, MaBoSS, SBML-qual), through a common intermediate model: a Cargo workspace of one crate per format, plus its PyO3 wrapper crate |
| [`biodivine-lib-io-bma`](https://github.com/sybila/biodivine-lib-io-bma) | the BMA model format (JSON and XML): the `biodivine-lib-io-bma` crate, plus its thin PyO3 wrapper crate |
| [`biodivine-py`](https://github.com/sybila/biodivine-py) | the Python bindings of every library: the `biodivine-sys` native extension and the `biodivine` package |
| [`biodivine-book`](biodivine-book) | the Biodivine book: tutorials for every library, with runnable examples in Rust and Python |

## How the repositories fit together

Every library repository contains two crates: the library itself, published on crates.io, and a
`_sys` crate of thin PyO3 wrappers, which is never published. `biodivine-py` links the `_sys` crates
of all libraries into one native Python extension (`biodivine-sys`), so that a Rust type has one
Python class no matter which library's bindings use it, and builds the documented `biodivine`
package on top of it, with one submodule per library. The book's chapter
[How the packages fit together](biodivine-book/src/packages.md) explains the layers in detail.

Repositories normally depend on each other through versions or git revisions. When a change spans
several repositories, the dependencies can temporarily point at the submodules through `path`
dependencies. The book always uses the checked-out submodules, so it documents and tests exactly the
code in this workspace as committed.

## Getting started

The clone command uses SSH. Without an SSH key the submodule fetch fails after the root clone and
leaves a half-populated checkout, so use the HTTPS form with a one-command rewrite instead:

```sh
git clone --recurse-submodules git@github.com:sybila/biodivine.git      # with an SSH key
git -c url."https://github.com/".insteadOf="git@github.com:" \
    clone --recurse-submodules https://github.com/sybila/biodivine.git  # without one
cd biodivine/biodivine-book
make python-env    # builds the Python packages from ../biodivine-py into .venv
make verify        # runs every example of the book and builds it
```

### Prerequisites

A Rust toolchain with the `rustfmt` and `clippy` components, a C linker and headers
(`build-essential` on Debian), and CPython 3.9 or newer with its development headers
(`python3-dev`), because the `_sys` crates link against libpython when their tests run. Two more
tools are needed by one gate each: nightly with the `miri` component for the
`biodivine-lib-xml-dom` gate, and the MSRV toolchain (`cargo +1.95.0`) for `biodivine-py`, which
rustup downloads on first use. `rustup component add rustfmt clippy` and
`rustup toolchain install nightly --profile minimal --component miri,rust-src` are the two
commands that install the first and the third of these.

Each repository has its own `README.md` and `Makefile` with its development workflow, and its own
`AGENTS.md` with the conventions an automated collaborator follows. The book's chapter
[For maintainers](biodivine-book/src/sbml/for-maintainers.md) is the maintainer's half of the
documentation: what a fresh clone sees today, which gate defends what, how to add an SBML package,
and where every number in the documentation comes from.

The [book release instructions](biodivine-book/README.md#publishing-the-book) explain how to
publish a snapshot of the workspace.
