"""Book chapter "MaBoSS": the errors that name their offender, and the population models.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical
from biodivine.io_logical import ConversionError, ParseError

# ANCHOR: missing_parameter
# The rates are the dynamics, so a rate the derivation cannot read stops the
# conversion. `$k` has no value in the configuration: the exception names the
# parameter and the node whose rate holds it.
model = io_logical.maboss.read(
    {
        "model.bnd": "node x { rate_up = $k; rate_down = 0; }\n",
        "model.cfg": "",
    }
)
try:
    model.to_logical()
    raise AssertionError("the parameter has no value")
except ConversionError as error:
    codes = [entry.code for entry in error.entries]
    assert codes == ["missing-parameter"]
    message = error.entries[0].message
    assert "$k" in message, "the error names the parameter"
    assert "x" in message, "the error names the node"

# A rate whose sign is not a number in some state is the same story: `$k / $z`
# with `$z = 0` is an infinity, and the exception names it.
model = io_logical.maboss.read(
    {
        "model.bnd": "node x { rate_up = $k / $z; rate_down = 0; }\n",
        "model.cfg": "$k = 1;\n$z = 0;\n",
    }
)
try:
    model.to_logical()
    raise AssertionError("the rate is not decidable")
except ConversionError as error:
    assert [entry.code for entry in error.entries] == ["rate-not-decidable"]
# ANCHOR_END: missing_parameter

# ANCHOR: population_model
# A model of a *population* of cells — a `.bnd` file with `DIVISION { … }` or
# `DEATH { … }` declarations, or a `#CELL(…)` reference — is a different format:
# the reference implementation reads it with a different parser. The reading
# recognizes the markers and refuses them, naming every one.
try:
    io_logical.maboss.read({"model.bnd": "DIVISION { rate_up = 1; rate_down = 0; }\n"})
    raise AssertionError("a population model is refused")
except ParseError as error:
    codes = [diagnostic.code for diagnostic in error.diagnostics]
    assert "population-model" in codes, f"got {codes}"
# ANCHOR_END: population_model

print("the errors name their offender, and the population models are refused")