//! # CodegenServices::Services::Record::Manifest::Row::Dialog::CelFileDialogServiceLike: the authored `CelFileDialogServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelFileDialogServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelFileDialogServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelFileDialogServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * The subset of `IFileDialogService` the Sky bridge calls. Both methods take\n * the workbench `IOpenDialogOptions`/`ISaveDialogOptions` shape\n * (`title`, `defaultUri`, `filters`, `canSelectFiles`, `canSelectFolders`,\n * `canSelectMany`, `openLabel`/`saveLabel`) and resolve to `URI` objects, so\n * Sky converts the result back to filesystem path strings for Mountain.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/platform/dialogs/common/dialogs.ts#IFileDialogService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
			Line:Some(550),
			SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Show the workbench open dialog; `undefined` when cancelled. */\n\tshowOpenDialog?: (\n\t\tOptions: Record<string, unknown>,\n\t) => Promise<unknown[] | undefined>;".to_string(),

				FactMember:Some("showOpenDialog".to_string()),
			},

			Member {
				TS:"\t/** Show the workbench save dialog; `undefined` when cancelled. */\n\tshowSaveDialog?: (\n\t\tOptions: Record<string, unknown>,\n\t) => Promise<unknown | undefined>;".to_string(),

				FactMember:Some("showSaveDialog".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
