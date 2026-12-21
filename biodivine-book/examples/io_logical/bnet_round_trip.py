"""Book chapter ".bnet": reading, writing and converting a small truth-table network.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical

# ANCHOR: model
MODEL = """\
targets, factors
# A small network.
Gene1, !Gene2 | Gene3
Gene2, all(Gene1, Gene3)
Gene3, Gene1 & !Gene3
Gene4, 1
"""
# ANCHOR_END: model

# ANCHOR: read
# Reading keeps everything the file says: the header spelling, the order of the
# targets, the comment, and every rule with its function. The order of the file is the
# order of the model, and `str` writes the file format back.
model = io_logical.bnet.parse(MODEL)
assert not model.warnings
assert model.variables == ["Gene1", "Gene2", "Gene3", "Gene4"]
assert model.comments == [" A small network."]
# ANCHOR_END: read

# ANCHOR: write
# `str` writes the file format back — the header spelling the file used, the comment,
# the rules in file order — and parsing it again gives the same model.
assert str(model) == MODEL
# ANCHOR_END: write

# ANCHOR: convert
# The comment is not part of the common model, and the defined function `all` has no
# counterpart in it: the conversion expands it into the conjunction it means, and the
# report says both.
logical = model.to_logical()
codes = [entry.code for entry in logical.report]
assert set(codes) == {"comments-dropped", "operator-expanded"}
assert "Gene2" in logical.value
# ANCHOR_END: convert

print(MODEL, end="")