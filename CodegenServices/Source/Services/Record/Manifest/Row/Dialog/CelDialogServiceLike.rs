//! # CodegenServices::Services::Record::Manifest::Row::Dialog::CelDialogServiceLike: the authored `CelDialogServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelDialogServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelDialogServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelDialogServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * The subset of `IDialogService` the Sky bridge calls. `prompt` renders the\n * modal message dialog (`type`, `message`, `detail`, `title`, `buttons`,\n * `cancelButton`); its result is the chosen button's value or `undefined`.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/platform/dialogs/common/dialogs.ts#IDialogService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
			Line:Some(483),
			SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Show a modal prompt and resolve the pressed button's value. */\n\tprompt?: (\n\t\tOptions: Record<string, unknown>,\n\t) => Promise<{ result?: unknown } | unknown>;".to_string(),

				FactMember:Some("prompt".to_string()),
			},

			Member {
				TS:"\t/** Show a confirmation dialog. */\n\tconfirm?: (\n\t\tOptions: Record<string, unknown>,\n\t) => Promise<{ confirmed?: boolean } | unknown>;".to_string(),

				FactMember:Some("confirm".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
