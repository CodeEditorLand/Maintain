//! # Derive::Editor::Extract::Projection::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `Struct`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// The selection pass.
pub(crate) struct Struct<'a> {

	/// The class to project.
	pub(crate) Type:&'a str,

	/// The types another module already contributed.
	pub(crate) Known:&'a [Type],
}

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;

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
