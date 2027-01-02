//! # CodegenServices::Services::Record::Manifest::Row::Notebook::CelNotebookEditorWidgetLike: the authored `CelNotebookEditorWidgetLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelNotebookEditorWidgetLike` interface
//!   row verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelNotebookEditorWidgetLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelNotebookEditorWidgetLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** Minimal notebook editor widget shape used by the Sky notebook bridge. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/notebook/browser/notebookBrowser.ts#INotebookEditor".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/notebook/browser/notebookBrowser.ts".to_string(),
			Line:Some(514),
			SourceSHA256:"b5dfe7574467b9283252ac1c80ef2c9e994bbc2e153c8cf0cec6438719b2f854".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tgetId?: () => string;".to_string(),

				FactMember:Some("getId".to_string()),
			},

			Member {
				TS:"\tgetViewModel?: () => {\n\t\tnotebookDocument?: { uri?: unknown };\n\t};".to_string(),

				FactMember:Some("getViewModel".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
