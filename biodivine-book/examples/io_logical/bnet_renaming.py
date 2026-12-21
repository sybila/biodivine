"""Book chapter ".bnet": names the target format cannot express.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical
from biodivine.io_logical.conversion import ConversionOptions
from biodivine.io_logical.errors import ConversionError

# ANCHOR: model
MODEL = """\
A* = B
B* = Ca2+c and A
Ca2+c* = True
"""
# ANCHOR_END: model

# ANCHOR: refuse
# The BooleanNet format keeps `Ca2+c` as written, and the common model keeps it with it.
# By default a name the target cannot express is an error: `.bnet` allows ASCII letters,
# digits and underscores only, and the conversion refuses rather than write text no
# reader of the format accepts.
logical = io_logical.booleannet.parse(MODEL).to_logical().value
try:
    io_logical.bnet.from_logical(logical)
    raise AssertionError("the name cannot be written")
except ConversionError as error:
    codes = [entry.code for entry in error.entries]
    assert codes == ["invalid-name"]
# ANCHOR_END: refuse

# ANCHOR: rename
# The renaming option rewrites the name injectively — no two variables collide after the
# rewrite — and the report carries the whole old-to-new mapping.
options = ConversionOptions().with_renaming("allow")
conversion = io_logical.bnet.from_logical(logical, options)
assert str(conversion.value) == "targets, factors\nA, B\nB, Ca2_c & A\nCa2_c, 1\n"

renamed = [entry for entry in conversion.report if entry.code == "renamed"]
assert len(renamed) == 1
assert renamed[0].variable == "Ca2+c"
# ANCHOR_END: rename

print("the unexpressible name is refused by default and rewritten on request")