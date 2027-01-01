//! # CodegenLanguageFeatureSurface::LanguageFeatureSurface::Policy: the typed language-feature surface policy
//!
//! ## Contract
//!
//! - `LanguageFeatureSurfacePolicy`: the one typed policy value
//!   `Maintain.Codegen.LanguageFeatureSurface` reads: the `ProviderType`
//!   variant -> `ILanguageFeaturesService` field table (`VariantFields`), the
//!   variant -> `ExtHostLanguageFeaturesShape` provide method table
//!   (`ProvideMethods`), the prepare operation -> protocol method table
//!   (`PrepareMethods`) and the owned legacy wire policy (`LegacyWireAliases`):
//!   the few ProviderType variants whose legacy snake-case notification wire
//!   differs from the derived `register_<snake(surface method)>_provider` name,
//!   each row carrying its reason. Every other variant's wire is derived from
//!   its upstream `languages.register*Provider` surface (or its variant label
//!   when no surface exists); no wire table is authored.
//! - `Authored`: the single typed policy value; it is hashed into the
//!   derivation source digest.
//! - `Path`: the authored policy path named by provenance and registry rows.
//!
//! ## Limits
//!
//! - Policy only; schema derivation and gates live in
//!   `CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive`.

/// The typed language-feature surface policy value.
#[derive(Clone)]
pub struct LanguageFeatureSurfacePolicy {
	/// `ProviderType` variant -> exact `ILanguageFeaturesService` field name.
	pub VariantFields: &'static [(&'static str, &'static str)],

	/// `ProviderType` variant -> exact `ExtHostLanguageFeaturesShape` provide
	/// method.
	pub ProvideMethods: &'static [(&'static str, &'static str)],

	/// Prepare operation -> exact `ExtHostLanguageFeaturesShape` method.
	pub PrepareMethods: &'static [(&'static str, &'static str)],

	/// Owned legacy wire policy rows `(ProviderType variant, legacy wire,
	/// reason)` for the variants whose legacy snake-case notification wire is
	/// not the derived `register_<snake(surface method)>_provider` spelling.
	pub LegacyWireAliases:
		&'static [(&'static str, &'static str, &'static str)],
}

/// The authored language-feature surface policy path.
pub const Path: &str = "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Policy.rs";

