//! Book chapter "Introduction": what a conversion report and a parse failure carry.
//!
//! Run with `cargo run --example io_logical_reports_and_diagnostics`. The assertions
//! are what makes this file a test as well as an example: the book includes the
//! regions of this file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_aeon::AeonModel;
use biodivine_lib_io_logical::{ConversionOptions, aeon, bnet};

/// The model of the first example, whose content `.bnet` cannot hold in full: a comment and
/// two regulations.
const MODEL: &str = "\
# A small chain: a input, b follows a, c follows b.
a -> b
b -> c
$b: a
$c: !b
";

/// A model with two mistakes on two different lines.
// ANCHOR: broken
const BROKEN: &str = "\
a -> b
$1: x
b - b ->
";
// ANCHOR_END: broken

fn main() {
    // ANCHOR: report
    // A conversion that succeeds returns a report of everything it dropped or
    // rewrote. Each entry carries a stable code (in kebab-case, listed in the crate
    // documentation), the variable it is about when there is one, and a message that
    // says what happened. Converting between two file formats is a chain of two
    // steps, and the entries of both steps belong to the report.
    let parsed = AeonModel::parse(MODEL).expect("the model parses");
    let first = aeon::to_logical(parsed.value()).expect("the conversion succeeds");
    let logical = first.value().clone();
    let mut entries = first.into_report().entries().to_vec();
    let conversion = bnet::from_logical(&logical, &ConversionOptions::default())
        .expect("the conversion succeeds");
    entries.extend(conversion.report().entries().iter().cloned());
    for entry in &entries {
        let variable = entry
            .variable()
            .map(ToString::to_string)
            .unwrap_or_else(|| "-".to_string());
        println!("{} {variable} {}", entry.code(), entry.message());
    }

    // The comment is not part of the common model, so reading into it drops it.
    let codes: Vec<&str> = entries.iter().map(|entry| entry.code()).collect();
    assert!(codes.contains(&"comments-dropped"));
    // `.bnet` has no syntax for a regulation, so each one is dropped — and each one
    // is reported, because nothing may be lost silently.
    assert_eq!(
        codes
            .iter()
            .filter(|code| **code == "regulation-not-expressible")
            .count(),
        2
    );
    // ANCHOR_END: report

    // ANCHOR: diagnostics
    // A parse that fails returns every problem the parser found, not just the first:
    // the parser recovers at the next line and keeps going. Each diagnostic carries
    // its code, its message and the line and column where the problem is.
    let error = AeonModel::parse(BROKEN).expect_err("the model does not parse");
    for diagnostic in error.diagnostics() {
        println!(
            "line {} column {}: {} {}",
            diagnostic.position().line(),
            diagnostic.position().column(),
            diagnostic.code(),
            diagnostic.message()
        );
    }
    let codes: Vec<&str> = error
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.code())
        .collect();
    assert!(codes.contains(&"constant-name"));
    assert!(codes.contains(&"invalid-regulation"));
    // ANCHOR_END: diagnostics
}
