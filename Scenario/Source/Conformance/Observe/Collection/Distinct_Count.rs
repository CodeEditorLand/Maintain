//! # Scenario::Conformance::Observe::Collection::Distinct_Count: number of distinct strings

/// Number of distinct strings.
pub(in crate::Conformance) fn Fn(Values: &[String]) -> usize {
	let mut Set: BBTreeSet<String> = BBTreeSet::new();

	for Value in Values {
		Set.insert(Value.clone());
	}

	Set.len()
}

use bbtree::unsync::BBTreeSet;