/// The one typed policy `Maintain.Codegen.LanguageFeatureSurface` reads.
pub const Authored: LanguageFeatureSurfacePolicy =
	LanguageFeatureSurfacePolicy {
		VariantFields: &[
			("Completion", "completionProvider"),
			("Hover", "hoverProvider"),
			("SignatureHelp", "signatureHelpProvider"),
			("Definition", "definitionProvider"),
			("TypeDefinition", "typeDefinitionProvider"),
			("Implementation", "implementationProvider"),
			("References", "referenceProvider"),
			("DocumentHighlight", "documentHighlightProvider"),
			("DocumentSymbol", "documentSymbolProvider"),
			("CodeAction", "codeActionProvider"),
			("CodeLens", "codeLensProvider"),
			("DocumentFormatting", "documentFormattingEditProvider"),
			("DocumentRangeFormatting", "documentRangeFormattingEditProvider"),
			("OnTypeFormatting", "onTypeFormattingEditProvider"),
			("Rename", "renameProvider"),
			("DocumentLink", "linkProvider"),
			("Color", "colorProvider"),
			("FoldingRange", "foldingRangeProvider"),
			("Declaration", "declarationProvider"),
			("SelectionRange", "selectionRangeProvider"),
			("InlayHint", "inlayHintsProvider"),
			("SemanticTokens", "documentSemanticTokensProvider"),
			(
				"DocumentRangeSemanticTokens",
				"documentRangeSemanticTokensProvider",
			),
			("LinkedEditingRange", "linkedEditingRangeProvider"),
			("EvaluatableExpression", "evaluatableExpressionProvider"),
			("InlineValues", "inlineValuesProvider"),
			("DocumentPasteEdit", "documentPasteEditProvider"),
			("DocumentDropEdit", "documentDropEditProvider"),
			("InlineCompletion", "inlineCompletionsProvider"),
			("MultiDocumentHighlight", "multiDocumentHighlightProvider"),
			("NewSymbolNames", "newSymbolNamesProvider"),
			("StructuralDiff", "structuralDiffProvider"),
		],

		ProvideMethods: &[
			("Completion", "$provideCompletionItems"),
			("Hover", "$provideHover"),
			("SignatureHelp", "$provideSignatureHelp"),
			("Definition", "$provideDefinition"),
			("TypeDefinition", "$provideTypeDefinition"),
			("Implementation", "$provideImplementation"),
			("References", "$provideReferences"),
			("DocumentHighlight", "$provideDocumentHighlights"),
			("DocumentSymbol", "$provideDocumentSymbols"),
			("WorkspaceSymbol", "$provideWorkspaceSymbols"),
			("CodeAction", "$provideCodeActions"),
			("CodeLens", "$provideCodeLenses"),
			("DocumentFormatting", "$provideDocumentFormattingEdits"),
			("DocumentRangeFormatting", "$provideDocumentRangeFormattingEdits"),
			("OnTypeFormatting", "$provideOnTypeFormattingEdits"),
			("Rename", "$provideRenameEdits"),
			("DocumentLink", "$provideDocumentLinks"),
			("Color", "$provideDocumentColors"),
			("FoldingRange", "$provideFoldingRanges"),
			("Declaration", "$provideDeclaration"),
			("SelectionRange", "$provideSelectionRanges"),
			("InlayHint", "$provideInlayHints"),
			("SemanticTokens", "$provideDocumentSemanticTokens"),
			(
				"DocumentRangeSemanticTokens",
				"$provideDocumentRangeSemanticTokens",
			),
			("LinkedEditingRange", "$provideLinkedEditingRanges"),
			("EvaluatableExpression", "$provideEvaluatableExpression"),
			("InlineValues", "$provideInlineValues"),
			("DocumentPasteEdit", "$providePasteEdits"),
			("DocumentDropEdit", "$provideDocumentOnDropEdits"),
			("InlineCompletion", "$provideInlineCompletions"),
			("MultiDocumentHighlight", "$provideMultiDocumentHighlights"),
			("NewSymbolNames", "$provideNewSymbolNames"),
			("StructuralDiff", "$provideStructuralDiff"),
		],

		PrepareMethods: &[
			("PrepareCallHierarchy", "$prepareCallHierarchy"),
			("PrepareRename", "$resolveRenameLocation"),
			("PrepareTypeHierarchy", "$prepareTypeHierarchy"),
		],

		LegacyWireAliases: &[
			(
				"WorkspaceSymbol",
				"register_work_space_symbol_provider",
				"legacy wire spelling keeps the historical work_space token",
			),
			(
				"DocumentFormatting",
				"register_document_formatting_provider",
				"legacy wire omits the Edit suffix of the upstream API method",
			),
			(
				"DocumentRangeFormatting",
				"register_document_range_formatting_provider",
				"legacy wire omits the Edit suffix of the upstream API method",
			),
			(
				"OnTypeFormatting",
				"register_on_type_formatting_provider",
				"legacy wire omits the Edit suffix of the upstream API method",
			),
			(
				"SemanticTokens",
				"register_semantic_tokens_provider",
				"legacy wire omits the Document prefix of the upstream API method",
			),
			(
				"InlineEdit",
				"register_inline_edit_provider",
				"provider kind has no upstream register method; the legacy wire is retained",
			),
			(
				"MappedEdits",
				"register_mapped_edits_provider",
				"provider kind has no upstream register method; the legacy wire is retained",
			),
		],
	};

// Canonical CodegenLanguageFeatureSurfaceType Container kind (`Body = Type`).
Carrier::Define_Container_Kind!(
	TypeKind,
	"CodegenLanguageFeatureSurfaceType",
	LanguageFeatureSurfacePolicy,
	Columns = [
		"VariantFields",
		"ProvideMethods",
		"PrepareMethods",
		"LegacyWireAliases"
	]
);

/// Canonical Container row for one Type.
pub type TypeContainer = Carrier::Row<TypeKind>;

impl LanguageFeatureSurfacePolicy {
	/// Wraps this Type row as one canonical Container row.
	pub fn As_Container(&self) -> TypeContainer {
		TypeContainer::From_Body(
			String::from("CodegenLanguageFeatureSurfaceType"),
			self.clone(),
		)
	}
}
