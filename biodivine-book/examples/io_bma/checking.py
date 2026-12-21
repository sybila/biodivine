"""Book chapter "Working with BMA models": checking a model.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_bma

# ANCHOR: check
# A document that is not a BMA model at all: the read fails, and the exception
# carries the kind of failure — here, the JSON format.
try:
    io_bma.BmaModel.from_json("{not json")
    raise AssertionError("a broken document is refused")
except io_bma.BmaFormatError as error:
    assert error.kind == "json"

# A formula the parser cannot read is part of what the file says, so the model reads
# and the failure surfaces where the formula is used: evaluating the variable raises,
# and the exception carries the kind and the data of the failure.
BROKEN = (
    '{"Model":{"Name":"broken","Variables":[{"Name":"a","Id":1,"RangeFrom":0,'
    '"RangeTo":2,"Formula":"1 +"}],"Relationships":[]},"Layout":{}}'
)
model = io_bma.BmaModel.from_json(BROKEN)
try:
    model.evaluate("a", {})
    raise AssertionError("the broken formula is caught")
except io_bma.EvaluationError as error:
    assert error.kind == "invalid-formula"
    assert error.var_id == 1# ANCHOR_END: check
