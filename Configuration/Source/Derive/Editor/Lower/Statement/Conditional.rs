//! # Derive::Editor::Lower::Statement::Conditional: Lower one `if`, including both arms.
//!
//! ## Contract
//!
//! - `Fn`: Lower one `if`, including both arms.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Statement`; the parent module owns the shared contract.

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

use crate::Derive::Editor::Lower::Statement::Block::Fn as Block;

use crate::Derive::Editor::Lower::Statement::One::Fn as One;

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;
