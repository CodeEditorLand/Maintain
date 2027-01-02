//! # Scenario::Conformance::Rule::Edit::Evaluate_Edit_Once: evaluate the edit-once invariant

/// Evaluate the edit-once invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Marker: &str,

	Expected_Text: Option<&str>,

	Expected_Version_Delta: i64,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"expectedText": Expected_Text,
		"expectedVersionDelta": Expected_Version_Delta,
		"marker": Marker,
		"occurrences": 1,
		"settledStable": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Before = Text_At(Observed, "beforeText");

	let After = Text_At(Observed, "afterText");

	let Settled = Text_At(Observed, "settledText");

	let Occurrences = Count_Occurrences(&After, Marker);

	let Before_Version = Number_At(Observed, "beforeVersionId");

	let After_Version = Number_At(Observed, "afterVersionId");

	let Settled_Version = Number_At(Observed, "settledVersionId");

	let mut Problems: Vec<String> = Vec::new();

	if After == Before {
		Problems.push(String::from("edit did not change the text"));
	}

	if Occurrences != 1 {
		Problems.push(format!("marker occurrences={Occurrences} (expected 1)"));
	}

	if Settled != After {
		Problems
			.push(String::from("settled text differs from the immediate text"));
	}

	if let Some(Expected_Text) = Expected_Text {
		if After != Expected_Text || Settled != Expected_Text {
			Problems
				.push(format!("text `{After}` != expected `{Expected_Text}`"));
		}
	}

	match (Before_Version, After_Version) {
		(Some(Before_Value), Some(After_Value)) => {
			let Delta = After_Value - Before_Value;

			if Delta != Expected_Version_Delta as f64 {
				Problems.push(format!(
					"version delta={Delta} (expected {Expected_Version_Delta})"
				));
			}
		},

		_ => Problems.push(String::from("version ids are missing")),
	}

	if Settled_Version != After_Version {
		Problems.push(String::from(
			"settled version differs from the immediate version",
		));
	}

	Finalize(
		Expected,
		json!({
			"afterLength": After.len(),
			"afterText": After,
			"afterVersionId": After_Version,
			"beforeLength": Before.len(),
			"beforeVersionId": Before_Version,
			"markerOccurrences": Occurrences,
			"settledText": Settled,
			"settledVersionId": Settled_Version,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::Text::Count_Occurrences::Fn as Count_Occurrences;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::JSON::Number_At::Fn as Number_At;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
