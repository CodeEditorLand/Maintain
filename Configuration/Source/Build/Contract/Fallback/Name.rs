//! # Build::Contract::Fallback::Name: the base product name
//!
//! ## Contract
//!
//! - `Const: &str = "Mountain"`: the base name a build falls back to when
//!   `--Name` and `MOUNTAIN_ORIGINAL_BASE_NAME` are both absent.
//! - `MUST` the value keep its shipped literal spelling.
//!
//! ## Limits
//!
//! - Only the name literal; does not validate or compose the product name.

/// The base name a build falls back to.
pub const Const:&str = "Mountain";
