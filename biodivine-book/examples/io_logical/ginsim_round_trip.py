"""Book chapter "GINsim": reading, writing and converting a small `.zginml` archive.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical

# The fixture: a `.zginml` archive holding the model, an initial state, and two
# entries GINsim keeps beside the model.
FIXTURE = "examples/io_logical/fixtures/ginsim_simple.zginml"

# ANCHOR: read
# Reading resolves the document type declaration against a local table: no reading
# path ever fetches anything from the network. A model supports `len`, `in` and
# iteration over its variable names.
model = io_logical.ginsim.read(FIXTURE)
assert not model.warnings
assert model.variables == ["A", "B", "C"]

# The model document is kept as the archive holds it: the nodes in document order,
# the expressions of the rules as text, the annotations.
document = model.write_parts()["GINsim-data/regulatoryGraph.ginml"].decode()
assert '<node id="A" maxvalue="2" name="Protein A">' in document
assert '<exp str="B &amp; !C"/>' in document
# ANCHOR_END: read

# ANCHOR: write
# `write_parts` gives the archive entries back as `(name, bytes)` pairs: the model
# document regenerated from the structured model, the initial states, and every other
# entry passed through byte for byte. Reading the parts again gives an equal model.
parts = model.write_parts()
assert list(parts) == [
    "GINsim-data/biblio",
    "GINsim-data/initialState",
    "GINsim-data/mutant",
    "GINsim-data/regulatoryGraph.ginml",
]
assert io_logical.GinsimModel.from_parts(parts) == model
# ANCHOR_END: write

# ANCHOR: convert
# The converter reads the rules of every node — expressions, parameter entries, or
# both — into one update function; an input-flagged node becomes an input. Everything
# the common model has no place for is a report entry, never a silent loss: here, the
# id of the graph, the name of the initial state, and the entries beside the model.
logical = model.to_logical()
assert [entry.code for entry in logical.report] == [
    "graph-identity-dropped",
    "initial-state-name-dropped",
    "non-model-archive-entry",
    "non-model-archive-entry",
]

common = logical.value
assert list(common.variables) == ["A", "B", "C"]
assert common.is_input("C")
assert common.find_variable("A").max_level == 2
levels = [term.level for term in common.find_variable("A").update_function.terms]
assert levels == [2, 1]

# Writing the common model back gives a GINsim model whose rules are written in the
# expression encoding, and the archive it produces reads back.
written = io_logical.ginsim.from_logical(common)
assert io_logical.GinsimModel.from_bytes(written.value.write_bytes()) == written.value
# ANCHOR_END: convert

print("the archive reads, writes and converts")