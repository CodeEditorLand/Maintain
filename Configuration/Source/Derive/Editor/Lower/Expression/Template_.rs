//! # Derive::Editor::Lower::Expression::Template_: Lower one template literal into a chain of concatenations.
//!
//! ## Contract
//!
//! - `Fn`: Lower one template literal into a chain of concatenations.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns the shared contract.

/// Lower one template literal into a chain of concatenations.
///
/// A template is text and values interleaved. The consumer already lowers
/// `Concat` to one formatting call, so the chain is the faithful shape and
/// needs no separate instruction.
pub(crate) fn Fn(
	Template:&ast::TemplateLiteral<'_>,

	Scope:&Scope,
) -> Result<Expression, Refusal> {
	let mut Part:Vec<Expression> = Vec::new();

	for (Index, Each) in Template.quasis.iter().enumerate() {
		Part.push(crate::Derive::Editor::Project::Expression::Expression::Enum::Text {
			Value:Each
				.value
				.cooked
				.as_ref()
				.map(
					|Each| M!(Each.as_str() |> Map(|s| s.to_string()) |> Default),
				)
				.unwrap_or_else(|| Each.value.raw.as_str().to_string()),
		});

		match Template.expressions.get(Index) {
			Some(Value) => {
				Part.push(Value_(Value, Scope)?);
			},

			None => {},
		}
	}

	let mut Into = Part.into_iter();

	let mut Out = M!(Take_Some_Or(
		Into.next(),
		First,
		crate::Derive::Editor::Project::Expression::Expression::Enum::Text { Value:String::new() }
	));

	for Each in Into {
		Out = crate::Derive::Editor::Project::Expression::Expression::Enum::Concat { Left:Box::new(Out), Right:Box::new(Each) };
	}

	Ok(Out)
}

use oxc_ast::ast;

use crate::Derive::Editor::Project::Expression::Arithmetic::Enum as Arithmetic;
use crate::Derive::Editor::Project::Expression::Comparison::Enum as Comparison;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Expression::Intrinsic::Enum as Intrinsic;
use crate::Derive::Editor::Project::Expression::Logic::Enum as Logic;
use crate::Derive::Editor::Project::Model::RecordField::Struct as RecordField;

use crate::Derive::Editor::Lower::Contract::Refusal::Struct as Refusal;

use crate::Derive::Editor::Lower::Contract::Scope::Struct as Scope;

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;
