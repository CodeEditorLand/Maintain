//! # CodegenServices::Services::Record::Manifest::Row::Editor::CelEditorGroupsServiceLike: the authored `CelEditorGroupsServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelEditorGroupsServiceLike` interface
//!   row verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelEditorGroupsServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelEditorGroupsServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * The subset of `IEditorGroupsService` the Sky bridge reads and closes\n * through. `groups`/`activeGroup` drive the tab snapshot; `group.closeEditors`\n * and `group.closeAllEditors` are the workbench tab close service used by\n * `InstallEditorOperations`' tab-close handlers, and `removeGroup` drops a\n * group after `closeAllEditors` empties it.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/editor/common/editorGroupsService.ts#IEditorGroupsService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/editor/common/editorGroupsService.ts".to_string(),
			Line:Some(871),
			SourceSHA256:"ce45e96dbad1db272f67fd448dda4dd2cf2b4cb6e8c2123659fc61688aa4fadd".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Live groups in the main editor part, in display order. */\n\treadonly groups?: ReadonlyArray<CelEditorGroupLike>;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** The focused group. */\n\treadonly activeGroup?: CelEditorGroupLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Resolve a group by numeric id. */\n\tgetGroup?(Identifier: number): CelEditorGroupLike | undefined;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Groups in the requested order (vanilla `GroupsOrder`). */\n\tgetGroups?(Order?: number): ReadonlyArray<CelEditorGroupLike>;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Drop a group (the workbench keeps the last root group). */\n\tremoveGroup?(Group: CelEditorGroupLike | number): void;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Subscribe to active-group changes. */\n\tonDidChangeActiveGroup?(\n\t\tCallback: (Group: CelEditorGroupLike) => void,\n\t): unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Subscribe to group additions. */\n\tonDidAddGroup?(Callback: (Group: CelEditorGroupLike) => void): unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Subscribe to group removals. */\n\tonDidRemoveGroup?(Callback: (Group: CelEditorGroupLike) => void): unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Subscribe to editor close events (`onDidCloseEditor`). */\n\tonDidCloseEditor?(Callback: (Event: unknown) => void): unknown;".to_string(),

				FactMember:None,
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
