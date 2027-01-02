//! # CodegenServices::Services::Record::Manifest::Row::Notebook::CelNotebookEditorServiceLike: the authored `CelNotebookEditorServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelNotebookEditorServiceLike` interface
//!   row verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelNotebookEditorServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelNotebookEditorServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `INotebookEditorService` shape: the live workbench notebook editor\n * widgets. `listNotebookEditors()` yields editors whose `getId()` and\n * `getViewModel().notebookDocument.uri` identify the editor/URI pair Sky\n * reports to the extension host.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/notebook/browser/services/notebookEditorService.ts#INotebookEditorService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/notebook/browser/services/notebookEditorService.ts".to_string(),
			Line:Some(21),
			SourceSHA256:"39f0ed62ed3373be60f65250463da151a90791d4f09096bc978554910c12b5ec".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tlistNotebookEditors?: () => CelNotebookEditorWidgetLike[];".to_string(),

				FactMember:Some("listNotebookEditors".to_string()),
			},

			Member {
				TS:"\tgetNotebookEditor?: (\n\t\tEditorId: string,\n\t) => CelNotebookEditorWidgetLike | undefined;".to_string(),

				FactMember:Some("getNotebookEditor".to_string()),
			},

			Member {
				TS:"\tonDidAddNotebookEditor?: (\n\t\tListener: (Editor: CelNotebookEditorWidgetLike) => void,\n\t) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\tonDidRemoveNotebookEditor?: (\n\t\tListener: (Editor: CelNotebookEditorWidgetLike) => void,\n\t) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
