//! # Derive::Editor::Extract::Contract::Request: What one extraction run is asked for.
//!
//! ## Contract
//!
//! - `Struct`: What one extraction run is asked for.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Contract`; the parent module owns the shared contract.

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
