"""Book chapter BooleanNet: how inputs, ranks and random starts travel through the
common model.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical
from biodivine.io_logical.errors import ParseError

# ANCHOR: model
MODEL = """\
# An input, its follower, a rank and a random start.
1: a* = a
b* = a
b = Random
"""
# ANCHOR_END: model

# ANCHOR: report
# The common model holds no rank and no randomness: reading reports what it cannot
# keep. The initial levels do travel — a `True` or `False` start becomes the variable's
# initial level.
model = io_logical.booleannet.parse(MODEL)
assert model.initial_values == {"b": "Random"}

logical = model.to_logical()
codes = [entry.code for entry in logical.report]
assert codes == ["rank-dropped", "initial-value-random-dropped", "comments-dropped"]
# ANCHOR_END: report

# ANCHOR: identity
# The identity `a* = a` reads back as an update function that leaves `a` unchanged; the
# explicit call turns such functions into inputs, which is how the format's encoding of
# an input meets the common model's.
value = logical.value
assert not value.is_input("a")
value.turn_identities_into_inputs()
assert value.is_input("a")
# ANCHOR_END: identity

# ANCHOR: back
# Writing back, the input is the identity again — every variable gets a rule, and an
# input that nothing references is never dropped — while the rank and the random start
# stay out, because the common model never held them.
written = io_logical.booleannet.from_logical(value)
assert str(written.value) == "a* = a\nb* = a\n"
# ANCHOR_END: back

# ANCHOR: diagnostics
# What this format refuses, and what it keeps with a complaint. A line that is not a
# statement is an error, never skipped silently; the simulation triplet
# `(concentration, decay, threshold)` is not part of the Boolean model; and a bare
# number in a function is outside the grammar, which older readers accepted.
for text, code in [
    ("a* = a\nb* b\n", "invalid-statement"),
    ("a* = (0.1, 0.2, 0.3)\n", "plde-triplet"),
]:
    try:
        io_logical.booleannet.parse(text)
        raise AssertionError(code)
    except ParseError as error:
        codes = [diagnostic.code for diagnostic in error.diagnostics]
        assert code in codes

model = io_logical.booleannet.parse("a* = 1\n")
assert [warning.code for warning in model.warnings] == ["number-outside-grammar"]
# ANCHOR_END: diagnostics

print("inputs, ranks and random starts all behave as documented")