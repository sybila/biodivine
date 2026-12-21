"""Book chapter "Introduction": the multi-valued-to-Boolean encoding, as every Boolean
format needs it.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_bma, io_logical
from biodivine.io_logical import ConversionOptions

# ANCHOR: model
# A multi-valued model in the BMA format: `a` is constant at level `1` (a BMA model
# has no inputs: every variable carries a formula), and `x` has the levels `0`, `1`
# and `2` and follows `a`.
MULTIVALUED = """\
{"Model": {"Name": "chain", "Variables": [
    {"Name": "a", "Id": 1, "RangeFrom": 0, "RangeTo": 1, "Formula": "1"},
    {"Name": "x", "Id": 2, "RangeFrom": 0, "RangeTo": 2, "Formula": "var(1)"}],
  "Relationships": []}, "Layout": {}}
"""
# ANCHOR_END: model

# ANCHOR: refuse
logical = io_logical.bma.to_logical(io_bma.BmaModel.from_json(MULTIVALUED)).value

# A Boolean format cannot hold a level above `1`. By default a conversion refuses to
# change the dynamics of the model, and that is the error it gives: the conversion
# fails with the code `multi-level-variable`, naming the variable.
try:
    io_logical.booleannet.from_logical(logical)
    raise AssertionError("a multi-valued model is refused")
except io_logical.ConversionError as error:
    entries = list(error.entries)
    assert entries[0].code == "multi-level-variable"
    assert entries[0].variable == "x"
# ANCHOR_END: refuse

# ANCHOR: encode
# The Boolean encoding replaces every variable `x` with maximum level `m` by the
# Boolean variables `x_b1` to `x_bm`, one per level, and the value of `x` in a state
# is its highest active bit. It is available on its own, before writing:
# `boolean_encoding` returns the Boolean model, and converting *it* needs no option.
encoded = logical.boolean_encoding()
assert encoded.variables == ["a", "x_b1", "x_b2"]
written = io_logical.booleannet.from_logical(encoded)
print(written.value)

# The conversion options can ask for the change of dynamics directly, which applies
# the same encoding and reports it, per encoded variable.
conversion = io_logical.booleannet.from_logical(
    logical, ConversionOptions().with_dynamics("allow")
)
assert str(conversion.value) == str(written.value)
assert any(entry.code == "boolean-encoding" for entry in conversion.report)
# ANCHOR_END: encode

# ANCHOR: one-level
# The encoding moves one level at a time: with `t_k` the condition under which the
# update function selects a level of at least `k`, bit `k` updates to
# `(t_k & x_b(k-1)) | x_b(k+1)`, leaving out the bits that do not exist. Here `t_1`
# and `t_2` are both `a`, so `x_b1` follows `a | x_b2` and `x_b2` follows `a & x_b1`:
# from level `0` to level `2` takes two steps, never one. (The written conditions
# carry the guard `and True`: each term's condition is conjoined with the negation of
# the earlier terms', so that the first matching term wins; for the first term that
# guard is always true, and it changes no meaning.)
text = str(written.value)
assert "x_b1* = a and True or x_b2" in text
assert "x_b2* = a and True and x_b1" in text
# ANCHOR_END: one-level