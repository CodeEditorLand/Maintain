//! # GeneratorRegistry::CLI::CLI_Verb: one CLI verb row
//!
//! ## Contract
//!
//! - `Struct`: one CLI verb row.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryCLIVerb` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the barrel `CLI` declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Validate;

/// One registry-backed CLI verb.
#[derive(Clone, Copy)]
pub struct Struct {
	pub Name: &'static str,

	pub Description: &'static str,

	pub Kind: CLI_Kind,
}

// Canonical CLI-verb-row Container kind (`Body = CLI_Verb`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryCLIVerb",
	Struct,
	Columns = ["Name", "Description", "Kind"],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one registry CLI verb.
pub type Type = Carrier::Row<Kind>;

use super::CLI_Kind::Enum as CLI_Kind;
