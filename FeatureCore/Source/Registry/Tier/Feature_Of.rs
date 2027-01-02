//! # FeatureCore::Registry::Tier::Feature_Of: resolve tier/flag rows to Cargo features
//!
//! ## Contract
//!
//! - `Fn`: the Cargo features a resolved environment selects through `Tier::Table::Const`
//!   and the truthy `MistDNS` flag; order follows rows, then `MistDNS`, duplicates dropped.
//!
//! ## Limits
//!
//! - Pure lookup; no environment reading.

/// The Cargo features a resolved environment selects through `Tier::Table::Const`
/// and the truthy `MistDNS` flag. Order follows the rows, then `MistDNS`;
/// duplicates are dropped.
pub fn Fn<'a>(
	Lookup: impl Fn(&str) -> Option<&'a str>,
) -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	for Row in TIER_FEATURES {
		if Lookup(Row.Key) == Some(Row.Value) && !Out.contains(&Row.Feature) {
			Out.push(Row.Feature);
		}
	}

	if let Some(Value) = Lookup("MistDNS") {
		if Hosted::Text::Truthy::Fn(Value) && !Out.contains(&"MistDNS") {
			Out.push("MistDNS");
		}
	}

	Out
}

use super::Table::Const as TIER_FEATURES;
