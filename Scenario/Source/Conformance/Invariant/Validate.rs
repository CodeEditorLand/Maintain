//! # Scenario::Conformance::Invariant::Validate: refuse a malformed invariant rule before the scenario runs

impl super::Enum {
	/// Refuses a malformed invariant rule before the scenario runs.
	pub fn Validate(&self) -> Result<(), String> {
		match self {
			Self::StatusItemOnce { Observation, Item_ID, .. } => {
				Require_Text("status-item-once", "observation", Observation)?;

				Require_Text("status-item-once", "itemId", Item_ID)
			},

			Self::StatusbarDuplicatesAbsent { Observation, .. }
			| Self::DomIDsUnique { Observation, .. }
			| Self::SCMProviderOnce { Observation, .. }
			| Self::LanguageProvidersUnique { Observation, .. } => {
				Require_Text(self.Kind(), "observation", Observation)
			},

			Self::SCMRowsMatchGit { Observation, Git_Observation, .. } => {
				Require_Text("scm-rows-match-git", "observation", Observation)?;

				Require_Text(
					"scm-rows-match-git",
					"gitObservation",
					Git_Observation,
				)
			},

			Self::GitActionRoundTrip {
				Stage_Observation,
				Unstage_Observation,
				Path,
				..
			} => {
				Require_Text(
					"git-action-round-trip",
					"stageObservation",
					Stage_Observation,
				)?;

				Require_Text(
					"git-action-round-trip",
					"unstageObservation",
					Unstage_Observation,
				)?;

				Require_Text("git-action-round-trip", "path", Path)
			},

			Self::EditOnce { Marker, Observation, .. } => {
				Require_Text("edit-once", "observation", Observation)?;

				Require_Text("edit-once", "marker", Marker)
			},

			Self::FormatOnce { Expected_Text, Observation, .. } => {
				Require_Text("format-once", "observation", Observation)?;

				Require_Text("format-once", "expectedText", Expected_Text)
			},

			Self::ToastOncePerRequest {
				Observation, Message_Contains, ..
			} => {
				Require_Text(
					"toast-once-per-request",
					"observation",
					Observation,
				)?;

				Require_Text(
					"toast-once-per-request",
					"messageContains",
					Message_Contains,
				)
			},

			Self::DialogOncePerRequest {
				Observation, Title_Contains, ..
			} => {
				Require_Text(
					"dialog-once-per-request",
					"observation",
					Observation,
				)?;

				Require_Text(
					"dialog-once-per-request",
					"titleContains",
					Title_Contains,
				)
			},

			Self::CommandExecutedOnce { Observation, Command_ID, .. } => {
				Require_Text(
					"command-executed-once",
					"observation",
					Observation,
				)?;

				Require_Text("command-executed-once", "commandId", Command_ID)
			},

			Self::EffectOncePerRequest {
				Observation,
				Effect_Kind,
				Expected_Count,
				..
			} => {
				Require_Text(
					"effect-once-per-request",
					"observation",
					Observation,
				)?;

				Require_Text(
					"effect-once-per-request",
					"effectKind",
					Effect_Kind,
				)?;

				if *Expected_Count == 0 {
					return Err(String::from(
						"invariant effect-once-per-request needs a positive expectedCount",
					));
				}

				Ok(())
			},

			Self::EffectCountersUnique { Observation, .. } => {
				Require_Text(
					"effect-counters-unique",
					"observation",
					Observation,
				)
			},

			Self::ExtensionHostClean { Observation, .. } => {
				Require_Text("extension-host-clean", "observation", Observation)
			},

			Self::PackageBinding {
				Package_Observation,
				Extension_Observation,
				Planned_Observation,
				..
			} => {
				Require_Text(
					"package-binding",
					"packageObservation",
					Package_Observation,
				)?;

				Require_Text(
					"package-binding",
					"extensionObservation",
					Extension_Observation,
				)?;

				Require_Text(
					"package-binding",
					"plannedObservation",
					Planned_Observation,
				)
			},
		}
	}
}

use super::Require_Text::Fn as Require_Text;
