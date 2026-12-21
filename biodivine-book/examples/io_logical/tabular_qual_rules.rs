//! Book chapter "TabularQual": the traps of the rule language — operator precedence,
//! the threshold shorthand, quoted names, and overlapping terms.
//!
//! Run with `cargo run --example io_logical_tabular_qual_rules`. The assertions make
//! this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_logical::{ConversionOptions, tabular_qual};
use biodivine_lib_io_tabular_qual::{TabularQualModel, Transition};

/// The rule of a one-target model, parsed from the rule text: comparing two parsed
/// rules compares the trees, without naming the expression type.
fn rule_model(rule: &str) -> Transition {
    TabularQualModel::parse(&format!(
        "=== Species.csv\nSpecies_ID,Name\na,a\nb,b\nc,c\nA,A\n\n\
         === Transitions.csv\nTarget,Level,Rule\na,1,{rule}\n"
    ))
    .expect("the model is valid")
    .into_value()
    .transitions_sheet()
    .expect("the Transitions sheet")
    .entries()[0]
        .clone()
}

fn main() {
    // ANCHOR: precedence
    // The precedence of the specification, from loosest to tightest: `|`, then `^`,
    // then `&`, then `!`, then the comparisons — so `a & b ^ c` is the tree
    // `(a & b) ^ c`. This is the *opposite* of `.aeon`, where `&` binds tighter
    // than `^` and the same text is `a & (b ^ c)`; see the .aeon chapter.
    assert_eq!(rule_model("a & b ^ c"), rule_model("(a & b) ^ c"));
    assert_ne!(rule_model("a & b ^ c"), rule_model("a & (b ^ c)"));

    // A comparison is an atomic term, and `!` applies to the whole comparison:
    // `!A >= 2` is `!(A >= 2)`, not a negated species with a trailing comparison.
    assert_eq!(rule_model("!A >= 2"), rule_model("!(A >= 2)"));
    // ANCHOR_END: precedence

    // ANCHOR: shorthand
    // `A:2` is the threshold shorthand for the comparison it means: `A >= 2`. The
    // two spellings are the same condition — and note that this colon is a
    // threshold, unlike the colon of a GINsim expression, which names an edge.
    assert_eq!(rule_model("A:2"), rule_model("A >= 2"));
    assert_ne!(rule_model("A:2"), rule_model("A:3"));
    // ANCHOR_END: shorthand

    // ANCHOR: names
    // A species whose name is not an identifier is written in double quotes, and
    // the name inside the quotes is kept exactly, spaces included. Two names in a
    // row are not one name: `a b` is an error, never the name `ab`. (The sheet is
    // CSV, so a quote inside a rule cell is written doubled, as in `""name""`.)
    let model = TabularQualModel::parse(
        "=== Species.csv\nSpecies_ID,Name\nn1,\"NF-kB complex\"\n\n\
         === Transitions.csv\nTarget,Level,Rule\n\
         n1,1,\"\"\"NF-kB complex\"\" | TRUE\"\n",
    )
    .expect("the quoted name parses")
    .into_value();
    let species = model.species_sheet().expect("the Species sheet");
    assert!(species.find_by_name("NF-kB complex").is_some());
    let rule = model
        .transitions_sheet()
        .expect("the Transitions sheet")
        .entries()[0]
        .rule()
        .clone();
    assert_eq!(
        biodivine_lib_io_tabular_qual::print_rule(&rule),
        "\"NF-kB complex\" | TRUE"
    );

    let error = TabularQualModel::parse(
        "=== Species.csv\nSpecies_ID,Name\na,a\nb,b\n\n\
         === Transitions.csv\nTarget,Level,Rule\na,1,a b\n",
    )
    .expect_err("two names in a row are not a name");
    let codes: Vec<&str> = error.diagnostics().iter().map(|d| d.code()).collect();
    assert_eq!(codes, ["unexpected-token"]);
    // ANCHOR_END: names

    // ANCHOR: overlap
    // The specification's own example defines `Cro` by the three rules `!CI`,
    // `!CI:2` and `!CI:3`, which read `CI < 1`, `CI < 2` and `CI < 3`: at `CI = 0`
    // all three hold at once. Reading keeps the rows as written, but an export makes
    // the terms disjoint — each condition conjoined with the negation of the earlier
    // ones it can hold with — because a model becomes SBML-qual on the way out,
    // and there overlapping terms are not allowed. The level every state selects is
    // unchanged: at `CI = 0` the disjoint export still selects 3.
    let model = TabularQualModel::parse(
        "=== Species.csv\nSpecies_ID,Name,MaxLevel\nCI,CI,3\nCro,Cro,3\n\n\
         === Transitions.csv\nTarget,Level,Rule\n\
         Cro,3,!CI\nCro,2,!CI:2\nCro,1,!CI:3\n",
    )
    .expect("the model is valid")
    .into_value();
    let logical = tabular_qual::to_logical(&model)
        .expect("the model converts")
        .into_value();
    let cro = logical
        .find_variable(&biodivine_lib_io_logical::VariableName::new("Cro").unwrap())
        .expect("Cro");
    let levels: Vec<u32> = cro
        .update_function()
        .terms()
        .expect("Cro has rules")
        .iter()
        .map(|term| term.level().value())
        .collect();
    assert_eq!(levels, [3, 2, 1], "reading keeps the rows as written");

    let conversion =
        tabular_qual::from_logical(&logical, &ConversionOptions::default())
            .expect("the model expresses");
    let reported: Vec<&str> = conversion
        .report()
        .entries()
        .iter()
        .map(|entry| entry.code())
        .collect();
    assert_eq!(reported, ["terms-made-disjoint"]);

    // The written rows carry the negation of every earlier term: at `CI = 0` only
    // the first holds, and the level it selects is the one the file says.
    let text = conversion.value().to_string();
    assert!(text.contains("Cro,2,!CI >= 2 & !!CI"), "{text}");
    assert!(text.contains("Cro,1,!CI >= 3 & !!CI & !!CI >= 2"), "{text}");
    // ANCHOR_END: overlap

    println!("the rule language behaves as documented");
}
