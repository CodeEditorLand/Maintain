//! # Derive::Run::Entry::Imported: The class imports of one module, resolved against its own directory.
//!
//! ## Contract
//!
//! - `Fn`: The class imports of one module, resolved against its own directory.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Entry`; the parent module owns the shared
//!   contract.

/// The class imports of one module, resolved against its own directory.
///
/// A relative specifier is the only one this resolves: a package import names
/// something outside the pinned tree, and inventing a resolution for it would
/// be a guess. A name that resolves to an interface, a constant or a function
/// is skipped - only a class can be projected.
pub fn Fn(
	LandRoot:&Path,

	Source:&Path,

	Text:&str,
) -> ::Generator::Runtime::Error::Result::Type<Vec<String>> {
	let Identity = Record(LandRoot, Source);

	let Dir = Source.parent().unwrap_or(LandRoot);

	let mut Out:Vec<String> = Vec::new();

	for Each in
		crate::Editor::Extract::Import::Read::Fn(Text, &Identity)
			.map_err(|Errors| {
				::Generator::Runtime::Error::Enum::Refused(format!(
					"Derive: {Identity} did not parse:\n{}",
					Errors.join("\n")
				))
			})? {
		match Each.From.starts_with('.') {
			true => {},

			false => continue,
		}

		let Base = Dir.join(&Each.From);

		let Candidate = [Base.with_extension("ts"), Base.join("index.ts")]
			.into_iter()
			.find(|Each| Each.exists());

		let File = M!(Take_Some_Or(Candidate, File, continue));

		let Declared = std::fs::read_to_string(&File).map_err(|Error| {
			::Generator::Runtime::Error::Enum::Refused(format!(
				"Derive: cannot read `{}`: {Error}",
				File.display()
			))
		})?;

		let Relative = Record(LandRoot, &File);

		match crate::Editor::Extract::Import::Has::Fn(
			&Declared, &Relative, &Each.Name,
		)
		.map_err(|Errors| {
			::Generator::Runtime::Error::Enum::Refused(format!(
				"Derive: {Relative} did not parse:\n{}",
				Errors.join("\n")
			))
		})? {
			true => Out.push(format!("{Relative}:{}", Each.Name)),

			false => {},
		}
	}

	Ok(Out)
}

use std::path::{Path, PathBuf};
use crate::Editor::Extract;
use crate::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Editor::Project::Contract::Span::Struct as Span;
use crate::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Editor::Project::Model::Type::Struct as Type;
use crate::Run::Entry::Record::Fn as Record;
