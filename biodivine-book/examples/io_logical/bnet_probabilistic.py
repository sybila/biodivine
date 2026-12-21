"""Book chapter ".bnet": probabilistic rules, temporal syntax, and input encodings.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical
from biodivine.io_logical.conversion import ConversionOptions
from biodivine.io_logical.errors import ConversionError, ParseError

# ANCHOR: probabilistic
PROBABILISTIC = """\
targets, factors, probabilities
x, a, 0.7
x, !a, 0.3
y, x
"""
# ANCHOR_END: probabilistic

# ANCHOR: probabilistic-parse
# A probabilistic network parses: the model keeps every rule of a target and its
# probability, exactly as written.
model = io_logical.bnet.parse(PROBABILISTIC)
assert model.variables == ["x", "y"]
# ANCHOR_END: probabilistic-parse

# ANCHOR: probabilistic-refuse
# The common model holds a single Boolean function per variable, so a probability has
# no place in it, and a target with two rules has no single function either: the
# conversion is refused, and the exception carries every entry that made it fail.
try:
    model.to_logical()
    raise AssertionError("a probability has no place")
except ConversionError as error:
    codes = [entry.code for entry in error.entries]
    assert codes == ["probabilistic-model", "repeated-target"]
# ANCHOR_END: probabilistic-refuse

# ANCHOR: temporal
# The temporal syntax of the extended BoolNet format — time delays, temporal iterators
# and the temporal operators — is not part of the truth-table format. It is recognized
# and rejected with its own diagnostic, never misread.
for text in ["targets, factors\nx, y[-1]\n", "targets, factors\nx, timeis(y, 1)\n"]:
    try:
        io_logical.bnet.parse(text)
        raise AssertionError("temporal syntax is refused")
    except ParseError as error:
        codes = [diagnostic.code for diagnostic in error.diagnostics]
        assert codes == ["temporal-syntax"]
# ANCHOR_END: temporal

# ANCHOR: outside-grammar
# `=>` is outside the documented grammar, but older readers accepted it: it parses with
# the warning `operator-outside-grammar` and is written back as it was read.
model = io_logical.bnet.parse("targets, factors\nx, y => z\n")
assert [warning.code for warning in model.warnings] == ["operator-outside-grammar"]
assert str(model) == "targets, factors\nx, y => z\n"
# ANCHOR_END: outside-grammar

# ANCHOR: identity
# The identity `a, a` reads back as an update function that leaves `a` unchanged; the
# explicit call turns such functions into inputs, which is how the format's encoding of
# an input meets the common model's.
logical = io_logical.bnet.parse("targets, factors\na, a\nx, a\n").to_logical().value
assert not logical.is_input("a")
logical.turn_identities_into_inputs()
assert logical.is_input("a")
# ANCHOR_END: identity

# ANCHOR: encoding
# The same model — `a` is an input that regulates `x` — written by the two formats with
# different encodings of an input. `.bnet` has no place for an input: every target gets
# a rule, and the input is the identity `a, a`; the regulation has no syntax either,
# and the report says it was dropped. `.aeon` writes the regulation line, and leaves
# the input without a function.
logical = io_logical.aeon.parse("a -> x\n$x: a\n").to_logical().value

written = io_logical.bnet.from_logical(logical)
assert str(written.value) == "targets, factors\na, a\nx, a\n"
codes = [entry.code for entry in written.report]
assert "regulation-not-expressible" in codes

written = io_logical.aeon.from_logical(logical)
assert str(written.value) == "a -> x\n$x: a\n"
# ANCHOR_END: encoding

print("probabilities, temporal syntax and inputs all behave as documented")