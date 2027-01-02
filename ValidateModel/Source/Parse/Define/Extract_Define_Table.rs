//! # ValidateModel::Parse::Define::Extract_Define_Table: leaf

/// Parse the `DefineTable` entries out of Wind's generated `Defines.ts`.
pub fn Fn(Source: &str) -> Result<Vec<Define_Row>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Source,
		"Defines.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"Defines.ts: {}",
			Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).join("; ")
		));
	}

	let mut Visitor = Define_Table_Visitor { Rows: Vec::new(), Found: false };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	match Visitor.Found {
		true => Ok(Visitor.Rows),

		false => Err(String::from("Defines.ts: DefineTable array not found")),
	}
}

use crate::Parse::Define::Define_Row::Struct as Define_Row;
use crate::Parse::Define::Define_Table_Visitor::Struct as Define_Table_Visitor;
