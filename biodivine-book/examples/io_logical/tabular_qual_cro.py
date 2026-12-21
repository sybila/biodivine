"""Book chapter "TabularQual": reading, writing and converting a small model.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py`
runs it, so the book cannot show code that no longer works.
"""

from biodivine import io_logical

# The fixture: a CSV directory with the three sheets of the Cro/CI network.
FIXTURE = "examples/io_logical/fixtures/tabular_qual_cro"

# ANCHOR: read
# Reading takes a directory of CSV files (or a file prefix), and every `*.csv` file
# of the directory is one sheet. A model supports `str`, which gives the text form of
# the whole model: one `===` section per sheet.
model = io_logical.tabular_qual.read(FIXTURE)
assert not model.warnings

text = str(model)
assert text.startswith("=== Interactions.csv\n")
# The rows of one target are one update function, read back by descending level.
assert "tr_Cro_3,Cro,3,!CI" in text
# ANCHOR_END: read

# ANCHOR: write
# `to_parts` gives the sheets back as `(file name, CSV text)` pairs, and parsing the
# text form again gives an equal model: for every model, parsing what the library
# wrote gives the same model back. The threshold shorthand is written as the
# comparison it means — `!CI:2` and `!CI >= 2` are the same condition.
parts = model.to_parts()
assert list(parts) == ["Interactions.csv", "Species.csv", "Transitions.csv"]
assert "tr_Cro_2,Cro,2,!CI >= 2" in parts["Transitions.csv"]
assert io_logical.tabular_qual.parse(str(model)) == model
# ANCHOR_END: write

# ANCHOR: convert
# The converter reads the sheets into the common model: the species keep their order
# and become variables with their maximum and initial levels, the rows of a target
# become one update function, and the interactions become regulations. Everything the
# common model has no place for is a report entry, never a silent loss: here, the
# transition ids of the rows.
logical = model.to_logical()
assert [entry.code for entry in logical.report] == [
    "transition-id-dropped",
    "transition-id-dropped",
]

common = logical.value
assert list(common.variables) == ["CI", "Cro"]
cro = common.find_variable("Cro")
assert cro.max_level == 3
assert cro.initial_level == 3
function = cro.update_function
assert [term.level for term in function.terms] == [3, 2, 1]
assert function.default_level == 0
# ANCHOR_END: convert

print("the spreadsheet model reads, writes and converts")