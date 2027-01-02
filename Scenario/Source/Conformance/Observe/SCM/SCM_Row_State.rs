//! # Scenario::Conformance::Observe::SCM::SCM_Row_State: classify one SCM DOM row state from its identity text

/// Classify one SCM DOM row state from its identity text.
pub(in crate::Conformance) fn Fn(Row: &Value, Name: &str) -> &'static str {
	let mut Identity = format!(
		"{} {} {}",
		Text_At(Row, "tooltip"),
		Text_At(Row, "ariaLabel"),
		Text_At(Row, "text")
	);

	if !Name.is_empty() {
		Identity = Identity.replace(Name, " ");
	}

	let Lower = Identity.to_lowercase();

	if Lower.contains("untracked") {
		"untracked"
	} else if Lower.contains("index added")
		|| Lower.contains("index modified")
		|| Lower.contains("index deleted")
		|| Lower.contains("index renamed")
		|| Lower.contains("index copied")
		|| Lower.contains("staged")
	{
		"staged"
	} else if Lower.contains("modified")
		|| Lower.contains("deleted")
		|| Lower.contains("renamed")
		|| Lower.contains("conflict")
	{
		"modified"
	} else {
		"other"
	}
}

use serde_json::Value;

use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
