//! # Scenario::Conformance::Rule::Edit::Evaluate_Format_Once: evaluate the format-once invariant

/// Evaluate the format-once invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Expected_Text: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"changed": true,
		"expectedText": Expected_Text,
		"secondFormatNoVersionBump": true,
		"secondFormatStable": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Before = Text_At(Observed, "beforeText");

	let Formatted = Text_At(Observed, "formattedText");

	let Second = Text_At(Observed, "secondFormattedText");

	let Before_Version = Number_At(Observed, "beforeVersionId");

	let After_Version = Number_At(Observed, "afterVersionId");

	let Second_Version = Number_At(Observed, "secondAfterVersionId");

	let mut Problems: Vec<String> = Vec::new();

	if Formatted == Before {
		Problems.push(String::from("format did not change the text"));
	}

	if Formatted != Expected_Text {
		Problems.push(format!(
			"formatted text `{Formatted}` != expected `{Expected_Text}`"
		));
	}

	if Second != Formatted {
		Problems.push(String::from("second format changed the text"));
	}

	match (Before_Version, After_Version) {
		(Some(Before_Value), Some(After_Value))
			if After_Value > Before_Value => {},

		_ => {
			Problems
				.push(String::from("format did not advance the model version"))
		},
	}

	if Second_Version != After_Version {
		Problems.push(String::from("second format advanced the model version"));
	}

	if let Some(Count) = Number_At(Observed, "prettierStatusItemCount") {
		if Count != 1.0 {
			Problems
				.push(format!("prettierStatusItemCount={Count} (expected 1)"));
		}
	}

	Finalize(
		Expected,
		json!({
			"afterVersionId": After_Version,
			"beforeText": Before,
			"beforeVersionId": Before_Version,
			"formattedText": Formatted,
			"secondAfterVersionId": Second_Version,
			"secondFormattedText": Second,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::JSON::Number_At::Fn as Number_At;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
