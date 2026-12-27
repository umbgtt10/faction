# faction

**A `no_std`, zero-`unsafe`, protocol-independent cluster membership state machine.**

Every distributed system needs to answer one question before it can do anything else:
*"Is the cluster ready to proceed?"*

Most systems answer it with ad-hoc coordination, custom timeouts, heuristics,
magic numbers tuned by intuition, and startup sequences that were never tested in
isolation. When they break, they break silently, under load, in production.

Consensus protocols don't help. IBFT, PBFT and Tendermint start from a validator set
given at genesis — they may change it later, but they answer "what's the next block?"
without ever asking "are we a cluster yet?" Raft tries harder but fuses bootstrapping
directly into leader election and log replication. When a Raft cluster won't form,
you face a single opaque failure mode indistinguishable from a network partition, a
slow peer, or a config mismatch. Both families of protocol skip the same gate: is the
set of peers actually alive and in agreement before consensus begins?

`faction` replaces that with a **formally specified, fully covered Mealy state machine**
that answers the question deterministically and observably.

**Bootstrapping and all six phases are built** (2026-11-17): dynamic joining, failure detection, single-node
addition, single-node removal, epochs and rejoin, and concurrent changes, conformant to version 0.10.0 of the
specification in [`spec/`](spec/SPEC.md). Version 0.15.0 is on [crates.io](https://crates.io/crates/faction).

---

## What faction does

`faction` tracks participation and readiness signals across a known set of peers and
emits a deterministic exit decision — **Bootstrapped** — when quorum forms. A missed
deadline is reported as **TimedOut**, but is not terminal: the node stays receptive.
Once concluded, a node watches its members' liveness and says when too few of them
answer to hold its quorum. Every membership it holds carries an epoch, the number the
layer above gave the change that made it: a node behind is refused and handed the
membership, and a node handed a newer one adopts it.

It does exactly this. Nothing more.

No network I/O. No consensus algorithm. No opinion on what transport you use, what
"ready" means, or how your protocol works. The caller owns all of that. `faction` owns
the state transitions.

---

## Why faction?

**The problem with ad-hoc bootstrapping:**

Bootstrapping logic is typically written once, tested never, and debugged in production.
It interacts with failure detection, membership management, and consensus in ways that
are hard to reason about in isolation. The bugs it hides surface under adverse
conditions — partial startup, network partitions, delayed nodes — that are difficult to
reproduce and expensive to diagnose.

**What faction provides instead:**

- **Deterministic** — `output = F(state, input)`. Same inputs always produce the same
  outputs. Any execution is replayable from its input log.
- **Verifiable** — every `(state, command)` pair is explicitly tested, each case checked
  against the row of the decision table it names. The gates require every line, region
  and function of the library covered by its tests, and every line of the crate reached
  by the specification's conformance vectors alone. Every row of the decision table is
  exercised by a vector, and random command sequences are checked against an independent
  model of the specification.
- **Embeddable** — `no_std + alloc`, zero `unsafe`. Runs on bare metal, WASM, embedded
  RTOS, and cloud without modification.
- **Observable** — every call reaches a trait-based `Observer`, once, with the command
  and its receipt: the result, numbered, so a gap in a log proves a line lost. Wire it
  to telemetry, audit logs, or test assertions. No instrumentation surprises.
- **Queryable** — probe the machine at any time for the current cluster view and the
  set of admissible commands. Zero side effects.
- **Slim by construction** — each state carries only its active data. The terminal
  state carries no heap allocation beyond what it received, and the memory tier
  measures it: duplicates, probes, probe periods and changes undone hold nothing.

---

## How it works

### The state machine

The machine progresses through four stages to a single conclusion; a concluded node
may then coordinate additions and removals in a fifth, below its bound of changes in
flight, and a sixth, at it; and a node removed from its cluster leaves for a seventh,
from which a membership that names it takes it back to the first:

```text
Initial → Pinging → Collecting → Bootstrapped ⇄ Coordinating ⇄ Reconfiguring
   └────────┴───────────┴──────────────┴──────────────┴──────────────┴──▶ Removed
   ▲                                                         │
   └──────────── a membership that names it ─────────────────┘
```

| State | Meaning | Carries |
|---|---|---|
| `Initial` | Freshly created, no action taken | Nothing — unit struct |
| `Pinging` | Collecting participation signals from peers | In-flight participation and readiness sets |
| `Collecting` | Local participation complete, collecting readiness | In-flight readiness and completed participation sets |
| `Bootstrapped` | Quorum reached — cluster is ready (the conclusion) | Final peer sets at time of exit, and its members' liveness |
| `Coordinating` | Concluded, with changes in flight fewer than its bound — shown as `Bootstrapped` | What `Reconfiguring` carries; it takes another request too |
| `Reconfiguring` | Concluded, with as many changes in flight as its bound, each an addition or a removal — shown as `Bootstrapped` | The concluded node's sets and its changes in flight |
| `Removed` | Removed from its own cluster — admits a membership and a probe alone | Its id and the membership it holds: its view is what it held, but itself and its liveness |

A missed deadline is **not** a state: it is recorded as a fact (reported as
`PeerState::TimedOut` through a derived flag) while the node stays receptive and
can still converge. And `Bootstrapped` is not a silent sink — it re-advertises its
readiness to a peer that is still trying to join. Liveness is not a state either: a
concluded node's suspicions are what its view reports, never where it is.

### Commands and outcomes

Twenty-one commands drive the machine:

| Command | Meaning |
|---|---|
| `ParticipationObserved { peer_id, epoch }` | A peer signalled participation, at the epoch it holds |
| `ReadyObserved { peer_id, epoch }` | A peer signalled readiness, at the epoch it holds |
| `LocalParticipationCompleted` | The local node finished its own participation |
| `DeadlineExpired` | Deadline timer fired |
| `JoinRequested { peer_id }` | A newcomer asked to join |
| `JoinApproved { peer_id }` | A newcomer was admitted to membership |
| `JoinRejected { peer_id }` | A newcomer was denied |
| `AdditionRequested { peer_id }` | Coordinate the addition of a peer |
| `MembershipAcknowledged { peer_id, epoch }` | The newcomer holds the membership it was sent |
| `AdditionCommitted { peer_id, epoch }` | The layer above committed the addition, at its epoch |
| `AdditionAborted { peer_id }` | The layer above abandoned it |
| `RemovalRequested { peer_id, leaves }` | Coordinate the removal of a member, judged by the count it leaves if `leaves` states one |
| `RemovalCommitted { peer_id, epoch }` | The layer above committed the removal, at its epoch |
| `RemovalAborted { peer_id }` | The layer above abandoned it |
| `RequiredCountChanged { required_count, epoch }` | The required count in effect changed, at its epoch |
| `MembershipReceived { members, required_count, epoch }` | A membership was handed to the node |
| `ProbeDue` | A probe period began |
| `PeerHeard { peer_id }` | A sign of life from a member |
| `ProbeMissed { peer_id }` | A member missed its probe |
| `IndirectProbesMissed { peer_id }` | A member missed the period, through every member asked too |
| `Probe` | Query current state without mutation |

Every command produces a structured result — `Accepted`, `Rejected`, or `Probed` —
each carrying the current cluster view and the set of commands admissible next (plus
the outcomes, on `Accepted`). The machine never panics, never returns an opaque error,
and never silently ignores input.

### Two-phase design

The machine enforces a deliberate two-phase protocol:

**Phase 1 — Pinging:** nodes observe each other's participation signals. A node stays
in this phase until it has signalled its own participation locally.

**Phase 2 — Collecting:** the node collects readiness signals from peers. Quorum is
only checked in this phase — preventing premature exit before local participation
is complete.

This separation eliminates an entire class of race conditions where a node could
declare quorum before confirming its own participation.

### Dynamic joining

Membership is not frozen at genesis. A newcomer can join a running cluster: the
`JoinRequested` / `JoinApproved` / `JoinRejected` commands drive a membership axis
orthogonal to the bootstrap states, so a node in **any** state — including terminal
`Bootstrapped` and non-terminal `TimedOut` — can admit or deny a newcomer and keep
converging. A sub-quorum cluster that timed out on its own recovers the moment a
newcomer supplies the missing member. Admission is a local control-plane decision,
not a wire message, so no transport has to learn a new message type.

### Adding a node

A concluded cluster grows by one through the layer that commits changes above it — a
consensus log, an operator, whatever the caller has. The node asked to coordinate
an addition hands the newcomer the membership, waits for its acknowledgement, and
tells the caller to propose the addition. A coordinator holds up to its bound of
changes in flight at once — 1 unless its configuration states another — no two naming
one peer; at its bound a request is refused until one ends. Every node applies the commit the layer
above reports, whatever its stage, and the required count changes by its own
command, reported with it. `faction` decides neither who may be added nor how a
change commits.

### Removing a node

A concluded cluster shrinks by one through the same layer, as it grows — with no
handshake: the member most worth removing is the one that cannot answer, so the node
asked to coordinate a removal tells the caller to propose it at once. It refuses the
removal of a member not suspected when the members not suspected would number fewer
than the required count without it; a suspect's removal it never refuses for the
quorum. A removal counts against the coordinator's bound of changes in flight, as an
addition does. Every node applies the commit, whatever its stage, and the peer leaves
every list it holds; a node whose own removal commits is `Removed`, and answers
nothing but a probe. Who is removed, and when — a suspect, say — is the caller's:
`faction` never removes a member on its own.

### Epochs and rejoin

A membership carries an epoch: the number the layer above gave the change that made
it — a consensus log's index, a chain's height — strictly increasing, which a commit
brings and a node takes, never counting. A commit at or below the node's epoch is one
it holds already, and is ignored. A node's participation, readiness and an addition's
acknowledgement carry the epoch it holds; a member's from behind is refused, and the
node answers it with the membership. Liveness carries none: a member slow to apply a
commit is never suspected for it. A node handed a membership above its epoch adopts it,
whatever its stage: its members, count and epoch are the membership's, a change in
flight is given up, and a removed node it names comes back as a fresh node. That is
how a restarted node, a partitioned one and a removed one catch up. An epoch of 0 is
what a caller that numbers nothing gives, and it is answered as before.

### Failure detection

A concluded node probes its members one period at a time, as SWIM's failure detector
does: it names the member to probe, round-robin; a member that misses its probe is
probed through others; one that misses as many periods running as the node's
suspicion threshold is suspected, and one heard from again is revived. The node says
when its members not suspected fall below the required count, and when they reach it
again. The caller keeps the clock and carries the probes; each node judges for itself,
and a suspect stays a member — only a removal, which the layer above commits, takes
one away. How tolerant a node is, is its deployment's: the period and timeouts, the
helpers asked, and the threshold it is created with.

---

## Quick start

```toml
[dependencies]
faction = "0.15"
```

```rust
use faction::command::Command;
use faction::command_kind::CommandKind;
use faction::config::Config;
use faction::faction::Faction;
use faction::instance::instance_id::InstanceId;
use faction::no_op_observer::NoOpObserver;
use faction::peer_state::PeerState;
use faction::process_result::ProcessResult;
use faction::quorum_policy::QuorumPolicy;

extern crate alloc;

// Peer ids are u64 here, every type's default; any type implementing
// `PeerId` will do.
let config: Config = Config::new(
    InstanceId { node: 0, incarnation: 1 }, // instance: this node's peer id and its incarnation
    alloc::vec![0, 1, 2, 3, 4],             // peers: every member, this node among them
    QuorumPolicy::new(4),                   // quorum_policy: how many must be ready, this node among them
    1,                                      // suspicion_threshold: probe periods missed in a row before suspicion
    0,                                      // epoch: the membership's number, 0 when nothing is numbered
    false,                                  // provisional: whether it is a newcomer's, before its addition commits
    1,                                      // changes_in_flight: how many changes it may coordinate at once
);

let mut machine = Faction::new(config, Box::new(NoOpObserver));

let _ = machine.process(Command::ParticipationObserved { peer_id: 1, epoch: 0 });
let _ = machine.process(Command::ParticipationObserved { peer_id: 2, epoch: 0 });
let _ = machine.process(Command::LocalParticipationCompleted);
let _ = machine.process(Command::ReadyObserved { peer_id: 1, epoch: 0 });
let _ = machine.process(Command::ReadyObserved { peer_id: 2, epoch: 0 });

// Self + peers 1, 2, 3 = 4 confirmations → quorum → Bootstrapped.
let result = machine.process(Command::ReadyObserved { peer_id: 3, epoch: 0 });
if let ProcessResult::Accepted { cluster_view, admissible, .. } = result.output {
    assert_eq!(cluster_view.peer_state(), PeerState::Bootstrapped);
    // Concluded, but not a silent sink: a bootstrapped node still admits
    // `ParticipationObserved` (to re-advertise readiness to a still-joining
    // peer), the join commands, an addition or a removal to coordinate, a
    // committed one, a new required count, a membership and liveness.
    assert_eq!(
        admissible,
        alloc::vec![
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
            CommandKind::Probe
        ]
    );
}
```

The caller owns the network. `faction` owns the state.

---

## Validation

`faction` ships with a multi-layered validation harness:

| Package | What it tests | Tests |
|---|---|---|
| [`spec/`](./spec/SPEC.md) | The normative specification: a decision table of 78 rows and 130 conformance vectors in force, the released ones re-encoded at 0.8.0 as receipts and at 0.9.0 with the view's changes in flight a list, and one withdrawn | — |
| `crates/spec-model/` | The specification's independent model: its decision table read and interpreted, depending on nothing of the crate | 241 |
| `crates/core/` unit tests | Each type and each step in isolation | 353 |
| `validation/ladder/` | Conformance to the specification, of the model and then of the crate; every `(state, command)` pair, each case checked against the row of the decision table it names, and every pair the table names swept against it; properties over random command sequences, the crate against the model among them under bounds of one to three, liveness's invariants, removal's, the epoch's and the changes in flight's, and peer ids renamed answering alike; logs replayed | 325 |
| `validation/core-validation/` | Multi-node deterministic scenarios | 39 |
| `validation/memory/` | A counting allocator: a conclusion holding more for more peers and nothing for duplicates and probes, a thousand probe periods and a hundred membership changes holding what one does, nothing after a drop, and a call that changes nothing making its receipt and no more | 13 |
| `crates/protocol/` | Message translation and protocol runtime, the newcomer and the probe relay among it | 124 |
| `validation/protocol-validation/` | Convergence sweeps across cluster/quorum sizes, an addition under loss, liveness with time passing at a test's word, removal, and epochs and rejoin | 198 |
| `validation/system-tests/` convergence | Bootstrapping across spawn/transport | 20 |
| `validation/system-tests/` joining | Dynamic joining across spawn/transport | 61 |
| `validation/system-tests/` addition | A node added to a running cluster across spawn/transport | 50 |
| `validation/system-tests/` liveness | Members silenced and links cut across spawn/transport | 50 |
| `validation/system-tests/` removal | Nodes removed from a running cluster across spawn/transport | 50 |
| `validation/system-tests/` rejoin | Nodes restarted, re-added, partitioned and ahead, across spawn/transport | 50 |
| `validation/system-tests/` infrastructure | TCP, gRPC, channels, in-memory plumbing, timers and clocks, faults, the invariant observer, the process node and the harness itself | 377 |
| `validation/chaos/` | Seeded chaos: membership changes in partly random order under network and timer faults, every invariant watched and every node's end state computed from the committed log; a deterministic engine whose seeds replay exactly and whose failures shrink into regressions, and a real one over threads and processes; the layer above committing by the specification's rule alone, every peer bound to one to three changes in flight | 112 |

The system test matrix covers every valid combination of spawn model and transport:

| Spawn | Transport | Timer |
|---|---|---|
| Task | In-memory, Channels, TCP, gRPC | Real, In-memory |
| Thread | In-memory, Channels, TCP, gRPC | Real, In-memory |
| Process | TCP, gRPC | Real |

These are not simulated tests. Process-based cases spawn real OS processes communicating
over real TCP and gRPC connections. The machine's correctness is verified end-to-end
across all combinations.

The chaos tier draws its scenarios from a seed: a cluster, membership changes from several
coordinators in partly random order, and the faults of the network and of the timers —
loss, duplication, delay, reordering, partitions, misdelivery, nodes down and restarted,
timers late, lost or dead, clocks drifting. Every invariant is watched while the faults
play; once they heal, every node must stand where the committed changes say, an end state
computed and never observed. Stage 1 plays 300 seeds and every recorded regression on the
deterministic engine. `just chaos` adds the real engine's list — three seeds in each of the
six thread and process cases — `just chaos-soak` plays fresh seeds for an hour or as long
as asked, and `just chaos-replay <seed>` replays one seed with every node's log.

---

## Project status

| Metric | Value |
|---|---|
| Core productive LOC | ~2,550 |
| Specification | [`spec/`](./spec/SPEC.md) 0.10.0 — its independent model and the crate answer all 130 vectors in force as written, the released ones kept as released and re-encoded twice, changing no answer, and one withdrawn to correct a defect |
| Total tests | 2,112 |
| Code coverage (productive) | 100% |
| `(state, command)` matrix | [state_transition_matrix_tests.rs](./validation/ladder/tests/matrix/state_transition_matrix_tests.rs) |
| Crappy functions (CRAP score) | 0 |
| Unsafe code | 0 — enforced by `#![forbid(unsafe_code)]` |
| `no_std` | Verified on `thumbv7em-none-eabihf` |
| System test combinations | 10 (Task/Thread/Process × Memory/Channels/TCP/gRPC) |
| Published | [crates.io](https://crates.io/crates/faction) 0.15.0 |

---

## Design principles

- **Pure Mealy** — `output = F(state, input)`. No side effects inside the machine.
  The machine computes. The caller acts.
- **Explicit state ownership** — states carry only what they mutate. Nothing is
  inherited silently.
- **No silent sinks** — the sole conclusion (`Bootstrapped`) still answers a
  still-pinging peer by re-advertising its readiness, and a missed deadline is a
  non-terminal fact — so a concluded node never strands the peers it coordinated.
- **Observer, not logger** — the `Observer` trait receives every call with its receipt:
  an accepted command, a rejected one, a probe. Wire it to anything. The machine does
  not care.
- **Protocol-agnostic** — `faction` does not know what a peer is, what the network
  looks like, or what your protocol does. It knows state transitions.
- **One struct per file** — each step, state, and policy is its own file. Navigation
  is O(1).
- **No `&mut` parameters** — prefer return values over in-place mutation.
- **Persistency-free** — the machine is stateful but never owns its state durably.
  Nothing is written to disk; state is rebuilt by replaying the input log. Durability
  is the caller's.

Each principle above is recorded as an Architecture Decision Record — thirty, in
[docs/ADRs/](./docs/ADRs/), the authoritative rationale.

---

## Non-goals

`faction` deliberately does not:

- Perform network I/O — the caller sends and receives messages
- Confirm a member dead, or remove one for its silence — a suspect stays a member until the caller has its removal committed
- Decide who may join, be added or removed, or commit a change — policy is the caller's, the commit the layer above's
- Check that a membership it is handed is genuine — that is the caller's, as a signature is
- Know about consensus — protocols build on top of `faction`, not inside it
- Provide a runtime — async, threading, and process management are the caller's concern

---

## Quality gates

```sh
just stage1   # format, clippy, no_std check, the tests, then the system tests
just stage2   # house rules, duplication, CRAP, coverage, mirrored tests, file risk, dependencies
```

Both gates must pass before any commit lands. Stage 2's gates are
[`serge4rust`](https://github.com/umbgtt10/serge4rust)'s, the house's quality gates as a library;
`xtask/src/main.rs` holds only which of them run, in what order, and with what settings, and
`xtask/` keeps the gates faction alone has, the system tests' and the chaos runs', on serge4rust's
machinery. They drive these tools, each installed once from crates.io:

| Tool | Used by | Install |
|---|---|---|
| [`just`](https://crates.io/crates/just) | Runs the two stages | `cargo install just` |
| [`slotgate`](https://crates.io/crates/slotgate) | Stage 1 runs the system tests as bounded-parallel per-test processes (a disjoint port range per slot) instead of a serial `--test-threads=1` pass | `cargo install slotgate` |
| [`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust) | Stage 2 checks the house coding rules in every package | `cargo install cargo-stern4rust` |
| [`cargo-grout4rust`](https://crates.io/crates/cargo-grout4rust) | Stage 2 checks the house design rules in every package | `cargo install cargo-grout4rust` |
| [`cargo-shuck4rust`](https://crates.io/crates/cargo-shuck4rust) | Stage 2 checks the house test rules in every package | `cargo install cargo-shuck4rust` |
| [`cargo-dry4rust`](https://crates.io/crates/cargo-dry4rust) | Stage 2 refuses duplicated code in `core` and `protocol` | `cargo install cargo-dry4rust` |
| [`cargo-crap4rust`](https://crates.io/crates/cargo-crap4rust) | Stage 2 scores CRAP (Change Risk Anti-Patterns) complexity over `core` and `protocol` | `cargo install cargo-crap4rust` |
| [`cargo-llvm-cov`](https://crates.io/crates/cargo-llvm-cov) | Stage 2 requires every line, region and function of `core` and `protocol` covered | `cargo install cargo-llvm-cov` |
| [`cargo-twin4rust`](https://crates.io/crates/cargo-twin4rust) | Stage 2 requires a mirrored test file for every source file of `core` and `protocol` | `cargo install cargo-twin4rust` |
| [`cargo-iceberg4rust`](https://crates.io/crates/cargo-iceberg4rust) | Stage 2 bounds each file's private implementation risk | `cargo install cargo-iceberg4rust` |
| [`cargo-deny`](https://crates.io/crates/cargo-deny) | Stage 2 checks advisories, licences and sources | `cargo install --locked cargo-deny` |
| [`cargo-grip4rust`](https://crates.io/crates/cargo-grip4rust) | The commit hook writes each commit's grip into its message | `cargo install cargo-grip4rust` |
| [`cargo-braintax4rust`](https://crates.io/crates/cargo-braintax4rust) | The commit hook writes each commit's braintax into its message | `cargo install cargo-braintax4rust` |
| [`cargo-ripe4rust`](https://crates.io/crates/cargo-ripe4rust) | `just ripe` plans the upgrades the workspace could take, judged against the two stages; it applies nothing | `cargo install cargo-ripe4rust` |

Every commit message carries the library's grip and braintax, written in by `.githooks/commit-msg`; a scoring that
fails stops the commit. Git runs a repository's own hooks only where a clone asks it to: run `just hooks` once a
clone, on each machine.

---

## Roadmap

Bootstrapping and all six phases are built, each adding to the one before:

- **Phase 0, bootstrapping** — a known set of peers agrees that the cluster is ready to proceed
- **Phase 1, dynamic joining** — a newcomer joins a running cluster
- **Phase 2, failure detection** — a concluded node probes its members and suspects those it cannot reach
- **Phase 3, single-node addition** — a concluded cluster grows by one through the layer that commits changes above it
- **Phase 4, single-node removal** — a cluster shrinks by one the same way, never below what its quorum can spare
- **Phase 5, epochs and rejoin** — each membership carries the layer above's number; a node behind or removed catches up
- **Phase 6, concurrent changes** — several changes in flight, up to a bound, each committed only while still valid

Phase 0's tests pass unchanged at Phase 6. No seventh phase is planned. Batched changes, several
committed at one epoch, are deferred to a later phase if a protocol asks for them, and 1.0 is later
still, undated. Two points stay open in [OPEN_POINTS.md](./docs/OPEN_POINTS.md): the system tests' logs,
which nothing yet replays, and two runs begun in the same second, which collide on their log folder.

See [ROADMAP.md](./docs/ROADMAP.md) for each phase in full and
[ARCHITECTURE.md](./docs/ARCHITECTURE.md) for the design.

---

## Workspace

The workspace is laid out by role: [`spec/`](./spec/SPEC.md) holds the normative specification,
`crates/` the library, `validation/` everything that checks it, and `xtask/` the gates.

| Package | Role |
|---|---|
| `crates/core/` | The state machine: `faction`, the crate on crates.io |
| `crates/protocol/` | Message translator and protocol runtime |
| `crates/spec-model/` | The specification's independent model, `no_std` |
| `validation/ladder/` | Conformance, the decision-table matrix, property and replay tiers |
| `validation/core-validation/` | Deterministic multi-node scenario harness |
| `validation/memory/` | The memory tier, a counting allocator in a binary of its own |
| `validation/protocol-validation/` | Convergence sweeps and the in-process protocol cluster |
| `validation/system-tests/` | Convergence, joining, addition, liveness, removal and rejoin across spawn and transport, and the infrastructure beneath them |
| `validation/chaos/` | The chaos tier: seeded scenarios on a deterministic and a real engine, their regressions and their shrinking |
| `xtask/` | The gates: `cargo xtask stage2` and the commit scores, taken from [`serge4rust`](https://github.com/umbgtt10/serge4rust), and faction's own, the system tests and the chaos runs |

---

## Siblings

`faction`, `beggar`, `padrino` and `cartel` are four bookkeepers a consensus protocol orchestrates, none aware of the
others. The protocol sits in the middle and translates for each at one integration point:

```text
                  +--------------------------------+
   faction   <----+                                +---->   beggar
   membership     |     the consensus protocol     |        recovery
                  |     one integration point      |
   padrino   <----+     for each bookkeeper        +---->   cartel
   credentials    |                                |        consensus
                  +--------------------------------+
```

| Bookkeeper | Keeps | A call the protocol makes |
|---|---|---|
| [`faction`](https://crates.io/crates/faction) | Membership: whether the cluster is ready, who joins and leaves, who still answers | `ReadyObserved { peer_id, epoch }` -- a peer signalled readiness |
| [`beggar`](https://crates.io/crates/beggar) | Recovery: which chunks of a transfer have moved, at both ends | `ReceiveRecoveryPartial { session_id, first, last, sender, receiver }` -- a run of chunks arrived |
| [`padrino`](https://crates.io/crates/padrino) | Credentials: who may join and on whose word, every claim checked against its evidence | `VerifyClaim { epoch, claim, rule, evidence }` -- does this claim hold? |
| [`cartel`](https://crates.io/crates/cartel) | Consensus: who voted for what, and when a threshold is reached | `CastVote { ballot, member, choice }` -- count a member's vote |

All are `no_std`, protocol-independent and specified, each with one entry point and an observer. Raft and IBFT
run on all four. Watch them run in the browser at [raft.umbertogotti.dev](https://raft.umbertogotti.dev) and
[ibft.umbertogotti.dev](https://ibft.umbertogotti.dev), and read about it in
[The Ignorant Protocol](https://www.umbertogotti.dev/2026/11/the-ignorant-protocol.html).

`faction` alone is a state machine: membership has genuine states a node moves between, so it is tested by
transition coverage, where the registries beside it are tested by invariants.

---

## License

MIT. See [LICENSE](./LICENSE).

---

## Links

- [SPEC.md](./spec/SPEC.md) — the normative specification: data model, decision table, prose and conformance vectors
- [ARCHITECTURE.md](./docs/ARCHITECTURE.md) — the design, and how the crate implements the specification
- [ADRs](./docs/ADRs/) — architecture decision records: the design rationale, one property per file
- [ROADMAP.md](./docs/ROADMAP.md) — phased development plan (Phases 0–6)
- [OPEN_POINTS.md](./docs/OPEN_POINTS.md) — open design questions
- [CHANGELOG.md](./CHANGELOG.md) — version history
- [ETHEREUM.md](./docs/ETHEREUM.md) — why `faction` matters to the Ethereum ecosystem
- [DONATE.md](./DONATE.md) — support the project
