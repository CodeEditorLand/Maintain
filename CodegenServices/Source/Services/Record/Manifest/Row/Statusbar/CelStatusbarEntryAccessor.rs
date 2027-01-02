//! # CodegenServices::Services::Record::Manifest::Row::Statusbar::CelStatusbarEntryAccessor: the authored `CelStatusbarEntryAccessor` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelStatusbarEntryAccessor` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelStatusbarEntryAccessor` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelStatusbarEntryAccessor".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The accessor returned by `IStatusbarService.addEntry`. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/statusbar/browser/statusbar.ts#IStatusbarEntryAccessor".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/statusbar/browser/statusbar.ts".to_string(),
			Line:Some(232),
			SourceSHA256:"4237db95f7c771035d8fac3a37572909423cc18c4c796d1d00b2c97a0c06c9c3".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Replace the entry. */\n\tupdate(Entry: unknown): void;".to_string(),

				FactMember:Some("update".to_string()),
			},

			Member {
				TS:"\t/** Remove the entry. */\n\tdispose(): void;".to_string(),

				FactMember:None,
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
