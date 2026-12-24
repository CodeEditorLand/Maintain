//! # Derive::Editor::Extract::Projection::Inferred: Collect every returned expression, descending into both arms and loops.
//!
//! ## Contract
//!
//! - `Fn`: Collect every returned expression, descending into both arms and loops.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns the shared contract.

/// Collect every returned expression, descending into both arms and loops.
///
/// Used only to infer a result type the source did not state: one return states
/// the type, and more than one is a union the vocabulary will not invent.
pub(crate) fn Fn(Instructions:&[Instruction], Into:&mut Vec<Expression>) {
	for Each in Instructions {
		match Each {
			crate::Derive::Editor::Project::Expression::Instruction::Enum::Return { Value } => Into.push(Value.clone()),

			crate::Derive::Editor::Project::Expression::Instruction::Enum::If { Then, Otherwise, .. } => {
				Fn(Then, Into);

				Fn(Otherwise, Into);
			},

			crate::Derive::Editor::Project::Expression::Instruction::Enum::While { Body, .. } => Fn(Body, Into),

			_ => {},
		}
	}
}

use crate::Derive::Editor::Lower;
use crate::Derive::Editor::Parse;
use crate::Derive::Editor::Project::Contract::Diagnostic::Struct as Diagnostic;
use crate::Derive::Editor::Project::Expression::Expression::Enum as Expression;
use crate::Derive::Editor::Project::Model::Field::Struct as Field;
use crate::Derive::Editor::Project::Contract::Fingerprint::Struct as Fingerprint;
use crate::Derive::Editor::Project::Contract::GeneratorIdentity::Struct as GeneratorIdentity;
use crate::Derive::Editor::Project::Expression::Instruction::Enum as Instruction;
use crate::Derive::Editor::Project::Contract::Module::Struct as Module;
use crate::Derive::Editor::Project::Model::Operation::Struct as Operation;
use crate::Derive::Editor::Project::Model::OperationKind::Enum as OperationKind;
use crate::Derive::Editor::Project::Model::Parameter::Struct as Parameter;
use crate::Derive::Editor::Project::Contract::Projection::Struct as Projection;
use crate::Derive::Editor::Project::Model::Service::Struct as Service;
use crate::Derive::Editor::Project::Contract::SourceIdentity::Struct as SourceIdentity;
use crate::Derive::Editor::Project::Contract::Span::Struct as Span;
use crate::Derive::Editor::Project::Model::Type::Struct as Type;
use crate::Derive::Editor::Project::Model::Variant::Struct as Variant;
