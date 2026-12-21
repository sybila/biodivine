//! Book chapter "Working with BMA models": reading a BMA model and writing it back.
//!
//! Run with `cargo run --example io_bma_reading`. The assertions are what makes this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_bma::{BmaModel, RelationshipType};

/// The chapter's model, in the BMA JSON format: `a` follows `b`, `b` sits one level
/// above `a`, both with the levels `0`, `1` and `2`, and `c` is a Boolean copy of `a`.
/// Every variable carries a formula — the BMA format has no inputs — and every
/// reference in a formula is a declared relationship.
// ANCHOR: model
const MODEL: &str = r#"{"Model": {"Name": "demo", "Variables": [
    {"Name": "a", "Id": 1, "RangeFrom": 0, "RangeTo": 2, "Formula": "min(2, var(2))"},
    {"Name": "b", "Id": 2, "RangeFrom": 0, "RangeTo": 2,
     "Formula": "min(2, 1 + var(1))"},
    {"Name": "c", "Id": 3, "RangeFrom": 0, "RangeTo": 1, "Formula": "min(1, var(1))"}],
  "Relationships": [
    {"Id": 1, "FromVariable": 1, "ToVariable": 2, "Type": "Activator"},
    {"Id": 2, "FromVariable": 2, "ToVariable": 1, "Type": "Activator"},
    {"Id": 3, "FromVariable": 1, "ToVariable": 3, "Type": "Activator"}]},
  "Layout": {}}"#;
// ANCHOR_END: model

fn main() {
    // ANCHOR: read
    let model = BmaModel::from_json_string(MODEL).expect("the document reads");

    // The network holds the variables and the relationships. A variable gives its id,
    // its name, its level range and its formula as text.
    let network = model.network();
    assert_eq!(network.name(), "demo");
    let names: Vec<&str> = network.variables().iter().map(|v| v.name()).collect();
    assert_eq!(names, ["a", "b", "c"]);
    let a = network.find_variable(1).expect("the variable is there");
    assert_eq!(a.range(), (0, 2));
    assert_eq!(a.max_level(), 2);
    assert_eq!(a.formula_string(), "min(2, var(2))");

    // A relationship gives its endpoints and its type.
    let relationship = &network.relationships()[0];
    assert_eq!(relationship.source(), 1);
    assert_eq!(relationship.target(), 2);
    assert_eq!(
        relationship.relationship_type(),
        RelationshipType::Activator
    );

    // The model answers whether it is Boolean and what its highest level is.
    assert!(!model.is_boolean());
    assert_eq!(model.max_variable_level(), 2);
    // ANCHOR_END: read

    // ANCHOR: round_trip
    // The JSON round trip is exact: reading what was written gives an equal model.
    let json = model.to_json_string_pretty().expect("the model writes");
    assert_eq!(
        BmaModel::from_json_string(&json).expect("it reads back"),
        model
    );

    // The XML round trip is not: the XML format stores the layout of a variable
    // inside the variable element, so it cannot say "this variable has no layout
    // entry" — reading an XML document fabricates a default layout entry for every
    // variable. The network part is always equal; the layout of the model read back
    // holds an entry per variable.
    let xml = model.to_xml_string().expect("the model writes");
    let again = BmaModel::from_xml_string(&xml).expect("it reads back");
    assert_eq!(again.network(), network);
    assert_eq!(again.layout().variables().len(), network.variables().len());
    assert_ne!(again, model);

    // `xml_expressiveness_issues` reports the parts of the model the XML format
    // cannot express: a layout description, a layout name that differs from the
    // network name, a metadata key XML does not know. This model has none of them.
    assert!(model.xml_expressiveness_issues().is_empty());
    // ANCHOR_END: round_trip
}
