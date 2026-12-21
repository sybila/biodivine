//! Book chapter "SBML-qual": reading, editing and writing a small qualitative model.
//!
//! Run with `cargo run --example io_logical_sbml_qual_round_trip`. The assertions make
//! this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.
//!
//! The document is a hand-written SBML-qual model: two qualitative species and one
//! transition whose two function terms are disjoint.

use biodivine_lib_io_logical::{Level, UpdateFunction, VariableName, sbml};
use biodivine_lib_sbml::{Sbml, SbmlIssueSeverity};

/// The fixture: an SBML-qual document with two species and one transition.
const FIXTURE: &str = "examples/io_logical/fixtures/sbml_qual_two_species.sbml";

fn main() {
    // ANCHOR: read
    // An SBML-qual document is an SBML document: read it with the SBML library, as
    // any other document. The conversion takes the document object itself.
    let document = Sbml::read_path(FIXTURE).expect("the document is well-formed XML");
    let conversion = sbml::to_logical(&document).expect("the document converts");

    // The species keep their document order and become variables, with their maximum
    // and initial levels.
    let model = conversion.value();
    let names: Vec<&str> = model
        .variables()
        .iter()
        .map(|variable| variable.identifier().as_str())
        .collect();
    assert_eq!(names, ["target", "signal"]);
    let target = model
        .find_variable(&VariableName::new("target").expect("a valid name"))
        .expect("the target");
    assert_eq!(target.max_level().value(), 2);

    // The function terms become the update function of the output species, in
    // **document order**: the level-1 term was written first, and it stays first.
    // The first matching term wins.
    match target.update_function() {
        UpdateFunction::Specified {
            terms,
            default_level,
        } => {
            let levels: Vec<u32> =
                terms.iter().map(|term| term.level().value()).collect();
            assert_eq!(levels, [1, 2]);
            assert_eq!(default_level.value(), 0);
        }
        UpdateFunction::Unknown => panic!("the target has function terms"),
    }

    // A species that no transition outputs becomes a variable with an unknown
    // update function: an input when nothing regulates it, which is how the format
    // writes inputs.
    let signal = model
        .find_variable(&VariableName::new("signal").expect("a valid name"))
        .expect("the signal");
    assert!(matches!(signal.update_function(), UpdateFunction::Unknown));

    // Everything the common model has no place for is a report entry, never a
    // silent loss: here, the compartment of the species.
    let reported: Vec<&str> = conversion
        .report()
        .entries()
        .iter()
        .map(|entry| entry.code())
        .collect();
    assert!(
        reported.contains(&"compartment-dropped"),
        "got {reported:?}"
    );
    // ANCHOR_END: read

    // ANCHOR: edit
    // The common model is the editing surface of the format: change a variable, and
    // write the model back as a document. Here: give the input an initial level, and
    // check that the written document carries it.
    let mut model = conversion.into_value();
    let signal = VariableName::new("signal").expect("a valid name");
    model
        .find_variable_mut(&signal)
        .expect("the signal")
        .set_initial_level(Level::new(1))
        .expect("the level is within the range of the species");

    let written = sbml::from_logical(&model, &Default::default())
        .expect("the model writes")
        .into_value();
    let text = written.to_xml_string().expect("the document serializes");
    assert!(
        text.contains(r#"qual:initialLevel="1""#),
        "the initial level is written"
    );
    // ANCHOR_END: edit

    // ANCHOR: write
    // The written document validates, and what was written reads back as an equal
    // model: for every model `m`, `to_logical(from_logical(m))` equals `m`. The two
    // function terms were disjoint, so they are written unchanged.
    let document = Sbml::read_str(&text).expect("the written document is well-formed");
    let issues = document.validate().expect("the document validates");
    assert!(
        !issues
            .iter()
            .any(|issue| issue.severity() == SbmlIssueSeverity::Error),
        "the written document has no error: {issues:?}"
    );
    let back = sbml::to_logical(&document).expect("the written document converts");
    assert_eq!(back.value(), &model);
    // The notes of the species survive the round trip.
    let target = back
        .value()
        .find_variable(&VariableName::new("target").expect("a valid name"))
        .expect("the target");
    assert_eq!(
        target.annotations().notes().first().map(String::as_str),
        Some("The regulated species.")
    );
    // ANCHOR_END: write

    println!("the qualitative model reads, edits, writes and round-trips");
}
