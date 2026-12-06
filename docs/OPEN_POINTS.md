# Open Points

Status: **Phases 1 to 6 built** — joining, addition, failure detection, removal, epochs
and rejoin, and concurrent changes — across the full spawn/transport matrix, and the
chaos validation built on them; see `CHANGELOG.md` for what shipped and `docs/ADRs/` for the decisions.
Everything implemented, decided, or captured in an ADR has moved out of this file; only
the genuinely-open items remain below.

Companion to `ROADMAP.md`. Items move into `ROADMAP.md` (or a phase's own spec)
once decided; until then they stay here rather than clutter the roadmap with
unsettled debate. Settled architectural decisions live in `docs/ADRs/`; shipped
changes live in `CHANGELOG.md`.

---

## Future consumers (no assumptions)

The general win is a protocol-agnostic, exhaustively-covered **admission gate**:
any system where a node comes online at runtime and someone must answer "is this
peer allowed to participate, and are we ready?" can borrow the gatekeeping state
machine while keeping *policy* (who is eligible) in the protocol. Gasper
specifically: L1 activation/exit is the beacon chain's stake+queue logic, *not* a
Faction concern; the honest fit is one layer out — distributed-validator
middleware (Obol/SSV-style DV clusters) where a newly-activated validator's client
joins a local DV cluster. Other candidates to evaluate later (not commitments):
gossip/SWIM membership layers, sidecar/sharded clusters, any BFT SMR wanting a
bootstrap+join gate. Each such consumer should contribute back a published sample
integration (the ROADMAP publication checklist already asks for one).

---

## The system tests' logs, replayed

The replay tier replays logs written in-process — random command sequences and
the simulated cluster. The system tests run real nodes, in threads, tasks and
processes, over every transport, and each writes a log nothing reads back; nor
could it be replayed. It is not the log `spec/SPEC.md` §3 defines: it opens with
no configuration, its commands are Rust's debug text rather than the
specification's encoding, its results keep only the variant, the peer state and
the sizes of the two peer lists, and the node's own events share its file.

**The likely form.** Two files per node: the specification's log — the
configuration, then one step per call, valid against the schema as it stands —
and the timestamped timeline `consolidated.jsonl` merges. The encoding and the
replay leave the ladder's test support for a library of their own, which the
system tests can depend on (not the ladder's: the conformance-alone coverage gate
measures it, and the conformance tier never replays). Each system test then
replays its nodes' logs once they shut down: every line admitted by the schema,
no departure.

**What it proves.** Replayed against the crate, a log reconstructs by
construction unless the path that writes it is broken: it checks that every call
is reported once and in order, nothing lost by the writer, on every spawn and
transport. Replayed against the independent model (`crates/spec-model/`), it judges
the behaviour too — on interleavings the vectors and the simulation never
produce. The model takes the specification's encoding as it is, so a log in the
specification's form needs nothing more of it.

---

## Two runs begun in the same second (2026-11-27)

A run's logs go in a folder named for the second it began, `YYYY-MM-DD_HH-MM-SS`
in UTC — `RunStamp`, from the clock `xtask/src/main.rs` reads — under
`logs/system/` for the system tests and `logs/chaos/` for a chaos run.
`RunLogDirectory::prepare` creates that folder rather than reuse one, so that no
run reads another's logs as its own. So of two runs begun under the same root in
the same second, the second fails before it starts:
`failed to create logs/chaos/<stamp>: File exists (os error 17)`. Seen on
2026-11-27, a `chaos replay` and a `chaos soak` started together. It predates
the move onto serge4rust: the stamp and the folder are faction's own, unchanged
since the workspace was laid out to the house rules.

Nothing is mixed or lost — the failure is loud, and the same command a second
later passes — but two runs side by side, a replay while a soak goes on, are a
fair thing to want, and a script or an agent starting them together meets it.
The name has company: a test run outside the xtask and the chaos binary run on
its own name their folder the same way (`WallTime::to_folder_name`), and the
pruning recognises a run's folder by that shape (`STAMP_LENGTH`).

**The likely form.** A name made unique, not finer alone: milliseconds narrow
the window without closing it. A suffix chosen when the folder is made — `_2`
and on, where `create_dir` answers that the second's folder is there — keeps the
names in chronological order with the stamp as their prefix. The pruning then
takes a stamp with or without its suffix, and the name `FACTION_LOG_RUN` hands
the run's processes is the folder's, so the folder is made before the runner is
told it.

---

## A row naming a stage it can never reach (2026-11-29)

`claim-behind-provisional` -- a member's claim from behind, met by a node whose membership is provisional, refused
with `StaleEpochIgnored` -- lists the stages Collecting, Bootstrapped, Coordinating and Reconfiguring. A provisional
node coordinates no change (`spec/SPEC.md` §16), so it is never in Coordinating, and no case can put it there: when
the matrix was made to case every (stage, command) pair, the pair was cased by its other rows and this one left out.
By the same argument Reconfiguring, the other stage with changes in flight, looks unreachable too; it is yet to be
checked. Vectors 109 and 110 exercise the row, in Collecting and Bootstrapped.

The table is not wrong in what it answers -- the row never applies where it cannot -- but it says the row can apply
where it cannot, and a reader takes the stages a row lists as the ones it is met in.

**The likely form.** The stages the row can be met in, and no others: Coordinating dropped, and Reconfiguring too if
it is unreachable as well. That is a change to `spec/matrix.json`, so a specification version of its own. Released
vectors still pass: none meets the row in a stage it would lose.

---

## Every receipt trial-steps twenty-two commands (2026-12-05)

`process` answers every call with the commands admissible next, and `Stage::admissible_commands` finds them by
stepping each of its twenty-two command templates against the stage -- a clone of the command, a step, and
whatever the step builds -- on every call, accepted, rejected or probed alike.

**Where it was measured.** IBFT moved from Faction 0.4.0 to 0.14.3 (`etheram-ibft`, branch `restructure`,
2026-12-04). Its bootstrapping sends Faction four commands -- participation, readiness, local completion, the
deadline -- and the outcomes did not change; the cost did. `cargo stingy4rust` over IBFT's seven-node discovery
profile: allocations 2,979 to 7,228 (+143%), bytes allocated +29.7%, a node's peak +2.2%. Beside the repository,
one node's discovery -- thirteen calls, a no-op observer, a counting allocator:

| | allocations | bytes allocated | per call |
|---|---|---|---|
| 0.4.0 | 254 | 11,400 | 8 to 26 |
| 0.14.3 | 1,076 | 44,552 | 74 to 105 |
| 0.14.3, the list left empty | 189 | 7,856 | 3 to 20 |

The last row was a throwaway prototype: `Faction::admissible` returning an empty list, nothing else changed. The
list is 82% of what a call allocates, and without it 0.14.3 allocates less than 0.4.0 did.

**What would answer it, and what each would change:**

1. **The list only where it is read** -- on a refusal, where a caller needs to know what it may send instead, or
   by a query. It changes the receipt: an accepted call's would no longer carry the list, and the specification
   says it does.
2. **The list without trial steps -- built (2026-12-06, the owner's word; unreleased, see the changelog).** What
   each stage admits written down rather than found by stepping, checked against the steps by the exhaustive
   matrix's invariant test, the stage tests, the matrix and the vectors. No receipt changes; only the cost does.
   Admissibility turned out to depend on the stage alone, as §5 says: a node at its bound is `Reconfiguring`, below
   it `Coordinating`. Measured through IBFT's discovery profile: allocations 7,260 to 2,290 (-68.5%), bytes
   allocated -43.1%, a node's 992 to 282; the peaks unmoved. A call now allocates one list, its stage's copied.
3. **The list without an allocation** -- the twenty-two kinds as a set of bits rather than a `Vec<CommandKind>`.
   It changes the type a receipt carries, not what it says.

Left open, the owner's to decide: 1, a specification change, and 3, which would take the one list a call still
allocates. 2 is built.
