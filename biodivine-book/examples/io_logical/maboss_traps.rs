//! Book chapter "MaBoSS": the errors that name their offender, and the population models.
//!
//! Run with `cargo run --example io_logical_maboss_traps`. The assertions make this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_logical::maboss;
use biodivine_lib_io_maboss::{BndModel, MaBoSSModel};

fn main() {
    // ANCHOR: missing_parameter
    // The rates are the dynamics, so a rate the derivation cannot read stops the
    // conversion. `$k` has no value in the configuration: the error names the
    // parameter and the node whose rate holds it.
    let model = MaBoSSModel::read_parts([
        (
            "model.bnd".to_owned(),
            "node x { rate_up = $k; rate_down = 0; }\n".to_owned(),
        ),
        ("model.cfg".to_owned(), String::new()),
    ])
    .expect("the file parses")
    .into_value();
    let error = maboss::to_logical(&model).expect_err("the parameter has no value");
    let codes: Vec<&str> = error.entries().iter().map(|entry| entry.code()).collect();
    assert_eq!(codes, ["missing-parameter"]);
    let message = error.entries()[0].message();
    assert!(message.contains("$k"), "the error names the parameter");
    assert!(message.contains('x'), "the error names the node");

    // A rate whose sign is not a number in some state is the same story: `$k / $z`
    // with `$z = 0` is an infinity, and `rate_not_decidable` names it.
    let model = MaBoSSModel::read_parts([
        (
            "model.bnd".to_owned(),
            "node x { rate_up = $k / $z; rate_down = 0; }\n".to_owned(),
        ),
        ("model.cfg".to_owned(), "$k = 1;\n$z = 0;\n".to_owned()),
    ])
    .expect("the file parses")
    .into_value();
    let error = maboss::to_logical(&model).expect_err("the rate is not decidable");
    assert_eq!(
        error
            .entries()
            .iter()
            .map(|entry| entry.code())
            .collect::<Vec<_>>(),
        ["rate-not-decidable"]
    );
    // ANCHOR_END: missing_parameter

    // ANCHOR: population_model
    // A model of a *population* of cells — a `.bnd` file with `DIVISION { … }` or
    // `DEATH { … }` declarations, or a `#CELL(…)` reference — is a different
    // format: the reference implementation reads it with a different parser. The
    // reading recognizes the markers and refuses them, naming every one.
    let error = BndModel::parse("DIVISION { rate_up = 1; rate_down = 0; }\n")
        .expect_err("a population model is refused");
    let codes: Vec<&str> = error.diagnostics().iter().map(|it| it.code()).collect();
    assert!(codes.contains(&"population-model"), "got {codes:?}");
    // The same file reads as a configuration beside a network the same way: the
    // diagnostic comes out of `MaBoSSModel::read_parts` too.
    let error = MaBoSSModel::read_parts([(
        "model.bnd".to_owned(),
        "node x { logic = 1; }\nDIVISION { rate_up = 1; }\n".to_owned(),
    )])
    .expect_err("a population model is refused");
    assert!(
        error
            .diagnostics()
            .iter()
            .any(|it| it.code() == "population-model")
    );
    // ANCHOR_END: population_model

    println!("the errors name their offender, and the population models are refused");
}
