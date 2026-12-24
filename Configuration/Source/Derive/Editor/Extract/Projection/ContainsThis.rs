//! # Derive::Editor::Extract::Projection::ContainsThis: Whether one lowered expression reads the receiver.
//!
//! ## Contract
//!
//! - `Fn`: Whether one lowered expression reads the receiver.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns the shared contract.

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

/// Whether one lowered expression reads the receiver.
pub(crate) fn Fn(Value:&Expression) -> bool {
	match Value {
		crate::Derive::Editor::Project::Expression::Expression::Enum::This => true,

		crate::Derive::Editor::Project::Expression::Expression::Enum::Member { Target, .. } => Fn(Target),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Arithmetic { Left, Right, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Compare { Left, Right, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Logic { Left, Right, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Concat { Left, Right } => {
			Fn(Left) || Fn(Right)
		},

		crate::Derive::Editor::Project::Expression::Expression::Enum::Record { Field } => {
			Field.iter().any(|Each| Fn(&Each.Value))
		},

		crate::Derive::Editor::Project::Expression::Expression::Enum::Local { .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Boolean { .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Number { .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Null
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Text { .. } => false,

		crate::Derive::Editor::Project::Expression::Expression::Enum::Int32Coerce { Value } => Fn(Value),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Not { Value }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::IsNone { Value }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Some { Value } => Fn(Value),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Narrowed { Value, .. } => Fn(Value),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Length { Target } => Fn(Target),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Invoke { Callee, Argument } => {
			Fn(Callee) || Argument.iter().any(ContainsThis)
		},

		// A closure captures its receiver lexically, so a body that reads
		// `this` makes the value holding the closure a receiver read too.
		crate::Derive::Editor::Project::Expression::Expression::Enum::Lambda { Body, .. } => Fn(Body),

		crate::Derive::Editor::Project::Expression::Expression::Enum::Call { Argument, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Method { Argument, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Intrinsic { Argument, .. }
		| crate::Derive::Editor::Project::Expression::Expression::Enum::Construct { Argument, .. } => Argument.iter().any(ContainsThis),
	}
}
