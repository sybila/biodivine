"""The packages in practice - the Python half of the qualitative example.

The document is the specification's phage lambda example, read from the crate's test inputs, and
`tests/test_examples.py` runs this file.
"""

import biodivine.sbml as sbml

# The specification's qualitative example: four genes and the transitions that set their levels.
MODEL = "../biodivine-lib-sbml/test-inputs/test-qual/basic_example.xml"

document = sbml.read(MODEL)
model = document.model

# ANCHOR: species
# A qualitative model has no concentrations: it has qualitative species, each with the
# range of levels it may take, and each placed in a compartment like any other species.
species = model.qual_species
assert len(species) == 4

first = species[0]
assert first.id == "s_Cl"
assert first.compartment == "comp1"
# `maxLevel` is the highest level the species may reach, and `constant` says whether
# anything may change it at all.
assert first.max_level == 2
assert first.constant is False
# ANCHOR_END: species

# ANCHOR: transitions
# A transition is the package's replacement for a reaction: it has inputs whose sign
# says how they influence it, outputs that it sets, and the logical formula that decides
# which level an output takes. The formula is an ordinary MathML tree, so it is read the
# same way a kinetic law is.
transitions = model.transitions
transition = transitions[0]

input = transition.inputs[0]
assert input.qualitative_species == "s_Cro"
assert input.sign == "negative"

outputs = transition.outputs
assert len(outputs) == 1
assert outputs[0].qualitative_species == "s_Cl"

# The list of function terms starts with the default term, which is the level the
# output takes when no formula matches, and continues with one term per case.
terms = transition.function_terms
default = sbml.DefaultTerm.try_cast_from_super(terms[0])
assert default.result_level == 0

for term in terms[1:]:
    function = sbml.FunctionTerm.try_cast_from_super(term)
    assert function.math_node is not None
    print("level", function.result_level, "if", function.math_node)
# ANCHOR_END: transitions

assert document.validate().is_valid
