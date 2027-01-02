//! # ValidateModel::Parse::TypeScript::Environment::Extract_Import_Meta_Environment: leaf

/// Find every `import.meta.env` access in parsed TypeScript/JavaScript.
pub fn Fn(
	Source: &str,

	File_Path: &str,
) -> Result<Vec<Environment_Access>, String> {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Source, File_Path);

	if !Parsed.diagnostics.is_empty() {
		let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

		return Err(format!("{File_Path}: {}", Messages.join("; ")));
	}

	let mut Visitor = Environment_Visitor {
		Bases: Vec::new(),

		Dots: Vec::new(),

		Brackets: Vec::new(),
	};

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Visitor);

	let mut Accesses: Vec<Environment_Access> = Vec::new();

	for Start in Visitor.Bases {
		if let Some((_, Key)) =
			Visitor.Dots.iter().find(|(Each, _)| *Each == Start)
		{
			Accesses.push(Environment_Access {
				Kind: Environment_Kind::Dot,
				Key: Some(Key.clone()),
				Index: Start,
			});

			continue;
		}

		if let Some((_, Key)) =
			Visitor.Brackets.iter().find(|(Each, _)| *Each == Start)
		{
			match Key {
				Some(Key) => {
					Accesses.push(Environment_Access {
						Kind: Environment_Kind::Bracket,
						Key: Some(Key.clone()),
						Index: Start,
					})
				},

				None => {
					Accesses.push(Environment_Access {
						Kind: Environment_Kind::Dynamic,
						Key: None,
						Index: Start,
					})
				},
			}

			continue;
		}

		Accesses.push(Environment_Access {
			Kind: Environment_Kind::Bare,
			Key: None,
			Index: Start,
		});
	}

	Accesses.sort_by_key(|Each| Each.Index);

	Ok(Accesses)
}

use crate::Parse::TypeScript::Environment::Environment_Kind::Enum as Environment_Kind;
use crate::Parse::TypeScript::Environment::Environment_Access::Struct as Environment_Access;
use crate::Parse::TypeScript::Environment::Environment_Visitor::Struct as Environment_Visitor;
