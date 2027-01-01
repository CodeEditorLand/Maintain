//! # DeriveEditor::Editor::Extract::Projection::Pending: One member, collected before anything is lowered.
//!
//! ## Contract
//!
//! - `ProjectionPending`: One member, collected before anything is lowered.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module
//!   owns the shared contract.

/// One member, collected before anything is lowered.
pub struct ProjectionPending<'a> {
	/// The member name, in upstream spelling.
	pub Name: String,

	/// Where the member sits in its source.
	pub Span: Span,

	/// Whether it is reached through the type or an instance.
	pub Kind: OperationKind,

	/// Its parameters.
	pub Parameter: Vec<PendingParameter<'a>>,

	/// Its projected return type.
	pub Return: String,

	/// Its type parameters, in source order.
	///
	/// The source states them and states no bounds, so the consumer emits them
	/// and invents nothing. A parameter named here is a name the consumer may
	/// spell as a Rust generic.
	pub TypeParameter: Vec<String>,

	/// Its body, still borrowed from the arena.
	pub Body: Option<&'a ast::FunctionBody<'a>>,
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::{
	Extract::Projection::PendingParameter::ProjectionPendingParameter as PendingParameter,
	Project::{
		Contract::{
			Projection::ContractProjection as Projection,
			Span::ContractSpan as Span,
		},
		Model::{
			OperationKind::ModelOperationKind as OperationKind,
			Parameter::ModelParameter as Parameter,
		},
	},
};
