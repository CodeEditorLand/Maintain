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
pub(crate) fn Fn(Sheet:&Sheet, Signature:&TSPropertySignature) -> Member {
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

use oxc_ast::ast::{PropertyKey, TSPropertySignature};
use oxc_span::GetSpan;

use crate::Oracle::Module::Sheet::Struct as Sheet;
use crate::Oracle::Record::Coverage::Enum as Coverage;
use crate::Oracle::Record::Member::Struct as Member;
use crate::Oracle::Record::MemberKind::Enum as MemberKind;
use crate::Oracle::Support::Slice::Fn as Slice;
