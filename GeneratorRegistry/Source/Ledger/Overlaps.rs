//! # GeneratorRegistry::Ledger::Overlaps: committed overlap allow-list pairs
//!
//! ## Contract
//!
//! - `Fn`: committed overlap allow-list pairs.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Ledger`; the parent owns the shared contract.

/// Output paths whose duplicate producer is allowlisted in report mode.
///
/// `Build::Order::Build_From` also consults this table: an allowlisted path
/// written by two producers is a duplicate-producer read-modify-write pair, so
/// neither producer's read of that path creates a producer ordering edge.
/// Empty: every generated output has one producer, and a duplicate-producer
/// read-modify-write on a Rest fact input such as
/// `Element/Mountain/tauri.conf.json` is refused so a build cannot churn the
/// input digest the fact snapshot records.
pub fn Fn() -> &'static [&'static str] { &[] }
