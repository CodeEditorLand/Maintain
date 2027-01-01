//! # Manifest::Lock::LockFile: The file the resolved versions live in, relative to the Land root.
//!
//! ## Contract
//!
//! - `Const`: The file the resolved versions live in, relative to the Land
//!   root.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Lock`; the parent module owns the shared contract.

/// The file the resolved versions live in, relative to the Land root.
pub const Const: &str = "Cargo.lock";
