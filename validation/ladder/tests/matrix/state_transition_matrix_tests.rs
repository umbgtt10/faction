// Copyright (c) 2025-2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use super::assertions::{Assert, verify};
use super::builder::{EPOCH, Init, NEWCOMER, SECOND_SUSPECT, SUSPECT, build};
use super::helpers::{
    addition_aborted, addition_committed, addition_requested, bootstrapped_admissible,
    collecting_admissible, coordinating_admissible, indirect_probes_missed, initial_admissible,
    join_approved, join_rejected, join_requested, membership, membership_acknowledged,
    participation, peer_heard, pinging_admissible, probe_missed, proposal_declined, ready,
    reconfiguring_admissible, removal_aborted, removal_committed, removal_requested,
    removed_admissible, required_count_changed,
};
use crate::support::matrix_table::MatrixTable;
use crate::support::spec_files::SpecFiles;
use crate::support::spec_writer::SpecWriter;
use alloc::vec;
use alloc::vec::Vec;
use faction::command::Command;
use faction::command_kind::CommandKind;
use faction::conclusion::Conclusion;
use faction::outcome::Outcome;
use faction::outcome::Outcome::*;
use faction::process_result::ProcessResult;
use faction::quorum::Quorum;
use faction::reconfiguration::Reconfiguration;
use rstest::rstest;

extern crate alloc;

