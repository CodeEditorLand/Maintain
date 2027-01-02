//! # CodegenServices::Services::Record::Manifest::Row::View::CelViewsServiceLike: the authored `CelViewsServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelViewsServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelViewsServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelViewsServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IViewsService` the Sky bridge reads. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/views/common/viewsService.ts#IViewsService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/views/common/viewsService.ts".to_string(),
			Line:Some(13),
			SourceSHA256:"5260146f5064ed2b747ffaf68ec234de48562539ab28c99e365b6698f67d8033".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Open (and optionally focus) a view. */\n\topenView?(ID: string, Focus?: boolean): Promise<unknown> | unknown;".to_string(),

				FactMember:Some("openView".to_string()),
			},

			Member {
				TS:"\t/** Whether a view is visible. */\n\tisViewVisible?(ID: string): boolean;".to_string(),

				FactMember:Some("isViewVisible".to_string()),
			},

			Member {
				TS:"\t/** Return the active view with `<ID>`. */\n\tgetActiveViewWithId?(ID: string): unknown;".to_string(),

				FactMember:Some("getActiveViewWithId".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
