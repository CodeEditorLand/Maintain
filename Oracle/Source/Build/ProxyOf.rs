//! # Oracle::Build::ProxyOf: read one object property as a proxy binding
//!
//! ## Contract
//!
//! - `Fn(Sheet, Property, Context) -> Option<Proxy>`: read one object property
//!   as a proxy binding, when it is one.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Build`; the parent module owns the shared contract.

/// Read one object property as a proxy binding, when it is one.
pub fn Fn(
	Sheet: &Sheet,

	Property: &ObjectPropertyKind,

	Context: &str,
) -> Option<Proxy> {
	let Entry = match Property {
		ObjectPropertyKind::ObjectProperty(It) => It,

		_ => {
			return None;
		},
	};

	let PropertyName = match &Entry.key {
		PropertyKey::StaticIdentifier(It) => It.name.to_string(),

		_ => {
			return None;
		},
	};

	let Call = match &Entry.value {
		Expression::CallExpression(It) => It,

		_ => {
			return None;
		},
	};

	let Callee = match &Call.callee {
		Expression::Identifier(It) => It.name.as_str(),

		_ => {
			return None;
		},
	};

	match Callee
		== Store::Foundation::Vocabulary::Mechanism::Create_Proxy_Identifier::Const
	{
		true => {},

		false => {
			return None;
		},
	}

	let Proxy = match Call.arguments.first() {
		Some(Argument::StringLiteral(It)) => {
			It.value.as_str().unwrap_or("").to_string()
		},

		_ => {
			return None;
		},
	};

	let Shape = match &Call.type_arguments {
		Some(It) => {
			match It.params.first() {
				Some(TSType::TSTypeReference(Inner)) => {
					match &Inner.type_name {
						TSTypeName::IdentifierReference(Leaf) => {
							Leaf.name.to_string()
						},

						_ => {
							return None;
						},
					}
				},

				_ => {
					return None;
				},
			}
		},

		None => {
			return None;
		},
	};

	Some(Proxy {
		Context: Context.to_string(),

		Evidence: Sheet.Record(Entry.span),

		Property: PropertyName,

		Proxy,

		Shape,
	})
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
	TSType,
	TSTypeName,
};

use crate::{
	Module::Sheet::ModuleSheet as Sheet,
	Scan::Proxy::ScanProxy as Proxy,
};
