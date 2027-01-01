//! # DeriveEditor::Editor::Project::Expression::Instruction: One lowered step of an operation body.
//!
//! ## Contract
//!
//! - `ExpressionInstruction`: One lowered step of an operation body.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Expression`; the parent module
//!   owns the shared contract.

/// One lowered step of an operation body.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "Kind")]
pub enum ExpressionInstruction {
	/// Return one expression.
	Return {
		/// The returned expression.
		Value: Expression,
	},

	/// Bind one expression to a local name.
	///
	/// A local exists only for the statements that follow it in its own
	/// block: `Lower::Block` grows its scope per statement, and an inner
	/// block receives a copy, so a name declared inside an `if` arm never
	/// escapes it.
	Let {
		/// The bound name, in upstream spelling.
		Name: String,

		/// The bound value.
		Value: Expression,

		/// Whether a later statement in this block assigns to the name.
		///
		/// Rust requires the binding to be mutable for that, and the producer
		/// knows it because it has already lowered the whole block.
		#[serde(default)]
		Mutable: bool,
	},

	/// Declare one local without a value: `let x: number;`.
	///
	/// TypeScript allows a binding whose every branch assigns before any read.
	/// Rust allows the same shape - `let mut x: u32;` - and rustc's definite
	/// assignment analysis is what proves the source's guarantee.
	Declare {
		/// The declared name, in upstream spelling.
		Name: String,

		/// The projected type from the annotation.
		Type: String,
	},

	/// Assign to a local that was declared earlier: `x = value;`.
	Assign {
		/// The assigned name, in upstream spelling.
		Name: String,

		/// The assigned value.
		Value: Expression,
	},

	/// Branch on one expression, with both arms lowered.
	If {
		/// The condition.
		Condition: Expression,

		/// The steps taken when the condition holds.
		Then: Vec<ExpressionInstruction>,

		/// The steps taken when it does not.
		Otherwise: Vec<ExpressionInstruction>,
	},

	/// Append one value to an array: `target.push(value)`.
	///
	/// An instruction, not an expression: TypeScript's `push` returns the new
	/// length, and every call site in the selected modules discards it.
	/// Emitting it as a statement keeps the receiver mutable and the result
	/// unused, which is what the source does.
	Push {
		/// The array being appended to.
		Target: Expression,

		/// The value appended.
		Value: Expression,
	},

	/// Repeat while one expression holds.
	///
	/// A `for` is desugared into its initialiser, this loop, and the update
	/// appended to the body: TypeScript's `for` and Rust's `while` are the same
	/// machine, and the desugaring keeps the IR to one loop node.
	While {
		/// The condition, re-evaluated before each iteration.
		Condition: Expression,

		/// The steps of one iteration.
		Body: Vec<ExpressionInstruction>,
	},
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::{
	Expression::Expression::ExpressionExpression as Expression,
	Model::Type::ProjectModelRow as Type,
};
