//! # GeneratorRegistry::Ledger::Ledger_Finding: one ledger finding row in the generator registry
//!
//! ## Contract
//!
//! - `Struct`: one ledger finding row in the generator registry.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryFinding` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the barrel `Ledger` declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Validate;

/// One report-mode overlap finding row of the generation ledger.
#[derive(Clone, Copy)]
pub struct Struct {
	/// Stable finding id.
	pub ID: &'static str,

	/// The finding detail.
	pub Detail: &'static str,

	/// Finding mode; only `Report` is accepted.
	pub Mode: &'static str,

	/// The generator ids that write the overlapping trees.
	pub Writers: &'static [&'static str],
}

// Canonical ledger-finding-row Container kind (`Body = Ledger_Finding`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryFinding",
	Struct,
	Columns = ["ID", "Detail", "Mode", "Writers"],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one ledger finding row.
pub type Type = Carrier::Row<Kind>;
