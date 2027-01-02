//! # Scenario::Conformance::Rule::SCM::Evaluate_SCM_Provider_Once: evaluate the scm-provider-once invariant

/// Evaluate the scm-provider-once invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"distinctProviderIds": 1,
		"distinctRootUris": 1,
		"providerCount": 1,
		"providerCountContextKey": 1,
		"providerRows": 1,
		"repositoryCount": 1,
		"servicePresent": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Repositories = Array_At(Observed, "repositories");

	let Provider_IDs: Vec<String> = Repositories
		.iter()
		.map(|Repository| Text_At(Repository, "id"))
		.filter(|Value| !Value.is_empty())
		.collect();

	let Root_URIs: Vec<String> = Repositories
		.iter()
		.map(|Repository| Normalize_Path(&Text_At(Repository, "rootURI")))
		.filter(|Value| !Value.is_empty())
		.collect();

	let Handles: Vec<String> = Repositories
		.iter()
		.map(|Repository| Text_At(Repository, "handle"))
		.filter(|Value| !Value.is_empty())
		.collect();

	let Handle_Keys: Vec<String> = Array_At(Observed, "handleKeys")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.filter(|Value| !Value.is_empty())
		.collect();

	let Dom_Handles: Vec<String> = Array_At(Observed, "domHandleIds")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.filter(|Value| !Value.is_empty())
		.collect();

	let mut Problems: Vec<String> = Vec::new();

	if Bool_At(Observed, "servicePresent") != Some(true) {
		Problems.push(String::from("SCM service missing"));
	}

	for (Name, Actual) in [
		("providerCount", Number_At(Observed, "providerCount")),
		(
			"providerCountContextKey",
			Number_At(Observed, "providerCountContextKey"),
		),
		("repositoryCount", Number_At(Observed, "repositoryCount")),
	] {
		if Actual != Some(1.0) {
			Problems.push(format!("{Name}={Actual:?} (expected 1)"));
		}
	}

	if Repositories.len() != 1 {
		Problems
			.push(format!("repositories={} (expected 1)", Repositories.len()));
	}

	if Provider_IDs.len() != 1 || Distinct_Count(&Provider_IDs) != 1 {
		Problems.push(format!(
			"distinct provider ids={} ({})",
			Distinct_Count(&Provider_IDs),
			Provider_IDs.join(", ")
		));
	}

	if Root_URIs.len() != 1 || Distinct_Count(&Root_URIs) != 1 {
		Problems
			.push(format!("distinct root URIs={}", Distinct_Count(&Root_URIs)));
	}

	if Handles.len() != 1 || Distinct_Count(&Handles) != 1 {
		Problems.push(format!(
			"provider handles={} ({})",
			Handles.len(),
			Handles.join(", ")
		));
	}

	if !Handle_Keys.is_empty() {
		if Handle_Keys.len() != 1 || Distinct_Count(&Handle_Keys) != 1 {
			Problems.push(format!(
				"handle keys={} ({})",
				Handle_Keys.len(),
				Handle_Keys.join(", ")
			));
		}

		for Handle in &Dom_Handles {
			if !Handle_Keys.contains(Handle) {
				Problems.push(format!("orphan DOM SCM handle `{Handle}`"));
			}
		}
	}

	if Distinct_Count(&Dom_Handles) != Dom_Handles.len() {
		Problems.push(format!(
			"duplicate DOM SCM handles: {}",
			Dom_Handles.join(", ")
		));
	}

	let Provider_Rows = Observed
		.get("document")
		.and_then(|Document| Number_At(Document, "providerRows"));

	if Provider_Rows != Some(1.0) {
		Problems.push(format!(
			"document.providerRows={Provider_Rows:?} (expected 1)"
		));
	}

	Finalize(
		Expected,
		json!({
			"domHandleIds": Dom_Handles,
			"handleKeys": Handle_Keys,
			"handles": Handles,
			"providerCount": Number_At(Observed, "providerCount"),
			"providerCountContextKey": Number_At(Observed, "providerCountContextKey"),
			"providerIds": Provider_IDs,
			"providerRows": Provider_Rows,
			"repositoryCount": Number_At(Observed, "repositoryCount"),
			"rootUris": Root_URIs,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Array_At::Fn as Array_At;
use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Observe::Collection::Distinct_Count::Fn as Distinct_Count;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::Text::Normalize_Path::Fn as Normalize_Path;
use crate::Conformance::Observe::JSON::Number_At::Fn as Number_At;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