#[rstest]
#[case::participation_timely_member(
    "participation-accepted",
    Init::Fresh,
    participation(1),
    &[ParticipationAccepted { peer_id: 1 }],
    &[Assert::PingingCount(1), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::participation_non_member(
    "non-member-before-completion",
    Init::Fresh,
    participation(99),
    &[NonMemberIgnored { peer_id: 99 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::participation_duplicate(
    "participation-duplicate",
    Init::PingingPeer1Confirmed,
    participation(1),
    &[DuplicateParticipationIgnored { peer_id: 1 }],
    &[Assert::PingingCount(1), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::ready_timely_member(
    "ready-before-completion",
    Init::Fresh,
    ready(1),
    &[ReadyAccepted { peer_id: 1 }],
    &[Assert::CollectingCount(1), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::ready_non_member(
    "non-member-before-completion",
    Init::Fresh,
    ready(99),
    &[NonMemberIgnored { peer_id: 99 }],
    &[Assert::CollectingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::ready_duplicate(
    "ready-duplicate",
    Init::CollectingPeer1Confirmed,
    ready(1),
    &[DuplicateReadyIgnored { peer_id: 1 }],
    &[Assert::CollectingCount(2), Assert::NotExited, Assert::LocalComplete],
    collecting_admissible(),
)]
#[case::ready_timely_triggers_quorum(
    "ready-concluded",
    Init::CollectingAlmostQuorum,
    ready(4),
    &[
        ReadyAccepted { peer_id: 4 },
        Concluded { mode: Conclusion::Bootstrapped },
    ],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::local_completion_transitions_to_collecting(
    "local-completed",
    Init::Fresh,
    Command::LocalParticipationCompleted,
    &[LocalParticipationCompleted, BroadcastLocalReady],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::local_completion_from_initial_transitions_to_collecting(
    "local-completed",
    Init::Initial,
    Command::LocalParticipationCompleted,
    &[LocalParticipationCompleted, BroadcastLocalReady],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::local_completion_with_preloaded_quorum(
    "local-concluded",
    Init::PingingP2Threshold,
    Command::LocalParticipationCompleted,
    &[
        LocalParticipationCompleted,
        BroadcastLocalReady,
        Concluded { mode: Conclusion::Bootstrapped },
    ],
    &[Assert::CollectingCount(5), Assert::LocalComplete, Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::local_completion_redundant_is_rejected(
    "not-admitted",
    Init::CollectingNoReadiness,
    Command::LocalParticipationCompleted,
    &[],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::deadline_missed_from_pinging(
    "deadline-missed",
    Init::Fresh,
    Command::DeadlineExpired,
    &[DeadlineMissed { confirmed_count: 0 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::deadline_missed_from_collecting(
    "deadline-missed",
    Init::CollectingNoReadiness,
    Command::DeadlineExpired,
    &[DeadlineMissed { confirmed_count: 1 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::bootstrapped_acknowledges_rejoin(
    "rejoin-acknowledged",
    Init::Bootstrapped,
    participation(1),
    &[AcknowledgeRejoin { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::initial_join_requested(
    "join-requested",
    Init::Initial,
    join_requested(99),
    &[EmitJoinRequest { peer_id: 99 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::initial_join_approved_new_member(
    "join-admitted",
    Init::Initial,
    join_approved(99),
    &[MemberAdmitted { peer_id: 99 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::initial_join_approved_existing_member(
    "join-duplicate-member",
    Init::Initial,
    join_approved(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::initial_join_rejected(
    "join-denied",
    Init::Initial,
    join_rejected(99),
    &[JoinDenied { peer_id: 99 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::pinging_join_requested(
    "join-requested",
    Init::Fresh,
    join_requested(99),
    &[EmitJoinRequest { peer_id: 99 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::pinging_join_approved_new_member(
    "join-admitted",
    Init::Fresh,
    join_approved(99),
    &[MemberAdmitted { peer_id: 99 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::pinging_join_approved_existing_member(
    "join-duplicate-member",
    Init::Fresh,
    join_approved(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::pinging_join_rejected(
    "join-denied",
    Init::Fresh,
    join_rejected(99),
    &[JoinDenied { peer_id: 99 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::collecting_join_requested(
    "join-requested",
    Init::CollectingNoReadiness,
    join_requested(99),
    &[EmitJoinRequest { peer_id: 99 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::collecting_join_approved_new_member(
    "join-admitted",
    Init::CollectingNoReadiness,
    join_approved(99),
    &[MemberAdmitted { peer_id: 99 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::collecting_join_approved_existing_member(
    "join-duplicate-member",
    Init::CollectingNoReadiness,
    join_approved(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::collecting_join_rejected(
    "join-denied",
    Init::CollectingNoReadiness,
    join_rejected(99),
    &[JoinDenied { peer_id: 99 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::collecting_acknowledges_member_participation(
    "rejoin-acknowledged",
    Init::CollectingNoReadiness,
    participation(1),
    &[AcknowledgeRejoin { peer_id: 1 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::collecting_ignores_non_member_participation(
    "non-member",
    Init::CollectingNoReadiness,
    participation(99),
    &[NonMemberIgnored { peer_id: 99 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::bootstrapped_join_requested(
    "join-requested",
    Init::Bootstrapped,
    join_requested(99),
    &[EmitJoinRequest { peer_id: 99 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_join_approved_new_member(
    "join-admitted",
    Init::Bootstrapped,
    join_approved(99),
    &[MemberAdmitted { peer_id: 99 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_join_approved_existing_member(
    "join-duplicate-member",
    Init::Bootstrapped,
    join_approved(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_join_rejected(
    "join-denied",
    Init::Bootstrapped,
    join_rejected(99),
    &[JoinDenied { peer_id: 99 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::pinging_join_requested_existing_member(
    "join-requested",
    Init::Fresh,
    join_requested(1),
    &[EmitJoinRequest { peer_id: 1 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::timed_out_join_requested(
    "join-requested",
    Init::TimedOut,
    join_requested(99),
    &[EmitJoinRequest { peer_id: 99 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::collecting_accepts_readiness_below_the_required_count(
    "ready-accepted",
    Init::CollectingNoReadiness,
    ready(1),
    &[ReadyAccepted { peer_id: 1 }],
    &[Assert::CollectingCount(2), Assert::NotExited, Assert::LocalComplete],
    collecting_admissible(),
)]
#[case::bootstrapped_ignores_non_member_participation(
    "non-member",
    Init::Bootstrapped,
    participation(99),
    &[NonMemberIgnored { peer_id: 99 }],
    &[Assert::CollectingCount(5), Assert::Exited],
    bootstrapped_admissible(),
)]
#[case::initial_addition_committed_new_member(
    "addition-committed",
    Init::Initial,
    addition_committed(9),
    &[MemberAdmitted { peer_id: 9 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::initial_addition_committed_existing_member(
    "commit-member",
    Init::Initial,
    addition_committed(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::initial_required_count_changed(
    "count-set",
    Init::Initial,
    required_count_changed(3),
    &[RequiredCountSet { required_count: 3 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::pinging_addition_committed_new_member(
    "addition-committed",
    Init::Fresh,
    addition_committed(9),
    &[MemberAdmitted { peer_id: 9 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::pinging_addition_committed_existing_member(
    "commit-member",
    Init::Fresh,
    addition_committed(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::pinging_required_count_changed(
    "count-set",
    Init::Fresh,
    required_count_changed(3),
    &[RequiredCountSet { required_count: 3 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::collecting_addition_committed_new_member(
    "addition-committed",
    Init::CollectingNoReadiness,
    addition_committed(9),
    &[MemberAdmitted { peer_id: 9 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::collecting_addition_committed_existing_member(
    "commit-member",
    Init::CollectingNoReadiness,
    addition_committed(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::collecting_required_count_changed_short(
    "count-set",
    Init::CollectingNoReadiness,
    required_count_changed(3),
    &[RequiredCountSet { required_count: 3 }],
    &[Assert::CollectingCount(1), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::collecting_required_count_changed_reached_concludes(
    "count-concluded",
    Init::CollectingNoReadiness,
    required_count_changed(1),
    &[RequiredCountSet { required_count: 1 }, Concluded { mode: Conclusion::Bootstrapped }],
    &[Assert::CollectingCount(1), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_addition_requested_newcomer(
    "addition-requested",
    Init::Bootstrapped,
    addition_requested(9),
    &[SendMembership { peer_id: 9 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::bootstrapped_addition_requested_member(
    "addition-member",
    Init::Bootstrapped,
    addition_requested(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_addition_committed_new_member(
    "addition-committed",
    Init::Bootstrapped,
    addition_committed(9),
    &[MemberAdmitted { peer_id: 9 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_addition_committed_existing_member(
    "commit-member",
    Init::Bootstrapped,
    addition_committed(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_required_count_changed(
    "count-set",
    Init::Bootstrapped,
    required_count_changed(3),
    &[RequiredCountSet { required_count: 3 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::reconfiguring_acknowledges_member_participation(
    "rejoin-acknowledged",
    Init::Reconfiguring,
    participation(1),
    &[AcknowledgeRejoin { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_ignores_the_newcomer_s_participation(
    "non-member",
    Init::Reconfiguring,
    participation(9),
    &[NonMemberIgnored { peer_id: 9 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_join_requested(
    "join-requested",
    Init::Reconfiguring,
    join_requested(8),
    &[EmitJoinRequest { peer_id: 8 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_join_rejected(
    "join-denied",
    Init::Reconfiguring,
    join_rejected(8),
    &[JoinDenied { peer_id: 8 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_acknowledgement_accepted(
    "acknowledgement-accepted",
    Init::Reconfiguring,
    membership_acknowledged(9),
    &[ProposeAddition { peer_id: 9 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_acknowledgement_from_another_peer(
    "acknowledgement-ignored",
    Init::Reconfiguring,
    membership_acknowledged(8),
    &[AcknowledgementIgnored { peer_id: 8 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_acknowledgement_repeated(
    "acknowledgement-ignored",
    Init::ReconfiguringAcknowledged,
    membership_acknowledged(9),
    &[AcknowledgementIgnored { peer_id: 9 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_addition_completed(
    "addition-completed",
    Init::ReconfiguringAcknowledged,
    addition_committed(9),
    &[MemberAdmitted { peer_id: 9 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::reconfiguring_addition_committed_of_another_peer(
    "addition-committed",
    Init::Reconfiguring,
    addition_committed(8),
    &[MemberAdmitted { peer_id: 8 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_addition_committed_of_a_member(
    "commit-member",
    Init::Reconfiguring,
    addition_committed(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_addition_aborted(
    "addition-aborted",
    Init::Reconfiguring,
    addition_aborted(9),
    &[AdditionWithdrawn { peer_id: 9 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    bootstrapped_admissible(),
)]
#[case::reconfiguring_abort_of_another_peer(
    "abort-ignored",
    Init::Reconfiguring,
    addition_aborted(8),
    &[AbortIgnored { peer_id: 8 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_required_count_changed(
    "count-set",
    Init::Reconfiguring,
    required_count_changed(3),
    &[RequiredCountSet { required_count: 3 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Conclusion(Conclusion::Bootstrapped)],
    reconfiguring_admissible(),
)]
#[case::bootstrapped_probe_due(
    "probe-due",
    Init::Bootstrapped,
    Command::ProbeDue,
    &[SendProbe { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_peer_heard(
    "alive-noted",
    Init::Bootstrapped,
    peer_heard(1),
    &[AliveNoted { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_peer_heard_from_itself(
    "liveness-self",
    Init::Bootstrapped,
    peer_heard(0),
    &[SelfIgnored { peer_id: 0 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_probe_missed_of_a_non_member(
    "liveness-non-member",
    Init::Bootstrapped,
    probe_missed(8),
    &[NonMemberIgnored { peer_id: 8 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_probe_missed(
    "probe-missed",
    Init::Bootstrapped,
    probe_missed(2),
    &[SendIndirectProbes {
        peer_id: 2,
        via: vec![3, 4, 1],
    }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_indirect_probes_missed(
    "suspicion-loses-quorum",
    Init::Bootstrapped,
    indirect_probes_missed(1),
    &[PeerSuspected { peer_id: 1 }, QuorumLost],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::SuspectedCount(1), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_required_count_raised_past_the_members(
    "count-loses-quorum",
    Init::Bootstrapped,
    required_count_changed(6),
    &[RequiredCountSet { required_count: 6 }, QuorumLost],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::reconfiguring_probe_due(
    "probe-due",
    Init::Reconfiguring,
    Command::ProbeDue,
    &[SendProbe { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_peer_heard(
    "alive-noted",
    Init::Reconfiguring,
    peer_heard(2),
    &[AliveNoted { peer_id: 2 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_probe_missed_of_the_newcomer(
    "liveness-non-member",
    Init::Reconfiguring,
    probe_missed(9),
    &[NonMemberIgnored { peer_id: 9 }],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_indirect_probes_missed(
    "suspicion-loses-quorum",
    Init::Reconfiguring,
    indirect_probes_missed(3),
    &[PeerSuspected { peer_id: 3 }, QuorumLost],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::SuspectedCount(1), Assert::Quorum(Quorum::Lost)],
    reconfiguring_admissible(),
)]
#[case::bootstrapped_removal_requested_of_a_non_member(
    "removal-non-member",
    Init::Bootstrapped,
    removal_requested(8),
    &[NonMemberIgnored { peer_id: 8 }],
    &[Assert::MemberCount(5), Assert::Exited],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_removal_refused_for_the_quorum(
    "removal-refused",
    Init::Bootstrapped,
    removal_requested(1),
    &[RemovalRefused { peer_id: 1 }],
    &[Assert::MemberCount(5), Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_own_removal_refused_for_the_quorum(
    "removal-refused",
    Init::Bootstrapped,
    removal_requested(0),
    &[RemovalRefused { peer_id: 0 }],
    &[Assert::MemberCount(5), Assert::Exited],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_removal_of_a_suspect_requested(
    "removal-requested",
    Init::Suspecting,
    removal_requested(4),
    &[ProposeRemoval { peer_id: 4 }],
    &[Assert::MemberCount(5), Assert::Exited, Assert::SuspectedCount(1)],
    reconfiguring_admissible(),
)]
#[case::removing_removal_aborted(
    "removal-aborted",
    Init::Removing,
    removal_aborted(4),
    &[RemovalWithdrawn { peer_id: 4 }],
    &[Assert::MemberCount(5), Assert::Exited],
    bootstrapped_admissible(),
)]
#[case::removing_abort_of_another_peer(
    "abort-ignored",
    Init::Removing,
    removal_aborted(3),
    &[AbortIgnored { peer_id: 3 }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::removing_abort_of_an_addition(
    "abort-ignored",
    Init::Removing,
    addition_aborted(4),
    &[AbortIgnored { peer_id: 4 }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::reconfiguring_abort_of_a_removal(
    "abort-ignored",
    Init::Reconfiguring,
    removal_aborted(9),
    &[AbortIgnored { peer_id: 9 }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::coordinating_duplicate_change(
    "change-duplicate",
    Init::Coordinating,
    addition_requested(NEWCOMER),
    &[DuplicateChangeIgnored { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_addition_requested_reaches_the_bound(
    "addition-requested",
    Init::Coordinating,
    addition_requested(8),
    &[SendMembership { peer_id: 8 }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::coordinating_removal_refused(
    "removal-refused",
    Init::Coordinating,
    removal_requested(4),
    &[RemovalRefused { peer_id: 4 }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_addition_aborted(
    "addition-aborted",
    Init::Coordinating,
    addition_aborted(NEWCOMER),
    &[AdditionWithdrawn { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    bootstrapped_admissible(),
)]
#[case::reconfiguring_decline_before_the_acknowledgement(
    "decline-ignored",
    Init::Reconfiguring,
    proposal_declined(NEWCOMER),
    &[DeclineIgnored { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::removing_decline_of_another_peer(
    "decline-ignored",
    Init::Removing,
    proposal_declined(3),
    &[DeclineIgnored { peer_id: 3 }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::acknowledged_decline_proposes_the_addition_again(
    "decline-addition",
    Init::ReconfiguringAcknowledged,
    proposal_declined(NEWCOMER),
    &[ProposeAddition { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::revived_decline_gives_the_removal_up(
    "decline-removal-refused",
    Init::RemovingRevived,
    proposal_declined(SUSPECT),
    &[RemovalRefused { peer_id: SUSPECT }],
    &[Assert::MemberCount(5), Assert::Exited],
    bootstrapped_admissible(),
)]
#[case::removing_decline_of_a_suspect_proposes_it_again(
    "decline-removal",
    Init::Removing,
    proposal_declined(SUSPECT),
    &[ProposeRemoval { peer_id: SUSPECT }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::removing_acknowledgement_ignored(
    "acknowledgement-ignored",
    Init::Removing,
    membership_acknowledged(4),
    &[AcknowledgementIgnored { peer_id: 4 }],
    &[Assert::MemberCount(5), Assert::Exited],
    reconfiguring_admissible(),
)]
#[case::initial_removal_committed_of_a_non_member(
    "commit-non-member",
    Init::Initial,
    removal_committed(8),
    &[NonMemberIgnored { peer_id: 8 }],
    &[Assert::MemberCount(5), Assert::NotExited],
    initial_admissible(),
)]
#[case::collecting_removal_committed_of_a_non_member(
    "commit-non-member",
    Init::CollectingNoReadiness,
    removal_committed(8),
    &[NonMemberIgnored { peer_id: 8 }],
    &[Assert::MemberCount(5), Assert::LocalComplete],
    collecting_admissible(),
)]
#[case::initial_own_removal(
    "node-removed",
    Init::Initial,
    removal_committed(0),
    &[MemberRemoved { peer_id: 0 }],
    &[Assert::Removed, Assert::MemberCount(4), Assert::NotLocalComplete],
    removed_admissible(),
)]
#[case::bootstrapped_own_removal(
    "node-removed",
    Init::Bootstrapped,
    removal_committed(0),
    &[MemberRemoved { peer_id: 0 }],
    &[Assert::Removed, Assert::MemberCount(4), Assert::LocalComplete, Assert::CollectingCount(4), Assert::Quorum(Quorum::NotTracked)],
    removed_admissible(),
)]
#[case::removing_own_removal(
    "node-removed",
    Init::Removing,
    removal_committed(0),
    &[MemberRemoved { peer_id: 0 }],
    &[Assert::Removed, Assert::SuspectedCount(0)],
    removed_admissible(),
)]
#[case::removing_removal_completion_loses_the_quorum(
    "removal-completion-loses-quorum",
    Init::RemovingRevived,
    removal_committed(4),
    &[MemberRemoved { peer_id: 4 }, QuorumLost],
    &[Assert::MemberCount(4), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::removing_removal_completed(
    "removal-completed",
    Init::Removing,
    removal_committed(4),
    &[MemberRemoved { peer_id: 4 }],
    &[Assert::MemberCount(4), Assert::SuspectedCount(0), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::bootstrapped_removal_loses_the_quorum(
    "removal-loses-quorum",
    Init::Bootstrapped,
    removal_committed(1),
    &[MemberRemoved { peer_id: 1 }, QuorumLost],
    &[Assert::MemberCount(4), Assert::CollectingCount(4), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::reconfiguring_removal_loses_the_quorum(
    "removal-loses-quorum",
    Init::Reconfiguring,
    removal_committed(1),
    &[MemberRemoved { peer_id: 1 }, QuorumLost],
    &[Assert::MemberCount(4), Assert::Quorum(Quorum::Lost)],
    reconfiguring_admissible(),
)]
#[case::pinging_removal_committed(
    "removal-committed",
    Init::PingingPeer1Confirmed,
    removal_committed(1),
    &[MemberRemoved { peer_id: 1 }],
    &[Assert::MemberCount(4), Assert::PingingCount(0), Assert::NotExited],
    pinging_admissible(),
)]
#[case::collecting_removal_committed(
    "removal-committed",
    Init::CollectingPeer1Confirmed,
    removal_committed(1),
    &[MemberRemoved { peer_id: 1 }],
    &[Assert::MemberCount(4), Assert::CollectingCount(1), Assert::LocalComplete],
    collecting_admissible(),
)]
#[case::suspecting_removal_of_the_suspect_committed(
    "removal-committed",
    Init::Suspecting,
    removal_committed(4),
    &[MemberRemoved { peer_id: 4 }],
    &[Assert::MemberCount(4), Assert::SuspectedCount(0), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::claim_from_behind_before_completion(
    "claim-behind-before-completion",
    Init::InitialAtEpoch,
    participation(1),
    &[StaleEpochIgnored { peer_id: 1, epoch: 0 }, SendMembership { peer_id: 1 }],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::claim_from_behind_after_completion(
    "claim-behind",
    Init::CollectingAtEpoch,
    ready(1),
    &[StaleEpochIgnored { peer_id: 1, epoch: 0 }, SendMembership { peer_id: 1 }],
    &[Assert::CollectingCount(1), Assert::NotExited, Assert::LocalComplete],
    collecting_admissible(),
)]
#[case::acknowledgement_from_behind(
    "acknowledgement-behind",
    Init::ReconfiguringAtEpoch,
    membership_acknowledged(NEWCOMER),
    &[
        StaleEpochIgnored { peer_id: NEWCOMER, epoch: 0 },
        SendMembership { peer_id: NEWCOMER },
    ],
    &[Assert::Exited, Assert::MemberCount(5)],
    reconfiguring_admissible(),
)]
#[case::commit_held_already(
    "commit-held",
    Init::BootstrappedAtEpoch,
    Command::AdditionCommitted { peer_id: 7, epoch: EPOCH },
    &[CommitIgnored { epoch: EPOCH }],
    &[Assert::Exited, Assert::MemberCount(5)],
    bootstrapped_admissible(),
)]
#[case::membership_held_already(
    "membership-held",
    Init::Removed,
    membership(&[0, 1, 2, 3, 4], 5, 0),
    &[MembershipIgnored { epoch: 0 }],
    &[Assert::Removed, Assert::MemberCount(4)],
    removed_admissible(),
)]
#[case::membership_takes_a_removed_node_back(
    "membership-rejoined",
    Init::Removed,
    membership(&[0, 1, 2], 3, 1),
    &[MembershipAdopted { epoch: 1 }],
    &[Assert::MemberCount(3), Assert::PingingCount(0), Assert::CollectingCount(0), Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::membership_without_the_node(
    "membership-removes-node",
    Init::Bootstrapped,
    membership(&[1, 2, 3], 2, 1),
    &[MembershipAdopted { epoch: 1 }, MemberRemoved { peer_id: 0 }],
    &[Assert::Removed, Assert::MemberCount(3), Assert::Quorum(Quorum::NotTracked)],
    removed_admissible(),
)]
#[case::membership_concludes_collecting(
    "membership-concludes",
    Init::CollectingAlmostQuorum,
    membership(&[0, 1, 2, 3, 4], 4, 1),
    &[MembershipAdopted { epoch: 1 }, Concluded { mode: Conclusion::Bootstrapped }],
    &[Assert::Exited, Assert::CollectingCount(4), Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::abandonment_loses_the_quorum(
    "abandonment-loses-quorum",
    Init::Reconfiguring,
    membership(&[0, 1, 2, 3, 4], 6, 1),
    &[
        MembershipAdopted { epoch: 1 },
        ChangeAbandoned { reconfiguration: Reconfiguration::AdditionRequested { peer_id: NEWCOMER } },
        QuorumLost,
    ],
    &[Assert::Exited, Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::abandonment_restores_the_quorum(
    "abandonment-restores-quorum",
    Init::Removing,
    membership(&[0, 1, 2, 3], 4, 1),
    &[
        MembershipAdopted { epoch: 1 },
        ChangeAbandoned { reconfiguration: Reconfiguration::RemovalRequested { peer_id: SUSPECT, leaves: None } },
        QuorumRestored,
    ],
    &[Assert::Exited, Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::change_abandoned(
    "change-abandoned",
    Init::ReconfiguringAcknowledged,
    membership(&[0, 1, 2, 3, 4, NEWCOMER], 5, 1),
    &[
        MembershipAdopted { epoch: 1 },
        ChangeAbandoned { reconfiguration: Reconfiguration::AdditionAcknowledged { peer_id: NEWCOMER } },
    ],
    &[Assert::Exited, Assert::MemberCount(6), Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::adoption_loses_the_quorum(
    "adoption-loses-quorum",
    Init::Bootstrapped,
    membership(&[0, 1, 2, 3, 4], 6, 1),
    &[MembershipAdopted { epoch: 1 }, QuorumLost],
    &[Assert::Exited, Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::adoption_restores_the_quorum(
    "adoption-restores-quorum",
    Init::Suspecting,
    membership(&[0, 1, 2, 3], 4, 1),
    &[MembershipAdopted { epoch: 1 }, QuorumRestored],
    &[Assert::Exited, Assert::SuspectedCount(0), Assert::MemberCount(4)],
    bootstrapped_admissible(),
)]
#[case::membership_adopted_while_pinging(
    "membership-adopted",
    Init::PingingPeer1Confirmed,
    membership(&[0, 2, 3], 3, 1),
    &[MembershipAdopted { epoch: 1 }],
    &[Assert::PingingCount(0), Assert::MemberCount(3), Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::initial_probed(
    "probed",
    Init::Initial,
    Command::Probe,
    &[],
    &[Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::pinging_probed(
    "probed",
    Init::PingingPeer1Confirmed,
    Command::Probe,
    &[],
    &[Assert::PingingCount(1), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::collecting_probed(
    "probed",
    Init::CollectingPeer1Confirmed,
    Command::Probe,
    &[],
    &[Assert::CollectingCount(2), Assert::LocalComplete, Assert::NotExited],
    collecting_admissible(),
)]
#[case::bootstrapped_probed(
    "probed",
    Init::Bootstrapped,
    Command::Probe,
    &[],
    &[Assert::CollectingCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::coordinating_probed(
    "probed",
    Init::Coordinating,
    Command::Probe,
    &[],
    &[Assert::MemberCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::reconfiguring_probed(
    "probed",
    Init::Reconfiguring,
    Command::Probe,
    &[],
    &[Assert::MemberCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    reconfiguring_admissible(),
)]
#[case::removed_probed(
    "probed",
    Init::Removed,
    Command::Probe,
    &[],
    &[Assert::Removed, Assert::MemberCount(4), Assert::Quorum(Quorum::NotTracked)],
    removed_admissible(),
)]
#[case::initial_ready_timely_member(
    "ready-before-completion",
    Init::Initial,
    ready(1),
    &[ReadyAccepted { peer_id: 1 }],
    &[Assert::CollectingCount(1), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::initial_ready_non_member(
    "non-member-before-completion",
    Init::Initial,
    ready(99),
    &[NonMemberIgnored { peer_id: 99 }],
    &[Assert::CollectingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::initial_ready_from_behind(
    "claim-behind-before-completion",
    Init::InitialAtEpoch,
    ready(1),
    &[StaleEpochIgnored { peer_id: 1, epoch: 0 }, SendMembership { peer_id: 1 }],
    &[Assert::CollectingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::initial_provisional_ready_from_behind(
    "claim-behind-provisional-before-completion",
    Init::InitialProvisionalAtEpoch,
    ready(1),
    &[StaleEpochIgnored { peer_id: 1, epoch: 0 }],
    &[Assert::CollectingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    pinging_admissible(),
)]
#[case::initial_membership_held_already(
    "membership-held",
    Init::Initial,
    membership(&[0, 1, 2], 3, 0),
    &[MembershipIgnored { epoch: 0 }],
    &[Assert::MemberCount(5), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::initial_membership_without_the_node(
    "membership-removes-node",
    Init::Initial,
    membership(&[1, 2, 3], 2, 1),
    &[MembershipAdopted { epoch: 1 }, MemberRemoved { peer_id: 0 }],
    &[Assert::Removed, Assert::MemberCount(3), Assert::Quorum(Quorum::NotTracked)],
    removed_admissible(),
)]
#[case::initial_membership_adopted(
    "membership-adopted",
    Init::Initial,
    membership(&[0, 1, 2], 3, 1),
    &[MembershipAdopted { epoch: 1 }],
    &[Assert::MemberCount(3), Assert::PingingCount(0), Assert::NotExited, Assert::NotLocalComplete],
    initial_admissible(),
)]
#[case::coordinating_ignores_the_newcomer_s_participation(
    "non-member",
    Init::Coordinating,
    participation(NEWCOMER),
    &[NonMemberIgnored { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_participation_from_behind(
    "claim-behind",
    Init::CoordinatingAtEpoch,
    participation(1),
    &[StaleEpochIgnored { peer_id: 1, epoch: 0 }, SendMembership { peer_id: 1 }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_acknowledges_member_participation(
    "rejoin-acknowledged",
    Init::Coordinating,
    participation(1),
    &[AcknowledgeRejoin { peer_id: 1 }],
    &[Assert::CollectingCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_join_requested(
    "join-requested",
    Init::Coordinating,
    join_requested(8),
    &[EmitJoinRequest { peer_id: 8 }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_join_rejected(
    "join-denied",
    Init::Coordinating,
    join_rejected(8),
    &[JoinDenied { peer_id: 8 }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_acknowledgement_from_another_peer(
    "acknowledgement-ignored",
    Init::Coordinating,
    membership_acknowledged(8),
    &[AcknowledgementIgnored { peer_id: 8 }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_acknowledgement_repeated(
    "acknowledgement-ignored",
    Init::CoordinatingAcknowledged,
    membership_acknowledged(NEWCOMER),
    &[AcknowledgementIgnored { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_acknowledgement_from_behind(
    "acknowledgement-behind",
    Init::CoordinatingAtEpoch,
    membership_acknowledged(NEWCOMER),
    &[
        StaleEpochIgnored { peer_id: NEWCOMER, epoch: 0 },
        SendMembership { peer_id: NEWCOMER },
    ],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_acknowledgement_accepted(
    "acknowledgement-accepted",
    Init::Coordinating,
    membership_acknowledged(NEWCOMER),
    &[ProposeAddition { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_addition_commit_held_already(
    "commit-held",
    Init::CoordinatingAtEpoch,
    Command::AdditionCommitted { peer_id: NEWCOMER, epoch: EPOCH },
    &[CommitIgnored { epoch: EPOCH }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_addition_committed_of_a_member(
    "commit-member",
    Init::Coordinating,
    addition_committed(1),
    &[DuplicateMemberIgnored { peer_id: 1 }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_addition_completion_restores_the_quorum(
    "completion-restores-quorum",
    Init::CoordinatingSuspecting,
    addition_committed(NEWCOMER),
    &[MemberAdmitted { peer_id: NEWCOMER }, QuorumRestored],
    &[Assert::MemberCount(6), Assert::SuspectedCount(1), Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::coordinating_addition_completed(
    "addition-completed",
    Init::Coordinating,
    addition_committed(NEWCOMER),
    &[MemberAdmitted { peer_id: NEWCOMER }],
    &[Assert::MemberCount(6), Assert::Exited, Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::coordinating_addition_commit_restores_the_quorum(
    "commit-restores-quorum",
    Init::CoordinatingSuspecting,
    addition_committed(8),
    &[MemberAdmitted { peer_id: 8 }, QuorumRestored],
    &[Assert::MemberCount(6), Assert::SuspectedCount(1), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_addition_committed_of_another_peer(
    "addition-committed",
    Init::Coordinating,
    addition_committed(8),
    &[MemberAdmitted { peer_id: 8 }],
    &[Assert::MemberCount(6), Assert::Exited, Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_abort_of_the_newcomer_s_removal(
    "abort-ignored",
    Init::Coordinating,
    removal_aborted(NEWCOMER),
    &[AbortIgnored { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_removal_aborted(
    "removal-aborted",
    Init::CoordinatingRemoving,
    removal_aborted(SUSPECT),
    &[RemovalWithdrawn { peer_id: SUSPECT }],
    &[Assert::MemberCount(5), Assert::SuspectedCount(1), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::coordinating_decline_before_the_acknowledgement(
    "decline-ignored",
    Init::Coordinating,
    proposal_declined(NEWCOMER),
    &[DeclineIgnored { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_acknowledged_decline_proposes_the_addition_again(
    "decline-addition",
    Init::CoordinatingAcknowledged,
    proposal_declined(NEWCOMER),
    &[ProposeAddition { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_revived_decline_gives_the_removal_up(
    "decline-removal-refused",
    Init::CoordinatingRemovingRevived,
    proposal_declined(SUSPECT),
    &[RemovalRefused { peer_id: SUSPECT }],
    &[Assert::MemberCount(5), Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::coordinating_decline_of_a_suspect_proposes_it_again(
    "decline-removal",
    Init::CoordinatingRemoving,
    proposal_declined(SUSPECT),
    &[ProposeRemoval { peer_id: SUSPECT }],
    &[Assert::MemberCount(5), Assert::SuspectedCount(1)],
    coordinating_admissible(),
)]
#[case::coordinating_removal_commit_held_already(
    "commit-held",
    Init::CoordinatingAtEpoch,
    Command::RemovalCommitted { peer_id: 1, epoch: EPOCH },
    &[CommitIgnored { epoch: EPOCH }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_removal_committed_of_a_non_member(
    "commit-non-member",
    Init::Coordinating,
    removal_committed(8),
    &[NonMemberIgnored { peer_id: 8 }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_own_removal(
    "node-removed",
    Init::Coordinating,
    removal_committed(0),
    &[MemberRemoved { peer_id: 0 }],
    &[Assert::Removed, Assert::MemberCount(4), Assert::Quorum(Quorum::NotTracked)],
    removed_admissible(),
)]
#[case::coordinating_removal_completion_loses_the_quorum(
    "removal-completion-loses-quorum",
    Init::CoordinatingRemovingRevived,
    removal_committed(SUSPECT),
    &[MemberRemoved { peer_id: SUSPECT }, QuorumLost],
    &[Assert::MemberCount(4), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::coordinating_removal_completed(
    "removal-completed",
    Init::CoordinatingRemoving,
    removal_committed(SUSPECT),
    &[MemberRemoved { peer_id: SUSPECT }],
    &[Assert::MemberCount(4), Assert::SuspectedCount(0), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::coordinating_removal_loses_the_quorum(
    "removal-loses-quorum",
    Init::Coordinating,
    removal_committed(1),
    &[MemberRemoved { peer_id: 1 }, QuorumLost],
    &[Assert::MemberCount(4), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_removal_of_a_suspect_committed(
    "removal-committed",
    Init::CoordinatingSuspecting,
    removal_committed(SUSPECT),
    &[MemberRemoved { peer_id: SUSPECT }],
    &[Assert::MemberCount(4), Assert::SuspectedCount(0), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_count_commit_held_already(
    "commit-held",
    Init::CoordinatingAtEpoch,
    Command::RequiredCountChanged { required_count: 3, epoch: EPOCH },
    &[CommitIgnored { epoch: EPOCH }],
    &[Assert::MemberCount(5), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_required_count_raised_past_the_members(
    "count-loses-quorum",
    Init::Coordinating,
    required_count_changed(6),
    &[RequiredCountSet { required_count: 6 }, QuorumLost],
    &[Assert::MemberCount(5), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_required_count_lowered_to_the_members_not_suspected(
    "count-restores-quorum",
    Init::CoordinatingSuspecting,
    required_count_changed(4),
    &[RequiredCountSet { required_count: 4 }, QuorumRestored],
    &[Assert::SuspectedCount(1), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_required_count_changed(
    "count-set",
    Init::Coordinating,
    required_count_changed(3),
    &[RequiredCountSet { required_count: 3 }],
    &[Assert::MemberCount(5), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_membership_held_already(
    "membership-held",
    Init::Coordinating,
    membership(&[0, 1, 2], 3, 0),
    &[MembershipIgnored { epoch: 0 }],
    &[Assert::MemberCount(5), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_membership_without_the_node(
    "membership-removes-node",
    Init::Coordinating,
    membership(&[1, 2, 3, 4], 4, 1),
    &[MembershipAdopted { epoch: 1 }, MemberRemoved { peer_id: 0 }],
    &[Assert::Removed, Assert::MemberCount(4), Assert::Quorum(Quorum::NotTracked)],
    removed_admissible(),
)]
#[case::coordinating_abandonment_loses_the_quorum(
    "abandonment-loses-quorum",
    Init::Coordinating,
    membership(&[0, 1, 2, 3, 4], 6, 1),
    &[
        MembershipAdopted { epoch: 1 },
        ChangeAbandoned { reconfiguration: Reconfiguration::AdditionRequested { peer_id: NEWCOMER } },
        QuorumLost,
    ],
    &[Assert::Exited, Assert::MemberCount(5), Assert::Quorum(Quorum::Lost)],
    bootstrapped_admissible(),
)]
#[case::coordinating_abandonment_restores_the_quorum(
    "abandonment-restores-quorum",
    Init::CoordinatingSuspecting,
    membership(&[0, 1, 2, 3], 4, 1),
    &[
        MembershipAdopted { epoch: 1 },
        ChangeAbandoned { reconfiguration: Reconfiguration::AdditionRequested { peer_id: NEWCOMER } },
        QuorumRestored,
    ],
    &[Assert::Exited, Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::coordinating_change_abandoned(
    "change-abandoned",
    Init::Coordinating,
    membership(&[0, 1, 2, 3, 4, NEWCOMER], 5, 1),
    &[
        MembershipAdopted { epoch: 1 },
        ChangeAbandoned { reconfiguration: Reconfiguration::AdditionRequested { peer_id: NEWCOMER } },
    ],
    &[Assert::Exited, Assert::MemberCount(6), Assert::Quorum(Quorum::Held)],
    bootstrapped_admissible(),
)]
#[case::coordinating_probe_due_alone(
    "probe-alone",
    Init::CoordinatingAlone,
    Command::ProbeDue,
    &[NothingToProbe],
    &[Assert::MemberCount(1), Assert::Exited],
    coordinating_admissible(),
)]
#[case::coordinating_probe_due(
    "probe-due",
    Init::Coordinating,
    Command::ProbeDue,
    &[SendProbe { peer_id: 1 }],
    &[Assert::MemberCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_peer_heard_from_itself(
    "liveness-self",
    Init::Coordinating,
    peer_heard(0),
    &[SelfIgnored { peer_id: 0 }],
    &[Assert::MemberCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_peer_heard_of_the_newcomer(
    "liveness-non-member",
    Init::Coordinating,
    peer_heard(NEWCOMER),
    &[NonMemberIgnored { peer_id: NEWCOMER }],
    &[Assert::MemberCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_revival_restores_the_quorum(
    "revival-restores-quorum",
    Init::CoordinatingSuspecting,
    peer_heard(SUSPECT),
    &[PeerRevived { peer_id: SUSPECT }, QuorumRestored],
    &[Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_peer_revived(
    "peer-revived",
    Init::CoordinatingSuspectingTwo,
    peer_heard(SUSPECT),
    &[PeerRevived { peer_id: SUSPECT }],
    &[Assert::SuspectedCount(1), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_peer_heard(
    "alive-noted",
    Init::Coordinating,
    peer_heard(1),
    &[AliveNoted { peer_id: 1 }],
    &[Assert::MemberCount(5), Assert::Exited, Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_probe_missed_of_itself(
    "liveness-self",
    Init::Coordinating,
    probe_missed(0),
    &[SelfIgnored { peer_id: 0 }],
    &[Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_probe_missed_of_the_newcomer(
    "liveness-non-member",
    Init::Coordinating,
    probe_missed(NEWCOMER),
    &[NonMemberIgnored { peer_id: NEWCOMER }],
    &[Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_probe_missed_of_a_suspect(
    "miss-of-a-suspect",
    Init::CoordinatingSuspecting,
    probe_missed(SUSPECT),
    &[AlreadySuspected { peer_id: SUSPECT }],
    &[Assert::SuspectedCount(1), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_probe_missed_past_the_suspect(
    "probe-missed",
    Init::CoordinatingSuspecting,
    probe_missed(2),
    &[SendIndirectProbes {
        peer_id: 2,
        via: vec![3, 1],
    }],
    &[Assert::SuspectedCount(1), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_indirect_probes_missed_of_itself(
    "liveness-self",
    Init::Coordinating,
    indirect_probes_missed(0),
    &[SelfIgnored { peer_id: 0 }],
    &[Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_indirect_probes_missed_of_the_newcomer(
    "liveness-non-member",
    Init::Coordinating,
    indirect_probes_missed(NEWCOMER),
    &[NonMemberIgnored { peer_id: NEWCOMER }],
    &[Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
#[case::coordinating_indirect_probes_missed_of_a_suspect(
    "miss-of-a-suspect",
    Init::CoordinatingSuspecting,
    indirect_probes_missed(SUSPECT),
    &[AlreadySuspected { peer_id: SUSPECT }],
    &[Assert::SuspectedCount(1), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_suspicion_loses_the_quorum(
    "suspicion-loses-quorum",
    Init::Coordinating,
    indirect_probes_missed(1),
    &[PeerSuspected { peer_id: 1 }, QuorumLost],
    &[Assert::SuspectedCount(1), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_second_suspicion(
    "peer-suspected",
    Init::CoordinatingSuspecting,
    indirect_probes_missed(SECOND_SUSPECT),
    &[PeerSuspected { peer_id: SECOND_SUSPECT }],
    &[Assert::SuspectedCount(2), Assert::Quorum(Quorum::Lost)],
    coordinating_admissible(),
)]
#[case::coordinating_indirect_probes_missed_below_the_threshold(
    "miss-counted",
    Init::CoordinatingPatient,
    indirect_probes_missed(1),
    &[MissCounted { peer_id: 1, misses: 1 }],
    &[Assert::SuspectedCount(0), Assert::Quorum(Quorum::Held)],
    coordinating_admissible(),
)]
fn valid_transition(
    #[case] row: &str,
    #[case] init: Init,
    #[case] command: Command,
    #[case] expected_results: &[Outcome],
    #[case] asserts: &[Assert],
    #[case] expected_admissible: Vec<CommandKind>,
) {
    // Arrange
    let table = MatrixTable::new(SpecFiles::matrix());
    let mut faction = build(init);
    let before = table.stage_of(&SpecWriter::result(&faction.process(Command::Probe).output));

    // Act
    let result = faction.process(command.clone()).output;

    // Assert
    let (results, admissible, returned_view) = match result.clone() {
        ProcessResult::Accepted {
            outcomes,
            admissible,
            cluster_view,
        } => (outcomes, admissible, cluster_view),
        ProcessResult::Rejected {
            admissible,
            cluster_view,
        } => (vec![], admissible, cluster_view),
        ProcessResult::Probed {
            admissible,
            cluster_view,
        } if command == Command::Probe => (vec![], admissible, cluster_view),
        ProcessResult::Probed { .. } => unreachable!(),
    };
    let departures = table.departures(
        row,
        &before,
        &SpecWriter::command(&command),
        &SpecWriter::result(&result),
    );
    assert!(departures.is_empty(), "{departures:?}");
    assert_eq!(results.as_slice(), expected_results, "output mismatch");
    assert_eq!(admissible, expected_admissible, "admissible mismatch");
    let probed_view = verify(&mut faction, asserts);
    assert_eq!(
        returned_view, probed_view,
        "returned cluster_view differs from a subsequent probe"
    );
}
