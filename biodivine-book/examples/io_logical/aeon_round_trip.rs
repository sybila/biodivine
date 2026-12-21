//! Book chapter ".aeon": reading, editing and writing a small model.
//!
//! Run with `cargo run --example io_logical_aeon_round_trip`. The assertions make this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_aeon::{
    AeonModel, Regulation, Sign, UpdateFunction, VariableName,
};

/// A hand-written model: a small regulatory network with a comment and an annotation.
// ANCHOR: model
const MODEL: &str = "\
# A small regulatory network.
#! curated: a book example
a -> b
b -| a
$b: a
$a: !b
";
// ANCHOR_END: model

/// The update function written on the line `$b: <function>`: an update function is an
/// expression tree, and the natural way to build one is to parse a line of the format.
fn function(line: &str) -> UpdateFunction {
    AeonModel::parse(line)
        .expect("the line parses")
        .into_value()
        .update_functions()
        .next()
        .expect("one function")
        .clone()
}

fn main() {
    // ANCHOR: read
    // Reading keeps everything the file says: the order, the comments, the
    // annotations, the regulations with their signs and observability marks, and the
    // update functions. A parse that succeeds with complaints returns the warnings
    // alongside the model; this one is clean.
    let parsed = AeonModel::parse(MODEL).expect("the model parses");
    assert!(parsed.warnings().is_empty());
    let model = parsed.into_value();

    let names: Vec<_> = model.variables().map(|v| v.to_string()).collect();
    assert_eq!(names, ["a", "b"]);

    let regulation = model.regulations().next().expect("one regulation");
    assert_eq!(regulation.sign(), Sign::Positive);
    assert!(regulation.observable());
    let negative = model.regulations().nth(1).expect("two regulations");
    assert_eq!(negative.sign(), Sign::Negative);
    assert!(negative.observable());

    let b = model
        .find_update_function(&"b".parse().unwrap())
        .expect("one function");
    assert_eq!(b.to_string(), "$b: a");

    // A comment is kept as the text that follows the `#`, the space included.
    let comments: Vec<_> = model.comments().collect();
    assert_eq!(comments, [" A small regulatory network."]);
    let annotation = model.annotations().next().expect("one annotation");
    assert_eq!(annotation.path(), ["curated".to_string()].as_slice());
    assert_eq!(annotation.value(), "a book example");
    // ANCHOR_END: read

    // ANCHOR: edit
    // Editing keeps the file order: an edit replaces a function in place, and an added
    // regulation or function is appended where the file goes on.
    let mut model = model;

    // The function of `b` changes, and keeps its place in the file.
    model
        .set_update_function(function("$b: !a"))
        .expect("replacing a function cannot fail");

    // A third variable joins the network: a regulation and a function, both appended.
    let c: VariableName = "c".parse().unwrap();
    let a: VariableName = "a".parse().unwrap();
    model
        .add_regulation(Regulation::new(c.clone(), a.clone(), Sign::Positive))
        .expect("`c` does not regulate `a` yet");
    model
        .add_update_function(function("$c: a"))
        .expect("`c` has no function yet");

    // Removing a regulation returns it; the format allows one regulation per ordered
    // pair, so adding the same pair twice is an error, not a duplicate.
    let removed = model.remove_regulation(0).expect("the first regulation");
    assert_eq!(removed.to_string(), "a -> b");
    // ANCHOR_END: edit

    // ANCHOR: write
    // Printing gives the file format back, and parsing it again gives the same model:
    // for every model, `parse(m.to_string()) == m`. The order of the lines is the order
    // the model holds them, so the edited file reads exactly as written here. An
    // annotation is written in the canonical spacing `#!path: value`.
    let written = model.to_string();
    assert_eq!(
        written,
        "\
# A small regulatory network.
#!curated:a book example
b -| a
$b: !a
$a: !b
c -> a
$c: a
"
    );

    let again = AeonModel::parse(&written)
        .expect("the written file parses")
        .into_value();
    assert_eq!(again, model);
    // ANCHOR_END: write

    println!("{written}");
}
