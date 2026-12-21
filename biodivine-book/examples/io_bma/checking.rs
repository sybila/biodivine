//! Book chapter "Working with BMA models": checking a model.
//!
//! Run with `cargo run --example io_bma_checking`. The assertions are what makes this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_bma::{BmaModel, Validation};

/// The model of the `reading` example: valid, down to every formula reference being a
/// declared relationship and every declared relationship agreeing with the monotonicity
/// of the formulas.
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

/// The same shape with three problems: a formula the parser cannot read, a level range
/// that is not an interval, and a formula whose reference the model does not define.
const BROKEN: &str = r#"{"Model": {"Name": "broken", "Variables": [
    {"Name": "a", "Id": 1, "RangeFrom": 0, "RangeTo": 2, "Formula": "1 +"},
    {"Name": "b", "Id": 2, "RangeFrom": 3, "RangeTo": 1, "Formula": "var(9)"}],
  "Relationships": []},
  "Layout": {}}"#;

fn main() {
    // ANCHOR: check
    let model = BmaModel::from_json_string(MODEL).expect("the document reads");

    // `validate` checks the whole model at once and reports every problem, not the
    // first one: invalid ids and level ranges, formulas the parser refused or that
    // reference variables the model does not declare as regulators, relationships that
    // disagree with the monotonicity of the formulas, and function tables that cannot
    // be built (a division by zero, say). An empty result means the model is sound.
    assert!(model.validate().is_ok());

    // A broken formula does not stop the reading — a model read from a file holds what
    // the file says, broken formula included — so the check is where these problems
    // surface. The reading succeeds, and `validate` returns all three errors together,
    // each naming the variable id it is about.
    let broken = BmaModel::from_json_string(BROKEN).expect("the document reads");
    let errors = broken.validate().expect_err("the model has problems");
    assert_eq!(errors.len(), 3);
    let messages: Vec<String> = errors.iter().map(|error| error.to_string()).collect();
    assert!(messages.iter().any(|m| m.contains("must be an interval")));
    assert!(messages.iter().any(|m| m.contains("does not exist")));
    assert!(messages.iter().any(|m| m.contains("Variable id: `1`")));
    // ANCHOR_END: check
}
