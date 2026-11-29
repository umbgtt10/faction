// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use super::builder::{Init, NEWCOMER};
use super::helpers::{
    addition_aborted, addition_committed, addition_requested, indirect_probes_missed,
    join_approved, join_rejected, join_requested, membership, membership_acknowledged,
    participation, peer_heard, probe_missed, proposal_declined, ready, removal_aborted,
    removal_committed, removal_requested, required_count_changed,
};
use faction::command::Command;

// What the matrix tier's sweep takes for each name the table gives: a node in
// each stage, and a command of each kind. A name it has nothing for is none,
// so a stage or a command the table gains fails the sweep until it is here.
pub struct Representatives;

impl Representatives {
    pub fn command(name: &str) -> Option<Command> {
        match name {
            "ParticipationObserved" => Some(participation(1)),
            "ReadyObserved" => Some(ready(1)),
            "LocalParticipationCompleted" => Some(Command::LocalParticipationCompleted),
            "DeadlineExpired" => Some(Command::DeadlineExpired),
            "JoinRequested" => Some(join_requested(8)),
            "JoinApproved" => Some(join_approved(8)),
            "JoinRejected" => Some(join_rejected(8)),
            "AdditionRequested" => Some(addition_requested(8)),
            "MembershipAcknowledged" => Some(membership_acknowledged(NEWCOMER)),
            "AdditionCommitted" => Some(addition_committed(8)),
            "AdditionAborted" => Some(addition_aborted(NEWCOMER)),
            "RemovalRequested" => Some(removal_requested(1)),
            "RemovalCommitted" => Some(removal_committed(1)),
            "RemovalAborted" => Some(removal_aborted(1)),
            "ProposalDeclined" => Some(proposal_declined(NEWCOMER)),
            "RequiredCountChanged" => Some(required_count_changed(3)),
            "MembershipReceived" => Some(membership(&[0, 1, 2, 3, 4], 5, 1)),
            "ProbeDue" => Some(Command::ProbeDue),
            "PeerHeard" => Some(peer_heard(1)),
            "ProbeMissed" => Some(probe_missed(1)),
            "IndirectProbesMissed" => Some(indirect_probes_missed(1)),
            "Probe" => Some(Command::Probe),
            _ => None,
        }
    }

    pub fn init(stage: &str) -> Option<Init> {
        match stage {
            "Initial" => Some(Init::Initial),
            "Pinging" => Some(Init::Fresh),
            "Collecting" => Some(Init::CollectingNoReadiness),
            "Bootstrapped" => Some(Init::Bootstrapped),
            "Coordinating" => Some(Init::Coordinating),
            "Reconfiguring" => Some(Init::Reconfiguring),
            "Removed" => Some(Init::Removed),
            _ => None,
        }
    }
}
