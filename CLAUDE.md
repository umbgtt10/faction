# Faction

## Meaning

`faction` is self-contained.

Do not assume or rely on any other sibling repository or crate.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `faction/` unless the user explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

## Quality Gates

### Mandatory after every change

Run gates:

`just stage1`
`just stage2`

If either gate is not green, the work is not complete. Both run identically on
Windows, Linux and macOS.

Stage 1 is formatting, clippy over every target, the `no_std` check of the five
`no_std` crates against `thumbv7em-none-eabihf`, the tests, and then the system
tests: `cargo xtask system-tests` lists every test the `all_tests` binary holds
(the cases `rstest` expands among them) and runs each in a process of its own,
in parallel, through `slotgate`. A run's logs -- slotgate's for each test and the
scenarios' for each node -- share one folder under `logs/system/`, named for the
moment the run began (`2026-11-13_06-19-57`), and only the newest 50 runs are
kept: the run's name reaches the scenarios as `FACTION_LOG_RUN`. A test run
outside the xtask writes one folder named the same way, which the next run
prunes with the rest. A chaos run -- `just chaos-replay <seed>` or
`just chaos-soak`, through `cargo xtask chaos` -- keeps its logs the same way
under `logs/chaos/`: its report in `chaos.log`, and each seed it replays in a
folder of its own, its nodes' logs and their consolidation.

Stage 2 is `cargo xtask stage2` -- a crate under `xtask/`, gated like any other
code. It runs, in this order:

| gate | asks |
|---|---|
| `cargo stern4rust` | do the house coding rules hold, in every package (`stern4rust.toml`) |
| `cargo grout4rust` | do the house design rules hold, in every package (`grout4rust.toml`) |
| `cargo shuck4rust` | do the house test rules hold, in every package (`shuck4rust.toml`) |
| `cargo dry4rust` | did this change add duplicated code to the library's source (`dry4rust.toml`, floor 10 nodes, as beggar's and cartel's, against `dry4rust-baseline.json`: the nine groups there when the floor came down, one-line accessors most of them; re-record only to drop groups that are gone, at the same floor, or, at the owner's word, to admit a one-line accessor whose shape a type's API dictates -- as `ClusterView::reconfigurations` was, at 0.9.0, and `Protocol::request_removal`, a one-line forwarder `Command::RemovalRequested`'s two fields shape as `Protocol::decline`'s, at 0.10.0: `cargo dry4rust --path "$PWD" --min-nodes 10 --baseline "$PWD/dry4rust-baseline.json" baseline`) |
| `cargo crap4rust` | is any function of the library -- `faction`, `faction-protocol`, `faction-spec-model` -- complex and untested (threshold 15) |
| `cargo llvm-cov` | is every line, region and function of the library covered, the ladder's tiers counted |
| `cargo llvm-cov`, conformance alone | is every line, region and function of `faction` and of the specification's model reached by the specification's vectors alone (`P1-ADR-NoLineTheSpecificationDoesNotAskFor`) |
| `cargo twin4rust` | does every source file of the library have a mirrored test file |
| `cargo iceberg4rust` | is any file's private implementation risk too high (threshold 5) |
| `cargo deny` | do the dependencies carry an advisory, a refused licence or a foreign source, and does anything but the crates written for it take `faction` (`deny.toml`) |

The gates come from `serge4rust`, the house's quality gates as a library, from
crates.io: the gate trait, the stage that runs gates in order and stops at the
first failure, the command runner and its trait, a gate per tool, crap4rust's
report and the commit scoring are its, with their tests. A gate of serge4rust's
that needs changing is changed there, released, and taken here, never patched in
place. `xtask/src/main.rs` keeps which gates each command runs, in what order,
and faction's constants, passed to serge4rust's constructors: the packages, the
thresholds, the baseline and its floor, the words the coverage failure names,
cargo-deny's three fetch attempts, the library the scoring reads. The rest of
`xtask/` is what faction alone has, built on serge4rust's machinery: the system
tests' gate under slotgate and the chaos runs' gate, each a `Gate` constructed
against the `CommandRunner` trait and run in serge4rust's `Stage`; the run log
directory and the stamp that names it; the failures those two gates give,
`RunFailure`, handed to the stage in their own words as `GateFailure::Own`. The
runner those two gates run on is serge4rust's, handed the run's name for every
process it starts, `FACTION_LOG_RUN` (`SystemCommandRunner::with_environment`);
the commit-msg hook is serge4rust's `ScoringHook`, one call.

