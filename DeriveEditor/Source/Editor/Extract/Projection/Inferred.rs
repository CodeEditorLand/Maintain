//! # DeriveEditor::Editor::Extract::Projection::Inferred: Collect every returned expression, descending into both arms and loops.
//!
//! ## Contract
//!
//! - `Fn`: Collect every returned expression, descending into both arms and
//!   loops.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// Collect every returned expression, descending into both arms and loops.
///
/// Used only to infer a result type the source did not state: one return states
/// the type, and more than one is a union the vocabulary will not invent.
pub fn Fn(Instructions:&[Instruction], Into:&mut Vec<Expression>) {
	for Each in Instructions {
		match Each {
			crate::Editor::Project::Expression::Instruction::Enum::Return {
				Value,
			} => Into.push(Value.clone()),

			crate::Editor::Project::Expression::Instruction::Enum::If {
				Then,

				Otherwise,
				..
			} => {
				Fn(Then, Into);

				Fn(Otherwise, Into);
			},

			crate::Editor::Project::Expression::Instruction::Enum::While {
				Body,
				..
			} => Fn(Body, Into),

			_ => {},
		}
	}
}

use crate::Editor::{
	Lower,
	Parse,
	Project::{
		Contract::{
			Diagnostic::Struct as Diagnostic,
			Fingerprint::Struct as Fingerprint,
			GeneratorIdentity::Struct as GeneratorIdentity,
			Module::Struct as Module,
			Projection::Struct as Projection,
			SourceIdentity::Struct as SourceIdentity,
			Span::Struct as Span,
		},
		Expression::{
			Expression::Enum as Expression,
			Instruction::Enum as Instruction,
		},
		Model::{
			Field::Struct as Field,
			Operation::Struct as Operation,
			OperationKind::Enum as OperationKind,
			Parameter::Struct as Parameter,
			Service::Struct as Service,
			Type::Struct as Type,
			Variant::Struct as Variant,
		},
	},
};
