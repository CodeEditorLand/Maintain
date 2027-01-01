//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Legacy: Whether one Rust module's leading doc header marks it legacy.
//!
//! ## Contract
//!
//! - `Fn`: whether one Rust module's leading doc header marks it legacy.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit`; the parent
//!   module owns the shared contract.

/// Whether one Rust module's leading doc header marks it legacy.
pub fn Fn(Text: &str) -> bool {
	Text.lines().take(32).any(|Each| Each.trim() == "//! ## Legacy")
}
