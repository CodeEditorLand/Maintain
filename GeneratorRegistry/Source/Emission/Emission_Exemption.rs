//! # GeneratorRegistry::Emission::Emission_Exemption: one generation-emission exemption row
//!
//! ## Contract
//!
//! - `Struct`: one generation-emission exemption row.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryEmissionExemption` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the barrel `Emission` declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Validate;

/// One typed exemption of a non-source emission pattern occurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Registered generator, artifact or renderer source path.
	pub Source: &'static str,

	/// The emission pattern the exemption covers.
	pub Pattern: Emission_Pattern,

	/// Why the occurrence is legitimate.
	pub Kind: Emission_Kind,

	/// Human-readable reason tied to the occurrence kind.
	pub Reason: &'static str,

	/// Owning owner name.
	pub Owner: &'static str,

	/// Sharing task that owns the exemption until it is removed.
	pub Task: &'static str,
}

// Canonical emission-exemption Container kind (`Body = Emission_Exemption`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryEmissionExemption",
	Struct,
	Columns = ["Source", "Pattern", "Kind", "Reason", "Owner", "Task"],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one typed emission exemption.
pub type Type = Carrier::Row<Kind>;

use super::Emission_Kind::Enum as Emission_Kind;
use super::Emission_Pattern::Enum as Emission_Pattern;
