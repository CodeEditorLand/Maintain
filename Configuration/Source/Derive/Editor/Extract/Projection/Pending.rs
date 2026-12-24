//! # Derive::Editor::Extract::Projection::Pending: One member, collected before anything is lowered.
//!
//! ## Contract
//!
//! - `Struct`: One member, collected before anything is lowered.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns the shared contract.

/// One member, collected before anything is lowered.
pub(crate) struct Struct<'a> {
	/// The member name, in upstream spelling.
	pub(crate) Name:String,

	/// Where the member sits in its source.
	pub(crate) Span:Span,

	/// Whether it is reached through the type or an instance.
	pub(crate) Kind:OperationKind,

	/// Its parameters.
	pub(crate) Parameter:Vec<PendingParameter<'a>>,

	/// Its projected return type.
	pub(crate) Return:String,

	/// Its type parameters, in source order.
	///
	/// The source states them and states no bounds, so the consumer emits them
	/// and invents nothing. A parameter named here is a name the consumer may
	/// spell as a Rust generic.
	pub(crate) TypeParameter:Vec<String>,

	/// Its body, still borrowed from the arena.
	pub(crate) Body:Option<&'a ast::FunctionBody<'a>>,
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

use crate::Derive::Editor::Extract::Projection::PendingParameter::Struct as PendingParameter;
