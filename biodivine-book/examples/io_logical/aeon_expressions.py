"""Book chapter ".aeon": operator structure, function calls and the name rules.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical
from biodivine.io_logical.errors import ParseError

# ANCHOR: associativity
# Every binary operator of `.aeon` groups to the right: `a & b & c` is the tree
# `a & (b & c)`, the same tree the parentheses say, and a different tree from the
# left grouping.
assert str(io_logical.aeon.parse("$x: a & b & c\n")) == str(
    io_logical.aeon.parse("$x: a & (b & c)\n")
)
assert str(io_logical.aeon.parse("$x: (a & b) & c\n")) == "$x: (a & b) & c\n"
# ANCHOR_END: associativity

# ANCHOR: precedence
# The precedence, from loosest to tightest, is `<=>`, `=>`, `|`, `&`, `^`, and `!`
# binds tightest of all: `a & b ^ c` is `a & (b ^ c)`, and printing drops the
# parentheses the precedence already says.
assert str(io_logical.aeon.parse("$x: a & b ^ c\n")) == str(
    io_logical.aeon.parse("$x: a & (b ^ c)\n")
)
assert str(io_logical.aeon.parse("$x: (a & b) ^ c\n")) == "$x: (a & b) ^ c\n"
assert str(io_logical.aeon.parse("$x: a & (b ^ c)\n")) == "$x: a & b ^ c\n"
# ANCHOR_END: precedence

# ANCHOR: calls
# A name that is not a variable is the name of an uninterpreted function: the format
# is the only one of the eight with calls. Every use of a function name must take the
# same number of arguments (a bare use counts as zero).
text = "$x: f(a, b) & !f(a, b)\n"
assert str(io_logical.aeon.parse(text)) == text

# A use with a different number of arguments is refused.
try:
    io_logical.aeon.parse("$x: f(a) & !f(a, b)\n")
    raise AssertionError("the arity clashes")
except ParseError as error:
    codes = [diagnostic.code for diagnostic in error.diagnostics]
    assert "inconsistent-function-arity" in codes

# A name that is a variable can never be called: a name is either a variable or an
# uninterpreted function, never both.
try:
    io_logical.aeon.parse("a -> x\n$x: a(a)\n")
    raise AssertionError("a variable is not a function")
except ParseError as error:
    codes = [diagnostic.code for diagnostic in error.diagnostics]
    assert "variable-function-clash" in codes
# ANCHOR_END: calls

# ANCHOR: names
# The constants `true`, `false`, `0` and `1` are never names, and the one definition
# of a name applies everywhere: regulations, function targets and the inside of
# functions. A variable named `1` — which inside a function means `true` — is
# refused.
try:
    io_logical.aeon.parse("$1: a\n")
    raise AssertionError("a constant is not a name")
except ParseError as error:
    codes = [diagnostic.code for diagnostic in error.diagnostics]
    assert "constant-name" in codes

# The legacy constants `True` and `False` are outside the documented grammar; older
# readers accepted them, so they parse with the warning `constant-outside-grammar`.
model = io_logical.aeon.parse("$x: True\n")
assert [warning.code for warning in model.warnings] == ["constant-outside-grammar"]
# ANCHOR_END: names

print("the operator structure, the calls and the name rules all check out")