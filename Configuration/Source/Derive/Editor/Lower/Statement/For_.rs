//! # Derive::Editor::Lower::Statement::For_: Lower one `for` into its initialiser, a loop, and the update.
//!
//! ## Contract
//!
//! - `Fn`: Lower one `for` into its initialiser, a loop, and the update.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Statement`; the parent module owns the
//!   shared contract.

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

	Out.push(
		crate::Derive::Editor::Project::Expression::Instruction::Enum::While {
			Body,
			Condition,
		},
	);

	Ok(Out)
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Lower::{
		Binding::Bind::Fn as Bind,
		Contract::{Refusal::Struct as Refusal, Scope::Struct as Scope},
		Statement::{
			Block::Fn as Block,
			One::Fn as One,
			Update_::Fn as Update_,
			Value_::Fn as Value_,
		},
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
