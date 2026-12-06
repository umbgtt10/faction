// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, one call alone: a call that changes nothing -- a probe, a
// command the stage does not admit -- makes its receipt and nothing more, the
// view and the commands admissible next; the most it holds is what it answers.

use crate::support::installed::ALLOCATOR;
use faction::command::Command;
use faction_memory::single_call::SingleCall;

const PEERS: u64 = 4;

#[test]
fn excess_of_a_command_a_concluded_node_does_not_admit_is_nothing() {
    // Arrange
    let call = SingleCall::new(&ALLOCATOR, PEERS, true);

    // Act
    let excess = call.excess(Command::LocalParticipationCompleted);

    // Assert
    assert_eq!(excess, 0);
}

#[test]
fn excess_of_a_probe_of_a_concluded_node_is_nothing() {
    // Arrange
    let call = SingleCall::new(&ALLOCATOR, PEERS, true);

    // Act
    let excess = call.excess(Command::Probe);

    // Assert
    assert_eq!(excess, 0);
}

#[test]
fn excess_of_a_probe_of_a_new_node_is_nothing() {
    // Arrange
    let call = SingleCall::new(&ALLOCATOR, PEERS, false);

    // Act
    let excess = call.excess(Command::Probe);

    // Assert
    assert_eq!(excess, 0);
}
