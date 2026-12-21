"""Book chapter "Working with BMA models": converting between BMA and the common model.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_bma, io_logical
from biodivine.io_logical import ConversionOptions
from biodivine.io_logical.bma import BmaImportOptions

# The chapter's model (as in the `reading` example).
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

# A model whose variables start at level `1` instead of `0`: the import shifts their
# levels down and reports every shift.
SHIFTED = """\
{"Model": {"Name": "", "Variables": [
    {"Name": "p", "Id": 1, "RangeFrom": 1, "RangeTo": 2, "Formula": "min(2, var(2))"},
    {"Name": "q", "Id": 2, "RangeFrom": 1, "RangeTo": 2, "Formula": "min(2, var(1))"}],
  "Relationships": [
    {"Id": 1, "FromVariable": 1, "ToVariable": 2, "Type": "Activator"},
    {"Id": 2, "FromVariable": 2, "ToVariable": 1, "Type": "Activator"}]},
  "Layout": {}}
"""

# A model whose formula evaluation would enumerate more rows than the limit allows:
# `r` mentions `p` and `q`, five levels each, so its table has 25 rows.
WIDE = """\
{"Model": {"Name": "", "Variables": [
    {"Name": "p", "Id": 1, "RangeFrom": 0, "RangeTo": 4, "Formula": "min(4, var(2))"},
    {"Name": "q", "Id": 2, "RangeFrom": 0, "RangeTo": 4, "Formula": "min(4, var(1))"},
    {"Name": "r", "Id": 3, "RangeFrom": 0, "RangeTo": 4,
     "Formula": "min(4, var(1) + var(2))"}],
  "Relationships": [
    {"Id": 1, "FromVariable": 1, "ToVariable": 3, "Type": "Activator"},
    {"Id": 2, "FromVariable": 2, "ToVariable": 3, "Type": "Activator"}]},
  "Layout": {}}
"""

# ANCHOR: import
# The reading evaluates every formula and reads the result as the terms of an update
# function: one term per level, its condition the combinations that select that
# level. `a` follows `b`: level `2` while `b >= 2`, level `1` while `b >= 1`, and `0`
# otherwise.
conversion = io_logical.bma.to_logical(io_bma.BmaModel.from_json(MODEL))
logical = conversion.value
assert logical.variables == ["a", "b", "c"]
a = logical.find_variable("a")
assert a.max_level == 2
terms = a.update_function.terms
assert len(terms) == 2
assert terms[0].level == 2
assert a.update_function.default_level == 0

# The relationships become regulations.
assert logical.has_regulators("a")
assert len(logical.regulations_of("a")) == 1

# The report holds what the reading dropped or rewrote: the common model has no
# place for the model's name, and it says so for every variable whose range holds
# more than two values — BMA moves one level per step, the common model's function
# may select any level.
codes = [entry.code for entry in conversion.report]
assert "model-name-dropped" in codes
stepped = sorted(
    entry.variable for entry in conversion.report
    if entry.code == "one-level-per-step"
)
assert stepped == ["a", "b"]
# ANCHOR_END: import

# ANCHOR: shift
# A range that does not start at `0` is shifted: the variable keeps its levels,
# shifted down, and the report records every shift.
conversion = io_logical.bma.to_logical(io_bma.BmaModel.from_json(SHIFTED))
assert conversion.value.find_variable("p").max_level == 1
assert any(
    entry.code == "range-shifted" and entry.variable == "p"
    for entry in conversion.report
)
# ANCHOR_END: shift

# ANCHOR: limit
# Reading a formula enumerates the combinations of the levels of the variables it
# mentions. The enumeration has a limit — by default 65,536 rows — and a table above
# it is an error that names the size, not a memory use out of proportion to the
# input. The options raise or lower the limit.
try:
    io_logical.bma.to_logical(
        io_bma.BmaModel.from_json(WIDE), BmaImportOptions().with_table_size_limit(10)
    )
    raise AssertionError("the table is too large")
except io_logical.ConversionError as error:
    entries = list(error.entries)
    assert entries[0].code == "function-table-too-large"
    assert entries[0].variable == "r"
    assert "25 rows" in entries[0].message
# ANCHOR_END: limit

# ANCHOR: export
# The writing turns every variable into one with the range `0..=maximum level` and an
# arithmetic formula that evaluates to its selected level, and every regulation into
# a relationship. The report says what the writing dropped — and that the format
# moves one level per step, for the same variables as above.
written = io_logical.bma.from_logical(logical, ConversionOptions()).value
again = io_bma.BmaModel.from_json(written.to_json())

# The dynamics survive: in every state of the small model, every variable takes the
# level it took in the original model.
original = io_bma.BmaModel.from_json(MODEL)
for a_level in range(3):
    for b_level in range(3):
        for c_level in range(2):
            state = {"a": a_level, "b": b_level, "c": c_level}
            for name in ("a", "b", "c"):
                assert original.evaluate(name, state) == again.evaluate(name, state), (
                    state,
                    name,
                )
# ANCHOR_END: export