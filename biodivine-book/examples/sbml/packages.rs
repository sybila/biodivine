//! Book chapter "The packages in practice": one use case for each of the packages a model is most
//! likely to be written in, other than FBC and qual, which have files of their own.
//!
//! Run with `cargo run --example sbml_packages`. Every region reads a real document from the
//! crate's test inputs, and each is a different model, because the packages are independent.

use biodivine_lib_sbml::Sbml;
use biodivine_lib_sbml::comp::ModelDefinition;
use biodivine_lib_sbml::core::{SBase, Species};
use biodivine_lib_sbml::groups::{Group, GroupKind};
use biodivine_lib_sbml::layout::{Layout, SpeciesGlyph};
use biodivine_lib_sbml::multi::{MultiSpeciesType, SpeciesFeature};
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty,
    XmlSubtype, XmlSupertype,
};

/// The test inputs of the crate, relative to the book's root directory.
const INPUTS: &str = "../biodivine-lib-sbml/test-inputs";

fn main() {
    composition();
    multistate();
    diagram();
    grouping();
}

/// Hierarchical Model Composition: a model assembled from definitions of other
/// models.
fn composition() {
    // ANCHOR: comp
    // A composed document holds its model definitions beside the model, and its
    // submodels instantiate them: a submodel names a definition by identifier,
    // and the definition holds the content that the submodel brings in.
    let path = format!("{INPUTS}/comp/comp-example1.xml");
    let document = Sbml::read_path(&path).expect("the document is well-formed XML");
    let definitions = document.model_definitions().get().expect("definitions");
    let model = document.model().get().expect("a model");
    let submodels = model.submodels().get().expect("submodels");
    assert_eq!(submodels.len(), 2);

    let definition_id = submodels.get(0).model_ref().get();
    let definition: ModelDefinition = definitions
        .iter()
        .find(|it| it.id().get() == Some(definition_id.clone()))
        .expect("the submodel names a definition of this document");
    // The content of a definition is the content of a model.
    let content = definition.upcast();
    assert_eq!(content.species().get().expect("species").len(), 4);
    // ANCHOR_END: comp
}

/// Multi-state and multicompartment species: one species whose parts are in
/// different states.
fn multistate() {
    // ANCHOR: multi
    // A species of a multi model is a *structure*: its type says which
    // components it has, and its features say which state each of them is in.
    // The species below is one receptor with two binding sites, one
    // unphosphorylated and one phosphorylated.
    let path = format!("{INPUTS}/multi/composed-species.sbml");
    let document = Sbml::read_path(&path).expect("the document is well-formed XML");
    let model = document.model().get().expect("a model");
    let receptor: Species = model
        .species()
        .get()
        .expect("species")
        .iter()
        .find(|it| it.id().get().as_str() == "receptor_U_P")
        .expect("the model has the receptor");

    let features: Vec<SpeciesFeature> = receptor
        .species_features()
        .get()
        .expect("the species states its features")
        .iter()
        .filter_map(|it| it.try_downcast())
        .collect();
    assert_eq!(features.len(), 2);
    assert_eq!(features[0].species_feature_type().get().as_str(), "phospho");

    // The type of the species is where its structure is stated: the components
    // it is built from.
    let type_id = receptor
        .species_type()
        .get()
        .expect("the species has a type");
    let composed: MultiSpeciesType = model
        .species_types()
        .get()
        .expect("types")
        .iter()
        .find(|it| it.id().get() == type_id)
        .expect("the model states the type")
        .downcast();
    assert_eq!(
        composed
            .upcast()
            .species_type_instances()
            .get()
            .expect("components")
            .len(),
        2
    );
    // ANCHOR_END: multi
}

/// Layout: the diagram of a model, stored beside the model itself.
fn diagram() {
    // ANCHOR: layout
    // A layout is a canvas with glyphs on it: one per compartment, species and
    // reaction, each with a position and a size, and each pointing at the
    // object it draws. Nothing in a layout changes what the model computes.
    let path = format!("{INPUTS}/test-layout/layout_example.xml");
    let document = Sbml::read_path(&path).expect("the document is well-formed XML");
    let model = document.model().get().expect("a model");
    let layout: Layout = model
        .layouts()
        .get()
        .expect("the model has a diagram")
        .get(0);

    let canvas = layout.dimensions().get();
    assert!(canvas.width().get() > 0.0);
    let glyph: SpeciesGlyph = layout.species_glyphs().get().expect("glyphs").get(0);
    assert!(glyph.species().get().is_some());
    let position = glyph.bounding_box().get().expect("a box").position().get();
    println!(
        "{} at ({}, {}) on a {} by {} canvas",
        glyph.species().get().unwrap(),
        position.x().get(),
        position.y().get(),
        canvas.width().get(),
        canvas.height().get(),
    );
    // ANCHOR_END: layout
}

/// Groups: the statement that a set of components belong together.
fn grouping() {
    // ANCHOR: groups
    // A group is a named set of components, and its kind says what the set
    // means: a classification, a partonomy, or one of the other relations the
    // package defines. Its members are references, so a group never owns what
    // it groups.
    let path = format!("{INPUTS}/groups/groups_example1.xml");
    let document = Sbml::read_path(&path).expect("the document is well-formed XML");
    let model = document.model().get().expect("a model");
    let group: Group = model.groups().get().expect("one group").get(0);
    assert_eq!(group.kind().get(), GroupKind::Classification);

    let members: Vec<String> = group
        .members()
        .get()
        .expect("the group names its members")
        .iter()
        .filter_map(|it| it.id_ref().get().map(String::from))
        .collect();
    assert_eq!(members, vec!["ATPc".to_string(), "ATPm".to_string()]);
    // ANCHOR_END: groups
}
