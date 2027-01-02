//! # Scenario::Conformance::Rule::SCM::Evaluate_SCM_Rows_Match_Git: evaluate the scm-rows-match-git invariant

/// Evaluate the scm-rows-match-git invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Git_Observation: &str,
) -> (Value, Value, bool, String) {
	let Git = match Named_Observation(Observations, Git_Observation) {
		Ok(Value) => Value,

		Err(Message) => {
			return (
				json!({"rows": "exact multiset of basename|state"}),
				Value::Null,
				false,
				Message,
			);
		},
	};

	let mut Expected_Rows: Vec<String> = Vec::new();

	let Porcelain = Array_At(Git, "porcelain");

	for Entry in &Porcelain {
		let Path = Text_At(Entry, "path");

		let Index = Text_At(Entry, "indexStatus");

		let Worktree = Text_At(Entry, "worktreeStatus");

		let State = if Index == "?" && Worktree == "?" {
			"untracked"
		} else if !Index.is_empty() && Index != " " && Index != "?" {
			"staged"
		} else if matches!(Worktree.as_str(), "M" | "D" | "R" | "T" | "A") {
			"modified"
		} else {
			"other"
		};

		Expected_Rows
			.push(format!("{}|{State}", Basename(&Path).to_lowercase()));
	}

	Expected_Rows.sort();

	let Expected = json!({"rows": Expected_Rows});

	let SCM = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Document = SCM.get("document").cloned().unwrap_or(Value::Null);

	let mut Actual_Rows: Vec<String> = Vec::new();

	let Rows = Array_At(&Document, "rows");

	for Row in &Rows {
		let Group = Bool_At(Row, "groupLike").unwrap_or(false);

		let Name = Text_At(Row, "name");

		if Group
			|| (!Bool_At(Row, "hasResource").unwrap_or(false)
				&& Name.is_empty())
		{
			continue;
		}

		Actual_Rows.push(format!(
			"{}|{}",
			Name.to_lowercase(),
			SCM_Row_State(Row, &Name)
		));
	}

	Actual_Rows.sort();

	let mut Expected_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Expected_Rows {
		*Expected_Counts.entry(Row.clone()).or_default() += 1;
	}

	let mut Actual_Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Actual_Rows {
		*Actual_Counts.entry(Row.clone()).or_default() += 1;
	}

	let mut Missing: Vec<String> = Vec::new();

	for (Row, Count) in &Expected_Counts {
		let Observed = Actual_Counts.get(Row).copied().unwrap_or(0);

		for _ in Observed..*Count {
			Missing.push(Row.clone());
		}
	}

	let mut Extra: Vec<String> = Vec::new();

	for (Row, Count) in &Actual_Counts {
		let Expected_Count = Expected_Counts.get(Row).copied().unwrap_or(0);

		for _ in Expected_Count..*Count {
			Extra.push(Row.clone());
		}
	}

	let Duplicates: Vec<String> = Actual_Counts
		.iter()
		.filter(|(_, Count)| **Count > 1)
		.map(|(Row, _)| Row.clone())
		.collect();

	let mut Problems: Vec<String> = Vec::new();

	if Expected_Rows.is_empty() {
		Problems.push(String::from("git porcelain has no entries"));
	}

	if !Missing.is_empty() {
		Problems.push(format!("missing rows: {}", Missing.join(", ")));
	}

	if !Extra.is_empty() {
		Problems.push(format!("extra rows: {}", Extra.join(", ")));
	}

	if !Duplicates.is_empty() {
		Problems.push(format!("duplicate rows: {}", Duplicates.join(", ")));
	}

	Finalize(
		Expected,
		json!({
			"duplicates": Duplicates,
			"extra": Extra,
			"missing": Missing,
			"rows": Actual_Rows,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Array_At::Fn as Array_At;
use crate::Conformance::Observe::Text::Basename::Fn as Basename;
use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::SCM::SCM_Row_State::Fn as SCM_Row_State;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
