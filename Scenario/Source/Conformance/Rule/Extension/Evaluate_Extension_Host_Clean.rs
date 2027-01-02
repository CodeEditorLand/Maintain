//! # Scenario::Conformance::Rule::Extension::Evaluate_Extension_Host_Clean: evaluate the extension-host-clean invariant

/// Evaluate the extension-host-clean invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Require_Prettier_Activated: bool,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"analyzerErrorLineCount": 0,
		"documentRetrievalFailureCount": 0,
		"duplicateRegistrationCount": 0,
		"failedActivationCount": 0,
		"gitErrorLineCount": 0,
		"present": true,
		"prettierActivated": Require_Prettier_Activated,
		"prettierErrorLineCount": 0,
		"proposalViolationCount": 0,
		"providerFailedCount": 0,
		"relayTimeoutCount": 0,
		"segmentFound": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let mut Problems: Vec<String> = Vec::new();

	if Bool_At(Observed, "present") != Some(true) {
		Problems.push(String::from("extension-host log missing"));
	}

	if Bool_At(Observed, "segmentFound") != Some(true) {
		Problems.push(String::from("extension-host run segment missing"));
	}

	for Field in [
		"failedActivationCount",
		"gitErrorLineCount",
		"prettierErrorLineCount",
		"proposalViolationCount",
		"duplicateRegistrationCount",
		"analyzerErrorLineCount",
		"relayTimeoutCount",
		"documentRetrievalFailureCount",
		"providerFailedCount",
	] {
		match Number_At(Observed, Field) {
			Some(Value) if Value == 0.0 => {},

			Other => Problems.push(format!("{Field}={Other:?} (expected 0)")),
		}
	}

	if Require_Prettier_Activated
		&& Bool_At(Observed, "prettierActivated") != Some(true)
	{
		Problems.push(String::from("Prettier extension was not activated"));
	}

	Finalize(
		Expected,
		json!({
			"analyzerErrorLineCount": Number_At(Observed, "analyzerErrorLineCount"),
			"documentRetrievalFailureCount": Number_At(Observed, "documentRetrievalFailureCount"),
			"duplicateRegistrationCount": Number_At(Observed, "duplicateRegistrationCount"),
			"failedActivationCount": Number_At(Observed, "failedActivationCount"),
			"gitErrorLineCount": Number_At(Observed, "gitErrorLineCount"),
			"present": Bool_At(Observed, "present"),
			"prettierActivated": Bool_At(Observed, "prettierActivated"),
			"prettierErrorLineCount": Number_At(Observed, "prettierErrorLineCount"),
			"proposalViolationCount": Number_At(Observed, "proposalViolationCount"),
			"providerFailedCount": Number_At(Observed, "providerFailedCount"),
			"relayTimeoutCount": Number_At(Observed, "relayTimeoutCount"),
			"segmentFound": Bool_At(Observed, "segmentFound"),
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::JSON::Number_At::Fn as Number_At;
