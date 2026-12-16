"""The packages in practice - the Python half of the constraint-based example.

The document is the FBC package's own example (`test-inputs/test-fbc/example_fbc.xml`), and
`tests/test_examples.py` runs this file.
"""

import biodivine.sbml as sbml

# The FBC package's own example, read from the crate's test inputs.
MODEL = "../biodivine-lib-sbml/test-inputs/test-fbc/example_fbc.xml"

document = sbml.read(MODEL)
model = document.model

# ANCHOR: bounds
# A flux bound is not a number: it is the identifier of a parameter of the model, which
# is what lets a model state a bound once and use it on many reactions. The
# parameter lookup stays within the model that holds the reaction.
reaction = model.reactions[0]
bounded = sbml.FbcReaction.try_cast_from_super(reaction)
lower = bounded.lower_flux_bound
upper = bounded.upper_flux_bound

values = {parameter.id: parameter.value for parameter in model.parameters}
assert values[lower] == 0.0
assert values[upper] == float("inf")

# The package also says what a species is made of, which is what makes a
# stoichiometric matrix out of the reactions.
chemistry = sbml.FbcSpecies.try_cast_from_super(model.species[0])
assert chemistry.formula is not None
assert chemistry.charge == 0
# ANCHOR_END: bounds

# ANCHOR: objective
# An objective says what the model is for: a direction, and a weighted sum of
# reactions. A model may state several and say which one is active.
objective = model.objectives[0]
assert objective.bound_type == "maximize"
assert model.active_objective == objective.id

flux = objective.flux_objectives[0]
assert flux.coefficient == 1.0
assert flux.reaction == "ATPPROD"
# ANCHOR_END: objective

# ANCHOR: gene_products
# A gene product is the gene a reaction depends on, and the association of a
# reaction says how: a single gene, or a Boolean combination of genes that
# stands for an enzyme complex or for alternatives.
first = model.gene_products[0]
assert first.label == "b3670"
assert first.id == "g1"

association = bounded.gene_product_association
reference = association.gene_product_ref
assert reference.gene_product == "g1"
assert len(model.gene_products) == 5
# ANCHOR_END: gene_products

assert document.validate().is_valid
