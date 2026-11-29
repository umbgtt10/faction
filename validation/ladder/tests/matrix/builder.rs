// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec;
use faction::command::Command;
use faction::config::Config;
use faction::faction::Faction;
use faction::instance::instance_id::InstanceId;
use faction::no_op_observer::NoOpObserver;
use faction::quorum_policy::QuorumPolicy;

// The changes a coordinating node may hold in flight at once.
pub const BOUND: usize = 2;
// The epoch a node built at an epoch holds: the count's commit took it there.
pub const EPOCH: u64 = 2;
// The peer whose addition a reconfiguring node has in flight.
pub const NEWCOMER: u64 = 9;
// The periods a patient node lets a member miss before it suspects it.
pub const PATIENCE: usize = 2;
// The second member a node suspects, beside SUSPECT.
pub const SECOND_SUSPECT: u64 = 3;
// The member a removing node suspects, and whose removal it has in flight.
pub const SUSPECT: u64 = 4;
pub const THRESHOLD: usize = 5;

pub fn build(init: Init) -> Faction {
    let mut faction = Faction::new(
        Config::new(
            InstanceId {
                node: 0,
                incarnation: 1,
            },
            vec![0, 1, 2, 3, 4],
            QuorumPolicy::new(THRESHOLD),
            if matches!(init, Init::CoordinatingPatient) {
                PATIENCE
            } else {
                1
            },
            0,
            matches!(init, Init::InitialProvisionalAtEpoch),
            init.changes_in_flight(),
        ),
        Box::new(NoOpObserver),
    );
    if !matches!(
        init,
        Init::Initial | Init::InitialAtEpoch | Init::InitialProvisionalAtEpoch
    ) {
        let _ = faction
            .process(Command::ParticipationObserved {
                peer_id: 99,
                epoch: 0,
            })
            .output;
    }
    match init {
        Init::Initial | Init::InitialAtEpoch | Init::InitialProvisionalAtEpoch => {}
        Init::Fresh => {}
        Init::PingingPeer1Confirmed => {
            let _ = faction
                .process(Command::ParticipationObserved {
                    peer_id: 1,
                    epoch: 0,
                })
                .output;
        }
        Init::PingingP2Threshold => {
            for peer in 0..5 {
                let _ = faction
                    .process(Command::ReadyObserved {
                        peer_id: peer,
                        epoch: 0,
                    })
                    .output;
            }
        }
        Init::CollectingNoReadiness | Init::CollectingAtEpoch => {
            let _ = faction.process(Command::LocalParticipationCompleted).output;
        }
        Init::CollectingPeer1Confirmed => {
            let _ = faction.process(Command::LocalParticipationCompleted).output;
            let _ = faction
                .process(Command::ReadyObserved {
                    peer_id: 1,
                    epoch: 0,
                })
                .output;
        }
        Init::CollectingAlmostQuorum => {
            let _ = faction.process(Command::LocalParticipationCompleted).output;
            for peer in 1..4 {
                let _ = faction
                    .process(Command::ReadyObserved {
                        peer_id: peer,
                        epoch: 0,
                    })
                    .output;
            }
        }
        Init::Bootstrapped | Init::BootstrappedAtEpoch => {
            let _ = faction.process(Command::LocalParticipationCompleted).output;
            for peer in 1..5 {
                let _ = faction
                    .process(Command::ReadyObserved {
                        peer_id: peer,
                        epoch: 0,
                    })
                    .output;
            }
        }
        Init::TimedOut => {
            let _ = faction.process(Command::DeadlineExpired).output;
        }
        Init::Suspecting
        | Init::Removing
        | Init::RemovingRevived
        | Init::CoordinatingRemoving
        | Init::CoordinatingRemovingRevived => {
            let _ = faction.process(Command::LocalParticipationCompleted).output;
            for peer in 1..5 {
                let _ = faction
                    .process(Command::ReadyObserved {
                        peer_id: peer,
                        epoch: 0,
                    })
                    .output;
            }
            let _ = faction
                .process(Command::IndirectProbesMissed { peer_id: SUSPECT })
                .output;
        }
        Init::Removed => {
            let _ = faction.process(Command::LocalParticipationCompleted).output;
            for peer in 1..5 {
                let _ = faction
                    .process(Command::ReadyObserved {
                        peer_id: peer,
                        epoch: 0,
                    })
                    .output;
            }
            let _ = faction
                .process(Command::RemovalCommitted {
                    peer_id: 0,
                    epoch: 0,
                })
                .output;
        }
        Init::Reconfiguring
        | Init::ReconfiguringAcknowledged
        | Init::ReconfiguringAtEpoch
        | Init::Coordinating
        | Init::CoordinatingAcknowledged
        | Init::CoordinatingAlone
        | Init::CoordinatingAtEpoch
        | Init::CoordinatingPatient
        | Init::CoordinatingSuspecting
        | Init::CoordinatingSuspectingTwo => {
            let _ = faction.process(Command::LocalParticipationCompleted).output;
            for peer in 1..5 {
                let _ = faction
                    .process(Command::ReadyObserved {
                        peer_id: peer,
                        epoch: 0,
                    })
                    .output;
            }
            let _ = faction
                .process(Command::AdditionRequested { peer_id: NEWCOMER })
                .output;
        }
    }
    if matches!(
        init,
        Init::ReconfiguringAcknowledged | Init::CoordinatingAcknowledged
    ) {
        let _ = faction
            .process(Command::MembershipAcknowledged {
                peer_id: NEWCOMER,
                epoch: 0,
            })
            .output;
    }
    if matches!(
        init,
        Init::Removing
            | Init::RemovingRevived
            | Init::CoordinatingRemoving
            | Init::CoordinatingRemovingRevived
    ) {
        let _ = faction
            .process(Command::RemovalRequested {
                peer_id: SUSPECT,
                leaves: None,
            })
            .output;
    }
    if matches!(
        init,
        Init::RemovingRevived | Init::CoordinatingRemovingRevived
    ) {
        let _ = faction
            .process(Command::PeerHeard { peer_id: SUSPECT })
            .output;
    }
    if matches!(
        init,
        Init::CoordinatingSuspecting | Init::CoordinatingSuspectingTwo
    ) {
        let _ = faction
            .process(Command::IndirectProbesMissed { peer_id: SUSPECT })
            .output;
    }
    if matches!(init, Init::CoordinatingSuspectingTwo) {
        let _ = faction
            .process(Command::IndirectProbesMissed {
                peer_id: SECOND_SUSPECT,
            })
            .output;
    }
    if matches!(init, Init::CoordinatingAlone) {
        for peer in 1..5 {
            let _ = faction
                .process(Command::RemovalCommitted {
                    peer_id: peer,
                    epoch: 0,
                })
                .output;
        }
    }
    if matches!(
        init,
        Init::InitialAtEpoch
            | Init::InitialProvisionalAtEpoch
            | Init::CollectingAtEpoch
            | Init::BootstrappedAtEpoch
            | Init::ReconfiguringAtEpoch
            | Init::CoordinatingAtEpoch
    ) {
        let _ = faction
            .process(Command::RequiredCountChanged {
                required_count: THRESHOLD,
                epoch: EPOCH,
            })
            .output;
    }
    faction
}

