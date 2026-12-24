//! # Derive::Editor::Lower::Statement::Block: Lower a statement list, in order.
//!
//! ## Contract
//!
//! - `Fn`: Lower a statement list, in order.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Lower::Statement`; the parent module owns the shared contract.

/// Lower a statement list, in order.
///
/// The scope is copied, not mutated: an inner block inherits the names its
/// parent had reached and returns none of its own.
///
/// # Errors
///
/// Returns a `Refusal` when any statement is outside the vocabulary.
pub fn Fn(
	Nodes:&[ast::Statement<'_>],

	Scope:&Scope,
) -> Result<Vec<Instruction>, Refusal> {
	let mut Working = Scope.clone();

	let mut Out = Vec::with_capacity(Nodes.len());

	for Each in Nodes {
		Out.extend(One(Each, &mut Working)?);
	}

	// A binding that a later statement assigns must be mutable in Rust, and
	// this is the only place that sees the whole block at once.
	let mut Assigned:BBTreeSet<String> = BBTreeSet::new();

	Assigned_(&Out, &mut Assigned);

	for Each in &mut Out {
		match Each {
			crate::Derive::Editor::Project::Expression::Instruction::Enum::Let { Name, Mutable, .. } => {
				*Mutable = Assigned.contains(Name);
			},

			_ => {},
		}
	}

	Ok(Out)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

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

use crate::Derive::Editor::Lower::Binding::Assigned_::Fn as Assigned_;

use crate::Derive::Editor::Lower::Statement::One::Fn as One;