`just ripe` runs `cargo ripe4rust plan`: every upgrade the workspace could
take, judged ripe, worth asking about or not yet, against the gates
`[workspace.metadata.ripe4rust]` declares in `Cargo.toml` -- `just stage1`,
then `just stage2`, in the order they validate a change. It prints the plan and
applies nothing; applying an upgrade is a change of its own, on the owner's
word.

`cargo install just`
`cargo install slotgate`
`cargo install cargo-llvm-cov`
`cargo install cargo-stern4rust`
`cargo install cargo-grout4rust`
`cargo install cargo-shuck4rust`
`cargo install cargo-dry4rust`
`cargo install cargo-crap4rust`
`cargo install cargo-twin4rust`
`cargo install cargo-iceberg4rust`
`cargo install --locked cargo-deny`
`cargo install cargo-ripe4rust`

### Every commit carries the library's scores

Every commit message carries the grip and braintax of the library's crates,
`core`, `protocol` and `spec-model` under `crates/`, and their ratio, scored as the
commit stages them. `.githooks/commit-msg` runs `cargo xtask grip-braintax` on the
message's file, which writes the scores in -- serge4rust's scoring, told the
library is `core`, `protocol` and `spec-model` under `crates/` -- as a paragraph
of their own above the trailers: each crate's `grip_absolute_total` over its
`total_braintax` and their ratio, then the sums and theirs, under a title naming the releases of
`cargo-grip4rust` and `cargo-braintax4rust` -- scores of different releases do
not compare. The files under them that the index holds are exported into a
scratch directory and scored there, so nothing unstaged counts. An amend scores
again, in place of the earlier scores; a message with no words is left alone, so git still
aborts its commit; a scoring that fails stops the commit, and `--no-verify` skips
it, deliberately -- never use it. Git runs a repository's own hooks only where a
clone asks it to: `just hooks`, once a clone, on each machine.
`cargo xtask grip-braintax` with no file prints the scores.

`cargo install cargo-grip4rust`
`cargo install cargo-braintax4rust`

## Layout

The workspace is laid out by role (`docs/ADRs/P2-ADR-WorkspaceLaidOutByRole.md`):

| directory | holds |
|---|---|
| `spec/` | the normative specification: data and prose, read by the ladder and the model, never built |
| `crates/` | the library -- `core/` (`faction`, published), `protocol/` (`faction-protocol`) and `spec-model/` (`faction-spec-model`) -- every gate at full strength, scored on every commit |
| `validation/` | everything that checks the library -- `ladder/`, `core-validation/`, `memory/`, `protocol-validation/` and `system-tests/` |
| `xtask/` | the gates: serge4rust's, and faction's own -- the system tests' and the chaos runs' |

A crate the library gains goes under `crates/`, and joins the gates' and the
scorer's lists of the library; a package that checks the library goes under
`validation/`. A directory is named for its package without the `faction-`
prefix, `core/` holding `faction` itself.

## Strict Rules

### Test-driven

Tests are written first and seen failing before any implementation.

### Test preservation

**NEVER remove a test without explicitly asking the user first.**

### Assertion integrity

**NEVER relax a test assertion without explicitly asking the user first.**

### No re-export shims

Every `use` points directly to the module where the symbol is defined.

### The specification comes first

