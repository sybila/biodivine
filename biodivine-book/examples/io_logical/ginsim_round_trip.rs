//! Book chapter "GINsim": reading, editing and writing a small `.zginml` archive.
//!
//! Run with `cargo run --example io_logical_ginsim_round_trip`. The assertions make
//! this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.
//!
//! The archive is hand-written for this chapter and lives at
//! `examples/io_logical/fixtures/ginsim_simple.zginml`: a three-node network with an
//! annotation, an initial state, and two entries GINsim keeps beside the model.

use biodivine_lib_io_ginsim::{
    Edge, ExpressionTerm, GinsimModel, InitialCondition, InitialConditions, Sign,
    Variable,
};
use biodivine_lib_io_logical::{ConversionOptions, VariableName, ginsim};

/// The fixture: a `.zginml` archive holding the model and two entries beside it.
const FIXTURE: &str = "examples/io_logical/fixtures/ginsim_simple.zginml";

fn main() {
    // ANCHOR: read
    // Reading resolves the document type declaration against a local table: no
    // reading path ever fetches anything from the network. The archive holds the
    // model document, the initial states, and every other entry as bytes.
    let parsed =
        GinsimModel::read_path(FIXTURE).expect("the fixture is a valid archive");
    assert!(parsed.warnings().is_empty());
    let model = parsed.into_value();

    // The nodes keep their document order and become the variables.
    let ids: Vec<&str> = model
        .graph()
        .variables()
        .iter()
        .map(|variable| variable.id())
        .collect();
    assert_eq!(ids, ["A", "B", "C"]);

    let a = model.graph().find_variable("A").expect("A");
    assert_eq!(a.name(), Some("Protein A"));
    assert_eq!(a.max_level(), 2);
    // The expression rules are the `<value>` elements: a level and the expressions
    // that select it. Several expressions of one level are a disjunction.
    let conditions: Vec<&[String]> =
        a.terms().iter().map(|term| term.conditions()).collect();
    assert_eq!(conditions, [vec!["B & !C"], vec!["B"]]);

    // An annotation is a list of links and a comment, kept on the node.
    assert_eq!(
        a.annotations().links(),
        ["https://www.ncbi.nlm.nih.gov/gene/1"]
    );
    assert_eq!(
        a.annotations().comment(),
        Some("The repressor of the toggle.")
    );

    // The edges carry their sign, and the levels at which they act.
    let signs: Vec<(&str, &str, Option<Sign>)> = model
        .graph()
        .edges()
        .iter()
        .map(|edge| (edge.source(), edge.target(), edge.sign()))
        .collect();
    assert_eq!(
        signs,
        [
            ("B", "A", Some(Sign::Negative)),
            ("A", "B", Some(Sign::Negative)),
            ("C", "A", Some(Sign::Positive)),
        ]
    );

    // The `initialState` entry holds the named initial states.
    let initial = model.initial_conditions().expect("the fixture has one");
    let state = &initial.states()[0];
    assert_eq!(state.name(), Some("default"));
    let assignments: Vec<(&str, u32)> = state
        .assignments()
        .iter()
        .map(|assignment| (assignment.variable(), assignment.level()))
        .collect();
    assert_eq!(assignments, [("A", 2)]);

    // Everything else in the archive is kept as bytes, entry by entry.
    let ignored: Vec<&str> =
        model.ignored_entries().map(|entry| entry.name()).collect();
    assert_eq!(ignored, ["GINsim-data/biblio", "GINsim-data/mutant"]);
    // ANCHOR_END: read

    // ANCHOR: edit
    // Editing works on the structured model: the rule of a node is replaced, a node
    // and an edge are added, and the written document is regenerated from the
    // structure — the entries the model does not interpret pass through unchanged.
    let mut model = model;

    model
        .set_expression_terms("A", vec![ExpressionTerm::new(1, vec!["C".to_string()])])
        .expect("A exists");

    model
        .add_variable(
            Variable::builder("D")
                .with_name("Protein D")
                .with_expression_term(1, ["A"])
                .build(),
        )
        .expect("a fresh graph");
    model
        .add_edge(Edge::builder("A", "D").with_sign(Sign::Positive).build())
        .expect("both variables exist");

    // The initial states are replaced whole, or removed with `None`.
    model.set_initial_conditions(Some(InitialConditions::new(
        vec![InitialCondition::new(None, vec![("D".to_string(), 1)])],
        Vec::new(),
    )));
    // ANCHOR_END: edit

    // ANCHOR: write
    // Writing regenerates the model document and passes every other entry through
    // byte for byte; the output is deterministic, and reading what was written gives
    // an equal model.
    let bytes = model.write_bytes();
    let again = GinsimModel::read_bytes(&bytes)
        .expect("the written archive holds a model")
        .into_value();
    assert_eq!(again, model);
    assert!(again.find_entry("GINsim-data/mutant").is_some());
    assert!(again.find_entry("GINsim-data/biblio").is_some());

    let parts = model.write_parts();
    let names: Vec<&str> = parts.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "GINsim-data/biblio",
            "GINsim-data/initialState",
            "GINsim-data/mutant",
            "GINsim-data/regulatoryGraph.ginml",
        ]
    );
    // ANCHOR_END: write

    // The conversion runs here as well, so the assertions of the chapter's
    // Conversion section are exercised by `cargo test` as well as by pytest.
    // The converter reads the rules of every node — expressions, parameter entries,
    // or both — into one update function; an input-flagged node becomes an input.
    // Everything the common model has no place for is a report entry, never a
    // silent loss: here, the id of the graph and the entries the archive holds
    // beside the model.
    let conversion = ginsim::to_logical(&model).expect("the model converts");
    let codes: Vec<&str> = conversion
        .report()
        .entries()
        .iter()
        .map(|entry| entry.code())
        .collect();
    assert_eq!(
        codes,
        [
            "graph-identity-dropped",
            "non-model-archive-entry",
            "non-model-archive-entry",
        ]
    );

    let logical = conversion.value();
    assert!(
        logical.is_input(&VariableName::new("C").unwrap()),
        "C is flagged input"
    );
    assert_eq!(
        logical
            .find_variable(&VariableName::new("A").unwrap())
            .expect("A")
            .max_level()
            .value(),
        2
    );

    // Writing the common model back gives a GINsim model whose rules are written in
    // the expression encoding, and it reads back.
    let written = ginsim::from_logical(logical, &ConversionOptions::default())
        .expect("the model expresses in GINsim")
        .into_value();
    let reread = GinsimModel::read_bytes(&written.write_bytes())
        .expect("the written archive reads")
        .into_value();
    assert_eq!(reread, written);

    println!("the archive reads, edits, writes and converts");
}
