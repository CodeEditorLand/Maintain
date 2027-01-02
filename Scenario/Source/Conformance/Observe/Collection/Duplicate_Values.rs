//! # Scenario::Conformance::Observe::Collection::Duplicate_Values: values that occur more than once

/// Values that occur more than once.
pub(in crate::Conformance) fn Fn(Values: &[String]) -> Vec<String> {
	let mut Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Value in Values {
		if !Value.is_empty() {
			*Counts.entry(Value.clone()).or_insert(0) += 1;
		}
	}

	Counts
		.into_iter()
		.filter(|(_, Count)| *Count > 1)
		.map(|(Value, _)| Value)
		.collect()
}

use bbtree::unsync::BBTreeMap;
