//! # Derivation::ReactorDescriptors::Stamp: one public Reactor descriptor leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Stamp` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Fill the canonical provenance fields of one Reactor descriptor certificate.
pub fn Fn(Output: &Output, Certificate: &mut Certificate) {
	let Count = |Level: &str| {
		Output.Checks.iter().filter(|Each| Each.Level == Level).count()
	};

	let Errors = Count("error");

	let Warnings = Count("warning");

	let Rows: usize = Output.Tables.iter().map(|Each| Each.Row_Count).sum();

	Certificate.Generator = Generator.to_string();

	Certificate.Regen = Regen_Command.to_string();

	Certificate.Policy = String::from("DirectiveOnly");

	Certificate.Invariants = vec![Hosted::Certificate::Invariant {
		ID: String::from("ReactorDescriptors"),

		Ok: Errors == 0,

		Detail: format!(
			"tables={} rows={Rows} errors={Errors} warnings={Warnings} pass={}",
			Output.Tables.len(),
			Count("pass")
		),
	}];

	let mut Metadata = BBTreeMap::new();

	Metadata
		.insert(String::from("Tables"), serde_json::json!(Output.Tables.len()));

	Metadata.insert(String::from("Rows"), serde_json::json!(Rows));

	Metadata.insert(String::from("Errors"), serde_json::json!(Errors));

	Metadata.insert(String::from("Warnings"), serde_json::json!(Warnings));

	Metadata.insert(
		String::from("RowCounts"),
		serde_json::json!(
			Output
				.Tables
				.iter()
				.map(|Each| {
					serde_json::json!({
						"Rows":Each.Row_Count,
						"Table":Each.Name,
					})
				})
				.collect::<Vec<_>>()
		),
	);

	Certificate.Metadata = Metadata;
}


use super::Generator::Const as Generator;
use super::Regen_Command::Const as Regen_Command;
use super::Output::Struct as Output;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
