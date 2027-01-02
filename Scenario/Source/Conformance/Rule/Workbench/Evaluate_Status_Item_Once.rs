//! # Scenario::Conformance::Rule::Workbench::Evaluate_Status_Item_Once: evaluate the status-item-once invariant

/// Evaluate the status-item-once invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Item_ID: &str,

	Text: Option<&str>,

	Aria_Contains: Option<&str>,

	Aria_Equals: Option<&str>,

	Codicon_Contains: Option<&str>,

	Require_Visible: bool,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"ariaContains": Aria_Contains,
		"ariaEquals": Aria_Equals,
		"codiconContains": Codicon_Contains,
		"count": 1,
		"itemId": Item_ID,
		"requireVisible": Require_Visible,
		"text": Text,
	});

	let Entries = Array_At(
		match Named_Observation(Observations, Observation) {
			Ok(Value) => Value,

			Err(Message) => return (Expected, Value::Null, false, Message),
		},
		"entries",
	);

	let Suffix = format!(".{Item_ID}");

	let Matches: Vec<&Value> = Entries
		.iter()
		.copied()
		.filter(|Entry| {
			let ID = Text_At(Entry, "id");

			ID == Item_ID || ID.ends_with(&Suffix)
		})
		.collect();

	let IDs: Vec<String> = Entries
		.iter()
		.map(|Entry| Text_At(Entry, "id"))
		.filter(|ID| !ID.is_empty())
		.collect();

	let Duplicate_IDs = Duplicate_Values(&IDs);

	let mut Problems: Vec<String> = Vec::new();

	if Matches.len() != 1 {
		Problems.push(format!(
			"status item `{Item_ID}` count {} (expected 1)",
			Matches.len()
		));
	}

	if !Duplicate_IDs.is_empty() {
		Problems.push(format!(
			"duplicate status ids: {}",
			Duplicate_IDs.join(", ")
		));
	}

	if let Some(First) = Matches.first().copied() {
		if Require_Visible && Bool_At(First, "visible") != Some(true) {
			Problems.push(String::from("item is not visible"));
		}

		if let Some(Expected_Text) = Text {
			let Actual_Text = Normalize_Whitespace(&Text_At(First, "text"));

			if Actual_Text != Normalize_Whitespace(Expected_Text) {
				Problems
					.push(format!("text `{Actual_Text}` != `{Expected_Text}`"));
			}
		}

		if let Some(Contains) = Aria_Contains {
			let Normalized =
				Normalize_Whitespace(&Text_At(First, "ariaLabelNormalized"));

			let Effective = if Normalized.is_empty() {
				Normalize_Whitespace(&Text_At(First, "ariaLabel"))
			} else {
				Normalized
			};

			if !Effective.contains(Contains) {
				Problems.push(format!(
					"aria `{Effective}` does not contain `{Contains}`"
				));
			}
		}

		if let Some(Expected_Aria) = Aria_Equals {
			let Normalized =
				Normalize_Whitespace(&Text_At(First, "ariaLabelNormalized"));

			let Effective = if Normalized.is_empty() {
				Normalize_Whitespace(&Text_At(First, "ariaLabel"))
			} else {
				Normalized
			};

			let Expected_Normalized = Normalize_Whitespace(Expected_Aria);

			if Effective != Expected_Normalized {
				Problems.push(format!(
					"aria `{Effective}` != `{Expected_Normalized}`"
				));
			}
		}

		if let Some(Contains) = Codicon_Contains {
			let Classes: Vec<String> = Array_At(First, "codiconClasses")
				.iter()
				.map(|Item| Item.as_str().unwrap_or("").to_string())
				.collect();

			if !Classes.iter().any(|Class| Class.contains(Contains)) {
				Problems.push(format!(
					"codicon classes {:?} do not contain `{Contains}`",
					Classes
				));
			}
		}
	}

	Finalize(
		Expected,
		json!({
			"duplicateIds": Duplicate_IDs,
			"matchCount": Matches.len(),
			"matches": Matches,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Array_At::Fn as Array_At;
use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Observe::Collection::Duplicate_Values::Fn as Duplicate_Values;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::Text::Normalize_Whitespace::Fn as Normalize_Whitespace;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
