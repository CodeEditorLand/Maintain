//! # Derive::Editor::Lower::Statement::For_: Lower one `for` into its initialiser, a loop, and the update.
//!
//! ## Contract
//!
//! - `Fn`: Lower one `for` into its initialiser, a loop, and the update.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Statement`; the parent module owns the shared contract.

/// Lower one `for` into its initialiser, a loop, and the update.
///
/// TypeScript's `for` and Rust's `while` are the same machine, so the update is
/// appended to the body and the IR keeps one loop node rather than a second one
/// that means the same thing.
pub(crate) fn Fn(
	For:&ast::ForStatement<'_>,

	Scope:&Scope,
) -> Result<Vec<Instruction>, Refusal> {
	let mut Working = Scope.clone();

	let mut Out:Vec<Instruction> = Vec::new();

	match &For.init {
		Some(ast::ForStatementInit::VariableDeclaration(Declaration)) => {
			Out.extend(Bind(&Declaration.declarations, &mut Working)?);
		},

		Some(_) => {
			return Err(Refusal::New(
				"a `for` whose initialiser is an expression is outside the P0 \
				 vocabulary",
			));
		},

		None => {},
	}

	let Condition = match &For.test {
		Some(Test) => Value_(Test, &Working)?,

		None => {
			return Err(Refusal::New(
				"a `for` without a condition is outside the P0 vocabulary: \
				 the vocabulary has no unconditional loop",
			));
		},
	};

	let mut Body = match &For.body {
		ast::Statement::BlockStatement(Inner) => Block(&Inner.body, &Working)?,

		Other => {
			let mut Inner = Working.clone();

			One(Other, &mut Inner)?
		},
	};

	match &For.update {
		Some(Update) => {
			Body.extend(Update_(Update, &Working)?);
		},

		None => {},
	}

	Out.push(crate::Derive::Editor::Project::Expression::Instruction::Enum::While { Body, Condition });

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

use crate::Derive::Editor::Lower::Statement::Block::Fn as Block;

use crate::Derive::Editor::Lower::Statement::One::Fn as One;

use crate::Derive::Editor::Lower::Binding::Bind::Fn as Bind;

use crate::Derive::Editor::Lower::Statement::Update_::Fn as Update_;

use crate::Derive::Editor::Lower::Statement::Value_::Fn as Value_;
