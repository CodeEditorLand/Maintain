//! # DeriveEditor::Editor::Extract::Projection::PendingParameter: One parameter, collected before its default is lowered.
//!
//! ## Contract
//!
//! - `Struct`: One parameter, collected before its default is lowered.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module owns
//!   the shared contract.

/// One parameter, collected before its default is lowered.
pub struct ProjectModelRow<'a> {

	/// The parameter name, in upstream spelling.
	pub Name:String,

	/// Its projected type.
	pub Type:String,

	/// Its default, still borrowed from the arena.
	pub Default:Option<&'a ast::Expression<'a>>,
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::Project::{
	Contract::Projection::ContractProjection,
};

/// One parameter collected before its default is lowered.
pub type ProjectionPendingParameter<'a> = ProjectModelRow<'a>;
