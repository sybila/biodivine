//! Book chapter ".bnet": names the target format cannot express.
//!
//! Run with `cargo run --example io_logical_bnet_renaming`. The assertions make this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_booleannet::BooleannetModel;
use biodivine_lib_io_logical::{ConversionOptions, Renaming, bnet, booleannet};

/// A BooleanNet model whose name `Ca2+c` the `.bnet` format cannot write: its grammar
/// allows ASCII letters, digits and underscores only.
// ANCHOR: model
const MODEL: &str = "\
A* = B
B* = Ca2+c and A
Ca2+c* = True
";
// ANCHOR_END: model

/// The common model of the example: BooleanNet keeps `Ca2+c` as written, and the common
/// model keeps it with it.
fn logical() -> biodivine_lib_io_logical::LogicalModel {
    let model = BooleannetModel::parse(MODEL)
        .expect("the model parses")
        .into_value();
    booleannet::to_logical(&model)
        .expect("a Boolean model with valid names converts")
        .into_value()
}

fn main() {
    // ANCHOR: refuse
    // By default a name the target cannot express is an error: the conversion refuses
    // rather than write text no reader of the format accepts.
    let error = bnet::from_logical(&logical(), &ConversionOptions::default())
        .expect_err("the name cannot be written");
    let codes: Vec<_> = error.entries().iter().map(|entry| entry.code()).collect();
    assert_eq!(codes, ["invalid-name"]);
    // ANCHOR_END: refuse

    // ANCHOR: rename
    // The renaming option rewrites the name injectively — no two variables collide
    // after the rewrite — and the report carries the whole old-to-new mapping.
    let options = ConversionOptions::default().with_renaming(Renaming::Allow);
    let conversion =
        bnet::from_logical(&logical(), &options).expect("the rewriting works");
    assert_eq!(
        conversion.value().to_string(),
        "targets, factors\nA, B\nB, Ca2_c & A\nCa2_c, 1\n"
    );

    let renamed: Vec<_> = conversion
        .report()
        .entries()
        .iter()
        .filter(|entry| entry.code() == "renamed")
        .collect();
    assert_eq!(renamed.len(), 1);
    assert_eq!(
        renamed[0].variable().map(|name| name.to_string()),
        Some("Ca2+c".to_string())
    );
    // ANCHOR_END: rename

    println!("the unexpressible name is refused by default and rewritten on request");
}
