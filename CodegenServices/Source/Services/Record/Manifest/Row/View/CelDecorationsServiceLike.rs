//! # CodegenServices::Services::Record::Manifest::Row::View::CelDecorationsServiceLike: the authored `CelDecorationsServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelDecorationsServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelDecorationsServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelDecorationsServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IDecorationsService` the Sky bridge probes. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/decorations/common/decorations.ts#IDecorationsService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/decorations/common/decorations.ts".to_string(),
			Line:Some(72),
			SourceSHA256:"1e4e724e7ac87a549c6d1a6b3e0d36a202faa7360551f5d9728ff12cdb4f34fb".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Register a resource decoration provider. */\n\tregisterDecorationsProvider?(Provider: unknown): { dispose(): void };".to_string(),

				FactMember:Some("registerDecorationsProvider".to_string()),
			},

			Member {
				TS:"\t/** Return the decoration for `<URI>`. */\n\tgetDecoration?(URI: unknown): unknown;".to_string(),

				FactMember:Some("getDecoration".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
