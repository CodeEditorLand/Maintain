//! # GeneratorRegistry::Derivation: one catalog derivation domain and its ledger projection
//!
//! ## Contract
//!
//! - `Struct`: one catalog derivation domain and its ledger projection.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryDerivation` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the crate root declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Derivation_Source_Directories;

pub mod Derivations;

pub mod Find_Derivation;

pub mod Generator_Ledger;

pub mod Validate;

/// One catalog derivation domain and its ledger projection.
#[derive(Clone, Copy)]
pub struct Struct {
	/// Stable domain id (`Hosted::Derivation::Domain::ID`).
	pub ID: &'static str,

	/// Domain version (`Hosted::Derivation::Domain::VERSION`).
	pub Version: &'static str,

	pub Description: &'static str,

	/// Top-level CLI verb that regenerates or checks this domain.
	pub Verb: &'static str,

	/// Ledger section that owns `Ledger.ID`.
	pub Section: Section,

	/// 1-based order in the committed `Artifacts[]` array; `None` when the row
	/// lives in `Generators[]`.
	pub Artifact_Order: Option<u8>,

	/// Ledger projection of this domain. Artifact rows author it here;
	/// `Section::Generators` rows author `Empty_Ledger` and `Derivations()`
	/// resolves the projection from the single `Generators()` row.
	pub Ledger: Ledger_Row,
}

// Canonical derivation-row Container kind (`Body = Derivation`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryDerivation",
	Struct,
	Columns = [
		"ID",
		"Version",
		"Description",
		"Verb",
		"Section",
		"Artifact_Order",
		"Ledger"
	],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one derivation row.
pub type Type = Carrier::Row<Kind>;

use crate::Ledger::Ledger_Row::Struct as Ledger_Row;
use crate::Ledger::Section::Enum as Section;
