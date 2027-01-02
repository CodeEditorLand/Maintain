//! # Derivation::ReactorDescriptors::Derive_Table: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Derive_Table` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Derive one table's typed rows and its invariant checks.
pub(super) fn Fn(
	Name: &str,

	Kind: Table_Kind,

	Sources: &[Source_Row],

	Facts: &Table_Facts<'_>,
) -> Result<(Table, Vec<::Generator::Validate::CheckRow>), String> {
	let mut Rows: Vec<Row> = Vec::new();

	let Feature_Gate = match Kind {
		Table_Kind::File => "ReactorCommands",

		Table_Kind::Domain => "ReactorDomainCommands",
	};

	for Source in Sources {
		let Some(Wire) = Facts.Channel_Wires.get(&Source.Channel).cloned() else {
			return Err(format!(
				"ReactorDescriptors: {Name}: row references unknown channel `{}`",
				Source.Channel
			));
		};

		let Lane = Facts
			.Lanes
			.get(&Source.Channel)
			.cloned()
			.unwrap_or_else(|| Facts.Default_Lane.to_string());

		Rows.push(Row {
			Wire,

			Channel: Source.Channel.clone(),

			Lane,

			Capability: Source.Capability.clone(),

			Target: Source.Target.clone(),

			Result: String::from("JSON"),

			Result_Layout: Source.Result_Layout.clone(),

			Cancel: String::from("None"),

			Feature_Gate: Feature_Gate.to_string(),

			Fallback: String::from("Legacy"),

			Context: Source.Context.clone().unwrap_or_default(),

			Contract: Source.Contract.clone().unwrap_or_default(),

			Args: Source
				.Args
				.iter()
				.map(|Each| Argument {
					Name: Each.Name.clone(),

					Source: Each.Source.clone(),

					Kind: Each.Kind.clone(),

					Required: Each.Required,
				})
				.collect(),
		});
	}

	Ok((Table { Name: Name.to_string(), Row_Count: Rows.len(), Rows }, Vec::new()))
}


use super::Argument::Struct as Argument;
use super::Row::Struct as Row;
use super::Table::Struct as Table;
use super::Source_Row::Struct as Source_Row;
use super::Table_Facts::Struct as Table_Facts;
use super::Table_Kind::Enum as Table_Kind;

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
