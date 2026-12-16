"""Book chapter "The object model" - the Python half.

The document is the same complete Level 3 Version 2 model as the Rust half, and the regions
mirror it stop for stop. `tests/test_examples.py` runs this file, so the book cannot show code
that no longer works.
"""

import biodivine.sbml as sbml

# ANCHOR: document
# A model of one enzyme-catalysed reaction, with the value of the
# rate constant set by a rule, the product's starting concentration set by an
# initial assignment, one constraint, one event and one unit definition of its own.
MODEL = """
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="enzyme" metaid="meta_enzyme" name="One enzyme, one substrate">
    <listOfUnitDefinitions>
      <unitDefinition id="per_second">
        <listOfUnits>
          <unit kind="second" exponent="-1" scale="0" multiplier="1"/>
        </listOfUnits>
      </unitDefinition>
    </listOfUnitDefinitions>
    <listOfCompartments>
      <compartment id="cell" spatialDimensions="3" size="1" constant="true"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="S" compartment="cell" initialConcentration="10"
               hasOnlySubstanceUnits="false" boundaryCondition="false"
               constant="false"/>
      <species id="E" compartment="cell" initialConcentration="1"
               hasOnlySubstanceUnits="false" boundaryCondition="false"
               constant="false"/>
      <species id="P" compartment="cell" hasOnlySubstanceUnits="false"
               boundaryCondition="false" constant="false"/>
    </listOfSpecies>
    <listOfParameters>
      <parameter id="k1" value="0.5" units="per_second" constant="false"/>
      <parameter id="Km" value="2" constant="true"/>
    </listOfParameters>
    <listOfInitialAssignments>
      <initialAssignment symbol="P">
        <math xmlns="http://www.w3.org/1998/Math/MathML">
          <cn>0</cn>
        </math>
      </initialAssignment>
    </listOfInitialAssignments>
    <listOfRules>
      <assignmentRule variable="k1">
        <math xmlns="http://www.w3.org/1998/Math/MathML">
          <apply>
            <divide/>
            <cn>1</cn>
            <cn>2</cn>
          </apply>
        </math>
      </assignmentRule>
      <rateRule variable="E">
        <math xmlns="http://www.w3.org/1998/Math/MathML">
          <cn>0</cn>
        </math>
      </rateRule>
    </listOfRules>
    <listOfReactions>
      <reaction id="v1" reversible="false">
        <listOfReactants>
          <speciesReference id="v1_S" species="S" stoichiometry="1" constant="true"/>
        </listOfReactants>
        <listOfProducts>
          <speciesReference id="v1_P" species="P" stoichiometry="1" constant="true"/>
        </listOfProducts>
        <listOfModifiers>
          <modifierSpeciesReference id="v1_E" species="E"/>
        </listOfModifiers>
        <kineticLaw>
          <math xmlns="http://www.w3.org/1998/Math/MathML">
            <apply>
              <divide/>
              <apply>
                <times/>
                <ci>k1</ci>
                <ci>S</ci>
              </apply>
              <apply>
                <plus/>
                <ci>Km</ci>
                <ci>S</ci>
              </apply>
            </apply>
          </math>
        </kineticLaw>
      </reaction>
    </listOfReactions>
    <listOfConstraints>
      <constraint id="non_negative">
        <math xmlns="http://www.w3.org/1998/Math/MathML">
          <apply>
            <geq/>
            <ci>S</ci>
            <cn>0</cn>
          </apply>
        </math>
      </constraint>
    </listOfConstraints>
    <listOfEvents>
      <event id="dose" useValuesFromTriggerTime="true">
        <trigger initialValue="false" persistent="true">
          <math xmlns="http://www.w3.org/1998/Math/MathML">
            <apply>
              <gt/>
              <csymbol
                  definitionURL="http://www.sbml.org/sbml/symbols/time">time</csymbol>
              <cn>10</cn>
            </apply>
          </math>
        </trigger>
        <delay>
          <math xmlns="http://www.w3.org/1998/Math/MathML">
            <cn>1</cn>
          </math>
        </delay>
        <listOfEventAssignments>
          <eventAssignment variable="S">
            <math xmlns="http://www.w3.org/1998/Math/MathML">
              <cn>20</cn>
            </math>
          </eventAssignment>
        </listOfEventAssignments>
      </event>
    </listOfEvents>
  </model>
</sbml>
"""
# ANCHOR_END: document

document = sbml.reads(MODEL)
model = document.model

# ANCHOR: participants
# A compartment is a volume, an area or a point that species
# are placed in; a species is a pool of a substance in one compartment; a parameter
# is a named number of the model.
cell = model.compartments[0]
assert cell.id == "cell"
assert cell.size == 1.0
# `constant="true"` is what says the value never changes, and the specification
# requires it to be written out, which is why the property is never `None`.
assert cell.constant is True

