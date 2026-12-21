//! Book chapter BooleanNet: reading, editing and writing a small rule network.
//!
//! Run with `cargo run --example io_logical_booleannet_round_trip`. The assertions are
//! what makes this file a test as well as an example: the book includes the regions of
//! this file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_booleannet::{
    BooleannetModel, InitialValue, VariableName, dialect,
};

/// A hand-written model: a comment, chained initial values, ranked rules, and a rule
/// without a rank.
// ANCHOR: model
const MODEL: &str = "\
# A small network with ranks and initial values.
A = B = True
1: A* = not B
2: B* = A and C
C* = A
";
// ANCHOR_END: model

/// `tmp* = <text>` parsed as a whole: the natural way to build an expression tree by
/// hand is to parse a line of the format and take the function of its rule.
fn parse_rule(rule: &str) -> BooleannetModel {
    BooleannetModel::parse(&format!("tmp* = {rule}\n"))
        .expect("the line parses")
        .into_value()
}

fn main() {
    // ANCHOR: read
    // Reading keeps everything the file says: the order, the comment, the ranks, the
    // initial values — including the chained statement `A = B = True`, which
    // initialises every name it chains — and the rules.
    let parsed = BooleannetModel::parse(MODEL).expect("the model parses");
    assert!(parsed.warnings().is_empty());
    let model = parsed.into_value();

    let names: Vec<_> = model.variables().map(|v| v.to_string()).collect();
    assert_eq!(names, ["A", "B", "C"]);

    let a = model.rules().next().expect("one rule");
    assert_eq!(a.rank(), Some(1));
    let b = model.rules().nth(1).expect("three rules");
    assert_eq!(b.rank(), Some(2));
    assert_eq!(dialect().print_expression(b.function()), "A and C");
    let c = model.rules().nth(2).expect("three rules");
    assert_eq!(c.rank(), None);

    let a_name: VariableName = "A".parse().unwrap();
    assert_eq!(model.find_initial_value(&a_name), Some(InitialValue::True));
    let b_name: VariableName = "B".parse().unwrap();
    assert_eq!(model.find_initial_value(&b_name), Some(InitialValue::True));
    let c_name: VariableName = "C".parse().unwrap();
    assert_eq!(model.find_initial_value(&c_name), None);

    // A comment is kept as the text that follows the `#`, the space included.
    let comments: Vec<_> = model.comments().collect();
    assert_eq!(
        comments,
        [" A small network with ranks and initial values."]
    );
    // ANCHOR_END: read

    // ANCHOR: edit
    // An edit replaces a rule in place — it keeps its position in the file, rank
    // included — and an added rule or initial value is appended where the file goes on.
    let b_rank = b.rank();
    let mut model = model;
    let replacement = parse_rule("not A")
        .rules()
        .next()
        .expect("one rule")
        .function()
        .clone();
    model.set_rule(b_name.clone(), replacement, b_rank);

    let d_name: VariableName = "D".parse().unwrap();
    let new_function = parse_rule("A")
        .rules()
        .next()
        .expect("one rule")
        .function()
        .clone();
    model.add_rule(d_name.clone(), new_function, Some(3));
    model.add_initial_value(d_name, InitialValue::Random);

    // Removing a rule returns it, rank included; `C` leaves the network entirely,
    // because nothing else mentions it any more.
    let removed = model.remove_rule(2).expect("the third rule");
    assert_eq!(removed.target().to_string(), "C");
    assert_eq!(removed.rank(), None);
    // ANCHOR_END: edit

    // ANCHOR: write
    // Printing gives the file format back — the comment, the statements in file order —
    // and parsing it again gives the same model.
    let written = model.to_string();
    assert_eq!(
        written,
        "\
# A small network with ranks and initial values.
A = B = True
1: A* = not B
2: B* = not A
3: D* = A
D = Random
"
    );

    let again = BooleannetModel::parse(&written)
        .expect("the written file parses")
        .into_value();
    assert_eq!(again, model);
    // ANCHOR_END: write

    println!("{written}");
}
