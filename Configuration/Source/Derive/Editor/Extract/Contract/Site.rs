//! # Derive::Editor::Extract::Contract::Site: Where a projected type sits, which is what decides its numeric domain.
//!
//! ## Contract
//!
//! - `Enum`: Where a projected type sits, which is what decides its numeric domain.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Contract`; the parent module owns the shared contract.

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
