//! # CodegenServices::Services::Record::Manifest::Row::QuickInput::QuickInputButtonLike: the authored `QuickInputButtonLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `QuickInputButtonLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `QuickInputButtonLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"QuickInputButtonLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/platform/quickinput/common/quickInput.ts#IQuickInputButton".to_string(),
			Symbol:"".to_string(),
			Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
			Line:Some(835),
			SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\thandle?: number;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\ticonPath?: unknown;".to_string(),

				FactMember:Some("iconPath".to_string()),
			},

			Member {
				TS:"\ticonClass?: string;".to_string(),

				FactMember:Some("iconClass".to_string()),
			},

			Member {
				TS:"\ticonPathDto?: unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\ttooltip?: string;".to_string(),

				FactMember:Some("tooltip".to_string()),
			},

			Member {
				TS:"\tlocation?: number;".to_string(),

				FactMember:Some("location".to_string()),
			},

			Member {
				TS:"\ttoggle?: { checked?: boolean };".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\talwaysVisible?: boolean;".to_string(),

				FactMember:Some("alwaysVisible".to_string()),
			},

			Member {
				TS:"\tsecondary?: boolean;".to_string(),

				FactMember:Some("secondary".to_string()),
			},

			Member {
				TS:"\tlabel?: string;".to_string(),

				FactMember:Some("label".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
