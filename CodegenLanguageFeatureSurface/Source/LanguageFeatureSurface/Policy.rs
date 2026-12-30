//! # CodegenLanguageFeatureSurface::LanguageFeatureSurface::Policy: the typed language-feature surface policy
//!
//! ## Contract
//!
//! - `Type`: the one typed policy value
//!   `Maintain.Codegen.LanguageFeatureSurface` reads: the `ProviderType`
//!   variant -> `ILanguageFeaturesService` field table (`VariantFields`), the
//!   variant -> `ExtHostLanguageFeaturesShape` provide method table
//!   (`ProvideMethods`) and the prepare operation -> protocol method table
//!   (`PrepareMethods`).
//! - `Authored`: the single typed policy value; it is hashed into the
//!   derivation source digest.
//! - `Path`: the authored policy path named by provenance and registry rows.
//!
//! ## Limits
//!
//! - Policy only; schema derivation and gates live in
//!   `CodegenLanguageFeatureSurface::LanguageFeatureSurface::Derive`.

/// The typed language-feature surface policy value.
pub struct Type {
	/// `ProviderType` variant -> exact `ILanguageFeaturesService` field name.
	pub VariantFields:&'static [(&'static str, &'static str)],

	/// `ProviderType` variant -> exact `ExtHostLanguageFeaturesShape` provide
	/// method.
	pub ProvideMethods:&'static [(&'static str, &'static str)],

	/// Prepare operation -> exact `ExtHostLanguageFeaturesShape` method.
	pub PrepareMethods:&'static [(&'static str, &'static str)],
}

/// The authored language-feature surface policy path.
pub const Path:&str = "Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface/Policy.rs";

/// The one typed policy `Maintain.Codegen.LanguageFeatureSurface` reads.
pub const Authored:Type = Type {
	VariantFields:&[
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
		("DocumentRangeSemanticTokens", "documentRangeSemanticTokensProvider"),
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

	ProvideMethods:&[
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
		("DocumentRangeSemanticTokens", "$provideDocumentRangeSemanticTokens"),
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

	PrepareMethods:&[
		("PrepareCallHierarchy", "$prepareCallHierarchy"),
		("PrepareRename", "$resolveRenameLocation"),
		("PrepareTypeHierarchy", "$prepareTypeHierarchy"),
	],
};
