//! # CodegenServices::Services::Record::Manifest::Row::Language::CelLanguageFeaturesServiceLike: the authored `CelLanguageFeaturesServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelLanguageFeaturesServiceLike`
//!   interface row verbatim from `Services.d.ts`: its name, kind, doc, fact
//!   reference, derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelLanguageFeaturesServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelLanguageFeaturesServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * The subset of `ILanguageFeaturesService` the Sky bridge registers providers\n * on. Each field is a `LanguageFeatureRegistry` keyed by the workbench's\n * provider registry name; `InstallLanguageFeatures` registers wildcard\n * providers on the ones present.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/editor/common/services/languageFeatures.ts#ILanguageFeaturesService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/editor/common/services/languageFeatures.ts".to_string(),
			Line:Some(12),
			SourceSHA256:"5844acc736bedea1258aa19a8a45636f80a075c824d61fa3fccc6d2dc03bc4c0".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Completion provider registry. */\n\tcompletionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Hover provider registry. */\n\thoverProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Signature-help provider registry. */\n\tsignatureHelpProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Definition provider registry. */\n\tdefinitionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Type-definition provider registry. */\n\ttypeDefinitionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Implementation provider registry. */\n\timplementationProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Reference provider registry. */\n\treferenceProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Document-highlight provider registry. */\n\tdocumentHighlightProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Document-symbol provider registry. */\n\tdocumentSymbolProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Code-action provider registry. */\n\tcodeActionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Code-lens provider registry. */\n\tcodeLensProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Whole-document formatting provider registry. */\n\tdocumentFormattingEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Range-formatting provider registry. */\n\tdocumentRangeFormattingEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** On-type formatting provider registry. */\n\tonTypeFormattingEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Rename provider registry. */\n\trenameProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Document-link provider registry. */\n\tlinkProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Color provider registry. */\n\tcolorProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Folding-range provider registry. */\n\tfoldingRangeProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Declaration provider registry. */\n\tdeclarationProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Selection-range provider registry. */\n\tselectionRangeProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Inlay-hint provider registry. */\n\tinlayHintsProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Full-document semantic-token provider registry. */\n\tdocumentSemanticTokensProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Range semantic-token provider registry. */\n\tdocumentRangeSemanticTokensProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Linked-editing-range provider registry. */\n\tlinkedEditingRangeProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Evaluatable-expression provider registry. */\n\tevaluatableExpressionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Inline-values provider registry. */\n\tinlineValuesProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Document-paste-edit provider registry. */\n\tdocumentPasteEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Document-drop-edit provider registry. */\n\tdocumentDropEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Inline-completion provider registry. */\n\tinlineCompletionsProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Multi-document-highlight provider registry. */\n\tmultiDocumentHighlightProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** New-symbol-names provider registry. */\n\tnewSymbolNamesProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Structural-diff provider registry. */\n\tstructuralDiffProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/**\n\t * Call-hierarchy provider registry (published by `CELExposeAccessor` on\n\t * the service instance; `| undefined` makes the optional value explicit).\n\t */\n\tcallHierarchyProvider?: CelLanguageFeatureRegistryLike | undefined;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/**\n\t * Type-hierarchy provider registry (published by `CELExposeAccessor` on\n\t * the service instance; `| undefined` makes the optional value explicit).\n\t */\n\ttypeHierarchyProvider?: CelLanguageFeatureRegistryLike | undefined;".to_string(),

				FactMember:Some("readonly".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
