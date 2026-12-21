# The BMA model format

BMA is the exchange format of the BMA tool for Boolean and multi-valued networks. A BMA model
exists in two serialisations, JSON and XML, that describe the same model: its variables and their
levels, the *function table* that gives the update of every variable as a list of input patterns
with result levels, the regulatory relationships between variables, initial conditions, a layout
tree and metadata.

This part of the book covers the `biodivine-lib-io-bma` crate, which reads and writes both
serialisations, evaluates a function table in a state, checks a model, and converts between BMA and
the formats of `biodivine-lib-io-logical`. The conversion goes through the common `LogicalModel`,
as the `bma` feature of that library, and the Python API is `biodivine.io_bma`.

The crate is not on crates.io yet; the book builds it from the checked-out repository, next to the
book.

BMA describes the dynamics as a function table rather than as Boolean expressions: the update of a
variable is a list of input patterns with the levels they select, and the encoding moves a
multi-valued variable by one level per step. Both properties shape what a conversion between BMA
and another format can preserve, and the chapters say where they matter.
```{toctree}
:maxdepth: 1
working-with-models
```
