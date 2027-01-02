//! # CodegenServices::Services::Record::Manifest::Row::QuickDiff::CelQuickDiffProviderRegistration: the authored `CelQuickDiffProviderRegistration` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelQuickDiffProviderRegistration`
//!   interface row verbatim from `Services.d.ts`: its name, kind, doc, fact
//!   reference, derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelQuickDiffProviderRegistration` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelQuickDiffProviderRegistration".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The quick-diff provider shape registered with `IQuickDiffService`. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/scm/common/quickDiff.ts#QuickDiffProvider".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/scm/common/quickDiff.ts".to_string(),
			Line:Some(71),
			SourceSHA256:"72145b7459dba5639f980136699857ad2f34e5e33ca53816c14effbc14a68cdc".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tid: string;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tlabel: string;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\trootUri: unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tkind?: string;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tselector?: unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tgetOriginalResource: (Uri: unknown) => unknown;".to_string(),

				FactMember:Some("getOriginalResource".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
