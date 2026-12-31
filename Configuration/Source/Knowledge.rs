//! # Knowledge: the records a construction can be rebuilt from
//!
//! ## Contract
//!
//! - `MUST` expose the bounded context's Maintain children and hold no
//!   definition here (mechanism: module declarations only).
//! - `MUST` keep only the Build-dependent children (`Pages` and `Placement`) in
//!   Maintain: the pure records and operations (`Ask`, `Claim`, `Dispatch`,
//!   `Duplicate`, `Ingest`, `Publish`, `Reconcile`, `Round` and `Workaround`)
//!   live in the lower `KnowledgeCore` leaf crate (`::KnowledgeCore::<Child>`),
//!   and the lower database, export, read-only, record and scope owners live in
//!   the `Knowledge` leaf crate (`::Knowledge::<Child>`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Pages` and `Placement` own the
//!   Build-backed publication and placement records.
//!
//! Schema index: `Knowledge` declares the context's Build-backed children.

pub mod Pages;

pub mod Placement;
