//! # Knowledge::Placement: apply the declared build placements
//!
//! ## Contract
//!
//! - `Fn::Fn(Store) -> Result<usize, String>`: reads `Placement` rows, seeds
//!   `Store::Workflow::Placement::Defaults()` when the table is empty, copies
//!   each active row's `From` to `To` (creating parent directories), journals
//!   the touched rows as a `Reduction`, and returns how many were placed.
//! - `MUST` treat an empty regime as active, `Key=Value` as environment
//!   equality, and a bare name as set and non-empty.
//! - `MUST` run inside `Store::Foundation::Family::Txn::Fn` so store writes and
//!   the journal are one transaction.
//! - When the store is locked by another process (e.g. `Rest Server` holds
//!   `Knowledge.redb` during a concurrent build), `Fn::Fn` MUST fall back to a
//!   read-only snapshot copy of the store: read the `Placement` rows from the
//!   snapshot, apply the file copies, attempt the journal best-effort, and
//!   return success rather than failing the Sky build's `astro:build:done`
//!   `Maintain Place` call (never kills the lock holder).
//! - Refuses a missing source for an active placement (mechanism:
//!   `Result`/guard) and a destination or copy failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not roll back filesystem copies already made when a later placement
//!   fails; only the store transaction is atomic.
//! - Does not remove a destination when a placement is no longer active.
//! - Does not validate placement rows beyond the source file check.
//! - In the snapshot fallback the journal append is best-effort: if the live
//!   store is still locked the placement runs without a `Placement::Apply`
//!   reduction.
//!
//! Implementation detail: `Active::Fn` is used by `Fn::Fn` and `Apply::Fn`
//! alone.
//!
//! Schema index: `Placement` declares its six leaves.

#[path = "Placement/Active.rs"]
pub mod Active;

#[path = "Placement/Apply.rs"]
pub mod Apply;

#[path = "Placement/Fallback.rs"]
pub mod Fallback;

#[path = "Placement/Fn.rs"]
pub mod Fn;

#[path = "Placement/Locked.rs"]
pub mod Locked;

#[path = "Placement/Snapshot.rs"]
pub mod Snapshot;
