//! # Derive::Editor::Extract::Contract::Site: Where a projected type sits, which is what decides its numeric domain.
//!
//! ## Contract
//!
//! - `Enum`: Where a projected type sits, which is what decides its numeric
//!   domain.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Contract`; the parent module owns
//!   the shared contract.

/// Where a projected type sits, which is what decides its numeric domain.
#[derive(Clone, Copy)]
pub(crate) enum Enum {

	/// A stored field.
	Field,

	/// An operation parameter.
	Parameter,

	/// An operation's result.
	Return,
}

use crate::Derive::Editor::{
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
