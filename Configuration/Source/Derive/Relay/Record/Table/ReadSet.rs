//! # Derive::Relay::Record::Table::ReadSet: Read one `new Set(["..."])` declaration.
//!
//! ## Contract
//!
//! - `Fn`: Read one `new Set(["..."])` declaration.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the
//!   shared contract.

/// Read one `new Set(["..."])` declaration.
pub(crate) fn Fn(
	Declarator:&ast::VariableDeclarator<'_>,

	Path:&str,

	Name:&str,
) -> Result<BBTreeSet<String>, Vec<String>> {
	let Some(ast::Expression::NewExpression(New)) = &Declarator.init else {
		return Err(vec![format!(
			"{Path}: `{Name}` is not a `new Set(...)` declaration"
		)]);
	};

	let ast::Expression::Identifier(Callee) = &New.callee else {
		return Err(vec![format!(
			"{Path}: `{Name}` is not constructed by `Set`"
		)]);
	};

	if Callee.name.as_str() != "Set" {
		return Err(vec![format!(
			"{Path}: `{Name}` is not constructed by `Set`"
		)]);
	}

	let Some(ast::Argument::ArrayExpression(Array)) = New.arguments.first()
	else {
		return Err(vec![format!(
			"{Path}: `{Name}` has no array literal argument"
		)]);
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

use crate::Derive::Relay::Record::Table::Struct;
