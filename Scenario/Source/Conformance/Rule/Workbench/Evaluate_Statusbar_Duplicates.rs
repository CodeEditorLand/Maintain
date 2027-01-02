//! # Scenario::Conformance::Rule::Workbench::Evaluate_Statusbar_Duplicates: evaluate the statusbar-duplicates-absent invariant

/// Evaluate the statusbar-duplicates-absent invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"duplicateAriaLabels": [],
		"duplicateIds": [],
		"duplicateTexts": [],
		"duplicateTitles": [],
	});

	let Entries = Array_At(
		match Named_Observation(Observations, Observation) {
			Ok(Value) => Value,

			Err(Message) => return (Expected, Value::Null, false, Message),
		},
		"entries",
	);

	let mut Aria: Vec<String> = Vec::new();

	let mut Titles: Vec<String> = Vec::new();

	let mut Texts: Vec<String> = Vec::new();

	let mut IDs: Vec<String> = Vec::new();

	for Entry in &Entries {
		let Normalized =
			Normalize_Whitespace(&Text_At(Entry, "ariaLabelNormalized"));

		Aria.push(if Normalized.is_empty() {
			Normalize_Whitespace(&Text_At(Entry, "ariaLabel"))
		} else {
			Normalized
		});

		Titles.push(Normalize_Whitespace(&Text_At(Entry, "title")));

		Texts.push(Normalize_Whitespace(&Text_At(Entry, "text")));

		IDs.push(Text_At(Entry, "id"));
	}

	let Duplicate_Aria = Duplicate_Values(&Aria);

	let Duplicate_Titles = Duplicate_Values(&Titles);

	let Duplicate_Texts = Duplicate_Values(&Texts);

	let Duplicate_IDs = Duplicate_Values(&IDs);

	let mut Problems: Vec<String> = Vec::new();

	if !Duplicate_Aria.is_empty() {
		Problems.push(format!(
			"duplicate aria labels: {}",
			Duplicate_Aria.join(", ")
		));
	}

	if !Duplicate_Titles.is_empty() {
		Problems
			.push(format!("duplicate titles: {}", Duplicate_Titles.join(", ")));
	}

	if !Duplicate_Texts.is_empty() {
		Problems
			.push(format!("duplicate texts: {}", Duplicate_Texts.join(", ")));
	}

	if !Duplicate_IDs.is_empty() {
		Problems.push(format!("duplicate ids: {}", Duplicate_IDs.join(", ")));
	}

	Finalize(
		Expected,
		json!({
			"duplicateAriaLabels": Duplicate_Aria,
			"duplicateIds": Duplicate_IDs,
			"duplicateTexts": Duplicate_Texts,
			"duplicateTitles": Duplicate_Titles,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Array_At::Fn as Array_At;
use crate::Conformance::Observe::Collection::Duplicate_Values::Fn as Duplicate_Values;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::Text::Normalize_Whitespace::Fn as Normalize_Whitespace;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
