"""The packages in practice - the Python half: composition, multi-state species, diagrams and
groups.

Every region reads a real document from the crate's test inputs, and each is a different model,
because the packages are independent. `tests/test_examples.py` runs this file.
"""

import biodivine.sbml as sbml

# The test inputs of the crate, relative to the book's root directory.
INPUTS = "../biodivine-lib-sbml/test-inputs"

# ANCHOR: comp
# A composed document holds its model definitions beside the model, and its
# submodels instantiate them: a submodel names a definition by identifier, and
# the definition holds the content that the submodel brings in.
document = sbml.read(INPUTS + "/comp/comp-example1.xml")
definitions = document.model_definitions
model = document.model
submodels = model.submodels
assert len(submodels) == 2

definition_id = submodels[0].model_ref
definition = [item for item in definitions if item.id == definition_id][0]
# The content of a definition is the content of a model.
content = definition.upcast()
assert len(content.species) == 4
# ANCHOR_END: comp

# ANCHOR: multi
# A species of a multi model is a *structure*: its type says which components it
# has, and its features say which state each of them is in. The species below is
# one receptor with two binding sites, one unphosphorylated and one
# phosphorylated.
document = sbml.read(INPUTS + "/multi/composed-species.sbml")
model = document.model
receptor = [item for item in model.species if item.id == "receptor_U_P"][0]

features = [
    sbml.SpeciesFeature.try_cast_from_super(item)
    for item in receptor.species_features
]
assert len(features) == 2
assert features[0].species_feature_type == "phospho"

# The type of the species is where its structure is stated: the components it is
# built from.
type_id = receptor.species_type
composed = [item for item in model.species_types if item.id == type_id][0]
assert len(composed.species_type_instances) == 2
# ANCHOR_END: multi

# ANCHOR: layout
# A layout is a canvas with glyphs on it: one per compartment, species and
# reaction, each with a position and a size, and each pointing at the object it
# draws. Nothing in a layout changes what the model computes.
document = sbml.read(INPUTS + "/test-layout/layout_example.xml")
model = document.model
layout = model.layouts[0]

canvas = layout.dimensions
assert canvas.width > 0
glyph = layout.species_glyphs[0]
assert glyph.species is not None
position = glyph.bounding_box.position
print(
    glyph.species,
    "at",
    (position.x, position.y),
    "on a",
    canvas.width,
    "by",
    canvas.height,
    "canvas",
)
# ANCHOR_END: layout

# ANCHOR: groups
# A group is a named set of components, and its kind says what the set means: a
# classification, a partonomy, or one of the other relations the package
# defines. Its members are references, so a group never owns what it groups.
document = sbml.read(INPUTS + "/groups/groups_example1.xml")
model = document.model
group = model.groups[0]
assert group.kind == "classification"

members = [member.id_ref for member in group.members]
assert members == ["ATPc", "ATPm"]
# ANCHOR_END: groups
