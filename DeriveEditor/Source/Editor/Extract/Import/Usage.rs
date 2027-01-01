//! # DeriveEditor::Editor::Extract::Import::Usage: the members an importer reads through a namespace binding
//!
//! ## Contract
//!
//! - `Fn(Text, Path, Local) -> Result<Vec<String>, Vec<String>>`: returns the
//!   sorted, unique member names read through the namespace binding `Local` in
//!   a value or type position (`Local.Member`).
//!
//! ## Limits
//!
//! - Does not follow an alias or a computed member (`Local[Name]`); only a
//!   static `Local.Member` expression and a `Local.Member` type name count.
//! - Does not inspect a string literal used in a dynamic import or a comment.

/// The members an importer reads through the namespace binding `Local`.
///
/// A namespace binding names no type by itself; only `Local.Member` says which
/// exported type is meant. Returns the sorted, unique member names.
///
/// # Errors
///
/// Returns `Err` with the parser diagnostics when `Text` does not parse, as
/// reported by `Editor::Parse::Fn::Fn`.
pub fn Fn(
	Text: &str,

	Path: &str,

	Local: &str,
) -> Result<Vec<String>, Vec<String>> {
	crate::Editor::Parse::Fn::Fn(
		Text,
		Path,
		ImportUsage { Local: Local.to_string() },
	)
}

/// The namespace-usage visitor request.
struct ImportUsage {
	/// The local namespace binding name to look for.
	Local: String,
}

impl crate::Editor::Parse::Visit::ParseVisit<Vec<String>> for ImportUsage {
	fn Fn(
		&self,

		Program: &ast::Program<'_>,
	) -> Result<Vec<String>, Vec<String>> {
		let mut Collector =
			Collector { Local: self.Local.clone(), Out: Vec::new() };

		Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

		let mut Out = Collector.Out;

		Out.sort();

		Out.dedup();

		Ok(Out)
	}
}

/// The OXC visitor that records `Local.Member` reads.
struct Collector {
	/// The local namespace binding name to look for.
	Local: String,

	/// The member names observed, possibly repeated.
	Out: Vec<String>,
}

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a> for Collector {
	fn visit_static_member_expression(
		&mut self,

		Node: &ast::StaticMemberExpression<'a>,
	) {
		if let ast::Expression::Identifier(Object) = &Node.object {
			if Object.name.as_str() == self.Local.as_str() {
				self.Out.push(Node.property.name.as_str().to_string());
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_static_member_expression(
			self, Node,
		);
	}

	fn visit_ts_qualified_name(&mut self, Node: &ast::TSQualifiedName<'a>) {
		if let ast::TSTypeName::IdentifierReference(Identifier) = &Node.left {
			if Identifier.name.as_str() == self.Local.as_str() {
				self.Out.push(Node.right.name.as_str().to_string());
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_ts_qualified_name(
			self, Node,
		);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
