//! Book chapter "The packages in practice" and the qualitative workflow: read a qualitative model,
//! package by package.
//!
//! Run with `cargo run --example sbml_qual`. The document is the specification's phage lambda
//! example, which the crate's tests use as well.

use biodivine_lib_sbml::Sbml;
use biodivine_lib_sbml::qual::{
    AbstractTerm, DefaultTerm, FunctionTerm, QualInput, QualitativeSpecies,
};
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty,
    XmlSupertype,
};

/// The specification's qualitative example, read from the crate's test inputs:
/// four genes and the transitions that set their levels.
const MODEL: &str = "../biodivine-lib-sbml/test-inputs/test-qual/basic_example.xml";

fn main() {
    let document = Sbml::read_path(MODEL).expect("the document is well-formed XML");
    let model = document.model().get().expect("the document has a model");

    // ANCHOR: species
    // A qualitative model has no concentrations: it has qualitative species,
    // each with the range of levels it may take, and each placed in a
    // compartment like any other species.
    let species = model
        .qual_species()
        .get()
        .expect("the model is qualitative");
    assert_eq!(species.len(), 4);

    let first: QualitativeSpecies = species.get(0);
    assert_eq!(first.id().get().to_string(), "s_Cl");
    assert_eq!(first.compartment().get().to_string(), "comp1");
    // `maxLevel` is the highest level the species may reach, and `constant`
    // says whether anything may change it at all.
    assert_eq!(first.max_level().get(), Some(2));
    assert!(!first.constant().get());
    // ANCHOR_END: species

    // ANCHOR: transitions
    // A transition is the package's replacement for a reaction: it has inputs
    // whose sign says how they influence it, outputs that it sets, and the
    // logical formula that decides which level an output takes. The formula is
    // an ordinary MathML tree, so it is read the same way a kinetic law is.
    let transitions = model.transitions().get().expect("the model is qualitative");
    let transition = transitions.get(0);

    let inputs = transition
        .inputs()
        .get()
        .expect("the transition has inputs");
    let input: QualInput = inputs.get(0);
    assert_eq!(input.qualitative_species().get().to_string(), "s_Cro");
    assert_eq!(
        input.sign().get().map(|it| it.to_string()),
        Some("negative".into())
    );

    let outputs = transition
        .outputs()
        .get()
        .expect("the transition has outputs");
    assert_eq!(outputs.len(), 1);
    assert_eq!(
        outputs.get(0).qualitative_species().get().to_string(),
        "s_Cl"
    );

    // The list of function terms starts with the default term, which is the
    // level the output takes when no formula matches, and continues with one
    // term per case.
    let terms = transition.function_terms().get();
    let default: DefaultTerm = terms
        .get(0)
        .try_downcast()
        .expect("the default term is first");
    assert_eq!(default.result_level().get(), 0);

    for term in terms.iter().skip(1) {
        let function: FunctionTerm = term
            .try_downcast()
            .expect("every other term of the list is a function term");
        let formula = function.math_node();
        assert!(!formula.children().is_empty());
        println!("level {} if {}", function.result_level().get(), formula);
    }
    let _: AbstractTerm = terms.get(1);
    // ANCHOR_END: transitions

    assert!(document.validate().expect("no cancellation").is_empty());
}
