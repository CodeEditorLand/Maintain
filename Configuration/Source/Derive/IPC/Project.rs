//! # Derive::IPC::Project: the operation record a consumer reads
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Protocol.Operation/0"` these
//!   values are written against.
//! - `Schema index`: declares `Cancellation`, `Operation`, `Outcome` and
//!   `Parameter`.
//! - `MUST` keep field order canonical: the record's serialization is its
//!   identity input (mechanism: `Operation` declaration order and
//!   `Identity::Canonical::Value`).
//! - Refuses a revision field and an inferred effect: neither is stored
//!   (`Effect` is `Option<String>` and set to `None` by `Extract`) (mechanism:
//!   type).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own the record
//!   parts.
//!
//! Schema index: `Project` declares the record's parts.

#[path = "Project/Cancellation.rs"]
pub mod Cancellation;

#[path = "Project/Operation.rs"]
pub mod Operation;

#[path = "Project/Outcome.rs"]
pub mod Outcome;

#[path = "Project/Parameter.rs"]
pub mod Parameter;

#[path = "Project/Schema.rs"]
pub mod Schema;
