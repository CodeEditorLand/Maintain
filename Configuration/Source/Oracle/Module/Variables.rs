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
pub(crate) fn Fn(
	Sheet:&Sheet,
	Report:&mut Report,
	Statement:&VariableDeclaration,
) {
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

		let mut Members:Vec<Member> = Vec::new();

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
				Coverage:Coverage::Declared,

				Evidence:Sheet.Record(Entry.span),

				Kind:MemberKind::Property,

				Name:Key,

				Optional:false,

				Parameters:Vec::new(),

				Static:false,

				Type:None,
			});
		}

		Report.Declarations.push(Declaration {
			Evidence:Sheet.Record(Each.span),

			Heritage:Vec::new(),

			Kind:Kind::Variable,

			Members,

			Name,

			Target:None,
		});
	}
}

use oxc_ast::ast::{
	BindingPattern,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
	VariableDeclaration,
};
use oxc_span::GetSpan;

use crate::Oracle::Build::ProxyOf::Fn as ProxyOf;
use crate::Oracle::Module::Sheet::Struct as Sheet;
use crate::Oracle::Record::Coverage::Enum as Coverage;
use crate::Oracle::Record::Declaration::Struct as Declaration;
use crate::Oracle::Record::Kind::Enum as Kind;
use crate::Oracle::Record::Member::Struct as Member;
use crate::Oracle::Record::MemberKind::Enum as MemberKind;
use crate::Oracle::Record::Report::Struct as Report;
