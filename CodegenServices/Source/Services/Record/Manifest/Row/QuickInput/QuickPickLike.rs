//! # CodegenServices::Services::Record::Manifest::Row::QuickInput::QuickPickLike: the authored `QuickPickLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `QuickPickLike` interface row verbatim
//!   from `Services.d.ts`: its name, kind, doc, fact reference, derivation,
//!   members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `QuickPickLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"QuickPickLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/platform/quickinput/common/quickInput.ts#IQuickPick".to_string(),
			Symbol:"".to_string(),
			Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
			Line:Some(524),
			SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tplaceholder?: string;".to_string(),

				FactMember:Some("placeholder".to_string()),
			},

			Member {
				TS:"\tprompt?: string;".to_string(),

				FactMember:Some("prompt".to_string()),
			},

			Member {
				TS:"\ttitle?: string;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tstep?: number;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\ttotalSteps?: number;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tmatchOnDescription?: boolean;".to_string(),

				FactMember:Some("matchOnDescription".to_string()),
			},

			Member {
				TS:"\tmatchOnDetail?: boolean;".to_string(),

				FactMember:Some("matchOnDetail".to_string()),
			},

			Member {
				TS:"\tsortByLabel?: boolean;".to_string(),

				FactMember:Some("sortByLabel".to_string()),
			},

			Member {
				TS:"\tcanSelectMany?: boolean;".to_string(),

				FactMember:Some("canSelectMany".to_string()),
			},

			Member {
				TS:"\tignoreFocusOut?: boolean;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tbusy?: boolean;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tvalue?: string;".to_string(),

				FactMember:Some("value".to_string()),
			},

			Member {
				TS:"\tvalueSelection?: [number, number];".to_string(),

				FactMember:Some("valueSelection".to_string()),
			},

			Member {
				TS:"\tseverity?: number;".to_string(),

				FactMember:Some("severity".to_string()),
			},

			Member {
				TS:"\tvalidationMessage?: string | { content: string; severity?: number };".to_string(),

				FactMember:Some("validationMessage".to_string()),
			},

			Member {
				TS:"\tbuttons?: QuickInputButtonLike[];".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\titems: QuickPickItemLike[];".to_string(),

				FactMember:Some("items".to_string()),
			},

			Member {
				TS:"\tactiveItems?: QuickPickItemLike[];".to_string(),

				FactMember:Some("activeItems".to_string()),
			},

			Member {
				TS:"\tselectedItems: QuickPickItemLike[];".to_string(),

				FactMember:Some("selectedItems".to_string()),
			},

			Member {
				TS:"\tdispose: () => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidAccept: (Callback: () => void) => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidHide: (Callback: () => void) => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidChangeValue?: (Callback: (Value: string) => void) => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidTriggerButton?: (Callback: (Button: any) => void) => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidChangeActive?: (\n\t\tCallback: (Items: QuickPickItemLike[]) => void,\n\t) => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidChangeSelection?: (\n\t\tCallback: (Items: QuickPickItemLike[]) => void,\n\t) => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidTriggerItemButton?: (\n\t\tCallback: (Event: {\n\t\t\titem: QuickPickItemLike;\n\n\t\t\tbutton: QuickInputButtonLike;\n\t\t}) => void,\n\t) => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\thide?: () => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tshow: () => void;".to_string(),

				FactMember:Some("readonly".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
