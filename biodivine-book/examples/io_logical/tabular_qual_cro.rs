//! Book chapter "TabularQual": reading, editing and writing a small spreadsheet model.
//!
//! Run with `cargo run --example io_logical_tabular_qual_cro`. The assertions make this
//! file a test as well as an example: the book includes the regions of this file
//! verbatim, so a chapter cannot show code that no longer works.
//!
//! The model is the two-species Cro/CI network of the format's own documentation, as a
//! CSV directory under `examples/io_logical/fixtures/tabular_qual_cro/`.

use biodivine_lib_io_logical::{UpdateFunction, VariableName, tabular_qual};
use biodivine_lib_io_tabular_qual::{Level, Species, TabularQualModel, Transition};

/// The fixture: a CSV directory with the three sheets of the model.
const FIXTURE: &str = "examples/io_logical/fixtures/tabular_qual_cro";

fn main() {
    // ANCHOR: read
    // Reading touches the file system, as the name says: every `*.csv` file of the
    // directory is one sheet, in file-name order. The four sheets of the format are
    // Species and Transitions (required) and Model and Interactions (optional).
    let parsed =
        TabularQualModel::read_path(FIXTURE).expect("the fixture is a valid model");
    assert!(parsed.warnings().is_empty());
    let model = parsed.into_value();

    let sheets: Vec<&str> = model.sheets().iter().map(|sheet| sheet.name()).collect();
    assert_eq!(sheets, ["Interactions", "Species", "Transitions"]);

    // The Species sheet holds the variables with their maximum and initial levels.
    let species = model.species_sheet().expect("the Species sheet");
    let ci = species.find("CI").expect("CI");
    assert_eq!(ci.max_level().map(|level| level.value()), Some(3));
    assert_eq!(ci.initial_level().map(|level| level.value()), Some(0));

    // The rows of one target are one update function, read back by descending level:
    // the highest level whose rule holds is selected, and the default is level 0.
    let transitions = model.transitions_sheet().expect("the Transitions sheet");
    let cro = transitions
        .update_functions()
        .find(|function| function.target() == "Cro")
        .expect("Cro has rules");
    let levels: Vec<u32> = cro
        .terms()
        .iter()
        .map(|term| term.level().value())
        .collect();
    assert_eq!(levels, [3, 2, 1]);
    assert_eq!(cro.default_level().value(), 0);

    // The optional Interactions sheet annotates the pairwise relations with their
    // sign.
    let interactions = model.interactions_sheet().expect("the Interactions sheet");
    let signs: Vec<(&str, &str, Option<&str>)> = interactions
        .entries()
        .iter()
        .map(|entry| (entry.source(), entry.target(), entry.sign()))
        .collect();
    assert_eq!(
        signs,
        [
            ("CI", "Cro", Some("negative")),
            ("Cro", "CI", Some("negative"))
        ]
    );
    // ANCHOR_END: read

    // ANCHOR: edit
    // Editing works on the sheets directly: a species is a row, a rule is a row, and
    // both keep their place. The natural way to build a rule expression is to parse a
    // line of the format and clone the parsed rule out.
    let mut model = model;

    let rule_of = |text: &str| {
        TabularQualModel::parse(&format!(
            "=== Species.csv\nSpecies_ID,Name\nCI,CI\nCro,Cro\n\n\
             === Transitions.csv\nTarget,Level,Rule\nCI,1,{text}\n"
        ))
        .expect("the helper model is valid")
        .into_value()
        .transitions_sheet()
        .expect("the Transitions sheet")
        .entries()[0]
            .rule()
            .clone()
    };

    // A field of an existing row is replaced in place: the row keeps its place, and
    // the columns of the sheet are the ones the file already had.
    model
        .species_sheet_mut()
        .expect("the Species sheet")
        .entry_mut(0)
        .expect("CI")
        .set_initial_level(Some(Level::new(1)));

    // A new species and the rule that drives it, both appended. `add_transition`
    // checks the rule and its target against the species of the model.
    let mut n = Species::new();
    n.set_id("N");
    n.set_name("N protein");
    model
        .species_sheet_mut()
        .expect("the Species sheet")
        .add(n)
        .expect("a fresh id");
    model
        .add_transition(Transition::new("N", rule_of("Cro >= 2")))
        .expect("the target exists and the rule holds species of the model");

    // A rule added without a level takes the format's default; the row of `N` says
    // which level it selects.
    let sheet = model
        .transitions_sheet_mut()
        .expect("the Transitions sheet");
    let last = sheet.entries().len() - 1;
    sheet
        .entry_mut(last)
        .expect("the new rule")
        .set_level(Some(Level::new(1)));
    // ANCHOR_END: edit

    // ANCHOR: write
    // Writing gives the sheets back as `(file name, CSV text)` pairs, and a whole
    // model also has a text form that `parse` reads and `Display` writes, so
    // `parse(m.to_string()) == m`. The edited model reads exactly as written here.
    let parts = model.write_parts();
    let names: Vec<&str> = parts.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["Interactions.csv", "Species.csv", "Transitions.csv"]
    );
    let transitions_csv = parts
        .iter()
        .find(|(name, _)| name == "Transitions.csv")
        .expect("the Transitions sheet")
        .1
        .clone();
    assert!(transitions_csv.contains("N,1,Cro >= 2"));

    let text = model.to_string();
    let again = TabularQualModel::parse(&text)
        .expect("the written model parses")
        .into_value();
    assert_eq!(again, model);
    // ANCHOR_END: write

    // The conversion runs here as well, so the assertions of the chapter's
    // Conversion section are exercised by `cargo test` as well as by pytest.
    // The converter reads the sheets into the common model: the species keep their
    // order and become variables with their maximum and initial levels, the rows of a
    // target become one update function, and the interactions become regulations.
    // Everything the common model has no place for is a report entry, never a silent
    // loss: here, the transition ids of the rows.
    let conversion = tabular_qual::to_logical(&model).expect("the model converts");
    let reported: Vec<(&str, Option<&str>)> = conversion
        .report()
        .entries()
        .iter()
        .map(|entry| (entry.code(), entry.variable().map(|name| name.as_str())))
        .collect();
    assert_eq!(
        reported,
        [
            ("transition-id-dropped", Some("Cro")),
            ("transition-id-dropped", Some("CI")),
        ]
    );

    let logical = conversion.value();
    let cro = logical
        .find_variable(&VariableName::new("Cro").unwrap())
        .expect("Cro");
    match cro.update_function() {
        UpdateFunction::Specified {
            terms,
            default_level,
        } => {
            let levels: Vec<u32> =
                terms.iter().map(|term| term.level().value()).collect();
            assert_eq!(levels, [3, 2, 1]);
            assert_eq!(default_level.value(), 0);
        }
        UpdateFunction::Unknown => panic!("Cro has rules"),
    }
    let regulations: Vec<(&str, &str)> = logical
        .regulations()
        .iter()
        .map(|regulation| (regulation.source().as_str(), regulation.target().as_str()))
        .collect();
    assert_eq!(
        regulations,
        [("CI", "Cro"), ("Cro", "CI")],
        "the interactions became regulations"
    );

    println!("the spreadsheet model reads, edits, writes and converts");
}
