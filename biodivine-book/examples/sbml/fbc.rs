//! Book chapter "The packages in practice" and the constraint-based workflow: the flux bounds, the
//! objective and the gene products of a metabolic model.
//!
//! Run with `cargo run --example sbml_fbc`. The document is the package's own example
//! (`test-inputs/test-fbc/example_fbc.xml`), the minimal model that demonstrates several packages.

use biodivine_lib_sbml::Sbml;
use biodivine_lib_sbml::constraint::{
    FbcReaction, FbcSpecies, FbcType, FluxObjective, GeneProduct, Objective,
};
use biodivine_lib_sbml::core::Reaction;
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty,
    XmlSupertype,
};

/// The FBC package's own example, read from the crate's test inputs.
const MODEL: &str = "../biodivine-lib-sbml/test-inputs/test-fbc/example_fbc.xml";

fn main() {
    let document = Sbml::read_path(MODEL).expect("the document is well-formed XML");
    let model = document.model().get().expect("the document has a model");

    // ANCHOR: bounds
    // A flux bound is not a number: it is the identifier of a parameter of the model,
    // which is what lets a model state a bound once and use it on many reactions.
    let reaction: Reaction = model.reactions().get().expect("reactions").get(0);
    let bounded: FbcReaction = reaction.try_downcast().expect("an FBC model");
    let lower = bounded
        .lower_flux_bound()
        .get()
        .expect("the reaction is bounded");
    let upper = bounded
        .upper_flux_bound()
        .get()
        .expect("the reaction is bounded");

    let parameters = model.parameters().get().expect("the model has parameters");
    let value = |id: &str| {
        parameters
            .iter()
            .find(|it| it.id().get().as_str() == id)
            .and_then(|it| it.value().get())
    };
    assert_eq!(value(lower.as_str()), Some(0.0));
    assert_eq!(value(upper.as_str()), Some(f64::INFINITY));

    // The package also says what a species is made of, which is what makes a
    // stoichiometric matrix out of the reactions.
    let species: biodivine_lib_sbml::core::Species =
        model.species().get().expect("species").get(0);
    let chemistry: FbcSpecies = species.try_downcast().expect("an FBC model");
    assert!(chemistry.formula().get().is_some());
    assert_eq!(chemistry.charge().get(), Some(0));
    // ANCHOR_END: bounds

    // ANCHOR: objective
    // An objective says what the model is for: a direction, and a weighted sum of
    // reactions. A model may state several and say which one is active.
    let objectives = model.objectives().get().expect("objectives");
    let objective: Objective = objectives.get(0);
    assert_eq!(objective.bound_type().get(), FbcType::Maximize);
    assert_eq!(
        model.active_objective().map(String::from),
        Some(objective.id().get().to_string())
    );

    let fluxes = objective.flux_objectives().get();
    let flux: FluxObjective = fluxes.get(0);
    assert_eq!(flux.coefficient().get(), 1.0);
    assert_eq!(flux.reaction().get().to_string(), "ATPPROD");
    // ANCHOR_END: objective

    // ANCHOR: gene_products
    // A gene product is the gene a reaction depends on, and the association of a
    // reaction says how: a single gene, or a Boolean combination of genes that
    // stands for an enzyme complex or for alternatives.
    let products = model.gene_products().get().expect("gene products");
    let first: GeneProduct = products.get(0);
    assert_eq!(first.label().get(), "b3670");
    assert_eq!(first.id().get().to_string(), "g1");

    let association = bounded
        .gene_product_association()
        .get()
        .expect("the reaction is enabled by a gene");
    let reference = association
        .gene_product_ref()
        .get()
        .expect("one gene is enough here");
    assert_eq!(reference.gene_product().get().to_string(), "g1");
    assert_eq!(products.len(), 5);
    // ANCHOR_END: gene_products

    assert!(document.validate().expect("no cancellation").is_empty());
}
