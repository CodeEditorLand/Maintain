//! # Build: one Land build transaction
//!
//! ## Contract
//!
//! - Declares the four categories of one build transaction: `Contract` (the
//!   argument set, the decision row, the environment, the error, the fact
//!   reader, the fallback literals, the manifest and the target), `Resolution`
//!   (the host, the Route record, the variant and the name transforms),
//!   `Driver` (the hook-fold procedures, their drivers and the entry points)
//!   and `Transaction` (the bundle handoff, the configuration editors, the
//!   guard, the lock, the Mountain composition and the build process), plus
//!   `Package` (the one typed portable-package manifest, deterministic checksum
//!   emitter, verifier and export-ledger projection used by the `Maintain Build
//!   Package` subcommands).
//! - Declares the opt-in `Coordinator` child behind the `Reactor` Cargo
//!   feature: the single-owner build-stage session (ordered completion-driven
//!   stages, progress/cancel token/generation, bounded mailbox/ledger/counters,
//!   snapshots/subscription, cancellation/timeouts/stale rejection, graceful
//!   shutdown and the read-only `Check` mode) plus the gated wiring helpers for
//!   the export hook plan and the legacy profile sequence.
//! - `Order`: the one typed build-ordering owner. It derives producer and stage
//!   dependency graphs from the ownership map's generation declarations and
//!   inputs/outputs, rejects cycles and new unowned generated inputs before
//!   emit, and supplies the ordered producer/stage lists consumers use instead
//!   of hand-ordered lists.
//! - `Pipeline`: the one stage DAG/checkpoint orchestrator shared by
//!   `Build::Driver::Derive::Fn` and `Regenerate::Run::Fn` (semantic stage
//!   identities, deterministic DAG order, affected-stage selection,
//!   checkpoint/resume over `Regenerate::Checkpoint`, shared outcome report).
//! - `Watch`: the filesystem-change-driven incremental development loop: a
//!   debounced `Hosted::Watch` scope that maps changed files to affected stages
//!   (`Build::Pipeline`), knowledge shards, verification checks
//!   (`Validate::Select`) and test suites (`Test::Impact`), and runs only that
//!   affected work under the single-builder lock (`Build::Transaction::Lock`)
//!   through the existing checkpoint, gate and test owners.
//! - `MUST` this module declare only those children; each child owns its
//!   definitions and invariants.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the children own the
//!   build transaction.
//!
//! Schema index: `Build` declares the pieces of one build transaction.

pub mod Contract;

pub mod Resolution;

pub mod Driver;

pub mod Transaction;

pub mod Package;

pub mod Order;

pub mod Pipeline;

pub mod Watch;

#[cfg(feature = "Reactor")]
pub mod Coordinator;
