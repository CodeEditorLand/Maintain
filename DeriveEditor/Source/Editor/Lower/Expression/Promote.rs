//! # DeriveEditor::Editor::Lower::Expression::Promote: Promote an argument to `Some(..)` when the callee expects an optional.
//!
//! ## Contract
//!
//! - `Fn`: Promote an argument to `Some(..)` when the callee expects an
//!   optional.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Expression`; the parent module owns
//!   the shared contract.

/// Promote an argument to `Some(..)` when the callee expects an optional.
///
/// TypeScript lets a non-null value reach an `IPosition | null` parameter
/// directly. Rust does not, so the call site is where the promotion belongs -
/// and it is the call site that knows which parameter it is filling.
pub fn Fn(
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

						_ => crate::Editor::Project::Expression::Expression::ExpressionExpression::Some { Value:Box::new(Each) },
					}
				},

				false => Each,
			}
		})
		.collect()
}

use crate::Editor::{
	Lower::Contract::Scope::ContractScopeRow as Scope,
	Project::Expression::Expression::ExpressionExpression,
};

use crate::Editor::Project::Expression::Expression::ExpressionExpression as Expression;
