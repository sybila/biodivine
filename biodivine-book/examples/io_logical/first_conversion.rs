//! Book chapter "Introduction": the first conversion. A hand-written `.aeon` model is
//! read, converted to `.bnet` through the common model, written, and read back.
//!
//! Run with `cargo run --example io_logical_first_conversion`. The assertions are what
//! makes this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_aeon::AeonModel;
use biodivine_lib_io_bnet::BnetModel;
use biodivine_lib_io_logical::{ConversionOptions, aeon, bnet};

/// A hand-written model: `a` is an input, `b` follows `a`, and `c` follows `b`.
// ANCHOR: model
const MODEL: &str = "\
# A small chain: a input, b follows a, c follows b.
a -> b
b -> c
$b: a
$c: !b
";
// ANCHOR_END: model

fn main() {
    // ANCHOR: convert
    // Reading keeps everything the file says — order, comments, regulations, functions.
    // A parse that succeeds with complaints returns the warnings alongside the model;
    // this one is clean.
    let parsed = AeonModel::parse(MODEL).expect("the model parses");
    assert!(parsed.warnings().is_empty());

    // The conversion is a chain of two steps through the common model: the source
    // format reads into it, the target format writes out of it. Every conversion
    // returns the converted value and a report of what it dropped or rewrote.
    let logical = aeon::to_logical(parsed.value())
        .expect("a Boolean model with valid names converts")
        .into_value();
    let written = bnet::from_logical(&logical, &ConversionOptions::default())
        .expect("the conversion succeeds")
        .into_value()
        .to_string();

    // `.bnet` has no place for a comment or a regulation, and no place for an
    // input, so the input `a` is written as the identity function `a, a`. The report
    // says all of this; the next example of the chapter prints it.
    assert_eq!(written, "targets, factors\na, a\nb, a\nc, !b\n");
    // ANCHOR_END: convert

    // ANCHOR: roundtrip
    // The written file reads back and writes the same text, and every update function
    // survives the round trip through the common model.
    let again = BnetModel::parse(&written)
        .expect("the written file parses")
        .into_value();
    assert_eq!(again.to_string(), written);

    let reread = bnet::to_logical(&again)
        .expect("the conversion succeeds")
        .into_value();
    // `.bnet` writes an input as the identity function; turning identities into inputs
    // restores the `.aeon` reading of `a`. Every variable keeps its update function.
    let mut logical = logical;
    logical.turn_identities_into_inputs();
    let mut reread = reread;
    reread.turn_identities_into_inputs();
    assert_eq!(logical.variables(), reread.variables());
    // The regulations do not survive, because `.bnet` has nowhere to write them; that
    // is exactly what the report of the conversion says (the next example prints it).
    assert!(reread.regulations().is_empty());
    // ANCHOR_END: roundtrip

    println!("{written}");
}
