//! # Scenario::Conformance::Observe::SCM::Porcelain_Entry: find one Git porcelain entry by path

/// Find one Git porcelain entry by path.
pub(in crate::Conformance) fn Fn<'A>(
	Observation: &'A Value,

	Path: &str,
) -> Option<&'A Value> {
	Observation.get("porcelain").and_then(Value::as_array).and_then(|Items| {
		Items.iter().find(|Entry| Text_At(Entry, "path") == Path)
	})
}

use serde_json::Value;

use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
