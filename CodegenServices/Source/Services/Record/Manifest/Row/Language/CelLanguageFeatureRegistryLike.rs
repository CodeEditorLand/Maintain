//! # CodegenServices::Services::Record::Manifest::Row::Language::CelLanguageFeatureRegistryLike: the authored `CelLanguageFeatureRegistryLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelLanguageFeatureRegistryLike`
//!   interface row verbatim from `Services.d.ts`: its name, kind, doc, fact
//!   reference, derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelLanguageFeatureRegistryLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelLanguageFeatureRegistryLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of VS Code's `LanguageFeatureRegistry` the Sky bridge writes to. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
			Symbol:"".to_string(),
			Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
			Line:Some(56),
			SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Register a provider for `<Selector>`; the returned disposable unregisters it. */\n\tregister(\n\t\tSelector: { exclusive?: boolean; language?: string },\n\n\t\tProvider: unknown,\n\t): { dispose(): void };".to_string(),

				FactMember:Some("register".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
