//! # Derive::Runtime: what a construction could execute
//!
//! ## What this is
//!
//! Reads an acquisition cache and resolves an exact runtime requirement against
//! it.
//!
//! ## Why it exists
//!
//! R10 found three Node identities in one build; R11 measured a fourth. A
//! construction cannot claim reproducibility while its runtime is named by a
//! major version and its cache is keyed the same way. This family turns the pin
//! into a checked fact.
//!
//! ## What it refuses
//!
//! - A network lookup: resolution reads what is on disk.
//! - A digest claim: a version string is not an artifact identity.
//!
//! Schema index: `Runtime` declares its child modules.

pub mod Extract;

pub mod Project;

pub mod Resolve;
