//! # DeriveEditor::Editor::Extract::Type::TypeName: The projected type one TypeScript annotation names.
//!
//! ## Contract
//!
//! - `Fn`: The projected type one TypeScript annotation names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Type`; the parent module owns the
//!   shared contract.

/// The projected type one TypeScript annotation names.
pub fn Fn(
	Annotated:Option<&ast::TSTypeAnnotation<'_>>,

	Selected:&str,

	Site:Site,

	Known:&[Type],
) -> String {

	let Annotated = M!(Take_Some_Or(Annotated, Each, return "Any".to_string()));

	TypeOf(&Annotated.type_annotation, Selected, Site, Known)
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Editor::Extract::{
	Contract::Site::ContractSite as Site,
	Type::TypeOf::Fn as TypeOf,
};

use crate::Editor::Project::Model::Type::ProjectModelRow as Type;
