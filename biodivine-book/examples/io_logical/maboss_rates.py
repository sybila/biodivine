"""Book chapter "MaBoSS": reading, writing and converting a small rate-driven model.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical

# The fixture: a `.bnd` network and its `.cfg` configuration, read from the book root.
NETWORK = "examples/io_logical/fixtures/maboss_two_nodes.bnd"
CONFIG = "examples/io_logical/fixtures/maboss_two_nodes.cfg"


def fixture_parts():
    """The model as `(file name, text)` pairs, read from the fixture files."""
    with open(NETWORK, encoding="utf-8") as network, open(CONFIG, encoding="utf-8") as config:
        return {
            "maboss_two_nodes.bnd": network.read(),
            "maboss_two_nodes.cfg": config.read(),
        }


# ANCHOR: read
# A MaBoSS model is a `.bnd` file — the network, with every node's attributes —
# beside any number of `.cfg` files. `read` takes the parts as `(file name, text)`
# pairs; the name decides which a part is. `str` of a model is the `.bnd` text.
model = io_logical.maboss.read(fixture_parts())
text = str(model)
assert "node x {" in text
assert "logic = 0;" in text
# The node names, in the order the file holds them.
assert list(model) == ["x", "y"]
assert model.variables == ["x", "y"]
# ANCHOR_END: read

# ANCHOR: convert
# **The rates define the dynamics, not the attribute `logic`.** The conversion
# derives the function of every node from its rates with the parameter values of
# the configuration — for `x`, `!x`, because `$k = 1` — and reports what the
# common model has no place for: the loss of the rates (one entry per node), the
# `logic` attribute of `x`, which disagrees with the derived function and loses,
# and the content of the configuration.
conversion = model.to_logical()
codes = [entry.code for entry in conversion.report]
assert codes.count("rates-dropped") == 2, "one entry per node with rates"
assert codes.count("logic-disagrees") == 1, "only `x` disagrees; the rates win"
assert "config-content-dropped" in codes

common = conversion.value
x = common.find_variable("x")
# The derived `!x` selects level 1 exactly when `x` is 0; the default is 0.
assert x.update_function.default_level == 0
# ANCHOR_END: convert

# ANCHOR: write
# `write_parts` gives the parts back under the names they were read with, and
# reading them again gives an equal model: only whitespace and the spelling of
# equivalent operators are lost.
parts = model.write_parts()
assert list(parts) == ["maboss_two_nodes.bnd", "maboss_two_nodes.cfg"]
assert io_logical.maboss.read(parts) == model
# ANCHOR_END: write

print("the rate-driven model reads, writes and converts")