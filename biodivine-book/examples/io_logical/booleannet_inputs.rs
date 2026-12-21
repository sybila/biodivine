//! Book chapter BooleanNet: how inputs, ranks and random starts travel through the
//! common model.
//!
//! Run with `cargo run --example io_logical_booleannet_inputs`. The assertions are what
//! makes this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_booleannet::BooleannetModel;
use biodivine_lib_io_logical::{ConversionOptions, VariableName, booleannet};

/// A hand-written model: an input written the way this format writes one (as the
/// identity), a follower, a rank, and a random start.
// ANCHOR: model
const MODEL: &str = "\
# An input, its follower, a rank and a random start.
1: a* = a
b* = a
b = Random
";
// ANCHOR_END: model

fn main() {
    // ANCHOR: report
    // The common model holds no rank and no randomness: reading reports what it cannot
    // keep. The initial levels do travel — a `True` or `False` start becomes the
    // variable's initial level.
    let conversion = booleannet::to_logical(
        &BooleannetModel::parse(MODEL)
            .expect("the model parses")
            .into_value(),
    )
    .expect("the conversion succeeds");
    let codes: Vec<_> = conversion
        .report()
        .entries()
        .iter()
        .map(|entry| entry.code())
        .collect();
    assert_eq!(
        codes,
        [
            "rank-dropped",
            "initial-value-random-dropped",
            "comments-dropped",
        ]
    );
    // ANCHOR_END: report

    // ANCHOR: identity
    // The identity `a* = a` reads back as an update function that leaves `a` unchanged;
    // the explicit call turns such functions into inputs, which is how the format's
    // encoding of an input meets the common model's.
    let mut logical = conversion.into_value();
    let a = VariableName::new("a").unwrap();
    assert!(!logical.is_input(&a));
    logical.turn_identities_into_inputs();
    assert!(logical.is_input(&a));
    // ANCHOR_END: identity

    // ANCHOR: back
    // Writing back, the input is the identity again — every variable gets a rule, and
    // an input that nothing references is never dropped — while the rank and the random
    // start stay out, because the common model never held them.
    let written = booleannet::from_logical(&logical, &ConversionOptions::default())
        .expect("the conversion succeeds");
    assert_eq!(written.value().to_string(), "a* = a\nb* = a\n");
    // ANCHOR_END: back

    // ANCHOR: diagnostics
    // What this format refuses, and what it keeps with a complaint. A line that is not
    // a statement is an error, never skipped silently; the simulation triplet
    // `(concentration, decay, threshold)` is not part of the Boolean model; and a bare
    // number in a function is outside the grammar, which older readers accepted.
    let error = BooleannetModel::parse("a* = a\nb* b\n").expect_err("not a statement");
    let codes: Vec<_> = error.diagnostics().iter().map(|d| d.code()).collect();
    assert!(codes.contains(&"invalid-statement"));

    let error =
        BooleannetModel::parse("a* = (0.1, 0.2, 0.3)\n").expect_err("no triplet");
    let codes: Vec<_> = error.diagnostics().iter().map(|d| d.code()).collect();
    assert!(codes.contains(&"plde-triplet"));

    let parsed = BooleannetModel::parse("a* = 1\n").expect("the number parses");
    let warnings: Vec<_> = parsed.warnings().iter().map(|d| d.code()).collect();
    assert_eq!(warnings, ["number-outside-grammar"]);
    // ANCHOR_END: diagnostics

    println!("inputs, ranks and random starts all behave as documented");
}