The specification in `spec/` is normative and the crate is one implementation of it
(`docs/ADRs/P0-ADR-SpecificationIsNormativeCrateIsReference.md`). A change of behaviour
changes the specification first — the prose, the schema, the decision table's rows, a
vector for every row it adds or changes, and its version — then the crate
(`docs/ADRs/P2-ADR-SpecifiedBeforeAnyNewPhase.md`). The specification sits at the
repository root, read by the ladder and never by the crate. Vectors are written by hand
and checked against a model independent of the crate before the crate runs them; never
export them from the crate.

The model is `crates/spec-model/` (`faction-spec-model`,
`docs/ADRs/P1-ADR-IndependentModelOfTheSpecification.md`): `no_std`, free of unsafe
code, and held to every gate the library is held to. It is written from `spec/SPEC.md`
and `spec/matrix.json`, never from `crates/core/`, and depends on nothing of `faction` --
`deny.toml` refuses it -- so the two meet only in the specification's encoding, in the
ladder. It reads the decision table and answers a command by the first row that
applies; what it owns is what the table cannot say, in `rules/rule_book.rs`: each row's
situation and change. A row the matrix gains needs its rule there, or the model's
conformance tier fails; a command, an outcome or a stage the vocabulary gains is named in
`vocabulary/`.

### Additive releases

