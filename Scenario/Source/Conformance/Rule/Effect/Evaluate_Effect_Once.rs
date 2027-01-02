//! # Scenario::Conformance::Rule::Effect::Evaluate_Effect_Once: evaluate the effect-once-per-request invariant

/// Evaluate the effect-once-per-request invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Effect_Kind: &str,

	Request_ID: Option<&str>,

	Correlation_ID: Option<&str>,

	Object_ID: Option<&str>,

	Handle: Option<&str>,

	Expected_Count: usize,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"correlationId": Correlation_ID,
		"effectKind": Effect_Kind,
		"expectedCount": Expected_Count,
		"handle": Handle,
		"matchingEntries": 1,
		"objectId": Object_ID,
		"requestId": Request_ID,
		"totalCount": Expected_Count,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	if Bool_At(Observed, "present") == Some(false)
		|| Bool_At(Observed, "ok") == Some(false)
	{
		return (
			Expected,
			Value::Null,
			false,
			String::from("effects ledger is missing or unreadable"),
		);
	}

	let Some(Entries) = Effect_Entries(Observed) else {
		return (
			Expected,
			Value::Null,
			false,
			String::from("effects observation has no entries array"),
		);
	};

	let Matches_Text = |Entry: &Value, Key: &str, Filter: &str| {
		let Text = Text_At(Entry, Key);

		!Text.is_empty() && Text == Filter
	};

	let mut Matching: Vec<&Value> = Vec::new();

	let mut Total_Count: usize = 0;

	let mut Invalid_Counts: usize = 0;

	for Entry in Entries {
		if Text_At(Entry, "kind") != Effect_Kind {
			continue;
		}

		if let Some(Filter) = Request_ID {
			if !Matches_Text(Entry, "requestId", Filter)
				&& !Matches_Text(Entry, "correlationId", Filter)
			{
				continue;
			}
		}

		if let Some(Filter) = Correlation_ID {
			if !Matches_Text(Entry, "correlationId", Filter)
				&& !Matches_Text(Entry, "requestId", Filter)
			{
				continue;
			}
		}

		if let Some(Filter) = Object_ID {
			if !Matches_Text(Entry, "id", Filter)
				&& !Matches_Text(Entry, "objectId", Filter)
			{
				continue;
			}
		}

		if let Some(Filter) = Handle {
			if !Matches_Text(Entry, "handle", Filter) {
				continue;
			}
		}

		Matching.push(Entry);

		match Effect_Count(Entry) {
			Some(Count) => Total_Count += Count,

			None => Invalid_Counts += 1,
		}
	}

	let mut Problems: Vec<String> = Vec::new();

	if Matching.len() != 1 {
		Problems.push(format!(
			"effect `{Effect_Kind}` matching entries={} (expected 1)",
			Matching.len()
		));
	}

	if Invalid_Counts > 0 {
		Problems.push(format!(
			"effect `{Effect_Kind}` has {Invalid_Counts} invalid counter(s)"
		));
	}

	if Total_Count != Expected_Count {
		Problems.push(format!(
			"effect `{Effect_Kind}` total count={Total_Count} (expected {Expected_Count})"
		));
	}

	Finalize(
		Expected,
		json!({
			"entries": Matching,
			"invalidCounts": Invalid_Counts,
			"matchingEntries": Matching.len(),
			"totalCount": Total_Count,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Rule::Effect::Effect_Count::Fn as Effect_Count;
use crate::Conformance::Rule::Effect::Effect_Entries::Fn as Effect_Entries;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
