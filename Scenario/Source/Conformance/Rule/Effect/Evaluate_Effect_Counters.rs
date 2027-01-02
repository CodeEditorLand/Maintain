//! # Scenario::Conformance::Rule::Effect::Evaluate_Effect_Counters: evaluate the effect-counters-unique invariant

/// Evaluate the effect-counters-unique invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"closedKinds": "CommandExecuted, Dialog, EditApplied, FileStaged, ProviderRegistered, Toast, WorkspaceEdit",
		"countPerTarget": 1,
		"duplicateTargets": [],
		"nonUnitCounters": [],
		"unknownKinds": [],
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

	let mut Totals: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Unknown_Kinds: Vec<String> = Vec::new();

	let mut Non_Unit_Counters: Vec<String> = Vec::new();

	let mut Invalid_Counters: usize = 0;

	let mut Missing_IDs: usize = 0;

	for Entry in &Entries {
		let Kind = Text_At(Entry, "kind");

		if !Effect_Kind_Valid(&Kind) {
			Unknown_Kinds.push(Kind.clone());
		}

		let ID = Text_At(Entry, "id");

		if ID.is_empty() {
			Missing_IDs += 1;
		}

		let Key = format!("{Kind}|{ID}");

		match Effect_Count(Entry) {
			Some(0) | None => {
				Invalid_Counters += 1;

				Totals.entry(Key).or_default();
			},

			Some(Count) => {
				if Count > 1 {
					Non_Unit_Counters.push(format!("{Key}={Count}"));
				}

				*Totals.entry(Key).or_default() += Count;
			},
		}
	}

	let Duplicates: Vec<String> = Totals
		.iter()
		.filter(|(_, Total)| **Total != 1)
		.map(|(Key, Total)| format!("{Key}={Total}"))
		.collect();

	let mut Problems: Vec<String> = Vec::new();

	if Entries.is_empty() {
		Problems.push(String::from("no effect entries observed"));
	}

	if !Unknown_Kinds.is_empty() {
		Problems.push(format!(
			"unknown effect kinds: {}",
			Unknown_Kinds.join(", ")
		));
	}

	if Invalid_Counters > 0 {
		Problems.push(format!(
			"{Invalid_Counters} effect counter(s) are not positive integers"
		));
	}

	if Missing_IDs > 0 {
		Problems.push(format!("{Missing_IDs} effect entry(s) have no id"));
	}

	if !Non_Unit_Counters.is_empty() {
		Problems.push(format!(
			"non-unit effect counters: {}",
			Non_Unit_Counters.join(", ")
		));
	}

	if !Duplicates.is_empty() {
		Problems.push(format!(
			"duplicate effect targets: {}",
			Duplicates.join(", ")
		));
	}

	Finalize(
		Expected,
		json!({
			"duplicateTargets": Duplicates,
			"entryCount": Entries.len(),
			"invalidCounters": Invalid_Counters,
			"missingIds": Missing_IDs,
			"nonUnitCounters": Non_Unit_Counters,
			"unknownKinds": Unknown_Kinds,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Rule::Effect::Effect_Count::Fn as Effect_Count;
use crate::Conformance::Rule::Effect::Effect_Entries::Fn as Effect_Entries;
use crate::Conformance::Rule::Effect::Effect_Kind_Valid::Fn as Effect_Kind_Valid;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
