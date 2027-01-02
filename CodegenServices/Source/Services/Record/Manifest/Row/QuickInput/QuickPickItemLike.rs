//! # CodegenServices::Services::Record::Manifest::Row::QuickInput::QuickPickItemLike: the authored `QuickPickItemLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `QuickPickItemLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `QuickPickItemLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"QuickPickItemLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/platform/quickinput/common/quickInput.ts#IQuickPickItem".to_string(),
			Symbol:"".to_string(),
			Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
			Line:Some(72),
			SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tlabel: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\thandle?: number;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\ttype?: \"separator\" | \"item\";".to_string(),

				FactMember:Some("type".to_string()),
			},

			Member {
				TS:"\tdescription?: unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tdetail?: unknown;".to_string(),

				FactMember:Some("detail".to_string()),
			},

			Member {
				TS:"\tpicked?: boolean;".to_string(),

				FactMember:Some("picked".to_string()),
			},

			Member {
				TS:"\talwaysShow?: boolean;".to_string(),

				FactMember:Some("alwaysShow".to_string()),
			},

			Member {
				TS:"\ticonPath?: unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\ticonClass?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\ticonPathDto?: unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tresourceUri?: unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\ttooltip?: unknown;".to_string(),

				FactMember:Some("tooltip".to_string()),
			},

			Member {
				TS:"\tbuttons?: QuickInputButtonLike[];".to_string(),

				FactMember:None,
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
