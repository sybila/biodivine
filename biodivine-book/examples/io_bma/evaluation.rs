//! Book chapter "Working with BMA models": evaluating a model's function table.
//!
//! Run with `cargo run --example io_bma_evaluation`. The assertions are what makes this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.

use std::collections::BTreeMap;

use biodivine_lib_io_bma::{BmaModel, update_function::EvaluationError};

/// The chapter's model (as in the `reading` example): `a` follows `b`, `b` sits one
/// level above `a`, both with the levels `0`, `1` and `2`, and `c` is a Boolean copy
/// of `a` whose range is smaller than `a`'s — the normalization below.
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

fn main() {
    let model = BmaModel::from_json_string(MODEL).expect("the document reads");
    let network = model.network();

    // ANCHOR: evaluate
    // The update of a variable is its formula evaluated in a state: a valuation maps
    // variable ids to levels, and the result is the level the variable takes next.
    let mut state = BTreeMap::new();
    state.insert(2, 2);
    assert_eq!(network.evaluate(1, &state).expect("a follows b"), 2);
    state.clear();
    state.insert(1, 0);
    assert_eq!(network.evaluate(2, &state).expect("b follows a"), 1);
    state.insert(1, 2);
    assert_eq!(network.evaluate(2, &state).expect("b follows a"), 2);

    // A valuation that lacks a value the formula needs is an error that names it.
    let missing = network
        .evaluate(1, &BTreeMap::new())
        .expect_err("the valuation lacks b");
    assert!(matches!(
        missing,
        EvaluationError::MissingInput { var_id: 2 }
    ));
    // ANCHOR_END: evaluate

    // ANCHOR: normalize
    // The levels are normalized before the formula sees them: a level of one variable
    // is mapped from its range into the range of the evaluated variable, and the
    // result is rounded and truncated into that range. `c` has the levels `0` and `1`
    // and reads `a`, which has the levels `0`, `1` and `2`: `a` at level `2` is `1`
    // for `c`, and `a` at level `1` is halfway — `0.5` — which BMA's rounding sends
    // to `1`.
    let mut state = BTreeMap::new();
    state.insert(1, 2);
    assert_eq!(network.evaluate(3, &state).expect("c copies a"), 1);
    state.insert(1, 1);
    assert_eq!(
        network
            .evaluate(3, &state)
            .expect("0.5 rounds away from zero"),
        1
    );
    state.insert(1, 0);
    assert_eq!(network.evaluate(3, &state).expect("c copies a"), 0);
    // ANCHOR_END: normalize

    // ANCHOR: table
    // The whole function table of a variable is every combination of the levels of
    // its declared regulators, with the level each combination selects: three
    // regulators' values for `a` (only `b`), one row each.
    let table = network.build_function_table(1).expect("the table builds");
    assert_eq!(
        table,
        vec![
            (BTreeMap::from([(2, 0)]), 0),
            (BTreeMap::from([(2, 1)]), 1),
            (BTreeMap::from([(2, 2)]), 2),
        ]
    );
    // ANCHOR_END: table
}
