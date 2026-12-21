"""Book chapter "Working with BMA models": reading a BMA model and writing it back.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_bma

# The chapter's model, in the BMA JSON format: `a` follows `b`, `b` sits one level
# above `a`, both with the levels `0`, `1` and `2`, and `c` is a Boolean copy of `a`.
# Every variable carries a formula — the BMA format has no inputs — and every
# reference in a formula is a declared relationship.
# ANCHOR: model
MODEL = """\
{"Model": {"Name": "demo", "Variables": [
    {"Name": "a", "Id": 1, "RangeFrom": 0, "RangeTo": 2, "Formula": "min(2, var(2))"},
    {"Name": "b", "Id": 2, "RangeFrom": 0, "RangeTo": 2,
     "Formula": "min(2, 1 + var(1))"},
    {"Name": "c", "Id": 3, "RangeFrom": 0, "RangeTo": 1, "Formula": "min(1, var(1))"}],
  "Relationships": [
    {"Id": 1, "FromVariable": 1, "ToVariable": 2, "Type": "Activator"},
    {"Id": 2, "FromVariable": 2, "ToVariable": 1, "Type": "Activator"},
    {"Id": 3, "FromVariable": 1, "ToVariable": 3, "Type": "Activator"}]},
  "Layout": {}}
"""
# ANCHOR_END: model

# ANCHOR: read
model = io_bma.BmaModel.from_json(MODEL)

# The network holds the variables and the relationships. A variable gives its id,
# its name, its level range and its formula as text.
network = model.network
assert network.name == "demo"
assert [variable.name for variable in network.variables] == ["a", "b", "c"]
a = network.find_variable(1)
assert a.range == (0, 2)
assert a.max_level == 2
assert a.formula_string == "min(2, var(2))"

# A relationship gives its endpoints and its type.
relationship = network.relationships[0]
assert relationship.source == 1
assert relationship.target == 2
assert relationship.relationship_type == "Activator"

# The model answers whether it is Boolean and what its highest level is.
assert not model.is_boolean
assert model.max_variable_level == 2
assert len(model) == 3 and "c" in model and list(model) == ["a", "b", "c"]
# ANCHOR_END: read

# ANCHOR: round_trip
# The JSON round trip is exact: reading what was written gives an equal model.
assert io_bma.BmaModel.from_json(model.to_json(pretty=True)) == model

# The XML round trip is not: the XML format stores the layout of a variable inside
# the variable element, so it cannot say "this variable has no layout entry" —
# reading an XML document fabricates a default layout entry for every variable. The
# network part is always equal; the models are not.
again = io_bma.BmaModel.from_xml(model.to_xml())
assert [variable.name for variable in again.network.variables] == [
    variable.name for variable in network.variables
]
assert again != model
# ANCHOR_END: round_trip