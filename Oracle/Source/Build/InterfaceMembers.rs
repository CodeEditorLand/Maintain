//! # Oracle::Build::InterfaceMembers: collect an interface's members
//!
//! ## Contract
//!
//! - `Fn(Sheet, Interface, Declared, Members, Unresolved, Depth)`: collect an
//!   interface's members, then its same-file bases' members.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Build`; the parent module owns the shared contract.

/// Collect an interface's members, then its same-file bases' members.
pub fn Fn(
	Sheet:&Sheet,

	Interface:&TSInterfaceDeclaration,

	Declared:&[(&str, &TSInterfaceDeclaration)],

	Members:&mut Vec<Member>,

	Unresolved:&mut Vec<String>,

	Depth:u32,
) {

	for Each in &Interface.body.body {
		match Each {
			TSSignature::TSMethodSignature(It) => {
				let Name = match &It.key {
					PropertyKey::StaticIdentifier(Inner) => {
						Inner.name.to_string()
					},

					_ => {
						continue;
					},
				};

				Members.push(Member {
					Coverage:Coverage::Declared,

					Evidence:Sheet.Record(It.span),

					Kind:MemberKind::Method,

					Name,

					Optional:It.optional,

					Parameters:Parameters(Sheet, &It.params),

					Static:false,

					Type:It.return_type.as_ref().map(|Each| {
						Slice(Sheet.Text, Each.type_annotation.span())
							.to_string()
					}),
				});
			},

			TSSignature::TSPropertySignature(It) => {
				Members.push(Property(Sheet, It));
			},

			_ => {},
		}
	}

	for Each in &Interface.extends {
		let Base = match &Each.type_name {
			TSTypeName::IdentifierReference(It) => It.name.to_string(),

			_ => {
				continue;
			},
		};

		match Depth >= 8 {
			true => {
				Unresolved
					.push(format!("heritage depth limit reached at {}", Base));

				continue;
			},

			false => {},
		}

		let mut Target:Option<&TSInterfaceDeclaration> = None;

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

				super::InterfaceMembers::Fn(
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
				Unresolved.push(format!(
					"heritage {} not declared in this file",

					Base
				));
			},
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	PropertyKey,
	TSInterfaceDeclaration,
	TSSignature,
	TSTypeName,
};

use Syntactic::TypeScript::Oxc::GetSpan;

use crate::{
	Build::{
		Parameters::Fn as Parameters,
		Property::Fn as Property,
	},
	Module::Sheet::ModuleSheet as Sheet,
	Record::{
		Coverage::RecordCoverageEnum as Coverage,
		Member::RecordMember as Member,
		MemberKind::RecordMemberKind as MemberKind,
	},
	Support::Slice::Fn as Slice,
};
