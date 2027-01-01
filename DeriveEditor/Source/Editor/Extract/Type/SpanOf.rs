//! # DeriveEditor::Editor::Extract::Type::SpanOf: One byte range, in the projection's own spelling.
//!
//! ## Contract
//!
//! - `Fn`: One byte range, in the projection's own spelling.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Type`; the parent module owns
//!   the shared contract.

/// One byte range, in the projection's own spelling.
pub fn Fn(Each: Syntactic::TypeScript::Oxc::Span) -> Span {
	Span { End: Each.end, Start: Each.start }
}

use crate::Editor::Project::Contract::Span::ContractSpan as Span;
