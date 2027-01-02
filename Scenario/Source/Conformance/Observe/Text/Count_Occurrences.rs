//! # Scenario::Conformance::Observe::Text::Count_Occurrences: count occurrences of one needle in a haystack

/// Count occurrences of one needle in a haystack.
pub(in crate::Conformance) fn Fn(Haystack: &str, Needle: &str) -> usize {
	if Needle.is_empty() {
		return 0;
	}

	Haystack.match_indices(Needle).count()
}
