//! Book chapter "GINsim": the trap of the colon level — a level after a colon names
//! an *edge*, not a threshold.
//!
//! Run with `cargo run --example io_logical_ginsim_two_edges`. The assertions make
//! this file a test as well as an example: the book includes the regions of this
//! file verbatim, so a chapter cannot show code that no longer works.

use std::collections::BTreeMap;

use biodivine_lib_io_ginsim::{Edge, GinsimModel, Sign, Variable};

/// The fixture the Python tab reads: the same model, as an archive.
const FIXTURE: &str = "examples/io_logical/fixtures/ginsim_two_edges.zginml";

fn main() {
    // ANCHOR: build
    // A small hand-written model. `A` has two levels, and it regulates `B` through
    // two edges: the edge `A:B:1` acts exactly at level 1 (`minvalue="1"
    // maxvalue="1"`), and the edge `A:B:2` acts at level 2 and more. The rule of `B`
    // reads `A:1`: the level written after a colon names an edge from `A` to `B`.
    let mut model = GinsimModel::new();
    model
        .add_variable(
            Variable::builder("A")
                .with_name("Two-level A")
                .with_max_level(2)
                .with_base_value(1)
                .build(),
        )
        .expect("a fresh graph");
    model
        .add_variable(
            Variable::builder("B")
                .with_name("B")
                .with_max_level(2)
                .with_expression_term(2, ["A:1"])
                .build(),
        )
        .expect("a fresh graph");
    model
        .add_edge(
            Edge::builder("A", "B")
                .with_id("A:B:1")
                .with_min_value(1)
                .with_max_value(1)
                .with_sign(Sign::Positive)
                .build(),
        )
        .expect("both variables exist");
    model
        .add_edge(
            Edge::builder("A", "B")
                .with_id("A:B:2")
                .with_min_value(2)
                .with_sign(Sign::Positive)
                .build(),
        )
        .expect("both variables exist");

    // The archive the writing produces is a model, and reading it back gives an
    // equal model.
    let model = GinsimModel::read_bytes(&model.write_bytes())
        .expect("the written archive holds a model")
        .into_value();
    // ANCHOR_END: build

    // ANCHOR: evaluate
    // `A:1` names the edge whose explicit `minvalue` is 1 — the edge that acts only
    // at level 1. At `A = 1` the edge acts and `B` selects level 2; at `A = 2` the
    // edge does *not* act, and `B` falls back to its default level 0. A threshold
    // reading (`A >= 1`) would select level 2 in both states.
    let function = model.update_function("B").expect("B has a rule");
    let mut state = BTreeMap::new();
    state.insert("A".to_string(), 1);
    assert_eq!(function.select(&state), 2, "the edge A:B:1 acts at level 1");
    state.insert("A".to_string(), 2);
    assert_eq!(function.select(&state), 0, "the edge A:B:1 does not act");

    // The rule text keeps the reference as written: the level after the colon is
    // the edge, and the interval comes from the edge's `minvalue` and `maxvalue`.
    let b = model.graph().find_variable("B").expect("B");
    assert_eq!(b.terms()[0].conditions(), ["A:1"]);
    // ANCHOR_END: evaluate

    // The Python tab reads the same model from the fixture archive and inspects the
    // condition the converter reads out of it.
    assert!(GinsimModel::read_path(FIXTURE).is_ok());

    println!("a colon level names an edge, not a threshold");
}
