"""Book chapter "TabularQual": the traps of the rule language — operator precedence,
the threshold shorthand, quoted names, and overlapping terms.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical
from biodivine.io_logical.errors import ParseError

# ANCHOR: precedence
# The precedence of the specification, from loosest to tightest: `|`, then `^`, then
# `&`, then `!`, then the comparisons — so `a & b ^ c` is the tree `(a & b) ^ c`.
# This is the *opposite* of `.aeon`, where `&` binds tighter than `^` and the same
# text is `a & (b ^ c)`; see the .aeon chapter. The common model has no operator for
# `^`: the converter expands it into the Boolean structure it means, and reports it.
text = """\
=== Species.csv
Species_ID,Name
a,a
b,b
c,c

=== Transitions.csv
Target,Level,Rule
a,1,b & c ^ a
"""
model = io_logical.tabular_qual.parse(text)
logical = model.to_logical()
assert [entry.code for entry in logical.report] == ["operator-expanded"]

condition = logical.value.find_variable("a").update_function.terms[0].condition
# The tree of `b & c ^ a` is `(b & c) ^ a`, and the expansion of `^` is an `or`
# whose first operand is the `and` of b and c — not `b & (c ^ a)`.
assert condition.kind == "or"
assert condition.operands[0].kind == "and"
# ANCHOR_END: precedence

# ANCHOR: shorthand
# `A:2` is the threshold shorthand for the comparison it means: `A >= 2`. The two
# spellings are the same condition — and note that this colon is a threshold, unlike
# the colon of a GINsim expression, which names an edge.
def model_with_rule(rule):
    return io_logical.tabular_qual.parse(
        "=== Species.csv\nSpecies_ID,Name\nA,A\n\n"
        f"=== Transitions.csv\nTarget,Level,Rule\nA,1,{rule}\n"
    )

assert (
    model_with_rule("A:2").to_logical().value
    == model_with_rule("A >= 2").to_logical().value
)
# ANCHOR_END: shorthand

# ANCHOR: names
# A species whose name is not an identifier is written in double quotes, and the name
# inside the quotes is kept exactly, spaces included. Two names in a row are not one
# name: `a b` is an error, never the name `ab`. (The sheet is CSV, so a quote inside
# a rule cell is written doubled, as in `""name""`.)
model = io_logical.tabular_qual.parse(
    "=== Species.csv\nSpecies_ID,Name\nn1,\"NF-kB complex\"\n\n"
    "=== Transitions.csv\nTarget,Level,Rule\nn1,1,\"\"\"NF-kB complex\"\" | TRUE\"\n"
)
assert "NF-kB complex" in str(model)

try:
    io_logical.tabular_qual.parse(
        "=== Species.csv\nSpecies_ID,Name\na,a\nb,b\n\n"
        "=== Transitions.csv\nTarget,Level,Rule\na,1,a b\n"
    )
    raise AssertionError("two names in a row are not a name")
except ParseError as error:
    assert [diagnostic.code for diagnostic in error.diagnostics] == ["unexpected-token"]
# ANCHOR_END: names

# ANCHOR: overlap
# The specification's own example defines `Cro` by the three rules `!CI`, `!CI:2` and
# `!CI:3`, which read `CI < 1`, `CI < 2` and `CI < 3`: at `CI = 0` all three hold at
# once. Reading keeps the rows as written, but an export makes the terms disjoint —
# each condition conjoined with the negation of the earlier ones it can hold with —
# because a model becomes SBML-qual on the way out, and there overlapping terms are
# not allowed. The level every state selects is unchanged: at `CI = 0` the disjoint
# export still selects 3.
model = io_logical.tabular_qual.parse(
    "=== Species.csv\nSpecies_ID,Name,MaxLevel\nCI,CI,3\nCro,Cro,3\n\n"
    "=== Transitions.csv\nTarget,Level,Rule\n"
    "Cro,3,!CI\nCro,2,!CI:2\nCro,1,!CI:3\n"
)
common = model.to_logical().value
assert [term.level for term in common.find_variable("Cro").update_function.terms] == [
    3,
    2,
    1,
]

written = io_logical.tabular_qual.from_logical(common)
assert [entry.code for entry in written.report] == ["terms-made-disjoint"]
assert "Cro,2,!CI >= 2 & !!CI" in str(written.value)
# ANCHOR_END: overlap

print("the rule language behaves as documented")