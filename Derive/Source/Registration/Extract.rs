//! # Derive::Registration::Extract: read service registrations
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Result<Vec<Service::ProjectService>, Vec<String>>`: walks a
//!   module for `registerSingleton(Service, Implementation,
//!   InstantiationType.X)` and `services.set(Service, Instance)` calls and
//!   returns each readable call as a `Service::ProjectService`.
//! - `Receipt(Text, Path) -> Result<Receipt::ProjectReceiptRowType, Vec<String>>`: counts
//!   every registration-shaped call as `Candidate`, each produced record as
//!   `Recognized`, and the difference as `Unsupported`.
//! - `MUST` distinguish `Singleton` from `Collection` registrations: the two
//!   are different edges (mechanism: `Kind` field).
//! - `MUST` keep `Lifecycle` as the last segment of the third argument, or
//!   `Instance` for a collection binding and `Unspecified` when a singleton
//!   states none (mechanism: `Record`).
//! - Refuses a call whose first two arguments are not names: counted as a
//!   candidate but no record is produced (mechanism: `Option`/`return`).
//!
//! ## Limits
//!
//! - Does not resolve argument types or interpret the implementation.
//! - Reads registrations in top-level expression statements and in function
//!   bodies reached from top-level or exported function declarations; does not
//!   descend into classes, arrow callbacks or arbitrary expression trees.
//! - A call whose callee is `registerSingleton` or `services.set` on `services`
//!   counts as a candidate even when its arguments are not readable.
//!
//! Cohesive mechanism: `Found`, `Fn` and `Receipt` are one selection pass;
//! `Receipt` re-runs the same `Extractor` so records and counts agree, and the
//! private `Extractor`, `Statement`, `Body`, `Expression`, `Member`, `Record`,
//! `Callee` and `Name` helpers serve that pass alone.

#[path = "Extract/Call.rs"]
pub mod Call;

#[path = "Extract/Extractor.rs"]
pub mod Extractor;

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Found.rs"]
pub mod Found;

#[path = "Extract/Receipt.rs"]
pub mod Receipt;

#[path = "Extract/Walk.rs"]
pub mod Walk;
