//! # ValidateModel::Parse::TypeScript::Runtime::Extract_Runtime_Ts_Hits: leaf

/// Find runtime TypeScript parse/transpile API usage in parsed source.
pub fn Fn(
	Source: &str,

	File_Path: &str,
) -> Result<Vec<Runtime_Ts_Hit>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, File_Path);

	if !Parsed.diagnostics.is_empty() {
		let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!("{File_Path}: {}", Messages.join("; ")));
	}

	let mut Visitor = Runtime_Ts_Visitor { Hits: Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	Ok(Visitor.Hits)
}

use crate::Parse::TypeScript::Runtime::Runtime_Ts_Hit::Struct as Runtime_Ts_Hit;
use crate::Parse::TypeScript::Runtime::Runtime_Ts_Visitor::Struct as Runtime_Ts_Visitor;
