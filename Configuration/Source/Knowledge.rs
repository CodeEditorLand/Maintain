//! # Knowledge: the records a construction can be rebuilt from
//!
//! ## Contract
//!
//! - `MUST` expose the bounded context's child modules and hold no definition
//!   here (mechanism: module declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Database`, `Export`, `Identity`,
//!   `Ask`, `Claim`, `Dispatch`, `Duplicate`, `Ingest`, `Publish`, `Round`,
//!   `Placement`, `Pages`, `Workaround`, `ReadOnly`, `Reader`, `Reconcile`,
//!   `Record` and `Scope` own the records and operations.
//!
//! Schema index: `Knowledge` declares the context's modules.

pub mod Database;

pub mod Export;

pub mod Identity;

pub mod Ask;

pub mod Claim;

pub mod Dispatch;

pub mod Duplicate;

pub mod Ingest;

pub mod Publish;

pub mod Round;

pub mod Placement;

pub mod Pages;

pub mod Workaround;

pub mod ReadOnly;

pub mod Reader;

pub mod Reconcile;

pub mod Record;

pub mod Scope;
