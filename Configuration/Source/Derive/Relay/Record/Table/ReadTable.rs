//! # Derive::Relay::Record::Table::ReadTable: Read the `MethodTable` object literal one declarator binds.
//!
//! ## Contract
//!
//! - `Fn`: Read the `MethodTable` object literal one declarator binds.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record::Table`; the parent module owns the shared contract.

/// Read the `MethodTable` object literal one declarator binds.
pub(crate) fn Fn(
	Declarator:&ast::VariableDeclarator<'_>,

	Path:&str,

	Entry:&mut Vec<Entry::Struct>,
) -> Result<(), Vec<String>> {
	let Some(Init) = &Declarator.init else {
		return Err(vec![format!(
			"{Path}: `MethodTable` is not an object literal"
		)]);
	};

	let ast::Expression::ObjectExpression(Object) = Unwrap(Init) else {
		return Err(vec![format!(
			"{Path}: `MethodTable` is not an object literal"
		)]);
	};

	for Property in &Object.properties {
		let ast::ObjectPropertyKind::ObjectProperty(Property) = Property
		else {
			continue;
		};

		let Key = match &Property.key {
			ast::PropertyKey::StringLiteral(Text) => {
				Text.value.as_str().map(str::to_string)
			},

			ast::PropertyKey::StaticIdentifier(Identifier) => {
				Some(Identifier.name.as_str().to_string())
			},

			_ => None,
		};

		let Some(Key) = Key else {
			return Err(vec![format!(
				"{Path}: a `MethodTable` key is not a string literal"
			)]);
		};

		let Wire = match &Property.value {
			ast::Expression::StringLiteral(Text) => {
				Text.value.as_str().map(str::to_string)
			},

			_ => None,
		};

		let Some(Wire) = Wire else {
			return Err(vec![format!(
				"{Path}: `{Key}` is not mapped to a string literal"
			)]);
		};

		let Some((Shape, Method)) = Key.split_once('/') else {
			return Err(vec![format!(
				"{Path}: `{Key}` is not `<Shape>/$<method>`"
			)]);
		};

		let Shape = Shape.to_string();

		let Method = Method.to_string();

		Entry.push(Entry::Struct { Key, Method, Shape, Wire });
	}

	Ok(())
}

use oxc_ast::ast;


use crate::Derive::Relay::Record::Table::Struct;

use crate::Derive::Relay::Record::Unwrap::Fn as Unwrap;

use crate::Derive::Relay::Record::Entry;
