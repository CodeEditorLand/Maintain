//! # Scenario::Conformance::Rule::Extension::Evaluate_Language_Providers: evaluate the language-providers-unique invariant

/// Evaluate the language-providers-unique invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"registries": "present, non-empty, unique keys/tuples, no anonymous key, one wildcard",
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Registries = match Observed.get("registries").and_then(Value::as_object)
	{
		Some(Map) => Map.clone(),

		None => {
			return (
				Expected,
				Value::Null,
				false,
				String::from(
					"language-providers observation has no registries",
				),
			);
		},
	};

	let mut Problems: Vec<String> = Vec::new();

	let mut Summary: serde_json::Map<String, Value> = serde_json::Map::new();

	for Name in [
		"hoverProvider",
		"completionProvider",
		"definitionProvider",
		"documentSymbolProvider",
		"inlineCompletionsProvider",
		"renameProvider",
		"codeActionProvider",
		"workspaceSymbolProvider",
	] {
		let Registry = Registries.get(Name).cloned().unwrap_or(Value::Null);

		let Present = Bool_At(&Registry, "present").unwrap_or(false);

		let Entries = Array_At(&Registry, "entries");

		let Keys: Vec<String> = Array_At(&Registry, "providerKeys")
			.iter()
			.map(|Item| Item.as_str().unwrap_or("").to_string())
			.collect();

		let Tuples: Vec<String> = Array_At(&Registry, "selectorMethodKeys")
			.iter()
			.map(|Item| Item.as_str().unwrap_or("").to_string())
			.collect();

		let Wildcards = Entries
			.iter()
			.filter(|Entry| Text_At(Entry, "selector").contains('*'))
			.count();

		let Anonymous = Keys
			.iter()
			.filter(|Key| Key.starts_with("__anonymous_provider_"))
			.count();

		let mut Registry_Problems: Vec<String> = Vec::new();

		if !Present {
			Registry_Problems.push(String::from("registry missing"));
		}

		if Entries.is_empty() {
			Registry_Problems.push(String::from("no provider entries"));
		}

		if Keys.is_empty() {
			Registry_Problems.push(String::from("no provider keys"));
		}

		if !Duplicate_Values(&Keys).is_empty() {
			Registry_Problems.push(String::from("duplicate provider keys"));
		}

		if !Duplicate_Values(&Tuples).is_empty() {
			Registry_Problems
				.push(String::from("duplicate selector+method tuples"));
		}

		if Anonymous > 0 {
			Registry_Problems
				.push(format!("{Anonymous} anonymous provider key(s)"));
		}

		if !matches!(Name, "codeActionProvider" | "workspaceSymbolProvider")
			&& Wildcards != 1
		{
			Registry_Problems
				.push(format!("wildcard providers={Wildcards} (expected 1)"));
		}

		for Problem in &Registry_Problems {
			Problems.push(format!("{Name}: {Problem}"));
		}

		Summary.insert(
			Name.to_string(),
			json!({
				"anonymous": Anonymous,
				"entries": Entries.len(),
				"present": Present,
				"problems": Registry_Problems,
				"wildcards": Wildcards,
			}),
		);
	}

	Finalize(Expected, json!({"registries": Summary}), Problems)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Array_At::Fn as Array_At;
use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Observe::Collection::Duplicate_Values::Fn as Duplicate_Values;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
