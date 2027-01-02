//! # Scenario::Conformance::Invariant::Fallback: serde defaults of the invariant vocabulary
//!
//! ## Contract
//!
//! - One leaf per serde `default` function referenced by `Invariant::Enum`
//!   field attributes; each returns the same constant default as before the
//!   decomposition (`true`, `actual`, `package`, `extension`,
//!   `planned-run`, `M`, `effects`, `1` and `1`).
//!
//! ## Limits
//!
//! - Pure constants; no parsing or validation lives here.

pub mod Actual;

pub mod Effects_Observation;

pub mod Expected_Count;

pub mod Extension_Observation;

pub mod Package_Observation;

pub mod Planned_Observation;

pub mod True;

pub mod Version_Delta;

pub mod Worktree_Status;
