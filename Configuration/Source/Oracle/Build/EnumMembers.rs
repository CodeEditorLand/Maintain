//! # Oracle::Build::EnumMembers: collect an enum's members
//!
//! ## Contract
//!
//! - `Fn(Sheet:&Sheet, Enum:&TSEnumDeclaration) -> Vec<Member>`: collect an
//!   enum's members.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Build`; the parent module owns the shared contract.

use oxc_ast::ast::{TSEnumDeclaration, TSEnumMemberName};
use oxc_span::GetSpan;

use crate::Oracle::Module::Sheet::Struct as Sheet;
use crate::Oracle::Record::Coverage::Enum as Coverage;
use crate::Oracle::Record::Member::Struct as Member;
use crate::Oracle::Record::MemberKind::Enum as MemberKind;
use crate::Oracle::Support::Slice::Fn as Slice;

/// Collect an enum's members.
pub(crate) fn Fn(Sheet:&Sheet, Enum:&TSEnumDeclaration) -> Vec<Member> {
	let mut Members:Vec<Member> = Vec::new();

	for Each in &Enum.body.members {
		let Name = match &Each.id {
			TSEnumMemberName::Identifier(It) => It.name.to_string(),

			TSEnumMemberName::String(It) => {
				It.value.as_str().unwrap_or("").to_string()
			},

			_ => {
				continue;
			},
		};

		Members.push(Member {
			Coverage:Coverage::Declared,

			Evidence:Sheet.Record(Each.span),

			Kind:MemberKind::EnumMember,

			Name,

			Optional:false,

			Parameters:Vec::new(),

			Static:false,

			Type:Each
				.initializer
				.as_ref()
				.map(|It| Slice(Sheet.Text, It.span()).to_string()),
		});
	}

	Members
}
