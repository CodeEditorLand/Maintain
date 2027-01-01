//! # Oracle::Build::Property: one interface property signature as a member
//!
//! ## Contract
//!
//! - `Fn(Sheet:&Sheet, Signature:&TSPropertySignature) -> Member`: one
//!   interface property signature as a member.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Build`; the parent module owns the shared contract.

/// One interface property signature as a member.
pub fn Fn(Sheet:&Sheet, Signature:&TSPropertySignature) -> Member {

	let Name = match &Signature.key {
		PropertyKey::StaticIdentifier(It) => It.name.to_string(),

		_ => Slice(Sheet.Text, Signature.key.span()).to_string(),
	};

	Member {
		Coverage:Coverage::Declared,

		Evidence:Sheet.Record(Signature.span),

		Kind:MemberKind::Property,

		Name,

		Optional:Signature.optional,

		Parameters:Vec::new(),

		Static:false,

		Type:Signature.type_annotation.as_ref().map(|Each| {
			Slice(Sheet.Text, Each.type_annotation.span()).to_string()
		}),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	PropertyKey,
	TSPropertySignature,
};

use Syntactic::TypeScript::Oxc::GetSpan;

use crate::{
	Module::Sheet::ModuleSheet as Sheet,
	Record::{
		Coverage::RecordCoverageEnum as Coverage,
		Member::RecordMember as Member,
		MemberKind::RecordMemberKind as MemberKind,
	},
	Support::Slice::Fn as Slice,
};
