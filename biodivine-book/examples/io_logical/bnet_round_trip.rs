//! Book chapter ".bnet": reading, editing and writing a small truth-table network.
//!
//! Run with `cargo run --example io_logical_bnet_round_trip`. The assertions are what
//! makes this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_bnet::{BnetModel, Rule, VariableName, dialect};

/// A hand-written model: four genes, one comment, and the defined functions `all` and
/// `sumgt` alongside the constants `0` and `1`.
// ANCHOR: model
const MODEL: &str = "\
targets, factors
# A small network.
Gene1, !Gene2 | Gene3
Gene2, all(Gene1, Gene3)
Gene3, Gene1 & !Gene3
Gene4, 1
";
// ANCHOR_END: model

/// `tmp, <rule>` parsed as a whole: the natural way to build an expression tree by hand
/// is to parse a line of the format and take the function of its rule.
fn parse_rule(rule: &str) -> BnetModel {
    BnetModel::parse(&format!("targets, factors\ntmp, {rule}\n"))
        .expect("the line parses")
        .into_value()
}

fn main() {
    // ANCHOR: read
    // Reading keeps everything the file says: the header spelling, the order of the
    // targets, the comment, and every rule with its function. The order of the file is
    // the order of the model.
    let parsed = BnetModel::parse(MODEL).expect("the model parses");
    assert!(parsed.warnings().is_empty());
    let model = parsed.into_value();

    let names: Vec<_> = model.variables().map(|v| v.to_string()).collect();
    assert_eq!(names, ["Gene1", "Gene2", "Gene3", "Gene4"]);

    let gene2 = model
        .find_rule(&"Gene2".parse().unwrap())
        .expect("one rule per target");
    assert_eq!(
        dialect().print_expression(gene2.function()),
        "all(Gene1, Gene3)"
    );
    assert_eq!(gene2.probability(), None);

    // A comment is kept as the text that follows the `#`, the space included.
    let comments: Vec<_> = model.comments().collect();
    assert_eq!(comments, [" A small network."]);
    // ANCHOR_END: read

    // ANCHOR: edit
    // An edit replaces a rule in place — it keeps its position in the file — and an
    // added rule is appended where the file goes on.
    let mut model = model;
    let replacement = parse_rule("any(Gene1)")
        .find_rule(&"tmp".parse().unwrap())
        .expect("one rule")
        .function()
        .clone();
    model
        .set_rule("Gene2".parse().unwrap(), replacement, None)
        .expect("replacing a rule cannot fail");

    let gene5: VariableName = "Gene5".parse().unwrap();
    let new_function = parse_rule("Gene5")
        .find_rule(&"tmp".parse().unwrap())
        .expect("one rule")
        .function()
        .clone();
    model
        .add_rule(gene5.clone(), new_function, None)
        .expect("`Gene5` is new");

    // Removing a rule returns it.
    let removed: Rule = model.remove_rule(2).expect("the third rule");
    assert_eq!(removed.target().to_string(), "Gene3");
    // ANCHOR_END: edit

    // ANCHOR: write
    // Printing gives the file format back — the header spelling the file used, the
    // comment, the rules in file order — and parsing it again gives the same model.
    let written = model.to_string();
    assert_eq!(
        written,
        "\
targets, factors
# A small network.
Gene1, !Gene2 | Gene3
Gene2, any(Gene1)
Gene4, 1
Gene5, Gene5
"
    );

    let again = BnetModel::parse(&written)
        .expect("the written file parses")
        .into_value();
    assert_eq!(again, model);
    // ANCHOR_END: write

    println!("{written}");
}
