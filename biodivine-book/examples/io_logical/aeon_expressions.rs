//! Book chapter ".aeon": operator structure, function calls and the name rules.
//!
//! Run with `cargo run --example io_logical_aeon_expressions`. The assertions are what
//! makes this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_aeon::{AeonModel, UpdateFunction};

/// The update function of the first function line of a one-function model.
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
    // ANCHOR: associativity
    // Every binary operator of `.aeon` groups to the right: `a & b & c` is the tree
    // `a & (b & c)`, the same tree the parentheses say, and a different tree from the
    // left grouping.
    assert_eq!(function("$x: a & b & c"), function("$x: a & (b & c)"));
    assert_ne!(function("$x: a & b & c"), function("$x: (a & b) & c"));
    // ANCHOR_END: associativity

    // ANCHOR: precedence
    // The precedence, from loosest to tightest, is `<=>`, `=>`, `|`, `&`, `^`, and `!`
    // binds tightest of all: `a & b ^ c` is `a & (b ^ c)`.
    assert_eq!(function("$x: a & b ^ c"), function("$x: a & (b ^ c)"));
    assert_ne!(function("$x: a & b ^ c"), function("$x: (a & b) ^ c"));
    // ANCHOR_END: precedence

    // ANCHOR: calls
    // A name that is not a variable is the name of an uninterpreted function: the
    // format is the only one of the eight with calls. Every use of a function name
    // must take the same number of arguments (a bare use counts as zero).
    AeonModel::parse("$x: f(a, b) & !f(a, b)\n")
        .expect("the calls agree on the number of arguments");

    // A use with a different number of arguments is refused.
    let error =
        AeonModel::parse("$x: f(a) & !f(a, b)\n").expect_err("the arity clashes");
    let codes: Vec<_> = error.diagnostics().iter().map(|d| d.code()).collect();
    assert!(codes.contains(&"inconsistent-function-arity"));

    // A name that is a variable can never be called: a name is either a variable or an
    // uninterpreted function, never both.
    let error = AeonModel::parse("a -> x\n$x: a(a)\n")
        .expect_err("a variable is not a function");
    let codes: Vec<_> = error.diagnostics().iter().map(|d| d.code()).collect();
    assert!(codes.contains(&"variable-function-clash"));
    // ANCHOR_END: calls

    // ANCHOR: names
    // The constants `true`, `false`, `0` and `1` are never names, and the one
    // definition of a name applies everywhere: regulations, function targets and
    // the inside of functions. A variable named `1` — which inside a function
    // means `true` — is refused.
    let error = AeonModel::parse("$1: a\n").expect_err("a constant is not a name");
    let codes: Vec<_> = error.diagnostics().iter().map(|d| d.code()).collect();
    assert!(codes.contains(&"constant-name"));

    // The legacy constants `True` and `False` are outside the documented grammar; older
    // readers accepted them, so they parse with the warning `constant-outside-grammar`.
    let parsed = AeonModel::parse("$x: True\n").expect("the legacy constant parses");
    let warnings: Vec<_> = parsed.warnings().iter().map(|d| d.code()).collect();
    assert_eq!(warnings, ["constant-outside-grammar"]);
    // ANCHOR_END: names

    println!("the operator structure, the calls and the name rules all check out");
}
