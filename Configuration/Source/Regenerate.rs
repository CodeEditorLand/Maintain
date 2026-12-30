//! # Regenerate: the one ordered post-hold regeneration pipeline
//!
//! ## Contract
//!
//! - `Stage::Enum::All()` is the single ordered pipeline:
//!   1. `Rest Inspect Fact` (`Rest.exe Fact`, working directory
//!      `Element/Rest`);
//!   2. `Maintain Codegen` (every `Codegen::Engine::All::Operations::Const`
//!      generator in order);
//!   3. `Maintain Derivations` (every non-`BuildOnly` catalog domain in
//!      `Build::Order::Sort_Producers` order, then `StateAuthority::Publish`);
//!   4. `Maintain Provenance` (`Provenance::Run::Fn` writes and publishes the
//!      provenance ledger);
//!   5. `Maintain Gate` (pre-Gate settle compacts `Target/Knowledge.redb`
//!      through `Store::Derived::Compact::Fn`, then `Gate::Fn`, every outcome
//!      must pass);
//!   6. `Maintain Implementation` (implementation-state ledger write);
//!   7. `Maintain Manual` (build manual write).
//! - `Run::Fn(DryRun)` prints the ordered plan and exact standalone commands
//!   under `--DryRun`; without it, each stage runs in order and the first red
//!   stage refuses the command.
//! - `MUST NOT` reorder stages: `Gate` verifies the `Provenance` manifest, so
//!   `Provenance` must precede `Gate`.
//! - Pre-Gate settle: `Run::Fn` compacts `Target/Knowledge.redb` through
//!   `Store::Derived::Compact::Fn` at the start of stage 5, after the last
//!   store-writing stage and before `Gate::Fn`; an absent store is a no-op
//!   and the `compacted`/`no-op` boolean is logged. Compaction `MUST` be the
//!   last store step before Gate: stages 1-4 write the store and a
//!   single-region redb doubles its file on any page shortage, so compacting
//!   earlier lets it regrow.
//! - `MUST NOT` run cargo or any build system; `Rest Fact` requires a binary
//!   already built from current sources.
//!
//! ## Commands
//!
//! Post-hold precondition: build the two binaries from current sources
//! (`cargo build -p Rest --bin Rest`, `cargo build -p Maintain --bin
//! Maintain`). Then:
//!
//! - `Target/debug/Maintain.exe Regenerate` runs all seven stages in order;
//! - `Target/debug/Maintain.exe Regenerate --DryRun` prints every stage, owner,
//!   standalone command and expected green/red state without writing.
//!
//! Standalone equivalents, in the same order: `Element/Rest/Target/debug/
//! Rest.exe Fact` from `Element/Rest`; `Target/debug/Maintain.exe Codegen
//! <Operation>` for every `Codegen::Engine::All::Operations::Const` entry;
//! `Target/debug/Maintain.exe Derivations Emit`; `Target/debug/Maintain.exe
//! Provenance`; `Target/debug/Maintain.exe Gate`; `Target/debug/Maintain.exe
//! Implementation`; `Target/debug/Maintain.exe Manual`.
//! The pre-Gate compaction runs in-process through
//! `Store::Derived::Compact::Fn`, the same owner behind
//! `Target/debug/Store.exe Compact --Store Target/Knowledge.redb`; it is not
//! an eighth stage or a separate binary invocation.
//!
//! After a package exists, compare its manifest digest with the verify
//! report: `Target/debug/Maintain.exe Build Package Verify --PackageRoot
//! <package> --JSON > <verify.json>`, then `Target/debug/Maintain.exe Build
//! Package Probe --PackageRoot <package> --VerifyReport <verify.json>`.
//!
//! ## Limits
//!
//! - Source regeneration only; packaging and the packaged manifest-digest probe
//!   stay in `Build::Package::Probe` after a package exists.
//! - Does not replace `Maintain Build`: the build still runs the same owners
//!   through `Build::Driver::Derive::Fn`.
//!
//! Schema index: `Regenerate` declares the ordered pipeline children.

pub mod Run;

pub mod Stage;

#[cfg(test)]
mod Tests;
