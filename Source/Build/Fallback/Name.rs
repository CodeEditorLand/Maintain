
//! # Build::Fallback::Name: the base product name
//!
//! ## What this is
//!
//! The base name a build falls back to when `--Name` and
//! `MOUNTAIN_ORIGINAL_BASE_NAME` are both absent.
//!
//! ## Why it exists
//!
//! The generated product name is `Mountain` unless a wrapper says
//! otherwise, so the fallback is part of the name the artefact ships under.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The base name a build falls back to.
pub const Const:&str = "Mountain";
