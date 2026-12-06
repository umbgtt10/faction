// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::instance::peer_id::PeerId;
use alloc::vec;
use alloc::vec::Vec;

use crate::cluster_view::ClusterView;
use crate::command::Command;
use crate::command_kind::CommandKind;
use crate::config::Config;
use crate::outcome::Outcome;
use crate::state::State;
use crate::states::bootstrapped::Bootstrapped;
use crate::states::collecting::Collecting;
use crate::states::coordinating::Coordinating;
use crate::states::epoch_rule::EpochRule;
use crate::states::initial::Initial;
use crate::states::pinging::Pinging;
use crate::states::reconfiguring::Reconfiguring;
use crate::states::removed::Removed;
use crate::types::Epoch;

// What each stage admits, as §5 writes it down, each in the kinds' order --
// `Probe` in every one.
const INITIAL: [CommandKind; 11] = [
    CommandKind::ParticipationObserved,
    CommandKind::ReadyObserved,
    CommandKind::LocalParticipationCompleted,
    CommandKind::JoinRequested,
    CommandKind::JoinApproved,
    CommandKind::JoinRejected,
    CommandKind::AdditionCommitted,
    CommandKind::RemovalCommitted,
    CommandKind::RequiredCountChanged,
    CommandKind::MembershipReceived,
    CommandKind::Probe,
];

const PINGING: [CommandKind; 12] = [
    CommandKind::ParticipationObserved,
    CommandKind::ReadyObserved,
    CommandKind::LocalParticipationCompleted,
    CommandKind::DeadlineExpired,
    CommandKind::JoinRequested,
    CommandKind::JoinApproved,
    CommandKind::JoinRejected,
    CommandKind::AdditionCommitted,
    CommandKind::RemovalCommitted,
    CommandKind::RequiredCountChanged,
    CommandKind::MembershipReceived,
    CommandKind::Probe,
];

const COLLECTING: [CommandKind; 11] = [
    CommandKind::ParticipationObserved,
    CommandKind::ReadyObserved,
    CommandKind::DeadlineExpired,
    CommandKind::JoinRequested,
    CommandKind::JoinApproved,
    CommandKind::JoinRejected,
    CommandKind::AdditionCommitted,
    CommandKind::RemovalCommitted,
    CommandKind::RequiredCountChanged,
    CommandKind::MembershipReceived,
    CommandKind::Probe,
];

const BOOTSTRAPPED: [CommandKind; 15] = [
    CommandKind::ParticipationObserved,
    CommandKind::JoinRequested,
    CommandKind::JoinApproved,
    CommandKind::JoinRejected,
    CommandKind::AdditionRequested,
    CommandKind::AdditionCommitted,
    CommandKind::RemovalRequested,
    CommandKind::RemovalCommitted,
    CommandKind::RequiredCountChanged,
    CommandKind::MembershipReceived,
    CommandKind::ProbeDue,
    CommandKind::PeerHeard,
    CommandKind::ProbeMissed,
    CommandKind::IndirectProbesMissed,
    CommandKind::Probe,
];

const COORDINATING: [CommandKind; 18] = [
    CommandKind::ParticipationObserved,
    CommandKind::JoinRequested,
    CommandKind::JoinRejected,
    CommandKind::AdditionRequested,
    CommandKind::MembershipAcknowledged,
    CommandKind::AdditionCommitted,
    CommandKind::AdditionAborted,
    CommandKind::RemovalRequested,
    CommandKind::RemovalCommitted,
    CommandKind::RemovalAborted,
    CommandKind::ProposalDeclined,
    CommandKind::RequiredCountChanged,
    CommandKind::MembershipReceived,
    CommandKind::ProbeDue,
    CommandKind::PeerHeard,
    CommandKind::ProbeMissed,
    CommandKind::IndirectProbesMissed,
    CommandKind::Probe,
];

const RECONFIGURING: [CommandKind; 16] = [
    CommandKind::ParticipationObserved,
    CommandKind::JoinRequested,
    CommandKind::JoinRejected,
    CommandKind::MembershipAcknowledged,
    CommandKind::AdditionCommitted,
    CommandKind::AdditionAborted,
    CommandKind::RemovalCommitted,
    CommandKind::RemovalAborted,
    CommandKind::ProposalDeclined,
    CommandKind::RequiredCountChanged,
    CommandKind::MembershipReceived,
    CommandKind::ProbeDue,
    CommandKind::PeerHeard,
    CommandKind::ProbeMissed,
    CommandKind::IndirectProbesMissed,
    CommandKind::Probe,
];

const REMOVED: [CommandKind; 2] = [CommandKind::MembershipReceived, CommandKind::Probe];

#[derive(Clone)]
pub enum Stage<P: PeerId = u64> {
    Initial(Initial<P>),
    Pinging(Pinging<P>),
    Collecting(Collecting<P>),
    Bootstrapped(Bootstrapped<P>),
    Coordinating(Coordinating<P>),
    Reconfiguring(Reconfiguring<P>),
    Removed(Removed<P>),
}

impl<P: PeerId> Stage<P> {
    // The commands the stage admits, as §5 writes them down: read off the
    // stage, never found by stepping the stage on a command of every kind.
    #[must_use]
    pub fn admissible_commands(&self) -> Vec<CommandKind> {
        self.admitted().to_vec()
    }

    fn admitted(&self) -> &'static [CommandKind] {
        match self {
            Self::Initial(_) => &INITIAL,
            Self::Pinging(_) => &PINGING,
            Self::Collecting(_) => &COLLECTING,
            Self::Bootstrapped(_) => &BOOTSTRAPPED,
            Self::Coordinating(_) => &COORDINATING,
            Self::Reconfiguring(_) => &RECONFIGURING,
            Self::Removed(_) => &REMOVED,
        }
    }

    fn current(&self) -> &dyn State<P> {
        match self {
            Self::Initial(initial) => initial,
            Self::Pinging(pinging) => pinging,
            Self::Collecting(collecting) => collecting,
            Self::Bootstrapped(bootstrapped) => bootstrapped,
            Self::Coordinating(coordinating) => coordinating,
            Self::Reconfiguring(reconfiguring) => reconfiguring,
            Self::Removed(removed) => removed,
        }
    }
}

// A command the stage admits is answered by the stage, but a commit or a
// membership the node holds already, which its epoch answers (§16).
impl<P: PeerId> State<P> for Stage<P> {
    fn step(
        &self,
        command: Command<P>,
        config: &Config<P>,
        epoch: Epoch,
    ) -> Option<(Vec<Outcome<P>>, Stage<P>)> {
        let held = EpochRule::new(epoch).held(&command);
        let answer = self.current().step(command, config, epoch)?;
        Some(held.map_or(answer, |ignored| (vec![ignored], self.clone())))
    }

    fn cluster_view(&self, previous: &ClusterView<P>) -> ClusterView<P> {
        self.current().cluster_view(previous)
    }
}
