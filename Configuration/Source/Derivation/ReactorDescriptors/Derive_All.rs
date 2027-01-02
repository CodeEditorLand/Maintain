//! # Derivation::ReactorDescriptors::Derive_All: one public Reactor descriptor leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Derive_All` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Derive both tables and their checks from the repository root.
///
/// # Errors
///
/// Returns a refusal when a canonical input cannot be read or parsed or when a
/// row references a channel absent from the Common table.
pub fn Fn(Root: &Path) -> Result<Output, String> {
	let Channel_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[0])?;

	let Priority_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[1])?;

	let File_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[3])?;

	let Domain_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[4])?;

	let Canonical_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[5])?;

	let Projection_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[6])?;

	let Dts_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[7])?;

	let API_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[8])?;

	let Effect_Source = crate::CommandWire::Facts::Read_Input(Root, Inputs[9])?;

	let Reverse_Source =
		crate::CommandWire::Facts::Read_Input(Root, Inputs[10])?;

	let Channels: Vec<Channel_Entry> = Parse_Channels(&Channel_Source)?;

	let mut Channel_Wires: BBTreeMap<String, String> = BBTreeMap::new();

	for Each in &Channels {
		if Channel_Wires
			.insert(Each.Variant.clone(), Each.Wire.clone())
			.is_some()
		{
			return Err(format!(
				"Common channel table declares `{}` more than once",
				Each.Variant
			));
		}
	}

	let (Lanes, Default_Lane) = Parse_Priority(&Priority_Source)?;

	let File_Rows =
		Parse_Source_Rows(&File_Source, "CommandDescriptor/FileRows.rs")?;

	let Domain_Rows =
		Parse_Source_Rows(&Domain_Source, "CommandDescriptor/DomainRows.rs")?;

	let Facts = Table_Facts {
		Channel_Wires: &Channel_Wires,

		Lanes: &Lanes,

		Default_Lane: &Default_Lane,

	};

	let (File_Table, File_Checks) =
		Derive_Table("ReactorCommands", Table_Kind::File, &File_Rows, &Facts)?;

	let (Domain_Table, Domain_Checks) = Derive_Table(
		"ReactorDomainCommands",
		Table_Kind::Domain,
		&Domain_Rows,
		&Facts,
	)?;

	let mut Checks: Vec<::Generator::Validate::CheckRow> =
		File_Checks.into_iter().chain(Domain_Checks).collect();

	let Descriptor_Findings = Common::IPC::Descriptor::Validate::Fn();

	crate::CommandWire::Compute::Push_Check(
		&mut Checks,
		"IPC::Descriptor",
		"Validate",
		&Descriptor_Findings,
		format!(
			"{} canonical IPC descriptor row(s) validate",
			Common::IPC::Descriptor::Table::Rows().len()
		),
	);

	let Projection_Violations = Projection_Problems(
		&Canonical_Source,
		&Projection_Source,
		&Dts_Source,
		&API_Source,
		&Effect_Source,
		&Reverse_Source,
	);

	crate::CommandWire::Compute::Push_Check(
		&mut Checks,
		"ReactorSchema",
		"CanonicalProjection",
		&Projection_Violations,
		String::from(
			"routing schema sources project canonical SurfaceDescriptor rows through the single From_SurfaceDescriptor owner",
		),
	);

	let Problems: Vec<String> = Checks
		.iter()
		.filter(|Each| Each.Level == "error")
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	Ok(Output { Tables: vec![File_Table, Domain_Table], Checks, Problems })
}


use super::Projection_Problems::Fn as Projection_Problems;
use super::Parse_Channels::Fn as Parse_Channels;
use super::Parse_Priority::Fn as Parse_Priority;
use super::Parse_Source_Rows::Fn as Parse_Source_Rows;
use super::Derive_Table::Fn as Derive_Table;
use super::Inputs::Const as Inputs;
use super::Output::Struct as Output;
use super::Channel_Entry::Struct as Channel_Entry;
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
