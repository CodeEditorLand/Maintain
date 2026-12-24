//! # Derive::Editor::Extract::Projection::Mutated: Collect every name the body appends to or assigns.
//!
//! ## Contract
//!
//! - `Fn`: Collect every name the body appends to or assigns.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns the shared contract.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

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

/// Collect every name the body appends to or assigns.
///
/// Used only to decide which parameters need a `mut` binding. The consumer
/// never sees the body, and a parameter that is never written must not be
/// declared mutable - a warning the source does not earn.
pub(crate) fn Fn(Instructions:&[Instruction], Into:&mut BBTreeSet<String>) {
	for Each in Instructions {
		match Each {
			crate::Derive::Editor::Project::Expression::Instruction::Enum::Assign { Name, .. } => {
				Into.insert(Name.clone());
			},

			crate::Derive::Editor::Project::Expression::Instruction::Enum::Push { Target, .. } => {
				match Target {
					crate::Derive::Editor::Project::Expression::Expression::Enum::Local { Name } => {
						Into.insert(Name.clone());
					},

					_ => {},
				}
			},

			crate::Derive::Editor::Project::Expression::Instruction::Enum::If { Then, Otherwise, .. } => {
				Fn(Then, Into);

				Fn(Otherwise, Into);
			},

			crate::Derive::Editor::Project::Expression::Instruction::Enum::While { Body, .. } => Fn(Body, Into),

			_ => {},
		}
	}
}
