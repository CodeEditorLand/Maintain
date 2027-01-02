//! # CodegenSync::Sync::Mirror::Request: what one table mirror needs to render
//!
//! ## Contract
//!
//! - `MirrorRequestRow`: the strings one table mirror needs: `Source` (the Rust
//!   file), `Destination` (the TypeScript mirror), `Macro` (the declaring
//!   macro), `Aliases` (the Rust-to-TypeScript spelling pairs), `Kind` (the
//!   empty-table label), `Tag` (the validator label) and `Tail` (the
//!   `satisfies` type).
//!
//! ## Limits
//!
//! - Handles only a `Variant => "wire",` macro table; a mirror of another shape
//!   has its own module.

/// What one table mirror needs to render.
pub struct MirrorRequestRow<'a> {
	/// The Rust file that declares the table.
	pub Source: &'a str,

	/// The TypeScript file the mirror is written to.
	pub Destination: &'a str,

	/// The macro that declares the variant-to-wire table.
	pub Macro: &'a str,

	/// The Rust-to-TypeScript spelling pairs.
	pub Aliases: &'a [(&'a str, &'a str)],

	/// The empty-table label (`channel`, `Sky event`).
	pub Kind: &'a str,

	/// The validator label (`Channel`, `SkyEvent`).
	pub Tag: &'a str,

	/// The `satisfies` type the mirror carries.
	pub Tail: &'a str,

	/// The JSDoc module header placed directly under the header note.
	pub Docs: &'a str,
}
