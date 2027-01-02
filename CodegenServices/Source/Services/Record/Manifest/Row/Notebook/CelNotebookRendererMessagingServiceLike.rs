//! # CodegenServices::Services::Record::Manifest::Row::Notebook::CelNotebookRendererMessagingServiceLike: the authored `CelNotebookRendererMessagingServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelNotebookRendererMessagingServiceLike`
//!   interface row verbatim from `Services.d.ts`: its name, kind, doc, fact
//!   reference, derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelNotebookRendererMessagingServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelNotebookRendererMessagingServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `INotebookRendererMessagingService` shape: `onShouldPostMessage`\n * fires when a notebook renderer posts to its extension (`{ editorId,\n * rendererId, message }`) and `receiveMessage(editorId, rendererId, message)`\n * delivers an extension-to-renderer message.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/notebook/common/notebookRendererMessagingService.ts#INotebookRendererMessagingService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/notebook/common/notebookRendererMessagingService.ts".to_string(),
			Line:Some(12),
			SourceSHA256:"c9b02b6d789fde4f7c5c94b80efa04f9006b7724fd72fe4e977dbd60127ef92e".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tonShouldPostMessage?: (\n\t\tListener: (Event: {\n\t\t\teditorId?: string;\n\n\t\t\trendererId?: string;\n\n\t\t\tmessage?: unknown;\n\t\t}) => void,\n\t) => unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\treceiveMessage?: (\n\t\tEditorId: string,\n\n\t\tRendererId: string,\n\n\t\tMessage: unknown,\n\t) => void;".to_string(),

				FactMember:Some("receiveMessage".to_string()),
			},

			Member {
				TS:"\tprepare?: (RendererId: string) => void;".to_string(),

				FactMember:Some("prepare".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
