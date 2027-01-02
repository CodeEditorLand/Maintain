//! # Scenario::Conformance::Observe::Ledger::Ledger_Count: count ledger entries matching a filter

/// Count ledger entries matching a filter.
pub(in crate::Conformance) fn Fn(Ledger: Option<&Value>, Filter: Option<&str>) -> Option<usize> {
	let Ledger = Ledger?;

	match Ledger {
		Value::Null => None,

		Value::Array(Items) => {
			if let Some(Filter) = Filter {
				Some(
					Items
						.iter()
						.filter(|Item| Ledger_Entry_Matches(Item, Filter))
						.count(),
				)
			} else {
				Some(Items.len())
			}
		},

		Value::Object(Map) => {
			for Key in ["executions", "entries", "items", "records"] {
				if let Some(Value::Array(Items)) = Map.get(Key) {
					return Some(match Filter {
						Some(Filter) => {
							Items
								.iter()
								.filter(|Item| {
									Ledger_Entry_Matches(Item, Filter)
								})
								.count()
						},

						None => Items.len(),
					});
				}
			}

			if let Some(Filter) = Filter {
				for Key in ["command", "id", "commandId"] {
					if let Some(Value::String(Text)) = Map.get(Key) {
						return Some(if Text.as_str() == Filter {
							1
						} else {
							0
						});
					}
				}

				if let Some(Value::Number(Count)) = Map.get(Filter) {
					return Count.as_u64().map(|Value| Value as usize);
				}

				return None;
			}

			for Key in ["count", "requestCount", "total"] {
				if let Some(Value::Number(Count)) = Map.get(Key) {
					return Count.as_u64().map(|Value| Value as usize);
				}
			}

			if Map.contains_key("requestId")
				|| Map.contains_key("title")
				|| Map.contains_key("message")
				|| Map.contains_key("command")
			{
				return Some(1);
			}

			None
		},

		_ => None,
	}
}

use serde_json::Value;

use crate::Conformance::Observe::Ledger::Ledger_Entry_Matches::Fn as Ledger_Entry_Matches;
