// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use super::builder::{Init, build};
use super::representatives::Representatives;
use crate::support::matrix_table::MatrixTable;
use crate::support::spec_files::SpecFiles;
use crate::support::spec_writer::SpecWriter;
use faction::command::Command;

// Where the node `init` builds departs, answering `command` -- the table's
// `name` -- from every row that may decide it in `stage`: nothing if one
// decided it.
fn departure(
    table: &MatrixTable,
    stage: &str,
    init: Init,
    name: &str,
    command: Command,
) -> Option<String> {
    let mut faction = build(init);
    let before = table.stage_of(&SpecWriter::result(&faction.process(Command::Probe).output));
    let written = SpecWriter::command(&command);
    let result = SpecWriter::result(&faction.process(command).output);
    let rows = table.rows_deciding(stage, name);
    if before != stage {
        Some(format!(
            "{stage}, {name}: {init:?} builds a node in {before}"
        ))
    } else if written.get(name).is_none() {
        Some(format!("{stage}, {name}: {written} is no {name}"))
    } else if rows
        .iter()
        .all(|row| !table.departures(row, &before, &written, &result).is_empty())
    {
        Some(format!(
            "{stage}, {name}: {written} answered as none of {rows:?}: {result}"
        ))
    } else {
        None
    }
}

#[test]
fn process_of_every_stage_and_command_the_table_names_answers_as_a_row_of_the_pair() {
    // Arrange
    let table = MatrixTable::new(SpecFiles::matrix());
    let stages = table.stages();
    let commands = table.commands();
    let unmapped: Vec<String> = stages
        .iter()
        .filter(|stage| Representatives::init(stage).is_none())
        .map(|stage| format!("the stage {stage}"))
        .chain(
            commands
                .iter()
                .filter(|name| Representatives::command(name).is_none())
                .map(|name| format!("the command {name}")),
        )
        .collect();

    // Act
    let departures: Vec<String> = stages
        .iter()
        .flat_map(|stage| commands.iter().map(move |name| (stage, name)))
        .filter_map(|(stage, name)| {
            Representatives::init(stage)
                .zip(Representatives::command(name))
                .and_then(|(init, command)| departure(&table, stage, init, name, command))
        })
        .collect();

    // Assert
    assert!(
        unmapped.is_empty(),
        "the sweep has nothing for {unmapped:?}"
    );
    assert!(departures.is_empty(), "{departures:#?}");
}
