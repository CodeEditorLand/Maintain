//! # Codegen::Sync::Mirror: one Rust macro table rendered as a TypeScript mirror
//!
//! ## Contract
//!
//! - Owns `Request`: the strings one table mirror needs: `Source` (the Rust
//!   file), `Destination` (the TypeScript mirror), `Macro` (the declaring
//!   macro), `Aliases` (the Rust-to-TypeScript spelling pairs), `Kind` (the
//!   empty-table label), `Tag` (the validator label) and `Tail` (the
//!   `satisfies` type).
//! - Declares the leaves: `Rows` (read one macro table), `Fn` (render one macro
//!   table as a mirror through TSrc `Codegen::Table::Render`) and `Name` (one
//!   variant's TS spelling).
//! - `MUST` sort the pairs by wire name, then variant, so the mirror is
//!   independent of declaration order (mechanism: `Fn::Fn`).
//! - `MUST` read the table through the syntax-aware extractor, never a regex
//!   over the file text (mechanism: the one `Derive::Channel::Extract::Fn` call
//!   in `Rows::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Handles only a `Variant => "wire",` macro table; a mirror of another shape
//!   has its own module.
//! - Does not verify the Common `*TablesAgree` test's alias list; the test
//!   remains the cross-check.
//!
//! Because: `Channel.ts` and `SkyEvent.ts` are the same projection over two
//! tables, so the extract-render-validate path lives once.
//!
//! Schema index: `Mirror` declares its child modules and owns `Request`.

pub mod Fn;

pub mod Name;

pub mod Rows;

/// What one table mirror needs to render.
pub struct Request<'a> {
	/// The Rust file that declares the table.
	pub Source:&'a str,

	/// The TypeScript file the mirror is written to.
	pub Destination:&'a str,

	/// The macro that declares the variant-to-wire table.
	pub Macro:&'a str,

	/// The Rust-to-TypeScript spelling pairs.
	pub Aliases:&'a [(&'a str, &'a str)],

	/// The empty-table label (`channel`, `Sky event`).
	pub Kind:&'a str,

	/// The validator label (`Channel`, `SkyEvent`).
	pub Tag:&'a str,

	/// The `satisfies` type the mirror carries.
	pub Tail:&'a str,
}
