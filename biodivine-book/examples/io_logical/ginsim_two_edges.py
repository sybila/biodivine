"""Book chapter "GINsim": the trap of the colon level — a level after a colon names
an *edge*, not a threshold.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical

# The fixture: the same two-edge model the Rust tab builds, as an archive.
FIXTURE = "examples/io_logical/fixtures/ginsim_two_edges.zginml"

# ANCHOR: read
# `A` has two levels, and it regulates `B` through two edges: the edge `A:B:1` acts
# exactly at level 1, and the edge `A:B:2` acts at level 2 and more. The rule of `B`
# reads `A:1`: the level written after a colon names an edge from `A` to `B`.
model = io_logical.ginsim.read(FIXTURE)
assert not model.warnings
assert model.variables == ["A", "B"]
document = model.write_parts()["GINsim-data/regulatoryGraph.ginml"].decode()
assert '<exp str="A:1"/>' in document
# ANCHOR_END: read

# ANCHOR: conditions
# The converter reads the reference out of the edge it names: the condition of the
# level-2 term of `B` is the *interval* of the edge `A:B:1` — `A >= 1` and `A <= 1` —
# not the threshold `A >= 1`. At `A = 2` the edge does not act, and `B` falls back to
# its default level 0; a threshold reading would select level 2 in both states.
logical = model.to_logical()
b = logical.value.find_variable("B")
function = b.update_function
assert function.default_level == 0
assert len(function.terms) == 1

term = function.terms[0]
assert term.level == 2
condition = term.condition
assert condition.kind == "and"
lower, upper = condition.operands
assert lower.kind == "comparison" and upper.kind == "comparison"
assert (lower.variable, lower.level) == ("A", 1)
assert (upper.variable, upper.level) == ("A", 1)
assert str(lower.operator).endswith("GreaterOrEqual")
assert str(upper.operator).endswith("LessOrEqual")
# ANCHOR_END: conditions

print("a colon level names an edge, not a threshold")