//! # Registry::Codegen::Verb: one codegen verb descriptor row
//!
//! ## Contract
//!
//! - `Struct`: enum variant, clap help, build-operation order or explicit
//!   non-operation classification, clap enum order and dispatch pointer.
//!
//! ## Limits
//!
//! - Metadata only; the dispatch pointer runs the generator entry point.

/// One `Codegen` verb: enum variant, clap help, build order and dispatch.
#[derive(Clone, Copy)]
pub struct Struct {
	pub Enum: crate::Registry::Codegen::Table::VerbTable::Enum,

	pub Name: &'static str,

	pub Description: &'static str,

	/// 1-based position in `Registry::Codegen::Table::VerbTable::Operations::Const`; `None`
	/// for a classified non-operation.
	pub Operation_Order: Option<u8>,

	/// Why this verb is deliberately not a build operation; empty when it is
	/// one.
	pub Non_Operation: &'static str,

	/// 1-based position in `Registry::Codegen::Table::VerbTable::Enum` (clap help order).
	pub Enum_Order: u8,

	/// Dispatch target called by `Codegen::Engine::Run::Fn`.
	pub Run: fn(
		&std::path::Path,

		bool,
	)
		-> ::Generator::Runtime::Error::Result::ErrorResultType<bool>,
}
