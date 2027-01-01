//! # Feature::Contract::Line: the comma-separated feature list
//!
//! ## Contract
//!
//! - `Fn(Required:&[&str]) -> Result<String, String>`: the comma-separated
//!   feature list a manifest or command line takes.
//!
//! ## Limits
//!
//! - One leaf of `Feature::Contract`; the parent module owns the shared
//!   contract.

/// The comma-separated feature list a manifest or command line takes.
///
/// # Errors
///
/// Returns `Err` for the same reasons as `Resolve`.
pub fn Fn(Required:&[&str]) -> Result<String, String> {

	Ok(crate::Feature::Mechanism::Resolve::Fn(Required)?.join(","))
}
