//! # CodegenServices::Services::Record::Manifest::Row::QuickDiff::CelQuickDiffRegistration: the authored `CelQuickDiffRegistration` derived row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelQuickDiffRegistration` derived row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelQuickDiffRegistration` derived manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelQuickDiffRegistration".to_string(),

		Kind:"Derived".to_string(),

		Doc:"/** The disposable returned by `IQuickDiffService.addQuickDiffProvider`. */".to_string(),

		Fact:None,

		Derived:Some(Derived {
			From:vec![
				FactRef {
					Table:"schemas".to_string(),
					ID:"vs/base/common/lifecycle.ts#IDisposable".to_string(),
					Symbol:"".to_string(),
					Module:"vs/base/common/lifecycle.ts".to_string(),
					Line:Some(312),
					SourceSHA256:"02c05f80cd32275085c014b243a7461fa44c509627401cc7fc087f4db27dcc6c".to_string(),
				},
			],

			Why:"Disposable returned by IQuickDiffService.addQuickDiffProvider; Sky only calls dispose().".to_string(),
		}),

		Members:vec![
			Member {
				TS:"\t/** Unregister the provider; absent on a host that returns a bare handle. */\n\tdispose?: () => void;".to_string(),

				FactMember:Some("dispose".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::Derived::RecordDerived as Derived;
use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
