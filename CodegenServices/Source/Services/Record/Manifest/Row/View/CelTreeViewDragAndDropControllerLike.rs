//! # CodegenServices::Services::Record::Manifest::Row::View::CelTreeViewDragAndDropControllerLike: the authored `CelTreeViewDragAndDropControllerLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelTreeViewDragAndDropControllerLike`
//!   interface row verbatim from `Services.d.ts`: its name, kind, doc, fact
//!   reference, derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelTreeViewDragAndDropControllerLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelTreeViewDragAndDropControllerLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `ITreeViewDragAndDropController` the Sky bridge attaches. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/common/views.ts#ITreeViewDragAndDropController".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/common/views.ts".to_string(),
			Line:Some(964),
			SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Mime types accepted on drop. */\n\treadonly dropMimeTypes: string[];".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Mime types provided on drag. */\n\treadonly dragMimeTypes: string[];".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Ask Cocoon for the drag payload. */\n\thandleDrag?(\n\t\tHandles: string[],\n\n\t\tOperationUuid: string,\n\n\t\tToken: unknown,\n\t): Promise<unknown>;".to_string(),

				FactMember:Some("handleDrag".to_string()),
			},

			Member {
				TS:"\t/** Tell Cocoon the drag operation ended. */\n\thandleDragEnd?(OperationUuid: string): void;".to_string(),

				FactMember:Some("handleDragEnd".to_string()),
			},

			Member {
				TS:"\t/** Forward a drop to Cocoon. */\n\thandleDrop?(\n\t\tTransfer: unknown,\n\n\t\tTarget: { handle?: string } | undefined,\n\n\t\tToken: unknown,\n\n\t\tOperationUuid?: string,\n\n\t\tSourceTreeId?: string,\n\n\t\tSourceTreeItemHandles?: string[],\n\t): Promise<void>;".to_string(),

				FactMember:Some("handleDrop".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
