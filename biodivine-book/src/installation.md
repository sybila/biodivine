# Installation

Each Biodivine library is a separate Rust crate, so a Rust project adds exactly the libraries it
uses. In Python, all libraries are submodules of one package, `biodivine`.

## Rust

Add the crate of the library you need, for example the XML DOM:

```sh
cargo add biodivine-lib-xml-dom@0.2.0
# For SBML projects:
cargo add biodivine-lib-sbml@0.2.1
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

The examples use the SBML and XML DOM APIs introduced in `biodivine` 0.2.0.

### Building from source

The Python packages are built from the [`biodivine-py`](https://github.com/sybila/biodivine-py)
repository. Check out its `v0.2.0` tag and run these commands with a Rust toolchain and a Python
development environment:

```sh
make venv       # .venv with maturin, pytest and the documentation tools
make develop    # build biodivine-sys, install biodivine (editable)
```

## The logical model formats

The two libraries for logical models — `biodivine-lib-io-logical` and
`biodivine-lib-io-bma` — are newer than the `0.2.0` release, and are not on
crates.io or PyPI yet. Until they are, build them from the workspace that holds
`biodivine-py` next to `biodivine-lib-io-logical` and `biodivine-lib-io-bma`.

In Rust, add a path dependency on the crate. The formats a program converts are
Cargo features of `biodivine-lib-io-logical`, all off by default except `.aeon`,
`.bnet` and BooleanNet; a program that reads a single format can depend on that
format's own crate (`biodivine-lib-io-aeon` and so on) instead:

```toml
[dependencies]
biodivine-lib-io-logical = { path = "../biodivine-lib-io-logical/crates/io-logical",
    features = ["sbml", "maboss"] }
```

In Python, the workspace's `biodivine-py` already binds both libraries. Build it
from source as above — or run `make python-env` in `biodivine-book`, which
builds exactly this workspace — and the same `.venv` provides the format
submodules and the conversion entry point:

```python
import tempfile
from pathlib import Path

from biodivine import convert

with tempfile.TemporaryDirectory() as directory:
    source = Path(directory) / "model.aeon"
    target = Path(directory) / "model.bnet"
    model = "# a chain\na -> b\nb -> c\n$b: a\n$c: !b\n"
    source.write_text(model, encoding="utf-8")
    result = convert(source, target)
    print(result.report)   # what the conversion dropped or rewrote
```

The [Logical models](io-logical/index.md) and [BMA](io-bma/index.md) parts
introduce the two libraries.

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
