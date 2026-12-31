//! # Manual::Run: semantic generator identity for the generated build manual
//!
//! ## Contract
//!
//! - `Generator`: the semantic stage version of the generated build manual,
//!   bumped only when manual rendering semantics change, never on a package
//!   version bump.
//! - Orchestration (`Fn`) lives in Maintain's `crate::Manual::Run::Fn`; the
//!   Manual leaf crate owns rendering, pages, JSON, text and file writes.
//!
//! ## Limits
//!
//! - Pure identity constant; no catalog, cache or file access.

/// Semantic generator identity of the manual stage.
pub const Generator: &str = "Maintain.Manual@2";
