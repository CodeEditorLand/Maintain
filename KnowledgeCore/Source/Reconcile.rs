//! # Knowledge::Reconcile: a Plan against the Export that claims it
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot) -> Type<Record::Reconciliation::RecordReconciliation>`:
//!   compares the Plan's `Operation` records with the Export's `Receipt`
//!   records under `Target/Knowledge/{Plan,Export}/IPC.redb`, returning
//!   Missing, Stale, Failed, Superseded, Foreign, Legacy, Drifted and
//!   Unverified lists.
//! - `Projection::Fn(LandRoot) -> Type<String>`: returns the
//!   `Family#Generation` projection the Plan requires.
//! - `Generation::Fn(Name, Operation) -> String`: digests the family name and
//!   the sorted operation records.
//! - `MUST` verify an artifact's bytes against the receipt's recorded `Attempt`
//!   before the receipt can satisfy an operation (mechanism: `Verify::Fn`
//!   returns `Verdict::ReconcileVerdictEnum`).
//! - Refuses a missing Plan or Export file (mechanism: `Result` returns
//!   `Enum::Refused`), a wrong scope (mechanism: `Reader::Fn::Fn` returns
//!   `Result`), and an undecodable record or missing string field (mechanism:
//!   `Field::Fn` returns `Result`).
//!
//! ## Limits
//!
//! - Does not verify receipts whose projection is foreign or a bare legacy
//!   family name; it reports them separately.
//! - Omits a failed receipt whose operation is no longer carried by the Plan.
//! - Only `Generated` and `Unchanged` receipt statuses are verified; other
//!   statuses are reported as failed.
//!
//! Cohesive mechanism: `Fn::Fn`, `Projection::Fn` and `Generation::Fn` share
//! the Plan/Export reconciliation model; `Verify::Fn` and `Field::Fn` are its
//! private helpers.
//!
//! Schema index: `Reconcile` declares its six leaves.

#[path = "Reconcile/Field.rs"]
pub mod Field;

#[path = "Reconcile/Fn.rs"]
pub mod Fn;

#[path = "Reconcile/Generation.rs"]
pub mod Generation;

#[path = "Reconcile/Projection.rs"]
pub mod Projection;

#[path = "Reconcile/Verdict.rs"]
pub mod Verdict;

#[path = "Reconcile/Verify.rs"]
pub mod Verify;
