//! Book chapter "The object model": one real example per kind of object that a model is built
//! from.
//!
//! Run with `cargo run --example sbml_object_model`. The document is a small but complete
//! Level 3 Version 2 model: the book shows it in full and then reaches each of its parts, so
//! every region of this file is one stop of the tour.

use biodivine_lib_sbml::Sbml;
use biodivine_lib_sbml::core::{
    BaseUnit, Constraint, InitialAssignment, MetaId, Rule, RuleTypes, SBase, SId,
    SimpleSpeciesReference, Species, UnitDefinition,
};
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlChildDefault,
};

// ANCHOR: document
/// A model of one enzyme-catalysed reaction, with the value of the rate constant
/// set by a rule, the product's starting concentration set by an initial
/// assignment, one constraint, one event and one unit definition of its own.
const MODEL: &str = r#"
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
"#;
// ANCHOR_END: document

fn main() {
    let document = Sbml::read_str(MODEL).expect("the document is well-formed XML");
    let model = document.model().get().expect("the document has a model");

    // ANCHOR: participants
    // A compartment is a volume, an area or a point that
    // species are placed in; a species is a pool of a substance in one compartment;
    // a parameter is a named number of the model.
    let compartments = model.compartments().get_or_create();
    let cell = compartments.get(0);
    assert_eq!(cell.id().get(), SId::try_from("cell").unwrap());
    assert_eq!(cell.size().get(), Some(1.0));
    // `constant="true"` is what says the value never changes, and the specification
    // requires it to be written out, which is why the accessor is not optional.
    assert!(cell.constant().get());

    let species = model.species().get_or_create();
    let substrate: Species = species.get(0);
    assert_eq!(substrate.id().get(), SId::try_from("S").unwrap());
    assert_eq!(
        substrate.compartment().get(),
        SId::try_from("cell").unwrap()
    );
    // A species carries a concentration or an amount, and `hasOnlySubstanceUnits`
    // says which of the two the numbers of the model mean.
    assert_eq!(substrate.initial_concentration().get(), Some(10.0));
    assert_eq!(substrate.initial_amount().get(), None);
    assert!(!substrate.has_only_substance_units().get());

    let parameters = model.parameters().get_or_create();
    let k1 = parameters.get(0);
    assert_eq!(k1.id().get(), SId::try_from("k1").unwrap());
    assert_eq!(k1.value().get(), Some(0.5));
    assert_eq!(k1.units().get(), Some(SId::try_from("per_second").unwrap()));
    // ANCHOR_END: participants

    // ANCHOR: reaction
    // A reaction is a list of reactants and products, a list of
    // modifiers that are neither, and a kinetic law. A species appears in it by
    // reference, so the same species can take part in several reactions and the
    // reference (not the species) carries the stoichiometry.
    let reactions = model.reactions().get_or_create();
    let reaction = reactions.get(0);
    assert_eq!(reaction.id().get(), SId::try_from("v1").unwrap());
    assert!(!reaction.reversible().get());

    let reactants = reaction.reactants().get_or_create();
    let consumed = reactants.get(0);
    assert_eq!(consumed.species().get(), SId::try_from("S").unwrap());
    assert_eq!(consumed.stoichiometry().get(), Some(1.0));

    let products = reaction.products().get_or_create();
    assert_eq!(products.get(0).species().get(), SId::try_from("P").unwrap());

    let modifiers = reaction.modifiers().get_or_create();
    assert_eq!(
        modifiers.get(0).species().get(),
        SId::try_from("E").unwrap()
    );

    // The kinetic law is where the maths of the reaction lives, and it is optional
    // because a model can define the rate of a reaction by a rule instead.
    let kinetic_law = reaction.kinetic_law().get().expect("v1 has a kinetic law");
    let rate = kinetic_law
        .math_node()
        .expect("the kinetic law has a formula");
    // The `math` element holds one expression, and an `apply` expression holds its
    // operator first and then its arguments.
    assert_eq!(rate.children().len(), 1);
    assert_eq!(rate.children()[0].children().len(), 3);
    // ANCHOR_END: reaction

    // ANCHOR: rules
    // A rule states an equation that holds at every instant of a
    // simulation. The three kinds say how: an assignment rule replaces a value, a
    // rate rule gives a derivative, an algebraic rule gives a relation with no
    // designated left-hand side.
    let rules = model.rules().get_or_create();
    for rule in rules.iter() {
        match rule.clone().cast() {
            RuleTypes::Assignment(rule) => {
                assert_eq!(rule.variable().get(), SId::try_from("k1").unwrap());
            }
            RuleTypes::Rate(rule) => {
                assert_eq!(rule.variable().get(), SId::try_from("E").unwrap());
            }
            _ => panic!("the model has an assignment rule and a rate rule"),
        }
        // Every rule of every kind has a formula, and the formula is the same typed
        // tree a kinetic law holds.
        assert!(rule.math_node().is_some());
    }
    // ANCHOR_END: rules

    // ANCHOR: initial_assignments
    // An initial assignment sets the starting value of
    // a symbol by a formula, which is what a value that depends on the rest of the
    // model needs and a literal attribute cannot express.
    let assignments = model.initial_assignments().get_or_create();
    let assignment: InitialAssignment = assignments.get(0);
    assert_eq!(assignment.symbol().get(), SId::try_from("P").unwrap());
    assert!(assignment.math_node().is_some());
    // ANCHOR_END: initial_assignments

    // ANCHOR: events
    // An event watches a condition (its trigger) and, when the
    // condition becomes true, assigns new values after an optional delay. What it
    // assigns is a list of event assignments.
    let events = model.events().get_or_create();
    let dose = events.get(0);
    assert_eq!(dose.id().get(), Some(SId::try_from("dose").unwrap()));
    assert!(dose.use_values_from_trigger_time().get());

    let trigger = dose.trigger().get().expect("the event has a trigger");
    // The two attributes say what the trigger is before the simulation starts and
    // whether a condition that stops being true cancels the event.
    assert!(!trigger.initial_value().get());
    assert!(trigger.persistent().get());

    let delay = dose.delay().get().expect("the event has a delay");
    assert!(delay.math_node().is_some());

    let event_assignments = dose.event_assignments().get_or_create();
    let dose_assignment = event_assignments.get(0);
    assert_eq!(
        dose_assignment.variable().get(),
        SId::try_from("S").unwrap()
    );
    assert!(dose_assignment.math_node().is_some());
    // ANCHOR_END: events

    // ANCHOR: constraints
    // A constraint is a statement the model makes about itself:
    // a formula that must not be false during a simulation. It is not enforced by
    // this library, which reads it like any other formula.
    let constraints = model.constraints().get_or_create();
    let constraint: Constraint = constraints.get(0);
    assert_eq!(
        constraint.id().get(),
        Some(SId::try_from("non_negative").unwrap())
    );
    assert!(constraint.math_node().is_some());
    // ANCHOR_END: constraints

    // ANCHOR: units
    // A unit definition names a combination of the built-in units,
    // and `kind` is the one attribute a unit must have. The model then refers to
    // the definition by its identifier, which is what `k1` does above.
    let definitions = model.unit_definitions().get_or_create();
    let per_second: UnitDefinition = definitions.get(0);
    assert_eq!(
        per_second.id().get(),
        Some(SId::try_from("per_second").unwrap())
    );
    let units = per_second.units().get_or_create();
    let second = units.get(0);
    assert_eq!(second.kind().get(), BaseUnit::Second);
    assert_eq!(second.exponent().get(), -1.0);
    // ANCHOR_END: units

    // ANCHOR: sbase
    // Every element of the specification inherits from `SBase`: an
    // identifier inside the model, a name, a document-wide `metaid`, an ontology
    // term, notes and an annotation. The typed accessors of `SBase` are the ones
    // every object of every kind answers.
    assert_eq!(model.id().get(), Some(SId::try_from("enzyme").unwrap()));
    assert_eq!(
        model.name().get(),
        Some("One enzyme, one substrate".to_string())
    );
    // A `metaid` identifies the element across the whole document, not just inside
    // the model, so a package or an annotation can point at it.
    assert_eq!(
        model.meta_id().get(),
        Some(MetaId::try_from("meta_enzyme").unwrap())
    );
    // An identifier is not a string: the type refuses a value the specification
    // would not accept, which is what keeps `SId` out of the way of the rest of a
    // program.
    assert!(SId::try_from("not an identifier").is_err());

    // The formula of the constraint is a tree of nodes, and the node types are the
    // same ones for every formula of the document.
    let constraint_formula = constraint
        .math_node()
        .expect("the constraint has a formula");
    assert_eq!(constraint_formula.children().len(), 1);
    // ANCHOR_END: sbase

    // The document is small on purpose, but it is a real one: the tour above reads
    // a model that passes the checks of the chapter on validation.
    let issues = document
        .validate()
        .expect("no cancellation trigger is registered");
    assert!(issues.is_empty(), "{issues:?}");
}
