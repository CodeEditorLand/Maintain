//! # Knowledge::Ingest: put a fact into the store, durably
//!
//! ## Contract
//!
//! - `Fn::Fn(Store, Facts) -> Result<usize, String>`: loads the services fact
//!   through `Resolve::Load`, writes one `Service` record per service plus
//!   metadata, and replaces the `Service` and `Metadata` tables in one
//!   transaction; returns how many service records were written.
//! - `Show::Fn(Store) -> Result<(usize, Vec<String>), String>`: returns the
//!   service record count and sorted keys, or refuses an absent store.
//! - `Scope::Const` is the scope string (`global`) written in the metadata.
//! - Refuses a service without `Resolution` (mechanism: `Result<_, String>`).
//! - Refuses an absent store in `Show::Fn` (mechanism: `Store.is_file` guard
//!   returns `Result`).
//!
//! ## Limits
//!
//! - Does not validate the fact schema itself; `Resolve::Load` owns loading and
//!   schema validation.
//! - Does not preserve fields outside the mapped `Service` record; `Line`,
//!   `SourceSha256` and `Type` are written as `None`/empty.
//! - Does not merge with existing rows; `Replace` removes service rows missing
//!   from the fact.
//!
//! Cohesive mechanism: `Fn::Fn` and `Show::Fn` share the services fact and
//! store contract.
//!
//! Schema index: `Ingest` declares its three leaves.

#[path = "Ingest/Fn.rs"]
pub mod Fn;

#[path = "Ingest/Scope.rs"]
pub mod Scope;

#[path = "Ingest/Show.rs"]
pub mod Show;
