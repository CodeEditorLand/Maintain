//! # CodegenServices::Services::Record::Manifest::Row::Statusbar::CelStatusbarServiceLike: the authored `CelStatusbarServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelStatusbarServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelStatusbarServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelStatusbarServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IStatusbarService` the Sky bridge writes to. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/statusbar/browser/statusbar.ts#IStatusbarService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/statusbar/browser/statusbar.ts".to_string(),
			Line:Some(17),
			SourceSHA256:"4237db95f7c771035d8fac3a37572909423cc18c4c796d1d00b2c97a0c06c9c3".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Add an entry under `<ID>` and return its accessor. */\n\taddEntry(\n\t\tEntry: unknown,\n\n\t\tID: string,\n\n\t\tAlignment: number,\n\n\t\tPriority?: number,\n\t): CelStatusbarEntryAccessor;".to_string(),

				FactMember:None,
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
