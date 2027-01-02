//! # Scenario::Conformance::Observe::Ledger::Ledger_Entry_Matches: whether one ledger entry matches a filter

/// Whether one ledger entry matches a filter.
pub(in crate::Conformance) fn Fn(Item: &Value, Filter: &str) -> bool {
	if let Some(Text) = Item.as_str() {
		return Text == Filter;
	}

	for Key in ["command", "id", "commandId"] {
		if let Some(Value::String(Text)) = Item.get(Key) {
			if Text.as_str() == Filter {
				return true;
			}
		}
	}

	Text_At(Item, "text").contains(Filter)
		|| Text_At(Item, "message").contains(Filter)
}

use serde_json::Value;

use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