A phase only adds: commands, outcomes, stages, configuration, fields of the view. It never
changes what an earlier release answers: the specification's growth rule (§1) omits a new
member at its initial value and names a new command in no earlier vector's admissible
commands, so every released vector passes unchanged, and `spec/released.json` fails the
conformance tier on one removed or edited. The one way out is a withdrawal, to correct a
defect a released vector shows, never to grow: `released.json` marks it withdrawn at the
correcting version, and its bytes move, unchanged, to `spec/withdrawn/` (0.7.0 withdrew
vector 113). The other is a re-encoding, of every released vector at once, never of an
answer: `released.json` records every re-encoding of a vector, in order, each digest beside
the released one, and the bytes each re-encoding replaced are kept under `spec/released/`
(0.8.0 wrote them as receipts, 0.9.0 made the view's change in flight a list). It lists the commands each released version
names too: both conformance tiers compare a released vector's admissible commands among
those its version names (`validation/ladder/tests/support/growth.rs`). Specification
0.5.0 was the first to grow by the rule. Before the rule the encoding grew in place,
rewriting vectors -- never an outcome -- and the view's `addition` became
`reconfiguration`, a list, `reconfigurations`, since 0.9.0. Phase 0's tests pass unchanged at Phase 6 (`docs/ROADMAP.md`).

## Orthogonality, trait surface and cognitive complexity

**When changing productive code, always maximize orthogonality and testable surface through traits, and minimize cognitive complexity.**

Specifically:
- prefer extracting behavior behind traits so individual pieces can be tested and swapped independently
- prefer small, focused methods with a single responsibility over large methods with many branches
- prefer named structs with methods over free functions operating on external state
- when `crap4rust` or a reviewer flags a function as too complex, reduce it by extracting internal structs with methods and adding integration coverage — not by extracting standalone helper functions
- never increase cognitive complexity to pass a test; find the root cause and fix it there
- when introducing a new protocol dependency seam, place the contract in `traits/`, place the protocol-facing state/data model parallel to the protocol, and place the concrete implementation in its own dedicated implementation area
- make constructors depend on traits, not directly on concrete implementations
- ALL dependencies are injected through the SINGLE constructor and stored in the struct
- apply the same split recursively to nested dependencies: trait first, state/data model second, concrete implementation third

## User coding standards

- **one struct per file** — each struct gets its own file
- **do not use fully qualified paths** — use `use` imports instead
- **no unit tests** — only integration tests are allowed
- **no unnecessary comments** — code should be self-documenting
- **consolidate functions** — place scattered functions inside structs
- **no `&mut` parameters** — prefer return values over mutation
- **`pub mod` only in `mod.rs` and `lib.rs`** — no nested `pub mod`
- **test file naming** — one test file per source file, named `<source file name>_tests.rs`
- **`all_tests.rs`** — reference test files one by one, no `#[path = ...]`
- **AAA structure** — arrange tests with `Arrange`, `Act`, `Assert` sections separated by blank lines
- **`// Arrange & Act`** — use if there is no separate `Arrange`
- **`// Act & Assert`** — use if there is no separate `Act`
- **copyright header** — add the repository copyright and license header to every Rust source file
- **test naming**: `<method>_<description>_<outcome>` where `<method>` is the function called in the Act section. Property tests are exempt.
- **variable naming**: match the type. `<StructName>` → `<name>`, `Config` → `config`. No single-letter vars. No legacy or cryptic names.

## State transition test coverage — invariant

`spec/matrix.json` gives every (stage × command) pair its row: what each stage admits,
and the rows in check order. The conformance tier (`validation/ladder/tests/conformance/`) runs
every vector, and every row is exercised by one. The transition matrix tests under
`validation/ladder/tests/matrix/` cover every (stage × command) pair, each case naming the row it
exercises and checked against it. This coverage MUST be maintained — no regression, no
gaps. `pair_sweep_tests.rs` enforces it:
`process_of_every_stage_and_command_the_table_names_answers_as_a_row_of_the_pair` answers every
pair the table names and checks it against the pair's rows, and fails on a stage or a command
its maps lack.

- Valid transitions live in `state_transition_matrix_tests.rs` and expect the row's
  result; rejected commands live in per-state files (`initial_invalid_tests.rs`,
  `pinging_invalid_tests.rs`, `collecting_invalid_tests.rs`,
  `bootstrapped_invalid_tests.rs`, `coordinating_invalid_tests.rs`,
  `reconfiguring_invalid_tests.rs`, `removed_invalid_tests.rs`) under the row
  `not-admitted` -- Pinging refuses a change's
  coordination and liveness alone, `Removed` everything but the probe, and
  its file also asserts it accepts the rest -- and `admissible_invariant_tests.rs` checks each stage's
  admissible set against the table's `admits` and against
  `{ c ≠ Probe : c is not rejected } ∪ { Probe }`.
- Any new state or command variant MUST add its rows to the table first, then the
  matching cases here.
- `Bootstrapped` is the only conclusion; `Coordinating` and `Reconfiguring` are a
  concluded node with changes in flight, below its bound and at it, each an addition or
  a removal, shown as `PeerState::Bootstrapped`;
  `Removed` is a node whose own removal committed, shown as `PeerState::Removed`. A missed deadline is
  non-terminal (`DeadlineMissed`), reported as `PeerState::TimedOut` via a derived view
  flag.
- Liveness is no stage: the concluded stages alone admit its four commands, and the
  suspected members, the missed periods, the member probed last and the quorum are what
  the view reports of it. The property tier holds its three invariants, and removal's
  -- a removal proposed exactly when the quorum can spare the member
  (`property/liveness_tests.rs`).

## State transition model

Every `punch` arm MUST follow this exact pipeline in order:

1. **predicates** — pre-compute all branch-determining values (e.g. `index`, `classification`, `is_dup`)
2. **outputs** — compute the output vector via a pure function (`compute::observed_output(...)`) or equivalent
3. **new_state** — compute the new state values via a pure `match` expression that returns a tuple, with NO mutation inside the match arms (use `iter().enumerate().map().collect()` instead of `let mut v = ...; v[i] = true`)
4. **mutation** — assign the computed values back to the working variables (e.g. `phase1_confirmed = new_phase1_confirmed;`)
5. **single return** — exactly one `Some((outputs, Stage::<State>(Self { ... })))` expression per arm; the commands a stage does not admit, a probe among them, end in one arm answering `None`

Violations of this model (early returns, mutation inside match arms, multiple exit points) are not acceptable.
