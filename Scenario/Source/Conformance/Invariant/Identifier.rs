//! # Scenario::Conformance::Invariant::Identifier: the stable invariant identifier when declared

impl super::Enum {
	/// The stable invariant identifier when declared.
	pub fn Identifier(&self) -> Option<&str> {
		match self {
			Self::StatusItemOnce { ID, .. }
			| Self::StatusbarDuplicatesAbsent { ID, .. }
			| Self::DomIDsUnique { ID, .. }
			| Self::SCMProviderOnce { ID, .. }
			| Self::SCMRowsMatchGit { ID, .. }
			| Self::GitActionRoundTrip { ID, .. }
			| Self::EditOnce { ID, .. }
			| Self::FormatOnce { ID, .. }
			| Self::ToastOncePerRequest { ID, .. }
			| Self::DialogOncePerRequest { ID, .. }
			| Self::CommandExecutedOnce { ID, .. }
			| Self::EffectOncePerRequest { ID, .. }
			| Self::EffectCountersUnique { ID, .. }
			| Self::LanguageProvidersUnique { ID, .. }
			| Self::ExtensionHostClean { ID, .. }
			| Self::PackageBinding { ID, .. } => ID.as_deref(),
		}
	}
}
