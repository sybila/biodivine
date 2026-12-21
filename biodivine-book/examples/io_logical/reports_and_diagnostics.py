"""Book chapter "Introduction": what a conversion report and a parse failure carry.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical

# The model of the first example, whose content `.bnet` cannot hold in full: a comment
# and two regulations.
MODEL = """\
# A small chain: a input, b follows a, c follows b.
a -> b
b -> c
$b: a
$c: !b
"""

# ANCHOR: broken
BROKEN = """\
a -> b
$1: x
b - b ->
"""
# ANCHOR_END: broken

# ANCHOR: report
# A conversion that succeeds returns a report of everything it dropped or rewrote.
# Each entry carries a stable code (in kebab-case, listed in the crate documentation),
# the variable it is about when there is one, and a message that says what happened.
# Converting between two file formats is a chain of two steps, and the entries of
# both steps belong to the report.
first = io_logical.aeon.parse(MODEL).to_logical()
logical = first.value
conversion = io_logical.bnet.from_logical(logical)
entries = list(first.report) + list(conversion.report)
for entry in entries:
    print(entry.code, entry.variable, entry.message)

# The comment is not part of the common model, so reading into it drops it.
codes = [entry.code for entry in entries]
assert "comments-dropped" in codes
# `.bnet` has no syntax for a regulation, so each one is dropped — and each one is
# reported, because nothing may be lost silently.
assert codes.count("regulation-not-expressible") == 2
# ANCHOR_END: report

# ANCHOR: diagnostics
# A parse that fails raises with every problem the parser found, not just the first:
# the parser recovers at the next line and keeps going. Each diagnostic carries its
# code, its message and the line and column where the problem is.
try:
    io_logical.aeon.parse(BROKEN)
    raise AssertionError("the model does not parse")
except io_logical.ParseError as error:
    for diagnostic in error.diagnostics:
        print(diagnostic.code, diagnostic.line, diagnostic.column, diagnostic.message)
    codes = [diagnostic.code for diagnostic in error.diagnostics]
    assert "constant-name" in codes
    assert "invalid-regulation" in codes
# ANCHOR_END: diagnostics