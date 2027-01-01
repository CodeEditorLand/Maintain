//! # Oracle::Module::Variables: record every object-literal binding in a variable statement
//!
//! ## Contract
//!
//! - `Fn(Sheet, Report, Statement)`: record every object-literal binding in a
//!   variable statement.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module`; the parent module owns the shared contract.

/// Record every object-literal binding in a variable statement.
pub fn Fn(Sheet: &Sheet, Report: &mut Report, Statement: &VariableDeclaration) {
	for Each in &Statement.declarations {
		let Name = match &Each.id {
			BindingPattern::BindingIdentifier(It) => It.name.to_string(),

			_ => {
				continue;
			},
		};

		let Object = match &Each.init {
			Some(Expression::ObjectExpression(It)) => It,

			_ => {
				continue;
			},
		};

		let mut Members: Vec<Member> = Vec::new();

		for Property in &Object.properties {
			match ProxyOf(Sheet, Property, &Name) {
				Some(It) => {
					Report.Proxies.push(It);
				},

				None => {},
			}

			let Entry = match Property {
				ObjectPropertyKind::ObjectProperty(It) => It,

				_ => {
					continue;
				},
			};

			let Key = match &Entry.key {
				PropertyKey::StaticIdentifier(It) => It.name.to_string(),

				_ => {
					continue;
				},
			};

			Members.push(Member {
				Coverage: Coverage::Declared,

				Evidence: Sheet.Record(Entry.span),

				Kind: MemberKind::Property,

				Name: Key,

				Optional: false,

				Parameters: Vec::new(),

				Static: false,

				Type: None,
			});
		}

		Report.Declarations.push(Declaration {
			Evidence: Sheet.Record(Each.span),

			Heritage: Vec::new(),

			Kind: Kind::Variable,

			Members,

			Name,

			Target: None,
		});
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	BindingPattern,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
	VariableDeclaration,
};

use crate::{
	Build::ProxyOf::Fn as ProxyOf,
	Module::Sheet::ModuleSheet as Sheet,
	Record::{
		Coverage::RecordCoverageEnum as Coverage,
		Declaration::RecordDeclaration as Declaration,
		Kind::RecordKindEnum as Kind,
		Member::RecordMember as Member,
		MemberKind::RecordMemberKind as MemberKind,
		Report::RecordReportRow as Report,
	},
};