extern crate alloc;

#[derive(Debug, Clone, Copy)]
pub enum Init {
    Initial,
    Fresh,
    PingingPeer1Confirmed,
    PingingP2Threshold,
    CollectingNoReadiness,
    CollectingPeer1Confirmed,
    CollectingAlmostQuorum,
    Bootstrapped,
    TimedOut,
    Reconfiguring,
    ReconfiguringAcknowledged,
    Coordinating,
    Suspecting,
    Removing,
    RemovingRevived,
    Removed,
    InitialAtEpoch,
    CollectingAtEpoch,
    BootstrappedAtEpoch,
    ReconfiguringAtEpoch,
    InitialProvisionalAtEpoch,
    CoordinatingAcknowledged,
    CoordinatingAlone,
    CoordinatingAtEpoch,
    CoordinatingPatient,
    CoordinatingRemoving,
    CoordinatingRemovingRevived,
    CoordinatingSuspecting,
    CoordinatingSuspectingTwo,
}

impl Init {
    // The changes the node may hold in flight at once: a coordinating node's
    // bound, one for any other.
    fn changes_in_flight(self) -> usize {
        match self {
            Self::Coordinating
            | Self::CoordinatingAcknowledged
            | Self::CoordinatingAlone
            | Self::CoordinatingAtEpoch
            | Self::CoordinatingPatient
            | Self::CoordinatingRemoving
            | Self::CoordinatingRemovingRevived
            | Self::CoordinatingSuspecting
            | Self::CoordinatingSuspectingTwo => BOUND,
            _ => 1,
        }
    }
}
