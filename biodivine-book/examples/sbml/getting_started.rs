//! Book chapter "What SBML is": a document, the lines that read it, and what the parse
//! gives you.
//!
//! Run with `cargo run --example sbml_getting_started`. The assertions are what makes this
//! file a test as well as an example: the book includes the regions of this file verbatim,
//! so a chapter cannot show code that no longer works.

use biodivine_lib_sbml::Sbml;
use biodivine_lib_sbml::core::SId;
use biodivine_lib_sbml::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlChildDefault,
};

/// A tiny model, so that the example does not depend on a file on disk.
// ANCHOR: model
const MODEL: &str = r#"
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment id="cell" constant="true" size="1"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="glucose" compartment="cell" initialConcentration="5"
               hasOnlySubstanceUnits="false" boundaryCondition="false"
               constant="false"/>
    </listOfSpecies>
  </model>
</sbml>
"#;
// ANCHOR_END: model

fn main() {
    // ANCHOR: read
    // Reading parses the XML and hands back the document element. It refuses a file
    // that is not well formed and a document with no root; a document that breaks a
    // rule of the specification still reads, and validation is what reports the rule.
    let document = Sbml::read_str(MODEL).expect("the document is well-formed XML");

    // The container reports what it declares. A *required* attribute reads as its value
    // (`get` panics on a document that violates the specification; `get_checked`
    // reports the problem instead).
    assert_eq!(document.level().get(), 3);
    assert_eq!(document.version().get(), 2);
    // ANCHOR_END: read

    // ANCHOR: inspect
    // The `model` child is optional (the specification allows a document without a
    // model), so the accessor returns an `Option`-like view.
    let model = document.model().get().expect("the document has a model");

    // A list of children is an `XmlList`: it has a length, indexing and iteration. The
    // list is optional too, so this one is created on demand.
    let species = model.species().get_or_create();
    assert_eq!(species.len(), 1);

    // The typed accessors read a value with the rules of the specification: an
    // identifier, a number, a boolean or an enumerated value. `get()` returns `None`
    // when the attribute is missing or does not convert.
    let glucose = species.get(0);
    assert_eq!(glucose.id().get(), SId::try_from("glucose").unwrap());
    assert_eq!(glucose.compartment().get(), SId::try_from("cell").unwrap());
    assert_eq!(glucose.initial_concentration().get(), Some(5.0));
    // ANCHOR_END: inspect

    println!(
        "{} species, in the compartment the document declares",
        species.len()
    );
}
