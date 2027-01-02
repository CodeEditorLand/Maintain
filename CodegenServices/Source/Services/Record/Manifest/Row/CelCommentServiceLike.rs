//! # CodegenServices::Services::Record::Manifest::Row::CelCommentServiceLike: the authored `CelCommentServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelCommentServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelCommentServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelCommentServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `ICommentService` shape the Sky comments bridge writes to. The\n * bridge registers one `ICommentController` per Mountain controller and feeds\n * thread changes through `updateComments` so `commentsModel` (and therefore\n * the Comments viewlet) reflects Mountain state.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/comments/browser/commentService.ts#ICommentService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/comments/browser/commentService.ts".to_string(),
			Line:Some(114),
			SourceSHA256:"29ad7c0ed2027f8c0b7d6941f015c6d30819e03f8102fa7ae10cbcc4dc610323".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tregisterCommentController?(UniqueOwner: string, Control: unknown): void;".to_string(),

				FactMember:Some("registerCommentController".to_string()),
			},

			Member {
				TS:"\tunregisterCommentController?(UniqueOwner?: string): void;".to_string(),

				FactMember:Some("unregisterCommentController".to_string()),
			},

			Member {
				TS:"\tgetCommentController?(UniqueOwner: string): unknown;".to_string(),

				FactMember:Some("getCommentController".to_string()),
			},

			Member {
				TS:"\tupdateComments?(\n\t\tOwnerId: string,\n\n\t\tEvent: {\n\t\t\tadded?: unknown[];\n\n\t\t\tchanged?: unknown[];\n\n\t\t\tpending?: unknown[];\n\n\t\t\tremoved?: unknown[];\n\t\t},\n\t): void;".to_string(),

				FactMember:Some("updateComments".to_string()),
			},

			Member {
				TS:"\tsetDocumentComments?(Resource: unknown, CommentInfos: unknown[]): void;".to_string(),

				FactMember:Some("setDocumentComments".to_string()),
			},

			Member {
				TS:"\tsetWorkspaceComments?(UniqueOwner: string, Threads: unknown[]): void;".to_string(),

				FactMember:Some("setWorkspaceComments".to_string()),
			},

			Member {
				TS:"\tremoveWorkspaceComments?(UniqueOwner: string): void;".to_string(),

				FactMember:Some("removeWorkspaceComments".to_string()),
			},

			Member {
				TS:"\tupdateCommentingRanges?(OwnerId: string, ResourceHints?: unknown): void;".to_string(),

				FactMember:Some("updateCommentingRanges".to_string()),
			},

			Member {
				TS:"\tsetCurrentCommentThread?(Thread: unknown): void;".to_string(),

				FactMember:Some("setCurrentCommentThread".to_string()),
			},

			Member {
				TS:"\tsetActiveEditingCommentThread?(Thread: unknown): void;".to_string(),

				FactMember:Some("setActiveEditingCommentThread".to_string()),
			},

			Member {
				TS:"\tsetActiveCommentAndThread?(\n\t\tUniqueOwner: string,\n\n\t\tCommentInfo: unknown,\n\t): Promise<void> | void;".to_string(),

				FactMember:Some("setActiveCommentAndThread".to_string()),
			},

			Member {
				TS:"\tdisposeCommentThread?(OwnerId: string, ThreadId: string): void;".to_string(),

				FactMember:Some("disposeCommentThread".to_string()),
			},

			Member {
				TS:"\tenableCommenting?(Enable: boolean): void;".to_string(),

				FactMember:Some("enableCommenting".to_string()),
			},

			Member {
				TS:"\treadonly isCommentingEnabled?: boolean;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\treadonly commentsModel?: {\n\t\treadonly resourceCommentThreads?: unknown[];\n\t};".to_string(),

				FactMember:Some("readonly".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
