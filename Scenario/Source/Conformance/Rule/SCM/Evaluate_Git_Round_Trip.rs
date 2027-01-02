//! # Scenario::Conformance::Rule::SCM::Evaluate_Git_Round_Trip: evaluate the git-action-round-trip invariant

/// Evaluate the git-action-round-trip invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Stage_Observation: &str,

	Unstage_Observation: &str,

	Path: &str,

	Worktree_Status: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"path": Path,
		"stagedInCachedPaths": true,
		"stagedIndexStatus": "non-empty and not space/?",
		"unstagedInCachedPaths": false,
		"unstagedIndexStatus": " ",
		"unstagedWorktreeStatus": Worktree_Status,
	});

	let Stage = match Named_Observation(Observations, Stage_Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Unstage = match Named_Observation(Observations, Unstage_Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Stage_Cached: Vec<String> = Array_At(Stage, "cachedPaths")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.collect();

	let Unstage_Cached: Vec<String> = Array_At(Unstage, "cachedPaths")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.collect();

	let Stage_Entry = Porcelain_Entry(Stage, Path);

	let Unstage_Entry = Porcelain_Entry(Unstage, Path);

	let Stage_Index = Stage_Entry.map(|Entry| Text_At(Entry, "indexStatus"));

	let Unstage_Index =
		Unstage_Entry.map(|Entry| Text_At(Entry, "indexStatus"));

	let Unstage_Worktree =
		Unstage_Entry.map(|Entry| Text_At(Entry, "worktreeStatus"));

	let mut Problems: Vec<String> = Vec::new();

	if !Stage_Cached.iter().any(|Item| Item == Path) {
		Problems.push(String::from("staged path missing from cachedPaths"));
	}

	match &Stage_Index {
		Some(Status) if Status != " " && Status != "?" => {},

		Other => {
			Problems.push(format!(
				"staged index status={Other:?} (expected non-empty index change)"
			))
		},
	}

	if Unstage_Cached.iter().any(|Item| Item == Path) {
		Problems
			.push(String::from("unstaged path still present in cachedPaths"));
	}

	match &Unstage_Index {
		Some(Status) if Status == " " => {},

		Other => {
			Problems.push(format!(
				"unstaged index status={Other:?} (expected space)"
			))
		},
	}

	if Unstage_Worktree.as_deref() != Some(Worktree_Status) {
		Problems.push(format!(
			"unstaged worktree status={Unstage_Worktree:?} (expected {Worktree_Status})"
		));
	}

	Finalize(
		Expected,
		json!({
			"stageCachedPaths": Stage_Cached,
			"stageIndexStatus": Stage_Index,
			"unstageCachedPaths": Unstage_Cached,
			"unstageIndexStatus": Unstage_Index,
			"unstageWorktreeStatus": Unstage_Worktree,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Array_At::Fn as Array_At;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::SCM::Porcelain_Entry::Fn as Porcelain_Entry;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
