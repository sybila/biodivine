//! Book chapter "Working with BMA models": converting between BMA and the common
//! model.
//!
//! Run with `cargo run --example io_bma_conversion`. The assertions are what makes this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.

use std::collections::BTreeMap;

use biodivine_lib_io_bma::BmaModel;
use biodivine_lib_io_logical::bma::{self, BmaImportOptions};
use biodivine_lib_io_logical::{ConversionOptions, Level, Sign, VariableName};

/// The chapter's model (as in the `reading` example).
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

/// A model whose variables start at level `1` instead of `0`: the import shifts
/// their levels down and reports every shift.
const SHIFTED: &str = r#"{"Model": {"Name": "", "Variables": [
    {"Name": "p", "Id": 1, "RangeFrom": 1, "RangeTo": 2, "Formula": "min(2, var(2))"},
    {"Name": "q", "Id": 2, "RangeFrom": 1, "RangeTo": 2, "Formula": "min(2, var(1))"}],
  "Relationships": [
    {"Id": 1, "FromVariable": 1, "ToVariable": 2, "Type": "Activator"},
    {"Id": 2, "FromVariable": 2, "ToVariable": 1, "Type": "Activator"}]},
  "Layout": {}}"#;

/// A model whose formula evaluation would enumerate more rows than the limit allows:
/// `r` mentions `p` and `q`, five levels each, so its table has 25 rows.
const WIDE: &str = r#"{"Model": {"Name": "", "Variables": [
    {"Name": "p", "Id": 1, "RangeFrom": 0, "RangeTo": 4, "Formula": "min(4, var(2))"},
    {"Name": "q", "Id": 2, "RangeFrom": 0, "RangeTo": 4, "Formula": "min(4, var(1))"},
    {"Name": "r", "Id": 3, "RangeFrom": 0, "RangeTo": 4,
     "Formula": "min(4, var(1) + var(2))"}],
  "Relationships": [
    {"Id": 1, "FromVariable": 1, "ToVariable": 3, "Type": "Activator"},
    {"Id": 2, "FromVariable": 2, "ToVariable": 3, "Type": "Activator"}]},
  "Layout": {}}"#;

fn main() {
    let model = BmaModel::from_json_string(MODEL).expect("the document reads");

    // ANCHOR: import
    // The reading evaluates every formula and reads the result as the terms of an
    // update function: one term per level, its condition the combinations that
    // select that level. `a` follows `b`: level `2` while `b >= 2`, level `1` while
    // `b >= 1`, and `0` otherwise.
    let conversion = bma::to_logical(&model).expect("the model converts");
    let logical = conversion.value();
    let names: Vec<String> = logical
        .variables()
        .iter()
        .map(|variable| variable.identifier().to_string())
        .collect();
    assert_eq!(names, ["a", "b", "c"]);
    let a = logical
        .find_variable(&VariableName::new("a").unwrap())
        .expect("the variable is there");
    assert_eq!(a.max_level(), Level::new(2));
    let terms = a.update_function().terms().expect("a has a function");
    assert_eq!(terms.len(), 2);

    // The relationships become regulations, activators positive.
    assert_eq!(logical.regulations().len(), 3);
    assert!(
        logical
            .regulations()
            .iter()
            .all(|regulation| regulation.sign() == Sign::Positive)
    );

    // The report holds what the reading dropped or rewrote: the common model has no
    // place for the model's name, and it says so for every variable whose range
    // holds more than two values — BMA moves one level per step, the common model's
    // function may select any level.
    let codes: Vec<&str> = conversion
        .report()
        .entries()
        .iter()
        .map(|entry| entry.code())
        .collect();
    assert!(codes.contains(&"model-name-dropped"));
    let stepped: Vec<String> = conversion
        .report()
        .entries()
        .iter()
        .filter(|entry| entry.code() == "one-level-per-step")
        .filter_map(|entry| entry.variable())
        .map(VariableName::to_string)
        .collect();
    assert_eq!(stepped, ["a", "b"]);
    // ANCHOR_END: import

    // ANCHOR: shift
    // A range that does not start at `0` is shifted: the variable keeps its levels,
    // shifted down, and the report records every shift.
    let shifted = BmaModel::from_json_string(SHIFTED).expect("the document reads");
    let conversion = bma::to_logical(&shifted).expect("the model converts");
    let p = conversion
        .value()
        .find_variable(&VariableName::new("p").unwrap())
        .expect("the variable is there");
    assert_eq!(p.max_level(), Level::new(1));
    assert!(
        conversion
            .report()
            .entries()
            .iter()
            .any(|entry| entry.code() == "range-shifted"
                && entry.variable().map(VariableName::to_string)
                    == Some("p".to_string()))
    );
    // ANCHOR_END: shift

    // ANCHOR: limit
    // Reading a formula enumerates the combinations of the levels of the variables it
    // mentions. The enumeration has a limit — by default 65,536 rows — and a table
    // above it is an error that names the size, not a memory use out of proportion to
    // the input.
    let wide = BmaModel::from_json_string(WIDE).expect("the document reads");
    let options = BmaImportOptions::new().with_table_size_limit(10);
    let refused =
        bma::to_logical_with(&wide, &options).expect_err("the table is too large");
    assert_eq!(refused.entries()[0].code(), "function-table-too-large");
    assert_eq!(
        refused.entries()[0].variable().map(VariableName::to_string),
        Some("r".to_string())
    );
    assert!(refused.entries()[0].message().contains("25 rows"));
    // ANCHOR_END: limit

    // ANCHOR: export
    // The writing turns every variable into one with the range `0..=maximum level`
    // and an arithmetic formula that evaluates to its selected level, and every
    // regulation into a relationship. The report says what the writing dropped — and
    // that the format moves one level per step, for the same variables as above.
    let written = bma::from_logical(logical, &ConversionOptions::default())
        .expect("the model converts")
        .into_value();
    let json = written.to_json_string_pretty().expect("it writes");
    let again = BmaModel::from_json_string(&json).expect("it reads back");

    // The dynamics survive: in every state of the small model, every variable takes
    // the level it took in the original model.
    let original = model.network();
    let written_network = again.network();
    let id = |network: &biodivine_lib_io_bma::BmaNetwork, name: &str| {
        network
            .variables()
            .iter()
            .find(|variable| variable.name() == name)
            .map(|variable| variable.id())
            .expect("the variable is there")
    };
    for a_level in 0..=2 {
        for b_level in 0..=2 {
            for c_level in 0..=1 {
                // The valuations key on the ids of the network they evaluate: the
                // original model's ids are 1, 2, 3, and the written model's are 0,
                // 1, 2, in the order of the variables.
                let mut original_state = BTreeMap::new();
                original_state.insert(id(original, "a"), a_level);
                original_state.insert(id(original, "b"), b_level);
                original_state.insert(id(original, "c"), c_level);
                let mut written_state = BTreeMap::new();
                written_state.insert(id(written_network, "a"), a_level);
                written_state.insert(id(written_network, "b"), b_level);
                written_state.insert(id(written_network, "c"), c_level);
                for name in ["a", "b", "c"] {
                    assert_eq!(
                        original
                            .evaluate(id(original, name), &original_state)
                            .expect("it evaluates"),
                        written_network
                            .evaluate(id(written_network, name), &written_state)
                            .expect("it evaluates"),
                        "the state ({a_level}, {b_level}, {c_level}), variable {name}"
                    );
                }
            }
        }
    }
    // ANCHOR_END: export
}
