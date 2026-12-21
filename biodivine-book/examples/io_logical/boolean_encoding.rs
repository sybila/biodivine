//! Book chapter "Introduction": the multi-valued-to-Boolean encoding, as every Boolean
//! format needs it.
//!
//! Run with `cargo run --example io_logical_boolean_encoding`. The assertions are what
//! makes this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_logical::{
    ComparisonOperator, Condition, ConversionOptions, Dynamics, Level, LogicalModel,
    Term, UpdateFunction, Variable, VariableName, booleannet,
};

/// A hand-written multi-valued model: `a` is a Boolean input, and `x` has the levels
/// `0`, `1` and `2`, and rises to `2` exactly while `a` is on.
// ANCHOR: model
fn multivalued_model() -> LogicalModel {
    let a = VariableName::new("a").unwrap();
    let x = VariableName::new("x").unwrap();
    let mut model = LogicalModel::new();
    model.add_variable(Variable::new(a.clone())).unwrap();
    let mut x_variable = Variable::new(x.clone());
    x_variable.set_max_level(Level::new(2)).unwrap();
    model.add_variable(x_variable).unwrap();
    model
        .set_update_function(
            &x,
            UpdateFunction::Specified {
                terms: vec![Term::new(
                    Level::new(2),
                    Condition::comparison(
                        a,
                        ComparisonOperator::GreaterOrEqual,
                        Level::new(1),
                    ),
                )],
                default_level: Level::new(0),
            },
        )
        .unwrap();
    model
}
// ANCHOR_END: model

fn main() {
    // ANCHOR: refuse
    let model = multivalued_model();

    // A Boolean format cannot hold a level above `1`. By default a conversion refuses
    // to change the dynamics of the model, and that is the error it gives: the
    // conversion fails with the code `multi-level-variable`, naming the variable.
    let refused = booleannet::from_logical(&model, &ConversionOptions::default())
        .expect_err("a multi-valued model is refused");
    assert_eq!(refused.entries()[0].code(), "multi-level-variable");
    assert_eq!(
        refused.entries()[0].variable().map(VariableName::to_string),
        Some("x".to_string())
    );
    // ANCHOR_END: refuse

    // ANCHOR: encode
    // The options can ask for the change of dynamics, which applies the multi-valued-
    // to-Boolean encoding: every variable `x` with maximum level `m` becomes the
    // Boolean variables `x_b1` to `x_bm`, one per level, and the value of `x` in a
    // state is its highest active bit. The report says what happened, per encoded
    // variable.
    let options = ConversionOptions::default().with_dynamics(Dynamics::Allow);
    let conversion =
        booleannet::from_logical(&model, &options).expect("the encoding applies");
    let written = conversion.value().to_string();
    println!("{written}");
    assert!(
        conversion
            .report()
            .entries()
            .iter()
            .any(|entry| entry.code() == "boolean-encoding")
    );

    // The same encoding is available on its own, before writing: `boolean_encoding`
    // returns the Boolean model, and converting *it* needs no option at all.
    let encoded = model.boolean_encoding();
    let names: Vec<String> = encoded
        .variables()
        .iter()
        .map(|variable| variable.identifier().to_string())
        .collect();
    assert_eq!(names, ["a", "x_b1", "x_b2"]);
    let again = booleannet::from_logical(&encoded, &ConversionOptions::default())
        .expect("a Boolean model converts")
        .into_value()
        .to_string();
    assert_eq!(again, written);
    // ANCHOR_END: encode

    // ANCHOR: one-level
    // The encoding moves one level at a time: with `t_k` the condition under which the
    // update function selects a level of at least `k`, bit `k` updates to
    // `(t_k & x_b(k-1)) | x_b(k+1)`, leaving out the bits that do not exist. Here
    // `t_1` and `t_2` are both `a`, so `x_b1` follows `a | x_b2` and `x_b2` follows
    // `a & x_b1`: from level `0` to level `2` takes two steps, never one. (The written
    // conditions carry the guard `and True`: each term's condition is conjoined with
    // the negation of the earlier terms', so that the first matching term wins; for
    // the first term that guard is always true, and it changes no meaning.)
    assert!(written.contains("x_b1* = a and True or x_b2"));
    assert!(written.contains("x_b2* = a and True and x_b1"));
    // ANCHOR_END: one-level
}
