//! # CodegenServices::Services::Record::Manifest::Row::Notebook::CelNotebookServiceLike: the authored `CelNotebookServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelNotebookServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelNotebookServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelNotebookServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `INotebookService` shape: the workbench notebook document registry.\n * Sky's notebook bridge reads existing models (`getNotebookTextModel(s)`) and\n * contributed types; `createNotebookTextModel` / `registerNotebookSerializer`\n * are optional because they require a serializer for the view type.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/notebook/common/notebookService.ts#INotebookService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/notebook/common/notebookService.ts".to_string(),
			Line:Some(54),
			SourceSHA256:"3a1175baad0e7bcd0c1f8fb82f1e3a611941b6ceef6260a9ce546bc0506c896e".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tgetNotebookTextModel?: (Uri: unknown) => unknown;".to_string(),

				FactMember:Some("getNotebookTextModel".to_string()),
			},

			Member {
				TS:"\tgetNotebookTextModels?: () => unknown[];".to_string(),

				FactMember:Some("getNotebookTextModels".to_string()),
			},

			Member {
				TS:"\tcreateNotebookTextModel?: (\n\t\tViewType: string,\n\n\t\tUri: unknown,\n\n\t\tStream?: unknown,\n\t) => Promise<unknown>;".to_string(),

				FactMember:Some("createNotebookTextModel".to_string()),
			},

			Member {
				TS:"\tgetContributedNotebookType?: (ViewType: string) => unknown;".to_string(),

				FactMember:Some("getContributedNotebookType".to_string()),
			},

			Member {
				TS:"\tgetContributedNotebookTypes?: (Resource?: unknown) => unknown[];".to_string(),

				FactMember:Some("getContributedNotebookTypes".to_string()),
			},

			Member {
				TS:"\tregisterNotebookSerializer?: (\n\t\tViewType: string,\n\n\t\tExtensionData: unknown,\n\n\t\tSerializer: unknown,\n\t) => { dispose?: () => void };".to_string(),

				FactMember:Some("registerNotebookSerializer".to_string()),
			},

			Member {
				TS:"\tonDidAddNotebookDocument?: (Listener: (Model: unknown) => void) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidRemoveNotebookDocument?: (\n\t\tListener: (Model: unknown) => void,\n\t) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
