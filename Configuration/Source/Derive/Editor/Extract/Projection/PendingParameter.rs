//! # Derive::Editor::Extract::Projection::PendingParameter: One parameter, collected before its default is lowered.
//!
//! ## Contract
//!
//! - `Struct`: One parameter, collected before its default is lowered.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns the shared contract.

/// One parameter, collected before its default is lowered.
pub(crate) struct Struct<'a> {
	/// The parameter name, in upstream spelling.
	pub(crate) Name:String,

	/// Its projected type.
	pub(crate) Type:String,

	/// Its default, still borrowed from the arena.
	pub(crate) Default:Option<&'a ast::Expression<'a>>,
}

use oxc_ast::ast;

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
