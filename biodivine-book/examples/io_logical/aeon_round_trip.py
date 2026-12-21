"""Book chapter ".aeon": reading, writing and converting a small model.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical

# ANCHOR: model
MODEL = """\
# A small regulatory network.
#!curated:a book example
a -> b
b -| a
$b: a
$a: !b
"""
# ANCHOR_END: model

# ANCHOR: read
# Reading keeps everything the file says: the order, the comments, the annotations,
# the regulations with their signs, and the update functions. A model supports `len`,
# `in` and iteration over its variable names, and `str` gives the file format.
model = io_logical.aeon.parse(MODEL)
assert not model.warnings
assert model.variables == ["a", "b"]
assert len(model) == 2
assert "b" in model
assert list(model) == ["a", "b"]

# A comment is kept as the text that follows the `#`, the space included.
assert model.comments == [" A small regulatory network."]
# ANCHOR_END: read

# ANCHOR: write
# `str` writes the file format back, and parsing it again gives the same model: for
# every model, parsing what the library wrote gives the same model back.
assert str(model) == MODEL
# ANCHOR_END: write

# ANCHOR: convert
# The comments and the `#!` annotations are part of the `.aeon` model, but not of the
# common model: reading into it drops them, and the report says so.
logical = model.to_logical()
codes = [entry.code for entry in logical.report]
assert set(codes) == {"comments-dropped", "annotations-dropped"}

# The update functions survive: the common model holds one term per variable —
# level 1 when the expression holds, level 0 otherwise.
assert "b" in logical.value
# ANCHOR_END: convert

print(MODEL, end="")