//! # CommandWire::Compute: join canonical descriptor rows with typed command variants
//!
//! ## Contract
//!
//! - `Fn(Root)` calls the existing `Derivation::ReactorDescriptors::Derive_All::Fn`
//!   implementation for the canonical `(channel, wire)` rows (never a second
//!   wire derivation), reads both typed command enum declarations, and joins
//!   each descriptor row with the typed variant whose doc comment documents the
//!   same wire.
//! - The join is 1:1: a descriptor row without a typed variant, a typed variant
//!   without a descriptor row, or a duplicated documented wire is a check
//!   error.
//! - Row order is the descriptor table's canonical ascending wire order; the
//!   `Wires` check re-verifies non-empty, unique, strictly ascending wires and
//!   the `Serde` check verifies unique variant names and wires (no serde rename
//!   collision).
//! - `Problems` mirrors every error check row; the domain records each as an
//!   `Error` finding.
//!
//! ## Limits
//!
//! - Pure read-only computation; no writes and no caching.
//! - The typed payload fields of a command are not inspected; only variant
//!   names, unit/field shape and the documented wire are read.

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Derivation::ReactorDescriptors;
use super::{
	Facts,
	Model::{Output, Output_Schema, Table, WireRow},
};

/// Derive both command-wire tables from the repository root.
///
/// # Errors
///
/// Returns a refusal when a canonical input cannot be read or parsed or when
/// the upstream descriptor derivation refuses.
pub fn Fn(Root: &Path) -> Result<Output, String> {
	let Descriptors = ReactorDescriptors::Derive_All::Fn(Root)?;

	if Descriptors.Tables.len() < 2 {
		return Err(format!(
			"ReactorDescriptors returned {} table(s); expected 2",
			Descriptors.Tables.len()
		));
	}

	let mut Checks: Vec<::Generator::Validate::CheckRow> = Vec::new();

	if Descriptors.Problems.is_empty() {
		Checks.push(::Generator::Validate::CheckRow {
			Check: String::from("Descriptors"),
			Detail: format!(
				"{} descriptor table(s) derive with 0 problems",
				Descriptors.Tables.len()
			),
			Level: String::from("pass"),
		});
	} else {
		Checks.push(::Generator::Validate::CheckRow {
			Check: String::from("Descriptors"),
			Detail: Descriptors.Problems.join("; "),
			Level: String::from("error"),
		});
	}

	let mut Tables: Vec<Table> = Vec::new();

	for (Index, Name) in
		["ReactorCommands", "ReactorDomainCommands"].into_iter().enumerate()
	{
		let Source_Table = &Descriptors.Tables[Index];

		let Command_Source =
			Facts::Read_Input(Root, Facts::Inputs[2 + Index * 2])?;

		let Variants = Facts::Parse_Variants(
			&Command_Source,
			[
				"CommandRuntime/Command/File.rs",
				"CommandRuntime/Command/Domain.rs",
			][Index],
		)?;

		let mut By_Wire: BBTreeMap<String, &Facts::Variant> = BBTreeMap::new();

		let mut Duplicate_Wires: Vec<String> = Vec::new();

		let mut Seen_Variant_Names: BBTreeSet<String> = BBTreeSet::new();

		let mut Duplicate_Names: Vec<String> = Vec::new();

		for Variant in &Variants {
			if By_Wire.insert(Variant.Wire.clone(), Variant).is_some() {
				Duplicate_Wires.push(format!(
					"{} documents duplicate wire `{}`",
					Variant.Name, Variant.Wire
				));
			}

			if !Seen_Variant_Names.insert(Variant.Name.clone()) {
				Duplicate_Names.push(format!(
					"enum Enum declares variant `{}` more than once",
					Variant.Name
				));
			}
		}

		let mut Rows: Vec<WireRow> = Vec::new();

		let mut Join_Problems: Vec<String> = Vec::new();

		let mut Order_Problems: Vec<String> = Vec::new();

		let mut Used: BBTreeSet<String> = BBTreeSet::new();

		let mut Seen_Wires: BBTreeSet<String> = BBTreeSet::new();

		let mut Previous: Option<String> = None;

		for Row in &Source_Table.Rows {
			let Some(Variant) = By_Wire.get(&Row.Wire) else {
				Join_Problems.push(format!(
					"descriptor row `{}` has no typed command variant \
					 documenting `{}`",
					Row.Channel, Row.Wire
				));

				continue;
			};

			if !Used.insert(Variant.Name.clone()) {
				Join_Problems.push(format!(
					"typed command variant `{}` joins more than one descriptor row",
					Variant.Name
				));
			}

			if Row.Wire.is_empty() {
				Order_Problems
					.push(format!("row `{}` has an empty wire", Row.Channel));
			}

			if !Seen_Wires.insert(Row.Wire.clone()) {
				Order_Problems.push(format!("duplicate wire `{}`", Row.Wire));
			}

			if let Some(Previous) = &Previous {
				if Previous.as_str() >= Row.Wire.as_str() {
					Order_Problems.push(format!(
						"{Previous} then {} is not strictly ascending",
						Row.Wire
					));
				}
			}

			Previous = Some(Row.Wire.clone());

			Rows.push(WireRow {
				Variant: Variant.Name.clone(),
				Channel: Row.Channel.clone(),
				Wire: Row.Wire.clone(),
				Has_Fields: Variant.Has_Fields,
			});
		}

		for Variant in &Variants {
			if !Used.contains(&Variant.Name) {
				Join_Problems.push(format!(
					"typed command variant `{}` documents wire `{}` with no \
					 descriptor row",
					Variant.Name, Variant.Wire
				));
			}
		}

		let Mutually_Unique = Duplicate_Wires.is_empty()
			&& Duplicate_Names.is_empty()
			&& Variants
				.iter()
				.all(|Each| !Each.Name.is_empty() && !Each.Wire.is_empty());

		Push_Check(
			&mut Checks,
			Name,
			"TypedVariants",
			&Join_Problems,
			format!(
				"{} descriptor row(s) join 1:1 with typed command variants",
				Rows.len()
			),
		);

		Push_Check(
			&mut Checks,
			Name,
			"Wires",
			&Order_Problems,
			format!(
				"{} wire(s) are non-empty, unique and strictly ascending",
				Rows.len()
			),
		);

		Push_Check(
			&mut Checks,
			Name,
			"Serde",
			&{
				let Eliminated: Vec<String> = if Mutually_Unique {
					Vec::new()
				} else {
					Duplicate_Wires
						.iter()
						.chain(Duplicate_Names.iter())
						.cloned()
						.collect::<Vec<String>>()
				};

				Eliminated
			},
			format!(
				"{} wire enum variant(s) have unique names and unique serde \
				 renames",
				Variants.len()
			),
		);

		Tables.push(Table {
			Name: Name.to_string(),
			Row_Count: Rows.len(),
			Rows,
		});
	}

	let Problems: Vec<String> = Checks
		.iter()
		.filter(|Each| Each.Level == "error")
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	Ok(Output { Schema: Output_Schema.to_string(), Tables, Checks, Problems })
}

/// Record one pass/error check row for a table invariant.
pub(crate) fn Push_Check(
	Checks: &mut Vec<::Generator::Validate::CheckRow>,

	Table: &str,

	Invariant: &str,

	Violations: &[String],

	Pass_Detail: String,
) {
	let Check = format!("{Table}.{Invariant}");

	if Violations.is_empty() {
		Checks.push(::Generator::Validate::CheckRow {
			Check,
			Detail: Pass_Detail,
			Level: String::from("pass"),
		});

		return;
	}

	Checks.push(::Generator::Validate::CheckRow {
		Check,
		Detail: Violations.join("; "),
		Level: String::from("error"),
	});
}
