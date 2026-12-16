//! # Derive::Runtime::Project: the runtime record family
//!
//! ## What this is
//!
//! Schema identities for the runtime cache and the resolution answer.
//!
//! ## Why it exists
//!
//! A construction must be able to say which exact runtime it used. The cache is
//! the input; the resolution is the decision; both need identities of their own
//! so a receipt can name them.
//!
//! ## What it refuses
//!
//! - A fourth knowledge scope: these are records, not a new database owner.

pub mod Entry;

pub mod Resolution;

/// The record schema these values are written against.
pub const SCHEMA:&str = "Land.Runtime.Entry/0";
