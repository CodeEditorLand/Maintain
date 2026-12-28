//! # Derive::Editor::Lower::Statement::Conditional: Lower one `if`, including both arms.
//!
//! ## Contract
//!
//! - `Fn`: Lower one `if`, including both arms.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Statement`; the parent module owns the
//!   shared contract.

/// Lower one `if`, including both arms.
pub(crate) fn Fn(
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

	Ok(crate::Derive::Editor::Project::Expression::Instruction::Enum::If {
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

use crate::Derive::Editor::{
	Lower::{
		Contract::{Refusal::Struct as Refusal, Scope::Struct as Scope},
		Statement::{Block::Fn as Block, One::Fn as One, Value_::Fn as Value_},
	},
	Project::{
		Expression::{
			Arithmetic::Enum as Arithmetic,
			Comparison::Enum as Comparison,
			Expression::Enum as Expression,
			Instruction::Enum as Instruction,
			Intrinsic::Enum as Intrinsic,
			Logic::Enum as Logic,
		},
		Model::RecordField::Struct as RecordField,
	},
};
