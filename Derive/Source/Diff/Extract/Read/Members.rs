//! # Derive::Diff::Extract::Read::Members: Record each member of the factory object.
//!
//! ## Contract
//!
//! - `Fn`: Record each member of the factory object.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Read`; the parent module owns the
//!   shared contract.

/// Record each member of the factory object.
pub fn Fn(Properties: &[ast::ObjectPropertyKind<'_>], Out: &mut Found) {
	for Each in Properties {
		let Property = match Each {
			ast::ObjectPropertyKind::ObjectProperty(Value) => Value,

			_ => continue,
		};

		// Every object-property member is a candidate, whether or not its
		// shape is readable.
		Out.Candidate += 1;

		let Name = match &Property.key {
			ast::PropertyKey::StaticIdentifier(Ident) => Ident.name.to_string(),

			ast::PropertyKey::StaticStringLiteral(Text) => {
				M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
			},

			ast::PropertyKey::StringLiteral(Text) => {
				M!(Text.value.as_str() |> Map(|Each| Each.to_string()) |> Default)
			},

			_ => continue,
		};

		let Expression = Form(&Property.value);

		// An unrecognised producing expression is a member seen but not read,
		// which is exactly what the unsupported count exists to report.
		if Expression == "Other" {
			continue;
		}

		Out.Records.push(Realization::ProjectRealization { Expression, Name });
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Diff::{
	Extract::{
		Contract::Found::ContractFound as Found,
		Read::Form::Fn as Form,
	},
	Project::Realization,
};
