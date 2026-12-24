//! # Oracle::Module::Declarations: record one declaration into the report
//!
//! ## Contract
//!
//! - `Fn(Sheet, Report, It, Interfaces, Classes)`: record one declaration
//!   into the report.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module`; the parent module owns the shared contract.

/// Record one declaration into the report.
pub(crate) fn Fn(
	Sheet:&Sheet,

	Report:&mut Report,

	It:Node,

	Interfaces:&[(&str, &TSInterfaceDeclaration)],

	Classes:&[(&str, &Class)],
) {
	match It {
		Node::Interface(It) => {
			let Name = It.id.name.to_string();

			let mut Heritage:Vec<String> = Vec::new();

			for Each in &It.extends {
				match &Each.type_name {
					TSTypeName::IdentifierReference(Inner) => {
						Heritage.push(Inner.name.to_string());
					},

					_ => {
						Report.Unresolved.push(format!(
							"{}: heritage clause is qualified",
							Name
						));
					},
				}
			}

			let mut Members:Vec<Member> = Vec::new();

			InterfaceMembers(
				Sheet,
				It,
				Interfaces,
				&mut Members,
				&mut Report.Unresolved,
				0,
			);

			Report.Declarations.push(Declaration {
				Evidence:Sheet.Record(It.span),

				Heritage,

				Kind:Kind::Interface,

				Members,

				Name,

				Target:None,
			});
		},

		Node::Class(It) => {
			let Name = match &It.id {
				Some(ID) => ID.name.to_string(),

				None => "default".to_string(),
			};

			let mut Heritage:Vec<String> = Vec::new();

			match &It.heritage {
				Some(Each) => {
					match &Each.expression {
						Expression::Identifier(Inner) => {
							Heritage.push(Inner.name.to_string());
						},

						_ => {
							Report.Unresolved.push(format!(
								"{}: super class is not an identifier",
								Name
							));
						},
					}
				},

				None => {},
			}

			for Each in &It.implements {
				match &Each.expression {
					TSTypeName::IdentifierReference(Inner) => {
						Heritage.push(Inner.name.to_string());
					},

					_ => {
						Report.Unresolved.push(format!(
							"{}: implemented type is qualified",
							Name
						));
					},
				}
			}

			let mut Members:Vec<Member> = Vec::new();

			ClassMembers(
				Sheet,
				It,
				Classes,
				&mut Members,
				&mut Report.Unresolved,
				0,
			);

			// An `implements` clause is an obligation like `extends`: resolve
			// it against the interfaces in this file, or name it.
			for Each in &It.implements {
				let Base = match &Each.expression {
					TSTypeName::IdentifierReference(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						continue;
					},
				};

				let mut Target:Option<&TSInterfaceDeclaration> = None;

				for (Name, Inner) in Interfaces {
					match *Name == Base.as_str() {
						true => {
							Target = Some(*Inner);
						},

						false => {},
					}
				}

				match Target {
					Some(Interface) => {
						let Before = Members.len();

						InterfaceMembers(
							Sheet,
							Interface,
							Interfaces,
							&mut Members,
							&mut Report.Unresolved,
							0,
						);

						for Each in Members.iter_mut().skip(Before) {
							Each.Coverage = Coverage::Inherited;
						}
					},

					None => {
						Report.Unresolved.push(format!(
							"heritage {} not declared in this file",
							Base
						));
					},
				}
			}

			Report.Declarations.push(Declaration {
				Evidence:Sheet.Record(It.span),

				Heritage,

				Kind:Kind::Class,

				Members,

				Name,

				Target:None,
			});
		},

		Node::Enum(It) => {
			Report.Declarations.push(Declaration {
				Evidence:Sheet.Record(It.span),

				Heritage:Vec::new(),

				Kind:Kind::Enum,

				Members:EnumMembers(Sheet, It),

				Name:It.id.name.to_string(),

				Target:None,
			});
		},

		Node::Alias(It) => {
			Report.Declarations.push(Declaration {
				Evidence:Sheet.Record(It.span),

				Heritage:Vec::new(),

				Kind:Kind::TypeAlias,

				Members:Vec::new(),

				Name:It.id.name.to_string(),

				Target:Some(
					Slice(Sheet.Text, It.type_annotation.span()).to_string(),
				),
			});
		},
	}
}

use oxc_ast::ast::{
	Class,
	Expression,
	TSInterfaceDeclaration,
	TSTypeName,
};
use oxc_span::GetSpan;

use crate::Oracle::Build::ClassMembers::Fn as ClassMembers;
use crate::Oracle::Build::EnumMembers::Fn as EnumMembers;
use crate::Oracle::Build::InterfaceMembers::Fn as InterfaceMembers;
use crate::Oracle::Module::Node::Enum as Node;
use crate::Oracle::Module::Sheet::Struct as Sheet;
use crate::Oracle::Record::Coverage::Enum as Coverage;
use crate::Oracle::Record::Declaration::Struct as Declaration;
use crate::Oracle::Record::Kind::Enum as Kind;
use crate::Oracle::Record::Member::Struct as Member;
use crate::Oracle::Record::Report::Struct as Report;
use crate::Oracle::Support::Slice::Fn as Slice;
