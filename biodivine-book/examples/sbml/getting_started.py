"""Book chapter "What SBML is": a document, the lines that read it, and what the parse gives you.

The chapter includes the regions of this file verbatim, and `tests/test_examples.py` runs it,
so the book cannot show code that no longer works.
"""

import biodivine.sbml as sbml

# ANCHOR: model
MODEL = """
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment id="cell" constant="true" size="1"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="glucose" compartment="cell" initialConcentration="5"
               hasOnlySubstanceUnits="false" boundaryCondition="false"
               constant="false"/>
    </listOfSpecies>
  </model>
</sbml>
"""
# ANCHOR_END: model

# ANCHOR: read
# Reading parses the XML and hands back the document element. It refuses a file that
# is not well formed and a document with no root; a document that breaks a rule of the
# specification still reads, and validation is what reports the rule.
document = sbml.reads(MODEL)

# The container reports what it declares.
assert document.level == 3
assert document.version == 2
# ANCHOR_END: read

# ANCHOR: inspect
# The `model` child is optional (the specification allows a document without a model),
# so the accessor returns `None` when the document has none.
model = document.model

# A list of children is a sequence: it has a length, indexing and iteration. The list
# itself is optional too, so this one is created on demand.
species = model.create_species()
assert len(species) == 1

# The accessors read a value with the rules of the specification: an identifier, a
# number, a boolean or an enumerated value. A value that is missing or does not convert
# reads as `None`.
glucose = species[0]
assert glucose.id == "glucose"
assert glucose.compartment == "cell"
assert glucose.initial_concentration == 5.0
# ANCHOR_END: inspect

print(f"{len(species)} species, in the compartment the document declares")
