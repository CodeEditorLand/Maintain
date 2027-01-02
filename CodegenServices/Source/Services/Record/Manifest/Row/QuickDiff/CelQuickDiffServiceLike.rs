//! # CodegenServices::Services::Record::Manifest::Row::QuickDiff::CelQuickDiffServiceLike: the authored `CelQuickDiffServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelQuickDiffServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelQuickDiffServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelQuickDiffServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IQuickDiffService` the Sky bridge registers providers with. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/scm/common/quickDiff.ts#IQuickDiffService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/scm/common/quickDiff.ts".to_string(),
			Line:Some(104),
			SourceSHA256:"72145b7459dba5639f980136699857ad2f34e5e33ca53816c14effbc14a68cdc".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Register a quick-diff provider; the returned disposable unregisters it. */\n\taddQuickDiffProvider(\n\t\tProvider: CelQuickDiffProviderRegistration,\n\t): CelQuickDiffRegistration | undefined;".to_string(),

				FactMember:Some("addQuickDiffProvider".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
