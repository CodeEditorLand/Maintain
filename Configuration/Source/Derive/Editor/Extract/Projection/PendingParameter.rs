//! # Derive::Editor::Extract::Projection::PendingParameter: One parameter, collected before its default is lowered.
//!
//! ## Contract
//!
//! - `Struct`: One parameter, collected before its default is lowered.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// One parameter, collected before its default is lowered.
pub(crate) struct Struct<'a> {

	/// The parameter name, in upstream spelling.
	pub(crate) Name:String,

	/// Its projected type.
	pub(crate) Type:String,

	/// Its default, still borrowed from the arena.
	pub(crate) Default:Option<&'a ast::Expression<'a>>,
}

use Syntactic::TypeScript::Oxc::Ast::ast;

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
