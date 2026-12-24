//! # Derive::Editor::Lower::Expression::Promote: Promote an argument to `Some(..)` when the callee expects an optional.
//!
//! ## Contract
//!
//! - `Fn`: Promote an argument to `Some(..)` when the callee expects an optional.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Expression`; the parent module owns the shared contract.

/// Promote an argument to `Some(..)` when the callee expects an optional.
///
/// TypeScript lets a non-null value reach an `IPosition | null` parameter
/// directly. Rust does not, so the call site is where the promotion belongs -
/// and it is the call site that knows which parameter it is filling.
pub(crate) fn Fn(
	Argument:Vec<Expression>,

	Expected:Option<&Vec<String>>,

	Scope:&Scope,
) -> Vec<Expression> {
	let Expected = M!(Take_Some_Or(Expected, Expected, return Argument));

	Argument
		.into_iter()
		.enumerate()
		.map(|(Index, Each)| {
			let Wanted =
				M!(Take_Some_Or(Expected.get(Index), Wanted, return Each));

			match Wanted.starts_with("Option:") {
				true => {
					match Scope.TypeOf(&Each).as_deref() {
						Some(Type) if Type.starts_with("Option:") => Each,

						_ => crate::Derive::Editor::Project::Expression::Expression::Enum::Some { Value:Box::new(Each) },
					}
				},

				false => Each,
			}
		})
		.collect()
}

use crate::Derive::Editor::Project::Expression::Arithmetic::Enum as Arithmetic;
use crate::Derive::Editor::Project::Expression::Comparison::Enum as Comparison;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Expression::Intrinsic::Enum as Intrinsic;
use crate::Derive::Editor::Project::Expression::Logic::Enum as Logic;
use crate::Derive::Editor::Project::Model::RecordField::Struct as RecordField;

use crate::Derive::Editor::Lower::Contract::Scope::Struct as Scope;
