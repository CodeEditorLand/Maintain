//! # ValidateModel::Parse::TypeScript::Environment::Extract_Process_Environment: leaf

/// Find every `process.env` access in parsed TypeScript/JavaScript.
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

	let mut Visitor = Process_Environment_Visitor { Offsets: Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Offsets)
}

use crate::Parse::TypeScript::Environment::Process_Environment_Visitor::Struct as Process_Environment_Visitor;
