"""Book chapter BooleanNet: reading, writing and converting a small rule network.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical

# ANCHOR: model
MODEL = """\
# A small network with ranks and initial values.
A = B = True
1: A* = not B
2: B* = A and C
C* = A
"""
# ANCHOR_END: model

# ANCHOR: read
# Reading keeps everything the file says: the order, the comment, the ranks, the initial
# values — including the chained statement `A = B = True`, which initialises every name
# it chains — and the rules. `str` writes the file format back.
model = io_logical.booleannet.parse(MODEL)
assert not model.warnings
assert model.variables == ["A", "B", "C"]
assert model.initial_values == {"A": "True", "B": "True"}

# A comment is kept as the text that follows the `#`, the space included.
assert model.comments == [" A small network with ranks and initial values."]
# ANCHOR_END: read

# ANCHOR: write
# `str` writes the file format back — the comment, the statements in file order — and
# parsing it again gives the same model.
assert str(model) == MODEL
# ANCHOR_END: write

# ANCHOR: convert
# The common model holds no rank: reading into it drops the ranks, and the report says
# so, one entry per ranked rule. The initial values do travel — a `True` or `False`
# start becomes the variable's initial level.
logical = model.to_logical()
codes = [entry.code for entry in logical.report]
assert codes == ["rank-dropped", "rank-dropped", "comments-dropped"]
assert "A" in logical.value
# ANCHOR_END: convert

print(MODEL, end="")