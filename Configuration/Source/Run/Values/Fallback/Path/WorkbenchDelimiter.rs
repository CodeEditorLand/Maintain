//! # Run::Values::Fallback::Path::WorkbenchDelimiter: the workbench delimiter
//!
//! ## Contract
//!
//! - `Const`: `"-"`, the delimiter that separates a profile name from its
//!   workbench suffix.
//!
//! ## Limits
//!
//! - Does not split profile names; callers apply the literal.

/// The delimiter between a profile and its workbench.
pub const Const:&str = "-";
