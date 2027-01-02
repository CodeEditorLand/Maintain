//! # GeneratorRegistry::Ledger::Ledger_Row: one generated-ledger row in the generator registry
//!
//! ## Contract
//!
//! - `Struct`: one generated-ledger row in the generator registry.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryLedgerRow` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the barrel `Ledger` declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Empty;

pub mod Validate;

/// Generation-ledger projection of one catalog derivation (`Artifacts[]` row),
/// or the projection of the single `Generators[]` row for a
/// `Section::Generators` derivation.
#[derive(Clone, Copy)]
pub struct Struct {
	pub ID: &'static str,

	pub Domain: &'static str,

	pub Producer: &'static str,

	pub Source: &'static str,

	pub Version: &'static str,

	pub Schema: &'static str,

	pub Certificate: &'static str,

	pub Certificate_Policy: &'static str,

	pub Inputs: &'static [&'static str],

	pub Outputs: &'static [&'static str],

	pub Regen: &'static str,

	pub Policy: &'static str,

	pub Gate: &'static str,

	/// Every renderer or helper source file this row owns.
	pub Renderers: &'static [&'static str],

	/// Canonical emission mechanism of this row.
	pub Mechanism: Mechanism,

	/// Emitted source language of this row.
	pub Language: Language,
}

// Canonical ledger-row Container kind (`Body = Ledger_Row`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryLedgerRow",
	Struct,
	Columns = [
		"ID",
		"Domain",
		"Producer",
		"Source",
		"Version",
		"Schema",
		"Certificate",
		"Certificate_Policy",
		"Inputs",
		"Outputs",
		"Regen",
		"Policy",
		"Gate",
		"Renderers",
		"Mechanism",
		"Language"
	],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one ledger row.
pub type Type = Carrier::Row<Kind>;

use crate::Generator::Language::Enum as Language;
use crate::Generator::Mechanism::Enum as Mechanism;
