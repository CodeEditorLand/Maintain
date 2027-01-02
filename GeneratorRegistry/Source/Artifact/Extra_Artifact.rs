//! # GeneratorRegistry::Artifact::Extra_Artifact: one extra generated artifact row
//!
//! ## Contract
//!
//! - `Struct`: one extra generated artifact row.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryExtraArtifact` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the barrel `Artifact` declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Validate;

/// One declared artifact family that is not a catalog derivation.
#[derive(Clone, Copy)]
pub struct Struct {
	pub Order: u8,

	pub Ledger: Ledger_Row,
}

// Canonical extra-artifact-row Container kind (`Body = Extra_Artifact`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryExtraArtifact",
	Struct,
	Columns = ["Order", "Ledger"],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one extra artifact row.
pub type Type = Carrier::Row<Kind>;

use crate::Ledger::Ledger_Row::Struct as Ledger_Row;
