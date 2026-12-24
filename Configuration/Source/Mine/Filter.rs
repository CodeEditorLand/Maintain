//! # Mine::Filter: ignore, ignore-row and triage leaves
//!
//! ## Contract
//!
//! - Declares the `Filter` children of `Mine`: `Ignore`, `IgnoreRow` and
//!   `Triage`; each is read from `Mine/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

#[path = "Ignore.rs"]
pub mod Ignore;

#[path = "IgnoreRow.rs"]
pub mod IgnoreRow;

#[path = "Triage.rs"]
pub mod Triage;
