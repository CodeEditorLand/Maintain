//! # Provenance::Check: stale, drifted, missing and metadata findings with exact regeneration steps
//!
//! ## Contract
//!
//! - `Finding`: one named provenance problem: `ID`, typed `Kind`, `Path`,
//!   `Detail` and the exact `Regen` command for the owning row.
//! - `Kind`: the closed typed classification of every provenance finding
//!   (stale, drifted, missing, extra, unknown, invalid, metadata, header and
//!   coverage). `Hosted::Certificate::Problem.Code` values are mapped through
//!   `Kind::From_Problem_Code`; an unlisted domain finding code stays
//!   `Kind::DomainFinding` and keeps its original code in `Detail`.
//! - `Coverage`: every non-retired ledger row is classified as
//!   certificate-covered, gate-covered or directive-only; a row that emits
//!   outputs with neither a canonical certificate nor a named gate is a
//!   `MissingCoverage` finding.
//! - `Fn(Root) -> Result<Vec<Finding>, String>`: validate every generator and
//!   artifact row's provenance columns, policy consistency, source and
//!   certificate; compare the recorded manifest entry set and metadata with the
//!   ledger; recompute every recorded input/output digest; check the producer
//!   banner of every checked-in code/Markdown output.
//! - `Fn_From(Root, &Ledger)` and `Coverage_From(Root, &Ledger)`: the same
//!   checks over an explicit typed ledger view
//!   (`Registry::Ledger::RegistryLedgerRow`).
//! - `Fn_With(Root, Snapshot)` and `Fn_From_With(Root, &Ledger, Snapshot)`
//!   accept one caller-owned `Store::Derived::Read::Snapshot` so a caller that
//!   also reads the stored manifest shares one verified read transaction; `Fn`
//!   and `Fn_From` open one snapshot per call.
//! - Declared inputs are compared through `Digest::Clean`, the same
//!   canonicalizer `Digest::Input` uses when recording manifest paths, so a
//!   parenthetical ledger annotation such as `Target/Knowledge.redb (Editor
//!   plan)` stays metadata and matches the recorded `Target/Knowledge.redb` row
//!   instead of producing a missing/extra pair.
//! - Merkle/digest-tree verification: one `Digest::Session::Struct` memoizes every
//!   declared input/output/section/file/directory/glob digest across the
//!   parallel metadata pass and the recorded-manifest comparison; each
//!   certificate input/output section is folded through `Merkle::Root` and a
//!   passing certificate check is recorded through `Validate::Incremental`
//!   keyed by certificate content, current section roots and ledger authority,
//!   so an unchanged certificate reuses its verified pass and only a changed
//!   certificate, section or authority re-runs `Certificate::{Verify,Fresh}`;
//!   inside a full/release bypass scope the probe misses and no outcome is
//!   recorded. The recorded-vs-current input section is compared by its Merkle
//!   root (equal roots prove every row equal) and only a changed section runs
//!   the per-row stale/missing/extra comparison.
//! - Shard-aware verification: `Fn_From_With_Shards` runs
//!   `Provenance::Shard::Verify` once through the shared
//!   `Validate::Incremental` outcome ledger, reports each `Store::Shard`
//!   manifest/digest/partition problem as a `ShardMismatch` finding, and passes
//!   the per-shard Merkle roots into `Certificate_Check_Identity` and
//!   `Context_Digest_With`; a certificate touching an unchanged shard reuses
//!   its verified pass and only certificates touching a changed shard
//!   recompute.
//! - Full/Release bypass: `Fn_From_With_Shards` captures `Bypass_Active()`
//!   before each parallel dispatch and calls `Bypass_Scope::Inherit` on every
//!   worker so `Validate_Metadata` certificate `Probe`/`Record` stay no-ops
//!   under a full/release bypass scope (rayon workers do not inherit
//!   thread-local scopes).
//! - `MUST` report every finding in deterministic `(ID, Kind, Path)` order and
//!   never stop at the first one.
//! - `MUST NOT` write repository artifacts; a missing manifest is the finding
//!   `MissingManifest`, not an error. Passing certificate outcomes are recorded
//!   only in the shared `Hosted::Stage::Cache` verification ledger through
//!   `Validate::Incremental`; failed outcomes are never recorded.
//!
//! ## Limits
//!
//! - Digest comparison proves drift since the manifest was written, not that a
//!   generator's semantic invariants hold; those stay with its own check.
//!
//! ## Hierarchy
//!
//! - `Model`: the typed shapes `Kind` (`As_Str`, `From_Problem_Code` and
//!   `ImplDisplay` leaves), `Finding` (`New` constructor leaf) and `Coverage`
//!   (`Measure` leaf).
//! - `Verify`: the entry points `Fn`, `Fn_From`, `Fn_With`, `Fn_From_With`,
//!   `Fn_From_With_Shards` and `Gate`, with the row helpers `Validate_Metadata`
//!   (`Certificate_Check_Identity` leaf), `Check_Recorded`, `Spec`,
//!   `Schema_Probe` and `Show`.
//! - `Context`: `Context_Digest`, `Context_Digest_With` and the helpers
//!   `Certificate_Context` and `Source_Exists`.
//! - `Ledger`: `Coverage_From` and the `Coverage` entry point.
//! - `Test`: the temporary-root, certificate and ledger fixtures and the
//!   context-digest unit test.
//!
//! The stable public names (`Kind`, `Finding`, `Coverage`, `Fn`, `Fn_From`,
//! `Fn_With`, `Fn_From_With`, `Fn_From_With_Shards`, `Context_Digest`,
//! `Context_Digest_With`, `Coverage_From` and `Gate`) stay reachable through
//! the router aliases below; each leaf owns one nameless `Fn` or shape.
//!
//! Schema index: this file declares its children and re-exports the stable
//! public aliases; the leaves own every definition.

pub mod Model;

pub mod Verify;

pub mod Context;

pub mod Ledger;

#[cfg(test)]
mod Test;

pub use Model::Coverage::Coverage;
pub use Model::Finding::Finding;
pub use Model::Kind::Kind;
pub use Verify::Fn::Fn;
pub use Verify::Fn_From::Fn as Fn_From;
pub use Verify::Fn_From_With::Fn as Fn_From_With;
pub use Verify::Fn_From_With_Shards::Fn as Fn_From_With_Shards;
pub use Verify::Fn_With::Fn as Fn_With;
pub use Verify::Gate::Fn as Gate;
pub use Context::Context_Digest::Fn as Context_Digest;
pub use Context::Context_Digest_With::Fn as Context_Digest_With;
pub use Ledger::Coverage::Fn as Coverage;
pub use Ledger::Coverage_From::Fn as Coverage_From;
