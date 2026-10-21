"""The workflow chapters - the Python half: one real model opened, walked, changed, saved,
checked and repaired.

The document is a published epidemic model (`biodivine-lib-sbml/test-inputs/Mukandavire2020.xml`),
read from the crate's test inputs instead of being built here, because a workflow starts from
somebody else's file. `tests/test_examples.py` runs this file.
"""

import os
import tempfile

import biodivine.sbml as sbml

# The document every region of this file reads, relative to the book's root
# directory (the directory `make test` runs in).
MODEL = "../biodivine-lib-sbml/test-inputs/Mukandavire2020.xml"

# ANCHOR: open
# A workflow starts with a file somebody else wrote. Reading it is one call, and
# the first things worth knowing are which SBML it is and whether it has the model
# you expect.
document = sbml.read(MODEL)
assert document.level == 3
assert document.version == 2

model = document.model
print(
    len(model.compartments),
    "compartment(s),",
    len(model.species),
    "species,",
    len(model.reactions),
    "reactions",
)
# ANCHOR_END: open

# ANCHOR: walk
# What is in it: every species with the compartment it lives in and the value it
# starts at, and every reaction with what it consumes and what it produces.
for species in model.species:
    print(
        species.id,
        "in",
        species.compartment,
        "starting at",
        species.initial_concentration,
    )

for reaction in model.reactions:
    reactants = [item.species for item in reaction.reactants]
    products = [item.species for item in reaction.products]
    print(reaction.id, ":", reactants, "->", products)
assert len(model.species) == 4
assert len(model.reactions) == 3
# ANCHOR_END: walk

# ANCHOR: change
# The value this workflow changes is the transmission rate of the model. A
# property writes through to the document, so the change is in place and nothing
# has to be rebuilt.
beta = [parameter for parameter in model.parameters if parameter.id == "beta"][0]
assert beta.value == 1.3
beta.value = 2.0
assert beta.value == 2.0
# ANCHOR_END: change

# ANCHOR: save
# Writing the document to a file and reading the file back is what proves the
# change survived. Everything the library does not interpret, such as the notes of
# the model, is still there.
path = os.path.join(tempfile.mkdtemp(), "biodivine-book-workflow.sbml")
document.write(path)

reloaded = sbml.read(path)
value = [
    parameter.value
    for parameter in reloaded.model.parameters
    if parameter.id == "beta"
][0]
assert value == 2.0
assert reloaded.model.notes is not None
os.remove(path)
# ANCHOR_END: save

# ANCHOR: check
# A colleague's tool refuses the file, so it is validated. The report names the
# rule, the element and the reason, and it also says whether any part of the
# document was not walked.
issues = document.validate()
for issue in issues:
    print(issue.rule, ":", issue.message)

# The cause is an attribute Level 3 Version 2 does not have: `fast` existed in
# Level 2, and the model still carries it on all three of its reactions. Every
# object of the document was still walked, which is what the absence of a
# `not-validated` note in the report says.
unknown = [issue for issue in issues if issue.rule == "21110"]
assert len(unknown) == 3
assert [issue for issue in issues if issue.is_not_validated] == []
assert len(issues) == 4
# ANCHOR_END: check

# ANCHOR: repair
# The repair is an edit with the XML layer, because the attribute is not part of
# the version the document declares: an attribute no rule allows has no accessor
# to remove it.
for reaction in model.reactions:
    reaction.element.remove_attribute("fast")

issues = document.validate()
# The three errors are gone. What is left is the library lint about the render
# package, which the document declares and this library does not type.
assert [issue for issue in issues if issue.rule == "21110"] == []
assert [issue for issue in issues if issue.is_not_validated] == []
assert len(issues) == 1
assert issues[0].rule == "unmodelled-package"
# ANCHOR_END: repair
