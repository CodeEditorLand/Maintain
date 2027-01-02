//! # GeneratorRegistry::Emission::Emission_Baseline: one generation-emission baseline row
//!
//! ## Contract
//!
//! - `Struct`: one generation-emission baseline row.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryEmissionBaseline` Container kind and row type.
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

/// One committed per-source/per-pattern manual-emission baseline count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Registered generator, artifact or renderer source path.
	pub Source: &'static str,

	/// Pattern whose manual-emission sites are baselined.
	pub Pattern: Emission_Pattern,

	/// Exact current count of flagged sites for this source and pattern.
	pub Count: usize,
}

// Canonical emission-baseline Container kind (`Body = Emission_Baseline`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryEmissionBaseline",
	Struct,
	Columns = ["Source", "Pattern", "Count"],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one emission baseline row.
pub type Type = Carrier::Row<Kind>;

use super::Emission_Pattern::Enum as Emission_Pattern;
