//! # Derive::Relay::Record::Table::ReadSet: Read one generated string-array declaration.
//!
//! ## Contract
//!
//! - `Fn`: Read one generated string-array declaration.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the
//!   shared contract.

/// Read one generated string-array declaration.
pub(crate) fn Fn(
	Declarator:&ast::VariableDeclarator<'_>,

	Path:&str,

	Name:&str,
) -> Result<BBTreeSet<String>, Vec<String>> {

	let Some(Init) = &Declarator.init else {
		return Err(vec![format!("{Path}: `{Name}` is not an array literal")]);
	};

	let ast::Expression::ArrayExpression(Array) = Unwrap(Init) else {
		return Err(vec![format!("{Path}: `{Name}` is not an array literal")]);
	};

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Element in &Array.elements {
		let ast::ArrayExpressionElement::StringLiteral(Text) = Element else {
			continue;
		};

		if let Some(Value) = Text.value.as_str() {
			Out.insert(Value.to_string());
		}
	}

	Ok(Out)
}

use bbtree::unsync::BBTreeSet;

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Relay::Record::Unwrap::Fn as Unwrap;
