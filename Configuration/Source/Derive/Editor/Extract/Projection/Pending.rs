//! # Derive::Editor::Extract::Projection::Pending: One member, collected before anything is lowered.
//!
//! ## Contract
//!
//! - `Struct`: One member, collected before anything is lowered.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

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

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Editor::{
	Extract::Projection::PendingParameter::Struct as PendingParameter,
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
