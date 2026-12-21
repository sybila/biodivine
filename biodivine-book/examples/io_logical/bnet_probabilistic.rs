//! Book chapter ".bnet": probabilistic rules, temporal syntax, input encodings.
//!
//! Run with `cargo run --example io_logical_bnet_probabilistic`. The assertions make
//! this file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_aeon::AeonModel;
use biodivine_lib_io_bnet::BnetModel;
use biodivine_lib_io_logical::{ConversionOptions, VariableName, aeon, bnet};

/// A probabilistic network: the target `x` has two rules, each with a probability.
// ANCHOR: probabilistic
const PROBABILISTIC: &str = "\
targets, factors, probabilities
x, a, 0.7
x, !a, 0.3
y, x
";
// ANCHOR_END: probabilistic

fn main() {
    // ANCHOR: probabilistic-parse
    // A probabilistic network parses: the model keeps every rule of a target and its
    // probability, exactly as written.
    let model = BnetModel::parse(PROBABILISTIC)
        .expect("the model parses")
        .into_value();
    assert_eq!(model.rules_for(&"x".parse().unwrap()).count(), 2);
    let first = model.find_rule(&"x".parse().unwrap()).expect("one rule");
    assert_eq!(first.probability(), Some(0.7));
    // ANCHOR_END: probabilistic-parse

    // ANCHOR: probabilistic-refuse
    // The common model holds a single Boolean function per variable, so a
    // probability has no place in it, and a target with two rules has no single
    // function either: the conversion is refused, and the error names everything it
    // refuses.
    let error = bnet::to_logical(&model).expect_err("a probability has no place");
    let codes: Vec<_> = error.entries().iter().map(|entry| entry.code()).collect();
    assert_eq!(codes, ["probabilistic-model", "repeated-target"]);
    // ANCHOR_END: probabilistic-refuse

    // ANCHOR: temporal
    // The temporal syntax of the extended BoolNet format — time delays, temporal
    // iterators and the temporal operators — is not part of the truth-table format. It
    // is recognized and rejected with its own diagnostic, never misread.
    for text in [
        "targets, factors\nx, y[-1]\n",
        "targets, factors\nx, timeis(y, 1)\n",
    ] {
        let error = BnetModel::parse(text).expect_err("temporal syntax is refused");
        let codes: Vec<_> = error.diagnostics().iter().map(|d| d.code()).collect();
        assert_eq!(codes, ["temporal-syntax"]);
    }
    // ANCHOR_END: temporal

    // ANCHOR: outside-grammar
    // `=>` is outside the documented grammar, but older readers accepted it: it parses
    // with the warning `operator-outside-grammar` and is written back as it was read.
    let parsed = BnetModel::parse("targets, factors\nx, y => z\n")
        .expect("the model parses with a warning");
    let warnings: Vec<_> = parsed.warnings().iter().map(|d| d.code()).collect();
    assert_eq!(warnings, ["operator-outside-grammar"]);
    assert_eq!(parsed.value().to_string(), "targets, factors\nx, y => z\n");
    // ANCHOR_END: outside-grammar

    // ANCHOR: identity
    // The identity `a, a` reads back as an update function that leaves `a` unchanged;
    // the explicit call turns such functions into inputs, which is how the format's
    // encoding of an input meets the common model's.
    let logical = bnet::to_logical(
        &BnetModel::parse("targets, factors\na, a\nx, a\n")
            .expect("the model parses")
            .into_value(),
    )
    .expect("the conversion succeeds")
    .into_value();
    let mut logical = logical;
    let a = VariableName::new("a").unwrap();
    assert!(!logical.is_input(&a));
    logical.turn_identities_into_inputs();
    assert!(logical.is_input(&a));
    // ANCHOR_END: identity

    // ANCHOR: encoding
    // The same model — `a` is an input that regulates `x` — written by the two formats
    // with different encodings of an input. `.bnet` has no place for an input: every
    // target gets a rule, and the input is the identity `a, a`; the regulation has no
    // syntax either, and the report says it was dropped. `.aeon` writes the regulation
    // line, and leaves the input without a function.
    let logical = aeon::to_logical(
        &AeonModel::parse("a -> x\n$x: a\n")
            .expect("the model parses")
            .into_value(),
    )
    .expect("the conversion succeeds")
    .into_value();

    let options = ConversionOptions::default();
    let written = bnet::from_logical(&logical, &options).expect("converts");
    assert_eq!(
        written.value().to_string(),
        "targets, factors\na, a\nx, a\n"
    );
    let codes: Vec<_> = written
        .report()
        .entries()
        .iter()
        .map(|entry| entry.code())
        .collect();
    assert!(codes.contains(&"regulation-not-expressible"));

    let written = aeon::from_logical(&logical, &options).expect("converts");
    assert_eq!(written.value().to_string(), "a -> x\n$x: a\n");
    // ANCHOR_END: encoding

    println!("probabilities, temporal syntax and inputs all behave as documented");
}
