//! # DeriveEditor::Editor::Extract::Projection::Mutated: Collect every name the body appends to or assigns.
//!
//! ## Contract
//!
//! - `Fn`: Collect every name the body appends to or assigns.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// Collect every name the body appends to or assigns.
///
/// Used only to decide which parameters need a `mut` binding. The consumer
/// never sees the body, and a parameter that is never written must not be
/// declared mutable - a warning the source does not earn.
pub fn Fn(Instructions:&[Instruction], Into:&mut BBTreeSet<String>) {
	for Each in Instructions {
		match Each {
			crate::Editor::Project::Expression::Instruction::Enum::Assign { Name, .. } => {
				Into.insert(Name.clone());
			},

			crate::Editor::Project::Expression::Instruction::Enum::Push { Target, .. } => {
				match Target {
					crate::Editor::Project::Expression::Expression::Enum::Local { Name } => {
						Into.insert(Name.clone());
					},

					_ => {},
				}
			},

			crate::Editor::Project::Expression::Instruction::Enum::If { Then, Otherwise, .. } => {
				Fn(Then, Into);

				Fn(Otherwise, Into);
			},

			crate::Editor::Project::Expression::Instruction::Enum::While { Body, .. } => Fn(Body, Into),

			_ => {},
		}
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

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
