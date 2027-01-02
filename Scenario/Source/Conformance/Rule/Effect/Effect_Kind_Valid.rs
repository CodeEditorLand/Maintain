//! # Scenario::Conformance::Rule::Effect::Effect_Kind_Valid: whether one effect kind is in the closed vocabulary

/// Whether one effect kind is in the closed vocabulary.
pub(super) fn Fn(Kind: &str) -> bool {
	matches!(
		Kind,
		"CommandExecuted"
			| "Dialog"
			| "EditApplied"
			| "FileStaged"
			| "ProviderRegistered"
			| "Toast"
			| "WorkspaceEdit"
	)
}
