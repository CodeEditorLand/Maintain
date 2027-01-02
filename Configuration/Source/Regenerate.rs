//! # Regenerate: the one ordered post-hold regeneration pipeline
//!
//! ## Contract
//!
//! - `Stage::RegenerateStageEnum::All()` is the seven-stage CLI view over the
//!   one semantic stage DAG `Build::Pipeline` (shared with
//!   `Build::Driver::Derive::Fn`):
//!   1. `Rest Inspect Fact` (`Rest.exe Fact`, working directory
//!      `Element/Rest`);
//!   2. `Maintain Codegen` (`Build::Order::Check`, `Facts::Ensure::Auto_Gated`,
//!      then every `Codegen::Engine::All::Operations::Const` generator in
//!      order);
//!   3. `Maintain Derivations` (every selected catalog domain in
//!      `Build::Order::Sort_Producers` order, then `StateAuthority::Derived::Publish::Fn`);
//!   4. `Maintain Provenance` (`Provenance::Run::Fn` writes and publishes the
//!      provenance ledger and registry projection);
//!   5. `Maintain Gate` (pre-Gate settle compacts `Target/Knowledge.redb`
//!      through `Store::Derived::Compact::Fn`, then `Gate::Fn`, every outcome
//!      must pass);
//!   6. `Maintain Implementation` (implementation-state ledger write);
//!   7. `Maintain Manual` (build manual write).
//! - `Run::Fn(DryRun)` prints the ordered plan and exact standalone commands
//!   under `--DryRun`; without it, it calls `Build::Pipeline::Run(&Root,
//!   Build::Pipeline::Selection::Regenerate)`, which runs the stage DAG with
//!   semantic stage identities, checkpoint/resume, affected-stage selection and
//!   the shared outcome report; the first red stage refuses the command.
//! - `Checkpoint`: `Regenerate::Checkpoint` is the semantic stage
//!   checkpoint/resume owner over the shared `Validate::Incremental`
//!   pass-outcome ledger in `Hosted::Stage::Cache`; the DAG computes each
//!   stage's four semantic digests and probes/records it.
//! - Pre-Gate settle: the DAG `StoreCompact` node (grouped under the
//!   `MaintainGate` CLI stage) compacts `Target/Knowledge.redb` through
//!   `Store::Derived::Compact::Fn` after the last store-writing stage and
//!   before `Gate::Fn`; an absent store is a no-op and the `compacted`/`no-op`
//!   boolean is logged. Compaction `MUST` be the last store step before Gate:
//!   stages 1-4 write the store and a single-region redb doubles its file on
//!   any page shortage, so compacting earlier lets it regrow.
//! - `MUST NOT` run cargo or any build system; `Rest Fact` requires a binary
//!   already built from current sources.
//! - Post-hold precondition: build the two binaries from current sources
//!   (`cargo build -p Rest --bin Rest`, `cargo build -p Maintain --bin
//!   Maintain`). Then:
//! - `Target/debug/Maintain.exe Regenerate` runs all seven stages in order;
//! - `Target/debug/Maintain.exe Regenerate --DryRun` prints every stage, owner,
//!   standalone command and expected green/red state without writing.
//! - Standalone equivalents, in the same order: `Element/Rest/Target/debug/
//!   Rest.exe Fact` from `Element/Rest`; `Target/debug/Maintain.exe Codegen
//!   <Operation>` for every `Codegen::Engine::All::Operations::Const` entry;
//!   `Target/debug/Maintain.exe Derivations Emit`; `Target/debug/Maintain.exe
//!   Provenance`; `Target/debug/Maintain.exe Gate`; `Target/debug/Maintain.exe
//!   Implementation`; `Target/debug/Maintain.exe Manual`.
//! - The pre-Gate compaction runs in-process through
//!   `Store::Derived::Compact::Fn`, the same owner behind
//!   `Target/debug/Store.exe Compact --Store Target/Knowledge.redb`; it is not
//!   an eighth stage or a separate binary invocation.
//! - After a package exists, compare its manifest digest with the verify
//!   report: `Target/debug/Maintain.exe Build Package Verify --PackageRoot
//!   <package> --JSON > <verify.json>`, then `Target/debug/Maintain.exe Build
//!   Package Probe --PackageRoot <package> --VerifyReport <verify.json>`.
//!
//! ## Limits
//!
//! - Source regeneration only; packaging and the packaged manifest-digest probe
//!   stay in `Build::Package::Probe` after a package exists.
//! - Does not replace `Maintain Build`: both CLI surfaces are thin adapters
//!   over the same `Build::Pipeline` stage DAG (`Selection::Regenerate` and
//!   `Selection::Build`).
//!
//! Schema index: `Regenerate` declares the ordered pipeline children.

pub mod Checkpoint;

pub mod Run;

pub mod Stage;

#[cfg(test)]
mod Tests;
