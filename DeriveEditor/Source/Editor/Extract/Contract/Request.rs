//! # DeriveEditor::Editor::Extract::Contract::Request: What one extraction run is asked for.
//!
//! ## Contract
//!
//! - `Struct`: What one extraction run is asked for.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Contract`; the parent module owns
//!   the shared contract.

/// What one extraction run is asked for.
pub struct Struct<'a> {
	/// The exact source text that was read.
	pub Text:&'a str,

	/// The repository-relative path it was read from.
	pub Path:&'a str,

	/// The upstream revision it was read at.
	pub Revision:&'a str,

	/// The class to project.
	pub Type:&'a str,

	/// The types another module already contributed.
	///
	/// A dependency's field list is as real as the selected type's: `Range`
	/// constructs a `Position`, and the arity of that construction is only
	/// checkable if the projection already knows what a `Position` holds.
	pub Known:&'a [Type],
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
