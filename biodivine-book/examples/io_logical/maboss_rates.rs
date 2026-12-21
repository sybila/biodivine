//! Book chapter "MaBoSS": reading, editing and writing a small rate-driven model.
//!
//! Run with `cargo run --example io_logical_maboss_rates`. The assertions make this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.
//!
//! The model is a hand-written two-node network: `x` is driven by its rates only —
//! its `logic` attribute disagrees with them — and `y` follows `x` through its rates.

use std::str::FromStr;

use biodivine_lib_io_core::parse_expression;
use biodivine_lib_io_logical::{UpdateFunction, VariableName, maboss};
use biodivine_lib_io_maboss::{
    Attribute, BndModel, DerivationOptions, LogicComparison, MaBoSSModel,
    ParameterValues, dialect,
};

/// The fixture: a `.bnd` network and its `.cfg` configuration.
const NETWORK: &str = "examples/io_logical/fixtures/maboss_two_nodes.bnd";
const CONFIG: &str = "examples/io_logical/fixtures/maboss_two_nodes.cfg";

/// The model as `(file name, text)` pairs, read from the fixture files.
fn fixture_parts() -> Vec<(String, String)> {
    vec![
        (
            "maboss_two_nodes.bnd".to_owned(),
            std::fs::read_to_string(NETWORK).expect("the fixture"),
        ),
        (
            "maboss_two_nodes.cfg".to_owned(),
            std::fs::read_to_string(CONFIG).expect("the fixture"),
        ),
    ]
}

fn main() {
    // ANCHOR: read
    // A MaBoSS model is a `.bnd` file — the network, with every node's attributes —
    // beside any number of `.cfg` files. `read_parts` takes the parts as
    // `(file name, text)` pairs; the name decides which a part is.
    let parsed = MaBoSSModel::read_parts(fixture_parts()).expect("a valid model");
    assert!(parsed.warnings().is_empty());
    let model = parsed.into_value();

    // Every node is a declaration with attributes: `logic`, the two rates, and
    // whatever else the file gives them.
    let network = model.network();
    let x = network.find_node("x").expect("the network declares x");
    let logic = x.attribute("logic").expect("x has a logic attribute");
    assert_eq!(
        dialect()
            .print_expression(logic.value().as_expression().expect("an expression"),),
        "0"
    );
    let names: Vec<&str> = network.nodes().map(|node| node.name()).collect();
    assert_eq!(names, ["x", "y"]);

    // **The rates define the dynamics, not the `logic` attribute.** With the parameter
    // values of the configuration, `derive_functions` derives the Boolean function of
    // every node from its rates: `(!x & rate_up > 0) | (x & !(rate_down > 0))`. For
    // `x`, `$k = 1` makes `rate_up > 0` and `rate_down > 0` both true: the derived
    // function is `!x`.
    let values =
        ParameterValues::from_config(model.configs()[0].config()).expect("the values");
    let derivation = network
        .derive_functions(&values, &DerivationOptions::new())
        .expect("the rates decide");
    let derived_x = derivation.find("x").expect("x");
    // The printer leaves out the parentheses the precedence makes redundant.
    assert_eq!(
        dialect().print_expression(derived_x.function()),
        "!x & 1 > 0 | x & !(1 > 0)"
    );
    // The `logic` attribute of `x` says `0`, so it disagrees with the derived `!x`.
    assert_eq!(derived_x.logic_comparison(), LogicComparison::Disagrees);
    // `y` reads its rates from its own `logic`, and the two agree.
    assert_eq!(
        derivation.find("y").expect("y").logic_comparison(),
        LogicComparison::Agrees
    );
    // ANCHOR_END: read

    // ANCHOR: edit
    // Editing works on the network directly: an attribute of a node is replaced or
    // added in place, and the node keeps its place in the file. The natural way to
    // build a rate expression is to parse one and clone the parsed expression out.
    let mut model = model;
    let expression = |text: &str| {
        parse_expression(&dialect(), text)
            .expect("a valid expression")
            .into_value()
    };
    let x = model.network_mut().node_mut("x").expect("x");
    // Make the `logic` attribute say what the rates derive: `!x`.
    x.set_attribute(Attribute::expression("logic", expression("!x")));

    let values =
        ParameterValues::from_config(model.configs()[0].config()).expect("the values");
    let derivation = model
        .network()
        .derive_functions(&values, &DerivationOptions::new())
        .expect("the rates decide");
    assert_eq!(
        derivation.find("x").expect("x").logic_comparison(),
        LogicComparison::Agrees
    );
    // ANCHOR_END: edit

    // ANCHOR: write
    // `write_parts` gives the parts back under the names they were read with, and
    // reading them again gives an equal model: only whitespace and the spelling of
    // equivalent operators are lost.
    let parts = model.write_parts();
    let names: Vec<&str> = parts.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["maboss_two_nodes.bnd", "maboss_two_nodes.cfg"]);
    let again =
        MaBoSSModel::read_parts(parts.clone()).expect("the written model parses");
    assert_eq!(again.into_value(), model);
    // The network alone also has a text form that parses on its own.
    let text = model.network().to_string();
    assert!(text.contains("node y"));
    assert!(BndModel::from_str(&text).is_ok());
    // ANCHOR_END: write

    // The conversion runs here as well, so the assertions of the chapter's
    // Conversion section are exercised by `cargo test` as well as by pytest. It
    // reads the fixture again, unedited: the rates win, the loss of the rates is a
    // report entry per node, and the disagreement of the `logic` attribute is a
    // report entry of its own.
    let model = MaBoSSModel::read_parts(fixture_parts())
        .expect("a valid model")
        .into_value();
    let conversion = maboss::to_logical(&model).expect("the model converts");
    let reported: Vec<&str> = conversion
        .report()
        .entries()
        .iter()
        .map(|entry| entry.code())
        .collect();
    assert_eq!(
        reported
            .iter()
            .filter(|code| **code == "rates-dropped")
            .count(),
        2,
        "one entry per node whose dynamics come from the rates"
    );
    assert_eq!(
        reported
            .iter()
            .filter(|code| **code == "logic-disagrees")
            .count(),
        1,
        "only `x` disagrees; the rates win"
    );
    assert!(reported.contains(&"config-content-dropped"));
    let x = conversion
        .value()
        .find_variable(&VariableName::new("x").expect("a valid name"))
        .expect("x");
    match x.update_function() {
        UpdateFunction::Specified { default_level, .. } => {
            // The derived `!x` selects level 1 exactly when `x` is 0; the default is 0.
            assert_eq!(default_level.value(), 0);
        }
        UpdateFunction::Unknown => panic!("x has rates"),
    }

    println!("the rate-driven model reads, edits, writes and converts");
}
