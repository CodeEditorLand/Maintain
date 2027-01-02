//! # CodegenServices::Services::Record::Manifest::Row::Editor::CelEditorServiceLike: the authored `CelEditorServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelEditorServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelEditorServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelEditorServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IEditorService` the Sky bridge reads. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/editor/common/editorService.ts#IEditorService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/editor/common/editorService.ts".to_string(),
			Line:Some(159),
			SourceSHA256:"7c10e22f0c39ffbfd1bdd765bb5f009e4ed22eecbf7b060b918cd88706d81a86".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Active editor input. */\n\tactiveEditor?: unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Visible editor panes/controls. */\n\tvisibleEditorPanes?: unknown[];".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Open an editor input. */\n\topenEditor?(Input: unknown, Options?: unknown): Promise<unknown>;".to_string(),

				FactMember:Some("openEditor".to_string()),
			},

			Member {
				TS:"\t/** Subscribe to active-editor changes. */\n\tonDidActiveEditorChange?(Callback: (Editor: unknown) => void): {\n\t\tdispose(): void;\n\t};".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Close one editor in its group (vanilla `IEditorService.closeEditor`). */\n\tcloseEditor?(\n\t\tIdentifier: { editor: unknown; groupId: number | string },\n\n\t\tOptions?: { preserveFocus?: boolean; force?: boolean },\n\t): Promise<unknown> | unknown;".to_string(),

				FactMember:Some("closeEditor".to_string()),
			},

			Member {
				TS:"\t/** Close several editors in their groups (vanilla `IEditorService.closeEditors`). */\n\tcloseEditors?(\n\t\tIdentifiers: ReadonlyArray<{\n\t\t\teditor: unknown;\n\n\t\t\tgroupId: number | string;\n\t\t}>,\n\n\t\tOptions?: { preserveFocus?: boolean; force?: boolean },\n\t): Promise<unknown> | unknown;".to_string(),

				FactMember:Some("closeEditors".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
