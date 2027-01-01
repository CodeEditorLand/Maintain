//! # DeriveRuntime::Runtime::Project: the runtime record family
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Runtime.Entry/0"` these values
//!   are written against.
//! - `Schema index`: declares `Entry` (one acquired runtime) and `Resolution`
//!   (one pin checked against one architecture).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Entry` and `Resolution` own the
//!   records.
//! - Does not introduce a fourth knowledge scope: these are records, not a new
//!   database owner.
//!
//! Because: the cache is the input and the resolution is the decision; both
//! need identities of their own so a receipt can name them.
//!
//! Schema index: `Project` declares the runtime records.

#[path = "Project/Entry.rs"]
pub mod Entry;

#[path = "Project/Resolution.rs"]
pub mod Resolution;

/// The record schema these values are written against.
pub const Schema: &str = "Land.Runtime.Entry/0";
