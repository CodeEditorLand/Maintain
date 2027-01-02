//! # ValidateModel::Parse::TypeScript::Runtime::Extract_Land_Tiers_Reads: leaf

/// Find every dotted `__LandTiers` member read in parsed TypeScript/JavaScript.
pub fn Fn(
	Source: &str,

	File_Path: &str,
) -> Result<Vec<usize>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, File_Path);

	if !Parsed.diagnostics.is_empty() {
		let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!("{File_Path}: {}", Messages.join("; ")));
	}

	let mut Visitor = Land_Tiers_Visitor { Offsets: Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Offsets)
}

use crate::Parse::TypeScript::Runtime::Land_Tiers_Visitor::Struct as Land_Tiers_Visitor;
