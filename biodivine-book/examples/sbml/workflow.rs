//! The workflow chapters: one real model opened, walked, changed, saved, checked and repaired.
//!
//! Run with `cargo run --example sbml_workflow`. The document is a published epidemic model
//! (`biodivine-lib-sbml/test-inputs/Mukandavire2020.xml`), read from the crate's test inputs
//! instead of being built in this file, because a workflow starts from somebody else's file.

use std::path::PathBuf;

use biodivine_lib_sbml::Sbml;
use biodivine_lib_sbml::core::{SBase, SimpleSpeciesReference};
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlChildDefault,
    XmlWrapper,
};

/// The document every region of this file reads, relative to the book's root
/// directory (the directory `make test` runs in).
const MODEL: &str = "../biodivine-lib-sbml/test-inputs/Mukandavire2020.xml";

fn main() {
    // ANCHOR: open
    // A workflow starts with a file somebody else wrote. Reading it is one call,
    // and the first things worth knowing are which SBML it is and whether it has
    // the model you expect.
    let document = Sbml::read_path(MODEL).expect("the file is well-formed XML");
    assert_eq!(document.level().get(), 3);
    assert_eq!(document.version().get(), 2);

    let model = document.model().get().expect("the file has a model");
    println!(
        "{} compartment(s), {} species, {} reactions",
        model.compartments().get_or_create().len(),
        model.species().get_or_create().len(),
        model.reactions().get_or_create().len(),
    );
    // ANCHOR_END: open

    // ANCHOR: walk
    // What is in it: every species with the compartment it lives in and the value
    // it starts at, and every reaction with what it consumes and what it
    // produces.
    for species in model.species().get_or_create().iter() {
        println!(
            "{} in {}, starting at {:?}",
            species.id().get(),
            species.compartment().get(),
            species.initial_concentration().get(),
        );
    }

    for reaction in model.reactions().get_or_create().iter() {
        let reactants: Vec<String> = reaction
            .reactants()
            .get_or_create()
            .iter()
            .map(|it| it.species().get().to_string())
            .collect();
        let products: Vec<String> = reaction
            .products()
            .get_or_create()
            .iter()
            .map(|it| it.species().get().to_string())
            .collect();
        println!("{}: {reactants:?} -> {products:?}", reaction.id().get());
    }
    assert_eq!(model.species().get_or_create().len(), 4);
    assert_eq!(model.reactions().get_or_create().len(), 3);
    // ANCHOR_END: walk

    // ANCHOR: change
    // The value this workflow changes is the transmission rate of the model. An
    // accessor writes through to the document, so the change is in place and
    // nothing has to be rebuilt.
    let parameters = model.parameters().get_or_create();
    let beta = parameters
        .iter()
        .find(|it| it.id().get().as_str() == "beta")
        .expect("the model has a transmission rate");
    assert_eq!(beta.value().get(), Some(1.3));
    beta.value().set_some(&2.0);
    assert_eq!(beta.value().get(), Some(2.0));
    // ANCHOR_END: change

    // ANCHOR: save
    // Writing the document to a file and reading the file back is what proves the
    // change survived. Everything the library does not interpret, such as the
    // notes of the model, is still there.
    let path: PathBuf = std::env::temp_dir().join("biodivine-book-workflow.sbml");
    document
        .write_path(path.to_str().unwrap())
        .expect("the document can be written");

    let reloaded =
        Sbml::read_path(path.to_str().unwrap()).expect("the file we wrote reads back");
    let value = reloaded
        .model()
        .get()
        .expect("the file has a model")
        .parameters()
        .get_or_create()
        .iter()
        .find(|it| it.id().get().as_str() == "beta")
        .and_then(|it| it.value().get());
    assert_eq!(value, Some(2.0));
    assert!(reloaded.model().get().unwrap().notes().get().is_some());
    std::fs::remove_file(&path).expect("the temporary file can be removed");
    // ANCHOR_END: save

    // ANCHOR: check
    // A colleague's tool refuses the file, so it is validated. The report names
    // the rule, the element and the reason, and it also says which parts of the
    // document were not walked.
    let issues = document
        .validate()
        .expect("no cancellation trigger is registered");
    for issue in &issues {
        println!("{}: {}", issue.rule(), issue.message());
    }

    // The cause is an attribute Level 3 Version 2 does not have: `fast` existed
    // in Level 2, and the model still carries it on all three of its reactions.
    // Every object of the document was still walked, which is what the absence of
    // a `not-validated` note in the report says.
    let unknown: Vec<&str> = issues
        .iter()
        .filter(|it| it.rule() == "21110")
        .map(|it| it.message())
        .collect();
    assert_eq!(unknown.len(), 3);
    assert_eq!(issues.iter().filter(|it| it.is_not_validated()).count(), 0);
    assert_eq!(issues.len(), 4);
    // ANCHOR_END: check

    // ANCHOR: repair
    // The repair is an edit with the XML layer, because the attribute is not part
    // of the version the document declares: an attribute no rule allows has no
    // accessor to remove it.
    for reaction in model.reactions().get_or_create().iter() {
        let element = reaction.xml_element();
        let name = element
            .attributes()
            .into_keys()
            .find(|it| it.local_name_str() == "fast")
            .expect("the reaction carries the attribute");
        element.element().remove_attribute(&name);
    }

    let issues = document
        .validate()
        .expect("no cancellation trigger is registered");
    // The three errors and the three "not validated" notes are gone. What is left
    // is the library lint about the render package, which the document declares
    // and this library does not type.
    assert!(!issues.iter().any(|it| it.rule() == "21110"));
    assert_eq!(issues.iter().filter(|it| it.is_not_validated()).count(), 0);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].rule(), "unmodelled-package");
    // ANCHOR_END: repair
}
