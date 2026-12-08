//! # Derive::Diff::Project: the diff realization family
//!
//! ## What this is
//!
//! The schema identity for one selectable diff backend.
//!
//! ## Why it exists
//!
//! A selection record is only useful if it can be compared across upstream
//! revisions: which backends existed, and which are new. That requires an
//! identity of its own.
//!
//! ## What it refuses
//!
//! - A quality claim: selection is not qualification.

pub mod Realization;

pub mod Receipt;

/// The record schema these values are written against.
pub const SCHEMA:&str = "Land.Diff.Realization/0";
