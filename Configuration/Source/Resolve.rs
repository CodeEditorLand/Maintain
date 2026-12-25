//! # Resolve: the query that turns facts into a work queue
//!
//! ## Contract
//!
//! - `Load::Fn(Path:&Path) -> Result<Fact::Struct, Fault::Enum>`: read and
//!   parse a services fact, refusing any `Schema` value other than
//!   `Schema::Const`.
//! - `Fn::Fn(Path:&Path) -> Result<Vec<Candidate::Struct>, Fault::Enum>`:
//!   return the `Side == "node"` services sorted by `Dependents` then `ID`.
//! - `MUST` read the schema from `Schema::Const` and refuse any other
//!   (mechanism: `if Fact.Schema != Schema::Const` -> `Fault::Enum::Schema`).
//! - `MUST NOT` include a side other than `node` (mechanism: `filter` on `Side
//!   == "node"`).
//! - Refuses a missing, unreadable or wrongly-schemed fact as
//!   `Fault::Enum::Missing`, `Fault::Enum::Read` or `Fault::Enum::Schema`
//!   (mechanism: `Result` via `Guard` and `map_err`).
//!
//! ## Limits
//!
//! - Does not use `Resolution` in ranking; the field is parsed only.
//! - Does not exclude a service that lacks a `Resolution`.
//! - Does not deduplicate candidates by `ID`.
//! - Does not include `browser` or unknown-side services.
//!
//! Because: the order in which VS Code is replaced is derived from the fact
//! tree, not chosen by a plan document somebody has to remember to update.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Candidate;

pub mod Fact;

pub mod Fault;

pub mod Fn;

pub mod Load;

pub mod Resolution;

pub mod Schema;

pub mod Service;
