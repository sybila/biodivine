//! Book chapter "SBML-qual": the traps of the format — what an identifier of an input
//! means, the effects that are refused, and the overlapping terms.
//!
//! Run with `cargo run --example io_logical_sbml_qual_logic`. The assertions make
//! this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.

use biodivine_lib_io_logical::{Condition, sbml};
use biodivine_lib_sbml::Sbml;

/// A document shell whose model content is the given fragment: one compartment and
/// two qualitative species, `signal` (maximum level 1) and `target` (maximum level
/// 2), both in the compartment `cell`.
fn shell(model_content: &str) -> Sbml {
    Sbml::read_str(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
      xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1" qual:required="true">
  <model>
    <listOfCompartments><compartment id="cell" constant="true"/></listOfCompartments>
    <qual:listOfQualitativeSpecies>
      <qual:qualitativeSpecies qual:id="target" qual:compartment="cell" qual:maxLevel="2"
                               qual:constant="false"/>
      <qual:qualitativeSpecies qual:id="signal" qual:compartment="cell" qual:maxLevel="1"
                               qual:constant="false"/>
    </qual:listOfQualitativeSpecies>
    <qual:listOfTransitions>
      {model_content}
    </qual:listOfTransitions>
  </model>
</sbml>"#
    ))
    .expect("a well-formed document")
}

/// The MathML formula that compares the identifier `name` with the number `level`.
fn formula(name: &str, level: u32) -> String {
    format!(
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML">
            <apply><eq/><ci>{name}</ci><cn type="integer">{level}</cn></apply>
          </math>"#
    )
}

