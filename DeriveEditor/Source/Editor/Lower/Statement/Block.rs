//! # DeriveEditor::Editor::Lower::Statement::Block: Lower a statement list, in order.
//!
//! ## Contract
//!
//! - `Fn`: Lower a statement list, in order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Statement`; the parent module
//!   owns the shared contract.

/// Lower a statement list, in order.
///
/// The scope is copied, not mutated: an inner block inherits the names its
/// parent had reached and returns none of its own.
///
/// # Errors
///
/// Returns a `Refusal` when any statement is outside the vocabulary.
pub fn Fn(
	Nodes: &[ast::Statement<'_>],

	Scope: &Scope,
) -> Result<Vec<Instruction>, Refusal> {
	let mut Working = Scope.clone();

	let mut Out = Vec::with_capacity(Nodes.len());

	for Each in Nodes {
		Out.extend(One(Each, &mut Working)?);
	}

	// A binding that a later statement assigns must be mutable in Rust, and
	// this is the only place that sees the whole block at once.
	let mut Assigned: BBTreeSet<String> = BBTreeSet::new();

	Assigned_(&Out, &mut Assigned);

	for Each in &mut Out {
		match Each {
			crate::Editor::Project::Expression::Instruction::ExpressionInstruction::Let {
				Name,

				Mutable,
				..
			} => {
				*Mutable = Assigned.contains(Name);
			},

			_ => {},
		}
	}

	Ok(Out)
}

use bbtree::unsync::BBTreeSet;
use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Lower::{
		Binding::Assigned_::Fn as Assigned_,
		Contract::{
			Refusal::ContractRefusal as Refusal,
			Scope::ContractScopeRow as Scope,
		},
		Statement::One::Fn as One,
	},
	Project::Expression::{
		Expression::ExpressionExpression as Expression,
		Instruction::ExpressionInstruction as Instruction,
	},
};
