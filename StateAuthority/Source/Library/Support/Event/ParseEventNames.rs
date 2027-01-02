//! # StateAuthority::Support::Event::ParseEventNames: derive the SkyEvent name map from the generated Wind table

/// Derive the `SkyEvent.Name -> sky://...` map from Wind's generated table.
pub(crate) fn Fn(Source: &str) -> BBTreeMap<String, String> {
	let mut Out = BBTreeMap::new();

	for Line in Source.lines() {
		let Trim = Line.trim();

		let Some((Name, Value)) = Trim.split_once(": \"sky://") else {
			continue;
		};

		if !Name.chars().all(|Ch| Ch.is_ascii_alphanumeric() || Ch == '_') {
			continue;
		}

		let Value =
			Value.trim_end().trim_end_matches(',').trim_end_matches('"');

		Out.insert(format!("sky://{Value}"), Name.to_string());
	}

	Out
}

use bbtree::unsync::BBTreeMap;