fn main() {
    // ANCHOR: threshold_level
    // The identifier of a qualitative species represents its level — but the
    // identifier of an *input* represents its `thresholdLevel`, and the identifier
    // of an output its `outputLevel`: both are the constants of the transition the
    // formula belongs to. A `<ci>` that names the input `in_signal` compares its
    // threshold, 1, and not the level of `signal`.
    let document = shell(&format!(
        r#"<qual:transition>
      <qual:listOfInputs>
        <qual:input qual:id="in_signal" qual:qualitativeSpecies="signal"
                    qual:thresholdLevel="1" qual:transitionEffect="none"/>
      </qual:listOfInputs>
      <qual:listOfOutputs>
        <qual:output qual:qualitativeSpecies="target"
                     qual:transitionEffect="assignmentLevel"/>
      </qual:listOfOutputs>
      <qual:listOfFunctionTerms>
        <qual:defaultTerm qual:resultLevel="0"/>
        <qual:functionTerm qual:resultLevel="1">
          {}
        </qual:functionTerm>
        <qual:functionTerm qual:resultLevel="2">
          {}
        </qual:functionTerm>
      </qual:listOfFunctionTerms>
    </qual:transition>"#,
        formula("in_signal", 1),
        formula("in_signal", 2),
    ));
    let conversion = sbml::to_logical(&document).expect("the document converts");
    let target = conversion
        .value()
        .find_variable(&biodivine_lib_io_logical::VariableName::new("target").unwrap())
        .expect("the target");
    let terms = target.update_function().terms().expect("the terms");
    // The threshold is 1: the first comparison holds in every state, the second
    // never — and a comparison of two such constants evaluates at once.
    assert!(matches!(terms[0].condition(), Condition::True));
    assert!(matches!(terms[1].condition(), Condition::False));
    // ANCHOR_END: threshold_level

    // ANCHOR: refused_effects
    // The input effect `consumption` and the output effect `production` change
    // levels outside the term structure the common model holds — a consumption
    // consumes the species in every transition, not only where a term applies — so
    // a document with either is refused, with its own code.
    let document = shell(
        r#"<qual:transition>
      <qual:listOfInputs>
        <qual:input qual:qualitativeSpecies="signal"
                    qual:transitionEffect="consumption"/>
      </qual:listOfInputs>
      <qual:listOfOutputs>
        <qual:output qual:qualitativeSpecies="target"
                     qual:transitionEffect="assignmentLevel"/>
      </qual:listOfOutputs>
      <qual:listOfFunctionTerms>
        <qual:defaultTerm qual:resultLevel="0"/>
      </qual:listOfFunctionTerms>
    </qual:transition>"#,
    );
    let error = sbml::to_logical(&document).expect_err("the effect is refused");
    assert!(
        error
            .entries()
            .iter()
            .any(|entry| entry.code() == "consumption-effect"),
        "the error names the effect: {error}"
    );

    let document = shell(
        r#"<qual:transition>
      <qual:listOfInputs>
        <qual:input qual:qualitativeSpecies="signal"
                    qual:transitionEffect="none"/>
      </qual:listOfInputs>
      <qual:listOfOutputs>
        <qual:output qual:qualitativeSpecies="target"
                     qual:transitionEffect="production"/>
      </qual:listOfOutputs>
      <qual:listOfFunctionTerms>
        <qual:defaultTerm qual:resultLevel="0"/>
      </qual:listOfFunctionTerms>
    </qual:transition>"#,
    );
    let error = sbml::to_logical(&document).expect_err("the effect is refused");
    assert!(
        error
            .entries()
            .iter()
            .any(|entry| entry.code() == "production-effect"),
        "the error names the effect: {error}"
    );
    // ANCHOR_END: refused_effects

    // ANCHOR: disjoint_export
    // Two function terms that can hold together while selecting different levels
    // conflict: the specification requires equal levels whenever several terms
    // hold, and the conversion reports `conflicting-terms` — the document order
    // stays, and the first matching term wins. On the way out, the export makes
    // the terms **disjoint**: each condition is conjoined with the negation of the
    // earlier ones it can hold with, which preserves the level every state selects.
    let document = shell(&format!(
        r#"<qual:transition>
      <qual:listOfInputs>
        <qual:input qual:qualitativeSpecies="signal"
                    qual:transitionEffect="none"/>
      </qual:listOfInputs>
      <qual:listOfOutputs>
        <qual:output qual:qualitativeSpecies="target"
                     qual:transitionEffect="assignmentLevel"/>
      </qual:listOfOutputs>
      <qual:listOfFunctionTerms>
        <qual:defaultTerm qual:resultLevel="0"/>
        <qual:functionTerm qual:resultLevel="2">
          {}
        </qual:functionTerm>
        <qual:functionTerm qual:resultLevel="1">
          {}
        </qual:functionTerm>
      </qual:listOfFunctionTerms>
    </qual:transition>"#,
        formula("signal", 0),
        formula("signal", 0),
    ));
    let conversion = sbml::to_logical(&document).expect("the conflict is a warning");
    assert!(
        conversion
            .report()
            .entries()
            .iter()
            .any(|entry| entry.code() == "conflicting-terms"),
        "the report names the conflict"
    );

    // The export disjoints the two terms: the second is written with the negation
    // of the first conjoined, and reads back with the same levels in the same
    // order.
    let written = sbml::from_logical(conversion.value(), &Default::default())
        .expect("the model writes")
        .into_value();
    let text = written.to_xml_string().expect("the document serializes");
    assert!(text.contains("<not/>"), "the negation is conjoined in");
    let back = sbml::to_logical(&Sbml::read_str(&text).expect("well-formed"))
        .expect("the written document converts");
    let target = back
        .value()
        .find_variable(&biodivine_lib_io_logical::VariableName::new("target").unwrap())
        .expect("the target");
    let levels: Vec<u32> = target
        .update_function()
        .terms()
        .expect("the terms")
        .iter()
        .map(|term| term.level().value())
        .collect();
    assert_eq!(levels, [2, 1], "the levels and the order survive");
    // ANCHOR_END: disjoint_export

    println!("the thresholds resolve, the effects are refused, the terms disjoint");
}
