//! # CodegenServices::Services::Record::Manifest::Row::QuickInput::QuickPickOptions: the authored `QuickPickOptions` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `QuickPickOptions` interface row verbatim
//!   from `Services.d.ts`: its name, kind, doc, fact reference, derivation,
//!   members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `QuickPickOptions` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"QuickPickOptions".to_string(),

		Kind:"Interface".to_string(),

		Doc:"".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vscode-dts/vscode.d.ts#QuickPickOptions".to_string(),
			Symbol:"".to_string(),
			Module:"vscode-dts/vscode.d.ts".to_string(),
			Line:Some(1992),
			SourceSHA256:"955705b843fa067b0c038768eff26b6672b0f0672212c304bd74145ad3b065a7".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tPlaceHolder?: string;".to_string(),

				FactMember:Some("placeHolder".to_string()),
			},

			Member {
				TS:"\tplaceHolder?: string;".to_string(),

				FactMember:Some("placeHolder".to_string()),
			},

			Member {
				TS:"\tPlaceholder?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tTitle?: string;".to_string(),

				FactMember:Some("title".to_string()),
			},

			Member {
				TS:"\ttitle?: string;".to_string(),

				FactMember:Some("title".to_string()),
			},

			Member {
				TS:"\tStep?: number;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tstep?: number;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tTotalSteps?: number;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\ttotalSteps?: number;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tMatchOnDescription?: boolean;".to_string(),

				FactMember:Some("matchOnDescription".to_string()),
			},

			Member {
				TS:"\tmatchOnDescription?: boolean;".to_string(),

				FactMember:Some("matchOnDescription".to_string()),
			},

			Member {
				TS:"\tMatchOnDetail?: boolean;".to_string(),

				FactMember:Some("matchOnDetail".to_string()),
			},

			Member {
				TS:"\tmatchOnDetail?: boolean;".to_string(),

				FactMember:Some("matchOnDetail".to_string()),
			},

			Member {
				TS:"\tCanPickMany?: boolean;".to_string(),

				FactMember:Some("canPickMany".to_string()),
			},

			Member {
				TS:"\tcanPickMany?: boolean;".to_string(),

				FactMember:Some("canPickMany".to_string()),
			},

			Member {
				TS:"\tIgnoreFocusOut?: boolean;".to_string(),

				FactMember:Some("ignoreFocusOut".to_string()),
			},

			Member {
				TS:"\tignoreFocusOut?: boolean;".to_string(),

				FactMember:Some("ignoreFocusOut".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
