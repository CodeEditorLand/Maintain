//! # Scenario::Conformance::Invariant::Kind: the wire spelling of one invariant kind

impl super::Enum {
	/// The wire spelling of one invariant kind.
	pub fn Kind(&self) -> &'static str {
		match self {
			Self::StatusItemOnce { .. } => "status-item-once",

			Self::StatusbarDuplicatesAbsent { .. } => {
				"statusbar-duplicates-absent"
			},

			Self::DomIDsUnique { .. } => "dom-ids-unique",

			Self::SCMProviderOnce { .. } => "scm-provider-once",

			Self::SCMRowsMatchGit { .. } => "scm-rows-match-git",

			Self::GitActionRoundTrip { .. } => "git-action-round-trip",

			Self::EditOnce { .. } => "edit-once",

			Self::FormatOnce { .. } => "format-once",

			Self::ToastOncePerRequest { .. } => "toast-once-per-request",

			Self::DialogOncePerRequest { .. } => "dialog-once-per-request",

			Self::CommandExecutedOnce { .. } => "command-executed-once",

			Self::EffectOncePerRequest { .. } => "effect-once-per-request",

			Self::EffectCountersUnique { .. } => "effect-counters-unique",

			Self::LanguageProvidersUnique { .. } => "language-providers-unique",

			Self::ExtensionHostClean { .. } => "extension-host-clean",

			Self::PackageBinding { .. } => "package-binding",
		}
	}
}
