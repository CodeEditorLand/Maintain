//! # Build::Package::Tests: unit fixtures for the package source, copy, stage and emitter
//!
//! ## Contract
//!
//! - `Cache`: `Bypass`, `Invalidate`, `Keep`, `Lease`, `Maintain`, `Prune`,
//!   `Recovery` and `Telemetry` cover package stage-cache pruning,
//!   invalidation, lease, keep, bypass and telemetry behavior over temporary
//!   package roots.
//! - `Copy`: digest-keyed incremental app-copy reuse, invalidation and
//!   symlink dereference.
//! - `Emit`: canonical manifest emit, checksum sums and plan-label refusal.
//! - `Schema`: manifest and checksum parsing over the portable-package wire
//!   documents.
//! - `Source`: plan label and node-fact derivation into the typed package
//!   source.
//! - `Stage`: full package stage, cache hit, restage and manifest/checksum
//!   reuse over Tauri and Rest fixtures.
//! - `Support`: shared temporary roots, stage sources, cache serialization and
//!   symlink helpers.
//! - `Verify`: package verification, ledger projection and probe streaming.
//!
//! ## Limits
//!
//! - Writes only temporary fixtures under the system temporary directory and
//!   removes them after each test; never writes the repository, its caches or
//!   the folded projections.
//!
//! Schema index: `Tests` declares the `Cache`, `Copy`, `Emit`, `Schema`,
//! `Source`, `Stage`, `Support` and `Verify` test categories.

pub mod Cache;

pub mod Copy;

pub mod Emit;

pub mod Schema;

pub mod Source;

pub mod Stage;

pub mod Support;

pub mod Verify;
