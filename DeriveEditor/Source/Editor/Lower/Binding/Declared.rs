//! # DeriveEditor::Editor::Lower::Binding::Declared: The projected type one declaration annotation names.
//!
//! ## Contract
//!
//! - `Fn`: The projected type one declaration annotation names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Binding`; the parent module owns
//!   the shared contract.

/// The projected type one declaration annotation names.
///
/// This mirrors the primitive rows of `Extract::TypeName`. It exists because a
/// declaration is lowered here, not there; anything outside the primitives
/// refuses, so the two tables cannot silently disagree about a carried type.
pub fn Fn(Annotated: Option<&ast::TSTypeAnnotation<'_>>) -> Option<String> {
	match &Annotated?.type_annotation {
		ast::TSType::TSNumberKeyword(_) => Some("U32".to_string()),

		ast::TSType::TSBooleanKeyword(_) => Some("Boolean".to_string()),

		ast::TSType::TSStringKeyword(_) => Some("String".to_string()),

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
