//! # Codegen::Generator::Services::Registry::RenderRust: render the Common Rust registry
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Row]) -> String`: render one deterministic Rust module with the
//!   `ServiceIdentifier` enum, its `Key`/`ServiceID`/`FromKey` lookups, the
//!   `Registry` table and `Lookup`.
//! - Deterministic: the same rows yield identical text; no timestamps.
//! - Emits no file-level `use` block: the module needs no imports.
//!
//! ## Limits
//!
//! - Does not write the module; `Run::Fn` owns the write through
//!   `Codegen::Engine::Emit::Write`, which stamps the provenance banner.

/// Render the typed service registry as Rust.
pub fn Fn(Rows:&[Row]) -> String {
	let mut Out = String::new();

	Out.push_str(
		r#"//! # ServiceRegistry: generated typed service identifiers and lookup table for the workbench service bag
//!
//! Projected from `Maintain::Codegen::Generator::Services::Record::Manifest` by `Maintain Codegen Services`;
//! consume through `Common::Generated::ServiceRegistry`. Do not edit by hand.
//
/// One row of the typed service registry: the `__CEL_SERVICES__` bag key and its Rest fact identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
	/// The exact `__CEL_SERVICES__` bag key.
	pub Key:&'static str,

	/// The generated Rust identifier for the key.
	pub Identifier:ServiceIdentifier,

	/// The Rest `services` fact ID behind the key, or an empty string for an authored key.
	pub ServiceID:&'static str,

	/// The upstream service symbol, or an empty string for an authored key.
	pub Symbol:&'static str,

	/// The tree-relative module declaring the service, or an empty string for an authored key.
	pub Module:&'static str,
}
//
/// Generated service identifiers: one variant per `__CEL_SERVICES__` bag key, in manifest order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ServiceIdentifier {
"#,
	);

	for Row in Rows {
		Out.push_str(&format!(
			"\t/// `{}` from the services manifest.\n\t{},\n",
			Row.Key, Row.Identifier
		));
	}

	Out.push_str(
		r#"}
//
impl ServiceIdentifier {
	/// Every generated identifier, in manifest order.
	pub const All:&[ServiceIdentifier] = &[
"#,
	);

	for Row in Rows {
		Out.push_str(&format!("\t\tServiceIdentifier::{},\n", Row.Identifier));
	}

	Out.push_str(
		r#"	];
//
	/// The exact `__CEL_SERVICES__` bag key for this identifier.
	pub const fn Key(self) -> &'static str {
		match self {
"#,
	);

	for Row in Rows {
		Out.push_str(&format!(
			"\t\t\tServiceIdentifier::{} => {:?},\n",
			Row.Identifier, Row.Key
		));
	}

	Out.push_str(
		r#"		}
	}
//
	/// The Rest `services` fact ID behind this identifier, or an empty string for an authored key.
	pub const fn ServiceID(self) -> &'static str {
		match self {
"#,
	);

	for Row in Rows {
		Out.push_str(&format!(
			"\t\t\tServiceIdentifier::{} => {:?},\n",
			Row.Identifier, Row.ServiceID
		));
	}

	Out.push_str(
		r#"		}
	}
//
	/// Resolve a `__CEL_SERVICES__` bag key to its typed identifier; `None` for an unknown key.
	pub fn FromKey(Key:&str) -> Option<ServiceIdentifier> {
		match Key {
"#,
	);

	for Row in Rows {
		Out.push_str(&format!(
			"\t\t\t{:?} => Some(ServiceIdentifier::{}),\n",
			Row.Key, Row.Identifier
		));
	}

	Out.push_str(
		r#"			_ => None,
		}
	}
}
//
/// Every generated service row, in manifest order.
pub const Registry:&[Entry] = &[
"#,
	);

	for Row in Rows {
		Out.push_str(&format!(
			"\tEntry {{ Key:{:?}, Identifier:ServiceIdentifier::{}, ServiceID:{:?}, Symbol:{:?}, Module:{:?} }},\n",
			Row.Key, Row.Identifier, Row.ServiceID, Row.Symbol, Row.Module
		));
	}

	Out.push_str(
		r#"];
//
/// Look up one service row by its exact `__CEL_SERVICES__` bag key; `None` for an unknown key.
pub fn Lookup(Key:&str) -> Option<&'static Entry> {
	Registry.iter().find(|Each| Each.Key == Key)
}
"#,
	);

	Out
}

use super::Row::Struct as Row;
