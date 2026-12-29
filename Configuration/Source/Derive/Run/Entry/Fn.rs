//! # Derive::Run::Entry::Fn: Project one module and write its plan file.
//!
//! ## Contract
//!
//! - `Fn`: Project one module and write its plan file.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Entry`; the parent module owns the shared
//!   contract.

/// Project one module and write its plan file.
///
/// # Errors
///
/// Returns `Enum::Refused` when the source or a dependency cannot be read or
/// parse, when a dependency argument is not `path:Type`, when the projection
/// cannot be serialised or encoded, or when the output directory or plan file
/// cannot be created or written.
pub fn Fn(
	LandRoot:&Path,

	Source:&str,

	Out:&str,

	Revision:Option<&str>,

	Type:&str,

	Dependency:&[String],

	DryRun:bool,
) -> ::Generator::Runtime::Error::Result::Type<()> {
	let SourcePath = Resolve(LandRoot, Source);

	let OutPath = Resolve(LandRoot, Out);

	let Text = std::fs::read_to_string(&SourcePath).map_err(|Error| {
		::Generator::Runtime::Error::Enum::Refused(format!(
			"Derive: cannot read `{}`: {Error}",
			SourcePath.display()
		))
	})?;

	let Identity = Record(LandRoot, &SourcePath);

	// A selected type names types from the modules it imports. Those imports
	// are the projection's dependencies, so the graph is read from the source
	// rather than restated on the command line.
	let Auto = Imported(LandRoot, &SourcePath, &Text)?;

	// A selected type may name a type from another module - `Range` names
	// `Position` - and a consumer cannot emit a struct whose field type it has
	// never seen. Dependencies are projected first, because the primary's own
	// extraction needs their field lists to type a construction across the
	// module boundary.
	let mut Known:Vec<Type> = Vec::new();

	let mut Provenance:Vec<SourceIdentity> = Vec::new();

	let mut Note:Vec<String> = Vec::new();

	let mut Symbol = 0usize;

	let mut Supported = 0usize;

	let mut Unsupported = 0usize;

	let mut Combined:Vec<String> = Dependency.to_vec();

	for Each in Auto {
		if !Combined.contains(&Each) {
			Combined.push(Each);
		}
	}

	for Each in &Combined {
		let (Written, Type) = Split(Each)?;

		let Path = Resolve(LandRoot, &Written);

		let Text = std::fs::read_to_string(&Path).map_err(|Error| {
			::Generator::Runtime::Error::Enum::Refused(format!(
				"Derive: cannot read `{}`: {Error}",
				Path.display()
			))
		})?;

		let Identity = Record(LandRoot, &Path);

		let Dep = ::Derive::Editor::Extract::Projection::Fn::Fn(
			&::Derive::Editor::Extract::Contract::Request::Struct {
				Known:&Known,

				Path:&Identity,

				Revision:Revision.unwrap_or("unknown"),

				Text:&Text,

				// A dependency is extracted with everything already carried, so
				// a type it names from a module the primary also imports
				// resolves. Without this, `Range` keeps its own `IPosition`
				// parameters and the merged plan refuses them.
				Type:&Type,
			},
		)
		.map_err(|Errors| {
			::Generator::Runtime::Error::Enum::Refused(format!(
				"Derive: {Identity} did not parse:\n{}",
				Errors.join("\n")
			))
		})?;

		Known.extend(Dep.Module.Type);

		Provenance.push(Dep.Source);

		Symbol += Dep.Diagnostic.Symbol;

		Supported += Dep.Diagnostic.Supported;

		Unsupported += Dep.Diagnostic.Unsupported;

		for Each in Dep.Diagnostic.Note {
			Note.push(format!("{Type}: {Each}"));
		}
	}

	let mut Projection = ::Derive::Editor::Extract::Projection::Fn::Fn(
		&::Derive::Editor::Extract::Contract::Request::Struct {
			Known:&Known,

			Path:&Identity,

			Revision:Revision.unwrap_or("unknown"),

			Text:&Text,

			Type,
		},
	)
	.map_err(|Errors| {
		::Generator::Runtime::Error::Enum::Refused(format!(
			"Derive: {Identity} did not parse:\n{}",
			Errors.join("\n")
		))
	})?;

	Projection.Source.Dependency = Provenance;

	// Only the types this type names are carried, transitively. A dependency
	// the primary never mentions is redundant knowledge, and a redundant type
	// that cannot be lowered fails the consumer's build for a reason that has
	// nothing to do with what was asked for - which is exactly what a module's
	// unrelated imports produce.
	let Needed = Closure(&Projection.Module.Type, &Known);

	Projection.Module.Type.extend(Needed);

	// Three digests per type, so a consumer can tell which kind of change
	// invalidated it. The source digest moves for any edit at all; the
	// behavioural one only when the lowered body changes; the contract one only
	// when the declared surface does.
	let Source = Digest(Text.as_bytes());

	let Fingerprints:Vec<Fingerprint> = Projection
		.Module
		.Type
		.iter()
		.map(|Each| {
			Fingerprint {
				Behaviour:Behaviour(std::slice::from_ref(Each)),

				Contract:Contract(std::slice::from_ref(Each)),

				Documentation:Digest(Comments(&Text).as_bytes()),

				Source,
			}
		})
		.collect();

	for (Each, One) in Projection.Module.Type.iter_mut().zip(Fingerprints) {
		Each.Fingerprint = One;
	}

	Projection.Diagnostic.Symbol += Symbol;

	Projection.Diagnostic.Supported += Supported;

	Projection.Diagnostic.Unsupported += Unsupported;

	Projection.Diagnostic.Note.extend(Note);

	println!(
		"{Type} \\ {Identity} \\ {} symbol \\ {} realised \\ {} refused \\ {} bytes",
		Projection.Diagnostic.Symbol,
		Projection.Diagnostic.Supported,
		Projection.Diagnostic.Unsupported,
		Projection.Source.Bytes,
	);

	for Each in &Projection.Module.Type {
		println!(
			"  fingerprint \\ {} \\ source {:016x} \\ behaviour {:016x} \\ \
			 contract {:016x} \\ documentation {:016x}",
			Each.Name,
			Each.Fingerprint.Source,
			Each.Fingerprint.Behaviour,
			Each.Fingerprint.Contract,
			Each.Fingerprint.Documentation,
		);
	}

	for Each in &Projection.Diagnostic.Note {
		println!("  \\ {Each}");
	}

	// Tab-indented, matching the JSON this tree already writes: Mountain's
	// `build.rs` uses the same formatter for `tauri.conf.json`, so a plan file
	// and a build file read alike.
	let mut Text = Tabular::Record::JSON::Encode::Tabbed::Fn(&Projection)
		.map_err(|Error| {
			::Generator::Runtime::Error::Enum::Refused(format!(
				"Derive: cannot serialise the projection: {Error}"
			))
		})?;

	// `.editorconfig` requires a final newline and serde writes none, so the
	// plan file states the requirement instead of inheriting whatever the
	// last writer happened to leave.
	let Text = Hosted::Line::End::Fn(&Text);

	match DryRun {
		true => {
			println!("{Text}");

			Ok(())
		},

		false => {
			match OutPath.parent() {
				Some(Parent) => {
					std::fs::create_dir_all(Parent).map_err(|Error| {
						::Generator::Runtime::Error::Enum::Refused(format!(
							"Derive: cannot create `{}`: {Error}",
							Parent.display()
						))
					})?;
				},

				None => {},
			}

			Eliminate::Stage::Emit::Write(&OutPath, &Text, "Maintain Derive")
				.map(|_| ())
				.map_err(|Error| {
					::Generator::Runtime::Error::Enum::Refused(format!(
						"Derive: cannot write `{}`: {Error}",
						OutPath.display()
					))
				})?;

			println!("wrote {}", OutPath.display());

			Ok(())
		},
	}
}

use std::path::{Path, PathBuf};
use ::Derive::Editor::Extract;
use ::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use ::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use ::Derive::Editor::Project::Contract::Span::Struct as Span;
use ::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use ::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use ::Derive::Editor::Project::Model::Type::Struct as Type;
use crate::Derive::Run::Analyse::Closure::Fn as Closure;
use crate::Derive::Run::Entry::Imported::Fn as Imported;
use crate::Derive::Run::Entry::Record::Fn as Record;
use crate::Derive::Run::Entry::Resolve::Fn as Resolve;
use crate::Derive::Run::Entry::Split::Fn as Split;
use crate::Derive::Run::Fingerprint::Behaviour::Fn as Behaviour;
use crate::Derive::Run::Fingerprint::Comments::Fn as Comments;
use crate::Derive::Run::Fingerprint::Contract::Fn as Contract;
use crate::Derive::Run::Fingerprint::Digest::Fn as Digest;
