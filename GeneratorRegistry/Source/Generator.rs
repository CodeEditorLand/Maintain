//! # GeneratorRegistry::Generator: one generator row in the committed generation ledger
//!
//! ## Contract
//!
//! - `Struct`: one generator row in the committed generation ledger.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryGenerator` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the crate root declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Find_Generator_By_Verb;

pub mod Generator_Source_Directories;

pub mod Generators;

pub mod Language;

pub mod Mechanism;

/// computed one-source renderer lists for rows without renderer extras
pub(crate) mod Source_Renderers;

pub mod Validate;

/// One generator row in the generation ledger (`Generators[]`).
#[derive(Clone, Copy)]
pub struct Struct {
	pub ID: &'static str,

	pub Owner: &'static str,

	pub Producer: &'static str,

	pub Source: &'static str,

	pub Version: &'static str,

	pub Schema: &'static str,

	pub Certificate: &'static str,

	pub Certificate_Policy: &'static str,

	pub Regen: &'static str,

	pub Policy: &'static str,

	pub Status: &'static str,

	pub Inputs: &'static [&'static str],

	pub Outputs: &'static [&'static str],

	pub Renderer: &'static str,

	pub Gate: &'static str,

	/// Codegen verb spelling when this generator is a `Codegen` operation;
	/// empty otherwise. This is the single authored verb/ledger link:
	/// `Maintain::Registry::Codegen::Ledger_ID::Fn` derives the
	/// `Codegen::Verb::Struct` ledger id from it.
	pub Verb: &'static str,

	/// Every renderer or helper source file this generator owns.
	pub Renderers: &'static [&'static str],

	/// Canonical emission mechanism of this generator.
	pub Mechanism: Mechanism::Enum,

	/// Emitted source language of this generator.
	pub Language: Language::Enum,
}

// Canonical generator-row Container kind (`Body = Generator`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryGenerator",
	Struct,
	Columns = [
		"ID",
		"Owner",
		"Producer",
		"Source",
		"Version",
		"Schema",
		"Certificate",
		"Certificate_Policy",
		"Regen",
		"Policy",
		"Status",
		"Inputs",
		"Outputs",
		"Renderer",
		"Gate",
		"Verb",
		"Renderers",
		"Mechanism",
		"Language"
	],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one generator row.
pub type Type = Carrier::Row<Kind>;
