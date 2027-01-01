//! # DeriveEditor::Editor::Lower::Statement::Conditional: Lower one `if`, including both arms.
//!
//! ## Contract
//!
//! - `Fn`: Lower one `if`, including both arms.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Statement`; the parent module owns the
//!   shared contract.

/// Lower one `if`, including both arms.
pub fn Fn(
	If:&ast::IfStatement<'_>,

	Scope:&Scope,
) -> Result<Instruction, Refusal> {

	let Condition = Value_(&If.test, Scope)?;

	let Then = match &If.consequent {
		ast::Statement::BlockStatement(Inner) => Block(&Inner.body, Scope)?,

		Other => {
			let mut Working = Scope.clone();

			One(Other, &mut Working)?
		},
	};

	Ok(crate::Editor::Project::Expression::Instruction::ExpressionInstruction::If {
		Condition,
		Otherwise:match &If.alternate {
			Some(ast::Statement::BlockStatement(Inner)) => {
				Block(&Inner.body, Scope)?
			},

			Some(Other) => {
				let mut Working = Scope.clone();

				One(Other, &mut Working)?
			},

			None => Vec::new(),
		},
		Then,
	})
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Lower::{
		Contract::{
			Refusal::ContractRefusal as Refusal,
			Scope::ContractScopeRow as Scope,
		},
		Statement::{
			Block::Fn as Block,
			One::Fn as One,
			Value_::Fn as Value_,
		},
	},
	Project::Expression::{
		Expression::ExpressionExpression as Expression,
		Instruction::ExpressionInstruction as Instruction,
	},
};
