//! # CodegenServices::Services::Record::Manifest::Row::CelSearchServiceLike: the authored `CelSearchServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelSearchServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelSearchServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelSearchServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `ISearchService` the Sky bridge writes to. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/search/common/search.ts#ISearchService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/search/common/search.ts".to_string(),
			Line:Some(50),
			SourceSHA256:"3bfcbfce5f2827e8739e7f4257bd6ab406ceefa9b6162259108336a9ee7efdc7".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Register a search result provider for `<Scheme>` and `<Type>`. */\n\tregisterSearchResultProvider(\n\t\tScheme: string,\n\n\t\tType: number,\n\n\t\tProvider: unknown,\n\t): { dispose(): void };".to_string(),

				FactMember:Some("registerSearchResultProvider".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
