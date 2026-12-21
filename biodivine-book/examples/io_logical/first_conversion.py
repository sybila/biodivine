"""Book chapter "Introduction": the first conversion, with `biodivine.convert`.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

import tempfile
from pathlib import Path

import biodivine

# ANCHOR: model
MODEL = """\
# A small chain: a input, b follows a, c follows b.
a -> b
b -> c
$b: a
$c: !b
"""
# ANCHOR_END: model

# ANCHOR: convert
with tempfile.TemporaryDirectory() as directory:
    source = Path(directory) / "model.aeon"
    target = Path(directory) / "model.bnet"
    source.write_text(MODEL, encoding="utf-8")

    # `biodivine.convert` picks both formats from the files (the content of the source
    # decides, the extension of the target names it), converts through the common
    # model, writes the target, and returns the converted model and its report.
    result = biodivine.convert(source, target)

    text = target.read_text(encoding="utf-8")
    # `.bnet` has no place for a comment or a regulation, and no place for an input,
    # so the input `a` is written as the identity function `a, a`. The report says
    # all of this.
    assert text == "targets, factors\na, a\nb, a\nc, !b\n"

    # The same conversion without touching the file system: read, convert, write,
    # one step at a time, through the submodules of `biodivine.io_logical`.
    logical = biodivine.io_logical.aeon.parse(MODEL).to_logical().value
    again = biodivine.io_logical.bnet.from_logical(logical)
    assert str(again.value) == text
# ANCHOR_END: convert

# ANCHOR: roundtrip
# The written file reads back and writes the same text: parsing and printing are
# inverse for every model, in every format.
reread = biodivine.io_logical.bnet.parse(text)
assert str(reread) == text
# ANCHOR_END: roundtrip

print(text)