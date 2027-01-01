//! # DeriveChannel::Channel::Project::Name: one Rust variant's TypeScript spelling
//!
//! ## Contract
//!
//! - `Fn(<Variant>, <Aliases>) -> String`: the TypeScript property spelling of
//!   one Rust variant; the alias pair wins, otherwise the variant itself.
//! - `MUST` return the variant unchanged when no alias matches (mechanism:
//!   `unwrap_or_else`).
//!
//! ## Limits
//!
//! - Returns the first matching alias; duplicate aliases are not diagnosed.

/// The TypeScript property spelling of one Rust variant.
pub fn Fn(Variant: &str, Aliases: &[(&str, &str)]) -> String {
	Aliases
		.iter()
		.find(|(RustName, _)| *RustName == Variant)
		.map(|(_, TSName)| (*TSName).to_string())
		.unwrap_or_else(|| Variant.to_string())
}
