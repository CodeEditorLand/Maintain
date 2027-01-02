//! # CodegenServices::Services::Record::Manifest::Row::View::CelTreeViewLike: the authored `CelTreeViewLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelTreeViewLike` interface row verbatim
//!   from `Services.d.ts`: its name, kind, doc, fact reference, derivation,
//!   members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelTreeViewLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelTreeViewLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `ITreeView` the Sky bridge reads and writes. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/common/views.ts#ITreeView".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/common/views.ts".to_string(),
			Line:Some(736),
			SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Data provider attached by `InstallTreeView`. */\n\tdataProvider?: unknown;".to_string(),

				FactMember:Some("dataProvider".to_string()),
			},

			Member {
				TS:"\t/** Workbench drag/drop controller attached by `Bridge.ts`. */\n\tdragAndDropController?: CelTreeViewDragAndDropControllerLike;".to_string(),

				FactMember:Some("dragAndDropController".to_string()),
			},

			Member {
				TS:"\t/** Toolbar/selection flags applied from the create payload. */\n\tshowCollapseAllAction?: boolean;".to_string(),

				FactMember:Some("showCollapseAllAction".to_string()),
			},

			Member {
				TS:"\t/** Multi-select flag. */\n\tcanSelectMany?: boolean;".to_string(),

				FactMember:Some("canSelectMany".to_string()),
			},

			Member {
				TS:"\t/** Extension-managed checkbox flag. */\n\tmanuallyManageCheckboxes?: boolean;".to_string(),

				FactMember:Some("manuallyManageCheckboxes".to_string()),
			},

			Member {
				TS:"\t/** View title. */\n\ttitle?: string;".to_string(),

				FactMember:Some("title".to_string()),
			},

			Member {
				TS:"\t/** View description. */\n\tdescription?: string | undefined;".to_string(),

				FactMember:Some("description".to_string()),
			},

			Member {
				TS:"\t/** Empty-state message. */\n\tmessage?: unknown;".to_string(),

				FactMember:Some("message".to_string()),
			},

			Member {
				TS:"\t/** Re-render the view. */\n\trefresh?(\n\t\tTreeItems?: readonly unknown[],\n\n\t\tCheckboxesChanged?: readonly unknown[],\n\t): Promise<void>;".to_string(),

				FactMember:Some("refresh".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
