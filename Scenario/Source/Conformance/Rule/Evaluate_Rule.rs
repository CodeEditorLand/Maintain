//! # Scenario::Conformance::Rule::Evaluate_Rule: evaluate one invariant rule against the observation map

/// Evaluates one invariant rule against the observation map.
pub(in crate::Conformance) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Rule: &Invariant,
) -> (Value, Value, bool, String) {
	match Rule {
		Invariant::StatusItemOnce {
			Observation,
			Item_ID,
			Text,
			Aria_Contains,
			Aria_Equals,
			Codicon_Contains,
			Require_Visible,
			..
		} => {
			Evaluate_Status_Item_Once(
				Observations,
				Observation,
				Item_ID,
				Text.as_deref(),
				Aria_Contains.as_deref(),
				Aria_Equals.as_deref(),
				Codicon_Contains.as_deref(),
				*Require_Visible,
			)
		},

		Invariant::StatusbarDuplicatesAbsent { Observation, .. } => {
			Evaluate_Statusbar_Duplicates(Observations, Observation)
		},

		Invariant::DomIDsUnique { Observation, .. } => {
			Evaluate_Dom_IDs(Observations, Observation)
		},

		Invariant::SCMProviderOnce { Observation, .. } => {
			Evaluate_SCM_Provider_Once(Observations, Observation)
		},

		Invariant::SCMRowsMatchGit { Observation, Git_Observation, .. } => {
			Evaluate_SCM_Rows_Match_Git(
				Observations,
				Observation,
				Git_Observation,
			)
		},

		Invariant::GitActionRoundTrip {
			Stage_Observation,
			Unstage_Observation,
			Path,
			Worktree_Status,
			..
		} => {
			Evaluate_Git_Round_Trip(
				Observations,
				Stage_Observation,
				Unstage_Observation,
				Path,
				Worktree_Status,
			)
		},

		Invariant::EditOnce {
			Observation,
			Marker,
			Expected_Text,
			Expected_Version_Delta,
			..
		} => {
			Evaluate_Edit_Once(
				Observations,
				Observation,
				Marker,
				Expected_Text.as_deref(),
				*Expected_Version_Delta,
			)
		},

		Invariant::FormatOnce { Observation, Expected_Text, .. } => {
			Evaluate_Format_Once(Observations, Observation, Expected_Text)
		},

		Invariant::ToastOncePerRequest {
			Observation,
			Message_Contains,
			..
		} => Evaluate_Toast_Once(Observations, Observation, Message_Contains),

		Invariant::DialogOncePerRequest {
			Observation, Title_Contains, ..
		} => Evaluate_Dialog_Once(Observations, Observation, Title_Contains),

		Invariant::CommandExecutedOnce { Observation, Command_ID, .. } => {
			Evaluate_Command_Once(Observations, Observation, Command_ID)
		},

		Invariant::EffectOncePerRequest {
			Observation,
			Effect_Kind,
			Request_ID,
			Correlation_ID,
			Object_ID,
			Handle,
			Expected_Count,
			..
		} => {
			Evaluate_Effect_Once(
				Observations,
				Observation,
				Effect_Kind,
				Request_ID.as_deref(),
				Correlation_ID.as_deref(),
				Object_ID.as_deref(),
				Handle.as_deref(),
				*Expected_Count,
			)
		},

		Invariant::EffectCountersUnique { Observation, .. } => {
			Evaluate_Effect_Counters(Observations, Observation)
		},

		Invariant::LanguageProvidersUnique { Observation, .. } => {
			Evaluate_Language_Providers(Observations, Observation)
		},

		Invariant::ExtensionHostClean {
			Observation,
			Require_Prettier_Activated,
			..
		} => {
			Evaluate_Extension_Host_Clean(
				Observations,
				Observation,
				*Require_Prettier_Activated,
			)
		},

		Invariant::PackageBinding {
			Package_Observation,
			Extension_Observation,
			Planned_Observation,
			Expected_SHA256,
			Expected_PID,
			Expected_Extension_Root,
			Require_Prettier,
			Require_Launch,
			..
		} => {
			Evaluate_Package_Binding(
				Observations,
				Package_Observation,
				Extension_Observation,
				Planned_Observation,
				Expected_SHA256.as_deref(),
				*Expected_PID,
				Expected_Extension_Root.as_deref(),
				*Require_Prettier,
				*Require_Launch,
			)
		},
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::Conformance::Invariant::Enum as Invariant;
use crate::Conformance::Rule::Edit::Evaluate_Edit_Once::Fn as Evaluate_Edit_Once;
use crate::Conformance::Rule::Edit::Evaluate_Format_Once::Fn as Evaluate_Format_Once;
use crate::Conformance::Rule::Effect::Evaluate_Effect_Counters::Fn as Evaluate_Effect_Counters;
use crate::Conformance::Rule::Effect::Evaluate_Effect_Once::Fn as Evaluate_Effect_Once;
use crate::Conformance::Rule::Extension::Evaluate_Extension_Host_Clean::Fn as Evaluate_Extension_Host_Clean;
use crate::Conformance::Rule::Extension::Evaluate_Language_Providers::Fn as Evaluate_Language_Providers;
use crate::Conformance::Rule::Extension::Evaluate_Package_Binding::Fn as Evaluate_Package_Binding;
use crate::Conformance::Rule::Notification::Evaluate_Command_Once::Fn as Evaluate_Command_Once;
use crate::Conformance::Rule::Notification::Evaluate_Dialog_Once::Fn as Evaluate_Dialog_Once;
use crate::Conformance::Rule::Notification::Evaluate_Toast_Once::Fn as Evaluate_Toast_Once;
use crate::Conformance::Rule::SCM::Evaluate_Git_Round_Trip::Fn as Evaluate_Git_Round_Trip;
use crate::Conformance::Rule::SCM::Evaluate_SCM_Provider_Once::Fn as Evaluate_SCM_Provider_Once;
use crate::Conformance::Rule::SCM::Evaluate_SCM_Rows_Match_Git::Fn as Evaluate_SCM_Rows_Match_Git;
use crate::Conformance::Rule::Workbench::Evaluate_Dom_IDs::Fn as Evaluate_Dom_IDs;
use crate::Conformance::Rule::Workbench::Evaluate_Status_Item_Once::Fn as Evaluate_Status_Item_Once;
use crate::Conformance::Rule::Workbench::Evaluate_Statusbar_Duplicates::Fn as Evaluate_Statusbar_Duplicates;
