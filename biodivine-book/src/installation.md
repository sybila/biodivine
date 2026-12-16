# Installation

Each Biodivine library is a separate Rust crate, so a Rust project adds exactly the libraries it
uses. In Python, all libraries are submodules of one package, `biodivine`.

## Rust

Add the crate of the library you need, for example the XML DOM:

```sh
cargo add biodivine-lib-xml-dom@0.2.0
# For SBML projects:
cargo add biodivine-lib-sbml@0.3.0
```

The crates have no Python code in them and no dependency on a Python interpreter.

## Python

```sh
pip install "biodivine>=0.2.0"
```

This also installs `biodivine-sys`, the native extension that contains the Rust code of every
library. The libraries are then importable as submodules:

```python
import biodivine.xml_dom as xml

document = xml.Document.parse("<root/>")
```

The examples use the SBML and XML DOM APIs introduced in `biodivine` 0.2.0. That Python release
bundles SBML 0.2.1. The workspace builds the book against SBML 0.3.0 in both languages.

### Building from source

The Python packages are built from the [`biodivine-py`](https://github.com/sybila/biodivine-py)
repository. Use the checkout from the workspace for the library versions used by the book, or
check out the `v0.2.0` tag to rebuild the Python release. Run these commands with a Rust
toolchain and a Python development environment:

```sh
make venv       # .venv with maturin, pytest and the documentation tools
make develop    # build biodivine-sys, install biodivine (editable)
```

## Running the examples of this book

The workspace contains a Rust program and a Python script of the same name for each example
under `biodivine-book/examples/<library>/`. Run these commands from `biodivine-book`:

```sh
cargo run --example xml_dom_getting_started            # one Rust example
cargo test                                             # every Rust example
make python-env                                        # .venv with biodivine
.venv/bin/python examples/xml_dom/getting_started.py   # one Python example
make test                                              # every example
```

`make python-env` builds the Python packages from the `biodivine-py` checkout next to the book, so
the examples run against the same source as the Rust ones.

Next: [How the packages fit together](packages.md).
