// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::allocation_counter::AllocationCounter;
use faction::command::Command;
use faction::config::Config;
use faction::faction::Faction;
use faction::instance::instance_id::InstanceId;
use faction::no_op_observer::NoOpObserver;
use faction::quorum_policy::QuorumPolicy;
use std::iter::once;

const NODE: u64 = 1;

// One call measured alone, on a node of the peers given, new or driven to
// concluded first: how far the most it held during the call rose above what
// its receipt holds once the call is answered -- what the call made and let
// go of on the way. The command is built before the counter starts.
pub struct SingleCall<'a> {
    counter: &'a dyn AllocationCounter,
    peers: u64,
    concluded: bool,
}

impl<'a> SingleCall<'a> {
    pub fn new(counter: &'a dyn AllocationCounter, peers: u64, concluded: bool) -> Self {
        Self {
            counter,
            peers,
            concluded,
        }
    }

    pub fn excess(&self, command: Command) -> isize {
        let mut faction = Faction::new(
            Config::new(
                InstanceId {
                    node: NODE,
                    incarnation: 1,
                },
                (NODE..=self.peers).collect(),
                QuorumPolicy::new(self.peers as usize),
                1,
                0,
                false,
                1,
            ),
            Box::new(NoOpObserver),
        );
        if self.concluded {
            for signal in self.conclusion() {
                let _ = faction.process(signal);
            }
        }
        self.counter.start();
        let receipt = faction.process(command);
        let excess = self.counter.peak() - self.counter.live();
        self.counter.stop();
        drop(receipt);
        excess
    }

    fn conclusion(&self) -> Vec<Command> {
        (NODE + 1..=self.peers)
            .map(|peer_id| Command::ParticipationObserved { peer_id, epoch: 0 })
            .chain(once(Command::LocalParticipationCompleted))
            .chain(
                (NODE + 1..=self.peers).map(|peer_id| Command::ReadyObserved { peer_id, epoch: 0 }),
            )
            .collect()
    }
}
