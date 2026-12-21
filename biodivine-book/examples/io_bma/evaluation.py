"""Book chapter "Working with BMA models": evaluating a model's function table.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_bma

# The chapter's model (as in the `reading` example): `a` follows `b`, `b` sits one
# level above `a`, both with the levels `0`, `1` and `2`, and `c` is a Boolean copy
# of `a` whose range is smaller than `a`'s — the normalization below.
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

model = io_bma.BmaModel.from_json(MODEL)

# ANCHOR: evaluate
# The update of a variable is its formula evaluated in a state: a valuation maps
# variable names or ids to levels, and the result is the level the variable takes
# next.
assert model.evaluate("a", {"b": 2}) == 2  # a follows b
assert model.evaluate("b", {"a": 0}) == 1  # b follows a
assert model.evaluate("b", {"a": 2}) == 2
assert model.evaluate(1, {"b": 1}) == 1  # by variable id, too

# A valuation that lacks a value the formula needs raises, and the exception carries
# the kind of the failure.
try:
    model.evaluate("a", {})
    raise AssertionError("the valuation lacks b")
except io_bma.EvaluationError as error:
    assert error.kind == "missing-input"
# ANCHOR_END: evaluate

# ANCHOR: normalize
# The levels are normalized before the formula sees them: a level of one variable is
# mapped from its range into the range of the evaluated variable, and the result is
# rounded and truncated into that range. `c` has the levels `0` and `1` and reads `a`,
# which has the levels `0`, `1` and `2`: `a` at level `2` is `1` for `c`, and `a` at
# level `1` is halfway — `0.5` — which BMA's rounding sends to `1`.
assert model.evaluate("c", {"a": 2}) == 1
assert model.evaluate("c", {"a": 1}) == 1  # 0.5 rounds away from zero
assert model.evaluate("c", {"a": 0}) == 0
# ANCHOR_END: normalize

# ANCHOR: table
# The whole function table of a variable is every combination of the levels of its
# declared regulators, with the level each combination selects. `a` reads only `b`,
# so its table has one row per level of `b`.
table = [(level, model.evaluate("a", {"b": level})) for level in range(3)]
assert table == [(0, 0), (1, 1), (2, 2)]
# ANCHOR_END: table