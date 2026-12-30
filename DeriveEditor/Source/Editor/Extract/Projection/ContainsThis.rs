//! # DeriveEditor::Editor::Extract::Projection::ContainsThis: Whether one lowered expression reads the receiver.
//!
//! ## Contract
//!
//! - `Fn`: Whether one lowered expression reads the receiver.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// Whether one lowered expression reads the receiver.
pub fn Fn(Value:&Expression) -> bool {
	match Value {
		crate::Editor::Project::Expression::Expression::Enum::This => true,

		crate::Editor::Project::Expression::Expression::Enum::Member {
			Target,
			..
		} => Fn(Target),

		crate::Editor::Project::Expression::Expression::Enum::Arithmetic {
			Left,

			Right,
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Compare {
			Left,

			Right,
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Logic {
			Left,

			Right,
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Concat {
			Left,

			Right,
		} => Fn(Left) || Fn(Right),

		crate::Editor::Project::Expression::Expression::Enum::Record {
			Field,
		} => Field.iter().any(|Each| Fn(&Each.Value)),

		crate::Editor::Project::Expression::Expression::Enum::Local {
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Boolean {
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Number {
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Null
		| crate::Editor::Project::Expression::Expression::Enum::Text {
			..
		} => false,

		crate::Editor::Project::Expression::Expression::Enum::Int32Coerce {
			Value,
		} => Fn(Value),

		crate::Editor::Project::Expression::Expression::Enum::Not { Value }
		| crate::Editor::Project::Expression::Expression::Enum::IsNone {
			Value,
		}
		| crate::Editor::Project::Expression::Expression::Enum::Some {
			Value,
		} => Fn(Value),

		crate::Editor::Project::Expression::Expression::Enum::Narrowed {
			Value,
			..
		} => Fn(Value),

		crate::Editor::Project::Expression::Expression::Enum::Length {
			Target,
		} => Fn(Target),

		crate::Editor::Project::Expression::Expression::Enum::Invoke {
			Callee,

			Argument,
		} => Fn(Callee) || Argument.iter().any(Fn),

		// A closure captures its receiver lexically, so a body that reads
		// `this` makes the value holding the closure a receiver read too.
		crate::Editor::Project::Expression::Expression::Enum::Lambda {
			Body,
			..
		} => Fn(Body),

		crate::Editor::Project::Expression::Expression::Enum::Call {
			Argument,
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Method {
			Argument,
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Intrinsic {
			Argument,
			..
		}
		| crate::Editor::Project::Expression::Expression::Enum::Construct {
			Argument,
			..
		} => Argument.iter().any(Fn),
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