substrate = model.species[0]
assert substrate.id == "S"
assert substrate.compartment == "cell"
# A species carries a concentration or an amount, and `has_only_substance_units`
# says which of the two the numbers of the model mean.
assert substrate.initial_concentration == 10.0
assert substrate.initial_amount is None
assert substrate.has_only_substance_units is False

k1 = model.parameters[0]
assert k1.id == "k1"
assert k1.value == 0.5
assert k1.units == "per_second"
# ANCHOR_END: participants

# ANCHOR: reaction
# A reaction is a list of reactants and products, a list of
# modifiers that are neither, and a kinetic law. A species appears in it by
# reference, so the same species can take part in several reactions and the
# reference (not the species) carries the stoichiometry.
reaction = model.reactions[0]
assert reaction.id == "v1"
assert reaction.reversible is False

consumed = reaction.reactants[0]
assert consumed.species == "S"
assert consumed.stoichiometry == 1.0

assert reaction.products[0].species == "P"
assert reaction.modifiers[0].species == "E"

# The kinetic law is where the maths of the reaction lives, and it is optional
# because a model can define the rate of a reaction by a rule instead.
law = reaction.kinetic_law
rate = law.math_node
# The `math` element holds one expression, and an `apply` expression holds its
# operator first and then its arguments.
assert len(rate.children) == 1
assert len(rate.children[0].children) == 3
# ANCHOR_END: reaction

# ANCHOR: rules
# A rule states an equation that holds at every instant of a
# simulation. The three kinds say how: an assignment rule replaces a value, a rate
# rule gives a derivative, an algebraic rule gives a relation with no designated
# left-hand side. A rule of any kind is an `AbstractRule`, and a cast gives the
# kind, which is the class that has the variable of the rule.
for rule in model.rules:
    assignment = sbml.AssignmentRule.try_cast_from_super(rule)
    if assignment is not None:
        assert assignment.variable == "k1"
    rate_rule = sbml.RateRule.try_cast_from_super(rule)
    if rate_rule is not None:
        assert rate_rule.variable == "E"
    # Every rule of every kind has a formula, and the formula is the same typed tree
    # a kinetic law holds.
    assert rule.math_node is not None
# ANCHOR_END: rules

# ANCHOR: initial_assignments
# An initial assignment sets the starting value of a
# symbol by a formula, which is what a value that depends on the rest of the model
# needs and a literal attribute cannot express.
assignment = model.initial_assignments[0]
assert assignment.symbol == "P"
assert assignment.math_node is not None
# ANCHOR_END: initial_assignments

# ANCHOR: events
# An event watches a condition (its trigger) and, when the condition
# becomes true, assigns new values after an optional delay. What it assigns is a
# list of event assignments.
dose = model.events[0]
assert dose.id == "dose"
assert dose.use_values_from_trigger_time is True

trigger = dose.trigger
# The two attributes say what the trigger is before the simulation starts and
# whether a condition that stops being true cancels the event.
assert trigger.initial_value is False
assert trigger.persistent is True

assert dose.delay.math_node is not None

dose_assignment = dose.event_assignments[0]
assert dose_assignment.variable == "S"
assert dose_assignment.math_node is not None
# ANCHOR_END: events

# ANCHOR: constraints
# A constraint is a statement the model makes about itself: a
# formula that must not be false during a simulation. It is not enforced by this
# library, which reads it like any other formula.
constraint = model.constraints[0]
assert constraint.id == "non_negative"
# The formula is a tree of nodes, and the node types are the same ones for every
# formula of the document: a `math` element holds one expression.
assert len(constraint.math_node.children) == 1
# ANCHOR_END: constraints

# ANCHOR: units
# A unit definition names a combination of the built-in units, and
# `kind` is the one attribute a unit must have. The model then refers to the
# definition by its identifier, which is what `k1` does above.
per_second = model.unit_definitions[0]
assert per_second.id == "per_second"
second = per_second.units[0]
assert second.kind == "second"
assert second.exponent == -1.0
# ANCHOR_END: units

# ANCHOR: sbase
# Every element of the specification inherits from `SBase`: an
# identifier inside the model, a name, a document-wide `metaid`, an ontology term,
# notes and an annotation. Every object of every kind answers those accessors.
assert model.id == "enzyme"
assert model.name == "One enzyme, one substrate"
# A `metaid` identifies the element across the whole document, not just inside the
# model, so a package or an annotation can point at it.
assert model.meta_id == "meta_enzyme"
# Unlike Rust's `SId`, a Python identifier is a plain string: the type is a Rust
# safety net, and this layer does not copy it (the chapter on the Python package
# says which differences are deliberate).
assert isinstance(model.id, str)

# ANCHOR_END: sbase

# The document is a real one: the tour above reads a model that passes the checks of
# the chapter on validation.
assert document.validate().is_valid, document.validate()
print("the enzyme model has", len(model.species), "species and", len(model.reactions), "reaction")
