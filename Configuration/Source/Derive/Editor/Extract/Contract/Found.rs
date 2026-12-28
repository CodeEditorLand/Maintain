//! # Derive::Editor::Extract::Contract::Found: What one walk of the program produced.
//!
//! ## Contract
//!
//! - `Struct`: What one walk of the program produced.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Contract`; the parent module owns
//!   the shared contract.

/// What one walk of the program produced.
pub(crate) struct Struct {

	/// The selected types.
	pub(crate) Module:Module,

	/// What the walk could and could not do.
	pub(crate) Diagnostic:Diagnostic,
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
