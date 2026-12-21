"""Book chapter "SBML-qual": reading, writing and converting a small qualitative model.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical, sbml

# The fixture: an SBML-qual document with two species and one transition.
FIXTURE = "examples/io_logical/fixtures/sbml_qual_two_species.sbml"

# ANCHOR: read
# An SBML-qual document is an SBML document: read it with the SBML wrapper, as any
# other document. The species are qualitative: each carries the range of levels it
# may take instead of a concentration.
document = sbml.read(FIXTURE)
model = document.model
species = model.qual_species
assert [species_entry.id for species_entry in species] == ["target", "signal"]
assert species[0].max_level == 2
assert species[0].constant is False

# The converter takes the document object itself, and the species keep their
# document order and become variables, with their maximum and initial levels.
conversion = io_logical.sbml.to_logical(document)
logical = conversion.value
assert list(logical.variables) == ["target", "signal"]
target = logical.find_variable("target")
assert target.max_level == 2

# The function terms become the update function of the output species, in
# **document order**: the level-1 term was written first, and it stays first. The
# first matching term wins.
function = target.update_function
assert [term.level for term in function.terms] == [1, 2]
assert function.default_level == 0

# A species that no transition outputs becomes a variable with an unknown update
# function: an input when nothing regulates it, which is how the format writes
# inputs.
assert logical.find_variable("signal").update_function.is_unknown

# Everything the common model has no place for is a report entry, never a silent
# loss: here, the compartment of the species.
codes = [entry.code for entry in conversion.report]
assert "compartment-dropped" in codes
# ANCHOR_END: read

# ANCHOR: convert
# The Python side converts the model instead of editing it: the converter gives
# back a document of the SBML wrapper, which the wrapper reads, validates and
# writes — one Python class exists per SBML type across the whole package, so a
# document built by `biodivine.sbml` converts unchanged.
written = io_logical.sbml.from_logical(logical)
written_document = written.value
assert written_document.validate().is_valid
# ANCHOR_END: convert

# ANCHOR: write
# What was written reads back as an equal model: for every model `m`, the common
# model of `from_logical(m)` equals `m`. The two function terms were disjoint, so
# they are written unchanged.
text = written_document.to_string()
assert "<ci>signal</ci>" in text
again = io_logical.sbml.to_logical(sbml.reads(text)).value
assert again == logical
# The notes of the species survive the round trip.
assert again.find_variable("target").annotations.notes == ["The regulated species."]
# ANCHOR_END: write

print("the qualitative model reads, writes and converts")