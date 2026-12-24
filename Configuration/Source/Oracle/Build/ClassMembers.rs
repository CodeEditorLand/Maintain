//! # Oracle::Build::ClassMembers: collect a class's members
//!
//! ## Contract
//!
//! - `Fn(Sheet, Class, Declared, Members, Unresolved, Depth)`: collect a
//!   class's members, then its same-file bases' members.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Build`; the parent module owns the shared contract.

/// Collect a class's members, then its same-file bases' members.
pub(crate) fn Fn(
	Sheet:&Sheet,

	Class:&Class,

	Declared:&[(&str, &Class)],

	Members:&mut Vec<Member>,

	Unresolved:&mut Vec<String>,

	Depth:u32,
) {
	for Each in &Class.body.body {
		match Each {
			ClassElement::MethodDefinition(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						Unresolved.push(
							"class method with a computed name".to_string(),
						);

						continue;
					},
				};

				let Kind = match It.kind {
					MethodDefinitionKind::Constructor => {
						MemberKind::Constructor
					},

					_ => MemberKind::Method,
				};

				Members.push(Member {
					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),

					Kind,

					Name,

					Optional:It.optional,

					Parameters:Parameters(Sheet, &It.value.params),

					Static:It.r#static,

					Type:It.value.return_type.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),
				});
			},

			ClassElement::PropertyDefinition(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						Unresolved.push(
							"class property with a computed name".to_string(),
						);

						continue;
					},
				};

				Members.push(Member {
					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),

					Kind:MemberKind::Property,

					Name,

					Optional:It.optional,

					Parameters:Vec::new(),

					Static:It.r#static,

					Type:It.type_annotation.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),
				});
			},

			_ => {},
		}
	}

	match Depth >= 8 {
		true => {
			return;
		},

		false => {},
	}

	let Base = match &Class.heritage {
		Some(Each) => {
			match &Each.expression {
				Expression::Identifier(Inner) => Inner.name.to_string(),

				_ => {
					return;
				},
			}
		},

		None => {
			return;
		},
	};

	let mut Target:Option<&Class> = None;

	for (Name, Inner) in Declared {
		match *Name == Base.as_str() {
			true => {
				Target = Some(*Inner);
			},

			false => {},
		}
	}

	match Target {
		Some(It) => {
			let Before = Members.len();

			super::ClassMembers::Fn(
				Sheet,
				It,
				Declared,
				Members,
				Unresolved,
				Depth + 1,
			);

			for Each in Members.iter_mut().skip(Before) {
				Each.Coverage = Coverage::Inherited;
			}
		},

		None => {
			Unresolved
				.push(format!("heritage {} not declared in this file", Base));
		},
	}
}

use oxc_ast::ast::{
	Class,
	ClassElement,
	Expression,
	MethodDefinitionKind,
	PropertyKey,
};
use oxc_span::GetSpan;

use crate::Oracle::Build::Parameters::Fn as Parameters;
use crate::Oracle::Module::Sheet::Struct as Sheet;
use crate::Oracle::Record::Coverage::Enum as Coverage;
use crate::Oracle::Record::Member::Struct as Member;
use crate::Oracle::Record::MemberKind::Enum as MemberKind;
use crate::Oracle::Support::Slice::Fn as Slice;
