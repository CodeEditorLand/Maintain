//! # CodegenServices::Services::Record::Manifest::Row::Editor::CelEditorGroupLike: the authored `CelEditorGroupLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelEditorGroupLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelEditorGroupLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelEditorGroupLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IEditorGroup` the Sky bridge reads and closes through. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/editor/common/editorGroupsService.ts#IEditorGroup".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/editor/common/editorGroupsService.ts".to_string(),
			Line:Some(997),
			SourceSHA256:"ce45e96dbad1db272f67fd448dda4dd2cf2b4cb6e8c2123659fc61688aa4fadd".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Numeric group id. */\n\treadonly id?: number;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** 0-based group index in the editor part. */\n\treadonly index?: number;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Open editors (tabs) in display order. */\n\treadonly editors?: ReadonlyArray<unknown>;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Number of open editors. */\n\treadonly count?: number;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Whether the group has no open editors. */\n\treadonly isEmpty?: boolean;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** The active editor input. */\n\treadonly activeEditor?: unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Whether `Editor` is the active editor of this group. */\n\tisActive?(Editor: unknown): boolean;".to_string(),

				FactMember:Some("isActive".to_string()),
			},

			Member {
				TS:"\t/** Whether the tab at `Index` is sticky (pinned). */\n\tisSticky?(Index: number): boolean;".to_string(),

				FactMember:Some("isSticky".to_string()),
			},

			Member {
				TS:"\t/** Whether the tab at `Index` is pinned (preview flag). */\n\tisPinned?(Index: number): boolean;".to_string(),

				FactMember:Some("isPinned".to_string()),
			},

			Member {
				TS:"\t/** Close the given editors in this group. */\n\tcloseEditors?(\n\t\tEditors: unknown[],\n\n\t\tOptions?: { preserveFocus?: boolean; force?: boolean },\n\t): Promise<boolean> | boolean;".to_string(),

				FactMember:Some("closeEditors".to_string()),
			},

			Member {
				TS:"\t/** Close one editor in this group. */\n\tcloseEditor?(\n\t\tEditor?: unknown,\n\n\t\tOptions?: { preserveFocus?: boolean; force?: boolean },\n\t): Promise<boolean> | boolean;".to_string(),

				FactMember:Some("closeEditor".to_string()),
			},

			Member {
				TS:"\t/** Close every editor in this group. */\n\tcloseAllEditors?(\n\t\tOptions?: Record<string, unknown>,\n\t): Promise<boolean> | boolean;".to_string(),

				FactMember:Some("closeAllEditors".to_string()),
			},

			Member {
				TS:"\t/** Subscribe to group-model changes (tab open/close/move/active). */\n\tonDidModelChange?(Callback: (Event: unknown) => void): unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Subscribe to moves between groups. */\n\tonDidMoveEditor?(Callback: (Event: unknown) => void): unknown;".to_string(),

				FactMember:None,
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
